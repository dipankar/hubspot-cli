//! Disk-backed caching for HubSpot API responses.
//!
//! Uses cacache for content-addressable storage with TTL support.
//! Cache is isolated per HubSpot account to support multiple credentials
//! on the same machine.

use std::path::PathBuf;
use std::time::SystemTime;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::CacheSettings;
use crate::error::{CacheError, HubspotError, Result};

/// Cache manager for API responses.
///
/// Each cache instance is scoped to a specific HubSpot account, identified
/// by a hash of the access token. This ensures that cached data from one
/// account is never returned for another account.
pub struct CacheManager {
    /// The cache directory for this specific account.
    cache_dir: PathBuf,
    /// The base cache directory (before account scoping).
    base_cache_dir: PathBuf,
    /// Cache settings.
    settings: CacheSettings,
    /// Account identifier (hash of token, truncated).
    account_id: String,
}

/// Cached value with metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedEntry<T> {
    data: T,
    cached_at: u64, // Unix timestamp
    ttl_seconds: u64,
}

impl<T> CachedEntry<T> {
    fn new(data: T, ttl_seconds: u64) -> Self {
        let cached_at = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        Self {
            data,
            cached_at,
            ttl_seconds,
        }
    }

    fn is_expired(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        now > self.cached_at + self.ttl_seconds
    }

    fn ttl_remaining(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let expires_at = self.cached_at + self.ttl_seconds;
        if now < expires_at {
            expires_at - now
        } else {
            0
        }
    }
}

/// Cache key categories with different TTLs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheCategory {
    /// Long-lived metadata (properties, schemas, pipelines).
    Metadata,
    /// Medium-lived object data (contacts, deals).
    Objects,
    /// Short-lived search results.
    Search,
    /// Rate limit information.
    RateLimit,
}

impl CacheManager {
    /// Create a new cache manager scoped to a specific account.
    ///
    /// The `account_identifier` should be either:
    /// - The access token (will be hashed for security)
    /// - A portal ID
    /// - A profile name combined with other identifying info
    ///
    /// If `account_identifier` is None, uses "anonymous" which means
    /// the cache won't be account-isolated (useful for unauthenticated operations).
    pub fn new(settings: CacheSettings, account_identifier: Option<&str>) -> Result<Self> {
        let base_cache_dir = settings
            .directory
            .clone()
            .unwrap_or_else(default_cache_dir);

        // Compute account ID from the identifier
        let account_id = match account_identifier {
            Some(id) => compute_account_id(id),
            None => "anonymous".to_string(),
        };

        // Create account-specific cache subdirectory
        let cache_dir = base_cache_dir.join(&account_id);

        // Create cache directory if it doesn't exist
        if !cache_dir.exists() {
            std::fs::create_dir_all(&cache_dir).map_err(|e| {
                HubspotError::Cache(CacheError::WriteError {
                    message: format!("Failed to create cache directory: {}", e),
                })
            })?;
        }

        Ok(Self {
            cache_dir,
            base_cache_dir,
            settings,
            account_id,
        })
    }

    /// Get the account ID for this cache instance.
    pub fn account_id(&self) -> &str {
        &self.account_id
    }

    /// Get the base cache directory (not account-specific).
    pub fn base_cache_dir(&self) -> &PathBuf {
        &self.base_cache_dir
    }

    /// Check if caching is enabled.
    pub fn is_enabled(&self) -> bool {
        self.settings.enabled
    }

    /// Get a value from the cache.
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<(T, u64)> {
        if !self.settings.enabled {
            return None;
        }

        match cacache::read(&self.cache_dir, key).await {
            Ok(data) => {
                match serde_json::from_slice::<CachedEntry<T>>(&data) {
                    Ok(entry) => {
                        if entry.is_expired() {
                            // Clean up expired entry
                            let _ = cacache::remove(&self.cache_dir, key).await;
                            None
                        } else {
                            let ttl = entry.ttl_remaining();
                            Some((entry.data, ttl))
                        }
                    }
                    Err(_) => None,
                }
            }
            Err(_) => None,
        }
    }

