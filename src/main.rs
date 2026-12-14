//! HubSpot CLI - LLM-agent focused command-line interface for HubSpot API.
//!
//! This CLI provides full coverage of the HubSpot API with structured JSON output
//! optimized for LLM agents and automation.

// Many public API items are not exercised internally; suppress dead_code globally
// so CI doesn't fail on public structs/functions that exist for consumers.
#![allow(dead_code)]

mod api;
mod auth;
mod cache;
mod cli;
mod config;
mod error;
mod mcp;
mod models;
mod output;
mod skill;

use std::process::ExitCode as StdExitCode;
use std::sync::Arc;

use clap::Parser;

use crate::api::crm::{parse_batch_inputs, BatchOp, CrmObjectApi};
use crate::api::ApiClient;
use crate::auth::PrivateTokenAuth;
use crate::cache::CacheManager;
use crate::cli::{Cli, Command, OutputFormat};
use crate::config::load_config;
use crate::error::{ErrorResponse, ExitCode, HubspotError, Result};
use crate::output::{create_formatter, Formatter};

#[tokio::main]
async fn main() -> StdExitCode {
    // Initialize logging
    init_logging();

    // Load .env file if present
    let _ = dotenvy::dotenv();

    // Parse CLI arguments
    let cli = Cli::parse();

    // `hubspot mcp serve` is special: it must not touch config/auth eagerly,
    // must not open the API client before a tool is called, and must run to
    // EOF on stdin. Short-circuit here.
    if let Command::Mcp(ref mcp_cmd) = cli.command {
        if let crate::cli::mcp::McpSubcommand::Serve(_) = mcp_cmd.command {
            return match crate::mcp::serve_stdio() {
                Ok(()) => StdExitCode::from(ExitCode::Success as u8),
                Err(e) => {
                    eprintln!("mcp serve error: {}", e);
                    StdExitCode::from(ExitCode::GeneralError as u8)
                }
            };
        }
    }

    // Run the CLI and handle errors
    let output = cli.global.output;
    match run(cli).await {
        Ok(()) => StdExitCode::from(ExitCode::Success as u8),
        Err(HubspotError::DryRun(requests)) => {
            // --dry-run stopped a request before it was sent: report it.
            let plan = serde_json::json!({
                "dry_run": true,
                "requests": requests,
            });
            match create_formatter(output).print_success(&plan) {
                Ok(()) => StdExitCode::from(ExitCode::Success as u8),
                Err(_) => StdExitCode::from(ExitCode::GeneralError as u8),
            }
        }
        Err(error) => {
            let exit_code = ExitCode::from(&error);
            let response = ErrorResponse::from_error(&error);
            match output {
                OutputFormat::Json => response.print_json_compact(),
                OutputFormat::JsonPretty => response.print_json(),
                OutputFormat::Table | OutputFormat::Csv => response.print_text(),
            }
            StdExitCode::from(exit_code as u8)
        }
    }
}

/// Initialize logging based on environment.
///
/// Logs always go to stderr so structured JSON output on stdout stays clean
/// (critical for the MCP stdio transport).
fn init_logging() {
    use tracing_subscriber::{fmt, prelude::*, EnvFilter};

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_target(false).with_writer(std::io::stderr))
        .init();
}

/// Run the CLI command.
async fn run(cli: Cli) -> Result<()> {
    // Load configuration
    let settings = load_config()?;

    // Get the active profile (an explicitly named one must exist)
    let (profile_name, profile) = settings.resolve_profile(cli.global.profile.as_deref())?;

    // Create auth provider
    let auth: Arc<dyn crate::auth::AuthProvider> =
        Arc::new(PrivateTokenAuth::from_profile(profile));

    // Create cache manager scoped to this account
    // Uses the access token as the account identifier (hashed for security)
    let account_token = profile.get_access_token();
    let cache = Arc::new(CacheManager::new(
        settings.cache.clone(),
        account_token
            .as_ref()
            .map(secrecy::ExposeSecret::expose_secret),
    )?);

    // Create output formatter
    let formatter = create_formatter(cli.global.output);

    // Handle help-json flag
    if cli.global.help_json {
        return print_json_help(&cli.command, &formatter);
    }

    // Create API client (only if needed)
    let mut api_settings = settings.api.clone();
    if let Some(url) = &profile.api_base_url {
        if std::env::var_os("HUBSPOT_API_BASE_URL").is_none() {
            api_settings.base_url = url.clone();
        }
    }
    let api_client = Arc::new(
        ApiClient::new(api_settings, auth.clone(), cache.clone())?.with_dry_run(cli.global.dry_run),
    );

    // Dispatch to command handler
    match cli.command {
        Command::Auth(cmd) => {
            handle_auth_command(cmd, auth, api_client, &profile_name, profile, &formatter).await
        }
        Command::Crm(cmd) => handle_crm_command(cmd, api_client, &cli.global, &formatter).await,
        Command::Discover(cmd) => handle_discover_command(cmd, api_client, &formatter).await,
        Command::Config(cmd) => handle_config_command(cmd, &settings, profile, &formatter).await,
        Command::SkillInstall(cmd) => handle_skill_install_command(cmd, &cli.global, &formatter),
        Command::Mcp(cmd) => handle_mcp_command(cmd, &cli.global, &formatter),
    }
}

/// Handle the `skill-install` command.
fn handle_skill_install_command(
    cmd: crate::cli::skill::SkillInstallCommand,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    let report = crate::skill::install(&cmd, global.dry_run)?;
    formatter.print_success(&report)
}

/// Handle the `mcp` command (the `serve` sub-subcommand is handled earlier in
/// `main()`; this dispatch only sees `install`).
fn handle_mcp_command(
    cmd: crate::cli::mcp::McpCommand,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::cli::mcp::McpSubcommand;
    match cmd.command {
        McpSubcommand::Install(args) => {
            let outcome = crate::mcp::install_client_config(&args, global.dry_run)?;
            formatter.print_success(&outcome)
        }
        McpSubcommand::Serve(_) => {
            // Already handled in main(); reaching this branch means the
            // short-circuit logic was bypassed, which shouldn't happen.
            unreachable!("mcp serve is handled before dispatch");
        }
    }
}

/// Print help in JSON format.
fn print_json_help(command: &Command, formatter: &Formatter) -> Result<()> {
    let help = serde_json::json!({
        "command": format!("{:?}", command),
        "description": "Use --help for detailed help text",
        "note": "JSON help output is a work in progress"
    });

    formatter.print_success(&help)
}

