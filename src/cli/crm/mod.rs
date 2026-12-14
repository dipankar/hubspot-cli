//! CRM domain commands.
//!
//! Commands for managing CRM objects: contacts, companies, deals, tickets,
//! products, quotes, line items, custom objects, associations, and properties.

mod companies;
mod contacts;
mod custom_objects;
mod deals;
mod line_items;
mod products;
mod quotes;
mod tickets;

pub use companies::*;
pub use contacts::*;
pub use custom_objects::*;
pub use deals::*;
pub use line_items::*;
pub use products::*;
pub use quotes::*;
pub use tickets::*;

use clap::{Args, Subcommand};

/// CRM command group.
#[derive(Debug, Args)]
pub struct CrmCommand {
    #[command(subcommand)]
    pub command: CrmSubcommand,
}

/// CRM domain subcommands.
#[derive(Debug, Subcommand)]
pub enum CrmSubcommand {
    /// Contact operations.
    ///
    /// Create, read, update, delete, search, and batch manage contacts.
    ///
    /// EXAMPLES:
    ///   List contacts:       hubspot crm contacts list --limit 10
    ///   Get contact:         hubspot crm contacts get 12345
    ///   Create contact:      hubspot crm contacts create --email "user@example.com"
    ///   Update contact:      hubspot crm contacts update 12345 --firstname "Jane"
    ///   Delete contact:      hubspot crm contacts delete 12345
    ///   Search contacts:     hubspot crm contacts search --query "email:*@example.com"
    #[command(alias = "contact")]
    Contacts(ContactsCommand),

    /// Company operations.
    ///
    /// Create, read, update, delete, search, and batch manage companies.
    ///
    /// EXAMPLES:
    ///   List companies:      hubspot crm companies list --limit 10
    ///   Get company:         hubspot crm companies get 12345
    ///   Create company:      hubspot crm companies create --name "Acme Inc"
    #[command(alias = "company")]
    Companies(companies::CompaniesCommand),

    /// Deal operations.
    ///
    /// Create, read, update, delete, search, and batch manage deals.
    ///
    /// EXAMPLES:
    ///   List deals:          hubspot crm deals list --limit 10
    ///   Get deal:            hubspot crm deals get 12345
    ///   Create deal:         hubspot crm deals create --dealname "New Deal" --amount 1000
    #[command(alias = "deal")]
    Deals(deals::DealsCommand),

    /// Ticket operations.
    ///
    /// Create, read, update, delete, search, and batch manage tickets.
    ///
    /// EXAMPLES:
    ///   List tickets:        hubspot crm tickets list --limit 10
    ///   Get ticket:          hubspot crm tickets get 12345
    #[command(alias = "ticket")]
    Tickets(tickets::TicketsCommand),

    /// Product operations.
    ///
    /// Create, read, update, delete, and search products in your product library.
    ///
    /// EXAMPLES:
    ///   List products:       hubspot crm products list
    ///   Create product:      hubspot crm products create --name "Widget" --price 99.99
    #[command(alias = "product")]
    Products(products::ProductsCommand),

    /// Quote operations.
    ///
    /// Create, read, update, and manage sales quotes.
    #[command(alias = "quote")]
    Quotes(quotes::QuotesCommand),

    /// Line item operations.
    ///
    /// Manage line items associated with deals, quotes, and invoices.
    #[command(alias = "line-item")]
    LineItems(line_items::LineItemsCommand),

    /// Custom object operations.
    ///
    /// Manage custom object schemas and records.
    ///
    /// EXAMPLES:
    ///   List types:          hubspot crm custom-objects list-types
    ///   List records:        hubspot crm custom-objects list <type_name>
    #[command(alias = "custom-object")]
    CustomObjects(custom_objects::CustomObjectsCommand),

    /// Association operations.
    ///
    /// Manage associations between CRM objects.
    ///
    /// EXAMPLES:
    ///   List associations:   hubspot crm associations list contacts 12345 companies
    ///   Create association:  hubspot crm associations create contacts 12345 companies 67890
    #[command(alias = "assoc")]
    Associations(AssociationsCommand),

    /// Property operations.
    ///
    /// List and manage properties for CRM object types.
    ///
    /// EXAMPLES:
    ///   List properties:     hubspot crm properties list contacts
    ///   Get property:        hubspot crm properties get contacts email
    #[command(alias = "props")]
    Properties(PropertiesCommand),

    /// Pipeline operations.
    ///
    /// Manage deal and ticket pipelines and stages.
    ///
    /// EXAMPLES:
    ///   List pipelines:      hubspot crm pipelines list deals
    ///   Get pipeline:        hubspot crm pipelines get deals <pipeline_id>
    Pipelines(PipelinesCommand),

