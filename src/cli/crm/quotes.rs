//! Quote-specific commands with rich help text for LLM agents.
//!
//! Quotes represent sales proposals with pricing and terms.

use clap::{Args, Subcommand};

/// Quotes command group.
///
/// Quotes are sales proposals that can be sent to prospects. They contain
/// pricing, terms, and can include line items from your product library.
///
/// NOTE: The Quotes API has limited functionality compared to other CRM objects.
/// Search and batch operations may not be available for all operations.
///
/// DEFAULT PROPERTIES:
///   - hs_title: Quote title
///   - hs_expiration_date: When quote expires
///   - hs_status: Quote status
///   - hs_quote_amount: Total amount
///
/// COMMON PROPERTIES:
///   - hs_title
///   - hs_expiration_date
///   - hs_status: DRAFT, PENDING_APPROVAL, APPROVED, REJECTED, etc.
///   - hs_quote_amount
///   - hs_sender_company_name
///   - hs_sender_email
///   - hs_terms
///   - hs_quote_link
///
/// EXAMPLES:
///   # List quotes
///   hubspot crm quotes list --limit 10
///
///   # Get a quote with all properties
///   hubspot crm quotes get 12345 --properties hs_title,hs_quote_amount,hs_status
///
///   # Create a new quote
///   hubspot crm quotes create --properties '{"hs_title":"Q1 Proposal","hs_expiration_date":"2024-12-31"}'
///
/// REQUIRED SCOPES:
///   - crm.objects.quotes.read
///   - crm.objects.quotes.write
#[derive(Debug, Args)]
pub struct QuotesCommand {
    #[command(subcommand)]
    pub command: QuotesSubcommand,
}

/// Quote subcommands.
#[derive(Debug, Subcommand)]
pub enum QuotesSubcommand {
    /// List quotes with pagination.
    #[command(alias = "ls")]
    List(QuoteListArgs),

    /// Get a single quote by ID.
    Get(QuoteGetArgs),

    /// Create a new quote.
    Create(QuoteCreateArgs),

    /// Update an existing quote.
    Update(QuoteUpdateArgs),

    /// Delete a quote.
    #[command(alias = "rm")]
    Delete(QuoteDeleteArgs),
}

/// Arguments for listing quotes.
#[derive(Debug, Args)]
pub struct QuoteListArgs {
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

    /// Include archived quotes.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a quote.
#[derive(Debug, Args)]
pub struct QuoteGetArgs {
    /// The quote ID to retrieve.
    #[arg(help = "Quote ID")]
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

/// Arguments for creating a quote.
#[derive(Debug, Args)]
pub struct QuoteCreateArgs {
    /// Quote title.
    #[arg(short, long, help = "Quote title")]
    pub title: Option<String>,

    /// Expiration date (YYYY-MM-DD or timestamp).
    #[arg(long, help = "Expiration date")]
    pub expiration_date: Option<String>,

    /// Properties as JSON object.
    #[arg(long, value_name = "JSON", conflicts_with_all = ["title", "expiration_date"], help = "Properties as JSON")]
    pub properties: Option<String>,

    /// Associate with objects (format: type:id).
    #[arg(long, value_name = "TYPE:ID", help = "Associate with objects")]
    pub associate: Option<Vec<String>>,
}

/// Arguments for updating a quote.
#[derive(Debug, Args)]
pub struct QuoteUpdateArgs {
    /// The quote ID to update.
    #[arg(help = "Quote ID")]
    pub id: String,

    /// Quote title.
    #[arg(short, long, help = "Quote title")]
    pub title: Option<String>,

    /// Quote status.
    #[arg(long, help = "Quote status")]
    pub status: Option<String>,

    /// Properties to update as JSON.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for deleting a quote.
#[derive(Debug, Args)]
pub struct QuoteDeleteArgs {
    /// The quote ID to delete.
    #[arg(help = "Quote ID")]
    pub id: String,

    /// Skip confirmation prompt.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}