/// Handle auth commands.
async fn handle_auth_command(
    cmd: cli::auth::AuthCommand,
    auth: Arc<dyn crate::auth::AuthProvider>,
    api_client: Arc<ApiClient>,
    profile_name: &str,
    profile: &config::ProfileSettings,
    formatter: &Formatter,
) -> Result<()> {
    use crate::cli::auth::AuthSubcommand;

    match cmd.command {
        AuthSubcommand::Status(args) => {
            let is_configured = auth.is_configured();
            let mut status = serde_json::json!({
                "authenticated": is_configured,
                "auth_method": auth.auth_method(),
                "token_configured": is_configured,
                "token_source": profile.token_source(),
                "profile": profile_name,
            });

            if is_configured && !args.offline {
                let details: Result<serde_json::Value> =
                    api_client.get("/account-info/v3/details").await;
                match details {
                    Ok(account) => {
                        status["verified"] = serde_json::json!(true);
                        status["account"] = account;
                    }
                    // HubSpot accepted the token but this app lacks access to
                    // account details: the token itself is valid.
                    Err(HubspotError::Auth(crate::error::AuthError::InsufficientScope {
                        ..
                    })) => {
                        status["verified"] = serde_json::json!(true);
                        status["note"] = serde_json::json!(
                            "Token accepted; account details are not available to this app"
                        );
                    }
                    Err(e) => return Err(e),
                }
            }

            formatter.print_success(&status)
        }
        AuthSubcommand::Token(args) => {
            if let Some(token) = args.set {
                let token = if token == "-" {
                    let mut buf = String::new();
                    std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
                    buf
                } else {
                    token
                };
                let token = token.trim().to_string();
                if !crate::auth::validate_token_format(&token) {
                    return Err(HubspotError::Validation(
                        crate::error::ValidationError::InvalidArgument {
                            argument: "set".to_string(),
                            value: "<redacted>".to_string(),
                            message: "this does not look like a HubSpot access token".to_string(),
                            suggestion:
                                "Copy the private app token (pat-...) from https://app.hubspot.com/private-apps/"
                                    .to_string(),
                        },
                    ));
                }
                let path = config::Settings::config_file();
                crate::auth::store::set_profile_token(&path, profile_name, &token)?;
                let overridden_by = profile
                    .access_token_env
                    .as_ref()
                    .filter(|var| {
                        std::env::var(var)
                            .map(|v| !v.trim().is_empty())
                            .unwrap_or(false)
                    })
                    .cloned();
                let mut result = serde_json::json!({
                    "stored": true,
                    "profile": profile_name,
                    "config_file": path.display().to_string(),
                    "token": crate::auth::mask_token(&token),
                });
                if let Some(var) = overridden_by {
                    result["note"] = serde_json::json!(format!(
                        "{} is set and takes precedence over the stored token",
                        var
                    ));
                }
                formatter.print_success(&result)
            } else {
                let token = profile.get_access_token();
                let result = serde_json::json!({
                    "configured": token.is_some(),
                    "token": token
                        .as_ref()
                        .map(|t| crate::auth::mask_token(secrecy::ExposeSecret::expose_secret(t))),
                    "token_source": profile.token_source(),
                    "profile": profile_name,
                });
                formatter.print_success(&result)
            }
        }
        AuthSubcommand::Logout => {
            let path = config::Settings::config_file();
            let removed = crate::auth::store::remove_profile_token(&path, profile_name)?;
            let mut result = serde_json::json!({
                "removed_stored_token": removed,
                "profile": profile_name,
                "config_file": path.display().to_string(),
            });
            if let Some(var) = &profile.access_token_env {
                if std::env::var(var)
                    .map(|v| !v.trim().is_empty())
                    .unwrap_or(false)
                {
                    result["note"] = serde_json::json!(format!(
                        "{} is still set in the environment; unset it to fully log out",
                        var
                    ));
                }
            }
            formatter.print_success(&result)
        }
    }
}

/// Handle CRM commands.
async fn handle_crm_command(
    cmd: cli::crm::CrmCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::cli::crm::CrmSubcommand;

    match cmd.command {
        CrmSubcommand::Contacts(contacts_cmd) => {
            handle_contacts_command(contacts_cmd, api_client, global, formatter).await
        }
        CrmSubcommand::Companies(cmd) => {
            handle_companies_command(cmd, api_client, global, formatter).await
        }
        CrmSubcommand::Deals(cmd) => handle_deals_command(cmd, api_client, global, formatter).await,
        CrmSubcommand::Tickets(cmd) => {
            handle_tickets_command(cmd, api_client, global, formatter).await
        }
        CrmSubcommand::Products(cmd) => {
            handle_products_command(cmd, api_client, global, formatter).await
        }
        CrmSubcommand::Quotes(cmd) => {
            handle_quotes_command(cmd, api_client, global, formatter).await
        }
        CrmSubcommand::LineItems(cmd) => {
            handle_line_items_command(cmd, api_client, global, formatter).await
        }
        CrmSubcommand::CustomObjects(cmd) => {
            handle_custom_objects_command(cmd, api_client, global, formatter).await
        }
        CrmSubcommand::Associations(cmd) => {
            handle_associations_command(cmd, api_client, formatter).await
        }
        CrmSubcommand::Properties(props_cmd) => {
            handle_properties_command(props_cmd, api_client, formatter).await
        }
        CrmSubcommand::Pipelines(cmd) => handle_pipelines_command(cmd, api_client, formatter).await,
        CrmSubcommand::Owners(cmd) => handle_owners_command(cmd, api_client, formatter).await,
    }
}

/// Handle contacts commands.
async fn handle_contacts_command(
    cmd: cli::crm::ContactsCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::ContactsSubcommand;
    use crate::models::crm::CrmObject;

    let contacts_api = CrmObjectApi::new(api_client.clone(), "contacts");

    match cmd.command {
        ContactsSubcommand::List(args) => {
            run_list(
                &contacts_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_contacts",
                global,
                formatter,
            )
            .await
        }

        ContactsSubcommand::Get(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_contact",
                    "id": args.id,
                    "properties": args.properties,
                });
                return formatter.print_success(&result);
            }

            let contact: CrmObject = contacts_api.get(&args.id, args.properties).await?;
            formatter.print_success(&contact)
        }

        ContactsSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let mut properties = serde_json::Map::new();

            if let Some(props_json) = args.properties {
                let parsed: serde_json::Map<String, serde_json::Value> =
                    serde_json::from_str(&props_json).map_err(|e| {
                        HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                            message: e.to_string(),
                            line: None,
                            column: None,
                        })
                    })?;
                properties = parsed;
            } else {
                if let Some(email) = args.email {
                    properties.insert("email".to_string(), serde_json::Value::String(email));
                }
                if let Some(firstname) = args.firstname {
                    properties.insert(
                        "firstname".to_string(),
                        serde_json::Value::String(firstname),
                    );
                }
                if let Some(lastname) = args.lastname {
                    properties.insert("lastname".to_string(), serde_json::Value::String(lastname));
                }
                if let Some(phone) = args.phone {
                    properties.insert("phone".to_string(), serde_json::Value::String(phone));
                }
                if let Some(company) = args.company {
                    properties.insert("company".to_string(), serde_json::Value::String(company));
                }
            }

            let input = CreateInput {
                properties,
                associations: None,
            };

            let associations = parse_associate_flags(args.associate.as_deref())?;
            let contact: CrmObject = contacts_api.create(input).await?;
            finish_create(
                &api_client,
                contacts_api.object_type(),
                contact,
                associations,
                formatter,
            )
            .await
        }

        ContactsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let mut properties = serde_json::Map::new();

            if let Some(props_json) = args.properties {
                let parsed: serde_json::Map<String, serde_json::Value> =
                    serde_json::from_str(&props_json).map_err(|e| {
                        HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                            message: e.to_string(),
                            line: None,
                            column: None,
                        })
                    })?;
                properties = parsed;
            } else {
                if let Some(firstname) = args.firstname {
                    properties.insert(
                        "firstname".to_string(),
                        serde_json::Value::String(firstname),
                    );
                }
                if let Some(lastname) = args.lastname {
                    properties.insert("lastname".to_string(), serde_json::Value::String(lastname));
                }
                if let Some(phone) = args.phone {
                    properties.insert("phone".to_string(), serde_json::Value::String(phone));
                }
                if let Some(company) = args.company {
                    properties.insert("company".to_string(), serde_json::Value::String(company));
                }
            }

            let input = UpdateInput { properties };
            let contact: CrmObject = contacts_api.update(&args.id, input).await?;
            formatter.print_success(&contact)
        }

        ContactsSubcommand::Delete(args) => {
            confirm_delete(&args.id, args.yes, global)?;

            contacts_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        ContactsSubcommand::Search(args) => {
            handle_search_command::<CrmObject>(
                &contacts_api,
                args.query,
                args.filter_groups,
                args.properties,
                args.limit,
                args.after,
                args.sort,
                args.all,
                global,
                formatter,
            )
            .await
        }

        ContactsSubcommand::BatchCreate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, false)?;
            run_batch(&contacts_api, BatchOp::Create, inputs, formatter).await
        }
        ContactsSubcommand::BatchUpdate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, true)?;
            run_batch(&contacts_api, BatchOp::Update, inputs, formatter).await
        }
        ContactsSubcommand::BatchRead(args) => {
            run_batch_read(&contacts_api, args.ids, args.properties, formatter).await
        }
        ContactsSubcommand::Merge(args) => {
            run_merge(&contacts_api, &args.primary, &args.secondary, formatter).await
        }
    }
}

