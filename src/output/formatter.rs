//! Output formatter and utilities.

use serde::Serialize;

use crate::cli::OutputFormat;
use crate::error::{ErrorResponse, HubspotError, Result};

/// Output formatter enum for different output formats.
#[derive(Debug, Clone)]
pub enum Formatter {
    Json { pretty: bool },
    Table,
    Csv,
}

impl Formatter {
    /// Create a formatter from OutputFormat.
    pub fn from_format(format: OutputFormat) -> Self {
        match format {
            OutputFormat::Json => Self::Json { pretty: false },
            OutputFormat::JsonPretty => Self::Json { pretty: true },
            OutputFormat::Table => Self::Table,
            OutputFormat::Csv => Self::Csv,
        }
    }

    /// Format a successful response.
    pub fn format_success<T: Serialize>(&self, data: &T) -> Result<String> {
        match self {
            Self::Json { pretty } => {
                let response = SuccessResponse::new(data);
                let json = if *pretty {
                    serde_json::to_string_pretty(&response)
                } else {
                    serde_json::to_string(&response)
                };
                json.map_err(|e| {
                    HubspotError::Io(std::io::Error::other(format!(
                        "JSON serialization error: {}",
                        e
                    )))
                })
            }
            Self::Table => {
                let value = serde_json::to_value(data).map_err(|e| {
                    HubspotError::Io(std::io::Error::other(format!("Serialization error: {}", e)))
                })?;
                Ok(format_as_table(&tabular(value)))
            }
            Self::Csv => {
                let value = serde_json::to_value(data).map_err(|e| {
                    HubspotError::Io(std::io::Error::other(format!("Serialization error: {}", e)))
                })?;
                Ok(format_as_csv(&tabular(value)))
            }
        }
    }

    /// Format an error response.
    pub fn format_error(&self, error: &HubspotError) -> String {
        let response = ErrorResponse::from_error(error);
        match self {
            Self::Json { pretty } => {
                if *pretty {
                    serde_json::to_string_pretty(&response)
                        .unwrap_or_else(|_| format!("{{\"error\": \"{}\"}}", error))
                } else {
                    serde_json::to_string(&response)
                        .unwrap_or_else(|_| format!("{{\"error\": \"{}\"}}", error))
                }
            }
            Self::Table => {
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
            Self::Csv => {
                format!(
                    "code,message\n{},\"{}\"",
                    response.error.code,
                    response.error.message.replace('"', "\"\"")
                )
            }
        }
    }

    /// Print a successful response to stdout.
    pub fn print_success<T: Serialize>(&self, data: &T) -> Result<()> {
        let output = self.format_success(data)?;
        println!("{}", output);
        Ok(())
    }

    /// Print a list of results with paging info to stdout.
    ///
    /// JSON modes emit the `{success, data, paging}` envelope; table and CSV
    /// modes render the items only.
    pub fn print_list<T: Serialize>(&self, data: &T, paging: Option<PagingInfo>) -> Result<()> {
        self.print_envelope(true, data, paging)
    }

    /// Print an envelope with an explicit `success` flag (used for batch
    /// reports where some items failed).
    pub fn print_envelope<T: Serialize>(
        &self,
        success: bool,
        data: &T,
        paging: Option<PagingInfo>,
    ) -> Result<()> {
        match self {
            Self::Json { pretty } => {
                let response = SuccessResponse {
                    success,
                    data,
                    paging,
                    metadata: None,
                };
                let json = if *pretty {
                    serde_json::to_string_pretty(&response)
                } else {
                    serde_json::to_string(&response)
                }
                .map_err(|e| {
                    HubspotError::Io(std::io::Error::other(format!(
                        "JSON serialization error: {}",
                        e
                    )))
                })?;
                println!("{}", json);
                Ok(())
            }
            _ => self.print_success(data),
        }
    }

    /// Print an error response to stderr.
    pub fn print_error(&self, error: &HubspotError) {
        let output = self.format_error(error);
        eprintln!("{}", output);
    }
}

/// Standard response wrapper for JSON output.
#[derive(Debug, Serialize)]
pub struct SuccessResponse<'a, T: Serialize> {
    pub success: bool,
    pub data: &'a T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paging: Option<PagingInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ResponseMetadata>,
}

impl<'a, T: Serialize> SuccessResponse<'a, T> {
    /// Create a new success response without paging.
    pub fn new(data: &'a T) -> Self {
        Self {
            success: true,
            data,
            paging: None,
            metadata: None,
        }
    }

