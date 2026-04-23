//! Private access token authentication.

use async_trait::async_trait;
use secrecy::{ExposeSecret, SecretString};

use crate::config::ProfileSettings;
use crate::error::AuthError;

use super::provider::{AuthProvider, AuthResult};

/// Private access token authentication provider.
pub struct PrivateTokenAuth {
    token: Option<SecretString>,
}

impl PrivateTokenAuth {
    /// Create a new provider from profile settings.
    pub fn from_profile(profile: &ProfileSettings) -> Self {
        let token = profile
            .get_access_token()
            .map(|t| SecretString::new(t.into()));
        Self { token }
    }

    /// Create a new provider from a token string.
    pub fn from_token(token: String) -> Self {
        Self {
            token: Some(SecretString::new(token.into())),
        }
    }

    /// Create an empty provider (no token configured).
    pub fn empty() -> Self {
        Self { token: None }
    }

    /// Check if a token is available.
    pub fn has_token(&self) -> bool {
        self.token.is_some()
    }

    /// Get the masked token for display.
    pub fn masked_token(&self) -> Option<String> {
        self.token.as_ref().map(|t| {
            let secret = t.expose_secret();
            if secret.len() > 8 {
                format!("{}...{}", &secret[..4], &secret[secret.len() - 4..])
            } else {
                "****".to_string()
            }
        })
    }
}

#[async_trait]
impl AuthProvider for PrivateTokenAuth {
    async fn get_token(&self) -> AuthResult<SecretString> {
        self.token.clone().ok_or_else(|| AuthError::NoCredentials {
            suggestion:
                "Set HUBSPOT_ACCESS_TOKEN environment variable or configure a token in your profile"
                    .to_string(),
        })
    }

    fn is_configured(&self) -> bool {
        self.has_token()
    }

    fn auth_method(&self) -> &'static str {
        "private_access_token"
    }
}

/// Validate that a token looks like a HubSpot access token.
pub fn validate_token_format(token: &str) -> bool {
    // HubSpot private access tokens start with "pat-" and are quite long
    // They can also be regular access tokens from OAuth
    !token.is_empty() && token.len() > 10
}

/// Get token from environment, checking multiple variables.
pub fn get_token_from_env() -> Option<String> {
    // Try HUBSPOT_ACCESS_TOKEN first
    if let Ok(token) = std::env::var("HUBSPOT_ACCESS_TOKEN") {
        if !token.is_empty() {
            return Some(token);
        }
    }

    // Try legacy HUBSPOT_API_KEY (deprecated but some users may still use it)
    if let Ok(token) = std::env::var("HUBSPOT_API_KEY") {
        if !token.is_empty() {
            return Some(token);
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_token_format_valid() {
        // Valid tokens should be longer than 10 characters
        assert!(validate_token_format(
            "pat-na1-12345678-1234-1234-1234-123456789012"
        ));
        assert!(validate_token_format("abcdefghijk")); // 11 chars
    }

    #[test]
    fn test_validate_token_format_invalid() {
        assert!(!validate_token_format("")); // empty
        assert!(!validate_token_format("short")); // too short
        assert!(!validate_token_format("1234567890")); // exactly 10, need > 10
    }

    #[test]
    fn test_private_token_auth_from_token() {
        let auth = PrivateTokenAuth::from_token("test-token-12345".to_string());
        assert!(auth.has_token());
        assert!(auth.is_configured());
        assert_eq!(auth.auth_method(), "private_access_token");
    }

    #[test]
    fn test_private_token_auth_empty() {
        let auth = PrivateTokenAuth::empty();
        assert!(!auth.has_token());
        assert!(!auth.is_configured());
    }

    #[test]
    fn test_masked_token_long() {
        let auth = PrivateTokenAuth::from_token("pat-na1-12345678".to_string());
        let masked = auth.masked_token().unwrap();
        assert_eq!(masked, "pat-...5678");
    }

    #[test]
    fn test_masked_token_short() {
        let auth = PrivateTokenAuth::from_token("short".to_string());
        let masked = auth.masked_token().unwrap();
        assert_eq!(masked, "****");
    }

    #[test]
    fn test_masked_token_none() {
        let auth = PrivateTokenAuth::empty();
        assert!(auth.masked_token().is_none());
    }

    #[tokio::test]
    async fn test_get_token_success() {
        let auth = PrivateTokenAuth::from_token("my-secret-token".to_string());
        let token = auth.get_token().await.unwrap();
        assert_eq!(token.expose_secret(), "my-secret-token");
    }

    #[tokio::test]
    async fn test_get_token_no_credentials() {
        let auth = PrivateTokenAuth::empty();
        let result = auth.get_token().await;
        assert!(result.is_err());
    }
}
