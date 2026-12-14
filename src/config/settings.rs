//! Configuration settings for the HubSpot CLI.
//!
//! Configuration is loaded from multiple sources in priority order:
//! 1. Command-line arguments (highest)
//! 2. Environment variables (HUBSPOT_*)
//! 3. Profile-specific config file
//! 4. Default config file
//! 5. Built-in defaults (lowest)

use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::cli::OutputFormat;

/// Main settings structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Default profile name.
    pub default_profile: String,

    /// Output settings.
    pub output: OutputSettings,

    /// API settings.
    pub api: ApiSettings,

    /// Cache settings.
    pub cache: CacheSettings,

    /// Logging settings.
    pub logging: LoggingSettings,

    /// Named profiles.
    #[serde(default)]
    pub profiles: HashMap<String, ProfileSettings>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_profile: "default".to_string(),
            output: OutputSettings::default(),
            api: ApiSettings::default(),
            cache: CacheSettings::default(),
            logging: LoggingSettings::default(),
            profiles: HashMap::new(),
        }
    }
}

/// Output formatting settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputSettings {
    /// Default output format.
    pub format: OutputFormat,

    /// Enable colored output.
    pub color: ColorChoice,

    /// Timestamp format in output.
    pub timestamps: TimestampFormat,
}

impl Default for OutputSettings {
    fn default() -> Self {
        Self {
            format: OutputFormat::Json,
            color: ColorChoice::Auto,
            timestamps: TimestampFormat::Iso8601,
        }
    }
}

/// Color output choice.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ColorChoice {
    /// Automatically detect terminal capability.
    #[default]
    Auto,
    /// Always use colors.
    Always,
    /// Never use colors.
    Never,
}

/// Timestamp format in output.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TimestampFormat {
    /// ISO 8601 format (2024-01-15T10:30:00Z).
    #[default]
    Iso8601,
    /// Unix timestamp (seconds since epoch).
    Unix,
    /// Relative time (2 hours ago).
    Relative,
}

/// API connection settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiSettings {
    /// Base URL for the HubSpot API.
    pub base_url: String,

    /// Request timeout in seconds.
    pub timeout_seconds: u64,

    /// Maximum number of retries for failed requests.
    pub max_retries: u32,

    /// Base delay between retries in milliseconds.
    pub retry_delay_ms: u64,

    /// Maximum delay between retries in milliseconds.
    pub max_retry_delay_ms: u64,

    /// Maximum sustained request rate in requests per second.
    pub rate_limit_per_second: u32,

    /// Burst capacity for the rate limiter.
    pub rate_limit_burst: u32,
}

impl Default for ApiSettings {
    fn default() -> Self {
        Self {
            base_url: "https://api.hubapi.com".to_string(),
            timeout_seconds: 30,
            max_retries: 3,
            retry_delay_ms: 500,
            max_retry_delay_ms: 30000,
            // HubSpot: 100 requests / 10 s for private apps on Free/Starter
            // (190 on Pro/Enterprise). 9/s with a burst of 10 stays under it.
            rate_limit_per_second: 9,
            rate_limit_burst: 10,
        }
    }
}

/// Cache settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CacheSettings {
    /// Enable caching.
    pub enabled: bool,

    /// Cache directory (defaults to system cache dir).
    pub directory: Option<PathBuf>,

    /// TTL for metadata cache (properties, schemas) in seconds.
    pub metadata_ttl_seconds: u64,

    /// TTL for object cache (contacts, deals) in seconds.
    pub objects_ttl_seconds: u64,

    /// TTL for search results in seconds.
    pub search_ttl_seconds: u64,

    /// TTL for rate limit info in seconds.
    pub rate_limit_ttl_seconds: u64,
}

impl Default for CacheSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            directory: None,
            metadata_ttl_seconds: 3600, // 1 hour
            objects_ttl_seconds: 300,   // 5 minutes
            search_ttl_seconds: 60,     // 1 minute
            rate_limit_ttl_seconds: 60, // 1 minute
        }
    }
}

/// Logging settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingSettings {
    /// Log level.
    pub level: LogLevel,

    /// Log file path (optional).
    pub file: Option<PathBuf>,

    /// Log format.
    pub format: LogFormat,
}

impl Default for LoggingSettings {
    fn default() -> Self {
        Self {
            level: LogLevel::Warn,
            file: None,
            format: LogFormat::Pretty,
        }
    }
}

/// Log level.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    #[default]
    Warn,
    Error,
}

