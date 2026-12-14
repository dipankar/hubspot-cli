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
        Self {
            token: profile.get_access_token(),
        }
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
        self.token.as_ref().map(|t| mask_token(t.expose_secret()))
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
/// Mask a token for display. Only the non-secret `pat-<region>-` prefix of a
/// private app token is kept; nothing from the secret part is shown.
pub fn mask_token(token: &str) -> String {
    let mut parts = token.splitn(3, '-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("pat"), Some(region), Some(_))
            if !region.is_empty()
                && region.len() <= 4
                && region.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            format!("pat-{}-****", region)
        }
        _ => "****".to_string(),
    }
}

pub fn validate_token_format(token: &str) -> bool {
    if token.is_empty() || token.len() <= 10 {
        return false;
    }
    // Reject obviously invalid patterns (whitespace, newlines, common delimiters).
    if token
        .chars()
        .any(|c| c.is_whitespace() || c == '\n' || c == '\r')
    {
        return false;
    }
    // HubSpot private app tokens start with "pat-" and include a region prefix.
    if token.starts_with("pat-") {
        return token.len() >= 20;
    }
    // OAuth access tokens are long alphanumeric strings.
    token.len() >= 20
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
        assert!(validate_token_format(
            "pat-na1-12345678-1234-1234-1234-123456789012"
        ));
        assert!(validate_token_format("pat-eu1-EXAMPLEEXAMPLEEXAMPLE"));
        // OAuth-style token
        assert!(validate_token_format(
            "COabCDEFGHIjKLMNOpQrStuVwXyZaBcdEfGhIjKlMnOpQrStUvWxYzAbCdEfGhIjKlMnOpQrStUvWxYzA"
        ));
    }

    #[test]
    fn test_validate_token_format_invalid() {
        assert!(!validate_token_format("")); // empty
        assert!(!validate_token_format("short")); // too short
        assert!(!validate_token_format("1234567890")); // exactly 10
        assert!(!validate_token_format("abcdefghijk")); // 11 chars but not pat- prefix
        assert!(!validate_token_format("pat-short")); // pat- prefix but too short
        assert!(!validate_token_format("pat-na1-with space")); // contains whitespace
        assert!(!validate_token_format("pat-na1-with\nnewline")); // contains newline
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
        assert_eq!(masked, "pat-na1-****");
        assert!(!masked.contains("5678"));
        assert_eq!(mask_token("COabcdefghijklmnopqrstuvwxyz"), "****");
        assert_eq!(mask_token("pat-na1"), "****");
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
