//! Root CLI application structure.
//!
//! This module defines the complete command hierarchy for the HubSpot CLI.
//! The CLI follows the pattern: `hubspot <domain> <object> <action>`

use clap::{Parser, Subcommand};

use super::auth::AuthCommand;
use super::config_cmd::ConfigCommand;
use super::crm::CrmCommand;
use super::discover::DiscoverCommand;
use super::global::GlobalOptions;
use super::mcp::McpCommand;
use super::skill::SkillInstallCommand;

/// HubSpot CLI - LLM-agent focused command-line interface for the HubSpot API.
///
/// This CLI provides full coverage of the HubSpot API with structured JSON output
/// optimized for LLM agents and automation. All commands return consistent
/// response structures with machine-readable error codes.
///
/// AUTHENTICATION:
///   Set HUBSPOT_ACCESS_TOKEN environment variable with your private access token.
///   Generate one at: https://app.hubspot.com/private-apps/
///
/// EXAMPLES:
///   List contacts:
///     hubspot crm contacts list --limit 10
///
///   Create a contact:
///     hubspot crm contacts create --email "jane@example.com" --firstname "Jane"
///
///   Search contacts:
///     hubspot crm contacts search --query "email:*@example.com"
///
///   Discover available properties:
///     hubspot discover properties contacts
///
///   Check authentication status:
///     hubspot auth status
///
/// OUTPUT FORMATS:
///   --output json         Compact JSON (default, best for LLM agents)
///   --output json-pretty  Pretty-printed JSON
///   --output table        Human-readable table
///   --output csv          CSV for spreadsheets
///
/// CACHING:
///   The CLI caches metadata (properties, schemas) for 1 hour and object data
///   for 5 minutes. Use --no-cache to bypass caching.
///
/// For more help on a specific command:
///   hubspot <command> --help
///   hubspot <command> --help-json  (structured help for LLM agents)
#[derive(Debug, Parser)]
#[command(
    name = "hubspot",
    author = "HubSpot CLI",
    version,
    about = "LLM-agent focused CLI for HubSpot API",
    long_about = None,
    propagate_version = true,
    subcommand_required = true,
    arg_required_else_help = true
)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalOptions,

    #[command(subcommand)]
    pub command: Command,
}

/// Top-level commands organized by domain.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Authentication management.
    ///
    /// Manage authentication tokens and check credentials status.
    ///
    /// EXAMPLES:
    ///   Check auth status:    hubspot auth status
    ///   Set access token:     hubspot auth token --set <TOKEN>
    ///   View current token:   hubspot auth token --show
    #[command(alias = "a")]
    Auth(AuthCommand),

    /// CRM operations (contacts, companies, deals, tickets, etc).
    ///
    /// Manage CRM objects including contacts, companies, deals, tickets,
    /// products, quotes, and custom objects. Supports CRUD operations,
    /// search, batch operations, and associations.
    ///
    /// EXAMPLES:
    ///   List contacts:        hubspot crm contacts list
    ///   Get a contact:        hubspot crm contacts get 12345
    ///   Create a contact:     hubspot crm contacts create --email "user@example.com"
    ///   Search contacts:      hubspot crm contacts search --query "firstname:John"
    ///   List properties:      hubspot crm properties list contacts
    #[command(alias = "c")]
    Crm(CrmCommand),

    /// Discovery commands for exploring the API.
    ///
    /// Discover available objects, properties, associations, and API metadata.
    /// Useful for LLM agents to understand available operations.
    ///
    /// EXAMPLES:
    ///   List object types:    hubspot discover objects
    ///   List properties:      hubspot discover properties contacts
    ///   List associations:    hubspot discover associations contacts
    ///   Check rate limits:    hubspot discover rate-limits
    #[command(alias = "d")]
    Discover(DiscoverCommand),

    /// CLI configuration management.
    ///
    /// Manage CLI settings, profiles, and configuration files.
    ///
    /// EXAMPLES:
    ///   Show config:          hubspot config show
    ///   Set a value:          hubspot config set output json-pretty
    ///   Get a value:          hubspot config get output
    ///   Initialize config:    hubspot config init
    Config(ConfigCommand),

    /// Install Claude Code skills for this CLI.
    ///
    /// Writes one SKILL.md per CRM object into ~/.claude/skills (default) or
    /// ./.claude/skills (with --project). Claude Code auto-loads these skills
    /// so an agent can drive hubspot-cli without reading the full README.
    ///
    /// EXAMPLES:
    ///   Install user-level:   hubspot skill-install
    ///   Install in project:   hubspot skill-install --project
    ///   Preview only:         hubspot skill-install --dry-run
    ///   Subset:               hubspot skill-install --only contacts,deals
    #[command(name = "skill-install")]
    SkillInstall(SkillInstallCommand),

    /// Model Context Protocol (MCP) server operations.
    ///
    /// `hubspot mcp serve` runs a JSON-RPC 2.0 MCP server over stdio that
    /// exposes every CRM command as an MCP tool. `hubspot mcp install`
    /// registers the server with Claude Desktop or Claude Code.
    ///
    /// EXAMPLES:
    ///   Run server:           hubspot mcp serve
    ///   Register w/ Desktop:  hubspot mcp install --client claude-desktop
    ///   Register w/ Code:     hubspot mcp install --client claude-code
    Mcp(McpCommand),
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, Parser};

    /// Clap validates every subcommand's arguments (e.g. duplicate short
    /// flags) only in debug builds and only when that subcommand runs.
    /// This checks the whole tree at once.
    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_list_all_and_search_query() {
        let cli = Cli::try_parse_from(["hubspot", "crm", "contacts", "list", "--all"]).unwrap();
        assert!(matches!(cli.command, Command::Crm(_)));
        Cli::try_parse_from([
            "hubspot", "-q", "crm", "deals", "search", "-Q", "acme", "--all",
        ])
        .unwrap();
        Cli::try_parse_from(["hubspot", "crm", "contacts", "batch-read", "--ids", "1,2,3"])
            .unwrap();
    }
}
