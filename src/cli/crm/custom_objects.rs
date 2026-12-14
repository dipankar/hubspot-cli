//! Custom object commands with rich help text for LLM agents.
//!
//! Custom objects allow you to store data unique to your business.

use clap::{Args, Subcommand};

/// Custom Objects command group.
///
/// Custom objects allow you to create your own CRM object types with
/// custom schemas. Use 'list-types' to discover available custom objects,
/// then use standard CRUD operations on records.
///
/// SCHEMA DISCOVERY:
///   Before working with custom objects, discover available types:
///   - hubspot crm custom-objects list-types
///   - hubspot crm custom-objects schema <type_name>
///
/// OBJECT TYPE:
///   Can be specified by:
///   - Fully qualified name: p1234567_my_object
///   - Object type ID: 2-1234567
///   - API name (if unique): my_object
///
/// EXAMPLES:
///   # List available custom object types
///   hubspot crm custom-objects list-types
///
///   # Get schema for a custom object
///   hubspot crm custom-objects schema my_custom_object
///
///   # List records of a custom object
///   hubspot crm custom-objects list my_custom_object --limit 10
///
///   # Create a record
///   hubspot crm custom-objects create my_custom_object --properties '{"field1":"value1"}'
///
///   # Get a specific record
///   hubspot crm custom-objects get my_custom_object 12345
///
/// REQUIRED SCOPES:
///   - crm.schemas.custom.read (for schema operations)
///   - crm.objects.custom.read
///   - crm.objects.custom.write
#[derive(Debug, Args)]
pub struct CustomObjectsCommand {
    #[command(subcommand)]
    pub command: CustomObjectsSubcommand,
}

/// Custom object subcommands.
#[derive(Debug, Subcommand)]
pub enum CustomObjectsSubcommand {
    /// List available custom object types (schemas).
    ///
    /// Returns all custom object schemas defined in your HubSpot account.
    ListTypes,

    /// Get schema details for a custom object type.
    ///
    /// Shows all properties, associations, and metadata for a custom object.
    Schema(CustomObjectSchemaArgs),

    /// List records of a custom object type.
    #[command(alias = "ls")]
    List(CustomObjectListArgs),

    /// Get a single custom object record.
    Get(CustomObjectGetArgs),

    /// Create a new custom object record.
    Create(CustomObjectCreateArgs),

    /// Update an existing custom object record.
    Update(CustomObjectUpdateArgs),

    /// Delete a custom object record.
    #[command(alias = "rm")]
    Delete(CustomObjectDeleteArgs),

    /// Search custom object records.
    Search(CustomObjectSearchArgs),

    /// Batch create multiple records.
    BatchCreate(CustomObjectBatchCreateArgs),

    /// Batch update multiple records.
    BatchUpdate(CustomObjectBatchUpdateArgs),

    /// Batch read multiple records by ID.
    BatchRead(CustomObjectBatchReadArgs),
}

/// Arguments for getting a custom object schema.
#[derive(Debug, Args)]
pub struct CustomObjectSchemaArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,
}

/// Arguments for listing custom object records.
#[derive(Debug, Args)]
pub struct CustomObjectListArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// Maximum number of results to return.
    #[arg(
        short,
        long,
        default_value = "10",
        help = "Max results (pages through results above 100)"
    )]
    pub limit: u32,

    /// Pagination cursor from previous response.
    #[arg(long, help = "Pagination cursor")]
    pub after: Option<String>,

    /// Follow pagination cursors and return every result.
    ///
    /// Fetches pages of up to 100 until HubSpot reports no further page.
    /// Without --all, --limit is the maximum number of results; values above
    /// 100 are fetched across several pages.
    #[arg(long, help = "Fetch every page (follows paging cursors)")]
    pub all: bool,

    /// Properties to include (comma-separated).
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,

    /// Include archived records.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a custom object record.
#[derive(Debug, Args)]
pub struct CustomObjectGetArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// The record ID to retrieve.
    #[arg(help = "Record ID")]
    pub id: String,

    /// Properties to include (comma-separated).
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,
}

/// Arguments for creating a custom object record.
#[derive(Debug, Args)]
pub struct CustomObjectCreateArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// Properties as JSON object.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: String,

    /// Associate with objects (format: type:id).
    #[arg(long, value_name = "TYPE:ID", help = "Associate with objects")]
    pub associate: Option<Vec<String>>,
}

/// Arguments for updating a custom object record.
#[derive(Debug, Args)]
pub struct CustomObjectUpdateArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// The record ID to update.
    #[arg(help = "Record ID")]
    pub id: String,

    /// Properties to update as JSON.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: String,
}

/// Arguments for deleting a custom object record.
#[derive(Debug, Args)]
pub struct CustomObjectDeleteArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// The record ID to delete.
    #[arg(help = "Record ID")]
    pub id: String,

    /// Skip confirmation prompt.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for searching custom object records.
#[derive(Debug, Args)]
pub struct CustomObjectSearchArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// Search query string.
    #[arg(short = 'Q', long, help = "Search query")]
    pub query: Option<String>,

    /// Filter groups as JSON.
    #[arg(long, value_name = "JSON", help = "Filter groups as JSON")]
    pub filter_groups: Option<String>,

    /// Properties to include in results.
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,

    /// Maximum results to return.
    #[arg(short, long, default_value = "10", help = "Max results")]
    pub limit: u32,

    /// Pagination cursor.
    #[arg(long, help = "Pagination cursor")]
    pub after: Option<String>,

    /// Follow pagination cursors and return every match.
    ///
    /// HubSpot's search API stops paging at 10,000 results.
    #[arg(long, help = "Fetch every page of results (max 10,000)")]
    pub all: bool,

    /// Sort by property (prefix with - for descending).
    #[arg(long, help = "Sort property (- for desc)")]
    pub sort: Option<String>,
}

/// Arguments for batch creating custom object records.
#[derive(Debug, Args)]
pub struct CustomObjectBatchCreateArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// Array of records to create as JSON.
    #[arg(long, value_name = "JSON", help = "Records as JSON array")]
    pub inputs: String,
}

/// Arguments for batch updating custom object records.
#[derive(Debug, Args)]
pub struct CustomObjectBatchUpdateArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// Array of record updates as JSON.
    #[arg(long, value_name = "JSON", help = "Updates as JSON array")]
    pub inputs: String,
}

/// Arguments for batch reading custom object records.
#[derive(Debug, Args)]
pub struct CustomObjectBatchReadArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// Record IDs to retrieve (comma-separated).
    #[arg(long, value_delimiter = ',', help = "Record IDs")]
    pub ids: Vec<String>,

    /// Properties to include.
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,
}
