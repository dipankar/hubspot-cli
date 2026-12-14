//! CRM API client for HubSpot CRM objects.

use std::sync::Arc;

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

use crate::api::client::{ApiClient, Idempotency};
use crate::api::common::{
    clamp_page_limit, collect_pages, BatchInput, BatchResponse, Collected, ListParams,
    ListResponse, Page, SearchRequest, SearchResponse, MAX_BATCH_SIZE, MAX_PAGE_LIMIT,
};
use crate::error::{ApiError, ErrorResponse, HubspotError, Result, ValidationError};
use crate::models::crm::{CreateInput, UpdateInput};

/// Attach the object type and ID to a bare 404 from the HTTP layer.
fn with_resource(err: HubspotError, object_type: &str, id: &str) -> HubspotError {
    match err {
        HubspotError::Api(ApiError::NotFound { .. }) => HubspotError::Api(ApiError::NotFound {
            resource_type: object_type.to_string(),
            resource_id: id.to_string(),
        }),
        other => other,
    }
}

/// Generic CRM object API client.
pub struct CrmObjectApi {
    client: Arc<ApiClient>,
    object_type: String,
}

impl CrmObjectApi {
    /// Create a new CRM object API client.
    pub fn new(client: Arc<ApiClient>, object_type: &str) -> Self {
        Self {
            client,
            object_type: object_type.to_string(),
        }
    }

    /// List objects with pagination.
    pub async fn list<T: DeserializeOwned>(
        &self,
        mut params: ListParams,
    ) -> Result<ListResponse<T>> {
        if let Some(limit) = params.limit {
            params.limit = Some(clamp_page_limit(limit));
        }
        let path = format!("/crm/v3/objects/{}", self.object_type);
        self.client.get_with_query(&path, &params).await
    }

    /// The object type this client targets (e.g. `contacts`).
    pub fn object_type(&self) -> &str {
        &self.object_type
    }

    /// List objects, following `paging.next.after` until `max_items` results
    /// are collected (`None` = every page).
    pub async fn list_collect<T: DeserializeOwned>(
        &self,
        base: ListParams,
        max_items: Option<u64>,
    ) -> Result<Collected<T>> {
        let start = base.after.clone();
        collect_pages(max_items, start, MAX_PAGE_LIMIT, |size, after| {
            let mut params = base.clone();
            params.limit = Some(size);
            params.after = after;
            async move {
                let resp: ListResponse<T> = self.list(params).await?;
                Ok(Page {
                    results: resp.results,
                    next_after: resp.paging.and_then(|p| p.next).map(|n| n.after),
                    total: None,
                })
            }
        })
        .await
    }

    /// Search, following cursors until `max_items` results are collected.
    /// HubSpot stops search paging at 10,000 results.
    pub async fn search_collect<T: DeserializeOwned>(
        &self,
        base: SearchRequest,
        max_items: u64,
    ) -> Result<Collected<T>> {
        let start = base.after.clone();
        collect_pages(Some(max_items), start, MAX_PAGE_LIMIT, |size, after| {
            let mut req = base.clone();
            req.limit = Some(size);
            req.after = after;
            async move {
                let resp: SearchResponse<T> = self.search(req).await?;
                Ok(Page {
                    results: resp.results,
                    next_after: resp.paging.and_then(|p| p.next).map(|n| n.after),
                    total: Some(resp.total),
                })
            }
        })
        .await
    }

    /// Get a single object by ID.
    pub async fn get<T: DeserializeOwned>(
        &self,
        id: &str,
        properties: Option<Vec<String>>,
    ) -> Result<T> {
        let path = format!("/crm/v3/objects/{}/{}", self.object_type, id);

        // Check cache first
        let cache_key = format!("{}:{}", self.object_type, id);
        if let Some((cached, _ttl)) = self.client.cache().get::<T>(&cache_key).await {
            return Ok(cached);
        }

        let result: T = if let Some(props) = properties {
            let query = [("properties", props.join(","))];
            self.client.get_with_query(&path, &query).await
        } else {
            self.client.get(&path).await
        }
        .map_err(|e| with_resource(e, &self.object_type, id))?;

        // Cache the result
        // Note: We'd need T: Serialize to cache, which complicates the trait bounds
        // For simplicity, caching is handled at a higher level

        Ok(result)
    }

