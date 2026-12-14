# HubSpot CLI

Welcome to the documentation for **hubspot-cli**, an LLM-agent-focused command-line interface for the HubSpot API.

Unofficial. Not affiliated with or endorsed by HubSpot.

## What is hubspot-cli?

hubspot-cli is a command-line tool designed specifically for automation and LLM agent integration. Unlike traditional CLIs built for human interaction, hubspot-cli prioritizes:

- **Structured Output**: All responses are valid JSON by default
- **Machine-Readable Errors**: Error codes and suggestions that agents can parse and act upon
- **Consistent Patterns**: Predictable command structure and response formats
- **Discoverability**: Built-in commands to explore API capabilities

## Key Features

<div class="grid cards" markdown>

-   :material-code-json:{ .lg .middle } **JSON-First Output**

    ---

    All commands output structured JSON by default, making it easy for scripts and LLM agents to parse responses.

-   :material-account-group:{ .lg .middle } **Full CRM Coverage**

    ---

    Work with contacts, companies, deals, tickets, products, quotes, and custom objects.

-   :material-magnify:{ .lg .middle } **Discovery Commands**

    ---

    Explore available objects, properties, associations, and API capabilities programmatically.

-   :material-account-multiple:{ .lg .middle } **Multi-Account Support**

    ---

    Manage multiple HubSpot portals with named profiles and isolated caching.

-   :material-cached:{ .lg .middle } **Intelligent Caching**

    ---

    Reduce API calls with TTL-based caching that respects account boundaries.

-   :material-speedometer:{ .lg .middle } **Rate Limiting**

    ---

    Built-in rate limiting with automatic retry to prevent API throttling.

</div>

## Quick Example

```bash
# Set your access token
export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"

# List contacts (JSON output)
hubspot crm contacts list --limit 5
```

```json
{
  "success": true,
  "data": [
    {
      "id": "12345",
      "properties": {
        "email": "jane@example.com",
        "firstname": "Jane",
        "lastname": "Doe"
      },
      "created_at": "2024-01-15T10:30:00Z"
    }
  ],
  "paging": {
    "has_more": true,
    "next_cursor": "abc123..."
  }
}
```

## Command Structure

hubspot-cli follows a consistent command pattern:

```
hubspot <domain> <object> <action> [options]
```

| Component | Examples |
|-----------|----------|
| Domain | `crm`, `auth`, `discover`, `config` |
| Object | `contacts`, `companies`, `deals`, `properties` |
| Action | `list`, `get`, `create`, `update`, `delete`, `search` |

## Getting Started

1. **[Installation](getting-started/installation.md)** - Install hubspot-cli using cargo or from source
2. **[Authentication](getting-started/authentication.md)** - Set up your HubSpot access token
3. **[Quick Start](getting-started/quick-start.md)** - Run your first commands

## For LLM Agents

If you're integrating hubspot-cli with an LLM agent, check out the [LLM Integration Guide](llm-integration/index.md) for:

- JSON output format details
- Structured error handling
- Common integration patterns
- Example workflows

## Support

- [GitHub Issues](https://github.com/dipankar/hubspot-cli/issues) - Report bugs or request features
- [HubSpot API Docs](https://developers.hubspot.com/docs/api/overview) - Official HubSpot API documentation
