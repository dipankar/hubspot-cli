//! Authentication module for HubSpot API.
//!
//! Handles private access token authentication.

mod provider;
mod token;

pub use provider::*;
pub use token::*;
