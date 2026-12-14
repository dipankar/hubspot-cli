//! Error types for the HubSpot CLI.
//!
//! All errors are designed to be LLM-agent friendly with:
//! - Machine-readable error codes
//! - Actionable suggestions
//! - Structured JSON output

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// Exit codes for the CLI, following standard conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitCode {
    Success = 0,
    GeneralError = 1,
    ConfigurationError = 2,
    AuthenticationError = 3,
    AuthorizationError = 4,
    ValidationError = 5,
    NotFoundError = 6,
    RateLimitError = 7,
    ServerError = 8,
    NetworkError = 9,
    TimeoutError = 10,
}

impl From<ExitCode> for i32 {
    fn from(code: ExitCode) -> Self {
        code as i32
    }
}

impl From<&HubspotError> for ExitCode {
    fn from(error: &HubspotError) -> Self {
        match error {
            HubspotError::Config(_) => ExitCode::ConfigurationError,
            HubspotError::Auth(e) => match e {
                AuthError::NoCredentials { .. } | AuthError::InvalidToken { .. } => {
                    ExitCode::AuthenticationError
                }
                AuthError::InsufficientScope { .. } => ExitCode::AuthorizationError,
            },
            HubspotError::Api(e) => match e {
                ApiError::RateLimitExceeded { .. } => ExitCode::RateLimitError,
                ApiError::NotFound { .. } => ExitCode::NotFoundError,
                ApiError::BadRequest { .. } => ExitCode::ValidationError,
                ApiError::ServerError { .. } => ExitCode::ServerError,
                ApiError::Conflict { .. } => ExitCode::ValidationError,
                ApiError::NetworkError { .. } => ExitCode::NetworkError,
                ApiError::Timeout { .. } => ExitCode::TimeoutError,
                ApiError::UnexpectedStatus { .. } | ApiError::InvalidResponse { .. } => {
                    ExitCode::GeneralError
                }
            },
            HubspotError::Validation(_) => ExitCode::ValidationError,
            HubspotError::Cache(_) => ExitCode::GeneralError,
            HubspotError::Io(_) => ExitCode::GeneralError,
            HubspotError::PartialFailure { .. } => ExitCode::GeneralError,
            HubspotError::Aborted { .. } => ExitCode::GeneralError,
            HubspotError::Unsupported { .. } => ExitCode::GeneralError,
            HubspotError::DryRun(_) => ExitCode::Success,
        }
    }
}

