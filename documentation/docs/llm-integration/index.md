# LLM Integration Guide

hubspot-cli is designed from the ground up for LLM agent consumption. This guide explains how to effectively integrate the CLI with AI agents and automation systems.

## Design Principles

### 1. Structured Output

All commands output valid JSON by default, making responses easy to parse:

```bash
hubspot crm contacts list --limit 1
```

```json
{
  "success": true,
  "data": [...],
  "paging": {"has_more": true, "next_cursor": "..."}
}
```

### 2. Consistent Format

Every response follows the same structure:

- **Success**: `{"success": true, "data": ...}`
- **Error**: `{"success": false, "error": {...}}`

### 3. Actionable Errors

Error responses include machine-readable codes and suggestions:

```json
{
  "success": false,
  "error": {
    "code": "RATE_LIMIT_EXCEEDED",
    "message": "API rate limit exceeded",
    "suggestions": ["Wait 60 seconds before retrying"],
    "retry": {"retryable": true, "retry_after_seconds": 60}
  }
}
```

### 4. Discoverable API

Agents can explore available capabilities:

```bash
hubspot discover objects      # What can I work with?
hubspot discover properties contacts  # What fields exist?
hubspot --help-json          # What commands are available?
```

## Quick Start for Agents

### 1. Verify Authentication

```bash
hubspot auth status
```

Check `success` is `true` before proceeding.

### 2. Discover Capabilities

```bash
# What objects are available?
hubspot discover objects

# What properties can I use?
hubspot discover properties contacts
```

### 3. Perform Operations

```bash
# Read data
hubspot crm contacts list --limit 10 -P email,firstname,lastname

# Create records
hubspot crm contacts create --email "user@example.com" --firstname "Test"

# Search
hubspot crm contacts search --query "email:*@example.com"
```

### 4. Handle Errors

Parse the `error.code` field and take appropriate action based on error type.

## Sections

- **[Claude Code Skills](skills.md)** - One-shot install of per-object skill files
- **[MCP Server](mcp.md)** - Expose every command as an MCP tool
- **[JSON Output](json-output.md)** - Response format details
- **[Error Handling](error-handling.md)** - Error codes and recovery
- **[Agent Patterns](agent-patterns.md)** - Common integration patterns

## Best Practices

### Always Check Success

```python
result = run_command("hubspot crm contacts get 12345")
data = json.loads(result)

if data["success"]:
    contact = data["data"]
else:
    handle_error(data["error"])
```

### Use Specific Properties

Request only needed properties to reduce response size:

```bash
hubspot crm contacts list -P email,firstname,lastname
```

### Handle Pagination

Check `paging.has_more` and use `--after` cursor:

```python
cursor = None
all_contacts = []

while True:
    cmd = "hubspot crm contacts list --limit 100"
    if cursor:
        cmd += f" --after {cursor}"

    result = json.loads(run_command(cmd))
    all_contacts.extend(result["data"])

    if not result["paging"]["has_more"]:
        break
    cursor = result["paging"]["next_cursor"]
```

### Respect Rate Limits

Check rate limits before batch operations:

```bash
hubspot discover rate-limits
```

### Use Discovery

Don't hardcode property names - discover them:

```bash
hubspot discover properties contacts --type string
```
