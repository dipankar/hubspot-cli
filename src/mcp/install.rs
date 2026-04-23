//! Register the MCP server in a client's configuration file.

use std::path::PathBuf;

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::cli::mcp::{McpClient, McpInstallArgs};
use crate::error::{HubspotError, Result};

/// What the install did (printed back to the user as JSON).
#[derive(Debug, Serialize)]
pub struct InstallOutcome {
    pub client: &'static str,
    pub config_path: String,
    pub status: &'static str,
    pub entry: Value,
}

/// Patch the selected client's MCP config to include a `hubspot` entry.
///
/// `dry_run` comes from the global `--dry-run` flag.
pub fn install_client_config(args: &McpInstallArgs, dry_run: bool) -> Result<InstallOutcome> {
    let path = resolve_config_path(args)?;
    let exe = std::env::current_exe()
        .map_err(HubspotError::Io)?
        .display()
        .to_string();

    let entry = json!({
        "command": exe,
        "args": ["mcp", "serve"]
    });

    // Load existing config (or start a fresh object).
    let mut root: Value = if path.exists() {
        let raw = std::fs::read_to_string(&path).map_err(HubspotError::Io)?;
        if raw.trim().is_empty() {
            json!({})
        } else {
            serde_json::from_str(&raw).map_err(|e| {
                HubspotError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("config file is not valid JSON: {}", e),
                ))
            })?
        }
    } else {
        json!({})
    };

    let servers = root
        .as_object_mut()
        .ok_or_else(|| {
            HubspotError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "config root must be a JSON object",
            ))
        })?
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));

    let servers = servers.as_object_mut().ok_or_else(|| {
        HubspotError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "`mcpServers` must be a JSON object",
        ))
    })?;

    let already = servers.contains_key("hubspot");
    let status: &'static str = if already && !args.force {
        if dry_run {
            "would-skip-exists"
        } else {
            "skipped-exists"
        }
    } else if dry_run {
        if already {
            "would-overwrite"
        } else {
            "would-write"
        }
    } else {
        servers.insert("hubspot".into(), entry.clone());
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(HubspotError::Io)?;
        }
        let serialised = serde_json::to_string_pretty(&root).map_err(|e| {
            HubspotError::Io(std::io::Error::other(format!("serialisation error: {}", e)))
        })?;
        std::fs::write(&path, serialised).map_err(HubspotError::Io)?;
        if already {
            "overwritten"
        } else {
            "written"
        }
    };

    Ok(InstallOutcome {
        client: match args.client {
            McpClient::ClaudeDesktop => "claude-desktop",
            McpClient::ClaudeCode => "claude-code",
        },
        config_path: path.display().to_string(),
        status,
        entry,
    })
}

/// Resolve the config file path for the target client.
///
/// Supports macOS / Linux / Windows conventions for Claude Desktop, and
/// user-level `~/.claude.json` or project-level `./.mcp.json` for Claude Code.
fn resolve_config_path(args: &McpInstallArgs) -> Result<PathBuf> {
    match args.client {
        McpClient::ClaudeDesktop => claude_desktop_config_path(),
        McpClient::ClaudeCode => {
            if args.project {
                let cwd = std::env::current_dir().map_err(HubspotError::Io)?;
                Ok(cwd.join(".mcp.json"))
            } else {
                let home = home_dir()?;
                Ok(home.join(".claude.json"))
            }
        }
    }
}

fn claude_desktop_config_path() -> Result<PathBuf> {
    let home = home_dir()?;

    #[cfg(target_os = "macos")]
    {
        Ok(home
            .join("Library")
            .join("Application Support")
            .join("Claude")
            .join("claude_desktop_config.json"))
    }

    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"));
        Ok(appdata.join("Claude").join("claude_desktop_config.json"))
    }

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        // Linux / BSD — follow XDG config convention.
        let xdg = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        Ok(xdg.join("Claude").join("claude_desktop_config.json"))
    }
}

fn home_dir() -> Result<PathBuf> {
    dirs::home_dir().ok_or_else(|| {
        HubspotError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "could not resolve home directory",
        ))
    })
}
