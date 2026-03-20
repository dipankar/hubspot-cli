//! Configuration management commands.
//!
//! Commands for managing CLI settings, profiles, and configuration files.

use clap::{Args, Subcommand};

/// Configuration command group.
///
/// Manage CLI configuration including authentication profiles,
/// output preferences, and cache settings.
///
/// CONFIGURATION FILES:
///   ~/.config/hubspot-cli/config.toml - Main configuration
///   ~/.config/hubspot-cli/profiles/<name>.toml - Profile-specific settings
///
/// EXAMPLES:
///   # Show current configuration
///   hubspot config show
///
///   # Initialize configuration
///   hubspot config init
///
///   # Set a configuration value
///   hubspot config set output json-pretty
///
///   # Get a configuration value
///   hubspot config get output
///
///   # Show configuration path
///   hubspot config path
#[derive(Debug, Args)]
pub struct ConfigCommand {
    #[command(subcommand)]
    pub command: ConfigSubcommand,
}

/// Configuration subcommands.
#[derive(Debug, Subcommand)]
pub enum ConfigSubcommand {
    /// Show current configuration.
    ///
    /// Displays all configuration values, including defaults
    /// and values from environment variables.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "output": "json",
    ///       "profile": "default",
    ///       "cache_enabled": true,
    ///       "cache_dir": "~/.cache/hubspot-cli",
    ///       "config_file": "~/.config/hubspot-cli/config.toml"
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot config show
    Show,

    /// Initialize configuration with defaults.
    ///
    /// Creates the configuration directory and a default config file.
    /// Safe to run multiple times - won't overwrite existing config.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "created": true,
    ///       "config_file": "~/.config/hubspot-cli/config.toml"
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot config init
    Init,

    /// Set a configuration value.
    ///
    /// Updates a configuration value in the config file.
    ///
    /// AVAILABLE SETTINGS:
    ///   output - Output format (json, json-pretty, table, csv)
    ///   profile - Default authentication profile
    ///   cache_enabled - Enable/disable caching (true/false)
    ///   cache_dir - Cache directory path
    ///   timeout - API request timeout in seconds
    ///
    /// EXAMPLES:
    ///   hubspot config set output json-pretty
    ///   hubspot config set cache_enabled false
    ///   hubspot config set profile production
    Set(SetArgs),

    /// Get a configuration value.
    ///
    /// Retrieves a specific configuration value.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "key": "output",
    ///       "value": "json",
    ///       "source": "config_file"
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot config get output
    Get(GetArgs),

    /// Reset configuration to defaults.
    ///
    /// Removes the configuration file and recreates it with defaults.
    /// Requires --yes flag to confirm.
    ///
    /// EXAMPLE:
    ///   hubspot config reset --yes
    Reset(ResetArgs),

    /// Show configuration file paths.
    ///
    /// Displays the paths to configuration and cache directories.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "config_dir": "~/.config/hubspot-cli",
    ///       "config_file": "~/.config/hubspot-cli/config.toml",
    ///       "cache_dir": "~/.cache/hubspot-cli",
    ///       "log_dir": "~/.local/share/hubspot-cli/logs"
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot config path
    Path,

    /// Clear the cache.
    ///
    /// Removes all cached data including metadata and object caches.
    ///
    /// OPTIONS:
    ///   --all      Clear entire cache
    ///   --metadata Clear only metadata cache (properties, schemas)
    ///   --objects  Clear only object cache (contacts, deals, etc.)
    ///
    /// EXAMPLE:
    ///   hubspot config clear-cache --all
    ClearCache(ClearCacheArgs),
}

/// Arguments for set command.
#[derive(Debug, Args)]
pub struct SetArgs {
    /// Configuration key to set.
    ///
    /// Available keys: output, profile, cache_enabled, cache_dir, timeout
    #[arg(help = "Configuration key")]
    pub key: String,

    /// Value to set.
    #[arg(help = "Value")]
    pub value: String,
}

/// Arguments for get command.
#[derive(Debug, Args)]
pub struct GetArgs {
    /// Configuration key to get.
    #[arg(help = "Configuration key")]
    pub key: String,
}

/// Arguments for reset command.
#[derive(Debug, Args)]
pub struct ResetArgs {
    /// Confirm reset without prompting.
    #[arg(long, help = "Confirm reset")]
    pub yes: bool,
}

/// Arguments for clear-cache command.
#[derive(Debug, Args)]
pub struct ClearCacheArgs {
    /// Clear all cached data for the current account.
    #[arg(long, conflicts_with_all = ["metadata", "objects"], help = "Clear all cache for current account")]
    pub all: bool,

    /// Clear only metadata cache.
    #[arg(long, help = "Clear metadata cache only")]
    pub metadata: bool,

    /// Clear only object cache.
    #[arg(long, help = "Clear object cache only")]
    pub objects: bool,

    /// Clear cache for ALL accounts on this machine.
    /// Use with caution - this removes cached data for every HubSpot account.
    #[arg(long, help = "Clear cache for all accounts")]
    pub all_accounts: bool,
}
