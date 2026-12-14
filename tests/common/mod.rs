//! Common test utilities for integration tests.

use serde_json::json;
use wiremock::matchers::{header, method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Test fixture for setting up a mock HubSpot API server.
pub struct HubspotMock {
    pub server: MockServer,
}

impl HubspotMock {
    /// Create a new mock server.
    pub async fn new() -> Self {
        Self {
            server: MockServer::start().await,
        }
    }

    /// Get the base URL of the mock server.
    pub fn url(&self) -> String {
        self.server.uri()
    }

    /// Mount a mock for listing contacts.
    pub async fn mock_list_contacts(&self, contacts: Vec<serde_json::Value>) {
        Mock::given(method("GET"))
            .and(path("/crm/v3/objects/contacts"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "results": contacts,
                "paging": {
                    "next": null
                }
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for getting a single contact.
    pub async fn mock_get_contact(&self, id: &str, contact: serde_json::Value) {
        Mock::given(method("GET"))
            .and(path(format!("/crm/v3/objects/contacts/{}", id)))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(contact))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for contact not found.
    pub async fn mock_contact_not_found(&self, id: &str) {
        Mock::given(method("GET"))
            .and(path(format!("/crm/v3/objects/contacts/{}", id)))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(404).set_body_json(json!({
                "status": "error",
                "message": "resource not found",
                "correlationId": "test-correlation-id",
                "category": "OBJECT_NOT_FOUND"
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for creating a contact.
    pub async fn mock_create_contact(&self, response: serde_json::Value) {
        Mock::given(method("POST"))
            .and(path("/crm/v3/objects/contacts"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(201).set_body_json(response))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for rate limit exceeded.
    pub async fn mock_rate_limit(&self) {
        Mock::given(method("GET"))
            .and(path_regex("/crm/v3/objects/.*"))
            .respond_with(
                ResponseTemplate::new(429)
                    .set_body_json(json!({
                        "status": "error",
                        "message": "You have reached your daily limit",
                        "category": "RATE_LIMITS"
                    }))
                    .insert_header("Retry-After", "60"),
            )
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for authentication failure.
    pub async fn mock_auth_failure(&self) {
        Mock::given(method("GET"))
            .and(path_regex("/crm/v3/objects/.*"))
            .respond_with(ResponseTemplate::new(401).set_body_json(json!({
                "status": "error",
                "message": "Authentication credentials not found",
                "category": "INVALID_AUTHENTICATION"
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for listing companies.
    pub async fn mock_list_companies(&self, companies: Vec<serde_json::Value>) {
        Mock::given(method("GET"))
            .and(path("/crm/v3/objects/companies"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "results": companies,
                "paging": {
                    "next": null
                }
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for listing deals.
    pub async fn mock_list_deals(&self, deals: Vec<serde_json::Value>) {
        Mock::given(method("GET"))
            .and(path("/crm/v3/objects/deals"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "results": deals,
                "paging": {
                    "next": null
                }
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for the account info endpoint.
    pub async fn mock_account_info(&self) {
        Mock::given(method("GET"))
            .and(path("/account-info/v3/details"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "portalId": 123456,
                "accountType": "STANDARD",
                "timeZone": "America/New_York",
                "uiDomain": "app.hubspot.com"
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for discovering objects.
    pub async fn mock_discover_objects(&self) {
        Mock::given(method("GET"))
            .and(path("/crm/v3/schemas"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "results": [
                    {
                        "name": "contacts",
                        "labels": {"singular": "Contact", "plural": "Contacts"},
                        "primaryDisplayProperty": "email"
                    },
                    {
                        "name": "companies",
                        "labels": {"singular": "Company", "plural": "Companies"},
                        "primaryDisplayProperty": "name"
                    }
                ]
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for discovering properties.
    pub async fn mock_discover_properties(&self, object_type: &str) {
        Mock::given(method("GET"))
            .and(path(format!("/crm/v3/properties/{}", object_type)))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "results": [
                    {
                        "name": "email",
                        "label": "Email",
                        "type": "string",
                        "fieldType": "text",
                        "groupName": "contactinformation"
                    },
                    {
                        "name": "firstname",
                        "label": "First Name",
                        "type": "string",
                        "fieldType": "text",
                        "groupName": "contactinformation"
                    },
                    {
                        "name": "lastname",
                        "label": "Last Name",
                        "type": "string",
                        "fieldType": "text",
                        "groupName": "contactinformation"
                    }
                ]
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for 500 Internal Server Error.
    pub async fn mock_server_error(&self) {
        Mock::given(method("GET"))
            .and(path_regex("/crm/v3/objects/.*"))
            .respond_with(ResponseTemplate::new(500).set_body_json(json!({
                "status": "error",
                "message": "Internal server error",
                "category": "INTERNAL_ERROR"
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for 400 Bad Request with validation errors.
    pub async fn mock_bad_request(&self) {
        Mock::given(method("POST"))
            .and(path("/crm/v3/objects/contacts"))
            .respond_with(ResponseTemplate::new(400).set_body_json(json!({
                "status": "error",
                "message": "Property values were not valid",
                "category": "VALIDATION_ERROR",
                "context": {
                    "validationResults": [
                        {"name": "email", "message": "Email is invalid", "error": "INVALID_EMAIL"}
                    ]
                }
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for 403 Forbidden with missing scopes.
    pub async fn mock_forbidden(&self) {
        Mock::given(method("GET"))
            .and(path_regex("/crm/v3/objects/.*"))
            .respond_with(ResponseTemplate::new(403).set_body_json(json!({
                "status": "error",
                "message": "This app hasn't been granted all required scopes",
                "category": "MISSING_SCOPES",
                "context": {
                    "requiredScopes": ["crm.objects.contacts.read"]
                }
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for 429 with a specific Retry-After header.
    pub async fn mock_rate_limit_with_retry_after(&self, retry_after: u64) {
        Mock::given(method("GET"))
            .and(path_regex("/crm/v3/objects/.*"))
            .respond_with(
                ResponseTemplate::new(429)
                    .set_body_json(json!({
                        "status": "error",
                        "message": "Rate limit exceeded",
                        "category": "RATE_LIMITS"
                    }))
                    .insert_header("Retry-After", retry_after.to_string()),
            )
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for updating a contact.
    pub async fn mock_update_contact(&self, id: &str, response: serde_json::Value) {
        Mock::given(method("PATCH"))
            .and(path(format!("/crm/v3/objects/contacts/{}", id)))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for deleting a contact.
    pub async fn mock_delete_contact(&self, id: &str) {
        Mock::given(method("DELETE"))
            .and(path(format!("/crm/v3/objects/contacts/{}", id)))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for searching contacts.
    pub async fn mock_search_contacts(&self, contacts: Vec<serde_json::Value>) {
        Mock::given(method("POST"))
            .and(path("/crm/v3/objects/contacts/search"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "results": contacts,
                "paging": { "next": null }
            })))
            .mount(&self.server)
            .await;
    }

    /// Mount a mock for rate-limit headers endpoint.
    pub async fn mock_rate_limit_headers(&self) {
        Mock::given(method("GET"))
            .and(path("/account-info/v3/api-usage/daily/private-apps"))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(
                        json!({"name": "api-calls-daily", "limit": 250000, "remaining": 249999}),
                    )
                    .insert_header("x-hubspot-ratelimit-daily", "250000")
                    .insert_header("x-hubspot-ratelimit-daily-remaining", "249999"),
            )
            .mount(&self.server)
            .await;
    }
}

/// Create a sample contact JSON for testing.
pub fn sample_contact(id: &str, email: &str, firstname: &str) -> serde_json::Value {
    json!({
        "id": id,
        "properties": {
            "email": email,
            "firstname": firstname,
            "lastname": "Test",
            "createdate": "2024-01-15T10:30:00.000Z",
            "lastmodifieddate": "2024-01-16T14:22:00.000Z",
            "hs_object_id": id
        },
        "createdAt": "2024-01-15T10:30:00.000Z",
        "updatedAt": "2024-01-16T14:22:00.000Z",
        "archived": false
    })
}

/// Create a sample company JSON for testing.
pub fn sample_company(id: &str, name: &str, domain: &str) -> serde_json::Value {
    json!({
        "id": id,
        "properties": {
            "name": name,
            "domain": domain,
            "createdate": "2024-01-10T08:00:00.000Z",
            "hs_object_id": id
        },
        "createdAt": "2024-01-10T08:00:00.000Z",
        "updatedAt": "2024-01-10T08:00:00.000Z",
        "archived": false
    })
}

/// Create a sample deal JSON for testing.
pub fn sample_deal(id: &str, name: &str, amount: &str) -> serde_json::Value {
    json!({
        "id": id,
        "properties": {
            "dealname": name,
            "amount": amount,
            "dealstage": "appointmentscheduled",
            "pipeline": "default",
            "createdate": "2024-01-12T09:00:00.000Z",
            "hs_object_id": id
        },
        "createdAt": "2024-01-12T09:00:00.000Z",
        "updatedAt": "2024-01-12T09:00:00.000Z",
        "archived": false
    })
}