/// Top-level error type for the CLI.
#[derive(Debug, Error)]
pub enum HubspotError {
    #[error(transparent)]
    Config(#[from] ConfigError),

    #[error(transparent)]
    Auth(#[from] AuthError),

    #[error(transparent)]
    Api(#[from] ApiError),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error(transparent)]
    Cache(#[from] CacheError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Some items of a multi-request operation (e.g. a chunked batch) failed.
    /// The per-item report has already been written to stdout.
    #[error("{message}")]
    PartialFailure {
        message: String,
        failed: usize,
        total: usize,
    },

    /// The command exists but is not implemented yet.
    #[error("{message}")]
    Unsupported { message: String, suggestion: String },

    /// The user declined an interactive confirmation.
    #[error("{message}")]
    Aborted { message: String },

    /// `--dry-run` stopped a request before it was sent. Not a failure: the
    /// planned requests are printed and the process exits 0.
    #[error("dry run: request not sent")]
    DryRun(Vec<PlannedRequest>),
}

/// An HTTP request that `--dry-run` would have sent. Never contains the token.
#[derive(Debug, Clone, Serialize)]
pub struct PlannedRequest {
    pub method: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<serde_json::Value>,
}

/// Configuration-related errors.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Configuration file not found: {path}")]
    NotFound { path: String },

    #[error("Invalid configuration: {message}")]
    Invalid { message: String, suggestion: String },

    #[error("Failed to parse configuration: {message}")]
    ParseError { message: String },

    #[error("Profile not found: {profile}")]
    ProfileNotFound { profile: String },
}

/// Authentication errors.
#[derive(Debug, Error, Serialize)]
pub enum AuthError {
    #[error("No credentials configured")]
    NoCredentials { suggestion: String },

    #[error("Invalid or expired token")]
    InvalidToken { suggestion: String },

    #[error("Insufficient permissions for this operation")]
    InsufficientScope {
        required_scopes: Vec<String>,
        current_scopes: Vec<String>,
        suggestion: String,
    },
}

/// API request errors.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Rate limit exceeded")]
    RateLimitExceeded {
        retry_after_seconds: Option<u64>,
        daily_remaining: Option<u64>,
        reset_at: Option<String>,
        /// HubSpot's `policyName` from the 429 body (e.g. `TEN_SECONDLY_ROLLING`, `DAILY`).
        policy: Option<String>,
    },

    #[error("Resource not found: {resource_type} with id '{resource_id}'")]
    NotFound {
        resource_type: String,
        resource_id: String,
    },

    #[error("Invalid request: {message}")]
    BadRequest {
        message: String,
        field_errors: Vec<FieldError>,
    },

    #[error("Server error: {message}")]
    ServerError {
        message: String,
        status_code: u16,
        correlation_id: Option<String>,
    },

    #[error("Conflict: {message}")]
    Conflict { message: String },

    #[error("HubSpot API returned HTTP {status_code}: {message}")]
    UnexpectedStatus {
        status_code: u16,
        message: String,
        correlation_id: Option<String>,
    },

    #[error("Unexpected response from HubSpot: {message}")]
    InvalidResponse { message: String },

    #[error("Network error: {message}")]
    NetworkError { message: String },

    #[error("Request timed out")]
    Timeout { timeout_seconds: u64 },
}

/// Validation errors for CLI input.
#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Invalid argument '{argument}': {message}")]
    InvalidArgument {
        argument: String,
        value: String,
        message: String,
        suggestion: String,
    },

    #[error("Missing required argument: {argument}")]
    MissingArgument {
        argument: String,
        suggestion: String,
    },

    #[error("Invalid JSON: {message}")]
    InvalidJson {
        message: String,
        line: Option<usize>,
        column: Option<usize>,
    },

    #[error("Invalid property: {property}")]
    InvalidProperty {
        property: String,
        valid_properties: Vec<String>,
    },
}

/// Cache-related errors.
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Error)]
pub enum CacheError {
    #[error("Cache read error: {message}")]
    ReadError { message: String },

    #[error("Cache write error: {message}")]
    WriteError { message: String },

    #[error("Cache serialization error: {message}")]
    SerializationError { message: String },
}

/// Field-level error for API validation failures.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
    pub code: String,
}

/// Error category for routing and display.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCategory {
    Authentication,
    Authorization,
    Validation,
    NotFound,
    RateLimit,
    ServerError,
    NetworkError,
    ConfigurationError,
    CacheError,
    Api,
    General,
}

/// Retry information for retryable errors.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryInfo {
    /// Whether this error is retryable.
    pub retryable: bool,
    /// Suggested wait time before retry (seconds).
    pub retry_after_seconds: Option<u64>,
    /// Maximum recommended retries.
    pub max_retries: Option<u32>,
}

/// Structured error information for LLM consumption.
#[derive(Debug, Serialize)]
pub struct ErrorInfo {
    /// Machine-readable error code (e.g., "RATE_LIMIT_EXCEEDED").
    pub code: String,
    /// Human-readable error message.
    pub message: String,
    /// The single most useful next step (same as the first suggestion).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Error category for routing.
    pub category: ErrorCategory,
    /// HTTP status code if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    /// Unique request ID for support.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Actionable suggestions for resolution.
    pub suggestions: Vec<String>,
    /// Related documentation URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs_url: Option<String>,
    /// Retry information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry: Option<RetryInfo>,
    /// Field-level errors for validation failures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_errors: Option<Vec<FieldError>>,
}

/// Standardized error response for JSON output.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: ErrorInfo,
}