/// Handle companies commands.
async fn handle_companies_command(
    cmd: cli::crm::CompaniesCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::CompaniesSubcommand;
    use crate::models::crm::CrmObject;

    let companies_api = CrmObjectApi::new(api_client.clone(), "companies");

    match cmd.command {
        CompaniesSubcommand::List(args) => {
            run_list(
                &companies_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_companies",
                global,
                formatter,
            )
            .await
        }

        CompaniesSubcommand::Get(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_company",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let company: CrmObject = companies_api.get(&args.id, args.properties).await?;
            formatter.print_success(&company)
        }

        CompaniesSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let properties = build_company_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let associations = parse_associate_flags(args.associate.as_deref())?;
            let company: CrmObject = companies_api.create(input).await?;
            finish_create(
                &api_client,
                companies_api.object_type(),
                company,
                associations,
                formatter,
            )
            .await
        }

        CompaniesSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let properties = build_company_update_properties(&args)?;
            let input = UpdateInput { properties };
            let company: CrmObject = companies_api.update(&args.id, input).await?;
            formatter.print_success(&company)
        }

        CompaniesSubcommand::Delete(args) => {
            confirm_delete(&args.id, args.yes, global)?;

            companies_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        CompaniesSubcommand::Search(args) => {
            handle_search_command::<CrmObject>(
                &companies_api,
                args.query,
                args.filter_groups,
                args.properties,
                args.limit,
                args.after,
                args.sort,
                args.all,
                global,
                formatter,
            )
            .await
        }

        CompaniesSubcommand::BatchCreate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, false)?;
            run_batch(&companies_api, BatchOp::Create, inputs, formatter).await
        }
        CompaniesSubcommand::BatchUpdate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, true)?;
            run_batch(&companies_api, BatchOp::Update, inputs, formatter).await
        }
        CompaniesSubcommand::BatchRead(args) => {
            run_batch_read(&companies_api, args.ids, args.properties, formatter).await
        }
        CompaniesSubcommand::Merge(args) => {
            run_merge(&companies_api, &args.primary, &args.secondary, formatter).await
        }
    }
}

/// Handle deals commands.
async fn handle_deals_command(
    cmd: cli::crm::DealsCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::DealsSubcommand;
    use crate::models::crm::CrmObject;

    let deals_api = CrmObjectApi::new(api_client.clone(), "deals");

    match cmd.command {
        DealsSubcommand::List(args) => {
            run_list(
                &deals_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_deals",
                global,
                formatter,
            )
            .await
        }

        DealsSubcommand::Get(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_deal",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let deal: CrmObject = deals_api.get(&args.id, args.properties).await?;
            formatter.print_success(&deal)
        }

        DealsSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let properties = build_deal_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let associations = parse_associate_flags(args.associate.as_deref())?;
            let deal: CrmObject = deals_api.create(input).await?;
            finish_create(
                &api_client,
                deals_api.object_type(),
                deal,
                associations,
                formatter,
            )
            .await
        }

        DealsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let properties = build_deal_update_properties(&args)?;
            let input = UpdateInput { properties };
            let deal: CrmObject = deals_api.update(&args.id, input).await?;
            formatter.print_success(&deal)
        }

        DealsSubcommand::Delete(args) => {
            confirm_delete(&args.id, args.yes, global)?;

            deals_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        DealsSubcommand::Search(args) => {
            handle_search_command::<CrmObject>(
                &deals_api,
                args.query,
                args.filter_groups,
                args.properties,
                args.limit,
                args.after,
                args.sort,
                args.all,
                global,
                formatter,
            )
            .await
        }

        DealsSubcommand::BatchCreate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, false)?;
            run_batch(&deals_api, BatchOp::Create, inputs, formatter).await
        }
        DealsSubcommand::BatchUpdate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, true)?;
            run_batch(&deals_api, BatchOp::Update, inputs, formatter).await
        }
        DealsSubcommand::BatchRead(args) => {
            run_batch_read(&deals_api, args.ids, args.properties, formatter).await
        }
        DealsSubcommand::Merge(args) => {
            run_merge(&deals_api, &args.primary, &args.secondary, formatter).await
        }
    }
}

/// Handle tickets commands.
async fn handle_tickets_command(
    cmd: cli::crm::TicketsCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::TicketsSubcommand;
    use crate::models::crm::CrmObject;

    let tickets_api = CrmObjectApi::new(api_client.clone(), "tickets");

    match cmd.command {
        TicketsSubcommand::List(args) => {
            run_list(
                &tickets_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_tickets",
                global,
                formatter,
            )
            .await
        }

        TicketsSubcommand::Get(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_ticket",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let ticket: CrmObject = tickets_api.get(&args.id, args.properties).await?;
            formatter.print_success(&ticket)
        }

        TicketsSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let properties = build_ticket_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let associations = parse_associate_flags(args.associate.as_deref())?;
            let ticket: CrmObject = tickets_api.create(input).await?;
            finish_create(
                &api_client,
                tickets_api.object_type(),
                ticket,
                associations,
                formatter,
            )
            .await
        }

        TicketsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let properties = build_ticket_update_properties(&args)?;
            let input = UpdateInput { properties };
            let ticket: CrmObject = tickets_api.update(&args.id, input).await?;
            formatter.print_success(&ticket)
        }

        TicketsSubcommand::Delete(args) => {
            confirm_delete(&args.id, args.yes, global)?;

            tickets_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        TicketsSubcommand::Search(args) => {
            handle_search_command::<CrmObject>(
                &tickets_api,
                args.query,
                args.filter_groups,
                args.properties,
                args.limit,
                args.after,
                args.sort,
                args.all,
                global,
                formatter,
            )
            .await
        }

        TicketsSubcommand::BatchCreate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, false)?;
            run_batch(&tickets_api, BatchOp::Create, inputs, formatter).await
        }
        TicketsSubcommand::BatchUpdate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, true)?;
            run_batch(&tickets_api, BatchOp::Update, inputs, formatter).await
        }
        TicketsSubcommand::BatchRead(args) => {
            run_batch_read(&tickets_api, args.ids, args.properties, formatter).await
        }
    }
}

/// Handle products commands.
async fn handle_products_command(
    cmd: cli::crm::ProductsCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::ProductsSubcommand;
    use crate::models::crm::CrmObject;

    let products_api = CrmObjectApi::new(api_client.clone(), "products");

    match cmd.command {
        ProductsSubcommand::List(args) => {
            run_list(
                &products_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_products",
                global,
                formatter,
            )
            .await
        }

        ProductsSubcommand::Get(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_product",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let product: CrmObject = products_api.get(&args.id, args.properties).await?;
            formatter.print_success(&product)
        }

        ProductsSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let properties = build_product_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let product: CrmObject = products_api.create(input).await?;
            formatter.print_success(&product)
        }

        ProductsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let properties = build_product_update_properties(&args)?;
            let input = UpdateInput { properties };
            let product: CrmObject = products_api.update(&args.id, input).await?;
            formatter.print_success(&product)
        }

        ProductsSubcommand::Delete(args) => {
            confirm_delete(&args.id, args.yes, global)?;

            products_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        ProductsSubcommand::Search(args) => {
            handle_search_command::<CrmObject>(
                &products_api,
                args.query,
                args.filter_groups,
                args.properties,
                args.limit,
                args.after,
                args.sort,
                args.all,
                global,
                formatter,
            )
            .await
        }

        ProductsSubcommand::BatchCreate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, false)?;
            run_batch(&products_api, BatchOp::Create, inputs, formatter).await
        }
        ProductsSubcommand::BatchUpdate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, true)?;
            run_batch(&products_api, BatchOp::Update, inputs, formatter).await
        }
        ProductsSubcommand::BatchRead(args) => {
            run_batch_read(&products_api, args.ids, args.properties, formatter).await
        }
    }
}