    /// Create a new object.
    pub async fn create<T: DeserializeOwned>(&self, input: CreateInput) -> Result<T> {
        let path = format!("/crm/v3/objects/{}", self.object_type);
        self.client.post(&path, &input).await
    }

    /// Update an existing object.
    pub async fn update<T: DeserializeOwned>(&self, id: &str, input: UpdateInput) -> Result<T> {
        let path = format!("/crm/v3/objects/{}/{}", self.object_type, id);
        self.client
            .patch(&path, &input)
            .await
            .map_err(|e| with_resource(e, &self.object_type, id))
    }

    /// Delete an object.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let path = format!("/crm/v3/objects/{}/{}", self.object_type, id);
        self.client
            .delete(&path)
            .await
            .map_err(|e| with_resource(e, &self.object_type, id))
    }

    /// Search objects.
    pub async fn search<T: DeserializeOwned>(
        &self,
        mut request: SearchRequest,
    ) -> Result<SearchResponse<T>> {
        if let Some(limit) = request.limit {
            request.limit = Some(clamp_page_limit(limit));
        }
        let path = format!("/crm/v3/objects/{}/search", self.object_type);
        self.client.post_read(&path, &request).await
    }

    /// Batch create objects (one request; at most 100 inputs).
    pub async fn batch_create<T: DeserializeOwned>(
        &self,
        inputs: Vec<CreateInput>,
    ) -> Result<BatchResponse<T>> {
        let path = format!("/crm/v3/objects/{}/batch/create", self.object_type);
        let body = BatchInput { inputs };
        self.client.post(&path, &body).await
    }

    /// Batch update objects (one request; at most 100 inputs).
    pub async fn batch_update<T: DeserializeOwned>(
        &self,
        inputs: Vec<BatchUpdateInput>,
    ) -> Result<BatchResponse<T>> {
        let path = format!("/crm/v3/objects/{}/batch/update", self.object_type);
        let body = BatchInput { inputs };
        self.client.post_with(&path, &body, Idempotency::Safe).await
    }

    /// Batch read objects by ID (one request; at most 100 IDs).
    pub async fn batch_read<T: DeserializeOwned>(
        &self,
        ids: Vec<String>,
        properties: Option<Vec<String>>,
    ) -> Result<BatchResponse<T>> {
        let path = format!("/crm/v3/objects/{}/batch/read", self.object_type);
        let body = BatchReadInput {
            inputs: ids.into_iter().map(|id| IdInput { id }).collect(),
            properties: properties.unwrap_or_default(),
        };
        self.client.post_read(&path, &body).await
    }

    /// Run a batch operation of any size by splitting `inputs` into chunks of
    /// 100 (HubSpot's per-request maximum).
    ///
    /// Every chunk is attempted even if an earlier one fails, so the report
    /// says exactly which inputs succeeded. In dry-run mode nothing is sent
    /// and the planned requests (one per chunk) are returned as
    /// [`HubspotError::DryRun`].
    pub async fn batch_chunked(&self, op: BatchOp, inputs: Vec<Value>) -> Result<BatchReport> {
        let path = format!("/crm/v3/objects/{}/batch/{}", self.object_type, op.as_str());
        let total = inputs.len();
        let chunks: Vec<Vec<Value>> = inputs.chunks(MAX_BATCH_SIZE).map(|c| c.to_vec()).collect();

        let body_for = |chunk: &Vec<Value>| -> Value {
            match &op {
                BatchOp::Read { properties } => serde_json::json!({
                    "inputs": chunk,
                    "properties": properties,
                }),
                _ => serde_json::json!({ "inputs": chunk }),
            }
        };

        if self.client.is_dry_run() {
            let planned = chunks
                .iter()
                .map(|c| {
                    self.client
                        .plan(reqwest::Method::POST, &path, Some(&body_for(c)))
                })
                .collect();
            return Err(HubspotError::DryRun(planned));
        }

        let idempotency = match op {
            BatchOp::Create => Idempotency::Unsafe,
            BatchOp::Update | BatchOp::Read { .. } => Idempotency::Safe,
        };

        let mut report = BatchReport {
            status: String::new(),
            total_inputs: total,
            succeeded: 0,
            num_errors: 0,
            results: Vec::new(),
            errors: Vec::new(),
            chunks: Vec::new(),
            first_failure: None,
        };
        let mut first_failure: Option<HubspotError> = None;

        for (index, chunk) in chunks.iter().enumerate() {
            let offset = index * MAX_BATCH_SIZE;
            let outcome: Result<BatchResponse<Value>> = self
                .client
                .post_with(&path, &body_for(chunk), idempotency)
                .await;
            match outcome {
                Ok(resp) => {
                    let errors = resp.errors.len().max(resp.num_errors);
                    report.results.extend(resp.results);
                    report.errors.extend(resp.errors.into_iter().map(|e| {
                        serde_json::json!({
                            "chunk": index,
                            "status": e.status,
                            "category": e.category,
                            "message": e.message,
                            "context": e.context,
                        })
                    }));
                    report.chunks.push(ChunkReport {
                        index,
                        input_offset: offset,
                        inputs: chunk.len(),
                        status: if errors == 0 { "ok" } else { "partial" }.to_string(),
                        errors,
                        error: None,
                    });
                }
                Err(e) => {
                    let info = serde_json::to_value(ErrorResponse::from_error(&e).error)
                        .unwrap_or(Value::Null);
                    report.chunks.push(ChunkReport {
                        index,
                        input_offset: offset,
                        inputs: chunk.len(),
                        status: "failed".to_string(),
                        errors: chunk.len(),
                        error: Some(info),
                    });
                    if first_failure.is_none() {
                        first_failure = Some(e);
                    }
                }
            }
        }

        report.succeeded = report.results.len();
        report.num_errors = report.chunks.iter().map(|c| c.errors).sum();
        report.status = if report.num_errors == 0 {
            "COMPLETE"
        } else if report.chunks.iter().all(|c| c.status == "failed") {
            "FAILED"
        } else {
            "PARTIAL"
        }
        .to_string();
        report.first_failure = first_failure;
        Ok(report)
    }

    /// Merge `object_id_to_merge` into `primary_id`
    /// (`POST /crm/v3/objects/{type}/merge`). Not retried on ambiguous
    /// failures because a merge cannot be repeated.
    pub async fn merge<T: DeserializeOwned>(
        &self,
        primary_id: &str,
        object_id_to_merge: &str,
    ) -> Result<T> {
        let path = format!("/crm/v3/objects/{}/merge", self.object_type);
        let body = serde_json::json!({
            "primaryObjectId": primary_id,
            "objectIdToMerge": object_id_to_merge,
        });
        self.client.post(&path, &body).await
    }
}

