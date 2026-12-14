//! Contact-specific commands with rich help text for LLM agents.
//!
//! This module provides the reference implementation for CRM object commands.
//! Other object types follow the same pattern.

use clap::{Args, Subcommand};

/// Contacts command group.
///
/// Contacts are CRM records that represent individual people. Each contact
/// has a unique email address and can be associated with companies, deals,
/// tickets, and other objects.
///
/// DEFAULT PROPERTIES:
///   When listing or getting contacts, these properties are returned by default:
///   - email: Contact's email address
///   - firstname: First name
///   - lastname: Last name
///
///   Use --properties to request additional properties.
///
/// COMMON PROPERTIES:
///   - email (required for create)
///   - firstname
///   - lastname
///   - phone
///   - company
///   - website
///   - lifecyclestage: subscriber, lead, marketingqualifiedlead,
///     salesqualifiedlead, opportunity, customer, evangelist, other
///   - hs_lead_status: NEW, OPEN, IN_PROGRESS, OPEN_DEAL, UNQUALIFIED,
///     ATTEMPTED_TO_CONTACT, CONNECTED, BAD_TIMING
///
/// EXAMPLES:
///   # List first 10 contacts
///   hubspot crm contacts list --limit 10
///
///   # Get a specific contact with additional properties
///   hubspot crm contacts get 12345 --properties phone,company,lifecyclestage
///
///   # Create a new contact
///   hubspot crm contacts create --email "jane@example.com" \
///     --firstname "Jane" --lastname "Doe"
///
///   # Create with JSON properties
///   hubspot crm contacts create --properties '{"email":"john@example.com","firstname":"John"}'
///
///   # Update a contact
///   hubspot crm contacts update 12345 --firstname "Jane" --lastname "Smith"
///
///   # Search contacts by email domain
///   hubspot crm contacts search --query "email:*@example.com"
///
///   # Search with complex filters
///   hubspot crm contacts search --filter-groups '[{"filters":[{"propertyName":"lifecyclestage","operator":"EQ","value":"customer"}]}]'
///
///   # Batch create contacts
///   hubspot crm contacts batch-create --inputs '[{"properties":{"email":"a@x.com"}},{"properties":{"email":"b@x.com"}}]'
///
/// OUTPUT STRUCTURE:
///   All contact commands return JSON with this structure:
///
///   Success (single object):
///   {
///     "success": true,
///     "data": {
///       "id": "12345",
///       "properties": {
///         "email": "jane@example.com",
///         "firstname": "Jane",
///         "lastname": "Doe",
///         "createdate": "2024-01-15T10:30:00Z",
///         "lastmodifieddate": "2024-01-15T10:30:00Z"
///       },
///       "createdAt": "2024-01-15T10:30:00Z",
///       "updatedAt": "2024-01-15T10:30:00Z",
///       "archived": false
///     }
///   }
///
///   Success (list):
///   {
///     "success": true,
///     "data": [...],
///     "paging": {
///       "next_cursor": "abc123",
///       "has_more": true
///     }
///   }
///
/// ERROR CODES:
///   VALIDATION_ERROR (exit 5)   - Invalid input data
///   DUPLICATE_EMAIL (exit 5)    - Email already exists
///   NOT_FOUND (exit 6)          - Contact not found
///   AUTH_ERROR (exit 3)         - Authentication failed
///   RATE_LIMIT (exit 7)         - Rate limit exceeded
///
/// REQUIRED SCOPES:
///   - crm.objects.contacts.read (for list, get, search)
///   - crm.objects.contacts.write (for create, update, delete)
#[derive(Debug, Args)]
pub struct ContactsCommand {
    #[command(subcommand)]
    pub command: ContactsSubcommand,
}

/// Contact subcommands.
#[derive(Debug, Subcommand)]
pub enum ContactsSubcommand {
    /// List contacts with pagination and filtering.
    ///
    /// Returns a paginated list of contacts. Use --after with the
    /// next_cursor value to fetch subsequent pages.
    ///
    /// EXAMPLES:
    ///   # List first 10 contacts
    ///   hubspot crm contacts list --limit 10
    ///
    ///   # Get next page
    ///   hubspot crm contacts list --limit 10 --after "abc123"
    ///
    ///   # Include specific properties
    ///   hubspot crm contacts list --properties phone,company
    ///
    ///   # Include archived contacts
    ///   hubspot crm contacts list --archived
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": [
    ///       {"id": "123", "properties": {...}},
    ///       {"id": "456", "properties": {...}}
    ///     ],
    ///     "paging": {
    ///       "next_cursor": "xyz789",
    ///       "has_more": true
    ///     }
    ///   }
    #[command(alias = "ls")]
    List(ContactListArgs),

