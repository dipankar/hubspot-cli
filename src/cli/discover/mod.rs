//! Discovery commands for exploring the HubSpot API.
//!
//! These commands help LLM agents understand what objects, properties,
//! and operations are available. Essential for agent self-discovery.

use clap::{Args, Subcommand};

/// Discovery command group.
///
/// Discovery commands help you explore the HubSpot API without knowing
/// the exact structure in advance. Useful for LLM agents to understand
/// available operations.
///
/// EXAMPLES:
///   # List all available object types
///   hubspot discover objects
///
///   # List properties for contacts
///   hubspot discover properties contacts
///
///   # List association types between contacts and companies
///   hubspot discover associations contacts companies
///
///   # Check current rate limit status
///   hubspot discover rate-limits
///
///   # List available API scopes
///   hubspot discover scopes
#[derive(Debug, Args)]
pub struct DiscoverCommand {
    #[command(subcommand)]
    pub command: DiscoverSubcommand,
}

/// Discovery subcommands.
#[derive(Debug, Subcommand)]
pub enum DiscoverSubcommand {
    /// List all available CRM object types.
    ///
    /// Returns both standard objects (contacts, companies, deals, etc.)
    /// and any custom objects defined in your portal.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "standard_objects": [
    ///         {"name": "contacts", "label": "Contacts", "fully_qualified_name": "0-1"},
    ///         {"name": "companies", "label": "Companies", "fully_qualified_name": "0-2"},
    ///         {"name": "deals", "label": "Deals", "fully_qualified_name": "0-3"},
    ///         {"name": "tickets", "label": "Tickets", "fully_qualified_name": "0-5"}
    ///       ],
    ///       "custom_objects": [
    ///         {"name": "projects", "label": "Projects", "object_type_id": "2-12345"}
    ///       ]
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot discover objects
    Objects,

    /// List properties for an object type.
    ///
    /// Returns all available properties including their types, labels,
    /// and validation rules. Essential for constructing valid API requests.
    ///
    /// PROPERTY TYPES:
    ///   - string: Text value
    ///   - number: Numeric value
    ///   - date: Date value (YYYY-MM-DD)
    ///   - datetime: Timestamp (ISO 8601)
    ///   - enumeration: One of predefined options
    ///   - bool: Boolean (true/false)
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "object_type": "contacts",
    ///       "properties": [
    ///         {
    ///           "name": "email",
    ///           "label": "Email",
    ///           "type": "string",
    ///           "field_type": "text",
    ///           "description": "Contact's email address",
    ///           "group_name": "contactinformation",
    ///           "has_unique_value": true,
    ///           "hidden": false,
    ///           "modificationMetadata": {
    ///             "archivable": false,
    ///             "readOnlyDefinition": true,
    ///             "readOnlyValue": false
    ///           }
    ///         }
    ///       ]
    ///     }
    ///   }
    ///
    /// EXAMPLES:
    ///   hubspot discover properties contacts
    ///   hubspot discover properties deals --type enumeration
    ///   hubspot discover properties companies --group companyinformation
    Properties(PropertiesArgs),

    /// List association types between object types.
    ///
    /// Shows how two object types can be related. Each association type
    /// has a unique ID that can be used when creating associations.
    ///
    /// COMMON ASSOCIATIONS:
    ///   - contacts -> companies (Contact to Company)
    ///   - contacts -> deals (Contact to Deal)
    ///   - companies -> deals (Company to Deal)
    ///   - deals -> line_items (Deal to Line Item)
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "from_object_type": "contacts",
    ///       "to_object_type": "companies",
    ///       "association_types": [
    ///         {
    ///           "type_id": 1,
    ///           "label": "Primary Company",
    ///           "category": "HUBSPOT_DEFINED"
    ///         },
    ///         {
    ///           "type_id": 279,
    ///           "label": "Contact to Company",
    ///           "category": "HUBSPOT_DEFINED"
    ///         }
    ///       ]
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot discover associations contacts companies
    Associations(AssociationsArgs),

    /// Show current rate limit status.
    ///
    /// Displays API rate limit information including daily and per-second
    /// limits, current usage, and reset times.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "daily_limit": 650000,
    ///       "daily_remaining": 649500,
    ///       "daily_reset_at": "2024-01-16T00:00:00Z",
    ///       "secondly_limit": 190,
    ///       "subscription_tier": "professional"
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot discover rate-limits
    #[command(alias = "rate-limit")]
    RateLimits,

    /// List available API scopes.
    ///
    /// Shows what API scopes are available and which ones your current
    /// access token has. Useful for understanding permission requirements.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "current_scopes": [
    ///         "crm.objects.contacts.read",
    ///         "crm.objects.contacts.write"
    ///       ],
    ///       "all_scopes": [
    ///         {
    ///           "name": "crm.objects.contacts.read",
    ///           "description": "Read contact records"
    ///         }
    ///       ]
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot discover scopes
    Scopes,

    /// List available pipelines for an object type.
    ///
    /// Shows pipelines and their stages for deals or tickets.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "pipelines": [
    ///         {
    ///           "id": "default",
    ///           "label": "Sales Pipeline",
    ///           "stages": [
    ///             {"id": "appointmentscheduled", "label": "Appointment Scheduled"},
    ///             {"id": "closedwon", "label": "Closed Won"}
    ///           ]
    ///         }
    ///       ]
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot discover pipelines deals
    Pipelines(PipelinesArgs),

    /// Show account information.
    ///
    /// Displays information about the authenticated HubSpot account.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "portal_id": "123456",
    ///       "portal_name": "My Company",
    ///       "time_zone": "America/New_York",
    ///       "currency": "USD",
    ///       "subscription_type": "professional"
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot discover account
    Account,
}

/// Arguments for listing properties.
#[derive(Debug, Args)]
pub struct PropertiesArgs {
    /// The object type to list properties for.
    ///
    /// Examples: contacts, companies, deals, tickets, products, quotes
    #[arg(help = "Object type (e.g., contacts, companies)")]
    pub object_type: String,

    /// Filter by property type.
    ///
    /// Options: string, number, date, datetime, enumeration, bool
    #[arg(long, help = "Filter by type")]
    pub r#type: Option<String>,

    /// Filter by property group.
    ///
    /// Groups organize properties in the UI.
    /// Example: contactinformation, dealinformation
    #[arg(long, help = "Filter by group")]
    pub group: Option<String>,

    /// Include archived properties.
    #[arg(long, help = "Include archived")]
    pub archived: bool,

    /// Only show custom properties (not HubSpot defaults).
    #[arg(long, help = "Only custom properties")]
    pub custom_only: bool,
}

/// Arguments for listing association types.
#[derive(Debug, Args)]
pub struct AssociationsArgs {
    /// The source object type.
    ///
    /// Example: contacts
    #[arg(help = "Source object type")]
    pub from_object_type: String,

    /// The target object type.
    ///
    /// Example: companies
    #[arg(help = "Target object type")]
    pub to_object_type: String,
}

/// Arguments for listing pipelines.
#[derive(Debug, Args)]
pub struct PipelinesArgs {
    /// The object type (deals or tickets).
    #[arg(help = "Object type (deals or tickets)")]
    pub object_type: String,
}
