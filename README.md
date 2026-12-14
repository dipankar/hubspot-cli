# hubspot-cli

A command-line interface and MCP server for the HubSpot CRM API that returns structured JSON with machine-readable errors, built for AI agents and automation.

Unofficial. Not affiliated with or endorsed by HubSpot.

[![crates.io](https://img.shields.io/crates/v/hubspot-cli.svg)](https://crates.io/crates/hubspot-cli)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Why

CLIs built for people print tables, colours and prompts. Agents and scripts need stable JSON, error codes they can branch on, and a way to discover what exists. `hubspot` provides:

- **JSON envelope on every command**: `{"success": ..., "data": ..., "paging": ...}`; errors carry a code (e.g. `RATE_LIMIT_EXCEEDED`), suggestions and retry hints.
- **CRM objects**: contacts, companies, deals, tickets, products, quotes, line items and custom objects, with associations, properties, pipelines and owners; batch create/update of up to 100 records.
- **Discovery**: `hubspot discover` lists objects, properties and rate-limit status at runtime.
- **Claude integrations**: `skill-install` installs eight Claude Code skills; `mcp serve` exposes CRM operations as MCP tools.
- **Operational basics**: named profiles for several portals, response caching (metadata 1 h, objects 5 min), retries with exponential backoff, `--dry-run`, documented exit codes.

## Install

```bash
# From crates.io (installs the `hubspot` binary)
cargo install hubspot-cli

# Latest from GitHub
cargo install --git https://github.com/dipankar/hubspot-cli
```

Build from source:

```bash
git clone https://github.com/dipankar/hubspot-cli
cd hubspot-cli
cargo build --release
# binary: target/release/hubspot
```

## Quick start

```bash
# Token from a HubSpot private app: https://app.hubspot.com/private-apps/
export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"

hubspot auth status
hubspot crm contacts list --limit 5
hubspot crm contacts create --email "jane@acme.com" --firstname "Jane"
hubspot crm deals search --filter-groups '[{"filters":[{"propertyName":"amount","operator":"GTE","value":"50000"}]}]'
hubspot discover properties contacts
```

## Usage

### Command shape

```
hubspot <domain> <object> <action> [options]
  domain:  crm, auth, discover, config, mcp, skill-install
  object:  contacts, companies, deals, tickets, products, quotes, line-items, custom-objects, ...
  action:  list, get, create, update, delete, search, batch-create, batch-update
```

### Output and errors

```json
{
  "success": false,
  "error": {
    "code": "RATE_LIMIT_EXCEEDED",
    "message": "API rate limit exceeded",
    "category": "rate_limit",
    "suggestions": ["Wait 60 seconds before retrying", "Use batch operations to reduce API calls"],
    "retry": { "retryable": true, "retry_after_seconds": 60 }
  }
}
```

### Exit codes

| Code | Meaning | Code | Meaning |
|------|---------|------|---------|
| 0 | Success | 6 | Not found |
| 1 | General error | 7 | Rate limited |
| 2 | Configuration error | 8 | Server error |
| 3 | Authentication failed | 9 | Network error |
| 4 | Authorization failed | 10 | Timeout |
| 5 | Validation error | | |

### More examples

```bash
# Specific properties
hubspot crm contacts get 12345 -P email,phone,company

# Batch create (up to 100)
hubspot crm contacts batch-create --inputs '[
  {"properties":{"email":"a@example.com","firstname":"Alice"}},
  {"properties":{"email":"b@example.com","firstname":"Bob"}}
]'

# Tickets
hubspot crm tickets create --subject "Integration issue" --content "API timeouts" --priority "HIGH"

# Pipelines, custom properties, rate-limit status
hubspot crm pipelines list deals
hubspot discover properties contacts --custom-only
hubspot discover rate-limits

# CSV export
hubspot crm contacts list --limit 1000 --output csv > contacts.csv
```

### Claude Code skills

```bash
hubspot skill-install                      # ~/.claude/skills
hubspot skill-install --project            # ./.claude/skills
hubspot skill-install --only contacts,deals --dry-run
```

Details: [documentation/docs/llm-integration/skills.md](documentation/docs/llm-integration/skills.md).

### MCP server

`hubspot mcp serve` runs an MCP server over stdio that exposes the CRM objects plus associations, pipelines, properties, owners and discovery as tools.

```bash
hubspot mcp install --client claude-desktop --dry-run   # preview the config change
hubspot mcp install --client claude-code [--project]
```

Manual Claude Desktop config:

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

Tool catalogue: [documentation/docs/llm-integration/mcp.md](documentation/docs/llm-integration/mcp.md).

### Configuration

| Variable | Description | Default |
|----------|-------------|---------|
| `HUBSPOT_ACCESS_TOKEN` | Private app token | *required* |
| `HUBSPOT_PROFILE` | Active profile name | `default` |
| `HUBSPOT_OUTPUT_FORMAT` | `json`, `json-pretty`, `table`, `csv` | `json` |
| `HUBSPOT_NO_CACHE` | Disable caching | `false` |

Config file: `~/.config/hubspot-cli/config.toml` (profiles, API timeout and retries, cache TTLs). See [configuration docs](documentation/docs/configuration/).

### Security

- Access tokens are held in `secrecy::SecretString` and are not written to logs or error output.
- Cache directories are scoped per account to prevent cross-portal leakage.
- CI is configured to run `cargo audit` and `cargo-deny`.

See [SECURITY.md](SECURITY.md) for reporting vulnerabilities.

## Documentation

Full documentation (getting started, every command, configuration, LLM integration, troubleshooting) is in [`documentation/docs/`](documentation/docs/). Preview it locally with `mkdocs serve` from the `documentation/` directory. See [CHANGELOG.md](CHANGELOG.md) for release notes and [CONTRIBUTING.md](CONTRIBUTING.md) to contribute.

## License

MIT. See [LICENSE](LICENSE).
