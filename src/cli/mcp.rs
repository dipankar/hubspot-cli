//! `hubspot mcp` subcommand.
//!
//! Exposes the HubSpot CLI over the Model Context Protocol (MCP) so Claude
//! Desktop, Claude Code, and other MCP clients can call CRM operations as
//! first-class tools without shelling out.

use clap::{Args, Subcommand, ValueEnum};

/// Model Context Protocol (MCP) server operations.
///
/// The MCP server exposes the full CRM surface of the hubspot CLI as MCP
/// tools over a JSON-RPC 2.0 stdio transport. Agents that speak MCP (e.g.
/// Claude Desktop, Claude Code) can list and call these tools directly.
///
/// EXAMPLES:
///   # Launch the server (called by the MCP client, not directly)
///   hubspot mcp serve
///
///   # Register the server with Claude Desktop
///   hubspot mcp install --client claude-desktop
///
///   # Register with Claude Code (user-level)
///   hubspot mcp install --client claude-code
///
///   # Preview a config patch without writing
///   hubspot mcp install --client claude-desktop --dry-run
#[derive(Debug, Args)]
pub struct McpCommand {
    #[command(subcommand)]
    pub command: McpSubcommand,
}

/// MCP subcommands.
#[derive(Debug, Subcommand)]
pub enum McpSubcommand {
    /// Run an MCP server on stdio.
    ///
    /// Reads JSON-RPC 2.0 requests from stdin and writes responses to stdout.
    /// Diagnostic logs go to stderr. Intended to be spawned by an MCP client.
    Serve(McpServeArgs),

    /// Register the MCP server with a client's configuration file.
    ///
    /// Merges a `hubspot` entry into the client's MCP config so the server
    /// starts automatically. Existing config is preserved; run with --force
    /// to overwrite an existing `hubspot` entry.
    Install(McpInstallArgs),
}

/// Arguments for `hubspot mcp serve`.
#[derive(Debug, Args)]
pub struct McpServeArgs {
    /// Transport type (currently only stdio is supported).
    #[arg(long, default_value = "stdio", value_parser = ["stdio"])]
    pub transport: String,
}

/// Arguments for `hubspot mcp install`.
#[derive(Debug, Args)]
pub struct McpInstallArgs {
    /// Which MCP client to configure.
    #[arg(long)]
    pub client: McpClient,

    /// Project-level install (only meaningful for claude-code).
    ///
    /// Writes to ./.mcp.json instead of the user-level config.
    #[arg(long)]
    pub project: bool,

    /// Replace any existing `hubspot` entry.
    #[arg(long)]
    pub force: bool,
}

/// Supported MCP clients.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
#[value(rename_all = "kebab-case")]
pub enum McpClient {
    /// Claude Desktop (claude_desktop_config.json).
    ClaudeDesktop,
    /// Claude Code (~/.claude.json or ./.mcp.json).
    ClaudeCode,
}
