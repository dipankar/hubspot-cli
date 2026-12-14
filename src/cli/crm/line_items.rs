//! Line item-specific commands with rich help text for LLM agents.
//!
//! Line items represent individual products/services on deals, quotes, or invoices.

use clap::{Args, Subcommand};

/// Line Items command group.
///
/// Line items represent individual products or services attached to deals,
/// quotes, or invoices. They can reference products from your product library
/// or be created as custom line items.
///
/// DEFAULT PROPERTIES:
///   - name: Line item name
///   - quantity: Number of units
///   - price: Unit price
///   - amount: Total amount (quantity * price)
///
/// COMMON PROPERTIES:
///   - name
///   - quantity
///   - price
///   - amount
///   - hs_product_id: Reference to product library
///   - description
///   - hs_discount_percentage
///   - hs_recurring_billing_period
///   - hs_term_in_months
///
/// ASSOCIATIONS:
///   Line items must be associated with a deal, quote, or invoice.
///   Use --associate to create the association during creation.
///
/// EXAMPLES:
///   # List line items
///   hubspot crm line-items list --limit 10
///
///   # Create line item from product
///   hubspot crm line-items create --product-id 12345 --quantity 5 --associate deals:67890
///
///   # Create custom line item
///   hubspot crm line-items create --name "Consulting" --price "150" --quantity 10
///
/// REQUIRED SCOPES:
///   - e-commerce
#[derive(Debug, Args)]
pub struct LineItemsCommand {
    #[command(subcommand)]
    pub command: LineItemsSubcommand,
}

/// Line item subcommands.
#[derive(Debug, Subcommand)]
pub enum LineItemsSubcommand {
    /// List line items with pagination.
    #[command(alias = "ls")]
    List(LineItemListArgs),

    /// Get a single line item by ID.
    Get(LineItemGetArgs),

    /// Create a new line item.
    Create(LineItemCreateArgs),

    /// Update an existing line item.
    Update(LineItemUpdateArgs),

    /// Delete a line item.
    #[command(alias = "rm")]
    Delete(LineItemDeleteArgs),

    /// Batch create multiple line items.
    BatchCreate(LineItemBatchCreateArgs),

    /// Batch update multiple line items.
    BatchUpdate(LineItemBatchUpdateArgs),

    /// Batch read multiple line items by ID.
    BatchRead(LineItemBatchReadArgs),
}

/// Arguments for listing line items.
#[derive(Debug, Args)]
pub struct LineItemListArgs {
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

    /// Include archived line items.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a line item.
#[derive(Debug, Args)]
pub struct LineItemGetArgs {
    /// The line item ID to retrieve.
    #[arg(help = "Line item ID")]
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

/// Arguments for creating a line item.
#[derive(Debug, Args)]
pub struct LineItemCreateArgs {
    /// Line item name (required if not using --product-id or --properties).
    #[arg(short, long, help = "Line item name")]
    pub name: Option<String>,

    /// Reference to product from product library.
    #[arg(long, help = "Product ID from library")]
    pub product_id: Option<String>,

    /// Quantity of units.
    #[arg(short, long, default_value = "1", help = "Quantity")]
    pub quantity: String,

    /// Unit price.
    #[arg(short, long, help = "Price per unit")]
    pub price: Option<String>,

    /// Description.
    #[arg(short, long, help = "Description")]
    pub description: Option<String>,

    /// Discount percentage (0-100).
    #[arg(long, help = "Discount percentage")]
    pub discount: Option<String>,

    /// Properties as JSON object.
    #[arg(long, value_name = "JSON", conflicts_with_all = ["name", "product_id", "quantity", "price", "description", "discount"], help = "Properties as JSON")]
    pub properties: Option<String>,

    /// Associate with objects (format: type:id). Required for line items.
    #[arg(
        long,
        value_name = "TYPE:ID",
        help = "Associate with deal/quote (required)"
    )]
    pub associate: Option<Vec<String>>,
}

/// Arguments for updating a line item.
#[derive(Debug, Args)]
pub struct LineItemUpdateArgs {
    /// The line item ID to update.
    #[arg(help = "Line item ID")]
    pub id: String,

    /// Line item name.
    #[arg(short, long, help = "Line item name")]
    pub name: Option<String>,

    /// Quantity of units.
    #[arg(short, long, help = "Quantity")]
    pub quantity: Option<String>,

    /// Unit price.
    #[arg(short, long, help = "Price per unit")]
    pub price: Option<String>,

    /// Discount percentage.
    #[arg(long, help = "Discount percentage")]
    pub discount: Option<String>,

    /// Properties to update as JSON.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for deleting a line item.
#[derive(Debug, Args)]
pub struct LineItemDeleteArgs {
    /// The line item ID to delete.
    #[arg(help = "Line item ID")]
    pub id: String,

    /// Skip confirmation prompt.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for batch creating line items.
#[derive(Debug, Args)]
pub struct LineItemBatchCreateArgs {
    /// Array of line items to create as JSON.
    #[arg(long, value_name = "JSON", help = "Line items as JSON array")]
    pub inputs: String,
}

/// Arguments for batch updating line items.
#[derive(Debug, Args)]
pub struct LineItemBatchUpdateArgs {
    /// Array of line item updates as JSON.
    #[arg(long, value_name = "JSON", help = "Updates as JSON array")]
    pub inputs: String,
}

/// Arguments for batch reading line items.
#[derive(Debug, Args)]
pub struct LineItemBatchReadArgs {
    /// Line item IDs to retrieve (comma-separated).
    #[arg(long, value_delimiter = ',', help = "Line item IDs")]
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