impl ErrorResponse {
    /// Create an error response from a HubspotError.
    pub fn from_error(error: &HubspotError) -> Self {
        let info = match error {
            HubspotError::Config(e) => Self::from_config_error(e),
            HubspotError::Auth(e) => Self::from_auth_error(e),
            HubspotError::Api(e) => Self::from_api_error(e),
            HubspotError::Validation(e) => Self::from_validation_error(e),
            HubspotError::Cache(e) => Self::from_cache_error(e),
            HubspotError::PartialFailure {
                message,
                failed,
                total,
            } => ErrorInfo {
                code: "PARTIAL_FAILURE".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::Api,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    format!(
                        "{} of {} inputs failed; see the per-item report on stdout",
                        failed, total
                    ),
                    "Re-run only the failed inputs after fixing them".to_string(),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            HubspotError::Unsupported {
                message,
                suggestion,
            } => ErrorInfo {
                code: "NOT_IMPLEMENTED".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::General,
                http_status: None,
                request_id: None,
                suggestions: vec![suggestion.clone()],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            HubspotError::Aborted { message } => ErrorInfo {
                code: "ABORTED".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::General,
                http_status: None,
                request_id: None,
                suggestions: vec!["Pass --yes to skip the confirmation prompt".to_string()],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            HubspotError::DryRun(_) => ErrorInfo {
                code: "DRY_RUN".to_string(),
                message: error.to_string(),
                hint: None,
                category: ErrorCategory::General,
                http_status: None,
                request_id: None,
                suggestions: vec![],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            HubspotError::Io(e) => ErrorInfo {
                code: "IO_ERROR".to_string(),
                message: e.to_string(),
                hint: None,
                category: ErrorCategory::ServerError,
                http_status: None,
                request_id: None,
                suggestions: vec!["Check file permissions and disk space".to_string()],
                docs_url: None,
                retry: Some(RetryInfo {
                    retryable: true,
                    retry_after_seconds: Some(1),
                    max_retries: Some(3),
                }),
                field_errors: None,
            },
        };

        let mut info = info;
        if info.hint.is_none() {
            info.hint = info.suggestions.first().cloned();
        }

        Self {
            success: false,
            error: info,
        }
    }

    fn from_config_error(error: &ConfigError) -> ErrorInfo {
        match error {
            ConfigError::NotFound { path } => ErrorInfo {
                code: "CONFIG_NOT_FOUND".to_string(),
                message: format!("Configuration file not found: {}", path),
                hint: None,
                category: ErrorCategory::ConfigurationError,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    format!("Create a config file at {}", path),
                    "Run 'hubspot config init' to create a default configuration".to_string(),
                    "Set HUBSPOT_ACCESS_TOKEN environment variable".to_string(),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ConfigError::Invalid {
                message,
                suggestion,
            } => ErrorInfo {
                code: "CONFIG_INVALID".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::ConfigurationError,
                http_status: None,
                request_id: None,
                suggestions: vec![suggestion.clone()],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ConfigError::ParseError { message } => ErrorInfo {
                code: "CONFIG_PARSE_ERROR".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::ConfigurationError,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    "Check the configuration file syntax".to_string(),
                    "Ensure all required fields are present".to_string(),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ConfigError::ProfileNotFound { profile } => ErrorInfo {
                code: "PROFILE_NOT_FOUND".to_string(),
                message: format!("Profile '{}' not found", profile),
                hint: None,
                category: ErrorCategory::ConfigurationError,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    "Run 'hubspot config show' to list available profiles".to_string(),
                    format!("Create profile '{}' in your config file", profile),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
        }
    }

    fn from_auth_error(error: &AuthError) -> ErrorInfo {
        match error {
            AuthError::NoCredentials { suggestion } => ErrorInfo {
                code: "NO_CREDENTIALS".to_string(),
                message: "No credentials configured".to_string(),
                hint: None,
                category: ErrorCategory::Authentication,
                http_status: Some(401),
                request_id: None,
                suggestions: vec![
                    suggestion.clone(),
                    "Set HUBSPOT_ACCESS_TOKEN environment variable".to_string(),
                    "Create a private access token at https://app.hubspot.com/private-apps/"
                        .to_string(),
                ],
                docs_url: Some("https://developers.hubspot.com/docs/api/private-apps".to_string()),
                retry: None,
                field_errors: None,
            },
            AuthError::InvalidToken { suggestion } => ErrorInfo {
                code: "INVALID_TOKEN".to_string(),
                message: "Invalid or expired access token".to_string(),
                hint: None,
                category: ErrorCategory::Authentication,
                http_status: Some(401),
                request_id: None,
                suggestions: vec![
                    suggestion.clone(),
                    "Generate a new private access token".to_string(),
                    "Run 'hubspot auth status' to check token validity".to_string(),
                ],
                docs_url: Some("https://developers.hubspot.com/docs/api/private-apps".to_string()),
                retry: None,
                field_errors: None,
            },
            AuthError::InsufficientScope {
                required_scopes,
                current_scopes,
                suggestion,
            } => ErrorInfo {
                code: "INSUFFICIENT_SCOPE".to_string(),
                message: "Your access token lacks required permissions".to_string(),
                hint: None,
                category: ErrorCategory::Authorization,
                http_status: Some(403),
                request_id: None,
                suggestions: vec![
                    format!("Required scopes: {}", required_scopes.join(", ")),
                    format!("Current scopes: {}", current_scopes.join(", ")),
                    suggestion.clone(),
                    "Regenerate your access token with the required scopes".to_string(),
                ],
                docs_url: Some("https://developers.hubspot.com/docs/api/oauth/tokens".to_string()),
                retry: None,
                field_errors: None,
            },
        }
    }

    fn from_api_error(error: &ApiError) -> ErrorInfo {
        match error {
            ApiError::RateLimitExceeded {
                retry_after_seconds,
                daily_remaining,
                reset_at: _,
                policy,
            } => {
                let daily = policy.as_deref() == Some("DAILY");
                let mut suggestions = vec![];
                if daily {
                    suggestions.push(
                        "The daily API limit is exhausted; it resets at midnight in the account's time zone"
                            .to_string(),
                    );
                }
                if let Some(seconds) = retry_after_seconds {
                    suggestions.push(format!("Wait {} seconds before retrying", seconds));
                }
                suggestions.push("Use batch operations to reduce API calls".to_string());
                suggestions.push(
                    "Check rate limit status with 'hubspot discover rate-limits'".to_string(),
                );
                if let Some(remaining) = daily_remaining {
                    suggestions.push(format!("Daily requests remaining: {}", remaining));
                }

                ErrorInfo {
                    code: "RATE_LIMIT_EXCEEDED".to_string(),
                    message: match policy {
                        Some(p) => format!("API rate limit exceeded ({})", p),
                        None => "API rate limit exceeded".to_string(),
                    },
                    hint: None,
                    category: ErrorCategory::RateLimit,
                    http_status: Some(429),
                    request_id: None,
                    suggestions,
                    docs_url: Some(
                        "https://developers.hubspot.com/docs/api/usage-details".to_string(),
                    ),
                    retry: Some(RetryInfo {
                        retryable: !daily,
                        retry_after_seconds: *retry_after_seconds,
                        max_retries: Some(3),
                    }),
                    field_errors: None,
                }
            }
            ApiError::NotFound {
                resource_type,
                resource_id,
            } => ErrorInfo {
                code: "NOT_FOUND".to_string(),
                // The HTTP layer only knows the path ("resource"); record
                // commands replace it with the object type and ID.
                message: if resource_type == "resource" {
                    format!("Not found: {}", resource_id)
                } else {
                    format!("{} with id '{}' not found", resource_type, resource_id)
                },
                hint: None,
                category: ErrorCategory::NotFound,
                http_status: Some(404),
                request_id: None,
                suggestions: if resource_type == "resource" {
                    vec![
                        "Check the object type and ID in the command".to_string(),
                        "Run 'hubspot discover objects' to list object types".to_string(),
                    ]
                } else {
                    vec![
                        format!("Verify the {} ID is correct", resource_type),
                        format!(
                            "Use 'hubspot crm {} list' to find valid IDs",
                            resource_type.to_lowercase().replace('_', "-")
                        ),
                        "Check if the record was deleted (archived)".to_string(),
                    ]
                },
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ApiError::BadRequest {
                message,
                field_errors,
            } => ErrorInfo {
                code: "BAD_REQUEST".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::Validation,
                http_status: Some(400),
                request_id: None,
                suggestions: vec![
                    "Check the input data format".to_string(),
                    "Use 'hubspot discover properties <object>' to see valid properties"
                        .to_string(),
                ],
                docs_url: None,
                retry: None,
                field_errors: Some(field_errors.clone()),
            },
            ApiError::ServerError {
                message,
                status_code,
                correlation_id,
            } => {
                let mut suggestions = vec!["Try again in a few minutes".to_string()];
                if let Some(id) = correlation_id {
                    suggestions.push(format!("Reference correlation ID for support: {}", id));
                }

                ErrorInfo {
                    code: "SERVER_ERROR".to_string(),
                    message: message.clone(),
                    hint: None,
                    category: ErrorCategory::ServerError,
                    http_status: Some(*status_code),
                    request_id: correlation_id.clone(),
                    suggestions,
                    docs_url: None,
                    retry: Some(RetryInfo {
                        retryable: true,
                        retry_after_seconds: Some(30),
                        max_retries: Some(3),
                    }),
                    field_errors: None,
                }
            }
            ApiError::Conflict { message } => ErrorInfo {
                code: "CONFLICT".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::Validation,
                http_status: Some(409),
                request_id: None,
                suggestions: vec![
                    "The record conflicts with an existing one (for example a duplicate unique property such as email)".to_string(),
                    "Search for the existing record and update it instead".to_string(),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ApiError::UnexpectedStatus {
                status_code,
                message,
                correlation_id,
            } => {
                let mut suggestions =
                    vec!["Check the command arguments against the HubSpot API docs".to_string()];
                if let Some(id) = correlation_id {
                    suggestions.push(format!("Reference correlation ID for support: {}", id));
                }
                ErrorInfo {
                    code: "API_ERROR".to_string(),
                    message: message.clone(),
                    hint: None,
                    category: ErrorCategory::Api,
                    http_status: Some(*status_code),
                    request_id: correlation_id.clone(),
                    suggestions,
                    docs_url: None,
                    retry: None,
                    field_errors: None,
                }
            }
            ApiError::InvalidResponse { message } => ErrorInfo {
                code: "INVALID_RESPONSE".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::Api,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    "The API response did not match the expected shape; re-run with RUST_LOG=debug for details".to_string(),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ApiError::NetworkError { message } => ErrorInfo {
                code: "NETWORK_ERROR".to_string(),
                message: message.clone(),
                hint: None,
                category: ErrorCategory::NetworkError,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    "Check your internet connection".to_string(),
                    "Verify the API endpoint is accessible".to_string(),
                    "Check if a proxy or firewall is blocking the request".to_string(),
                ],
                docs_url: None,
                retry: Some(RetryInfo {
                    retryable: true,
                    retry_after_seconds: Some(5),
                    max_retries: Some(3),
                }),
                field_errors: None,
            },
            ApiError::Timeout { timeout_seconds } => ErrorInfo {
                code: "TIMEOUT".to_string(),
                message: format!("Request timed out after {} seconds", timeout_seconds),
                hint: None,
                category: ErrorCategory::NetworkError,
                http_status: Some(408),
                request_id: None,
                suggestions: vec![
                    "Try again - the server may be slow".to_string(),
                    "Use pagination to reduce response size".to_string(),
                    "Check your network connection".to_string(),
                ],
                docs_url: None,
                retry: Some(RetryInfo {
                    retryable: true,
                    retry_after_seconds: Some(5),
                    max_retries: Some(3),
                }),
                field_errors: None,
            },
        }
    }

    fn from_validation_error(error: &ValidationError) -> ErrorInfo {
        match error {
            ValidationError::InvalidArgument {
                argument,
                value,
                message,
                suggestion,
            } => ErrorInfo {
                code: "INVALID_ARGUMENT".to_string(),
                message: format!("Invalid argument '{}': {}", argument, message),
                hint: None,
                category: ErrorCategory::Validation,
                http_status: None,
                request_id: None,
                suggestions: vec![suggestion.clone(), format!("Provided value: '{}'", value)],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ValidationError::MissingArgument {
                argument,
                suggestion,
            } => ErrorInfo {
                code: "MISSING_ARGUMENT".to_string(),
                message: format!("Missing required argument: {}", argument),
                hint: None,
                category: ErrorCategory::Validation,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    suggestion.clone(),
                    format!("Use --{} <value> to provide this argument", argument),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
            ValidationError::InvalidJson {
                message,
                line,
                column,
            } => {
                let mut msg = format!("Invalid JSON: {}", message);
                if let (Some(l), Some(c)) = (line, column) {
                    msg.push_str(&format!(" at line {}, column {}", l, c));
                }

                ErrorInfo {
                    code: "INVALID_JSON".to_string(),
                    message: msg,
                    hint: None,
                    category: ErrorCategory::Validation,
                    http_status: None,
                    request_id: None,
                    suggestions: vec![
                        "Verify the JSON syntax is correct".to_string(),
                        "Use a JSON validator to check the input".to_string(),
                    ],
                    docs_url: None,
                    retry: None,
                    field_errors: None,
                }
            }
            ValidationError::InvalidProperty {
                property,
                valid_properties,
            } => ErrorInfo {
                code: "INVALID_PROPERTY".to_string(),
                message: format!("Invalid property: {}", property),
                hint: None,
                category: ErrorCategory::Validation,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    format!(
                        "Valid properties include: {}",
                        valid_properties
                            .iter()
                            .take(5)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    "Use 'hubspot discover properties <object>' for full list".to_string(),
                ],
                docs_url: None,
                retry: None,
                field_errors: None,
            },
        }
    }

    fn from_cache_error(error: &CacheError) -> ErrorInfo {
        let message = error.to_string();
        ErrorInfo {
            code: "CACHE_ERROR".to_string(),
            message,
            hint: None,
            category: ErrorCategory::CacheError,
            http_status: None,
            request_id: None,
            suggestions: vec![
                "Try using --no-cache to bypass the cache".to_string(),
                "Clear the cache directory and try again".to_string(),
            ],
            docs_url: None,
            retry: Some(RetryInfo {
                retryable: true,
                retry_after_seconds: None,
                max_retries: Some(1),
            }),
            field_errors: None,
        }
    }

    /// Output the error as pretty-printed JSON to stderr.
    pub fn print_json(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            eprintln!("{}", json);
        }
    }

    /// Output the error as a single-line JSON object to stderr.
    pub fn print_json_compact(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            eprintln!("{}", json);
        }
    }

    /// Output the error as plain text to stderr (table/csv modes).
    pub fn print_text(&self) {
        eprintln!("Error [{}]: {}", self.error.code, self.error.message);
        if let Some(hint) = &self.error.hint {
            eprintln!("Hint: {}", hint);
        }
    }
}

impl fmt::Display for ErrorResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.error.code, self.error.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exit_code_values() {
        assert_eq!(ExitCode::Success as u8, 0);
        assert_eq!(ExitCode::GeneralError as u8, 1);
        assert_eq!(ExitCode::ConfigurationError as u8, 2);
        assert_eq!(ExitCode::AuthenticationError as u8, 3);
        assert_eq!(ExitCode::AuthorizationError as u8, 4);
        assert_eq!(ExitCode::ValidationError as u8, 5);
        assert_eq!(ExitCode::NotFoundError as u8, 6);
        assert_eq!(ExitCode::RateLimitError as u8, 7);
        assert_eq!(ExitCode::ServerError as u8, 8);
        assert_eq!(ExitCode::NetworkError as u8, 9);
        assert_eq!(ExitCode::TimeoutError as u8, 10);
    }

    #[test]
    fn test_exit_code_from_i32() {
        let code: i32 = ExitCode::Success.into();
        assert_eq!(code, 0);

        let code: i32 = ExitCode::RateLimitError.into();
        assert_eq!(code, 7);
    }

    #[test]
    fn test_exit_code_from_config_error() {
        let error = HubspotError::Config(ConfigError::NotFound {
            path: "/some/path".to_string(),
        });
        let code = ExitCode::from(&error);
        assert_eq!(code, ExitCode::ConfigurationError);
    }

    #[test]
    fn test_exit_code_from_auth_error() {
        let error = HubspotError::Auth(AuthError::NoCredentials {
            suggestion: "Set token".to_string(),
        });
        let code = ExitCode::from(&error);
        assert_eq!(code, ExitCode::AuthenticationError);

        let error = HubspotError::Auth(AuthError::InsufficientScope {
            required_scopes: vec!["crm.objects.contacts.read".to_string()],
            current_scopes: vec![],
            suggestion: "Add scopes".to_string(),
        });
        let code = ExitCode::from(&error);
        assert_eq!(code, ExitCode::AuthorizationError);
    }

    #[test]
    fn test_exit_code_from_api_error() {
        let error = HubspotError::Api(ApiError::RateLimitExceeded {
            retry_after_seconds: Some(60),
            daily_remaining: Some(100),
            reset_at: None,
            policy: None,
        });
        assert_eq!(ExitCode::from(&error), ExitCode::RateLimitError);

        let error = HubspotError::Api(ApiError::NotFound {
            resource_type: "contact".to_string(),
            resource_id: "123".to_string(),
        });
        assert_eq!(ExitCode::from(&error), ExitCode::NotFoundError);

        let error = HubspotError::Api(ApiError::BadRequest {
            message: "Invalid".to_string(),
            field_errors: vec![],
        });
        assert_eq!(ExitCode::from(&error), ExitCode::ValidationError);

        let error = HubspotError::Api(ApiError::Timeout {
            timeout_seconds: 30,
        });
        assert_eq!(ExitCode::from(&error), ExitCode::TimeoutError);

        let error = HubspotError::Api(ApiError::Conflict {
            message: "exists".to_string(),
        });
        assert_eq!(ExitCode::from(&error), ExitCode::ValidationError);

        let error = HubspotError::Api(ApiError::UnexpectedStatus {
            status_code: 405,
            message: "nope".to_string(),
            correlation_id: None,
        });
        assert_eq!(ExitCode::from(&error), ExitCode::GeneralError);

        let error = HubspotError::DryRun(vec![]);
        assert_eq!(ExitCode::from(&error), ExitCode::Success);

        let error = HubspotError::PartialFailure {
            message: "1 failed".to_string(),
            failed: 1,
            total: 2,
        };
        assert_eq!(ExitCode::from(&error), ExitCode::GeneralError);
    }

    #[test]
    fn test_error_response_has_hint_and_daily_policy() {
        let error = HubspotError::Api(ApiError::RateLimitExceeded {
            retry_after_seconds: None,
            daily_remaining: Some(0),
            reset_at: None,
            policy: Some("DAILY".to_string()),
        });
        let response = ErrorResponse::from_error(&error);
        assert!(response.error.hint.is_some());
        assert_eq!(
            response.error.hint.as_ref(),
            response.error.suggestions.first()
        );
        assert!(!response.error.retry.as_ref().unwrap().retryable);
        let json = serde_json::to_value(&response).unwrap();
        assert_eq!(json["error"]["code"], "RATE_LIMIT_EXCEEDED");
        assert!(json["error"]["hint"].is_string());
    }

    #[test]
    fn test_error_response_from_rate_limit() {
        let error = HubspotError::Api(ApiError::RateLimitExceeded {
            retry_after_seconds: Some(60),
            daily_remaining: Some(500),
            reset_at: Some("2024-01-01T00:00:00Z".to_string()),
            policy: None,
        });

        let response = ErrorResponse::from_error(&error);
        assert!(!response.success);
        assert_eq!(response.error.code, "RATE_LIMIT_EXCEEDED");
        assert_eq!(response.error.category, ErrorCategory::RateLimit);
        assert_eq!(response.error.http_status, Some(429));
        assert!(response.error.retry.is_some());

        let retry = response.error.retry.unwrap();
        assert!(retry.retryable);
        assert_eq!(retry.retry_after_seconds, Some(60));
    }

    #[test]
    fn test_error_response_from_not_found() {
        let error = HubspotError::Api(ApiError::NotFound {
            resource_type: "contact".to_string(),
            resource_id: "12345".to_string(),
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "NOT_FOUND");
        assert_eq!(response.error.category, ErrorCategory::NotFound);
        assert!(response.error.message.contains("contact"));
        assert!(response.error.message.contains("12345"));
    }

    #[test]
    fn test_error_response_from_auth_no_credentials() {
        let error = HubspotError::Auth(AuthError::NoCredentials {
            suggestion: "Set HUBSPOT_ACCESS_TOKEN".to_string(),
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "NO_CREDENTIALS");
        assert_eq!(response.error.category, ErrorCategory::Authentication);
        assert!(response.error.docs_url.is_some());
    }

    #[test]
    fn test_error_response_from_validation() {
        let error = HubspotError::Validation(ValidationError::InvalidArgument {
            argument: "email".to_string(),
            value: "not-an-email".to_string(),
            message: "Invalid email format".to_string(),
            suggestion: "Use a valid email address".to_string(),
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "INVALID_ARGUMENT");
        assert_eq!(response.error.category, ErrorCategory::Validation);
        assert!(response
            .error
            .suggestions
            .iter()
            .any(|s| s.contains("email")));
    }

    #[test]
    fn test_error_response_from_bad_request_with_field_errors() {
        let error = HubspotError::Api(ApiError::BadRequest {
            message: "Validation failed".to_string(),
            field_errors: vec![FieldError {
                field: "email".to_string(),
                message: "Invalid format".to_string(),
                code: "INVALID_EMAIL".to_string(),
            }],
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "BAD_REQUEST");
        assert!(response.error.field_errors.is_some());
        assert_eq!(response.error.field_errors.unwrap().len(), 1);
    }

    #[test]
    fn test_error_response_from_server_error() {
        let error = HubspotError::Api(ApiError::ServerError {
            message: "Internal error".to_string(),
            status_code: 500,
            correlation_id: Some("abc-123".to_string()),
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "SERVER_ERROR");
        assert_eq!(response.error.http_status, Some(500));
        assert_eq!(response.error.request_id, Some("abc-123".to_string()));
        assert!(response.error.retry.unwrap().retryable);
    }

    #[test]
    fn test_error_response_from_network_error() {
        let error = HubspotError::Api(ApiError::NetworkError {
            message: "Connection refused".to_string(),
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "NETWORK_ERROR");
        assert_eq!(response.error.category, ErrorCategory::NetworkError);
        assert!(response.error.retry.unwrap().retryable);
    }

    #[test]
    fn test_error_response_from_config_not_found() {
        let error = HubspotError::Config(ConfigError::NotFound {
            path: "/home/user/.config/hubspot/config.toml".to_string(),
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "CONFIG_NOT_FOUND");
        assert_eq!(response.error.category, ErrorCategory::ConfigurationError);
    }

    #[test]
    fn test_error_response_from_profile_not_found() {
        let error = HubspotError::Config(ConfigError::ProfileNotFound {
            profile: "production".to_string(),
        });

        let response = ErrorResponse::from_error(&error);
        assert_eq!(response.error.code, "PROFILE_NOT_FOUND");
        assert!(response.error.message.contains("production"));
    }

    #[test]
    fn test_error_response_display() {
        let error = HubspotError::Api(ApiError::NotFound {
            resource_type: "deal".to_string(),
            resource_id: "999".to_string(),
        });

        let response = ErrorResponse::from_error(&error);
        let display = format!("{}", response);
        assert!(display.contains("NOT_FOUND"));
    }

    #[test]
    fn test_error_info_serialization() {
        let info = ErrorInfo {
            code: "TEST_ERROR".to_string(),
            message: "Test message".to_string(),
            hint: None,
            category: ErrorCategory::Validation,
            http_status: Some(400),
            request_id: None,
            suggestions: vec!["Try again".to_string()],
            docs_url: None,
            retry: None,
            field_errors: None,
        };

        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("TEST_ERROR"));
        assert!(json.contains("validation"));
        // Optional None fields should be skipped
        assert!(!json.contains("request_id"));
        assert!(!json.contains("docs_url"));
    }

    #[test]
    fn test_retry_info() {
        let retry = RetryInfo {
            retryable: true,
            retry_after_seconds: Some(30),
            max_retries: Some(3),
        };

        let json = serde_json::to_string(&retry).unwrap();
        let parsed: RetryInfo = serde_json::from_str(&json).unwrap();
        assert!(parsed.retryable);
        assert_eq!(parsed.retry_after_seconds, Some(30));
        assert_eq!(parsed.max_retries, Some(3));
    }

    #[test]
    fn test_field_error() {
        let error = FieldError {
            field: "phone".to_string(),
            message: "Invalid phone number".to_string(),
            code: "INVALID_PHONE".to_string(),
        };

        let json = serde_json::to_string(&error).unwrap();
        let parsed: FieldError = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.field, "phone");
        assert_eq!(parsed.code, "INVALID_PHONE");
    }

    #[test]
    fn test_error_category_serialization() {
        let categories = [
            (ErrorCategory::Authentication, "authentication"),
            (ErrorCategory::Authorization, "authorization"),
            (ErrorCategory::Validation, "validation"),
            (ErrorCategory::NotFound, "not_found"),
            (ErrorCategory::RateLimit, "rate_limit"),
            (ErrorCategory::ServerError, "server_error"),
            (ErrorCategory::NetworkError, "network_error"),
            (ErrorCategory::ConfigurationError, "configuration_error"),
            (ErrorCategory::CacheError, "cache_error"),
        ];

        for (category, expected) in categories {
            let json = serde_json::to_string(&category).unwrap();
            assert_eq!(json, format!("\"{}\"", expected));
        }
    }
}