    /// Owner operations.
    ///
    /// List and get HubSpot users who can be assigned as owners.
    ///
    /// EXAMPLES:
    ///   List owners:         hubspot crm owners list
    ///   Get owner:           hubspot crm owners get 12345
    Owners(OwnersCommand),
}

// Note: Command structs are now defined in their respective modules:
// - companies::CompaniesCommand
// - deals::DealsCommand
// - tickets::TicketsCommand
// - products::ProductsCommand
// - quotes::QuotesCommand
// - line_items::LineItemsCommand
// - custom_objects::CustomObjectsCommand

/// Associations command group.
#[derive(Debug, Args)]
pub struct AssociationsCommand {
    #[command(subcommand)]
    pub command: AssociationSubcommand,
}

/// Properties command group.
#[derive(Debug, Args)]
pub struct PropertiesCommand {
    #[command(subcommand)]
    pub command: PropertySubcommand,
}

/// Pipelines command group.
#[derive(Debug, Args)]
pub struct PipelinesCommand {
    #[command(subcommand)]
    pub command: PipelineSubcommand,
}

/// Owners command group.
#[derive(Debug, Args)]
pub struct OwnersCommand {
    #[command(subcommand)]
    pub command: OwnerSubcommand,
}

/// Generic object subcommands (CRUD operations).
#[derive(Debug, Subcommand)]
pub enum ObjectSubcommand {
    /// List objects with pagination.
    #[command(alias = "ls")]
    List(ListArgs),

    /// Get a single object by ID.
    Get(GetArgs),

    /// Create a new object.
    Create(CreateArgs),

    /// Update an existing object.
    Update(UpdateArgs),

    /// Delete an object.
    #[command(alias = "rm")]
    Delete(DeleteArgs),

    /// Search objects.
    Search(SearchArgs),

    /// Batch create multiple objects.
    BatchCreate(BatchCreateArgs),

    /// Batch update multiple objects.
    BatchUpdate(BatchUpdateArgs),
}

/// Custom object subcommands.
#[derive(Debug, Subcommand)]
pub enum CustomObjectSubcommand {
    /// List available custom object types.
    ListTypes,

    /// List records of a custom object type.
    #[command(alias = "ls")]
    List(CustomObjectListArgs),

    /// Get a custom object record.
    Get(CustomObjectGetArgs),

    /// Create a custom object record.
    Create(CustomObjectCreateArgs),

    /// Update a custom object record.
    Update(CustomObjectUpdateArgs),

    /// Delete a custom object record.
    Delete(CustomObjectDeleteArgs),
}

/// Association subcommands.
#[derive(Debug, Subcommand)]
pub enum AssociationSubcommand {
    /// List associations for an object.
    #[command(alias = "ls")]
    List(AssociationListArgs),

    /// Create an association between objects.
    Create(AssociationCreateArgs),

    /// Delete an association.
    #[command(alias = "rm")]
    Delete(AssociationDeleteArgs),

    /// List available association types.
    Types(AssociationTypesArgs),
}

/// Property subcommands.
#[derive(Debug, Subcommand)]
pub enum PropertySubcommand {
    /// List properties for an object type.
    #[command(alias = "ls")]
    List(PropertyListArgs),

    /// Get property details.
    Get(PropertyGetArgs),

    /// Create a custom property.
    Create(PropertyCreateArgs),

    /// Update a property.
    Update(PropertyUpdateArgs),

    /// Delete a custom property.
    #[command(alias = "rm")]
    Delete(PropertyDeleteArgs),
}

/// Pipeline subcommands.
#[derive(Debug, Subcommand)]
pub enum PipelineSubcommand {
    /// List pipelines.
    #[command(alias = "ls")]
    List(PipelineListArgs),

    /// Get pipeline details.
    Get(PipelineGetArgs),

    /// List stages in a pipeline.
    Stages(PipelineStagesArgs),
}

/// Owner subcommands.
#[derive(Debug, Subcommand)]
pub enum OwnerSubcommand {
    /// List owners.
    #[command(alias = "ls")]
    List(OwnerListArgs),

    /// Get owner details.
    Get(OwnerGetArgs),
}

// Generic argument structs

/// Arguments for list operations.
#[derive(Debug, Args)]
pub struct ListArgs {
    /// Maximum number of results to return.
    #[arg(
        short,
        long,
        default_value = "10",
        help = "Max results (pages through results above 100)"
    )]
    pub limit: u32,

    /// Pagination cursor from previous response.
    ///
    /// Use the 'next_cursor' value from the previous response
    /// to fetch the next page of results.
    #[arg(long, help = "Pagination cursor from previous response")]
    pub after: Option<String>,

    /// Follow pagination cursors and return every result.
    ///
    /// Fetches pages of up to 100 until HubSpot reports no further page.
    /// Without --all, --limit is the maximum number of results; values above
    /// 100 are fetched across several pages.
    #[arg(long, help = "Fetch every page (follows paging cursors)")]
    pub all: bool,

    /// Properties to include in response (comma-separated).
    ///
    /// By default, only a subset of properties are returned.
    /// Specify additional properties to include them.
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,

    /// Include archived records.
    #[arg(long, help = "Include archived records")]
    pub archived: bool,
}

