//! Product-specific commands with rich help text for LLM agents.
//!
//! Products represent items in your product library for quoting and invoicing.

use clap::{Args, Subcommand};

/// Products command group.
///
/// Products are items in your HubSpot product library that can be added
/// to deals, quotes, and invoices as line items.
///
/// DEFAULT PROPERTIES:
///   - name: Product name
///   - description: Product description
///   - price: Unit price
///   - hs_sku: SKU/product code
///
/// COMMON PROPERTIES:
///   - name (required for create)
///   - description
///   - price
///   - hs_sku
///   - hs_cost_of_goods_sold
///   - hs_recurring_billing_period
///   - hs_images
///   - hs_url
///
/// PRICING:
///   Prices are stored as strings in HubSpot. Currency is determined
///   by the deal or account settings.
///
/// EXAMPLES:
///   # List first 10 products
///   hubspot crm products list --limit 10
///
///   # Create a new product
///   hubspot crm products create --name "Widget Pro" --price "99.99" --sku "WGT-PRO-001"
///
///   # Search products by name
///   hubspot crm products search --query "name:Widget"
///
/// REQUIRED SCOPES:
///   - e-commerce (for products)
#[derive(Debug, Args)]
pub struct ProductsCommand {
    #[command(subcommand)]
    pub command: ProductsSubcommand,
}

/// Product subcommands.
#[derive(Debug, Subcommand)]
pub enum ProductsSubcommand {
    /// List products with pagination.
    #[command(alias = "ls")]
    List(ProductListArgs),

    /// Get a single product by ID.
    Get(ProductGetArgs),

    /// Create a new product.
    Create(ProductCreateArgs),

    /// Update an existing product.
    Update(ProductUpdateArgs),

    /// Delete a product.
    #[command(alias = "rm")]
    Delete(ProductDeleteArgs),

    /// Search products with filters.
    Search(ProductSearchArgs),

    /// Batch create multiple products.
    BatchCreate(ProductBatchCreateArgs),

    /// Batch update multiple products.
    BatchUpdate(ProductBatchUpdateArgs),

    /// Batch read multiple products by ID.
    BatchRead(ProductBatchReadArgs),
}

/// Arguments for listing products.
#[derive(Debug, Args)]
pub struct ProductListArgs {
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

    /// Include archived products.
    #[arg(long, help = "Include archived")]
    pub archived: bool,
}

/// Arguments for getting a product.
#[derive(Debug, Args)]
pub struct ProductGetArgs {
    /// The product ID to retrieve.
    #[arg(help = "Product ID")]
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

/// Arguments for creating a product.
#[derive(Debug, Args)]
pub struct ProductCreateArgs {
    /// Product name (required if not using --properties).
    #[arg(
        short,
        long,
        required_unless_present = "properties",
        help = "Product name"
    )]
    pub name: Option<String>,

    /// Product description.
    #[arg(short, long, help = "Description")]
    pub description: Option<String>,

    /// Unit price (as string, e.g., "99.99").
    #[arg(short, long, help = "Price")]
    pub price: Option<String>,

    /// SKU/product code.
    #[arg(long, help = "SKU")]
    pub sku: Option<String>,

    /// Cost of goods sold.
    #[arg(long, help = "Cost of goods sold")]
    pub cost: Option<String>,

    /// Recurring billing period (monthly, quarterly, yearly).
    #[arg(long, help = "Billing period")]
    pub billing_period: Option<String>,

    /// Properties as JSON object.
    #[arg(long, value_name = "JSON", conflicts_with_all = ["name", "description", "price", "sku", "cost", "billing_period"], help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for updating a product.
#[derive(Debug, Args)]
pub struct ProductUpdateArgs {
    /// The product ID to update.
    #[arg(help = "Product ID")]
    pub id: String,

    /// Product name.
    #[arg(short, long, help = "Product name")]
    pub name: Option<String>,

    /// Product description.
    #[arg(short, long, help = "Description")]
    pub description: Option<String>,

    /// Unit price.
    #[arg(short, long, help = "Price")]
    pub price: Option<String>,

    /// SKU/product code.
    #[arg(long, help = "SKU")]
    pub sku: Option<String>,

    /// Properties to update as JSON.
    #[arg(long, value_name = "JSON", help = "Properties as JSON")]
    pub properties: Option<String>,
}

/// Arguments for deleting a product.
#[derive(Debug, Args)]
pub struct ProductDeleteArgs {
    /// The product ID to delete.
    #[arg(help = "Product ID")]
    pub id: String,

    /// Skip confirmation prompt.
    #[arg(long, help = "Skip confirmation")]
    pub yes: bool,
}

/// Arguments for searching products.
#[derive(Debug, Args)]
pub struct ProductSearchArgs {
    /// Search query string.
    #[arg(short, long, help = "Search query")]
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

/// Arguments for batch creating products.
#[derive(Debug, Args)]
pub struct ProductBatchCreateArgs {
    /// Array of products to create as JSON.
    #[arg(long, value_name = "JSON", help = "Products as JSON array")]
    pub inputs: String,
}

/// Arguments for batch updating products.
#[derive(Debug, Args)]
pub struct ProductBatchUpdateArgs {
    /// Array of product updates as JSON.
    #[arg(long, value_name = "JSON", help = "Updates as JSON array")]
    pub inputs: String,
}

/// Arguments for batch reading products.
#[derive(Debug, Args)]
pub struct ProductBatchReadArgs {
    /// Product IDs to retrieve (comma-separated).
    #[arg(long, value_delimiter = ',', help = "Product IDs")]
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