/// Handle quotes commands.
async fn handle_quotes_command(
    cmd: cli::crm::QuotesCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::QuotesSubcommand;
    use crate::models::crm::CrmObject;

    let quotes_api = CrmObjectApi::new(api_client.clone(), "quotes");

    match cmd.command {
        QuotesSubcommand::List(args) => {
            run_list(
                &quotes_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_quotes",
                global,
                formatter,
            )
            .await
        }

        QuotesSubcommand::Get(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_quote",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let quote: CrmObject = quotes_api.get(&args.id, args.properties).await?;
            formatter.print_success(&quote)
        }

        QuotesSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let properties = build_quote_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let associations = parse_associate_flags(args.associate.as_deref())?;
            let quote: CrmObject = quotes_api.create(input).await?;
            finish_create(
                &api_client,
                quotes_api.object_type(),
                quote,
                associations,
                formatter,
            )
            .await
        }

        QuotesSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let properties = build_quote_update_properties(&args)?;
            let input = UpdateInput { properties };
            let quote: CrmObject = quotes_api.update(&args.id, input).await?;
            formatter.print_success(&quote)
        }

        QuotesSubcommand::Delete(args) => {
            confirm_delete(&args.id, args.yes, global)?;

            quotes_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }
    }
}

/// Handle line items commands.
async fn handle_line_items_command(
    cmd: cli::crm::LineItemsCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::LineItemsSubcommand;
    use crate::models::crm::CrmObject;

    let line_items_api = CrmObjectApi::new(api_client.clone(), "line_items");

    match cmd.command {
        LineItemsSubcommand::List(args) => {
            run_list(
                &line_items_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_line_items",
                global,
                formatter,
            )
            .await
        }

        LineItemsSubcommand::Get(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_line_item",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let line_item: CrmObject = line_items_api.get(&args.id, args.properties).await?;
            formatter.print_success(&line_item)
        }

        LineItemsSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let properties = build_line_item_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let associations = parse_associate_flags(args.associate.as_deref())?;
            let line_item: CrmObject = line_items_api.create(input).await?;
            finish_create(
                &api_client,
                line_items_api.object_type(),
                line_item,
                associations,
                formatter,
            )
            .await
        }

        LineItemsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let properties = build_line_item_update_properties(&args)?;
            let input = UpdateInput { properties };
            let line_item: CrmObject = line_items_api.update(&args.id, input).await?;
            formatter.print_success(&line_item)
        }

        LineItemsSubcommand::Delete(args) => {
            confirm_delete(&args.id, args.yes, global)?;

            line_items_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        LineItemsSubcommand::BatchCreate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, false)?;
            run_batch(&line_items_api, BatchOp::Create, inputs, formatter).await
        }
        LineItemsSubcommand::BatchUpdate(args) => {
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, true)?;
            run_batch(&line_items_api, BatchOp::Update, inputs, formatter).await
        }
        LineItemsSubcommand::BatchRead(args) => {
            run_batch_read(&line_items_api, args.ids, args.properties, formatter).await
        }
    }
}

/// Handle custom objects commands.
async fn handle_custom_objects_command(
    cmd: cli::crm::CustomObjectsCommand,
    api_client: Arc<ApiClient>,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::CustomObjectsSubcommand;
    use crate::models::crm::CrmObject;

    match cmd.command {
        CustomObjectsSubcommand::ListTypes => {
            let response: crate::api::common::ListResponse<serde_json::Value> =
                api_client.get("/crm/v3/schemas").await?;
            formatter.print_list(&response.results, None)
        }

        CustomObjectsSubcommand::Schema(args) => {
            let schema: serde_json::Value = api_client
                .get(&format!("/crm/v3/schemas/{}", args.object_type))
                .await
                .map_err(|e| match e {
                    HubspotError::Api(crate::error::ApiError::NotFound { .. }) => {
                        HubspotError::Api(crate::error::ApiError::NotFound {
                            resource_type: "schema".to_string(),
                            resource_id: args.object_type.clone(),
                        })
                    }
                    other => other,
                })?;
            formatter.print_success(&schema)
        }

        CustomObjectsSubcommand::List(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);
            run_list(
                &custom_api,
                ListOpts {
                    limit: args.limit,
                    after: args.after,
                    properties: args.properties,
                    archived: args.archived,
                    all: args.all,
                },
                "list_custom_objects",
                global,
                formatter,
            )
            .await
        }

        CustomObjectsSubcommand::Get(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "get_custom_object",
                    "object_type": args.object_type,
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let obj: CrmObject = custom_api.get(&args.id, args.properties).await?;
            formatter.print_success(&obj)
        }

        CustomObjectsSubcommand::Create(args) => {
            use crate::models::crm::CreateInput;

            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);

            let properties: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&args.properties).map_err(|e| {
                    HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                        message: e.to_string(),
                        line: None,
                        column: None,
                    })
                })?;

            let input = CreateInput {
                properties,
                associations: None,
            };

            let associations = parse_associate_flags(args.associate.as_deref())?;
            let obj: CrmObject = custom_api.create(input).await?;
            finish_create(
                &api_client,
                custom_api.object_type(),
                obj,
                associations,
                formatter,
            )
            .await
        }

        CustomObjectsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);

            let properties: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&args.properties).map_err(|e| {
                    HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                        message: e.to_string(),
                        line: None,
                        column: None,
                    })
                })?;

            let input = UpdateInput { properties };
            let obj: CrmObject = custom_api.update(&args.id, input).await?;
            formatter.print_success(&obj)
        }

        CustomObjectsSubcommand::Delete(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);

            confirm_delete(&args.id, args.yes, global)?;

            custom_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "object_type": args.object_type,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        CustomObjectsSubcommand::Search(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);
            handle_search_command::<CrmObject>(
                &custom_api,
                args.query,
                args.filter_groups,
                args.properties,
                args.limit,
                args.after,
                args.sort,
                args.all,
                global,
                formatter,
            )
            .await
        }

        CustomObjectsSubcommand::BatchCreate(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, false)?;
            run_batch(&custom_api, BatchOp::Create, inputs, formatter).await
        }
        CustomObjectsSubcommand::BatchUpdate(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);
            let inputs = parse_batch_inputs(&read_json_arg(&args.inputs)?, true)?;
            run_batch(&custom_api, BatchOp::Update, inputs, formatter).await
        }
        CustomObjectsSubcommand::BatchRead(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);
            run_batch_read(&custom_api, args.ids, args.properties, formatter).await
        }
    }
}

/// Handle associations commands.
async fn handle_associations_command(
    cmd: cli::crm::AssociationsCommand,
    api_client: Arc<ApiClient>,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::AssociationsApi;
    use crate::cli::crm::AssociationSubcommand;

    let assoc_api = AssociationsApi::new(api_client);

    match cmd.command {
        AssociationSubcommand::List(args) => {
            let response: crate::api::common::ListResponse<serde_json::Value> = assoc_api
                .list(
                    &args.from_object_type,
                    &args.from_object_id,
                    &args.to_object_type,
                )
                .await?;

            let result = serde_json::json!({
                "from_object_type": args.from_object_type,
                "from_object_id": args.from_object_id,
                "to_object_type": args.to_object_type,
                "associations": response.results,
            });
            formatter.print_success(&result)
        }

        AssociationSubcommand::Create(args) => {
            assoc_api
                .create(
                    &args.from_object_type,
                    &args.from_object_id,
                    &args.to_object_type,
                    &args.to_object_id,
                    args.association_type.as_deref(),
                )
                .await?;

            let result = serde_json::json!({
                "created": true,
                "from": format!("{}:{}", args.from_object_type, args.from_object_id),
                "to": format!("{}:{}", args.to_object_type, args.to_object_id),
            });
            formatter.print_success(&result)
        }

        AssociationSubcommand::Delete(args) => {
            assoc_api
                .delete(
                    &args.from_object_type,
                    &args.from_object_id,
                    &args.to_object_type,
                    &args.to_object_id,
                )
                .await?;

            let result = serde_json::json!({
                "deleted": true,
                "from": format!("{}:{}", args.from_object_type, args.from_object_id),
                "to": format!("{}:{}", args.to_object_type, args.to_object_id),
            });
            formatter.print_success(&result)
        }

        AssociationSubcommand::Types(args) => {
            let response: crate::api::common::ListResponse<crate::models::crm::AssociationType> =
                assoc_api
                    .list_types(&args.from_object_type, &args.to_object_type)
                    .await?;

            let result = serde_json::json!({
                "from_object_type": args.from_object_type,
                "to_object_type": args.to_object_type,
                "association_types": response.results,
            });
            formatter.print_success(&result)
        }
    }
}

