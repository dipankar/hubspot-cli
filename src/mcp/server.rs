//! JSON-RPC 2.0 MCP server over newline-delimited stdio.
//!
//! The server supports three methods: `initialize`, `tools/list`, and
//! `tools/call`. Notifications (messages with no `id`) are consumed silently
//! after acknowledgment.
//!
//! All diagnostics go to stderr; stdout is reserved for JSON-RPC frames.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

use super::tools::{all_tools, find_tool, MCP_PROTOCOL_VERSION};

/// Run the server to completion (until stdin EOF).
pub fn serve_stdio() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let mut reader = BufReader::new(stdin.lock());
    let stdout = std::io::stdout();
    let mut writer = stdout.lock();

    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break; // EOF
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let request: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                write_error(
                    &mut writer,
                    Value::Null,
                    -32700,
                    &format!("parse error: {}", e),
                )?;
                continue;
            }
        };

        if let Some(response) = handle_message(&request) {
            writeln!(writer, "{}", response)?;
            writer.flush()?;
        }
    }
    Ok(())
}

/// Handle one message. Returns `None` for notifications (no response).
fn handle_message(request: &Value) -> Option<String> {
    let id = request.get("id").cloned();
    let method = request.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = request.get("params").cloned().unwrap_or(Value::Null);

    // Notifications carry no `id`. We silently acknowledge the only one we
    // actually receive (`notifications/initialized`).
    let id = id?;

    let result: Result<Value, (i64, String)> = match method {
        "initialize" => Ok(initialize_result()),
        "tools/list" => Ok(tools_list_result()),
        "tools/call" => tools_call(&params),
        "ping" => Ok(json!({})),
        other => Err((-32601, format!("method not found: {}", other))),
    };

    let body = match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err((code, msg)) => {
            json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": msg}})
        }
    };
    Some(body.to_string())
}

fn initialize_result() -> Value {
    json!({
        "protocolVersion": MCP_PROTOCOL_VERSION,
        "capabilities": {
            "tools": {"listChanged": false}
        },
        "serverInfo": {
            "name": "hubspot-cli",
            "version": env!("CARGO_PKG_VERSION")
        }
    })
}

fn tools_list_result() -> Value {
    let tools: Vec<Value> = all_tools()
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": (t.input_schema)()
            })
        })
        .collect();
    json!({"tools": tools})
}

fn tools_call(params: &Value) -> Result<Value, (i64, String)> {
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or((-32602, "missing `name` parameter".into()))?;
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let tool = find_tool(name).ok_or((-32602, format!("unknown tool: {}", name)))?;
    let argv =
        (tool.build_argv)(&arguments).map_err(|e| (-32602, format!("invalid arguments: {}", e)))?;

    let exe = std::env::current_exe()
        .map_err(|e| (-32603, format!("cannot resolve current exe: {}", e)))?;

    // Force structured JSON output regardless of user config.
    let mut full_argv: Vec<String> = vec!["--output".into(), "json".into()];
    if arguments
        .get("dry_run")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        full_argv.push("--dry-run".into());
    }
    full_argv.extend(argv);

    let output = Command::new(&exe)
        .args(&full_argv)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| (-32603, format!("spawn failed: {}", e)))?;

    let stdout_str = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr_str = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code().unwrap_or(-1);
    let is_error = !output.status.success();

    // MCP tools/call result: `content` array + optional `isError` flag.
    // We embed the CLI's JSON envelope as a text block and, on error, also
    // echo stderr so the agent can surface the tracing context.
    let mut content = vec![json!({"type": "text", "text": stdout_str})];
    if is_error && !stderr_str.trim().is_empty() {
        content.push(json!({"type": "text", "text": format!("[stderr] {}", stderr_str)}));
    }

    Ok(json!({
        "content": content,
        "isError": is_error,
        "_meta": {"exitCode": exit_code}
    }))
}

fn write_error(w: &mut impl Write, id: Value, code: i64, message: &str) -> std::io::Result<()> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {"code": code, "message": message}
    });
    writeln!(w, "{}", body)?;
    w.flush()?;
    Ok(())
}
