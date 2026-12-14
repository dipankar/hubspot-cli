# Model Context Protocol (MCP) Server

`hubspot-cli` ships with a built-in [MCP](https://modelcontextprotocol.io) server that exposes every CRM operation as a strongly-typed tool over JSON-RPC 2.0 on stdio.

See also: [`hubspot mcp` command reference](../commands/mcp.md).

## When to use MCP vs skills

| | Claude Code **skills** | **MCP** server |
| --- | --- | --- |
| How it works | Markdown docs; Claude shells out to `hubspot` | Typed JSON-RPC tools; client calls them directly |
| Setup | `hubspot skill-install` | `hubspot mcp install --client …` |
| Best for | Claude Code where shell access is natural | Claude Desktop, programmatic MCP clients, sandboxed agents |
| Arguments | Free-form CLI | Structured JSON matching each tool's `inputSchema` |

You can run both in parallel — they aren't mutually exclusive.

## Architecture

```
┌─────────────────┐   stdin (JSON-RPC frames)   ┌────────────────────────┐
│   MCP client    │ ─────────────────────────►  │  hubspot mcp serve     │
│ (Claude Desktop │                             │  (newline-delimited    │
│  or Claude Code)│ ◄───────────────────────── │   JSON-RPC 2.0 loop)   │
└─────────────────┘   stdout (JSON-RPC frames)  └───────────┬────────────┘
                                                            │ spawns
                                                            ▼
                                                  ┌──────────────────┐
                                                  │  hubspot <args>  │
                                                  │  (child process) │
                                                  └──────────────────┘
```

Each `tools/call` spawns a child `hubspot` process with `--output json` and the argv derived from the tool's arguments. The child's stdout (a `{success, data, …}` envelope) is wrapped in an MCP `text` content block and returned. `isError` is set when the child exits non-zero.

Self-exec keeps the MCP surface in lock-step with the CLI: every behavioural improvement in a CLI handler is instantly visible to MCP clients.

## Supported methods

| Method | Status |
| --- | --- |
| `initialize` | ✅ returns `{protocolVersion: "2024-11-05", capabilities: {tools: {listChanged: false}}}` |
| `notifications/initialized` | ✅ silently acknowledged |
| `tools/list` | ✅ returns the full catalog (83 tools) |
| `tools/call` | ✅ dispatches to the CLI via self-exec |
| `ping` | ✅ returns `{}` |
| `resources/*`, `prompts/*` | not implemented (server advertises only `tools` capability) |

## Authentication

The server inherits the launcher's environment. Two ways to hand it a token:

1. **Shell export.** Set `HUBSPOT_ACCESS_TOKEN` in the shell that launches the MCP client (e.g. your desktop session).
2. **Client config `env` block.** Both Claude Desktop and Claude Code support an `env` map alongside `command`/`args`.

```json
{
  "mcpServers": {
    "hubspot": {
      "command": "hubspot",
      "args": ["mcp", "serve"],
      "env": { "HUBSPOT_ACCESS_TOKEN": "pat-na1-…" }
    }
  }
}
```

Multi-portal users can override per-launch: `"args": ["mcp", "serve"]` plus `"env": { "HUBSPOT_PROFILE": "sandbox" }`.

## Tool design

- **Names**: `crm_<object>_<action>`, `discover_<x>`, `auth_<x>`. Underscores only (MCP tool names must match `[a-zA-Z0-9_-]+`).
- **Schemas**: every tool's `inputSchema` is strict JSON Schema with `additionalProperties: false`, so the client can validate before calling.
- **Properties payload**: always a JSON object, never a stringified JSON blob. The server takes care of serialising it for the CLI.
- **Pagination**: list/search tools accept `limit` (values above 100 page automatically), `after` (cursor from the previous response's `paging.next_cursor`) and `all` (follow every cursor; search stops at 10,000 results).
- **Batches and merges**: `crm_<object>_batch_create` / `batch_update` / `batch_read` take any number of inputs (sent in chunks of 100); `crm_contacts_merge`, `crm_companies_merge` and `crm_deals_merge` merge two records.
- **Dry run**: mutating tools accept `dry_run: true`, which returns the exact request(s) the CLI would send without sending them.
- **Parity**: a unit test parses every tool's generated argv with the CLI's own argument parser, so a tool cannot reference a flag or command the CLI lacks.

## Error handling

The MCP `tools/call` result always contains at least one `content` block with the child process's stdout. When `isError: true`:

- The error object (`{success: false, error: {code, message, hint, suggestions, retry}}`) is in the `content` block prefixed with `[stderr]`, because the CLI writes errors to stderr.
- `content[0].text` holds the child's stdout. It is empty for most errors; for a partially failed batch it holds the per-chunk report.
- `_meta.exitCode` echoes the CLI's exit code (see [exit code reference](../api-reference/error-codes.md)).

## Security considerations

- The server has no authentication of its own; anyone who can talk to its stdio can call any tool. Only launch it through a trusted MCP client.
- Destructive tools (`crm_*_delete`, `crm_*_merge`) go straight through (pass `dry_run: true` to preview). If your portal has records the agent should not touch, use a scoped private-app token rather than a portal-admin token.
- Tokens are never echoed in responses — the CLI masks them — but the `env` block of an MCP config file is on disk; treat it with the same care as any other secrets file.

## Verifying locally

```bash
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  | hubspot mcp serve \
  | tee /tmp/mcp.log \
  | jq -c '.result | keys'
```

You should see two lines: the initialize response keys and the tools list keys. CI runs this exact flow on every PR (`mcp-smoke` job) and on every release (`release-sanity` job).

## Related

- [`hubspot mcp` command reference](../commands/mcp.md)
- [Claude Code skills](skills.md)
- [Error handling](error-handling.md)
