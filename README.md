# hubspot-cli

[![Build Status](https://github.com/yourusername/hubspot-cli/workflows/CI/badge.svg)](https://github.com/yourusername/hubspot-cli/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-blue.svg)](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/hubspot.svg)](https://crates.io/crates/hubspot)
[![Documentation](https://img.shields.io/badge/docs-mkdocs-blue.svg)](https://yourusername.github.io/hubspot-cli/)

> LLM-agent-focused CLI for HubSpot API with JSON-first structured output

## Features

- **JSON-First Output** - Designed for machine consumption with structured JSON responses
- **LLM Agent Friendly** - Consistent response formats, actionable error messages, machine-readable codes
- **Full CRM Coverage** - Contacts, companies, deals, tickets, products, quotes, and custom objects
- **Discovery Commands** - Explore API capabilities, properties, associations, and schemas
- **Multi-Account Support** - Manage multiple HubSpot portals with named profiles
- **Intelligent Caching** - Reduce API calls with TTL-based caching and account isolation
- **Rate Limiting** - Built-in rate limiting (~15 req/sec) with automatic retry
- **Multiple Output Formats** - JSON, JSON-pretty, table, CSV

## Quick Start

```bash
# Install
cargo install hubspot

# Set your access token
export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"

# Verify authentication
hubspot auth status

# List contacts
hubspot crm contacts list --limit 5
```

## Installation

### From crates.io

```bash
cargo install hubspot
```

### From Source

```bash
git clone https://github.com/yourusername/hubspot-cli
cd hubspot-cli
cargo install --path .
```

### Verify Installation

```bash
hubspot --version
hubspot --help
```

## Usage Examples

### Authentication

```bash
# Check authentication status
hubspot auth status

# Set token interactively
hubspot auth token --set

# View masked token
hubspot auth token --show
```

### CRM Operations

```bash
# List contacts
hubspot crm contacts list --limit 10

# Get specific contact
hubspot crm contacts get 12345

# Create contact
hubspot crm contacts create \
  --email "jane@example.com" \
  --firstname "Jane" \
  --lastname "Doe" \
  --company "Acme Inc"

# Update contact
hubspot crm contacts update 12345 \
  --properties '{"phone": "+1-555-0123"}'

# Search contacts
hubspot crm contacts search --query "email:*@example.com"

# Delete contact
hubspot crm contacts delete 12345 --yes
```

### Discovery Commands

```bash
# List all CRM object types
hubspot discover objects

# List properties for an object
hubspot discover properties contacts

# Check rate limit status
hubspot discover rate-limits

# View account info
hubspot discover account
```

### Configuration

```bash
# Show current configuration
hubspot config show

# Initialize config file
hubspot config init

# Clear cache
hubspot config clear-cache
```

## Output Formats

```bash
# JSON (default) - compact, machine-readable
hubspot crm contacts list --output json

# JSON Pretty - formatted for readability
hubspot crm contacts list --output json-pretty

# Table - human-readable terminal output
hubspot crm contacts list --output table

# CSV - spreadsheet compatible
hubspot crm contacts list --output csv
```

### Example JSON Response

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
      "created_at": "2024-01-15T10:30:00Z",
      "updated_at": "2024-01-16T14:22:00Z"
    }
  ],
  "paging": {
    "has_more": true,
    "next_cursor": "abc123..."
  }
}
```

## Configuration

### Environment Variables

| Variable | Description |
|----------|-------------|
| `HUBSPOT_ACCESS_TOKEN` | HubSpot private access token |
| `HUBSPOT_PROFILE` | Active profile name |
| `HUBSPOT_OUTPUT_FORMAT` | Default output format |
| `HUBSPOT_NO_CACHE` | Disable caching (`true`/`false`) |

### Config File

Location: `~/.config/hubspot-cli/config.toml`

```toml
default_profile = "default"

[output]
format = "json"
color = "auto"
timestamps = "iso8601"

[api]
base_url = "https://api.hubapi.com"
timeout_seconds = 30
max_retries = 3

[cache]
enabled = true
metadata_ttl_seconds = 3600
objects_ttl_seconds = 300

[profiles.default]
access_token_env = "HUBSPOT_ACCESS_TOKEN"

[profiles.production]
access_token_env = "HUBSPOT_PROD_TOKEN"
portal_id = "123456"
```

### Multiple Profiles

```bash
# Use specific profile
hubspot --profile production crm contacts list

# Set default profile via environment
export HUBSPOT_PROFILE=production
```

## Architecture

```
hubspot <domain> <object> <action> [options]
   │        │        │        │
   │        │        │        └── list, get, create, update, delete, search
   │        │        └── contacts, companies, deals, tickets, properties
   │        └── crm, auth, discover, config
   └── CLI binary
```

### Module Structure

```
src/
├── main.rs          # Entry point, command routing
├── cli/             # Command definitions (clap)
├── api/             # HTTP client, rate limiting
├── auth/            # Authentication providers
├── cache/           # Disk-backed caching
├── config/          # Configuration loading
├── models/          # Data structures
├── output/          # Output formatting
└── error/           # Error types, exit codes
```

## Development

### Prerequisites

- Rust 1.75 or later
- A HubSpot account with API access

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run directly
cargo run -- crm contacts list
```

### Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture
```

### Code Quality

```bash
# Format code
cargo fmt

# Lint
cargo clippy

# Check for security issues
cargo audit
```

## Global Options

| Option | Short | Description |
|--------|-------|-------------|
| `--output` | `-o` | Output format: json, json-pretty, table, csv |
| `--profile` | `-p` | Use specific auth profile |
| `--quiet` | `-q` | Suppress non-essential output |
| `--verbose` | `-v` | Enable debug output |
| `--no-cache` | | Bypass caching |
| `--dry-run` | | Preview without executing |
| `--help-json` | | Output help as JSON (for LLM agents) |

## Exit Codes

| Code | Name | Description |
|------|------|-------------|
| 0 | Success | Command completed successfully |
| 1 | GeneralError | Unspecified error |
| 2 | ConfigurationError | Config file or profile issues |
| 3 | AuthenticationError | Token invalid or missing |
| 4 | AuthorizationError | Insufficient permissions |
| 5 | ValidationError | Invalid input or arguments |
| 6 | NotFoundError | Resource not found |
| 7 | RateLimitError | API rate limit exceeded |
| 8 | ServerError | HubSpot server error |
| 9 | NetworkError | Connection issues |
| 10 | TimeoutError | Request timed out |

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Links

- [Documentation](https://yourusername.github.io/hubspot-cli/)
- [HubSpot API Docs](https://developers.hubspot.com/docs/api/overview)
- [Issue Tracker](https://github.com/yourusername/hubspot-cli/issues)