/// Which batch endpoint to call.
#[derive(Debug, Clone)]
pub enum BatchOp {
    Create,
    Update,
    Read { properties: Vec<String> },
}

impl BatchOp {
    fn as_str(&self) -> &'static str {
        match self {
            BatchOp::Create => "create",
            BatchOp::Update => "update",
            BatchOp::Read { .. } => "read",
        }
    }
}

/// Outcome of one chunk of a chunked batch.
#[derive(Debug, Clone, Serialize)]
pub struct ChunkReport {
    /// Zero-based chunk number.
    pub index: usize,
    /// Index of the chunk's first input in the original input array.
    pub input_offset: usize,
    /// Number of inputs in this chunk.
    pub inputs: usize,
    /// `ok`, `partial` (some items failed) or `failed` (whole request failed).
    pub status: String,
    /// Number of failed items in this chunk.
    pub errors: usize,
    /// The request-level error when `status` is `failed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
}

/// Aggregated result of a chunked batch.
#[derive(Debug, Serialize)]
pub struct BatchReport {
    /// `COMPLETE`, `PARTIAL` or `FAILED`.
    pub status: String,
    pub total_inputs: usize,
    pub succeeded: usize,
    pub num_errors: usize,
    pub results: Vec<Value>,
    /// Item-level errors HubSpot reported (with the chunk they came from).
    pub errors: Vec<Value>,
    pub chunks: Vec<ChunkReport>,
    /// The first request-level error, used to pick the exit code.
    #[serde(skip)]
    pub first_failure: Option<HubspotError>,
}

impl BatchReport {
    /// Convert a report with failures into the error that decides the exit
    /// code: the underlying error when every chunk failed outright,
    /// otherwise a partial-failure error.
    pub fn into_error(mut self) -> Option<HubspotError> {
        if self.num_errors == 0 {
            return None;
        }
        if self.status == "FAILED" {
            if let Some(e) = self.first_failure.take() {
                return Some(e);
            }
        }
        Some(HubspotError::PartialFailure {
            message: format!(
                "{} of {} batch inputs failed",
                self.num_errors, self.total_inputs
            ),
            failed: self.num_errors,
            total: self.total_inputs,
        })
    }
}

