//! Core logic for `hubspot skill-install`.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::cli::skill::{SkillInstallCommand, SkillName};
use crate::error::{HubspotError, Result};

/// Resolved installation target (where skills will be written).
#[derive(Debug, Clone)]
pub struct InstallTarget {
    pub root: PathBuf,
    pub scope: Scope,
}

/// How the target was chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scope {
    User,
    Project,
    Custom,
}

/// Per-skill install result.
#[derive(Debug, Clone, Serialize)]
pub struct SkillAction {
    pub skill: &'static str,
    pub path: String,
    /// One of: `written`, `skipped-exists`, `would-write`, `would-overwrite`.
    pub status: &'static str,
}

/// Full report returned to the caller (formatter serialises this).
#[derive(Debug, Clone, Serialize)]
pub struct InstallReport {
    pub target: String,
    pub scope: Scope,
    pub dry_run: bool,
    pub actions: Vec<SkillAction>,
}

/// Resolve the install target from CLI flags.
fn resolve_target(cmd: &SkillInstallCommand) -> Result<InstallTarget> {
    if let Some(dir) = &cmd.dir {
        return Ok(InstallTarget {
            root: PathBuf::from(dir),
            scope: Scope::Custom,
        });
    }

    if cmd.project {
        let cwd = std::env::current_dir().map_err(HubspotError::Io)?;
        return Ok(InstallTarget {
            root: cwd.join(".claude").join("skills"),
            scope: Scope::Project,
        });
    }

    // Default (or explicit --user): ~/.claude/skills.
    let home = dirs::home_dir().ok_or_else(|| {
        HubspotError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "could not resolve home directory; pass --dir to specify a path",
        ))
    })?;
    Ok(InstallTarget {
        root: home.join(".claude").join("skills"),
        scope: Scope::User,
    })
}

/// Install the selected skills and return a structured report.
///
/// `dry_run` (taken from the global flag) suppresses any filesystem writes.
pub fn install(cmd: &SkillInstallCommand, dry_run: bool) -> Result<InstallReport> {
    let target = resolve_target(cmd)?;

    let selected: Vec<SkillName> = cmd.only.clone().unwrap_or_else(|| SkillName::ALL.to_vec());

    if !dry_run {
        std::fs::create_dir_all(&target.root).map_err(HubspotError::Io)?;
    }

    let mut actions = Vec::with_capacity(selected.len());
    for skill in &selected {
        let dir = target.root.join(skill.dir_name());
        let file = dir.join("SKILL.md");
        let exists = file.exists();

        let status = if dry_run {
            if exists && !cmd.force {
                "would-skip"
            } else if exists {
                "would-overwrite"
            } else {
                "would-write"
            }
        } else if exists && !cmd.force {
            "skipped-exists"
        } else {
            write_skill(&dir, &file, skill.body())?;
            if exists {
                "overwritten"
            } else {
                "written"
            }
        };

        actions.push(SkillAction {
            skill: skill.dir_name(),
            path: file.display().to_string(),
            status,
        });
    }

    Ok(InstallReport {
        target: target.root.display().to_string(),
        scope: target.scope,
        dry_run,
        actions,
    })
}

fn write_skill(dir: &Path, file: &Path, body: &str) -> Result<()> {
    std::fs::create_dir_all(dir).map_err(HubspotError::Io)?;
    std::fs::write(file, body).map_err(HubspotError::Io)?;
    Ok(())
}