    /// Set a value in the cache.
    pub async fn set<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        category: CacheCategory,
    ) -> Result<()> {
        if !self.settings.enabled {
            return Ok(());
        }

        let ttl = self.ttl_for_category(category);
        let entry = CachedEntry::new(value, ttl);

        let data = serde_json::to_vec(&entry).map_err(|e| {
            HubspotError::Cache(CacheError::SerializationError {
                message: e.to_string(),
            })
        })?;

        cacache::write(&self.cache_dir, key, &data)
            .await
            .map_err(|e| {
                HubspotError::Cache(CacheError::WriteError {
                    message: e.to_string(),
                })
            })?;

        Ok(())
    }

    /// Remove a value from the cache.
    pub async fn remove(&self, key: &str) -> Result<()> {
        cacache::remove(&self.cache_dir, key)
            .await
            .map_err(|e| {
                HubspotError::Cache(CacheError::WriteError {
                    message: e.to_string(),
                })
            })?;
        Ok(())
    }

    /// Clear all cached data.
    pub async fn clear(&self) -> Result<()> {
        cacache::clear(&self.cache_dir).await.map_err(|e| {
            HubspotError::Cache(CacheError::WriteError {
                message: e.to_string(),
            })
        })?;
        Ok(())
    }

    /// Clear cached data for a specific category.
    pub async fn clear_category(&self, category: CacheCategory) -> Result<()> {
        let prefix = category_prefix(category);
        // Note: cacache doesn't support prefix deletion directly,
        // so we'd need to iterate. For now, this clears everything.
        // A production implementation would track keys by category.
        self.clear().await
    }

    /// Get the TTL in seconds for a cache category.
    fn ttl_for_category(&self, category: CacheCategory) -> u64 {
        match category {
            CacheCategory::Metadata => self.settings.metadata_ttl_seconds,
            CacheCategory::Objects => self.settings.objects_ttl_seconds,
            CacheCategory::Search => self.settings.search_ttl_seconds,
            CacheCategory::RateLimit => self.settings.rate_limit_ttl_seconds,
        }
    }

    /// Generate a cache key for a resource.
    pub fn key(category: CacheCategory, parts: &[&str]) -> String {
        let prefix = category_prefix(category);
        let key_parts: Vec<&str> = std::iter::once(prefix)
            .chain(parts.iter().copied())
            .collect();
        key_parts.join(":")
    }
}

/// Get the prefix for a cache category.
fn category_prefix(category: CacheCategory) -> &'static str {
    match category {
        CacheCategory::Metadata => "meta",
        CacheCategory::Objects => "obj",
        CacheCategory::Search => "search",
        CacheCategory::RateLimit => "rate",
    }
}

/// Get the default cache directory.
fn default_cache_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "hubspot", "hubspot-cli")
        .map(|dirs| dirs.cache_dir().to_path_buf())
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".cache")
                .join("hubspot-cli")
        })
}

/// Compute a stable, unique account ID from an identifier (typically an access token).
///
/// Uses SHA256 hash truncated to 16 characters for:
/// - Security: The actual token is not stored or recoverable
/// - Uniqueness: Collision probability is extremely low
/// - Stability: Same token always produces same ID
/// - Filesystem safety: Only uses hex characters
fn compute_account_id(identifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(identifier.as_bytes());
    let result = hasher.finalize();
    // Take first 8 bytes (16 hex chars) - plenty for uniqueness
    hex::encode(&result[..8])
}

/// Clear all cached data for all accounts.
pub fn clear_all_accounts(settings: &CacheSettings) -> Result<()> {
    let base_dir = settings
        .directory
        .clone()
        .unwrap_or_else(default_cache_dir);

    if base_dir.exists() {
        std::fs::remove_dir_all(&base_dir).map_err(|e| {
            HubspotError::Cache(CacheError::WriteError {
                message: format!("Failed to clear cache directory: {}", e),
            })
        })?;
    }

    Ok(())
}

/// List all account IDs that have cached data.
pub fn list_cached_accounts(settings: &CacheSettings) -> Result<Vec<String>> {
    let base_dir = settings
        .directory
        .clone()
        .unwrap_or_else(default_cache_dir);

    if !base_dir.exists() {
        return Ok(Vec::new());
    }

    let mut accounts = Vec::new();
    let entries = std::fs::read_dir(&base_dir).map_err(|e| {
        HubspotError::Cache(CacheError::ReadError {
            message: format!("Failed to read cache directory: {}", e),
        })
    })?;

    for entry in entries.flatten() {
        if entry.path().is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                accounts.push(name.to_string());
            }
        }
    }

    Ok(accounts)
}
