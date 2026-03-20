//! Global CLI options that apply to all commands.

use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};

/// Output format for CLI responses.
#[derive(Debug, Clone, Copy, Default, ValueEnum, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum OutputFormat {
    /// Compact JSON output (default, best for LLM agents).
    #[default]
    Json,
    /// Pretty-printed JSON output.
    JsonPretty,
    /// Human-readable table format.
    Table,
    /// CSV format for spreadsheet compatibility.
    Csv,
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFormat::Json => write!(f, "json"),
            OutputFormat::JsonPretty => write!(f, "json-pretty"),
            OutputFormat::Table => write!(f, "table"),
            OutputFormat::Csv => write!(f, "csv"),
        }
    }
}

/// Global options available to all commands.
#[derive(Debug, Clone, Args)]
pub struct GlobalOptions {
    /// Output format for responses.
    ///
    /// Use 'json' (default) for LLM agents and automation.
    /// Use 'json-pretty' for human-readable JSON.
    /// Use 'table' for human-readable tables.
    /// Use 'csv' for spreadsheet export.
    #[arg(
        short = 'o',
        long = "output",
        global = true,
        env = "HUBSPOT_OUTPUT_FORMAT",
        default_value = "json",
        help = "Output format: json, json-pretty, table, csv"
    )]
    pub output: OutputFormat,

    /// Authentication profile to use.
    ///
    /// Profiles are configured in ~/.config/hubspot-cli/config.toml
    /// under [profiles.<name>] sections.
    #[arg(
        short = 'p',
        long = "profile",
        global = true,
        env = "HUBSPOT_PROFILE",
        help = "Authentication profile to use"
    )]
    pub profile: Option<String>,

    /// Suppress non-essential output.
    ///
    /// Only outputs the data or error, no progress messages.
    #[arg(
        short = 'q',
        long = "quiet",
        global = true,
        help = "Suppress non-essential output"
    )]
    pub quiet: bool,

    /// Enable verbose/debug output.
    ///
    /// Shows detailed request/response information for debugging.
    #[arg(
        short = 'v',
        long = "verbose",
        global = true,
        help = "Enable verbose debug output"
    )]
    pub verbose: bool,

    /// Bypass the cache for this request.
    ///
    /// Forces fresh data from the API instead of using cached values.
    #[arg(
        long = "no-cache",
        global = true,
        env = "HUBSPOT_NO_CACHE",
        help = "Bypass cache, fetch fresh data"
    )]
    pub no_cache: bool,

    /// Preview the action without executing.
    ///
    /// Shows what would happen without making any changes.
    /// Useful for testing commands before running them.
    #[arg(long = "dry-run", global = true, help = "Preview without executing")]
    pub dry_run: bool,

    /// Output help in JSON format for LLM parsing.
    ///
    /// Returns structured help information instead of human-readable text.
    /// Includes argument types, examples, and error codes.
    #[arg(
        long = "help-json",
        global = true,
        help = "Output help as JSON for LLM agents"
    )]
    pub help_json: bool,
}

impl Default for GlobalOptions {
    fn default() -> Self {
        Self {
            output: OutputFormat::Json,
            profile: None,
            quiet: false,
            verbose: false,
            no_cache: false,
            dry_run: false,
            help_json: false,
        }
    }
}