    /// Get a single contact by ID.
    ///
    /// Retrieves a contact by its HubSpot record ID.
    ///
    /// EXAMPLES:
    ///   # Get contact with default properties
    ///   hubspot crm contacts get 12345
    ///
    ///   # Get with additional properties
    ///   hubspot crm contacts get 12345 --properties phone,company,lifecyclestage
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "id": "12345",
    ///       "properties": {
    ///         "email": "jane@example.com",
    ///         "firstname": "Jane"
    ///       }
    ///     }
    ///   }
    Get(ContactGetArgs),

    /// Create a new contact.
    ///
    /// Creates a new contact with the specified properties.
    /// Email is required and must be unique.
    ///
    /// EXAMPLES:
    ///   # Create with individual arguments
    ///   hubspot crm contacts create --email "jane@example.com" \
    ///     --firstname "Jane" --lastname "Doe"
    ///
    ///   # Create with JSON properties
    ///   hubspot crm contacts create --properties '{"email":"john@example.com","firstname":"John","lifecyclestage":"lead"}'
    ///
    ///   # Create and associate with company
    ///   hubspot crm contacts create --email "user@acme.com" \
    ///     --associate companies:12345
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "id": "67890",
    ///       "properties": {...}
    ///     }
    ///   }
    Create(ContactCreateArgs),

    /// Update an existing contact.
    ///
    /// Updates a contact's properties. Only specified properties are changed.
    ///
    /// EXAMPLES:
    ///   # Update individual properties
    ///   hubspot crm contacts update 12345 --firstname "Jane" --lastname "Smith"
    ///
    ///   # Update with JSON
    ///   hubspot crm contacts update 12345 --properties '{"lifecyclestage":"customer"}'
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "id": "12345",
    ///       "properties": {...}
    ///     }
    ///   }
    Update(ContactUpdateArgs),

    /// Delete a contact.
    ///
    /// Moves a contact to the recycle bin (soft delete).
    /// The contact can be restored from the HubSpot UI.
    ///
    /// EXAMPLES:
    ///   # Delete with confirmation prompt
    ///   hubspot crm contacts delete 12345
    ///
    ///   # Delete without confirmation
    ///   hubspot crm contacts delete 12345 --yes
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "deleted": true,
    ///       "id": "12345"
    ///     }
    ///   }
    #[command(alias = "rm")]
    Delete(ContactDeleteArgs),

    /// Search contacts with filters.
    ///
    /// Search for contacts using HubSpot's CRM search API.
    /// Supports both simple query strings and complex filter groups.
    ///
    /// QUERY SYNTAX:
    ///   Simple queries: "property:value"
    ///   Wildcards: "email:*@example.com"
    ///   Multiple: Use --filter-groups for complex queries
    ///
    /// FILTER OPERATORS:
    ///   EQ, NEQ, LT, LTE, GT, GTE, CONTAINS_TOKEN, NOT_CONTAINS_TOKEN,
    ///   HAS_PROPERTY, NOT_HAS_PROPERTY, IN, NOT_IN
    ///
    /// EXAMPLES:
    ///   # Simple search
    ///   hubspot crm contacts search --query "email:*@example.com"
    ///
    ///   # Search by lifecycle stage
    ///   hubspot crm contacts search --query "lifecyclestage:customer"
    ///
    ///   # Complex filter
    ///   hubspot crm contacts search --filter-groups '[{
    ///     "filters": [
    ///       {"propertyName": "lifecyclestage", "operator": "EQ", "value": "customer"},
    ///       {"propertyName": "hs_lead_status", "operator": "EQ", "value": "OPEN"}
    ///     ]
    ///   }]'
    ///
    ///   # With sorting
    ///   hubspot crm contacts search --query "email:*@example.com" \
    ///     --sort "-createdate"
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": [...],
    ///     "paging": {
    ///       "next_cursor": "...",
    ///       "has_more": true
    ///     },
    ///     "total": 42
    ///   }
    Search(ContactSearchArgs),

