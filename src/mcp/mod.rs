//! Model Context Protocol (MCP) server implementation.
//!
//! Exposes the CLI's CRM surface as MCP tools over a newline-delimited
//! JSON-RPC 2.0 stream on stdio. The server reuses the existing CLI by
//! re-executing `hubspot` with a tool-specific argv vector; every tool's
//! output is the same `{success, data, ...}` envelope the CLI already emits,
//! wrapped in an MCP `text` content block.

pub mod install;
pub mod server;
pub mod tools;

pub use install::install_client_config;
pub use server::serve_stdio;
