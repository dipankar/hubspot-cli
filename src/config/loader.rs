//! Configuration loading from files and environment.

use std::fs;
use std::path::Path;

use crate::error::{ConfigError, HubspotError, Result};

use super::settings::{ProfileSettings, Settings};

/// Load configuration from all sources.
///
/// Priority (highest to lowest):
/// 1. Environment variables
/// 2. Config file
/// 3. Default values
pub fn load_config() -> Result<Settings> {
    let config_file = Settings::config_file();

    // Start with defaults
    let mut settings = Settings::default();

    // Load from config file if it exists
    if config_file.exists() {
        let file_settings = load_from_file(&config_file)?;
        merge_settings(&mut settings, file_settings);
    }

    // Override with environment variables
    apply_env_overrides(&mut settings);

    // Ensure default profile exists with env token
    ensure_default_profile(&mut settings);

    Ok(settings)
}

/// Load settings from a TOML file.
fn load_from_file(path: &Path) -> Result<Settings> {
    let contents = fs::read_to_string(path).map_err(|e| {
        HubspotError::Config(ConfigError::NotFound {
            path: path.display().to_string(),
        })
    })?;

    toml::from_str(&contents).map_err(|e| {
        HubspotError::Config(ConfigError::ParseError {
            message: format!("Failed to parse {}: {}", path.display(), e),
        })
    })
}

/// Merge file settings into base settings.
fn merge_settings(base: &mut Settings, file: Settings) {
    // Merge scalar values
    base.default_profile = file.default_profile;
    base.output = file.output;
    base.api = file.api;
    base.cache = file.cache;
    base.logging = file.logging;

    // Merge profiles
    for (name, profile) in file.profiles {
        base.profiles.insert(name, profile);
    }
}

/// Apply environment variable overrides.
fn apply_env_overrides(settings: &mut Settings) {
    // Output format
    if let Ok(format) = std::env::var("HUBSPOT_OUTPUT_FORMAT") {
        match format.to_lowercase().as_str() {
            "json" => settings.output.format = crate::cli::OutputFormat::Json,
            "json-pretty" => settings.output.format = crate::cli::OutputFormat::JsonPretty,
            "table" => settings.output.format = crate::cli::OutputFormat::Table,
            "csv" => settings.output.format = crate::cli::OutputFormat::Csv,
            _ => {}
        }
    }

    // Profile
    if let Ok(profile) = std::env::var("HUBSPOT_PROFILE") {
        settings.default_profile = profile;
    }

    // Cache
    if let Ok(val) = std::env::var("HUBSPOT_NO_CACHE") {
        if val == "1" || val.to_lowercase() == "true" {
            settings.cache.enabled = false;
        }
    }

    if let Ok(dir) = std::env::var("HUBSPOT_CACHE_DIR") {
        settings.cache.directory = Some(dir.into());
    }

    // API settings
    if let Ok(url) = std::env::var("HUBSPOT_API_BASE_URL") {
        settings.api.base_url = url;
    }

    if let Ok(timeout) = std::env::var("HUBSPOT_API_TIMEOUT") {
        if let Ok(secs) = timeout.parse() {
            settings.api.timeout_seconds = secs;
        }
    }
}

/// Ensure a default profile exists with environment token.
fn ensure_default_profile(settings: &mut Settings) {
    let default_profile = settings
        .profiles
        .entry("default".to_string())
        .or_insert_with(ProfileSettings::default);

    // If no token source is configured, use HUBSPOT_ACCESS_TOKEN
    if default_profile.access_token.is_none() && default_profile.access_token_env.is_none() {
        default_profile.access_token_env = Some("HUBSPOT_ACCESS_TOKEN".to_string());
    }

    // Apply portal ID from env if not set
    if default_profile.portal_id.is_none() {
        if let Ok(portal_id) = std::env::var("HUBSPOT_PORTAL_ID") {
            default_profile.portal_id = Some(portal_id);
        }
    }
}

/// Initialize the configuration directory and default config file.
pub fn init_config() -> Result<bool> {
    let config_dir = Settings::config_dir();
    let config_file = Settings::config_file();

    // Create directory if it doesn't exist
    if !config_dir.exists() {
        fs::create_dir_all(&config_dir).map_err(|e| {
            HubspotError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Failed to create config directory: {}", e),
            ))
        })?;
    }

    // Don't overwrite existing config
    if config_file.exists() {
        return Ok(false);
    }

    // Write default config
    let default_config = r#"# HubSpot CLI Configuration
# https://github.com/yourusername/hubspot-cli

# Default profile to use
default_profile = "default"

[output]
# Output format: json, json-pretty, table, csv
format = "json"
# Color output: auto, always, never
color = "auto"
# Timestamp format: iso8601, unix, relative
timestamps = "iso8601"

[api]
# HubSpot API base URL
base_url = "https://api.hubapi.com"
# Request timeout in seconds
timeout_seconds = 30
# Maximum retry attempts
max_retries = 3
# Initial retry delay in milliseconds
retry_delay_ms = 500
# Maximum retry delay in milliseconds
max_retry_delay_ms = 30000

[cache]
# Enable caching
enabled = true
# Cache directory (optional, uses system cache by default)
# directory = "~/.cache/hubspot-cli"
# Metadata cache TTL (properties, schemas) in seconds
metadata_ttl_seconds = 3600
# Object cache TTL (contacts, deals) in seconds
objects_ttl_seconds = 300
# Search results TTL in seconds
search_ttl_seconds = 60

[logging]
# Log level: trace, debug, info, warn, error
level = "warn"
# Log format: pretty, json, compact
format = "pretty"
# Log file (optional)
# file = "~/.local/share/hubspot-cli/logs/hubspot.log"

# Authentication profiles
# Create multiple profiles for different HubSpot accounts

[profiles.default]
# Environment variable containing access token
access_token_env = "HUBSPOT_ACCESS_TOKEN"
# Portal/account ID (optional)
# portal_id = "123456"

# Example: Production profile
# [profiles.production]
# access_token_env = "HUBSPOT_PROD_TOKEN"
# portal_id = "123456"

# Example: Sandbox profile
# [profiles.sandbox]
# access_token_env = "HUBSPOT_SANDBOX_TOKEN"
# portal_id = "789012"
# api_base_url = "https://api.hubapi.com"
"#;

    fs::write(&config_file, default_config).map_err(|e| {
        HubspotError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to write config file: {}", e),
        ))
    })?;

    Ok(true)
}

// We need toml for parsing
use serde::de::DeserializeOwned;

fn toml_from_str<T: DeserializeOwned>(s: &str) -> std::result::Result<T, toml::de::Error> {
    toml::from_str(s)
}