    /// Batch create multiple contacts.
    ///
    /// Inputs are sent in chunks of 100 (HubSpot's per-request limit).
    /// More efficient than individual creates for bulk operations.
    ///
    /// EXAMPLES:
    ///   hubspot crm contacts batch-create --inputs '[
    ///     {"properties": {"email": "a@example.com", "firstname": "Alice"}},
    ///     {"properties": {"email": "b@example.com", "firstname": "Bob"}}
    ///   ]'
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "results": [...],
    ///       "errors": [],
    ///       "num_errors": 0
    ///     }
    ///   }
    BatchCreate(ContactBatchCreateArgs),

    /// Batch update multiple contacts.
    ///
    /// Inputs are sent in chunks of 100 (HubSpot's per-request limit).
    /// Each update must include the contact ID.
    ///
    /// EXAMPLES:
    ///   hubspot crm contacts batch-update --inputs '[
    ///     {"id": "123", "properties": {"lifecyclestage": "customer"}},
    ///     {"id": "456", "properties": {"lifecyclestage": "customer"}}
    ///   ]'
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "results": [...],
    ///       "errors": [],
    ///       "num_errors": 0
    ///     }
    ///   }
    BatchUpdate(ContactBatchUpdateArgs),

    /// Batch read multiple contacts by ID.
    ///
    /// Retrieves multiple contacts in a single API call.
    /// More efficient than individual gets for bulk reads.
    ///
    /// EXAMPLES:
    ///   hubspot crm contacts batch-read --ids 123,456,789
    ///
    ///   hubspot crm contacts batch-read --ids 123,456 \
    ///     --properties email,firstname,lifecyclestage
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "results": [...],
    ///       "errors": []
    ///     }
    ///   }
    BatchRead(ContactBatchReadArgs),

    /// Merge duplicate contacts.
    ///
    /// Merges two contacts into one. The primary contact is kept,
    /// and data from the secondary contact is merged in.
    ///
    /// EXAMPLES:
    ///   hubspot crm contacts merge --primary 12345 --secondary 67890
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "merged_id": "12345"
    ///     }
    ///   }
    Merge(ContactMergeArgs),
}

/// Arguments for listing contacts.
#[derive(Debug, Args)]
pub struct ContactListArgs {
    /// Maximum number of results to return.
    ///
    /// Default is 10. HubSpot pages hold at most 100 results, so larger values fetch several pages.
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
    #[arg(long, help = "Pagination cursor")]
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
    /// Default properties: email, firstname, lastname
    /// Example: --properties phone,company,lifecyclestage
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,

    /// Include archived contacts.
    ///
    /// By default, archived contacts are excluded.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a contact.
#[derive(Debug, Args)]
pub struct ContactGetArgs {
    /// The contact ID to retrieve.
    ///
    /// This is the HubSpot record ID (numeric string).
    #[arg(help = "Contact ID")]
    pub id: String,

    /// Properties to include in response (comma-separated).
    ///
    /// Default properties: email, firstname, lastname
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,
}

/// Arguments for creating a contact.
#[derive(Debug, Args)]
pub struct ContactCreateArgs {
    /// Contact email address (required if not using --properties).
    ///
    /// Email must be unique across all contacts.
    #[arg(
        short,
        long,
        required_unless_present = "properties",
        help = "Email address"
    )]
    pub email: Option<String>,

    /// First name.
    #[arg(long, help = "First name")]
    pub firstname: Option<String>,

    /// Last name.
    #[arg(long, help = "Last name")]
    pub lastname: Option<String>,

    /// Phone number.
    #[arg(long, help = "Phone number")]
    pub phone: Option<String>,

    /// Company name.
    #[arg(long, help = "Company name")]
    pub company: Option<String>,

    /// Properties as JSON object (alternative to individual args).
    ///
    /// Example: '{"email":"jane@example.com","firstname":"Jane"}'
    #[arg(long, value_name = "JSON", conflicts_with_all = ["email", "firstname", "lastname", "phone", "company"], help = "Properties as JSON")]
    pub properties: Option<String>,

    /// Associate with objects (format: type:id).
    ///
    /// Can be repeated to create multiple associations.
    /// Example: --associate companies:12345 --associate deals:67890
    #[arg(long, value_name = "TYPE:ID", help = "Associate with objects")]
    pub associate: Option<Vec<String>>,
}

/// Arguments for updating a contact.
#[derive(Debug, Args)]
pub struct ContactUpdateArgs {
    /// The contact ID to update.
    #[arg(help = "Contact ID")]
    pub id: String,

