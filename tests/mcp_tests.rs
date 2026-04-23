//! End-to-end tests for the MCP server (`hubspot mcp serve`).

use assert_cmd::cargo::CommandCargoExt;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct McpChild {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    reader: BufReader<std::process::ChildStdout>,
}

impl McpChild {
    fn spawn() -> Self {
        let mut child = Command::cargo_bin("hubspot")
            .unwrap()
            .args(["mcp", "serve"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn hubspot mcp serve");
        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        Self {
            child,
            stdin,
            reader: BufReader::new(stdout),
        }
    }

    fn send(&mut self, msg: &Value) {
        writeln!(self.stdin, "{}", msg).expect("write stdin");
        self.stdin.flush().unwrap();
    }

    fn recv(&mut self) -> Value {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut line = String::new();
        while Instant::now() < deadline {
            line.clear();
            let n = self.reader.read_line(&mut line).expect("read stdout");
            if n == 0 {
                panic!("mcp server closed stdout");
            }
            if !line.trim().is_empty() {
                return serde_json::from_str(line.trim()).expect("parse json-rpc");
            }
        }
        panic!("mcp server did not respond within 5s");
    }

    fn shutdown(mut self) {
        drop(self.stdin);
        let _ = self.child.wait();
    }
}

#[test]
fn initialize_returns_protocol_version() {
    let mut mcp = McpChild::spawn();
    mcp.send(&json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {"protocolVersion": "2024-11-05", "capabilities": {}}
    }));
    let resp = mcp.recv();
    assert_eq!(resp["jsonrpc"], "2.0");
    assert_eq!(resp["id"], 1);
    assert_eq!(resp["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(resp["result"]["serverInfo"]["name"], "hubspot-cli");
    assert!(resp["result"]["capabilities"]["tools"].is_object());
    mcp.shutdown();
}

#[test]
fn tools_list_returns_full_catalog() {
    let mut mcp = McpChild::spawn();
    mcp.send(&json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {"protocolVersion": "2024-11-05", "capabilities": {}}
    }));
    let _ = mcp.recv();

    mcp.send(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    let resp = mcp.recv();
    let tools = resp["result"]["tools"].as_array().unwrap();
    assert!(tools.len() >= 40, "tool count too low: {}", tools.len());

    for tool in tools {
        assert!(tool["name"].is_string(), "tool missing name: {}", tool);
        assert!(
            tool["description"].is_string(),
            "tool missing description: {}",
            tool
        );
        assert!(
            tool["inputSchema"].is_object(),
            "tool missing inputSchema: {}",
            tool
        );
    }

    // Sanity: key CRM tools present.
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for required in &[
        "auth_status",
        "discover_objects",
        "crm_contacts_list",
        "crm_contacts_get",
        "crm_contacts_create",
        "crm_deals_search",
        "crm_associations_create",
        "crm_pipelines_stages",
    ] {
        assert!(
            names.contains(required),
            "missing expected tool: {}",
            required
        );
    }
    mcp.shutdown();
}

#[test]
fn unknown_method_returns_jsonrpc_error() {
    let mut mcp = McpChild::spawn();
    mcp.send(&json!({"jsonrpc": "2.0", "id": 9, "method": "resources/list"}));
    let resp = mcp.recv();
    assert_eq!(resp["id"], 9);
    assert_eq!(resp["error"]["code"], -32601);
    mcp.shutdown();
}

#[test]
fn tools_call_missing_name_returns_error() {
    let mut mcp = McpChild::spawn();
    mcp.send(&json!({
        "jsonrpc": "2.0", "id": 10, "method": "tools/call",
        "params": {"arguments": {}}
    }));
    let resp = mcp.recv();
    assert_eq!(resp["id"], 10);
    assert_eq!(resp["error"]["code"], -32602);
    mcp.shutdown();
}

#[test]
fn ping_responds_with_empty_result() {
    let mut mcp = McpChild::spawn();
    mcp.send(&json!({"jsonrpc": "2.0", "id": 42, "method": "ping"}));
    let resp = mcp.recv();
    assert_eq!(resp["id"], 42);
    assert!(resp["result"].is_object());
    mcp.shutdown();
}
