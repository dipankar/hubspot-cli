//! End-to-end tests of the CLI's core contract against a mocked HubSpot API:
//! pagination, chunked batches, dry-run, error JSON and exit codes.

use assert_cmd::Command;
use serde_json::{json, Value};
use wiremock::matchers::{body_partial_json, method, path, query_param};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

fn hubspot(server: &MockServer) -> Command {
    let mut cmd = assert_cmd::cargo_bin_cmd!("hubspot");
    cmd.env("HUBSPOT_ACCESS_TOKEN", "pat-na1-test-token-0000")
        .env("HUBSPOT_API_BASE_URL", server.uri())
        .env("HUBSPOT_NO_CACHE", "true")
        .env("HUBSPOT_API_RETRY_DELAY_MS", "1")
        .env("HUBSPOT_CONFIG_FILE", "/nonexistent/hubspot-cli-test.toml")
        .env_remove("HUBSPOT_PROFILE");
    cmd
}

fn contact(id: u32) -> Value {
    json!({"id": id.to_string(), "properties": {"email": format!("c{}@example.com", id)}})
}

/// Serves `total` contacts with cursor pagination like HubSpot does.
struct PagedContacts {
    total: u32,
}

impl Respond for PagedContacts {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        let q: std::collections::HashMap<_, _> = req.url.query_pairs().into_owned().collect();
        let limit: u32 = q.get("limit").and_then(|v| v.parse().ok()).unwrap_or(10);
        assert!(
            limit <= 100,
            "page size {} exceeds HubSpot's maximum",
            limit
        );
        let start: u32 = q.get("after").and_then(|v| v.parse().ok()).unwrap_or(0);
        let end = (start + limit).min(self.total);
        let mut body = json!({"results": (start..end).map(contact).collect::<Vec<_>>()});
        if end < self.total {
            body["paging"] = json!({"next": {"after": end.to_string(), "link": "x"}});
        }
        ResponseTemplate::new(200).set_body_json(body)
    }
}

fn stdout_json(output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("stdout is one JSON document")
}

fn stderr_json(output: &std::process::Output) -> Value {
    let text = String::from_utf8_lossy(&output.stderr);
    let line = text
        .lines()
        .find(|l| l.starts_with('{'))
        .expect("stderr has a JSON line");
    serde_json::from_str(line).expect("stderr error is valid JSON")
}

#[tokio::test]
async fn list_all_follows_cursors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/crm/v3/objects/contacts"))
        .respond_with(PagedContacts { total: 250 })
        .expect(3)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["crm", "contacts", "list", "--all"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["data"].as_array().unwrap().len(), 250);
    assert_eq!(v["paging"]["has_more"], false);
}

#[tokio::test]
async fn list_limit_above_100_pages_and_returns_resumable_cursor() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/crm/v3/objects/contacts"))
        .respond_with(PagedContacts { total: 250 })
        .expect(2)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["crm", "contacts", "list", "--limit", "150"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["data"].as_array().unwrap().len(), 150);
    assert_eq!(v["paging"]["has_more"], true);
    assert_eq!(v["paging"]["next_cursor"], "150");
}

#[tokio::test]
async fn search_all_follows_cursors() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/crm/v3/objects/deals/search"))
        .and(body_partial_json(json!({"after": "100"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 120,
            "results": (100..120).map(contact).collect::<Vec<_>>(),
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/crm/v3/objects/deals/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total": 120,
            "results": (0..100).map(contact).collect::<Vec<_>>(),
            "paging": {"next": {"after": "100"}},
        })))
        .expect(1)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["crm", "deals", "search", "--query", "x", "--all"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["data"].as_array().unwrap().len(), 120);
    assert_eq!(v["paging"]["total"], 120);
}

/// Echoes batch-create inputs back as created records.
struct EchoBatch;