/// Handle pipelines commands.
async fn handle_pipelines_command(
    cmd: cli::crm::PipelinesCommand,
    api_client: Arc<ApiClient>,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::PipelinesApi;
    use crate::cli::crm::PipelineSubcommand;
    use crate::models::crm::Pipeline;

    let pipelines_api = PipelinesApi::new(api_client);

    match cmd.command {
        PipelineSubcommand::List(args) => {
            let response: crate::api::common::ListResponse<Pipeline> =
                pipelines_api.list(&args.object_type).await?;

            let result = serde_json::json!({
                "object_type": args.object_type,
                "pipelines": response.results,
            });
            formatter.print_success(&result)
        }

        PipelineSubcommand::Get(args) => {
            let pipeline: Pipeline = pipelines_api
                .get(&args.object_type, &args.pipeline_id)
                .await?;
            formatter.print_success(&pipeline)
        }

        PipelineSubcommand::Stages(args) => {
            let pipeline: Pipeline = pipelines_api
                .get(&args.object_type, &args.pipeline_id)
                .await?;

            let result = serde_json::json!({
                "pipeline_id": args.pipeline_id,
                "object_type": args.object_type,
                "stages": pipeline.stages,
            });
            formatter.print_success(&result)
        }
    }
}

/// Handle owners commands.
async fn handle_owners_command(
    cmd: cli::crm::OwnersCommand,
    api_client: Arc<ApiClient>,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::OwnersApi;
    use crate::cli::crm::OwnerSubcommand;
    use crate::models::crm::Owner;

    let owners_api = OwnersApi::new(api_client);

    match cmd.command {
        OwnerSubcommand::List(args) => {
            use crate::api::common::{collect_pages, Page, MAX_PAGE_LIMIT};
            let max_items = if args.all {
                None
            } else {
                Some(u64::from(args.limit.max(1)))
            };
            let email = args.email.clone();
            let owners_api = &owners_api;
            let collected = collect_pages(
                max_items,
                args.after.clone(),
                MAX_PAGE_LIMIT,
                |size, after| {
                    let email = email.clone();
                    async move {
                        let resp: crate::api::common::ListResponse<Owner> = owners_api
                            .list(email.as_deref(), Some(size), after.as_deref())
                            .await?;
                        Ok(Page {
                            results: resp.results,
                            next_after: resp.paging.and_then(|p| p.next).map(|n| n.after),
                            total: None,
                        })
                    }
                },
            )
            .await?;

            let paging = crate::output::PagingInfo {
                has_more: collected.next_after.is_some(),
                next_cursor: collected.next_after,
                total: None,
            };
            formatter.print_list(&collected.results, Some(paging))
        }

        OwnerSubcommand::Get(args) => {
            let owner: Owner = owners_api.get(&args.id).await?;
            formatter.print_success(&owner)
        }
    }
}

// Helper functions for building properties

fn build_company_properties(
    args: &cli::crm::CompanyCreateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(name) = &args.name {
        properties.insert("name".to_string(), serde_json::Value::String(name.clone()));
    }
    if let Some(domain) = &args.domain {
        properties.insert(
            "domain".to_string(),
            serde_json::Value::String(domain.clone()),
        );
    }
    if let Some(industry) = &args.industry {
        properties.insert(
            "industry".to_string(),
            serde_json::Value::String(industry.clone()),
        );
    }
    if let Some(phone) = &args.phone {
        properties.insert(
            "phone".to_string(),
            serde_json::Value::String(phone.clone()),
        );
    }
    if let Some(city) = &args.city {
        properties.insert("city".to_string(), serde_json::Value::String(city.clone()));
    }
    if let Some(state) = &args.state {
        properties.insert(
            "state".to_string(),
            serde_json::Value::String(state.clone()),
        );
    }
    if let Some(country) = &args.country {
        properties.insert(
            "country".to_string(),
            serde_json::Value::String(country.clone()),
        );
    }

    Ok(properties)
}

fn build_company_update_properties(
    args: &cli::crm::CompanyUpdateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(name) = &args.name {
        properties.insert("name".to_string(), serde_json::Value::String(name.clone()));
    }
    if let Some(domain) = &args.domain {
        properties.insert(
            "domain".to_string(),
            serde_json::Value::String(domain.clone()),
        );
    }
    if let Some(industry) = &args.industry {
        properties.insert(
            "industry".to_string(),
            serde_json::Value::String(industry.clone()),
        );
    }
    if let Some(phone) = &args.phone {
        properties.insert(
            "phone".to_string(),
            serde_json::Value::String(phone.clone()),
        );
    }

    Ok(properties)
}

fn build_deal_properties(
    args: &cli::crm::DealCreateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(dealname) = &args.dealname {
        properties.insert(
            "dealname".to_string(),
            serde_json::Value::String(dealname.clone()),
        );
    }
    if let Some(amount) = &args.amount {
        properties.insert(
            "amount".to_string(),
            serde_json::Value::String(amount.clone()),
        );
    }
    if let Some(closedate) = &args.closedate {
        properties.insert(
            "closedate".to_string(),
            serde_json::Value::String(closedate.clone()),
        );
    }
    if let Some(pipeline) = &args.pipeline {
        properties.insert(
            "pipeline".to_string(),
            serde_json::Value::String(pipeline.clone()),
        );
    }
    if let Some(stage) = &args.stage {
        properties.insert(
            "dealstage".to_string(),
            serde_json::Value::String(stage.clone()),
        );
    }
    if let Some(owner) = &args.owner {
        properties.insert(
            "hubspot_owner_id".to_string(),
            serde_json::Value::String(owner.clone()),
        );
    }

    Ok(properties)
}

fn build_deal_update_properties(
    args: &cli::crm::DealUpdateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(dealname) = &args.dealname {
        properties.insert(
            "dealname".to_string(),
            serde_json::Value::String(dealname.clone()),
        );
    }
    if let Some(amount) = &args.amount {
        properties.insert(
            "amount".to_string(),
            serde_json::Value::String(amount.clone()),
        );
    }
    if let Some(closedate) = &args.closedate {
        properties.insert(
            "closedate".to_string(),
            serde_json::Value::String(closedate.clone()),
        );
    }
    if let Some(pipeline) = &args.pipeline {
        properties.insert(
            "pipeline".to_string(),
            serde_json::Value::String(pipeline.clone()),
        );
    }
    if let Some(stage) = &args.stage {
        properties.insert(
            "dealstage".to_string(),
            serde_json::Value::String(stage.clone()),
        );
    }

    Ok(properties)
}

fn build_ticket_properties(
    args: &cli::crm::TicketCreateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(subject) = &args.subject {
        properties.insert(
            "subject".to_string(),
            serde_json::Value::String(subject.clone()),
        );
    }
    if let Some(content) = &args.content {
        properties.insert(
            "content".to_string(),
            serde_json::Value::String(content.clone()),
        );
    }
    if let Some(priority) = &args.priority {
        properties.insert(
            "hs_ticket_priority".to_string(),
            serde_json::Value::String(priority.clone()),
        );
    }
    if let Some(pipeline) = &args.pipeline {
        properties.insert(
            "hs_pipeline".to_string(),
            serde_json::Value::String(pipeline.clone()),
        );
    }
    if let Some(stage) = &args.stage {
        properties.insert(
            "hs_pipeline_stage".to_string(),
            serde_json::Value::String(stage.clone()),
        );
    }
    if let Some(category) = &args.category {
        properties.insert(
            "hs_ticket_category".to_string(),
            serde_json::Value::String(category.clone()),
        );
    }
    if let Some(owner) = &args.owner {
        properties.insert(
            "hubspot_owner_id".to_string(),
            serde_json::Value::String(owner.clone()),
        );
    }

    Ok(properties)
}

