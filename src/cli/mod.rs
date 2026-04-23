//! CLI module containing all command definitions.
//!
//! This module defines the complete command hierarchy for the HubSpot CLI.
//! The structure follows the pattern: `hubspot <domain> <object> <action>`

pub mod app;
pub mod auth;
pub mod config_cmd;
pub mod crm;
pub mod discover;
pub mod global;
pub mod mcp;
pub mod skill;

pub use app::{Cli, Command};
pub use global::{GlobalOptions, OutputFormat};
