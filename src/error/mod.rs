//! Error handling module for the HubSpot CLI.
//!
//! This module provides LLM-agent friendly error types with:
//! - Structured JSON output
//! - Machine-readable error codes
//! - Actionable suggestions
//! - Proper exit codes

mod types;

pub use types::*;

/// Result type alias for HubSpot CLI operations.
pub type Result<T> = std::result::Result<T, HubspotError>;
