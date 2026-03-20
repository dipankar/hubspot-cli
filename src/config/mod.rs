//! Configuration module for the HubSpot CLI.
//!
//! Handles loading and managing configuration from multiple sources:
//! - Environment variables (HUBSPOT_*)
//! - Configuration files (~/.config/hubspot-cli/config.toml)
//! - Command-line arguments (handled by clap)

mod loader;
mod settings;

pub use loader::{init_config, load_config};
pub use settings::*;
