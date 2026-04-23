//! End-to-end tests for `hubspot skill-install`.

use assert_cmd::Command;
use serde_json::Value;
use std::fs;
use tempfile::tempdir;

const EXPECTED_SKILLS: &[&str] = &[
    "hubspot-contacts",
    "hubspot-companies",
    "hubspot-deals",
    "hubspot-tickets",
    "hubspot-products",
    "hubspot-quotes",
    "hubspot-line-items",
    "hubspot-custom-objects",
];

#[test]
fn dry_run_lists_every_skill() {
    let dir = tempdir().unwrap();
    let out = Command::cargo_bin("hubspot")
        .unwrap()
        .args([
            "skill-install",
            "--dry-run",
            "--dir",
            dir.path().to_str().unwrap(),
            "--output",
            "json",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let v: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["success"], true);
    assert_eq!(v["data"]["dry_run"], true);
    assert_eq!(v["data"]["scope"], "custom");

    let actions = v["data"]["actions"].as_array().unwrap();
    assert_eq!(actions.len(), EXPECTED_SKILLS.len());
    for (action, expected) in actions.iter().zip(EXPECTED_SKILLS) {
        assert_eq!(action["skill"], *expected);
        assert_eq!(action["status"], "would-write");
    }

    // Dry run must not touch disk.
    assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
}

#[test]
fn real_install_writes_files_with_frontmatter() {
    let dir = tempdir().unwrap();
    Command::cargo_bin("hubspot")
        .unwrap()
        .args([
            "skill-install",
            "--dir",
            dir.path().to_str().unwrap(),
            "--output",
            "json",
        ])
        .assert()
        .success();

    for skill in EXPECTED_SKILLS {
        let path = dir.path().join(skill).join("SKILL.md");
        assert!(path.exists(), "missing: {}", path.display());
        let body = fs::read_to_string(&path).unwrap();
        assert!(
            body.starts_with("---\n"),
            "{}: missing YAML frontmatter",
            skill
        );
        assert!(body.contains("name:"), "{}: no name field", skill);
        assert!(
            body.contains("description:"),
            "{}: no description field",
            skill
        );
    }
}

#[test]
fn existing_file_is_preserved_without_force() {
    let dir = tempdir().unwrap();
    let target = dir.path();

    // First install.
    Command::cargo_bin("hubspot")
        .unwrap()
        .args(["skill-install", "--dir", target.to_str().unwrap()])
        .assert()
        .success();

    // Sentinel: tamper with the contacts file.
    let path = target.join("hubspot-contacts").join("SKILL.md");
    fs::write(&path, "LOCAL EDIT").unwrap();

    // Second install (no --force) — sentinel must survive.
    let out = Command::cargo_bin("hubspot")
        .unwrap()
        .args([
            "skill-install",
            "--dir",
            target.to_str().unwrap(),
            "--output",
            "json",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let v: Value = serde_json::from_slice(&out).unwrap();
    let actions = v["data"]["actions"].as_array().unwrap();
    let contacts = actions
        .iter()
        .find(|a| a["skill"] == "hubspot-contacts")
        .unwrap();
    assert_eq!(contacts["status"], "skipped-exists");
    assert_eq!(fs::read_to_string(&path).unwrap(), "LOCAL EDIT");
}

#[test]
fn force_overwrites_existing_files() {
    let dir = tempdir().unwrap();
    let target = dir.path();

    Command::cargo_bin("hubspot")
        .unwrap()
        .args(["skill-install", "--dir", target.to_str().unwrap()])
        .assert()
        .success();

    let path = target.join("hubspot-contacts").join("SKILL.md");
    fs::write(&path, "LOCAL EDIT").unwrap();

    Command::cargo_bin("hubspot")
        .unwrap()
        .args([
            "skill-install",
            "--dir",
            target.to_str().unwrap(),
            "--force",
        ])
        .assert()
        .success();

    let body = fs::read_to_string(&path).unwrap();
    assert_ne!(body, "LOCAL EDIT");
    assert!(body.starts_with("---\n"));
}

#[test]
fn only_flag_scopes_the_install() {
    let dir = tempdir().unwrap();
    let out = Command::cargo_bin("hubspot")
        .unwrap()
        .args([
            "skill-install",
            "--dir",
            dir.path().to_str().unwrap(),
            "--only",
            "contacts,deals",
            "--output",
            "json",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let v: Value = serde_json::from_slice(&out).unwrap();
    let actions = v["data"]["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0]["skill"], "hubspot-contacts");
    assert_eq!(actions[1]["skill"], "hubspot-deals");

    assert!(dir.path().join("hubspot-contacts").exists());
    assert!(!dir
        .path()
        .join("hubspot-deals/../hubspot-companies")
        .exists());
    assert!(!dir.path().join("hubspot-tickets").exists());
}
