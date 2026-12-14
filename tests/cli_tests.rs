//! CLI integration tests for hubspot-cli.
//!
//! These tests verify the CLI interface works correctly by running
//! the binary and checking outputs.

use assert_cmd::Command;
use predicates::prelude::*;

/// Get a command to run the hubspot binary.
fn hubspot() -> Command {
    let mut cmd = assert_cmd::cargo_bin_cmd!("hubspot");
    // Never read the developer's real config or reach the real API.
    cmd.env("HUBSPOT_CONFIG_FILE", "/nonexistent/hubspot-cli-test.toml")
        .env("HUBSPOT_API_BASE_URL", "http://127.0.0.1:9")
        .env_remove("HUBSPOT_PROFILE");
    cmd
}

#[test]
fn test_version_flag() {
    hubspot()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("hubspot"));
}

#[test]
fn test_help_flag() {
    hubspot()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("HubSpot"))
        .stdout(predicate::str::contains("Usage"))
        .stdout(predicate::str::contains("Commands"));
}

#[test]
fn test_crm_help() {
    hubspot()
        .args(["crm", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("contacts"))
        .stdout(predicate::str::contains("companies"))
        .stdout(predicate::str::contains("deals"));
}

#[test]
fn test_crm_contacts_help() {
    hubspot()
        .args(["crm", "contacts", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("get"))
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("update"))
        .stdout(predicate::str::contains("delete"));
}

#[test]
fn test_crm_companies_help() {
    hubspot()
        .args(["crm", "companies", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("update"))
        .stdout(predicate::str::contains("delete"));
}

#[test]
fn test_crm_deals_help() {
    hubspot()
        .args(["crm", "deals", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("--dealname"))
        .stdout(predicate::str::contains("--amount"));
}

#[test]
fn test_crm_tickets_help() {
    hubspot()
        .args(["crm", "tickets", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("update"))
        .stdout(predicate::str::contains("delete"));
}

#[test]
fn test_crm_products_help() {
    hubspot()
        .args(["crm", "products", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("update"))
        .stdout(predicate::str::contains("delete"));
}

#[test]
fn test_discover_help() {
    hubspot()
        .args(["discover", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("objects"))
        .stdout(predicate::str::contains("properties"))
        .stdout(predicate::str::contains("rate-limits"));
}

#[test]
fn test_auth_help() {
    hubspot()
        .args(["auth", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("status"));
}

#[test]
fn test_config_help() {
    hubspot()
        .args(["config", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("show"))
        .stdout(predicate::str::contains("init"));
}

#[test]
fn test_invalid_subcommand() {
    hubspot()
        .arg("notacommand")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

#[test]
fn test_crm_without_subcommand() {
    // CRM requires a subcommand
    hubspot()
        .arg("crm")
        .assert()
        .failure()
        .stderr(predicate::str::is_match(r"(required|missing|Usage)").unwrap());
}

#[test]
fn test_output_format_json() {
    hubspot()
        .args(["--output", "json", "--help"])
        .assert()
        .success();
}

#[test]
fn test_output_format_table() {
    hubspot()
        .args(["--output", "table", "--help"])
        .assert()
        .success();
}

#[test]
fn test_output_format_csv() {
    hubspot()
        .args(["--output", "csv", "--help"])
        .assert()
        .success();
}

#[test]
fn test_profile_option() {
    // Profile option should be accepted (though no token means error on actual API call)
    hubspot()
        .args(["--profile", "test", "--help"])
        .assert()
        .success();
}

#[test]
fn test_verbose_flag() {
    hubspot().args(["--verbose", "--help"]).assert().success();
}

#[test]
fn test_quiet_flag() {
    hubspot().args(["--quiet", "--help"]).assert().success();
}

#[test]
fn test_no_cache_flag() {
    hubspot().args(["--no-cache", "--help"]).assert().success();
}

#[test]
fn test_dry_run_flag() {
    hubspot().args(["--dry-run", "--help"]).assert().success();
}

#[test]
fn test_contacts_list_without_token() {
    // Without a token, should fail with authentication error
    hubspot()
        .env_remove("HUBSPOT_ACCESS_TOKEN")
        .args(["crm", "contacts", "list"])
        .assert()
        .failure()
        .stderr(predicate::str::is_match(r"(?i)(credential|token|auth)").unwrap());
}

#[test]
fn test_contacts_create_help() {
    hubspot()
        .args(["crm", "contacts", "create", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--email"))
        .stdout(predicate::str::contains("--firstname"))
        .stdout(predicate::str::contains("--lastname"));
}

#[test]
fn test_contacts_search_help() {
    hubspot()
        .args(["crm", "contacts", "search", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("search"))
        .stdout(predicate::str::contains("filter"));
}

#[test]
fn test_pipelines_help() {
    hubspot()
        .args(["crm", "pipelines", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("get"));
}

#[test]
fn test_associations_help() {
    hubspot()
        .args(["crm", "associations", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("delete"));
}

#[test]
fn test_custom_objects_help() {
    hubspot()
        .args(["crm", "custom-objects", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list-types"))
        .stdout(predicate::str::contains("schema"))
        .stdout(predicate::str::contains("list"));
}

#[test]
fn test_line_items_help() {
    hubspot()
        .args(["crm", "line-items", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("update"))
        .stdout(predicate::str::contains("delete"));
}

#[test]
fn test_quotes_help() {
    hubspot()
        .args(["crm", "quotes", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("create"));
}

#[test]
fn test_owners_help() {
    hubspot()
        .args(["crm", "owners", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("get"));
}