impl Respond for EchoBatch {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&req.body).unwrap();
        let inputs = body["inputs"].as_array().unwrap();
        assert!(inputs.len() <= 100, "batch of {} exceeds 100", inputs.len());
        let results: Vec<Value> = inputs
            .iter()
            .enumerate()
            .map(|(i, input)| json!({"id": i.to_string(), "properties": input["properties"]}))
            .collect();
        ResponseTemplate::new(201).set_body_json(json!({"status": "COMPLETE", "results": results}))
    }
}

fn batch_inputs(n: usize) -> String {
    let items: Vec<Value> = (0..n)
        .map(|i| json!({"properties": {"email": format!("b{}@example.com", i)}}))
        .collect();
    serde_json::to_string(&items).unwrap()
}

#[tokio::test]
async fn batch_create_is_chunked_by_100() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/crm/v3/objects/contacts/batch/create"))
        .respond_with(EchoBatch)
        .expect(3)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args([
            "crm",
            "contacts",
            "batch-create",
            "--inputs",
            &batch_inputs(250),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["data"]["status"], "COMPLETE");
    assert_eq!(v["data"]["succeeded"], 250);
    assert_eq!(v["data"]["chunks"].as_array().unwrap().len(), 3);
}

/// First chunk succeeds, second is rejected as a whole.
struct SecondChunkFails;

impl Respond for SecondChunkFails {
    fn respond(&self, req: &Request) -> ResponseTemplate {
        let body: Value = serde_json::from_slice(&req.body).unwrap();
        let first = body["inputs"][0]["properties"]["email"].as_str().unwrap();
        if first == "b0@example.com" {
            EchoBatch.respond(req)
        } else {
            ResponseTemplate::new(400).set_body_json(json!({
                "status": "error",
                "message": "Property values were not valid",
                "category": "VALIDATION_ERROR",
            }))
        }
    }
}

#[tokio::test]
async fn batch_partial_failure_reports_chunks_and_exits_nonzero() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/crm/v3/objects/contacts/batch/create"))
        .respond_with(SecondChunkFails)
        .expect(2)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args([
            "crm",
            "contacts",
            "batch-create",
            "--inputs",
            &batch_inputs(150),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let v = stdout_json(&out);
    assert_eq!(v["success"], false);
    assert_eq!(v["data"]["status"], "PARTIAL");
    assert_eq!(v["data"]["succeeded"], 100);
    assert_eq!(v["data"]["num_errors"], 50);
    assert_eq!(v["data"]["chunks"][1]["status"], "failed");
    assert_eq!(v["data"]["chunks"][1]["input_offset"], 100);
    assert_eq!(v["data"]["chunks"][1]["error"]["code"], "BAD_REQUEST");
    assert_eq!(stderr_json(&out)["error"]["code"], "PARTIAL_FAILURE");
}

#[tokio::test]
async fn batch_update_validates_locally() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args([
            "crm",
            "companies",
            "batch-update",
            "--inputs",
            r#"[{"properties":{"name":"x"}}]"#,
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(5));
    assert_eq!(stderr_json(&out)["error"]["code"], "INVALID_JSON");
}

#[tokio::test]
async fn dry_run_create_sends_nothing_and_prints_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(201))
        .expect(0)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args([
            "--dry-run",
            "crm",
            "contacts",
            "create",
            "--email",
            "new@example.com",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    let req = &v["data"]["requests"][0];
    assert_eq!(req["method"], "POST");
    assert!(req["url"]
        .as_str()
        .unwrap()
        .ends_with("/crm/v3/objects/contacts"));
    assert_eq!(req["body"]["properties"]["email"], "new@example.com");
    assert!(!String::from_utf8_lossy(&out.stdout).contains("pat-na1-test-token"));
}

#[tokio::test]
async fn dry_run_batch_shows_one_request_per_chunk() {
    let server = MockServer::start().await;
    let out = hubspot(&server)
        .args([
            "--dry-run",
            "crm",
            "contacts",
            "batch-create",
            "--inputs",
            &batch_inputs(201),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["data"]["requests"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn delete_dry_run_does_not_delete() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(204))
        .expect(0)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["--dry-run", "crm", "deals", "delete", "42"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout_json(&out)["data"]["requests"][0]["method"], "DELETE");
}

#[tokio::test]
async fn merge_posts_to_merge_endpoint() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/crm/v3/objects/companies/merge"))
        .and(body_partial_json(
            json!({"primaryObjectId": "1", "objectIdToMerge": "2"}),
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"id": "1", "properties": {}})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args([
            "crm",
            "companies",
            "merge",
            "--primary",
            "1",
            "--secondary",
            "2",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout_json(&out)["data"]["id"], "1");
}

#[tokio::test]
async fn create_is_not_retried_on_503() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/crm/v3/objects/contacts"))
        .respond_with(ResponseTemplate::new(503))
        .expect(1)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["crm", "contacts", "create", "--email", "x@example.com"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(8));
    assert_eq!(stderr_json(&out)["error"]["code"], "SERVER_ERROR");
}

#[tokio::test]
async fn get_is_retried_on_503() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/crm/v3/objects/contacts/7"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/crm/v3/objects/contacts/7"))
        .respond_with(ResponseTemplate::new(200).set_body_json(contact(7)))
        .expect(1)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["crm", "contacts", "get", "7"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[tokio::test]
async fn rate_limit_429_is_retried_then_reported() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/crm/v3/objects/contacts/7"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "0")
                .set_body_json(json!({"policyName": "TEN_SECONDLY_ROLLING", "message": "limit"})),
        )
        .expect(4) // 1 + 3 retries
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["crm", "contacts", "get", "7"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(7));
    let err = stderr_json(&out);
    assert_eq!(err["error"]["code"], "RATE_LIMIT_EXCEEDED");
    assert!(err["error"]["hint"].is_string());
}

