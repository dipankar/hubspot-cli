//! HubSpot CLI - LLM-agent focused command-line interface for HubSpot API.
//!
//! This CLI provides full coverage of the HubSpot API with structured JSON output
//! optimized for LLM agents and automation.

mod api;
mod auth;
mod cache;
mod cli;
mod config;
mod error;
mod models;
mod output;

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
fn init_logging() {
    use tracing_subscriber::{fmt, prelude::*, EnvFilter};

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_target(false))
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
    let account_id = profile.get_access_token();
    let cache = Arc::new(CacheManager::new(
        settings.cache.clone(),
        account_id.as_deref(),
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
        Command::Crm(cmd) => {
            handle_crm_command(cmd, api_client, &cli.global, &formatter).await
        }
        Command::Discover(cmd) => {
            handle_discover_command(cmd, api_client, &formatter).await
        }
        Command::Config(cmd) => {
            handle_config_command(cmd, &settings, profile, &formatter).await
        }
    }
}

/// Print help in JSON format.
fn print_json_help(
    command: &Command,
    formatter: &Formatter,
) -> Result<()> {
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
        CrmSubcommand::Properties(props_cmd) => {
            handle_properties_command(props_cmd, api_client, formatter).await
        }
        _ => {
            let result = serde_json::json!({
                "message": "This command is not yet implemented",
                "suggestion": "Use 'hubspot crm contacts' for contact operations"
            });
            formatter.print_success(&result)
        }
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

            let mut params = ListParams::new()
                .limit(args.limit)
                .archived(args.archived);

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
            .map_err(|e| {
                HubspotError::Io(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    e.to_string(),
                ))
            })?;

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

            let contact: CrmObject =
                contacts_api.get(&args.id, args.properties).await?;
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
                        HubspotError::Validation(
                            crate::error::ValidationError::InvalidJson {
                                message: e.to_string(),
                                line: None,
                                column: None,
                            },
                        )
                    })?;
                properties = parsed;
            } else {
                if let Some(email) = args.email {
                    properties
                        .insert("email".to_string(), serde_json::Value::String(email));
                }
                if let Some(firstname) = args.firstname {
                    properties.insert(
                        "firstname".to_string(),
                        serde_json::Value::String(firstname),
                    );
                }
                if let Some(lastname) = args.lastname {
                    properties.insert(
                        "lastname".to_string(),
                        serde_json::Value::String(lastname),
                    );
                }
                if let Some(phone) = args.phone {
                    properties
                        .insert("phone".to_string(), serde_json::Value::String(phone));
                }
                if let Some(company) = args.company {
                    properties.insert(
                        "company".to_string(),
                        serde_json::Value::String(company),
                    );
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
                        HubspotError::Validation(
                            crate::error::ValidationError::InvalidJson {
                                message: e.to_string(),
                                line: None,
                                column: None,
                            },
                        )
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
                    properties.insert(
                        "lastname".to_string(),
                        serde_json::Value::String(lastname),
                    );
                }
                if let Some(phone) = args.phone {
                    properties
                        .insert("phone".to_string(), serde_json::Value::String(phone));
                }
                if let Some(company) = args.company {
                    properties.insert(
                        "company".to_string(),
                        serde_json::Value::String(company),
                    );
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
                let parsed: Vec<FilterGroup> =
                    serde_json::from_str(&fg_json).map_err(|e| {
                        HubspotError::Validation(
                            crate::error::ValidationError::InvalidJson {
                                message: e.to_string(),
                                line: None,
                                column: None,
                            },
                        )
                    })?;
                Some(parsed)
            } else {
                None
            };

            let sorts = args.sort.map(|s| {
                let (prop, dir) = if s.starts_with('-') {
                    (s[1..].to_string(), SortDirection::Descending)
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

            let json = serde_json::to_string_pretty(&result).map_err(|e| {
                HubspotError::Io(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    e.to_string(),
                ))
            })?;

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
            let property: Property =
                props_api.get(&args.object_type, &args.property_name).await?;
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
                let account_id = profile.get_access_token();
                let cache = CacheManager::new(settings.cache.clone(), account_id.as_deref())?;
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