    /// Create a success response with paging info.
    pub fn with_paging(data: &'a T, paging: PagingInfo) -> Self {
        Self {
            success: true,
            data,
            paging: Some(paging),
            metadata: None,
        }
    }
}

/// Pagination information.
#[derive(Debug, Clone, Serialize)]
pub struct PagingInfo {
    /// Cursor for the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Whether there are more results.
    pub has_more: bool,
    /// Total count (if available).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
}

impl PagingInfo {
    /// Create paging info indicating no more results.
    pub fn end() -> Self {
        Self {
            next_cursor: None,
            has_more: false,
            total: None,
        }
    }

    /// Create paging info with a next cursor.
    pub fn next(cursor: String) -> Self {
        Self {
            next_cursor: Some(cursor),
            has_more: true,
            total: None,
        }
    }
}

/// Response metadata.
#[derive(Debug, Clone, Serialize)]
pub struct ResponseMetadata {
    /// Request ID for debugging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Timestamp of the response.
    pub timestamp: String,
    /// Whether the response was from cache.
    pub cached: bool,
    /// Cache TTL remaining (seconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_ttl_remaining: Option<u64>,
}

impl ResponseMetadata {
    /// Create metadata for a fresh (non-cached) response.
    pub fn fresh(request_id: Option<String>) -> Self {
        Self {
            request_id,
            timestamp: rfc3339_now(),
            cached: false,
            cache_ttl_remaining: None,
        }
    }

    /// Create metadata for a cached response.
    pub fn cached(ttl_remaining: u64) -> Self {
        Self {
            request_id: None,
            timestamp: rfc3339_now(),
            cached: true,
            cache_ttl_remaining: Some(ttl_remaining),
        }
    }
}

/// Current UTC time as an RFC 3339 string (second precision, `Z` suffix).
pub fn rfc3339_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_rfc3339(secs)
}

/// Format seconds since the Unix epoch as `YYYY-MM-DDTHH:MM:SSZ`.
fn format_rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year,
        month,
        day,
        rem / 3_600,
        (rem % 3_600) / 60,
        rem % 60
    )
}

/// Create an output formatter for the given format.
pub fn create_formatter(format: OutputFormat) -> Formatter {
    Formatter::from_format(format)
}

/// Prepare a value for table/CSV output: CRM records
/// (`{id, properties: {...}, ...}`) become flat rows of `id` plus each
/// property, and every row gets the union of all columns.
fn tabular(value: serde_json::Value) -> serde_json::Value {
    use serde_json::{Map, Value};

    fn flatten(item: Value) -> Value {
        match item {
            Value::Object(mut obj) => match obj.remove("properties") {
                Some(Value::Object(props)) => {
                    let mut row = Map::new();
                    if let Some(id) = obj.remove("id") {
                        row.insert("id".to_string(), id);
                    }
                    for (k, v) in props {
                        row.insert(k, v);
                    }
                    Value::Object(row)
                }
                Some(other) => {
                    obj.insert("properties".to_string(), other);
                    Value::Object(obj)
                }
                None => Value::Object(obj),
            },
            other => other,
        }
    }

    match value {
        Value::Array(items) => {
            let rows: Vec<Value> = items.into_iter().map(flatten).collect();
            let mut columns: Vec<String> = Vec::new();
            for row in &rows {
                if let Value::Object(obj) = row {
                    for k in obj.keys() {
                        if !columns.contains(k) {
                            columns.push(k.clone());
                        }
                    }
                }
            }
            Value::Array(
                rows.into_iter()
                    .map(|row| match row {
                        Value::Object(mut obj) => {
                            for c in &columns {
                                obj.entry(c.clone()).or_insert(Value::Null);
                            }
                            Value::Object(obj)
                        }
                        other => other,
                    })
                    .collect(),
            )
        }
        Value::Object(_) => flatten(value),
        other => other,
    }
}