/// Parse a JSON array of batch inputs, validating each item locally before
/// anything is sent. `require_id` is set for updates.
pub fn parse_batch_inputs(json: &str, require_id: bool) -> Result<Vec<Value>> {
    let invalid = |message: String| {
        HubspotError::Validation(ValidationError::InvalidJson {
            message,
            line: None,
            column: None,
        })
    };
    let value: Value = serde_json::from_str(json).map_err(|e| {
        HubspotError::Validation(ValidationError::InvalidJson {
            message: e.to_string(),
            line: Some(e.line()),
            column: Some(e.column()),
        })
    })?;
    let items = match value {
        Value::Array(items) => items,
        Value::Object(mut obj) if obj.get("inputs").map(Value::is_array).unwrap_or(false) => {
            match obj.remove("inputs") {
                Some(Value::Array(items)) => items,
                _ => unreachable!("checked above"),
            }
        }
        _ => {
            return Err(invalid(
                "expected a JSON array of inputs (or {\"inputs\": [...]})".to_string(),
            ))
        }
    };
    if items.is_empty() {
        return Err(invalid("the inputs array is empty".to_string()));
    }
    for (i, item) in items.iter().enumerate() {
        let obj = item
            .as_object()
            .ok_or_else(|| invalid(format!("input #{} is not an object", i)))?;
        if !obj.get("properties").map(Value::is_object).unwrap_or(false) {
            return Err(invalid(format!(
                "input #{} needs a \"properties\" object",
                i
            )));
        }
        if require_id {
            match obj.get("id") {
                Some(Value::String(s)) if !s.is_empty() => {}
                Some(Value::Number(_)) => {}
                _ => return Err(invalid(format!("input #{} needs an \"id\"", i))),
            }
        }
    }
    Ok(items)
}

/// Batch update input with ID.
#[derive(Debug, Clone, Serialize)]
pub struct BatchUpdateInput {
    pub id: String,
    pub properties: serde_json::Map<String, serde_json::Value>,
}

/// Batch read input.
#[derive(Debug, Clone, Serialize)]
pub struct BatchReadInput {
    pub inputs: Vec<IdInput>,
    pub properties: Vec<String>,
}

/// ID input for batch operations.
#[derive(Debug, Clone, Serialize)]
pub struct IdInput {
    pub id: String,
}

/// Properties API client.
pub struct PropertiesApi {
    client: Arc<ApiClient>,
}

impl PropertiesApi {
    pub fn new(client: Arc<ApiClient>) -> Self {
        Self { client }
    }

    /// List all properties for an object type.
    pub async fn list<T: DeserializeOwned>(&self, object_type: &str) -> Result<ListResponse<T>> {
        let path = format!("/crm/v3/properties/{}", object_type);
        self.client.get(&path).await
    }

    /// Get a single property.
    pub async fn get<T: DeserializeOwned>(
        &self,
        object_type: &str,
        property_name: &str,
    ) -> Result<T> {
        let path = format!("/crm/v3/properties/{}/{}", object_type, property_name);
        self.client.get(&path).await
    }
}

/// Associations API client.
pub struct AssociationsApi {
    client: Arc<ApiClient>,
}

impl AssociationsApi {
    pub fn new(client: Arc<ApiClient>) -> Self {
        Self { client }
    }

    /// List associations between objects.
    pub async fn list<T: DeserializeOwned>(
        &self,
        from_object_type: &str,
        from_object_id: &str,
        to_object_type: &str,
    ) -> Result<ListResponse<T>> {
        let path = format!(
            "/crm/v4/objects/{}/{}/associations/{}",
            from_object_type, from_object_id, to_object_type
        );
        self.client.get(&path).await
    }

    /// Create an association.
    pub async fn create(
        &self,
        from_object_type: &str,
        from_object_id: &str,
        to_object_type: &str,
        to_object_id: &str,
        association_type: Option<&str>,
    ) -> Result<()> {
        match association_type {
            // No label: HubSpot's default association for the object pair.
            None => {
                let path = format!(
                    "/crm/v4/objects/{}/{}/associations/default/{}/{}",
                    from_object_type, from_object_id, to_object_type, to_object_id
                );
                self.client
                    .put::<Value, _>(&path, &Value::Array(vec![]))
                    .await?;
            }
            Some(spec) => {
                let (category, type_id) = parse_association_type(spec)?;
                let path = format!(
                    "/crm/v4/objects/{}/{}/associations/{}/{}",
                    from_object_type, from_object_id, to_object_type, to_object_id
                );
                let body = serde_json::json!([{
                    "associationCategory": category,
                    "associationTypeId": type_id,
                }]);
                self.client.put::<Value, _>(&path, &body).await?;
            }
        }
        Ok(())
    }

