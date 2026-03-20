//! Table and CSV output formatters.

use comfy_table::{presets::UTF8_FULL, Cell, ContentArrangement, Table};
use serde::Serialize;
use serde_json::Value;

use crate::error::{ErrorResponse, HubspotError, Result};

use super::formatter::OutputFormatter;

/// Table output formatter for human-readable output.
pub struct TableFormatter;

impl TableFormatter {
    pub fn new() -> Self {
        Self
    }

    /// Create a table from JSON data.
    fn create_table(&self, data: &Value) -> Table {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .set_content_arrangement(ContentArrangement::Dynamic);

        match data {
            Value::Array(arr) => {
                if let Some(first) = arr.first() {
                    // Get headers from first object
                    if let Value::Object(obj) = first {
                        let headers: Vec<Cell> = obj.keys().map(|k| Cell::new(k)).collect();
                        table.set_header(headers);

                        // Add rows
                        for item in arr {
                            if let Value::Object(row_obj) = item {
                                let row: Vec<Cell> = obj
                                    .keys()
                                    .map(|k| {
                                        let val = row_obj.get(k).unwrap_or(&Value::Null);
                                        Cell::new(format_value(val))
                                    })
                                    .collect();
                                table.add_row(row);
                            }
                        }
                    }
                }
            }
            Value::Object(obj) => {
                // Single object - show as key-value pairs
                table.set_header(vec![Cell::new("Property"), Cell::new("Value")]);
                for (key, value) in obj {
                    table.add_row(vec![Cell::new(key), Cell::new(format_value(value))]);
                }
            }
            _ => {
                table.add_row(vec![Cell::new(format_value(data))]);
            }
        }

        table
    }
}

impl Default for TableFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputFormatter for TableFormatter {
    fn format_success<T: Serialize>(&self, data: &T) -> Result<String> {
        let value = serde_json::to_value(data).map_err(|e| {
            HubspotError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Serialization error: {}", e),
            ))
        })?;

        let table = self.create_table(&value);
        Ok(table.to_string())
    }

    fn format_error(&self, error: &HubspotError) -> String {
        let response = ErrorResponse::from_error(error);
        format!(
            "Error: {}\n\nCode: {}\nCategory: {:?}\n\nSuggestions:\n{}",
            response.error.message,
            response.error.code,
            response.error.category,
            response
                .error
                .suggestions
                .iter()
                .map(|s| format!("  - {}", s))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

/// CSV output formatter.
pub struct CsvFormatter;

impl CsvFormatter {
    pub fn new() -> Self {
        Self
    }

    fn to_csv(&self, data: &Value) -> String {
        match data {
            Value::Array(arr) => {
                if arr.is_empty() {
                    return String::new();
                }

                let mut lines = Vec::new();

                // Get headers from first object
                if let Some(Value::Object(first)) = arr.first() {
                    let headers: Vec<String> = first.keys().cloned().collect();
                    lines.push(headers.join(","));

                    // Add rows
                    for item in arr {
                        if let Value::Object(obj) = item {
                            let row: Vec<String> = first
                                .keys()
                                .map(|k| {
                                    let val = obj.get(k).unwrap_or(&Value::Null);
                                    escape_csv(format_value(val))
                                })
                                .collect();
                            lines.push(row.join(","));
                        }
                    }
                }

                lines.join("\n")
            }
            Value::Object(obj) => {
                let headers: Vec<String> = obj.keys().cloned().collect();
                let values: Vec<String> = obj
                    .values()
                    .map(|v| escape_csv(format_value(v)))
                    .collect();

                format!("{}\n{}", headers.join(","), values.join(","))
            }
            _ => format_value(data),
        }
    }
}

impl Default for CsvFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputFormatter for CsvFormatter {
    fn format_success<T: Serialize>(&self, data: &T) -> Result<String> {
        let value = serde_json::to_value(data).map_err(|e| {
            HubspotError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("Serialization error: {}", e),
            ))
        })?;

        Ok(self.to_csv(&value))
    }

    fn format_error(&self, error: &HubspotError) -> String {
        // CSV format for errors: code,message
        let response = ErrorResponse::from_error(error);
        format!(
            "code,message\n{},\"{}\"",
            response.error.code,
            response.error.message.replace('"', "\"\"")
        )
    }
}

/// Format a JSON value as a string for table/CSV display.
fn format_value(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(arr) => {
            let items: Vec<String> = arr.iter().map(format_value).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Object(obj) => {
            // For nested objects, just show {...} or key count
            if obj.is_empty() {
                "{}".to_string()
            } else {
                format!("{{...{} keys}}", obj.len())
            }
        }
    }
}

/// Escape a value for CSV output.
fn escape_csv(value: String) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}
