//! Claude Code skill installation.
//!
//! Resolves a target directory and writes one `hubspot-<object>/SKILL.md`
//! per selected skill. All skill content is baked into the binary via
//! `include_str!`, so installation works offline and is deterministic.

pub mod installer;

pub use installer::install;
