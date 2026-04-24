//! Common API types and utilities.

use serde::{Deserialize, Serialize};

/// HubSpot's minimum page size for list/search endpoints.
pub const MIN_PAGE_LIMIT: u32 = 1;

/// HubSpot's maximum page size for list/search endpoints.
pub const MAX_PAGE_LIMIT: u32 = 100;

/// Clamp a pagination limit to the HubSpot-supported range.
pub fn clamp_page_limit(limit: u32) -> u32 {
    limit.clamp(MIN_PAGE_LIMIT, MAX_PAGE_LIMIT)
}

/// Pagination parameters for list requests.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

impl ListParams {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(clamp_page_limit(limit));
        self
    }

    pub fn after(mut self, cursor: String) -> Self {
        self.after = Some(cursor);
        self
    }

    pub fn properties(mut self, props: Vec<String>) -> Self {
        self.properties = Some(props.join(","));
        self
    }

    pub fn archived(mut self, archived: bool) -> Self {
        self.archived = Some(archived);
        self
    }
}

/// HubSpot list response with pagination.
#[derive(Debug, Clone, Deserialize)]
pub struct ListResponse<T> {
    pub results: Vec<T>,
    #[serde(default)]
    pub paging: Option<Paging>,
}

/// Pagination info from HubSpot.
#[derive(Debug, Clone, Deserialize)]
pub struct Paging {
    pub next: Option<PagingNext>,
}

/// Next page cursor.
#[derive(Debug, Clone, Deserialize)]
pub struct PagingNext {
    pub after: String,
    #[serde(default)]
    pub link: Option<String>,
}

/// Search request body.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_groups: Option<Vec<FilterGroup>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sorts: Option<Vec<Sort>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

/// Filter group for search.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterGroup {
    pub filters: Vec<Filter>,
}

/// Individual filter.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub property_name: String,
    pub operator: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
}

/// Sort specification.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sort {
    pub property_name: String,
    pub direction: SortDirection,
}

/// Sort direction.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Search response.
#[derive(Debug, Clone, Deserialize)]
pub struct SearchResponse<T> {
    pub results: Vec<T>,
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub paging: Option<Paging>,
}

/// Batch create/update input.
#[derive(Debug, Clone, Serialize)]
pub struct BatchInput<T> {
    pub inputs: Vec<T>,
}

/// Batch response.
#[derive(Debug, Clone, Deserialize)]
pub struct BatchResponse<T> {
    pub results: Vec<T>,
    #[serde(default)]
    pub errors: Vec<BatchError>,
    #[serde(default, rename = "numErrors")]
    pub num_errors: usize,
    pub status: String,
}

/// Batch error.
#[derive(Debug, Clone, Deserialize)]
pub struct BatchError {
    pub status: String,
    pub category: String,
    pub message: String,
    #[serde(default)]
    pub context: serde_json::Value,
}
