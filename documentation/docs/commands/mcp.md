# `hubspot mcp`

Expose the `hubspot` CLI over the [Model Context Protocol](https://modelcontextprotocol.io) so Claude Desktop, Claude Code, and any other MCP client can invoke CRM operations as first-class tools.

## Subcommands

### `hubspot mcp serve`

Run a JSON-RPC 2.0 MCP server on stdio. Intended to be spawned by an MCP client, not invoked directly.

```
hubspot mcp serve [--transport stdio]
```

| Flag | Description |
| --- | --- |
| `--transport stdio` | Transport mode. Only `stdio` is supported today. |

Protocol version: `2024-11-05`. Methods implemented: `initialize`, `tools/list`, `tools/call`, `ping`.

Every tool call spawns a child `hubspot` process with the equivalent CLI args; stdout is returned verbatim inside an MCP `text` content block, preserving the CLI's `{success, data, …}` envelope.

### `hubspot mcp install`

Register the MCP server in a client's configuration.

```
hubspot mcp install --client <claude-desktop|claude-code> [--project] [--force] [--dry-run]
```

| Flag | Description |
| --- | --- |
| `--client` | Target client: `claude-desktop` or `claude-code`. Required. |
| `--project` | Write to `./.mcp.json` instead of the user-level config (claude-code only). |
| `--force` | Overwrite an existing `hubspot` entry. |
| `--dry-run` | Preview the config patch without touching the file. |

**Config file resolution:**

| Client | Platform | Path |
| --- | --- | --- |
| `claude-desktop` | macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| `claude-desktop` | Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| `claude-desktop` | Linux | `$XDG_CONFIG_HOME/Claude/claude_desktop_config.json` (fallback `~/.config/Claude/claude_desktop_config.json`) |
| `claude-code` (user) | all | `~/.claude.json` |
| `claude-code` (project) | all | `./.mcp.json` |

The install is idempotent: existing keys under `mcpServers` are preserved, only the `hubspot` entry is inserted or (with `--force`) overwritten.

## Tool catalog

`tools/list` returns 60+ tools covering the full CRM surface. A representative subset:

| Tool | Maps to CLI |
| --- | --- |
| `auth_status` | `hubspot auth status` |
| `discover_objects` | `hubspot discover objects` |
| `discover_properties` | `hubspot discover properties <object>` |
| `discover_associations` | `hubspot discover associations <object>` |
| `discover_rate_limits` | `hubspot discover rate-limits` |
| `crm_contacts_list` | `hubspot crm contacts list` |
| `crm_contacts_get` | `hubspot crm contacts get <id>` |
| `crm_contacts_create` | `hubspot crm contacts create --properties …` |
| `crm_contacts_update` | `hubspot crm contacts update <id> --properties …` |
| `crm_contacts_delete` | `hubspot crm contacts delete <id> --yes` |
| `crm_contacts_search` | `hubspot crm contacts search …` |
| `crm_{companies,deals,tickets,products,quotes,line_items}_{list,get,create,update,delete,search}` | corresponding CRUD |
| `crm_custom_objects_{list_types,list,get,create,update,delete}` | custom-object CRUD |
| `crm_associations_{list,create,delete,types}` | `hubspot crm associations …` |
| `crm_properties_{list,get}` | `hubspot crm properties …` |
| `crm_pipelines_{list,get,stages}` | `hubspot crm pipelines …` |
| `crm_owners_{list,get}` | `hubspot crm owners …` |

Each tool's `inputSchema` mirrors the CLI flags. For example, `crm_contacts_list` accepts `limit`, `after`, `properties` (array of strings), and `archived` (boolean).

## Authentication

The MCP server inherits the environment of the client that launches it. Export `HUBSPOT_ACCESS_TOKEN` in your shell profile, or set it in the client's MCP server config (both Claude Desktop and Claude Code support an `env` block).

## Claude Desktop manual config

```json
{
  "mcpServers": {
    "hubspot": {
      "command": "hubspot",
      "args": ["mcp", "serve"],
      "env": {
        "HUBSPOT_ACCESS_TOKEN": "pat-na1-…"
      }
    }
  }
}
```

## Claude Code project config (`.mcp.json`)

```json
{
  "mcpServers": {
    "hubspot": {
      "command": "hubspot",
      "args": ["mcp", "serve"]
    }
  }
}
```

## Smoke test

```bash
printf '%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  | hubspot mcp serve \
  | jq '.result.tools | length'
```

Expect an integer ≥ 40.

## Troubleshooting

- **Client says "server exited unexpectedly"** — the server only stays alive while stdin is open. This is normal after the client disconnects.
- **stdout contamination** — if you add custom tracing, direct it to stderr. The CLI already routes `tracing` output to stderr.
- **Auth errors inside tools** — run `hubspot mcp install …` in the same shell where `HUBSPOT_ACCESS_TOKEN` is set, or add an `env` block to the client config.
- **Tool call returns `isError: true`** — the tool's content block contains the CLI's JSON error envelope. Parse `error.code` and `error.retry_after_seconds` to decide whether to retry.

## See also

- [`hubspot skill-install`](skill-install.md) — sibling integration for Claude Code skills
- [LLM Integration → MCP](../llm-integration/mcp.md) — deeper architectural notes
