//! Output formatting module.
//!
//! Handles formatting CLI output in different formats:
//! - JSON (default, compact)
//! - JSON-pretty (formatted for humans)
//! - Table (human-readable tables)
//! - CSV (for spreadsheets)

mod formatter;

pub use formatter::*;