    /// Delete an association.
    pub async fn delete(
        &self,
        from_object_type: &str,
        from_object_id: &str,
        to_object_type: &str,
        to_object_id: &str,
    ) -> Result<()> {
        let path = format!(
            "/crm/v4/objects/{}/{}/associations/{}/{}",
            from_object_type, from_object_id, to_object_type, to_object_id
        );
        self.client.delete(&path).await
    }

    /// List association types between object types.
    pub async fn list_types<T: DeserializeOwned>(
        &self,
        from_object_type: &str,
        to_object_type: &str,
    ) -> Result<ListResponse<T>> {
        let path = format!(
            "/crm/v4/associations/{}/{}/labels",
            from_object_type, to_object_type
        );
        self.client.get(&path).await
    }
}

/// Parse `--association-type` as `ID` (HubSpot-defined) or `CATEGORY:ID`
/// where CATEGORY is `HUBSPOT_DEFINED`, `USER_DEFINED` or `INTEGRATOR_DEFINED`.
pub fn parse_association_type(spec: &str) -> Result<(String, u32)> {
    let (category, id) = match spec.split_once(':') {
        Some((c, id)) => (c.trim().to_uppercase(), id.trim()),
        None => ("HUBSPOT_DEFINED".to_string(), spec.trim()),
    };
    let valid_category = matches!(
        category.as_str(),
        "HUBSPOT_DEFINED" | "USER_DEFINED" | "INTEGRATOR_DEFINED"
    );
    match id.parse::<u32>() {
        Ok(type_id) if valid_category => Ok((category, type_id)),
        _ => Err(HubspotError::Validation(ValidationError::InvalidArgument {
            argument: "association-type".to_string(),
            value: spec.to_string(),
            message: "expected ID or CATEGORY:ID, e.g. 279 or USER_DEFINED:12".to_string(),
            suggestion: "Run 'hubspot crm associations types <from> <to>' to list type IDs"
                .to_string(),
        })),
    }
}

/// Pipelines API client.
pub struct PipelinesApi {
    client: Arc<ApiClient>,
}

impl PipelinesApi {
    pub fn new(client: Arc<ApiClient>) -> Self {
        Self { client }
    }

    /// List pipelines for an object type.
    pub async fn list<T: DeserializeOwned>(&self, object_type: &str) -> Result<ListResponse<T>> {
        let path = format!("/crm/v3/pipelines/{}", object_type);
        self.client.get(&path).await
    }

    /// Get a single pipeline.
    pub async fn get<T: DeserializeOwned>(
        &self,
        object_type: &str,
        pipeline_id: &str,
    ) -> Result<T> {
        let path = format!("/crm/v3/pipelines/{}/{}", object_type, pipeline_id);
        self.client.get(&path).await
    }
}

/// Owners API client.
pub struct OwnersApi {
    client: Arc<ApiClient>,
}

impl OwnersApi {
    pub fn new(client: Arc<ApiClient>) -> Self {
        Self { client }
    }

    /// List owners.
    pub async fn list<T: DeserializeOwned>(
        &self,
        email: Option<&str>,
        limit: Option<u32>,
        after: Option<&str>,
    ) -> Result<ListResponse<T>> {
        let path = "/crm/v3/owners";
        let mut params = vec![];
        if let Some(e) = email {
            params.push(("email", e.to_string()));
        }
        if let Some(l) = limit {
            params.push(("limit", clamp_page_limit(l).to_string()));
        }
        if let Some(a) = after {
            params.push(("after", a.to_string()));
        }

        if params.is_empty() {
            self.client.get(path).await
        } else {
            self.client.get_with_query(path, &params).await
        }
    }

    /// Get a single owner.
    pub async fn get<T: DeserializeOwned>(&self, owner_id: &str) -> Result<T> {
        let path = format!("/crm/v3/owners/{}", owner_id);
        self.client.get(&path).await
    }
}