fn build_ticket_update_properties(
    args: &cli::crm::TicketUpdateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(subject) = &args.subject {
        properties.insert(
            "subject".to_string(),
            serde_json::Value::String(subject.clone()),
        );
    }
    if let Some(content) = &args.content {
        properties.insert(
            "content".to_string(),
            serde_json::Value::String(content.clone()),
        );
    }
    if let Some(priority) = &args.priority {
        properties.insert(
            "hs_ticket_priority".to_string(),
            serde_json::Value::String(priority.clone()),
        );
    }
    if let Some(stage) = &args.stage {
        properties.insert(
            "hs_pipeline_stage".to_string(),
            serde_json::Value::String(stage.clone()),
        );
    }

    Ok(properties)
}

fn build_product_properties(
    args: &cli::crm::ProductCreateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(name) = &args.name {
        properties.insert("name".to_string(), serde_json::Value::String(name.clone()));
    }
    if let Some(description) = &args.description {
        properties.insert(
            "description".to_string(),
            serde_json::Value::String(description.clone()),
        );
    }
    if let Some(price) = &args.price {
        properties.insert(
            "price".to_string(),
            serde_json::Value::String(price.clone()),
        );
    }
    if let Some(sku) = &args.sku {
        properties.insert("hs_sku".to_string(), serde_json::Value::String(sku.clone()));
    }
    if let Some(cost) = &args.cost {
        properties.insert(
            "hs_cost_of_goods_sold".to_string(),
            serde_json::Value::String(cost.clone()),
        );
    }
    if let Some(billing_period) = &args.billing_period {
        properties.insert(
            "hs_recurring_billing_period".to_string(),
            serde_json::Value::String(billing_period.clone()),
        );
    }

    Ok(properties)
}

fn build_product_update_properties(
    args: &cli::crm::ProductUpdateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(name) = &args.name {
        properties.insert("name".to_string(), serde_json::Value::String(name.clone()));
    }
    if let Some(description) = &args.description {
        properties.insert(
            "description".to_string(),
            serde_json::Value::String(description.clone()),
        );
    }
    if let Some(price) = &args.price {
        properties.insert(
            "price".to_string(),
            serde_json::Value::String(price.clone()),
        );
    }
    if let Some(sku) = &args.sku {
        properties.insert("hs_sku".to_string(), serde_json::Value::String(sku.clone()));
    }

    Ok(properties)
}

fn build_quote_properties(
    args: &cli::crm::QuoteCreateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(title) = &args.title {
        properties.insert(
            "hs_title".to_string(),
            serde_json::Value::String(title.clone()),
        );
    }
    if let Some(expiration_date) = &args.expiration_date {
        properties.insert(
            "hs_expiration_date".to_string(),
            serde_json::Value::String(expiration_date.clone()),
        );
    }

    Ok(properties)
}

fn build_quote_update_properties(
    args: &cli::crm::QuoteUpdateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(title) = &args.title {
        properties.insert(
            "hs_title".to_string(),
            serde_json::Value::String(title.clone()),
        );
    }
    if let Some(status) = &args.status {
        properties.insert(
            "hs_status".to_string(),
            serde_json::Value::String(status.clone()),
        );
    }

    Ok(properties)
}

fn build_line_item_properties(
    args: &cli::crm::LineItemCreateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(name) = &args.name {
        properties.insert("name".to_string(), serde_json::Value::String(name.clone()));
    }
    if let Some(product_id) = &args.product_id {
        properties.insert(
            "hs_product_id".to_string(),
            serde_json::Value::String(product_id.clone()),
        );
    }
    properties.insert(
        "quantity".to_string(),
        serde_json::Value::String(args.quantity.clone()),
    );
    if let Some(price) = &args.price {
        properties.insert(
            "price".to_string(),
            serde_json::Value::String(price.clone()),
        );
    }
    if let Some(description) = &args.description {
        properties.insert(
            "description".to_string(),
            serde_json::Value::String(description.clone()),
        );
    }
    if let Some(discount) = &args.discount {
        properties.insert(
            "hs_discount_percentage".to_string(),
            serde_json::Value::String(discount.clone()),
        );
    }

    Ok(properties)
}

fn build_line_item_update_properties(
    args: &cli::crm::LineItemUpdateArgs,
) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut properties = serde_json::Map::new();

    if let Some(props_json) = &args.properties {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(props_json)
            .map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
            })
        })?;
        return Ok(parsed);
    }

    if let Some(name) = &args.name {
        properties.insert("name".to_string(), serde_json::Value::String(name.clone()));
    }
    if let Some(quantity) = &args.quantity {
        properties.insert(
            "quantity".to_string(),
            serde_json::Value::String(quantity.clone()),
        );
    }
    if let Some(price) = &args.price {
        properties.insert(
            "price".to_string(),
            serde_json::Value::String(price.clone()),
        );
    }
    if let Some(discount) = &args.discount {
        properties.insert(
            "hs_discount_percentage".to_string(),
            serde_json::Value::String(discount.clone()),
        );
    }

    Ok(properties)
}

/// Handle search command helper.
#[allow(clippy::too_many_arguments)]
async fn handle_search_command<T: serde::de::DeserializeOwned + serde::Serialize>(
    api: &crate::api::crm::CrmObjectApi,
    query: Option<String>,
    filter_groups_json: Option<String>,
    properties: Option<Vec<String>>,
    limit: u32,
    after: Option<String>,
    sort: Option<String>,
    all: bool,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::common::{FilterGroup, SearchRequest, Sort, SortDirection, MAX_SEARCH_RESULTS};

    let filter_groups = if let Some(fg_json) = filter_groups_json {
        let parsed: Vec<FilterGroup> = serde_json::from_str(&fg_json).map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: Some(e.line()),
                column: Some(e.column()),
            })
        })?;
        Some(parsed)
    } else {
        None
    };

    let sorts = sort.map(|s| {
        let (prop, dir) = if let Some(stripped) = s.strip_prefix('-') {
            (stripped.to_string(), SortDirection::Descending)
        } else {
            (s, SortDirection::Ascending)
        };
        vec![Sort {
            property_name: prop,
            direction: dir,
        }]
    });

    let request = SearchRequest {
        query,
        filter_groups,
        sorts,
        properties,
        limit: Some(limit.clamp(1, 100)),
        after,
    };

    if global.dry_run {
        let result = serde_json::json!({
            "dry_run": true,
            "action": "search",
            "object_type": api.object_type(),
            "query": request.query,
            "all": all,
            "limit": limit,
        });
        return formatter.print_success(&result);
    }

    let max_items = if all {
        MAX_SEARCH_RESULTS
    } else {
        u64::from(limit.max(1)).min(MAX_SEARCH_RESULTS)
    };
    let collected = api.search_collect::<T>(request, max_items).await?;

    let paging = crate::output::PagingInfo {
        has_more: collected.next_after.is_some(),
        next_cursor: collected.next_after,
        total: collected.total,
    };
    formatter.print_list(&collected.results, Some(paging))
}

/// Handle properties commands.
async fn handle_properties_command(
    cmd: cli::crm::PropertiesCommand,
    api_client: Arc<ApiClient>,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::PropertiesApi;
    use crate::cli::crm::PropertySubcommand;
    use crate::models::crm::Property;

    let props_api = PropertiesApi::new(api_client);

    match cmd.command {
        PropertySubcommand::List(args) => {
            let response: crate::api::common::ListResponse<Property> =
                props_api.list(&args.object_type).await?;
            formatter.print_success(&response.results)
        }
        PropertySubcommand::Get(args) => {
            let property: Property = props_api
                .get(&args.object_type, &args.property_name)
                .await?;
            formatter.print_success(&property)
        }
        PropertySubcommand::Create(_)
        | PropertySubcommand::Update(_)
        | PropertySubcommand::Delete(_) => Err(HubspotError::Unsupported {
            message: "Creating, updating and deleting properties is not implemented yet"
                .to_string(),
            suggestion: "Manage property definitions in HubSpot settings".to_string(),
        }),
    }
}

