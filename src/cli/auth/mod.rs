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
    /// Reports where the token comes from (environment or config file) and,
    /// unless --offline is given, verifies it with HubSpot by fetching the
    /// account details (GET /account-info/v3/details).
    ///
    /// Exit codes: 0 when the token works or no token is configured
    /// (see "authenticated"), 3 when HubSpot rejects the token.
    ///
    /// OUTPUT:
    ///   {
    ///     "success": true,
    ///     "data": {
    ///       "authenticated": true,
    ///       "token_configured": true,
    ///       "token_source": "env:HUBSPOT_ACCESS_TOKEN",
    ///       "profile": "default",
    ///       "verified": true,
    ///       "account": {"portalId": 123456, "accountType": "STANDARD", ...}
    ///     }
    ///   }
    ///
    /// EXAMPLES:
    ///   hubspot auth status
    ///   hubspot auth status --offline
    Status(AuthStatusArgs),

    /// Manage access token.
    ///
    /// Show the masked token, or store a new private app token in the
    /// config file (written with 0600 permissions). The HUBSPOT_ACCESS_TOKEN
    /// environment variable, when set, takes precedence over the stored
    /// token for the default profile.
    ///
    /// EXAMPLES:
    ///   Show current token:   hubspot auth token --show
    ///   Store from stdin:     printf %s "$TOKEN" | hubspot auth token --set -
    ///   Store inline:         hubspot auth token --set pat-na1-...
    Token(TokenArgs),

    /// Remove the stored token from the config file.
    ///
    /// Only removes a token saved with `auth token --set` (or written into
    /// the config by hand). Environment variables are not affected.
    ///
    /// EXAMPLE:
    ///   hubspot auth logout
    Logout,
}

/// Arguments for `auth status`.
#[derive(Debug, Args, Default)]
pub struct AuthStatusArgs {
    /// Skip the API call; only report whether a token is configured.
    #[arg(long, help = "Do not contact HubSpot")]
    pub offline: bool,
}

/// Arguments for the token command.
#[derive(Debug, Args)]
pub struct TokenArgs {
    /// Show the current access token (masked).
    #[arg(long, help = "Show current token (masked)")]
    pub show: bool,

    /// Store a new access token in the config file for the active profile.
    ///
    /// Pass `-` to read the token from stdin, which keeps it out of shell
    /// history and process listings.
    /// Generate one at: https://app.hubspot.com/private-apps/
    #[arg(
        long,
        value_name = "TOKEN|-",
        help = "Store access token (- reads stdin)"
    )]
    pub set: Option<String>,
}