/// Arguments for get operations.
#[derive(Debug, Args)]
pub struct GetArgs {
    /// The object ID to retrieve.
    #[arg(help = "Object ID")]
    pub id: String,

    /// Properties to include in response (comma-separated).
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,
}

/// Arguments for create operations.
#[derive(Debug, Args)]
pub struct CreateArgs {
    /// Properties as JSON object.
    ///
    /// Example: '{"email": "user@example.com", "firstname": "Jane"}'
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: String,

    /// Associate with objects (format: type:id, can be repeated).
    ///
    /// Example: --associate companies:12345 --associate deals:67890
    #[arg(long, value_name = "TYPE:ID", help = "Associate with objects")]
    pub associate: Option<Vec<String>>,
}

/// Arguments for update operations.
#[derive(Debug, Args)]
pub struct UpdateArgs {
    /// The object ID to update.
    #[arg(help = "Object ID")]
    pub id: String,

    /// Properties to update as JSON object.
    ///
    /// Example: '{"firstname": "Jane", "lastname": "Doe"}'
    #[arg(long, value_name = "JSON", help = "Properties to update as JSON")]
    pub properties: String,
}

/// Arguments for delete operations.
#[derive(Debug, Args)]
pub struct DeleteArgs {
    /// The object ID to delete.
    #[arg(help = "Object ID")]
    pub id: String,

    /// Confirm deletion without prompting.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for search operations.
#[derive(Debug, Args)]
pub struct SearchArgs {
    /// Search query string.
    ///
    /// Use HubSpot's filter syntax:
    ///   - Simple: "email:*@example.com"
    ///   - Multiple: "firstname:John AND company:Acme"
    ///
    /// For complex filters, use --filter-groups with JSON.
    #[arg(short = 'Q', long, help = "Search query")]
    pub query: Option<String>,

    /// Filter groups as JSON for complex queries.
    ///
    /// Example: '[{"filters":[{"propertyName":"email","operator":"CONTAINS_TOKEN","value":"example.com"}]}]'
    #[arg(long, value_name = "JSON", help = "Filter groups as JSON")]
    pub filter_groups: Option<String>,

    /// Properties to search.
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
    ///
    /// Example: "-createdate" for newest first
    #[arg(long, help = "Sort by property (- for desc)")]
    pub sort: Option<String>,
}

/// Arguments for batch create.
#[derive(Debug, Args)]
pub struct BatchCreateArgs {
    /// Array of objects to create as JSON.
    ///
    /// Example: '[{"properties":{"email":"a@x.com"}},{"properties":{"email":"b@x.com"}}]'
    ///
    /// Any number; sent in chunks of 100. Pass @file.json or - (stdin) for large inputs.
    #[arg(long, value_name = "JSON", help = "Array of objects as JSON")]
    pub inputs: String,
}

/// Arguments for batch update.
#[derive(Debug, Args)]
pub struct BatchUpdateArgs {
    /// Array of objects to update as JSON.
    ///
    /// Each object must include "id" and "properties".
    /// Example: '[{"id":"123","properties":{"firstname":"Jane"}}]'
    ///
    /// Any number; sent in chunks of 100. Pass @file.json or - (stdin) for large inputs.
    #[arg(long, value_name = "JSON", help = "Array of updates as JSON")]
    pub inputs: String,
}

// Custom object argument structs

/// Arguments for listing custom object records.
#[derive(Debug, Args)]
pub struct CustomObjectListArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    #[command(flatten)]
    pub list_args: ListArgs,
}

/// Arguments for getting a custom object record.
#[derive(Debug, Args)]
pub struct CustomObjectGetArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// The record ID.
    #[arg(help = "Record ID")]
    pub id: String,

    /// Properties to include.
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

    /// Properties as JSON.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: String,
}

/// Arguments for updating a custom object record.
#[derive(Debug, Args)]
pub struct CustomObjectUpdateArgs {
    /// The custom object type name or ID.
    #[arg(help = "Custom object type")]
    pub object_type: String,

    /// The record ID.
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

    /// The record ID.
    #[arg(help = "Record ID")]
    pub id: String,
}

// Association argument structs

/// Arguments for listing associations.
#[derive(Debug, Args)]
pub struct AssociationListArgs {
    /// The source object type (e.g., contacts).
    #[arg(help = "Source object type")]
    pub from_object_type: String,

    /// The source object ID.
    #[arg(help = "Source object ID")]
    pub from_object_id: String,

    /// The target object type (e.g., companies).
    #[arg(help = "Target object type")]
    pub to_object_type: String,
}