/// Format JSON value as a simple table string.
fn format_as_table(value: &serde_json::Value) -> String {
    use comfy_table::{presets::UTF8_FULL, Cell, ContentArrangement, Table};

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    match value {
        serde_json::Value::Array(arr) => {
            if let Some(serde_json::Value::Object(first)) = arr.first() {
                let headers: Vec<Cell> = first.keys().map(Cell::new).collect();
                table.set_header(headers);

                for item in arr {
                    if let serde_json::Value::Object(row_obj) = item {
                        let row: Vec<Cell> = first
                            .keys()
                            .map(|k| {
                                let val = row_obj.get(k).unwrap_or(&serde_json::Value::Null);
                                Cell::new(format_json_value(val))
                            })
                            .collect();
                        table.add_row(row);
                    }
                }
            }
        }
        serde_json::Value::Object(obj) => {
            table.set_header(vec![Cell::new("Property"), Cell::new("Value")]);
            for (key, val) in obj {
                table.add_row(vec![Cell::new(key), Cell::new(format_json_value(val))]);
            }
        }
        _ => {
            table.add_row(vec![Cell::new(format_json_value(value))]);
        }
    }

    table.to_string()
}

/// Format JSON value as CSV.
fn format_as_csv(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Array(arr) => {
            if arr.is_empty() {
                return String::new();
            }

            let mut lines = Vec::new();

            if let Some(serde_json::Value::Object(first)) = arr.first() {
                let headers: Vec<String> = first.keys().cloned().collect();
                lines.push(headers.join(","));

                for item in arr {
                    if let serde_json::Value::Object(obj) = item {
                        let row: Vec<String> = first
                            .keys()
                            .map(|k| {
                                let val = obj.get(k).unwrap_or(&serde_json::Value::Null);
                                escape_csv(format_json_value(val))
                            })
                            .collect();
                        lines.push(row.join(","));
                    }
                }
            }

            lines.join("\n")
        }
        serde_json::Value::Object(obj) => {
            let headers: Vec<String> = obj.keys().cloned().collect();
            let values: Vec<String> = obj
                .values()
                .map(|v| escape_csv(format_json_value(v)))
                .collect();

            format!("{}\n{}", headers.join(","), values.join(","))
        }
        _ => format_json_value(value),
    }
}

