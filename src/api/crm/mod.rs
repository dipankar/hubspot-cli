//! CRM API client for HubSpot CRM objects.

use std::sync::Arc;

use serde::{de::DeserializeOwned, Serialize};

use crate::api::client::ApiClient;
use crate::api::common::{
    clamp_page_limit, BatchInput, BatchResponse, ListParams, ListResponse, SearchRequest,
    SearchResponse,
};
use crate::error::Result;
use crate::models::crm::{CreateInput, UpdateInput};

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
            self.client.get_with_query(&path, &query).await?
        } else {
            self.client.get(&path).await?
        };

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
        self.client.patch(&path, &input).await
    }

    /// Delete an object.
    pub async fn delete(&self, id: &str) -> Result<()> {
        let path = format!("/crm/v3/objects/{}/{}", self.object_type, id);
        self.client.delete(&path).await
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
        self.client.post(&path, &request).await
    }

    /// Batch create objects.
    pub async fn batch_create<T: DeserializeOwned>(
        &self,
        inputs: Vec<CreateInput>,
    ) -> Result<BatchResponse<T>> {
        let path = format!("/crm/v3/objects/{}/batch/create", self.object_type);
        let body = BatchInput { inputs };
        self.client.post(&path, &body).await
    }

    /// Batch update objects.
    pub async fn batch_update<T: DeserializeOwned>(
        &self,
        inputs: Vec<BatchUpdateInput>,
    ) -> Result<BatchResponse<T>> {
        let path = format!("/crm/v3/objects/{}/batch/update", self.object_type);
        let body = BatchInput { inputs };
        self.client.post(&path, &body).await
    }

    /// Batch read objects by ID.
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
        self.client.post(&path, &body).await
    }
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
        let path = format!(
            "/crm/v4/objects/{}/{}/associations/{}/{}",
            from_object_type, from_object_id, to_object_type, to_object_id
        );

        let body = if let Some(assoc_type) = association_type {
            serde_json::json!([{
                "associationCategory": "USER_DEFINED",
                "associationTypeId": assoc_type
            }])
        } else {
            serde_json::json!([])
        };

        self.client
            .post::<serde_json::Value, _>(&path, &body)
            .await?;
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