#[tokio::test]
async fn error_contract_exit_codes() {
    let server = MockServer::start().await;
    let cases: [(u16, &str, i32, &str); 5] = [
        (401, "1", 3, "INVALID_TOKEN"),
        (403, "2", 4, "INSUFFICIENT_SCOPE"),
        (404, "3", 6, "NOT_FOUND"),
        (409, "4", 5, "CONFLICT"),
        (400, "5", 5, "BAD_REQUEST"),
    ];
    for (status, id, _, _) in cases {
        Mock::given(method("GET"))
            .and(path(format!("/crm/v3/objects/contacts/{}", id)))
            .respond_with(ResponseTemplate::new(status).set_body_json(json!({"message": "m"})))
            .mount(&server)
            .await;
    }
    for (status, id, exit, code) in cases {
        let out = hubspot(&server)
            .args(["crm", "contacts", "get", id])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "HTTP {}", status);
        assert!(out.stdout.is_empty(), "nothing on stdout for errors");
        let err = stderr_json(&out);
        assert_eq!(err["success"], false);
        assert_eq!(err["error"]["code"], code, "HTTP {}", status);
        assert!(err["error"]["message"].is_string());
    }
}

#[tokio::test]
async fn owners_list_all() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/crm/v3/owners"))
        .and(query_param("after", "100"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [{"id": "100", "email": "o100@example.com"}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/crm/v3/owners"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": (0..100).map(|i| json!({"id": i.to_string()})).collect::<Vec<_>>(),
            "paging": {"next": {"after": "100"}}
        })))
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["crm", "owners", "list", "--all"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout_json(&out)["data"].as_array().unwrap().len(), 101);
}

// ---- Auth ----

fn hubspot_with_config(server: &MockServer, config: &std::path::Path) -> Command {
    let mut cmd = assert_cmd::cargo_bin_cmd!("hubspot");
    cmd.env("HUBSPOT_API_BASE_URL", server.uri())
        .env("HUBSPOT_NO_CACHE", "true")
        .env("HUBSPOT_CONFIG_FILE", config)
        .env_remove("HUBSPOT_ACCESS_TOKEN")
        .env_remove("HUBSPOT_PROFILE");
    cmd
}

