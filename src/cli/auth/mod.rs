//! Authentication commands.
//!
//! Commands for managing HubSpot authentication credentials.

use clap::{Args, Subcommand};

/// Authentication command group.
#[derive(Debug, Args)]
pub struct AuthCommand {
    #[command(subcommand)]
    pub command: AuthSubcommand,
}

/// Authentication subcommands.
#[derive(Debug, Subcommand)]
pub enum AuthSubcommand {
    /// Check authentication status.
    ///
    /// Verifies the current access token is valid and shows account info.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "authenticated": true,
    ///       "portal_id": "123456",
    ///       "portal_name": "My Company",
    ///       "scopes": ["crm.objects.contacts.read", ...],
    ///       "token_valid": true
    ///     }
    ///   }
    ///
    /// EXAMPLE:
    ///   hubspot auth status
    Status,

    /// Manage access token.
    ///
    /// Set or view the private access token used for authentication.
    ///
    /// EXAMPLES:
    ///   Show current token:  hubspot auth token --show
    ///   Set new token:       hubspot auth token --set pat-xxx
    Token(TokenArgs),

    /// Clear stored credentials.
    ///
    /// Removes the stored access token from configuration.
    ///
    /// EXAMPLE:
    ///   hubspot auth logout
    Logout,
}

/// Arguments for the token command.
#[derive(Debug, Args)]
pub struct TokenArgs {
    /// Show the current access token (masked).
    #[arg(long, help = "Show current token (masked)")]
    pub show: bool,

    /// Set a new access token.
    ///
    /// The token should be a HubSpot private access token.
    /// Generate one at: https://app.hubspot.com/private-apps/
    #[arg(long, value_name = "TOKEN", help = "Set new access token")]
    pub set: Option<String>,
}