/// Handle discover commands.
async fn handle_discover_command(
    cmd: cli::discover::DiscoverCommand,
    api_client: Arc<ApiClient>,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::crm::{AssociationsApi, PipelinesApi, PropertiesApi};
    use crate::cli::discover::DiscoverSubcommand;
    use crate::models::crm::{AssociationType, Pipeline, Property};

    match cmd.command {
        DiscoverSubcommand::Objects => {
            let objects = serde_json::json!({
                "standard_objects": [
                    {"name": "contacts", "label": "Contacts", "object_type_id": "0-1"},
                    {"name": "companies", "label": "Companies", "object_type_id": "0-2"},
                    {"name": "deals", "label": "Deals", "object_type_id": "0-3"},
                    {"name": "tickets", "label": "Tickets", "object_type_id": "0-5"},
                    {"name": "products", "label": "Products", "object_type_id": "0-7"},
                    {"name": "quotes", "label": "Quotes", "object_type_id": "0-14"},
                    {"name": "line_items", "label": "Line Items", "object_type_id": "0-8"},
                    {"name": "calls", "label": "Calls", "object_type_id": "0-48"},
                    {"name": "emails", "label": "Emails", "object_type_id": "0-49"},
                    {"name": "meetings", "label": "Meetings", "object_type_id": "0-47"},
                    {"name": "notes", "label": "Notes", "object_type_id": "0-4"},
                    {"name": "tasks", "label": "Tasks", "object_type_id": "0-27"},
                ],
                "custom_objects": []
            });
            formatter.print_success(&objects)
        }

        DiscoverSubcommand::Properties(args) => {
            let props_api = PropertiesApi::new(api_client);
            let response: crate::api::common::ListResponse<Property> =
                props_api.list(&args.object_type).await?;

            let mut properties = response.results;

            if let Some(ref type_filter) = args.r#type {
                properties.retain(|p| &p.property_type == type_filter);
            }
            if let Some(ref group_filter) = args.group {
                properties.retain(|p| &p.group_name == group_filter);
            }
            if args.custom_only {
                properties.retain(|p| !p.name.starts_with("hs_"));
            }

            let result = serde_json::json!({
                "object_type": args.object_type,
                "count": properties.len(),
                "properties": properties,
            });
            formatter.print_success(&result)
        }

        DiscoverSubcommand::Associations(args) => {
            let assoc_api = AssociationsApi::new(api_client);
            let response: crate::api::common::ListResponse<AssociationType> = assoc_api
                .list_types(&args.from_object_type, &args.to_object_type)
                .await?;

            let result = serde_json::json!({
                "from_object_type": args.from_object_type,
                "to_object_type": args.to_object_type,
                "association_types": response.results,
            });
            formatter.print_success(&result)
        }

        DiscoverSubcommand::RateLimits => {
            // Daily usage for private apps; the response headers of this
            // call also carry the current rolling-window limits.
            let usage: serde_json::Value = api_client
                .get("/account-info/v3/api-usage/daily/private-apps")
                .await?;
            let info = api_client.get_rate_limit_info().await;
            let settings = api_client.settings();
            let result = serde_json::json!({
                "daily_usage": usage,
                "headers": info,
                "client_throttle": {
                    "requests_per_second": settings.rate_limit_per_second,
                    "burst": settings.rate_limit_burst,
                    "max_retries": settings.max_retries,
                },
            });
            formatter.print_success(&result)
        }

        DiscoverSubcommand::Scopes => {
            let result = serde_json::json!({
                "note": "Scope information requires an API call to verify",
                "common_scopes": [
                    {"name": "crm.objects.contacts.read", "description": "Read contacts"},
                    {"name": "crm.objects.contacts.write", "description": "Write contacts"},
                    {"name": "crm.objects.companies.read", "description": "Read companies"},
                    {"name": "crm.objects.companies.write", "description": "Write companies"},
                    {"name": "crm.objects.deals.read", "description": "Read deals"},
                    {"name": "crm.objects.deals.write", "description": "Write deals"},
                ]
            });
            formatter.print_success(&result)
        }

        DiscoverSubcommand::Pipelines(args) => {
            let pipelines_api = PipelinesApi::new(api_client);
            let response: crate::api::common::ListResponse<Pipeline> =
                pipelines_api.list(&args.object_type).await?;

            let result = serde_json::json!({
                "object_type": args.object_type,
                "pipelines": response.results,
            });
            formatter.print_success(&result)
        }

        DiscoverSubcommand::Account => {
            let account: serde_json::Value = api_client.get("/account-info/v3/details").await?;
            formatter.print_success(&account)
        }
    }
}

/// Handle config commands.
async fn handle_config_command(
    cmd: cli::config_cmd::ConfigCommand,
    settings: &config::Settings,
    profile: &config::ProfileSettings,
    formatter: &Formatter,
) -> Result<()> {
    use crate::cli::config_cmd::ConfigSubcommand;

    match cmd.command {
        ConfigSubcommand::Show => {
            let config = serde_json::json!({
                "default_profile": settings.default_profile,
                "output_format": format!("{}", settings.output.format),
                "cache_enabled": settings.cache.enabled,
                "cache_dir": settings.cache_dir().display().to_string(),
                "api_base_url": settings.api.base_url,
                "api_timeout_seconds": settings.api.timeout_seconds,
                "profiles": settings.profiles.keys().collect::<Vec<_>>(),
            });
            formatter.print_success(&config)
        }

        ConfigSubcommand::Init => {
            let created = crate::config::init_config()?;
            let config_file = config::Settings::config_file();
            let result = serde_json::json!({
                "created": created,
                "config_file": config_file.display().to_string(),
                "message": if created {
                    "Configuration file created"
                } else {
                    "Configuration file already exists"
                }
            });
            formatter.print_success(&result)
        }

        ConfigSubcommand::Path => {
            let result = serde_json::json!({
                "config_dir": config::Settings::config_dir().display().to_string(),
                "config_file": config::Settings::config_file().display().to_string(),
                "cache_dir": settings.cache_dir().display().to_string(),
            });
            formatter.print_success(&result)
        }

        ConfigSubcommand::Get(args) => {
            let value = match args.key.as_str() {
                "output" => Some(format!("{}", settings.output.format)),
                "cache_enabled" => Some(settings.cache.enabled.to_string()),
                "api_base_url" => Some(settings.api.base_url.clone()),
                "timeout" => Some(settings.api.timeout_seconds.to_string()),
                "profile" => Some(settings.default_profile.clone()),
                _ => None,
            };

            let result = serde_json::json!({
                "key": args.key,
                "value": value,
                "found": value.is_some(),
            });
            formatter.print_success(&result)
        }

        ConfigSubcommand::Set(_args) => Err(HubspotError::Unsupported {
            message: "config set is not implemented yet".to_string(),
            suggestion: format!(
                "Edit {} directly (run 'hubspot config init' to create it)",
                config::Settings::config_file().display()
            ),
        }),

        ConfigSubcommand::Reset(_args) => Err(HubspotError::Unsupported {
            message: "config reset is not implemented yet".to_string(),
            suggestion: format!(
                "Delete {} and run 'hubspot config init'",
                config::Settings::config_file().display()
            ),
        }),

        ConfigSubcommand::ClearCache(args) => {
            if args.all_accounts {
                // Clear cache for ALL accounts
                crate::cache::clear_all_accounts(&settings.cache)?;
                let accounts = crate::cache::list_cached_accounts(&settings.cache)?;
                let result = serde_json::json!({
                    "cleared": "all_accounts",
                    "message": "Cache cleared for all accounts",
                    "remaining_accounts": accounts,
                });
                formatter.print_success(&result)
            } else if args.all || (!args.metadata && !args.objects) {
                // Clear cache for current account only
                let account_token = profile.get_access_token();
                let cache = CacheManager::new(
                    settings.cache.clone(),
                    account_token
                        .as_ref()
                        .map(secrecy::ExposeSecret::expose_secret),
                )?;
                cache.clear().await?;
                let result = serde_json::json!({
                    "cleared": "current_account",
                    "account_id": cache.account_id(),
                    "message": "Cache cleared for current account"
                });
                formatter.print_success(&result)
            } else {
                use crate::cache::CacheCategory;
                let account_token = profile.get_access_token();
                let cache = CacheManager::new(
                    settings.cache.clone(),
                    account_token
                        .as_ref()
                        .map(secrecy::ExposeSecret::expose_secret),
                )?;
                let mut cleared = Vec::new();
                if args.metadata {
                    cache.clear_category(CacheCategory::Metadata).await?;
                    cleared.push("metadata");
                }
                if args.objects {
                    cache.clear_category(CacheCategory::Objects).await?;
                    cache.clear_category(CacheCategory::Search).await?;
                    cleared.push("objects");
                }
                let result = serde_json::json!({
                    "cleared": cleared,
                    "account_id": cache.account_id(),
                });
                formatter.print_success(&result)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Shared command helpers
// ---------------------------------------------------------------------------

/// Options shared by every `list` command.
struct ListOpts {
    limit: u32,
    after: Option<String>,
    properties: Option<Vec<String>>,
    archived: bool,
    all: bool,
}

/// List objects: one page for `--limit <= 100`, several pages for larger
/// limits, every page for `--all`.
async fn run_list(
    api: &CrmObjectApi,
    opts: ListOpts,
    action: &str,
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::common::ListParams;
    use crate::models::crm::CrmObject;

    if global.dry_run {
        let result = serde_json::json!({
            "dry_run": true,
            "action": action,
            "params": {
                "limit": opts.limit,
                "after": opts.after,
                "properties": opts.properties,
                "archived": opts.archived,
                "all": opts.all,
            }
        });
        return formatter.print_success(&result);
    }

    let mut params = ListParams::new().archived(opts.archived);
    if let Some(cursor) = opts.after {
        params = params.after(cursor);
    }
    if let Some(props) = opts.properties {
        params = params.properties(props);
    }
    let max_items = if opts.all {
        None
    } else {
        Some(u64::from(opts.limit.max(1)))
    };

    let collected = api.list_collect::<CrmObject>(params, max_items).await?;
    let paging = crate::output::PagingInfo {
        has_more: collected.next_after.is_some(),
        next_cursor: collected.next_after,
        total: None,
    };
    formatter.print_list(&collected.results, Some(paging))
}

/// Read a JSON argument: inline text, `@path` to read a file, or `-` for stdin.
fn read_json_arg(value: &str) -> Result<String> {
    use std::io::Read;
    if value == "-" {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf)?;
        Ok(buf)
    } else if let Some(path) = value.strip_prefix('@') {
        std::fs::read_to_string(path).map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidArgument {
                argument: "inputs".to_string(),
                value: value.to_string(),
                message: format!("cannot read file: {}", e),
                suggestion: "Pass inline JSON, @path/to/file.json, or - to read stdin".to_string(),
            })
        })
    } else {
        Ok(value.to_string())
    }
}

