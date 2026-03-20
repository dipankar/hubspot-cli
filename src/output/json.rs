//! JSON output formatter.

use serde::Serialize;

use crate::error::{ErrorResponse, HubspotError, Result};

use super::formatter::{OutputFormatter, SuccessResponse};

/// JSON output formatter.
pub struct JsonFormatter {
    pretty: bool,
}

impl JsonFormatter {
    /// Create a compact JSON formatter.
    pub fn compact() -> Self {
        Self { pretty: false }
    }

    /// Create a pretty-printed JSON formatter.
    pub fn pretty() -> Self {
        Self { pretty: true }
    }
}

impl OutputFormatter for JsonFormatter {
    fn format_success<T: Serialize>(&self, data: &T) -> Result<String> {
        let response = SuccessResponse::new(data);
        let json = if self.pretty {
            serde_json::to_string_pretty(&response)
        } else {
            serde_json::to_string(&response)
        };

        json.map_err(|e| {
            HubspotError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("JSON serialization error: {}", e),
            ))
        })
    }

    fn format_error(&self, error: &HubspotError) -> String {
        let response = ErrorResponse::from_error(error);
        if self.pretty {
            serde_json::to_string_pretty(&response).unwrap_or_else(|_| format!("{{\"error\": \"{}\"}}", error))
        } else {
            serde_json::to_string(&response).unwrap_or_else(|_| format!("{{\"error\": \"{}\"}}", error))
        }
    }
}

/// Format a value as JSON for output.
pub fn to_json<T: Serialize>(value: &T, pretty: bool) -> Result<String> {
    let json = if pretty {
        serde_json::to_string_pretty(value)
    } else {
        serde_json::to_string(value)
    };

    json.map_err(|e| {
        HubspotError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("JSON serialization error: {}", e),
        ))
    })
}

/// Format a success response with data.
pub fn success_json<T: Serialize>(data: &T, pretty: bool) -> Result<String> {
    let response = SuccessResponse::new(data);
    to_json(&response, pretty)
}
