//! Authentication provider trait.

use async_trait::async_trait;
use secrecy::SecretString;

use crate::error::AuthError;

/// Result type for auth operations.
pub type AuthResult<T> = std::result::Result<T, AuthError>;

/// Trait for authentication providers.
#[async_trait]
pub trait AuthProvider: Send + Sync {
    /// Get the current access token.
    async fn get_token(&self) -> AuthResult<SecretString>;

    /// Check if the provider has valid credentials.
    fn is_configured(&self) -> bool;

    /// Get a description of the auth method for display.
    fn auth_method(&self) -> &'static str;
}