#[tokio::test]
async fn auth_status_verifies_token() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/account-info/v3/details"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"portalId": 42})))
        .expect(1)
        .mount(&server)
        .await;

    let out = hubspot(&server).args(["auth", "status"]).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["data"]["verified"], true);
    assert_eq!(v["data"]["account"]["portalId"], 42);
    assert_eq!(v["data"]["token_source"], "env:HUBSPOT_ACCESS_TOKEN");
    assert!(!String::from_utf8_lossy(&out.stdout).contains("test-token"));
}

#[tokio::test]
async fn auth_status_rejected_token_exits_3() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let out = hubspot(&server).args(["auth", "status"]).output().unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(stderr_json(&out)["error"]["code"], "INVALID_TOKEN");
}

#[tokio::test]
async fn auth_status_offline_makes_no_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    let out = hubspot(&server)
        .args(["auth", "status", "--offline"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(stdout_json(&out)["data"]["token_configured"], true);
}

#[tokio::test]
async fn token_set_from_stdin_writes_private_config_and_env_wins() {
    let server = MockServer::start().await;
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("hubspot").join("config.toml");

    let out = hubspot_with_config(&server, &config)
        .args(["auth", "token", "--set", "-"])
        .write_stdin(concat!(
            "pat-na1-",
            "11111111-2222-3333-4444-555555555555\n"
        ))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let printed = String::from_utf8_lossy(&out.stdout);
    assert!(!printed.contains("11111111"), "token must not be printed");
    assert_eq!(stdout_json(&out)["data"]["token"], "pat-na1-****");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&config).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    // The stored token is used...
    let out = hubspot_with_config(&server, &config)
        .args(["auth", "status", "--offline"])
        .output()
        .unwrap();
    assert_eq!(stdout_json(&out)["data"]["token_source"], "config");

    // ...unless HUBSPOT_ACCESS_TOKEN is set.
    let out = hubspot_with_config(&server, &config)
        .env("HUBSPOT_ACCESS_TOKEN", "pat-na1-env-token-000000000")
        .args(["auth", "status", "--offline"])
        .output()
        .unwrap();
    assert_eq!(
        stdout_json(&out)["data"]["token_source"],
        "env:HUBSPOT_ACCESS_TOKEN"
    );

    // Logout removes it again.
    let out = hubspot_with_config(&server, &config)
        .args(["auth", "logout"])
        .output()
        .unwrap();
    assert_eq!(stdout_json(&out)["data"]["removed_stored_token"], true);
    assert!(!std::fs::read_to_string(&config)
        .unwrap()
        .contains("pat-na1-1111"));
}

#[tokio::test]
async fn unknown_profile_is_a_config_error() {
    let server = MockServer::start().await;
    let out = hubspot(&server)
        .args(["--profile", "nope", "crm", "contacts", "list"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(stderr_json(&out)["error"]["code"], "PROFILE_NOT_FOUND");
}

#[tokio::test]
async fn discover_rate_limits_reports_usage_and_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/account-info/v3/api-usage/daily/private-apps"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-HubSpot-RateLimit-Max", "100")
                .insert_header("X-HubSpot-RateLimit-Remaining", "97")
                .insert_header("X-HubSpot-RateLimit-Daily", "250000")
                .set_body_json(json!([{"name": "private-apps-api-calls-daily", "usageLimit": 250000, "currentUsage": 10}])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let out = hubspot(&server)
        .args(["discover", "rate-limits"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = stdout_json(&out);
    assert_eq!(v["data"]["headers"]["interval_max"], 100);
    assert_eq!(v["data"]["headers"]["interval_remaining"], 97);
    assert_eq!(v["data"]["daily_usage"][0]["usageLimit"], 250000);
}
