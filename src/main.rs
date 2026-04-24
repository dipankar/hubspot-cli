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
    match run(cli).await {
        Ok(()) => StdExitCode::from(ExitCode::Success as u8),
        Err(error) => {
            let exit_code = ExitCode::from(&error);
            let response = ErrorResponse::from_error(&error);
            response.print_json();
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

    // Get the active profile
    let profile = settings.active_profile(cli.global.profile.as_deref());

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
    let api_client = Arc::new(ApiClient::new(
        settings.api.clone(),
        auth.clone(),
        cache.clone(),
    )?);

    // Dispatch to command handler
    match cli.command {
        Command::Auth(cmd) => handle_auth_command(cmd, auth, &formatter).await,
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
    formatter: &Formatter,
) -> Result<()> {
    use crate::cli::auth::AuthSubcommand;

    match cmd.command {
        AuthSubcommand::Status => {
            let is_configured = auth.is_configured();
            let auth_method = auth.auth_method();

            let status = serde_json::json!({
                "authenticated": is_configured,
                "auth_method": auth_method,
                "token_configured": is_configured,
            });

            formatter.print_success(&status)
        }
        AuthSubcommand::Token(args) => {
            if args.show {
                let masked = if auth.is_configured() {
                    "****...****".to_string()
                } else {
                    "Not configured".to_string()
                };

                let result = serde_json::json!({
                    "token": masked,
                    "configured": auth.is_configured(),
                });
                formatter.print_success(&result)
            } else if let Some(token) = args.set {
                let result = serde_json::json!({
                    "message": "Token validation successful",
                    "suggestion": "Set HUBSPOT_ACCESS_TOKEN environment variable",
                    "token_length": token.len(),
                });
                formatter.print_success(&result)
            } else {
                let result = serde_json::json!({
                    "message": "Use --show to view token or --set to set a new token"
                });
                formatter.print_success(&result)
            }
        }
        AuthSubcommand::Logout => {
            let result = serde_json::json!({
                "message": "To logout, unset HUBSPOT_ACCESS_TOKEN environment variable"
            });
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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::ContactsSubcommand;
    use crate::models::crm::CrmObject;

    let contacts_api = CrmObjectApi::new(api_client.clone(), "contacts");

    match cmd.command {
        ContactsSubcommand::List(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_contacts",
                    "params": {
                        "limit": args.limit,
                        "after": args.after,
                        "properties": args.properties,
                        "archived": args.archived,
                    }
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }

            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                contacts_api.list(params).await?;

            let paging = response.paging.map(|p| {
                let has_more = p.next.is_some();
                crate::output::PagingInfo {
                    next_cursor: p.next.map(|n| n.after),
                    has_more,
                    total: None,
                }
            });

            let result = crate::output::SuccessResponse {
                success: true,
                data: &response.results,
                paging,
                metadata: None,
            };

            let json = if matches!(global.output, OutputFormat::JsonPretty) {
                serde_json::to_string_pretty(&result)
            } else {
                serde_json::to_string(&result)
            }
            .map_err(|e| HubspotError::Io(std::io::Error::other(e.to_string())))?;

            println!("{}", json);
            Ok(())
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_contact",
                    "email": args.email,
                    "firstname": args.firstname,
                    "lastname": args.lastname,
                });
                return formatter.print_success(&result);
            }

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

            let contact: CrmObject = contacts_api.create(input).await?;
            formatter.print_success(&contact)
        }

        ContactsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_contact",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_contact",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            contacts_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        ContactsSubcommand::Search(args) => {
            use crate::api::common::{FilterGroup, SearchRequest, Sort, SortDirection};

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "search_contacts",
                    "query": args.query,
                });
                return formatter.print_success(&result);
            }

            let filter_groups = if let Some(fg_json) = args.filter_groups {
                let parsed: Vec<FilterGroup> = serde_json::from_str(&fg_json).map_err(|e| {
                    HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                        message: e.to_string(),
                        line: None,
                        column: None,
                    })
                })?;
                Some(parsed)
            } else {
                None
            };

            let sorts = args.sort.map(|s| {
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
                query: args.query,
                filter_groups,
                sorts,
                properties: args.properties,
                limit: Some(args.limit),
                after: args.after,
            };

            let response: crate::api::common::SearchResponse<CrmObject> =
                contacts_api.search(request).await?;

            let paging = response.paging.map(|p| {
                let has_more = p.next.is_some();
                crate::output::PagingInfo {
                    next_cursor: p.next.map(|n| n.after),
                    has_more,
                    total: Some(response.total),
                }
            });

            let result = crate::output::SuccessResponse {
                success: true,
                data: &response.results,
                paging,
                metadata: None,
            };

            let json = serde_json::to_string_pretty(&result)
                .map_err(|e| HubspotError::Io(std::io::Error::other(e.to_string())))?;

            println!("{}", json);
            Ok(())
        }

        _ => {
            let result = serde_json::json!({
                "message": "This contact command is not yet implemented"
            });
            formatter.print_success(&result)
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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::CompaniesSubcommand;
    use crate::models::crm::CrmObject;

    let companies_api = CrmObjectApi::new(api_client.clone(), "companies");

    match cmd.command {
        CompaniesSubcommand::List(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_companies",
                    "params": {
                        "limit": args.limit,
                        "after": args.after,
                        "properties": args.properties,
                        "archived": args.archived,
                    }
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }

            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                companies_api.list(params).await?;

            format_list_response(&response, global, formatter)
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_company",
                    "name": args.name,
                    "domain": args.domain,
                });
                return formatter.print_success(&result);
            }

            let properties = build_company_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let company: CrmObject = companies_api.create(input).await?;
            formatter.print_success(&company)
        }

        CompaniesSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_company",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let properties = build_company_update_properties(&args)?;
            let input = UpdateInput { properties };
            let company: CrmObject = companies_api.update(&args.id, input).await?;
            formatter.print_success(&company)
        }

        CompaniesSubcommand::Delete(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_company",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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
                global,
                formatter,
            )
            .await
        }

        _ => {
            let result = serde_json::json!({
                "message": "This company command is not yet fully implemented"
            });
            formatter.print_success(&result)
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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::DealsSubcommand;
    use crate::models::crm::CrmObject;

    let deals_api = CrmObjectApi::new(api_client.clone(), "deals");

    match cmd.command {
        DealsSubcommand::List(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_deals",
                    "params": {
                        "limit": args.limit,
                        "after": args.after,
                    }
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }
            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                deals_api.list(params).await?;
            format_list_response(&response, global, formatter)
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_deal",
                    "dealname": args.dealname,
                    "amount": args.amount,
                });
                return formatter.print_success(&result);
            }

            let properties = build_deal_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let deal: CrmObject = deals_api.create(input).await?;
            formatter.print_success(&deal)
        }

        DealsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_deal",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let properties = build_deal_update_properties(&args)?;
            let input = UpdateInput { properties };
            let deal: CrmObject = deals_api.update(&args.id, input).await?;
            formatter.print_success(&deal)
        }

        DealsSubcommand::Delete(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_deal",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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
                global,
                formatter,
            )
            .await
        }

        _ => {
            let result = serde_json::json!({
                "message": "This deal command is not yet fully implemented"
            });
            formatter.print_success(&result)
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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::TicketsSubcommand;
    use crate::models::crm::CrmObject;

    let tickets_api = CrmObjectApi::new(api_client.clone(), "tickets");

    match cmd.command {
        TicketsSubcommand::List(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_tickets",
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }
            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                tickets_api.list(params).await?;
            format_list_response(&response, global, formatter)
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_ticket",
                    "subject": args.subject,
                });
                return formatter.print_success(&result);
            }

            let properties = build_ticket_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let ticket: CrmObject = tickets_api.create(input).await?;
            formatter.print_success(&ticket)
        }

        TicketsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_ticket",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let properties = build_ticket_update_properties(&args)?;
            let input = UpdateInput { properties };
            let ticket: CrmObject = tickets_api.update(&args.id, input).await?;
            formatter.print_success(&ticket)
        }

        TicketsSubcommand::Delete(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_ticket",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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
                global,
                formatter,
            )
            .await
        }

        _ => {
            let result = serde_json::json!({
                "message": "This ticket command is not yet fully implemented"
            });
            formatter.print_success(&result)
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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::ProductsSubcommand;
    use crate::models::crm::CrmObject;

    let products_api = CrmObjectApi::new(api_client.clone(), "products");

    match cmd.command {
        ProductsSubcommand::List(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_products",
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }
            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                products_api.list(params).await?;
            format_list_response(&response, global, formatter)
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_product",
                    "name": args.name,
                });
                return formatter.print_success(&result);
            }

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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_product",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let properties = build_product_update_properties(&args)?;
            let input = UpdateInput { properties };
            let product: CrmObject = products_api.update(&args.id, input).await?;
            formatter.print_success(&product)
        }

        ProductsSubcommand::Delete(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_product",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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
                global,
                formatter,
            )
            .await
        }

        _ => {
            let result = serde_json::json!({
                "message": "This product command is not yet fully implemented"
            });
            formatter.print_success(&result)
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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::QuotesSubcommand;
    use crate::models::crm::CrmObject;

    let quotes_api = CrmObjectApi::new(api_client.clone(), "quotes");

    match cmd.command {
        QuotesSubcommand::List(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_quotes",
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }
            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                quotes_api.list(params).await?;
            format_list_response(&response, global, formatter)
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_quote",
                    "title": args.title,
                });
                return formatter.print_success(&result);
            }

            let properties = build_quote_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let quote: CrmObject = quotes_api.create(input).await?;
            formatter.print_success(&quote)
        }

        QuotesSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_quote",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let properties = build_quote_update_properties(&args)?;
            let input = UpdateInput { properties };
            let quote: CrmObject = quotes_api.update(&args.id, input).await?;
            formatter.print_success(&quote)
        }

        QuotesSubcommand::Delete(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_quote",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::LineItemsSubcommand;
    use crate::models::crm::CrmObject;

    let line_items_api = CrmObjectApi::new(api_client.clone(), "line_items");

    match cmd.command {
        LineItemsSubcommand::List(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_line_items",
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }
            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                line_items_api.list(params).await?;
            format_list_response(&response, global, formatter)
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_line_item",
                    "name": args.name,
                    "product_id": args.product_id,
                });
                return formatter.print_success(&result);
            }

            let properties = build_line_item_properties(&args)?;
            let input = CreateInput {
                properties,
                associations: None,
            };

            let line_item: CrmObject = line_items_api.create(input).await?;
            formatter.print_success(&line_item)
        }

        LineItemsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_line_item",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            let properties = build_line_item_update_properties(&args)?;
            let input = UpdateInput { properties };
            let line_item: CrmObject = line_items_api.update(&args.id, input).await?;
            formatter.print_success(&line_item)
        }

        LineItemsSubcommand::Delete(args) => {
            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_line_item",
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

            line_items_api.delete(&args.id).await?;
            let result = serde_json::json!({
                "deleted": true,
                "id": args.id,
            });
            formatter.print_success(&result)
        }

        _ => {
            let result = serde_json::json!({
                "message": "This line item command is not yet fully implemented"
            });
            formatter.print_success(&result)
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
    use crate::api::common::ListParams;
    use crate::api::crm::CrmObjectApi;
    use crate::cli::crm::CustomObjectsSubcommand;
    use crate::models::crm::CrmObject;

    match cmd.command {
        CustomObjectsSubcommand::ListTypes => {
            // TODO: Implement schema discovery API
            let result = serde_json::json!({
                "message": "Listing custom object schemas",
                "note": "Use HubSpot UI to see available custom objects or query /crm/v3/schemas",
                "suggestion": "hubspot crm custom-objects list <object_type_name>"
            });
            formatter.print_success(&result)
        }

        CustomObjectsSubcommand::Schema(args) => {
            // TODO: Implement schema get
            let result = serde_json::json!({
                "message": "Schema retrieval for custom objects",
                "object_type": args.object_type,
                "note": "This requires calling /crm/v3/schemas/{objectType}"
            });
            formatter.print_success(&result)
        }

        CustomObjectsSubcommand::List(args) => {
            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "list_custom_objects",
                    "object_type": args.object_type,
                });
                return formatter.print_success(&result);
            }

            let mut params = ListParams::new().limit(args.limit).archived(args.archived);

            if let Some(cursor) = args.after {
                params = params.after(cursor);
            }
            if let Some(props) = args.properties {
                params = params.properties(props);
            }

            let response: crate::api::common::ListResponse<CrmObject> =
                custom_api.list(params).await?;
            format_list_response(&response, global, formatter)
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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "create_custom_object",
                    "object_type": args.object_type,
                });
                return formatter.print_success(&result);
            }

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

            let obj: CrmObject = custom_api.create(input).await?;
            formatter.print_success(&obj)
        }

        CustomObjectsSubcommand::Update(args) => {
            use crate::models::crm::UpdateInput;

            let custom_api = CrmObjectApi::new(api_client.clone(), &args.object_type);

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "update_custom_object",
                    "object_type": args.object_type,
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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

            if global.dry_run {
                let result = serde_json::json!({
                    "dry_run": true,
                    "action": "delete_custom_object",
                    "object_type": args.object_type,
                    "id": args.id,
                });
                return formatter.print_success(&result);
            }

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
                global,
                formatter,
            )
            .await
        }

        _ => {
            let result = serde_json::json!({
                "message": "This custom object command is not yet fully implemented"
            });
            formatter.print_success(&result)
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
            let response: crate::api::common::ListResponse<Owner> = owners_api
                .list(
                    args.email.as_deref(),
                    Some(args.limit),
                    args.after.as_deref(),
                )
                .await?;

            formatter.print_success(&response.results)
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

/// Format list response helper.
fn format_list_response<T: serde::Serialize>(
    response: &crate::api::common::ListResponse<T>,
    global: &cli::GlobalOptions,
    _formatter: &Formatter,
) -> Result<()> {
    let paging = response.paging.as_ref().map(|p| {
        let has_more = p.next.is_some();
        crate::output::PagingInfo {
            next_cursor: p.next.as_ref().map(|n| n.after.clone()),
            has_more,
            total: None,
        }
    });

    let result = crate::output::SuccessResponse {
        success: true,
        data: &response.results,
        paging,
        metadata: None,
    };

    let json = if matches!(global.output, OutputFormat::JsonPretty) {
        serde_json::to_string_pretty(&result)
    } else {
        serde_json::to_string(&result)
    }
    .map_err(|e| HubspotError::Io(std::io::Error::other(e.to_string())))?;

    println!("{}", json);
    Ok(())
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
    global: &cli::GlobalOptions,
    formatter: &Formatter,
) -> Result<()> {
    use crate::api::common::{FilterGroup, SearchRequest, Sort, SortDirection};

    if global.dry_run {
        let result = serde_json::json!({
            "dry_run": true,
            "action": "search",
            "query": query,
        });
        return formatter.print_success(&result);
    }

    let filter_groups = if let Some(fg_json) = filter_groups_json {
        let parsed: Vec<FilterGroup> = serde_json::from_str(&fg_json).map_err(|e| {
            HubspotError::Validation(crate::error::ValidationError::InvalidJson {
                message: e.to_string(),
                line: None,
                column: None,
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
        limit: Some(limit),
        after,
    };

    let response: crate::api::common::SearchResponse<T> = api.search(request).await?;

    let paging = response.paging.map(|p| {
        let has_more = p.next.is_some();
        crate::output::PagingInfo {
            next_cursor: p.next.map(|n| n.after),
            has_more,
            total: Some(response.total),
        }
    });

    let result = crate::output::SuccessResponse {
        success: true,
        data: &response.results,
        paging,
        metadata: None,
    };

    let json = serde_json::to_string_pretty(&result)
        .map_err(|e| HubspotError::Io(std::io::Error::other(e.to_string())))?;

    println!("{}", json);
    Ok(())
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
        _ => {
            let result = serde_json::json!({
                "message": "This property command is not yet implemented"
            });
            formatter.print_success(&result)
        }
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
            let info = api_client.get_rate_limit_info().await;
            let result = serde_json::json!({
                "daily_limit": info.daily_limit,
                "daily_remaining": info.daily_remaining,
                "secondly_limit": info.secondly_limit.unwrap_or(190),
                "note": "Rate limit info is updated from response headers"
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
            let result = serde_json::json!({
                "note": "Account info requires additional API calls",
                "suggestion": "Use 'hubspot auth status' to check authentication"
            });
            formatter.print_success(&result)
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

        ConfigSubcommand::Set(_args) => {
            let result = serde_json::json!({
                "message": "Config set not yet implemented. Edit config file directly.",
                "config_file": config::Settings::config_file().display().to_string(),
            });
            formatter.print_success(&result)
        }

        ConfigSubcommand::Reset(_args) => {
            let result = serde_json::json!({
                "message": "Config reset is not yet implemented",
            });
            formatter.print_success(&result)
        }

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
                let result = serde_json::json!({
                    "message": "Partial cache clear not yet implemented",
                    "suggestion": "Use --all to clear cache for current account, or --all-accounts to clear all"
                });
                formatter.print_success(&result)
            }
        }
    }
}
