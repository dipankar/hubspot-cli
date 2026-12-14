//! Ticket-specific commands with rich help text for LLM agents.
//!
//! Tickets represent customer support requests and issues.

use clap::{Args, Subcommand};

/// Tickets command group.
///
/// Tickets are CRM records that represent customer support requests.
/// Each ticket has a pipeline and stage, and can be associated with
/// contacts, companies, and other objects.
///
/// DEFAULT PROPERTIES:
///   - subject: Ticket subject/title
///   - content: Ticket description
///   - hs_pipeline_stage: Current stage
///   - hs_ticket_priority: Priority level
///
/// COMMON PROPERTIES:
///   - subject (required for create)
///   - content
///   - hs_pipeline
///   - hs_pipeline_stage
///   - hs_ticket_priority: HIGH, MEDIUM, LOW
///   - hs_ticket_category
///   - hubspot_owner_id
///   - source_type
///
/// PIPELINES & STAGES:
///   Tickets belong to a pipeline and stage. Use 'hubspot crm pipelines list tickets'
///   to see available pipelines and stages.
///
/// EXAMPLES:
///   # List first 10 tickets
///   hubspot crm tickets list --limit 10
///
///   # Create a new ticket
///   hubspot crm tickets create --subject "Login issue" --content "User cannot login"
///
///   # Create ticket with priority
///   hubspot crm tickets create --subject "Critical bug" --priority HIGH
///
///   # Search high-priority tickets
///   hubspot crm tickets search --query "hs_ticket_priority:HIGH"
///
/// REQUIRED SCOPES:
///   - tickets
#[derive(Debug, Args)]
pub struct TicketsCommand {
    #[command(subcommand)]
    pub command: TicketsSubcommand,
}

/// Ticket subcommands.
#[derive(Debug, Subcommand)]
pub enum TicketsSubcommand {
    /// List tickets with pagination.
    #[command(alias = "ls")]
    List(TicketListArgs),

    /// Get a single ticket by ID.
    Get(TicketGetArgs),

    /// Create a new ticket.
    Create(TicketCreateArgs),

    /// Update an existing ticket.
    Update(TicketUpdateArgs),

    /// Delete a ticket.
    #[command(alias = "rm")]
    Delete(TicketDeleteArgs),

    /// Search tickets with filters.
    Search(TicketSearchArgs),

    /// Batch create multiple tickets.
    BatchCreate(TicketBatchCreateArgs),

    /// Batch update multiple tickets.
    BatchUpdate(TicketBatchUpdateArgs),

    /// Batch read multiple tickets by ID.
    BatchRead(TicketBatchReadArgs),
}

/// Arguments for listing tickets.
#[derive(Debug, Args)]
pub struct TicketListArgs {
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

    /// Include archived tickets.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a ticket.
#[derive(Debug, Args)]
pub struct TicketGetArgs {
    /// The ticket ID to retrieve.
    #[arg(help = "Ticket ID")]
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

/// Arguments for creating a ticket.
#[derive(Debug, Args)]
pub struct TicketCreateArgs {
    /// Ticket subject (required if not using --properties).
    #[arg(
        short,
        long,
        required_unless_present = "properties",
        help = "Ticket subject"
    )]
    pub subject: Option<String>,

    /// Ticket content/description.
    #[arg(short, long, help = "Ticket content")]
    pub content: Option<String>,

    /// Priority level (HIGH, MEDIUM, LOW).
    #[arg(long, help = "Priority (HIGH, MEDIUM, LOW)")]
    pub priority: Option<String>,

    /// Pipeline ID.
    #[arg(long, help = "Pipeline ID")]
    pub pipeline: Option<String>,

    /// Stage ID within the pipeline.
    #[arg(long, help = "Pipeline stage")]
    pub stage: Option<String>,

    /// Ticket category.
    #[arg(long, help = "Ticket category")]
    pub category: Option<String>,

    /// Ticket owner ID.
    #[arg(long, help = "Owner ID")]
    pub owner: Option<String>,

    /// Properties as JSON object.
    #[arg(long, value_name = "JSON", conflicts_with_all = ["subject", "content", "priority", "pipeline", "stage", "category", "owner"], help = "Properties as JSON")]
    pub properties: Option<String>,

    /// Associate with objects (format: type:id).
    #[arg(long, value_name = "TYPE:ID", help = "Associate with objects")]
    pub associate: Option<Vec<String>>,
}

/// Arguments for updating a ticket.
#[derive(Debug, Args)]
pub struct TicketUpdateArgs {
    /// The ticket ID to update.
    #[arg(help = "Ticket ID")]
    pub id: String,

    /// Ticket subject.
    #[arg(short, long, help = "Ticket subject")]
    pub subject: Option<String>,

    /// Ticket content/description.
    #[arg(short, long, help = "Ticket content")]
    pub content: Option<String>,

    /// Priority level.
    #[arg(long, help = "Priority")]
    pub priority: Option<String>,

    /// Stage ID.
    #[arg(long, help = "Pipeline stage")]
    pub stage: Option<String>,

    /// Properties to update as JSON.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for deleting a ticket.
#[derive(Debug, Args)]
pub struct TicketDeleteArgs {
    /// The ticket ID to delete.
    #[arg(help = "Ticket ID")]
    pub id: String,

    /// Skip confirmation prompt.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for searching tickets.
#[derive(Debug, Args)]
pub struct TicketSearchArgs {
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

/// Arguments for batch creating tickets.
#[derive(Debug, Args)]
pub struct TicketBatchCreateArgs {
    /// Array of tickets to create as JSON.
    #[arg(long, value_name = "JSON", help = "Tickets as JSON array")]
    pub inputs: String,
}

/// Arguments for batch updating tickets.
#[derive(Debug, Args)]
pub struct TicketBatchUpdateArgs {
    /// Array of ticket updates as JSON.
    #[arg(long, value_name = "JSON", help = "Updates as JSON array")]
    pub inputs: String,
}

/// Arguments for batch reading tickets.
#[derive(Debug, Args)]
pub struct TicketBatchReadArgs {
    /// Ticket IDs to retrieve (comma-separated).
    #[arg(long, value_delimiter = ',', help = "Ticket IDs")]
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
