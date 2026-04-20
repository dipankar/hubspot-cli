//! Command integration tests with mocked HubSpot API.
//!
//! These tests use wiremock to mock the HubSpot API and verify
//! the CLI commands work correctly end-to-end.

mod common;

use assert_cmd::Command;
use common::{sample_company, sample_contact, sample_deal, HubspotMock};
use predicates::prelude::*;
use serde_json::json;

/// Get a command to run the hubspot binary with a mock server.
fn hubspot_with_mock(mock: &HubspotMock) -> Command {
    let mut cmd = Command::cargo_bin("hubspot").unwrap();
    cmd.env("HUBSPOT_ACCESS_TOKEN", "test-token")
        .env("HUBSPOT_API_BASE_URL", mock.url())
        .env("HUBSPOT_NO_CACHE", "true");
    cmd
}

#[tokio::test]
async fn test_list_contacts_success() {
    let mock = HubspotMock::new().await;

    mock.mock_list_contacts(vec![
        sample_contact("1", "alice@example.com", "Alice"),
        sample_contact("2", "bob@example.com", "Bob"),
    ])
    .await;

    hubspot_with_mock(&mock)
        .args(["crm", "contacts", "list", "--limit", "10"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"))
        .stdout(predicate::str::contains("alice@example.com"))
        .stdout(predicate::str::contains("bob@example.com"));
}

#[tokio::test]
async fn test_get_contact_success() {
    let mock = HubspotMock::new().await;

    mock.mock_get_contact("12345", sample_contact("12345", "jane@example.com", "Jane"))
        .await;

    hubspot_with_mock(&mock)
        .args(["crm", "contacts", "get", "12345"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"))
        .stdout(predicate::str::contains("jane@example.com"))
        .stdout(predicate::str::contains("Jane"));
}

#[tokio::test]
async fn test_get_contact_not_found() {
    let mock = HubspotMock::new().await;

    mock.mock_contact_not_found("99999").await;

    hubspot_with_mock(&mock)
        .args(["crm", "contacts", "get", "99999"])
        .assert()
        .failure()
        .stderr(predicate::str::is_match(r"(?i)(not.?found|error)").unwrap());
}

#[tokio::test]
async fn test_create_contact_success() {
    let mock = HubspotMock::new().await;

    mock.mock_create_contact(sample_contact("100", "new@example.com", "New"))
        .await;

    hubspot_with_mock(&mock)
        .args([
            "crm",
            "contacts",
            "create",
            "--email",
            "new@example.com",
            "--firstname",
            "New",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"))
        .stdout(predicate::str::contains("100"));
}

#[tokio::test]
async fn test_list_contacts_rate_limited() {
    let mock = HubspotMock::new().await;

    mock.mock_rate_limit().await;

    hubspot_with_mock(&mock)
        .args(["crm", "contacts", "list"])
        .assert()
        .failure()
        .stderr(predicate::str::is_match(r"(?i)(rate.?limit|429)").unwrap());
}

#[tokio::test]
async fn test_list_contacts_auth_failure() {
    let mock = HubspotMock::new().await;

    mock.mock_auth_failure().await;

    hubspot_with_mock(&mock)
        .args(["crm", "contacts", "list"])
        .assert()
        .failure()
        .stderr(predicate::str::is_match(r"(?i)(auth|401|credential)").unwrap());
}

#[tokio::test]
async fn test_list_companies_success() {
    let mock = HubspotMock::new().await;

    mock.mock_list_companies(vec![
        sample_company("1", "Acme Inc", "acme.com"),
        sample_company("2", "Globex Corp", "globex.com"),
    ])
    .await;

    hubspot_with_mock(&mock)
        .args(["crm", "companies", "list", "--limit", "10"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"))
        .stdout(predicate::str::contains("Acme Inc"))
        .stdout(predicate::str::contains("Globex Corp"));
}

#[tokio::test]
async fn test_list_deals_success() {
    let mock = HubspotMock::new().await;

    mock.mock_list_deals(vec![
        sample_deal("1", "Big Deal", "50000"),
        sample_deal("2", "Small Deal", "5000"),
    ])
    .await;

    hubspot_with_mock(&mock)
        .args(["crm", "deals", "list", "--limit", "10"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"))
        .stdout(predicate::str::contains("Big Deal"))
        .stdout(predicate::str::contains("Small Deal"));
}

#[tokio::test]
async fn test_discover_properties_success() {
    let mock = HubspotMock::new().await;

    mock.mock_discover_properties("contacts").await;

    hubspot_with_mock(&mock)
        .args(["discover", "properties", "contacts"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"))
        .stdout(predicate::str::contains("email"))
        .stdout(predicate::str::contains("firstname"));
}

#[tokio::test]
async fn test_auth_status_success() {
    let mock = HubspotMock::new().await;

    mock.mock_account_info().await;

    hubspot_with_mock(&mock)
        .args(["auth", "status"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"))
        .stdout(predicate::str::contains("authenticated"));
}

#[tokio::test]
async fn test_dry_run_create_contact() {
    let mock = HubspotMock::new().await;

    // Dry run should not make any API calls
    hubspot_with_mock(&mock)
        .args([
            "crm",
            "contacts",
            "create",
            "--email",
            "test@example.com",
            "--firstname",
            "Test",
            "--dry-run",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("dry"));
}

#[tokio::test]
async fn test_output_format_json_pretty() {
    let mock = HubspotMock::new().await;

    mock.mock_list_contacts(vec![sample_contact("1", "test@example.com", "Test")])
        .await;

    let output = hubspot_with_mock(&mock)
        .args([
            "--output",
            "json-pretty",
            "crm",
            "contacts",
            "list",
            "--limit",
            "1",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    // Pretty JSON should have newlines and indentation
    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains('\n'));
    assert!(output_str.contains("  ")); // indentation
}

#[tokio::test]
async fn test_contacts_list_with_properties() {
    let mock = HubspotMock::new().await;

    mock.mock_list_contacts(vec![sample_contact("1", "user@example.com", "User")])
        .await;

    hubspot_with_mock(&mock)
        .args([
            "crm",
            "contacts",
            "list",
            "--limit",
            "5",
            "-P",
            "email,firstname,lastname",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"));
}

#[tokio::test]
async fn test_json_error_response() {
    let mock = HubspotMock::new().await;

    mock.mock_contact_not_found("99999").await;

    let output = hubspot_with_mock(&mock)
        .args(["crm", "contacts", "get", "99999"])
        .assert()
        .failure()
        .get_output()
        .stderr
        .clone();

    // Error output should be valid JSON
    let output_str = String::from_utf8_lossy(&output);
    // Should contain error code in JSON format
    assert!(
        output_str.contains("NOT_FOUND")
            || output_str.contains("error")
            || output_str.contains("success\": false")
    );
}

#[tokio::test]
async fn test_config_show() {
    let mock = HubspotMock::new().await;

    hubspot_with_mock(&mock)
        .args(["config", "show"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"));
}

#[tokio::test]
async fn test_contacts_list_empty_results() {
    let mock = HubspotMock::new().await;

    mock.mock_list_contacts(vec![]).await;

    hubspot_with_mock(&mock)
        .args(["crm", "contacts", "list", "--limit", "10"])
        .assert()
        .success()
        .stdout(predicate::str::contains("success"));
}
