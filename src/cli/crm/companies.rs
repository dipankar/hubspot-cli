//! Company-specific commands with rich help text for LLM agents.
//!
//! This module provides company CRUD operations following the contacts pattern.

use clap::{Args, Subcommand};

/// Companies command group.
///
/// Companies are CRM records that represent organizations. Each company
/// can be associated with contacts, deals, tickets, and other objects.
///
/// DEFAULT PROPERTIES:
///   When listing or getting companies, these properties are returned by default:
///   - name: Company name
///   - domain: Company domain/website
///   - industry: Industry classification
///
///   Use --properties to request additional properties.
///
/// COMMON PROPERTIES:
///   - name (required for create)
///   - domain
///   - industry
///   - phone
///   - city
///   - state
///   - country
///   - numberofemployees
///   - annualrevenue
///   - hubspot_owner_id
///   - lifecyclestage
///
/// EXAMPLES:
///   # List first 10 companies
///   hubspot crm companies list --limit 10
///
///   # Get a specific company with additional properties
///   hubspot crm companies get 12345 --properties phone,city,annualrevenue
///
///   # Create a new company
///   hubspot crm companies create --name "Acme Inc" --domain "acme.com"
///
///   # Create with JSON properties
///   hubspot crm companies create --properties '{"name":"Acme Inc","industry":"Technology"}'
///
///   # Update a company
///   hubspot crm companies update 12345 --name "Acme Corporation"
///
///   # Search companies by industry
///   hubspot crm companies search --query "industry:Technology"
///
///   # Search with complex filters
///   hubspot crm companies search --filter-groups '[{"filters":[{"propertyName":"annualrevenue","operator":"GTE","value":"1000000"}]}]'
///
/// OUTPUT STRUCTURE:
///   All company commands return JSON with this structure:
///
///   Success (single object):
///   {
///     "success": true,
///     "data": {
///       "id": "12345",
///       "properties": {
///         "name": "Acme Inc",
///         "domain": "acme.com",
///         "industry": "Technology"
///       }
///     }
///   }
///
/// ERROR CODES:
///   VALIDATION_ERROR (exit 5)   - Invalid input data
///   NOT_FOUND (exit 6)          - Company not found
///   AUTH_ERROR (exit 3)         - Authentication failed
///   RATE_LIMIT (exit 7)         - Rate limit exceeded
///
/// REQUIRED SCOPES:
///   - crm.objects.companies.read (for list, get, search)
///   - crm.objects.companies.write (for create, update, delete)
#[derive(Debug, Args)]
pub struct CompaniesCommand {
    #[command(subcommand)]
    pub command: CompaniesSubcommand,
}

/// Company subcommands.
#[derive(Debug, Subcommand)]
pub enum CompaniesSubcommand {
    /// List companies with pagination and filtering.
    ///
    /// Returns a paginated list of companies. Use --after with the
    /// next_cursor value to fetch subsequent pages.
    ///
    /// EXAMPLES:
    ///   hubspot crm companies list --limit 10
    ///   hubspot crm companies list --limit 10 --after "abc123"
    ///   hubspot crm companies list --properties phone,city
    #[command(alias = "ls")]
    List(CompanyListArgs),

    /// Get a single company by ID.
    ///
    /// Retrieves a company by its HubSpot record ID.
    ///
    /// EXAMPLES:
    ///   hubspot crm companies get 12345
    ///   hubspot crm companies get 12345 --properties phone,city,annualrevenue
    Get(CompanyGetArgs),

    /// Create a new company.
    ///
    /// Creates a new company with the specified properties.
    ///
    /// EXAMPLES:
    ///   hubspot crm companies create --name "Acme Inc" --domain "acme.com"
    ///   hubspot crm companies create --properties '{"name":"Acme Inc","industry":"Tech"}'
    Create(CompanyCreateArgs),

    /// Update an existing company.
    ///
    /// Updates a company's properties. Only specified properties are changed.
    ///
    /// EXAMPLES:
    ///   hubspot crm companies update 12345 --name "Acme Corporation"
    ///   hubspot crm companies update 12345 --properties '{"annualrevenue":"5000000"}'
    Update(CompanyUpdateArgs),

    /// Delete a company.
    ///
    /// Moves a company to the recycle bin (soft delete).
    ///
    /// EXAMPLES:
    ///   hubspot crm companies delete 12345
    ///   hubspot crm companies delete 12345 --yes
    #[command(alias = "rm")]
    Delete(CompanyDeleteArgs),

    /// Search companies with filters.
    ///
    /// Search for companies using HubSpot's CRM search API.
    ///
    /// FILTER OPERATORS:
    ///   EQ, NEQ, LT, LTE, GT, GTE, CONTAINS_TOKEN, NOT_CONTAINS_TOKEN,
    ///   HAS_PROPERTY, NOT_HAS_PROPERTY, IN, NOT_IN
    ///
    /// EXAMPLES:
    ///   hubspot crm companies search --query "industry:Technology"
    ///   hubspot crm companies search --filter-groups '[{"filters":[{"propertyName":"annualrevenue","operator":"GTE","value":"1000000"}]}]'
    Search(CompanySearchArgs),

