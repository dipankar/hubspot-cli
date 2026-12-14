//! Deal-specific commands with rich help text for LLM agents.
//!
//! Deals represent sales opportunities and move through pipeline stages.

use clap::{Args, Subcommand};

/// Deals command group.
///
/// Deals are CRM records that represent sales opportunities. Each deal
/// has a pipeline and stage, and can be associated with contacts, companies,
/// and other objects.
///
/// DEFAULT PROPERTIES:
///   - dealname: Name of the deal
///   - amount: Deal value
///   - dealstage: Current stage in pipeline
///   - pipeline: Pipeline ID
///
/// COMMON PROPERTIES:
///   - dealname (required for create)
///   - amount
///   - closedate
///   - pipeline
///   - dealstage
///   - hubspot_owner_id
///   - deal_currency_code
///   - hs_priority
///
/// PIPELINES & STAGES:
///   Deals must belong to a pipeline and stage. Use 'hubspot crm pipelines list deals'
///   to see available pipelines and stages.
///
/// EXAMPLES:
///   # List first 10 deals
///   hubspot crm deals list --limit 10
///
///   # Create a new deal
///   hubspot crm deals create --dealname "Enterprise Contract" --amount 50000
///
///   # Create deal with pipeline and stage
///   hubspot crm deals create --dealname "New Lead" --pipeline "default" --stage "appointmentscheduled"
///
///   # Search high-value deals
///   hubspot crm deals search --filter-groups '[{"filters":[{"propertyName":"amount","operator":"GTE","value":"100000"}]}]'
///
/// ERROR CODES:
///   VALIDATION_ERROR (exit 5)   - Invalid input data
///   NOT_FOUND (exit 6)          - Deal not found
///   AUTH_ERROR (exit 3)         - Authentication failed
///   RATE_LIMIT (exit 7)         - Rate limit exceeded
///
/// REQUIRED SCOPES:
///   - crm.objects.deals.read
///   - crm.objects.deals.write
#[derive(Debug, Args)]
pub struct DealsCommand {
    #[command(subcommand)]
    pub command: DealsSubcommand,
}

/// Deal subcommands.
#[derive(Debug, Subcommand)]
pub enum DealsSubcommand {
    /// List deals with pagination.
    #[command(alias = "ls")]
    List(DealListArgs),

    /// Get a single deal by ID.
    Get(DealGetArgs),

    /// Create a new deal.
    Create(DealCreateArgs),

    /// Update an existing deal.
    Update(DealUpdateArgs),

    /// Delete a deal.
    #[command(alias = "rm")]
    Delete(DealDeleteArgs),

    /// Search deals with filters.
    Search(DealSearchArgs),

    /// Batch create multiple deals.
    BatchCreate(DealBatchCreateArgs),

    /// Batch update multiple deals.
    BatchUpdate(DealBatchUpdateArgs),

    /// Batch read multiple deals by ID.
    BatchRead(DealBatchReadArgs),

    /// Merge duplicate deals.
    Merge(DealMergeArgs),
}

/// Arguments for listing deals.
#[derive(Debug, Args)]
pub struct DealListArgs {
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

    /// Include archived deals.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a deal.
#[derive(Debug, Args)]
pub struct DealGetArgs {
    /// The deal ID to retrieve.
    #[arg(help = "Deal ID")]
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

/// Arguments for creating a deal.
#[derive(Debug, Args)]
pub struct DealCreateArgs {
    /// Deal name (required if not using --properties).
    #[arg(long, required_unless_present = "properties", help = "Deal name")]
    pub dealname: Option<String>,

    /// Deal amount/value.
    #[arg(short, long, help = "Deal amount")]
    pub amount: Option<String>,

    /// Expected close date (YYYY-MM-DD or timestamp).
    #[arg(long, help = "Close date")]
    pub closedate: Option<String>,

    /// Pipeline ID or name.
    #[arg(long, help = "Pipeline ID")]
    pub pipeline: Option<String>,

    /// Stage ID or name within the pipeline.
    #[arg(long, help = "Deal stage")]
    pub stage: Option<String>,

    /// Deal owner ID.
    #[arg(long, help = "Owner ID")]
    pub owner: Option<String>,

    /// Properties as JSON object.
    #[arg(long, value_name = "JSON", conflicts_with_all = ["dealname", "amount", "closedate", "pipeline", "stage", "owner"], help = "Properties as JSON")]
    pub properties: Option<String>,

    /// Associate with objects (format: type:id).
    #[arg(long, value_name = "TYPE:ID", help = "Associate with objects")]
    pub associate: Option<Vec<String>>,
}

/// Arguments for updating a deal.
#[derive(Debug, Args)]
pub struct DealUpdateArgs {
    /// The deal ID to update.
    #[arg(help = "Deal ID")]
    pub id: String,

    /// Deal name.
    #[arg(long, help = "Deal name")]
    pub dealname: Option<String>,

    /// Deal amount/value.
    #[arg(short, long, help = "Deal amount")]
    pub amount: Option<String>,

    /// Expected close date.
    #[arg(long, help = "Close date")]
    pub closedate: Option<String>,

    /// Pipeline ID.
    #[arg(long, help = "Pipeline ID")]
    pub pipeline: Option<String>,

    /// Stage ID within pipeline.
    #[arg(long, help = "Deal stage")]
    pub stage: Option<String>,

    /// Properties to update as JSON.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for deleting a deal.
#[derive(Debug, Args)]
pub struct DealDeleteArgs {
    /// The deal ID to delete.
    #[arg(help = "Deal ID")]
    pub id: String,

    /// Skip confirmation prompt.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for searching deals.
#[derive(Debug, Args)]
pub struct DealSearchArgs {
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

/// Arguments for batch creating deals.
#[derive(Debug, Args)]
pub struct DealBatchCreateArgs {
    /// Array of deals to create as JSON.
    #[arg(long, value_name = "JSON", help = "Deals as JSON array")]
    pub inputs: String,
}

/// Arguments for batch updating deals.
#[derive(Debug, Args)]
pub struct DealBatchUpdateArgs {
    /// Array of deal updates as JSON.
    #[arg(long, value_name = "JSON", help = "Updates as JSON array")]
    pub inputs: String,
}

/// Arguments for batch reading deals.
#[derive(Debug, Args)]
pub struct DealBatchReadArgs {
    /// Deal IDs to retrieve (comma-separated).
    #[arg(long, value_delimiter = ',', help = "Deal IDs")]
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

/// Arguments for merging deals.
#[derive(Debug, Args)]
pub struct DealMergeArgs {
    /// The primary deal ID (will be kept).
    #[arg(long, help = "Primary deal ID")]
    pub primary: String,

    /// The secondary deal ID (will be merged into primary).
    #[arg(long, help = "Secondary deal ID")]
    pub secondary: String,
}
