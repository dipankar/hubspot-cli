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
    #[serde(default = "Vec::new")]
    pub results: Vec<T>,
    #[serde(default)]
    pub errors: Vec<BatchError>,
    #[serde(default, rename = "numErrors")]
    pub num_errors: usize,
    #[serde(default)]
    pub status: String,
}

/// Batch error.
#[derive(Debug, Clone, Deserialize)]
pub struct BatchError {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub context: serde_json::Value,
}

/// HubSpot's maximum number of inputs per batch request.
pub const MAX_BATCH_SIZE: usize = 100;

/// HubSpot's search endpoints stop paging after this many results.
pub const MAX_SEARCH_RESULTS: u64 = 10_000;

/// One page fetched by [`collect_pages`].
#[derive(Debug)]
pub struct Page<T> {
    pub results: Vec<T>,
    pub next_after: Option<String>,
    pub total: Option<u64>,
}

/// Results gathered across one or more pages.
#[derive(Debug)]
pub struct Collected<T> {
    pub results: Vec<T>,
    /// Cursor for the page after the last one fetched (None when exhausted).
    pub next_after: Option<String>,
    pub total: Option<u64>,
    pub pages: u32,
}

/// Follow `paging.next.after` cursors until `max_items` results are
/// collected (`None` = until the last page).
///
/// Page sizes never exceed the remaining count, so the returned cursor
/// points exactly at the first result not returned: passing it back as
/// `--after` continues without gaps or duplicates.
pub async fn collect_pages<T, F, Fut>(
    max_items: Option<u64>,
    start_after: Option<String>,
    page_cap: u32,
    mut fetch: F,
) -> crate::error::Result<Collected<T>>
where
    F: FnMut(u32, Option<String>) -> Fut,
    Fut: std::future::Future<Output = crate::error::Result<Page<T>>>,
{
    let page_cap = page_cap.max(1);
    let mut results: Vec<T> = Vec::new();
    let mut after = start_after;
    let mut total = None;
    let mut pages = 0u32;

    loop {
        let remaining = max_items.map(|m| m.saturating_sub(results.len() as u64));
        if remaining == Some(0) {
            break;
        }
        let size = remaining
            .map(|r| r.min(u64::from(page_cap)) as u32)
            .unwrap_or(page_cap);

        let page = fetch(size, after.clone()).await?;
        pages += 1;
        total = page.total.or(total);
        let got = page.results.len();
        results.extend(page.results);

        match page.next_after {
            // A cursor that does not move would loop forever.
            Some(next) if Some(&next) == after.as_ref() => break,
            Some(next) => after = Some(next),
            None => {
                after = None;
                break;
            }
        }
        if got == 0 {
            break;
        }
    }

    if let Some(m) = max_items {
        results.truncate(usize::try_from(m).unwrap_or(usize::MAX));
    }

    Ok(Collected {
        results,
        next_after: after,
        total,
        pages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simulates an API with `n` items, returning `(results, next)` pages.
    async fn fake_page(
        n: u32,
        size: u32,
        after: Option<String>,
    ) -> crate::error::Result<Page<u32>> {
        let start: u32 = after.map(|a| a.parse().unwrap()).unwrap_or(0);
        let end = (start + size).min(n);
        Ok(Page {
            results: (start..end).collect(),
            next_after: if end < n { Some(end.to_string()) } else { None },
            total: Some(u64::from(n)),
        })
    }

    #[tokio::test]
    async fn collects_all_pages() {
        let c = collect_pages(None, None, 100, |size, after| fake_page(250, size, after))
            .await
            .unwrap();
        assert_eq!(c.results.len(), 250);
        assert_eq!(c.pages, 3);
        assert!(c.next_after.is_none());
        assert_eq!(c.results, (0..250).collect::<Vec<_>>());
    }

    #[tokio::test]
    async fn stops_at_limit_with_exact_cursor() {
        let c = collect_pages(Some(150), None, 100, |size, after| {
            fake_page(250, size, after)
        })
        .await
        .unwrap();
        assert_eq!(c.results.len(), 150);
        assert_eq!(c.pages, 2);
        assert_eq!(c.next_after.as_deref(), Some("150"));
    }

    #[tokio::test]
    async fn single_small_page_matches_old_behaviour() {
        let c = collect_pages(Some(10), Some("20".into()), 100, |size, after| {
            fake_page(250, size, after)
        })
        .await
        .unwrap();
        assert_eq!(c.results, (20..30).collect::<Vec<_>>());
        assert_eq!(c.pages, 1);
        assert_eq!(c.next_after.as_deref(), Some("30"));
    }

    #[tokio::test]
    async fn stuck_cursor_terminates() {
        let c = collect_pages(None, None, 10, |_size, _after| async {
            Ok(Page {
                results: vec![1u32],
                next_after: Some("same".to_string()),
                total: None,
            })
        })
        .await
        .unwrap();
        assert_eq!(c.pages, 2);
    }
}