/// Run a chunked batch operation and print its report. Exits non-zero when
/// any input failed (the report on stdout says which).
async fn run_batch(
    api: &CrmObjectApi,
    op: BatchOp,
    inputs: Vec<serde_json::Value>,
    formatter: &Formatter,
) -> Result<()> {
    let report = api.batch_chunked(op, inputs).await?;
    formatter.print_envelope(report.num_errors == 0, &report, None)?;
    match report.into_error() {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Batch read by ID (any number of IDs; chunked by 100).
async fn run_batch_read(
    api: &CrmObjectApi,
    ids: Vec<String>,
    properties: Option<Vec<String>>,
    formatter: &Formatter,
) -> Result<()> {
    let ids: Vec<String> = ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect();
    if ids.is_empty() {
        return Err(HubspotError::Validation(
            crate::error::ValidationError::MissingArgument {
                argument: "ids".to_string(),
                suggestion: "Pass one or more IDs, e.g. --ids 101,102".to_string(),
            },
        ));
    }
    let inputs = ids
        .into_iter()
        .map(|id| serde_json::json!({ "id": id }))
        .collect();
    run_batch(
        api,
        BatchOp::Read {
            properties: properties.unwrap_or_default(),
        },
        inputs,
        formatter,
    )
    .await
}

/// Merge two records of the same type.
async fn run_merge(
    api: &CrmObjectApi,
    primary: &str,
    secondary: &str,
    formatter: &Formatter,
) -> Result<()> {
    if primary == secondary {
        return Err(HubspotError::Validation(
            crate::error::ValidationError::InvalidArgument {
                argument: "secondary".to_string(),
                value: secondary.to_string(),
                message: "cannot merge a record into itself".to_string(),
                suggestion: "Pass two different record IDs".to_string(),
            },
        ));
    }
    let merged: serde_json::Value = api.merge(primary, secondary).await?;
    formatter.print_success(&merged)
}

/// Ask for confirmation before deleting when a person is at the terminal.
/// Non-interactive runs (pipes, agents, CI) and `--yes` skip the prompt.
fn confirm_delete(id: &str, yes: bool, global: &cli::GlobalOptions) -> Result<()> {
    use std::io::{BufRead, IsTerminal, Write};
    if yes || global.dry_run || !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal()
    {
        return Ok(());
    }
    eprint!("Delete (archive) record {}? [y/N] ", id);
    let _ = std::io::stderr().flush();
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    if matches!(answer.trim().to_lowercase().as_str(), "y" | "yes") {
        Ok(())
    } else {
        Err(HubspotError::Aborted {
            message: format!("Deletion of {} cancelled", id),
        })
    }
}

/// Parse `--associate TYPE:ID` flags before anything is created.
fn parse_associate_flags(flags: Option<&[String]>) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for flag in flags.unwrap_or_default() {
        match flag.split_once(':') {
            Some((t, id)) if !t.trim().is_empty() && !id.trim().is_empty() => {
                out.push((t.trim().to_string(), id.trim().to_string()))
            }
            _ => {
                return Err(HubspotError::Validation(
                    crate::error::ValidationError::InvalidArgument {
                        argument: "associate".to_string(),
                        value: flag.clone(),
                        message: "expected TYPE:ID".to_string(),
                        suggestion: "Example: --associate companies:12345".to_string(),
                    },
                ))
            }
        }
    }
    Ok(out)
}

/// Print a created record, first creating any requested default
/// associations. If an association fails, the record (with per-association
/// results) is still printed and the command exits non-zero.
async fn finish_create(
    api_client: &Arc<ApiClient>,
    object_type: &str,
    created: crate::models::crm::CrmObject,
    associations: Vec<(String, String)>,
    formatter: &Formatter,
) -> Result<()> {
    if associations.is_empty() {
        return formatter.print_success(&created);
    }

    let assoc_api = crate::api::crm::AssociationsApi::new(api_client.clone());
    let mut results = Vec::new();
    let mut failed = 0usize;
    for (to_type, to_id) in &associations {
        match assoc_api
            .create(object_type, &created.id, to_type, to_id, None)
            .await
        {
            Ok(()) => results.push(serde_json::json!({
                "to": format!("{}:{}", to_type, to_id),
                "status": "ok",
            })),
            Err(e) => {
                failed += 1;
                results.push(serde_json::json!({
                    "to": format!("{}:{}", to_type, to_id),
                    "status": "failed",
                    "error": ErrorResponse::from_error(&e).error,
                }));
            }
        }
    }

    let mut value = serde_json::to_value(&created)
        .map_err(|e| HubspotError::Io(std::io::Error::other(e.to_string())))?;
    if let Some(obj) = value.as_object_mut() {
        obj.insert(
            "associations_created".to_string(),
            serde_json::Value::Array(results),
        );
    }
    formatter.print_envelope(failed == 0, &value, None)?;
    if failed > 0 {
        return Err(HubspotError::PartialFailure {
            message: format!(
                "Record {} was created but {} of {} associations failed",
                created.id,
                failed,
                associations.len()
            ),
            failed,
            total: associations.len(),
        });
    }
    Ok(())
}