    /// Batch create multiple companies.
    ///
    /// Inputs are sent in chunks of 100 (HubSpot's per-request limit).
    ///
    /// EXAMPLE:
    ///   hubspot crm companies batch-create --inputs '[{"properties":{"name":"Acme"}},{"properties":{"name":"Beta"}}]'
    BatchCreate(CompanyBatchCreateArgs),

    /// Batch update multiple companies.
    ///
    /// Inputs are sent in chunks of 100 (HubSpot's per-request limit).
    ///
    /// EXAMPLE:
    ///   hubspot crm companies batch-update --inputs '[{"id":"123","properties":{"industry":"Tech"}}]'
    BatchUpdate(CompanyBatchUpdateArgs),

    /// Batch read multiple companies by ID.
    ///
    /// Retrieves multiple companies in a single API call.
    ///
    /// EXAMPLE:
    ///   hubspot crm companies batch-read --ids 123,456,789
    BatchRead(CompanyBatchReadArgs),

    /// Merge duplicate companies.
    ///
    /// Merges two companies into one.
    ///
    /// EXAMPLE:
    ///   hubspot crm companies merge --primary 12345 --secondary 67890
    Merge(CompanyMergeArgs),
}

/// Arguments for listing companies.
#[derive(Debug, Args)]
pub struct CompanyListArgs {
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

    /// Properties to include in response (comma-separated).
    ///
    /// Default properties: name, domain, industry
    #[arg(
        short = 'P',
        long,
        value_delimiter = ',',
        help = "Properties to include"
    )]
    pub properties: Option<Vec<String>>,

    /// Include archived companies.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a company.
#[derive(Debug, Args)]
pub struct CompanyGetArgs {
    /// The company ID to retrieve.
    #[arg(help = "Company ID")]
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

/// Arguments for creating a company.
#[derive(Debug, Args)]
pub struct CompanyCreateArgs {
    /// Company name (required if not using --properties).
    #[arg(
        short,
        long,
        required_unless_present = "properties",
        help = "Company name"
    )]
    pub name: Option<String>,

    /// Company domain/website.
    #[arg(short, long, help = "Company domain")]
    pub domain: Option<String>,

    /// Industry classification.
    #[arg(long, help = "Industry")]
    pub industry: Option<String>,

    /// Phone number.
    #[arg(long, help = "Phone number")]
    pub phone: Option<String>,

    /// City.
    #[arg(long, help = "City")]
    pub city: Option<String>,

    /// State/Province.
    #[arg(long, help = "State/Province")]
    pub state: Option<String>,

    /// Country.
    #[arg(long, help = "Country")]
    pub country: Option<String>,

    /// Properties as JSON object (alternative to individual args).
    #[arg(long, value_name = "JSON", conflicts_with_all = ["name", "domain", "industry", "phone", "city", "state", "country"], help = "Properties as JSON")]
    pub properties: Option<String>,

    /// Associate with objects (format: type:id).
    #[arg(long, value_name = "TYPE:ID", help = "Associate with objects")]
    pub associate: Option<Vec<String>>,
}

/// Arguments for updating a company.
#[derive(Debug, Args)]
pub struct CompanyUpdateArgs {
    /// The company ID to update.
    #[arg(help = "Company ID")]
    pub id: String,

    /// Company name.
    #[arg(short, long, help = "Company name")]
    pub name: Option<String>,

    /// Company domain/website.
    #[arg(short, long, help = "Company domain")]
    pub domain: Option<String>,

    /// Industry classification.
    #[arg(long, help = "Industry")]
    pub industry: Option<String>,

    /// Phone number.
    #[arg(long, help = "Phone number")]
    pub phone: Option<String>,

    /// Properties to update as JSON object.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for deleting a company.
#[derive(Debug, Args)]
pub struct CompanyDeleteArgs {
    /// The company ID to delete.
    #[arg(help = "Company ID")]
    pub id: String,

    /// Skip confirmation prompt.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for searching companies.
#[derive(Debug, Args)]
pub struct CompanySearchArgs {
    /// Search query string.
    #[arg(short = 'Q', long, help = "Search query")]
    pub query: Option<String>,

    /// Filter groups as JSON for complex queries.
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

    /// Sort by property (prefix with - for descending).
    #[arg(long, help = "Sort property (- for desc)")]
    pub sort: Option<String>,
}

/// Arguments for batch creating companies.
#[derive(Debug, Args)]
pub struct CompanyBatchCreateArgs {
    /// Array of companies to create as JSON.
    #[arg(long, value_name = "JSON", help = "Companies as JSON array")]
    pub inputs: String,
}

/// Arguments for batch updating companies.
#[derive(Debug, Args)]
pub struct CompanyBatchUpdateArgs {
    /// Array of company updates as JSON.
    #[arg(long, value_name = "JSON", help = "Updates as JSON array")]
    pub inputs: String,
}

/// Arguments for batch reading companies.
#[derive(Debug, Args)]
pub struct CompanyBatchReadArgs {
    /// Company IDs to retrieve (comma-separated).
    #[arg(long, value_delimiter = ',', help = "Company IDs")]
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

/// Arguments for merging companies.
#[derive(Debug, Args)]
pub struct CompanyMergeArgs {
    /// The primary company ID (will be kept).
    #[arg(long, help = "Primary company ID")]
    pub primary: String,

    /// The secondary company ID (will be merged into primary).
    #[arg(long, help = "Secondary company ID")]
    pub secondary: String,
}
