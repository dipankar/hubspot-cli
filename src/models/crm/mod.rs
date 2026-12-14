//! CRM object models.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Generic CRM object.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrmObject {
    pub id: String,
    #[serde(default)]
    pub properties: HashMap<String, Option<String>>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub archived: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
}

/// Contact object.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub id: String,
    pub properties: ContactProperties,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub archived: bool,
}

/// Contact properties.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContactProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firstname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lastname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecyclestage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_lead_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub createdate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lastmodifieddate: Option<String>,

    /// Catch-all for additional properties.
    #[serde(flatten)]
    pub additional: HashMap<String, serde_json::Value>,
}

/// Company object.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Company {
    pub id: String,
    pub properties: CompanyProperties,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub archived: bool,
}

/// Company properties.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompanyProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,

    #[serde(flatten)]
    pub additional: HashMap<String, serde_json::Value>,
}

/// Deal object.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deal {
    pub id: String,
    pub properties: DealProperties,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub archived: bool,
}

/// Deal properties.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DealProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dealname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closedate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipeline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dealstage: Option<String>,

    #[serde(flatten)]
    pub additional: HashMap<String, serde_json::Value>,
}

/// Ticket object.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub id: String,
    pub properties: TicketProperties,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub archived: bool,
}

/// Ticket properties.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TicketProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_pipeline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_pipeline_stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_ticket_priority: Option<String>,

    #[serde(flatten)]
    pub additional: HashMap<String, serde_json::Value>,
}

/// Property definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Property {
    pub name: String,
    pub label: String,
    #[serde(rename = "type")]
    pub property_type: String,
    pub field_type: String,
    #[serde(default)]
    pub description: String,
    pub group_name: String,
    #[serde(default)]
    pub has_unique_value: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub calculated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<PropertyOption>>,
}

/// Property option for enumeration types.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropertyOption {
    pub label: String,
    pub value: String,
    #[serde(default)]
    pub display_order: i32,
    #[serde(default)]
    pub hidden: bool,
}

/// Owner (HubSpot user).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Owner {
    pub id: String,
    #[serde(default)]
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(default)]
    pub archived: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i64>,
}

/// Pipeline definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pipeline {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub display_order: i32,
    pub stages: Vec<PipelineStage>,
}

/// Pipeline stage.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineStage {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub display_order: i32,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Association type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationType {
    pub type_id: i64,
    pub label: String,
    pub category: String,
}

/// Create input for CRM objects.
#[derive(Debug, Clone, Serialize)]
pub struct CreateInput {
    pub properties: serde_json::Map<String, serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associations: Option<Vec<AssociationInput>>,
}

/// Update input for CRM objects.
#[derive(Debug, Clone, Serialize)]
pub struct UpdateInput {
    pub properties: serde_json::Map<String, serde_json::Value>,
}

/// Association input for create operations.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationInput {
    pub to: AssociationTo,
    pub types: Vec<AssociationTypeInput>,
}

/// Association target.
#[derive(Debug, Clone, Serialize)]
pub struct AssociationTo {
    pub id: String,
}

/// Association type input.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssociationTypeInput {
    pub association_category: String,
    pub association_type_id: i64,
}