impl From<LogLevel> for tracing::Level {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Trace => tracing::Level::TRACE,
            LogLevel::Debug => tracing::Level::DEBUG,
            LogLevel::Info => tracing::Level::INFO,
            LogLevel::Warn => tracing::Level::WARN,
            LogLevel::Error => tracing::Level::ERROR,
        }
    }
}

/// Log format.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    /// Human-readable format.
    #[default]
    Pretty,
    /// JSON format.
    Json,
    /// Compact single-line format.
    Compact,
}

/// Profile-specific settings.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ProfileSettings {
    /// Access token (direct value, not recommended).
    ///
    /// Deserialized from config so inline tokens still work, but never
    /// re-serialized by our own code paths to avoid accidentally leaking
    /// the secret when we write structured output.
    #[serde(default, skip_serializing)]
    pub access_token: Option<SecretString>,

    /// Environment variable name containing access token.
    pub access_token_env: Option<String>,

    /// HubSpot portal/account ID.
    pub portal_id: Option<String>,

    /// API base URL override for this profile.
    pub api_base_url: Option<String>,
}

impl ProfileSettings {
    /// Get the access token. The profile's environment variable wins over a
    /// token stored in the config file, so `HUBSPOT_ACCESS_TOKEN=... hubspot`
    /// always uses the token given on the command line.
    pub fn get_access_token(&self) -> Option<SecretString> {
        self.token_with_source().map(|(token, _)| token)
    }

    /// Where the token comes from: `env:<VAR>` or `config`.
    pub fn token_source(&self) -> Option<String> {
        self.token_with_source().map(|(_, source)| source)
    }

    fn token_with_source(&self) -> Option<(SecretString, String)> {
        if let Some(ref env_var) = self.access_token_env {
            if let Ok(token) = std::env::var(env_var) {
                let token = token.trim().to_string();
                if !token.is_empty() {
                    return Some((SecretString::new(token.into()), format!("env:{}", env_var)));
                }
            }
        }

        if let Some(ref token) = self.access_token {
            if !token.expose_secret().trim().is_empty() {
                return Some((token.clone(), "config".to_string()));
            }
        }

        None
    }
}

impl Settings {
    /// Resolve the profile to use. A profile named explicitly (via
    /// `--profile`/`HUBSPOT_PROFILE`) must exist in the config.
    pub fn resolve_profile(
        &self,
        profile_name: Option<&str>,
    ) -> crate::error::Result<(String, &ProfileSettings)> {
        let name = profile_name.unwrap_or(&self.default_profile);
        match self.profiles.get(name) {
            Some(p) => Ok((name.to_string(), p)),
            None if profile_name.is_none() => {
                Ok((name.to_string(), self.active_profile(Some(name))))
            }
            None => Err(crate::error::HubspotError::Config(
                crate::error::ConfigError::ProfileNotFound {
                    profile: name.to_string(),
                },
            )),
        }
    }

    /// Get the active profile settings.
    pub fn active_profile(&self, profile_name: Option<&str>) -> &ProfileSettings {
        let name = profile_name.unwrap_or(&self.default_profile);
        self.profiles
            .get(name)
            .unwrap_or_else(|| DEFAULT_PROFILE.get_or_init(ProfileSettings::default))
    }

    /// Get the cache directory, using default if not set.
    pub fn cache_dir(&self) -> PathBuf {
        self.cache
            .directory
            .clone()
            .unwrap_or_else(default_cache_dir)
    }

    /// Get the config directory.
    pub fn config_dir() -> PathBuf {
        directories::ProjectDirs::from("com", "hubspot", "hubspot-cli")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .unwrap_or_else(|| {
                dirs::home_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(".config")
                    .join("hubspot-cli")
            })
    }

    /// Get the config file path (`HUBSPOT_CONFIG_FILE` overrides the default).
    pub fn config_file() -> PathBuf {
        match std::env::var_os("HUBSPOT_CONFIG_FILE") {
            Some(p) if !p.is_empty() => PathBuf::from(p),
            _ => Self::config_dir().join("config.toml"),
        }
    }
}

/// Default profile for when none is configured.
static DEFAULT_PROFILE: std::sync::OnceLock<ProfileSettings> = std::sync::OnceLock::new();

/// Get the default cache directory.
fn default_cache_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "hubspot", "hubspot-cli")
        .map(|dirs| dirs.cache_dir().to_path_buf())
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".cache")
                .join("hubspot-cli")
        })
}
