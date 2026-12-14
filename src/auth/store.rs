//! Writing credentials to the config file.
//!
//! Edits are made with `toml_edit` so comments and layout in the user's
//! file survive. Files are written atomically with mode 0600 (and the
//! directory with 0700) on Unix.

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::error::{ConfigError, HubspotError, Result};

/// Write `contents` to `path` readable only by the owner, atomically.
pub fn write_private_file(path: &Path, contents: &str) -> Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        if !dir.exists() {
            fs::create_dir_all(dir)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
            }
        }
    }

    let tmp = path.with_extension("toml.tmp");
    {
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Permission bits that let group or others read the file, if any.
#[cfg(unix)]
pub fn loose_permissions(path: &Path) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::metadata(path).ok()?.permissions().mode() & 0o777;
    (mode & 0o077 != 0).then_some(mode)
}

/// Permission bits that let group or others read the file, if any.
#[cfg(not(unix))]
pub fn loose_permissions(_path: &Path) -> Option<u32> {
    None
}

fn load_document(path: &Path) -> Result<toml_edit::DocumentMut> {
    let text = if path.exists() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };
    text.parse::<toml_edit::DocumentMut>().map_err(|e| {
        HubspotError::Config(ConfigError::ParseError {
            message: format!("Failed to parse {}: {}", path.display(), e),
        })
    })
}

/// Store `token` as `profiles.<profile>.access_token` in the config file.
pub fn set_profile_token(path: &Path, profile: &str, token: &str) -> Result<()> {
    let mut doc = load_document(path)?;
    if !doc.contains_key("profiles") {
        let mut t = toml_edit::Table::new();
        t.set_implicit(true);
        doc.insert("profiles", toml_edit::Item::Table(t));
    }
    let profiles = doc["profiles"].as_table_mut().ok_or_else(|| {
        HubspotError::Config(ConfigError::Invalid {
            message: "`profiles` in the config file is not a table".to_string(),
            suggestion: "Fix the [profiles] section of the config file".to_string(),
        })
    })?;
    if !profiles.contains_key(profile) {
        profiles.insert(profile, toml_edit::Item::Table(toml_edit::Table::new()));
    }
    let entry = profiles[profile].as_table_like_mut().ok_or_else(|| {
        HubspotError::Config(ConfigError::Invalid {
            message: format!("profiles.{} in the config file is not a table", profile),
            suggestion: "Fix the profile section of the config file".to_string(),
        })
    })?;
    entry.insert("access_token", toml_edit::value(token));
    write_private_file(path, &doc.to_string())
}

/// Remove `profiles.<profile>.access_token`. Returns whether one was removed.
pub fn remove_profile_token(path: &Path, profile: &str) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    let mut doc = load_document(path)?;
    let removed = doc
        .get_mut("profiles")
        .and_then(|p| p.get_mut(profile))
        .and_then(|p| p.as_table_like_mut())
        .map(|t| t.remove("access_token").is_some())
        .unwrap_or(false);
    if removed {
        write_private_file(path, &doc.to_string())?;
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_and_remove_token_preserves_comments_and_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cfg").join("config.toml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "# my comment\ndefault_profile = \"default\"\n\n[profiles.default]\nportal_id = \"1\"\n",
        )
        .unwrap();

        set_profile_token(&path, "default", "pat-na1-abc").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("# my comment"));
        assert!(text.contains("access_token = \"pat-na1-abc\""));
        assert!(text.contains("portal_id = \"1\""));
        assert_eq!(loose_permissions(&path), None);

        set_profile_token(&path, "sandbox", "pat-eu1-xyz").unwrap();
        let parsed: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            parsed["profiles"]["sandbox"]["access_token"].as_str(),
            Some("pat-eu1-xyz")
        );

        assert!(remove_profile_token(&path, "default").unwrap());
        assert!(!remove_profile_token(&path, "default").unwrap());
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains("pat-na1-abc"));
        assert!(text.contains("pat-eu1-xyz"));
    }

    #[cfg(unix)]
    #[test]
    fn detects_loose_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        fs::write(&path, "").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(loose_permissions(&path), Some(0o644));
    }
}