/// Arguments for creating an association.
#[derive(Debug, Args)]
pub struct AssociationCreateArgs {
    /// The source object type.
    #[arg(help = "Source object type")]
    pub from_object_type: String,

    /// The source object ID.
    #[arg(help = "Source object ID")]
    pub from_object_id: String,

    /// The target object type.
    #[arg(help = "Target object type")]
    pub to_object_type: String,

    /// The target object ID.
    #[arg(help = "Target object ID")]
    pub to_object_id: String,

    /// The association type ID.
    #[arg(long, help = "Association type ID")]
    pub association_type: Option<String>,
}

/// Arguments for deleting an association.
#[derive(Debug, Args)]
pub struct AssociationDeleteArgs {
    /// The source object type.
    #[arg(help = "Source object type")]
    pub from_object_type: String,

    /// The source object ID.
    #[arg(help = "Source object ID")]
    pub from_object_id: String,

    /// The target object type.
    #[arg(help = "Target object type")]
    pub to_object_type: String,

    /// The target object ID.
    #[arg(help = "Target object ID")]
    pub to_object_id: String,
}

/// Arguments for listing association types.
#[derive(Debug, Args)]
pub struct AssociationTypesArgs {
    /// The source object type.
    #[arg(help = "Source object type")]
    pub from_object_type: String,

    /// The target object type.
    #[arg(help = "Target object type")]
    pub to_object_type: String,
}

// Property argument structs

/// Arguments for listing properties.
#[derive(Debug, Args)]
pub struct PropertyListArgs {
    /// The object type (e.g., contacts, companies).
    #[arg(help = "Object type")]
    pub object_type: String,

    /// Include archived properties.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a property.
#[derive(Debug, Args)]
pub struct PropertyGetArgs {
    /// The object type.
    #[arg(help = "Object type")]
    pub object_type: String,

    /// The property name.
    #[arg(help = "Property name")]
    pub property_name: String,
}

/// Arguments for creating a property.
#[derive(Debug, Args)]
pub struct PropertyCreateArgs {
    /// The object type.
    #[arg(help = "Object type")]
    pub object_type: String,

    /// Property definition as JSON.
    #[arg(long, value_name = "JSON", help = "Property definition as JSON")]
    pub definition: String,
}

/// Arguments for updating a property.
#[derive(Debug, Args)]
pub struct PropertyUpdateArgs {
    /// The object type.
    #[arg(help = "Object type")]
    pub object_type: String,

    /// The property name.
    #[arg(help = "Property name")]
    pub property_name: String,

    /// Property updates as JSON.
    #[arg(long, value_name = "JSON", help = "Updates as JSON")]
    pub updates: String,
}

/// Arguments for deleting a property.
#[derive(Debug, Args)]
pub struct PropertyDeleteArgs {
    /// The object type.
    #[arg(help = "Object type")]
    pub object_type: String,

    /// The property name.
    #[arg(help = "Property name")]
    pub property_name: String,
}

// Pipeline argument structs

/// Arguments for listing pipelines.
#[derive(Debug, Args)]
pub struct PipelineListArgs {
    /// The object type (deals or tickets).
    #[arg(help = "Object type (deals or tickets)")]
    pub object_type: String,
}

/// Arguments for getting a pipeline.
#[derive(Debug, Args)]
pub struct PipelineGetArgs {
    /// The object type.
    #[arg(help = "Object type")]
    pub object_type: String,

    /// The pipeline ID.
    #[arg(help = "Pipeline ID")]
    pub pipeline_id: String,
}

/// Arguments for listing pipeline stages.
#[derive(Debug, Args)]
pub struct PipelineStagesArgs {
    /// The object type.
    #[arg(help = "Object type")]
    pub object_type: String,

    /// The pipeline ID.
    #[arg(help = "Pipeline ID")]
    pub pipeline_id: String,
}

// Owner argument structs

/// Arguments for listing owners.
#[derive(Debug, Args)]
pub struct OwnerListArgs {
    /// Filter by email.
    #[arg(long, help = "Filter by email")]
    pub email: Option<String>,

    /// Pagination cursor.
    #[arg(long, help = "Pagination cursor")]
    pub after: Option<String>,

    /// Follow pagination cursors and return every result.
    ///
    /// Fetches pages of up to 100 until HubSpot reports no further page.
    /// Without --all, --limit is the maximum number of results; values above
    /// 100 are fetched across several pages.
    #[arg(long, help = "Fetch every page (follows paging cursors)")]
    pub all: bool,

    /// Maximum results.
    #[arg(short, long, default_value = "100", help = "Max results")]
    pub limit: u32,
}

/// Arguments for getting an owner.
#[derive(Debug, Args)]
pub struct OwnerGetArgs {
    /// The owner ID.
    #[arg(help = "Owner ID")]
    pub id: String,
}