/// Format a JSON value as a string.
fn format_json_value(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(arr) => {
            let items: Vec<String> = arr.iter().map(format_json_value).collect();
            format!("[{}]", items.join(", "))
        }
        serde_json::Value::Object(obj) => {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_tabular_flattens_crm_records() {
        let v = tabular(json!([
            {"id": "1", "properties": {"email": "a@x.com"}, "archived": false},
            {"id": "2", "properties": {"email": "b@x.com", "phone": "123"}}
        ]));
        let csv = format_as_csv(&v);
        let mut lines = csv.lines();
        let header = lines.next().unwrap();
        assert!(header.contains("id") && header.contains("email") && header.contains("phone"));
        assert!(csv.contains("a@x.com"));
        assert!(csv.contains("123"));
    }

    #[test]
    fn test_format_rfc3339() {
        assert_eq!(format_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_rfc3339(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(format_rfc3339(1_765_756_799), "2025-12-14T23:59:59Z");
        assert_eq!(format_rfc3339(1_798_761_599), "2026-12-31T23:59:59Z");
        assert_eq!(format_rfc3339(4_107_542_400), "2100-03-01T00:00:00Z");
    }

    #[test]
    fn test_formatter_from_format() {
        let f = Formatter::from_format(OutputFormat::Json);
        assert!(matches!(f, Formatter::Json { pretty: false }));

        let f = Formatter::from_format(OutputFormat::JsonPretty);
        assert!(matches!(f, Formatter::Json { pretty: true }));

        let f = Formatter::from_format(OutputFormat::Table);
        assert!(matches!(f, Formatter::Table));

        let f = Formatter::from_format(OutputFormat::Csv);
        assert!(matches!(f, Formatter::Csv));
    }

    #[test]
    fn test_format_success_json() {
        let formatter = Formatter::Json { pretty: false };
        let data = json!({"name": "test"});
        let result = formatter.format_success(&data).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        assert_eq!(parsed["success"], true);
        assert_eq!(parsed["data"]["name"], "test");
    }

    #[test]
    fn test_format_success_json_pretty() {
        let formatter = Formatter::Json { pretty: true };
        let data = json!({"name": "test"});
        let result = formatter.format_success(&data).unwrap();

        // Pretty JSON should contain newlines and indentation
        assert!(result.contains('\n'));
        assert!(result.contains("  ")); // indentation
    }

    #[test]
    fn test_format_success_table_object() {
        let formatter = Formatter::Table;
        let data = json!({"name": "John", "email": "john@example.com"});
        let result = formatter.format_success(&data).unwrap();

        // Table should contain the property names and values
        assert!(result.contains("name"));
        assert!(result.contains("John"));
        assert!(result.contains("email"));
    }

    #[test]
    fn test_format_success_table_array() {
        let formatter = Formatter::Table;
        let data = json!([
            {"id": "1", "name": "Alice"},
            {"id": "2", "name": "Bob"}
        ]);
        let result = formatter.format_success(&data).unwrap();

        assert!(result.contains("id"));
        assert!(result.contains("name"));
        assert!(result.contains("Alice"));
        assert!(result.contains("Bob"));
    }

    #[test]
    fn test_format_success_csv_array() {
        let formatter = Formatter::Csv;
        let data = json!([
            {"id": "1", "name": "Alice"},
            {"id": "2", "name": "Bob"}
        ]);
        let result = formatter.format_success(&data).unwrap();

        // CSV should have headers and rows
        let lines: Vec<&str> = result.lines().collect();
        assert!(lines.len() >= 2);
    }

    #[test]
    fn test_format_success_csv_object() {
        let formatter = Formatter::Csv;
        let data = json!({"id": "1", "name": "Test"});
        let result = formatter.format_success(&data).unwrap();

        // Single object should produce header + 1 row
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_format_json_value_primitives() {
        assert_eq!(format_json_value(&json!(null)), "");
        assert_eq!(format_json_value(&json!(true)), "true");
        assert_eq!(format_json_value(&json!(false)), "false");
        assert_eq!(format_json_value(&json!(42)), "42");
        assert_eq!(format_json_value(&json!(3.14)), "3.14");
        assert_eq!(format_json_value(&json!("hello")), "hello");
    }

    #[test]
    fn test_format_json_value_array() {
        let result = format_json_value(&json!([1, 2, 3]));
        assert_eq!(result, "[1, 2, 3]");
    }

    #[test]
    fn test_format_json_value_object() {
        let result = format_json_value(&json!({}));
        assert_eq!(result, "{}");

        let result = format_json_value(&json!({"a": 1, "b": 2}));
        assert_eq!(result, "{...2 keys}");
    }

    #[test]
    fn test_escape_csv_no_special_chars() {
        assert_eq!(escape_csv("hello".to_string()), "hello");
        assert_eq!(escape_csv("test123".to_string()), "test123");
    }

    #[test]
    fn test_escape_csv_with_comma() {
        assert_eq!(escape_csv("hello, world".to_string()), "\"hello, world\"");
    }

    #[test]
    fn test_escape_csv_with_quotes() {
        assert_eq!(escape_csv("say \"hi\"".to_string()), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn test_escape_csv_with_newline() {
        assert_eq!(escape_csv("line1\nline2".to_string()), "\"line1\nline2\"");
    }

    #[test]
    fn test_paging_info_end() {
        let paging = PagingInfo::end();
        assert!(!paging.has_more);
        assert!(paging.next_cursor.is_none());
        assert!(paging.total.is_none());
    }

    #[test]
    fn test_paging_info_next() {
        let paging = PagingInfo::next("cursor123".to_string());
        assert!(paging.has_more);
        assert_eq!(paging.next_cursor.unwrap(), "cursor123");
    }

    #[test]
    fn test_success_response_new() {
        let data = "test";
        let response = SuccessResponse::new(&data);
        assert!(response.success);
        assert!(response.paging.is_none());
        assert!(response.metadata.is_none());
    }

    #[test]
    fn test_success_response_with_paging() {
        let data = vec![1, 2, 3];
        let paging = PagingInfo::next("next".to_string());
        let response = SuccessResponse::with_paging(&data, paging);
        assert!(response.success);
        assert!(response.paging.is_some());
    }

    #[test]
    fn test_response_metadata_fresh() {
        let meta = ResponseMetadata::fresh(Some("req-123".to_string()));
        assert!(!meta.cached);
        assert_eq!(meta.request_id.unwrap(), "req-123");
        assert!(meta.cache_ttl_remaining.is_none());
    }

    #[test]
    fn test_response_metadata_cached() {
        let meta = ResponseMetadata::cached(300);
        assert!(meta.cached);
        assert_eq!(meta.cache_ttl_remaining.unwrap(), 300);
        assert!(meta.request_id.is_none());
    }

    #[test]
    fn test_create_formatter() {
        let f = create_formatter(OutputFormat::Json);
        assert!(matches!(f, Formatter::Json { pretty: false }));
    }
}