    /// First name.
    #[arg(long, help = "First name")]
    pub firstname: Option<String>,

    /// Last name.
    #[arg(long, help = "Last name")]
    pub lastname: Option<String>,

    /// Phone number.
    #[arg(long, help = "Phone number")]
    pub phone: Option<String>,

    /// Company name.
    #[arg(long, help = "Company name")]
    pub company: Option<String>,

    /// Properties to update as JSON object.
    ///
    /// Example: '{"lifecyclestage":"customer"}'
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for deleting a contact.
#[derive(Debug, Args)]
pub struct ContactDeleteArgs {
    /// The contact ID to delete.
    #[arg(help = "Contact ID")]
    pub id: String,

    /// Skip confirmation prompt.
    ///
    /// By default, the CLI will ask for confirmation.
    /// Use --yes to skip the prompt (useful for automation).
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for searching contacts.
#[derive(Debug, Args)]
pub struct ContactSearchArgs {
    /// Search query string.
    ///
    /// Simple syntax: "property:value"
    /// Wildcards: "email:*@example.com"
    ///
    /// For complex queries, use --filter-groups instead.
    #[arg(short = 'Q', long, help = "Search query")]
    pub query: Option<String>,

    /// Filter groups as JSON for complex queries.
    ///
    /// Array of filter groups with AND logic between groups
    /// and OR logic within each group.
    ///
    /// Example:
    /// '[{"filters":[
    ///   {"propertyName":"lifecyclestage","operator":"EQ","value":"customer"},
    ///   {"propertyName":"hs_lead_status","operator":"EQ","value":"OPEN"}
    /// ]}]'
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

    /// Pagination cursor from previous response.
    #[arg(long, help = "Pagination cursor")]
    pub after: Option<String>,

    /// Follow pagination cursors and return every match.
    ///
    /// HubSpot's search API stops paging at 10,000 results.
    #[arg(long, help = "Fetch every page of results (max 10,000)")]
    pub all: bool,

    /// Sort by property.
    ///
    /// Prefix with - for descending order.
    /// Example: "-createdate" for newest first
    #[arg(long, help = "Sort property (- for desc)")]
    pub sort: Option<String>,
}

/// Arguments for batch creating contacts.
#[derive(Debug, Args)]
pub struct ContactBatchCreateArgs {
    /// Array of contacts to create as JSON.
    ///
    /// Each contact must have a "properties" object with at least "email".
    /// Any number; sent in chunks of 100. Pass @file.json or - (stdin) for large inputs.
    ///
    /// Example:
    /// '[
    ///   {"properties":{"email":"a@example.com","firstname":"Alice"}},
    ///   {"properties":{"email":"b@example.com","firstname":"Bob"}}
    /// ]'
    #[arg(long, value_name = "JSON", help = "Contacts as JSON array")]
    pub inputs: String,
}

/// Arguments for batch updating contacts.
#[derive(Debug, Args)]
pub struct ContactBatchUpdateArgs {
    /// Array of contact updates as JSON.
    ///
    /// Each object must have "id" and "properties".
    /// Any number; sent in chunks of 100. Pass @file.json or - (stdin) for large inputs.
    ///
    /// Example:
    /// '[
    ///   {"id":"123","properties":{"lifecyclestage":"customer"}},
    ///   {"id":"456","properties":{"lifecyclestage":"customer"}}
    /// ]'
    #[arg(long, value_name = "JSON", help = "Updates as JSON array")]
    pub inputs: String,
}

/// Arguments for batch reading contacts.
#[derive(Debug, Args)]
pub struct ContactBatchReadArgs {
    /// Contact IDs to retrieve (comma-separated).
    ///
    /// Any number; sent in chunks of 100. Pass @file.json or - (stdin) for large inputs.
    #[arg(long, value_delimiter = ',', help = "Contact IDs")]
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

/// Arguments for merging contacts.
#[derive(Debug, Args)]
pub struct ContactMergeArgs {
    /// The primary contact ID (will be kept).
    ///
    /// This contact will be preserved with data merged from secondary.
    #[arg(long, help = "Primary contact ID")]
    pub primary: String,

    /// The secondary contact ID (will be merged into primary).
    ///
    /// This contact will be deleted after merge.
    #[arg(long, help = "Secondary contact ID")]
    pub secondary: String,
}
