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
                ApiError::NetworkError { .. } => ExitCode::NetworkError,
                ApiError::Timeout { .. } => ExitCode::TimeoutError,
            },
            HubspotError::Validation(_) => ExitCode::ValidationError,
            HubspotError::Cache(_) => ExitCode::GeneralError,
            HubspotError::Io(_) => ExitCode::GeneralError,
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
    MissingArgument { argument: String, suggestion: String },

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
            HubspotError::Io(e) => ErrorInfo {
                code: "IO_ERROR".to_string(),
                message: e.to_string(),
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
            ConfigError::Invalid { message, suggestion } => ErrorInfo {
                code: "CONFIG_INVALID".to_string(),
                message: message.clone(),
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
                category: ErrorCategory::Authentication,
                http_status: Some(401),
                request_id: None,
                suggestions: vec![
                    suggestion.clone(),
                    "Set HUBSPOT_ACCESS_TOKEN environment variable".to_string(),
                    "Create a private access token at https://app.hubspot.com/private-apps/"
                        .to_string(),
                ],
                docs_url: Some(
                    "https://developers.hubspot.com/docs/api/private-apps".to_string(),
                ),
                retry: None,
                field_errors: None,
            },
            AuthError::InvalidToken { suggestion } => ErrorInfo {
                code: "INVALID_TOKEN".to_string(),
                message: "Invalid or expired access token".to_string(),
                category: ErrorCategory::Authentication,
                http_status: Some(401),
                request_id: None,
                suggestions: vec![
                    suggestion.clone(),
                    "Generate a new private access token".to_string(),
                    "Run 'hubspot auth status' to check token validity".to_string(),
                ],
                docs_url: Some(
                    "https://developers.hubspot.com/docs/api/private-apps".to_string(),
                ),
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
                category: ErrorCategory::Authorization,
                http_status: Some(403),
                request_id: None,
                suggestions: vec![
                    format!("Required scopes: {}", required_scopes.join(", ")),
                    format!("Current scopes: {}", current_scopes.join(", ")),
                    suggestion.clone(),
                    "Regenerate your access token with the required scopes".to_string(),
                ],
                docs_url: Some(
                    "https://developers.hubspot.com/docs/api/oauth/tokens".to_string(),
                ),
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
                reset_at,
            } => {
                let mut suggestions = vec![];
                if let Some(seconds) = retry_after_seconds {
                    suggestions.push(format!("Wait {} seconds before retrying", seconds));
                }
                suggestions.push("Use batch operations to reduce API calls".to_string());
                suggestions.push("Check rate limit status with 'hubspot discover rate-limits'".to_string());
                if let Some(remaining) = daily_remaining {
                    suggestions.push(format!("Daily requests remaining: {}", remaining));
                }

                ErrorInfo {
                    code: "RATE_LIMIT_EXCEEDED".to_string(),
                    message: "API rate limit exceeded".to_string(),
                    category: ErrorCategory::RateLimit,
                    http_status: Some(429),
                    request_id: None,
                    suggestions,
                    docs_url: Some(
                        "https://developers.hubspot.com/docs/api/usage-details".to_string(),
                    ),
                    retry: Some(RetryInfo {
                        retryable: true,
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
                message: format!("{} with id '{}' not found", resource_type, resource_id),
                category: ErrorCategory::NotFound,
                http_status: Some(404),
                request_id: None,
                suggestions: vec![
                    format!("Verify the {} ID is correct", resource_type),
                    format!(
                        "Use 'hubspot crm {} list' to find valid IDs",
                        resource_type.to_lowercase()
                    ),
                    "Check if the resource was deleted".to_string(),
                ],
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
                    suggestions
                        .push(format!("Reference correlation ID for support: {}", id));
                }

                ErrorInfo {
                    code: "SERVER_ERROR".to_string(),
                    message: message.clone(),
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
            ApiError::NetworkError { message } => ErrorInfo {
                code: "NETWORK_ERROR".to_string(),
                message: message.clone(),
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
                category: ErrorCategory::Validation,
                http_status: None,
                request_id: None,
                suggestions: vec![
                    suggestion.clone(),
                    format!("Provided value: '{}'", value),
                ],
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

    /// Output the error as JSON to stderr.
    pub fn print_json(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            eprintln!("{}", json);
        }
    }
}

impl fmt::Display for ErrorResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.error.code, self.error.message)
    }
}
