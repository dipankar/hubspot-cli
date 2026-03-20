# Config File Reference

Complete reference for the hubspot-cli configuration file.

## File Location

| Platform | Path |
|----------|------|
| Linux | `~/.config/hubspot-cli/config.toml` |
| macOS | `~/.config/hubspot-cli/config.toml` |
| Windows | `%APPDATA%\hubspot-cli\config.toml` |

## Creating the Config File

```bash
# Create with defaults
hubspot config init

# View path
hubspot config path
```

## Complete Example

```toml
# Default profile to use when --profile is not specified
default_profile = "default"

# Output formatting settings
[output]
format = "json"           # json, json-pretty, table, csv
color = "auto"            # auto, always, never
timestamps = "iso8601"    # iso8601, unix, relative

# API connection settings
[api]
base_url = "https://api.hubapi.com"
timeout_seconds = 30
max_retries = 3
retry_delay_ms = 500
max_retry_delay_ms = 30000

# Cache settings
[cache]
enabled = true
directory = "~/.cache/hubspot-cli"  # Optional, uses system default
metadata_ttl_seconds = 3600    # 1 hour
objects_ttl_seconds = 300      # 5 minutes
search_ttl_seconds = 60        # 1 minute
rate_limit_ttl_seconds = 60    # 1 minute

# Logging settings
[logging]
level = "warn"            # trace, debug, info, warn, error
file = "~/.local/log/hubspot-cli.log"  # Optional
format = "pretty"         # pretty, json, compact

# Profile definitions
[profiles.default]
access_token_env = "HUBSPOT_ACCESS_TOKEN"

[profiles.production]
access_token_env = "HUBSPOT_PROD_TOKEN"
portal_id = "123456"
api_base_url = "https://api.hubapi.com"

[profiles.sandbox]
access_token_env = "HUBSPOT_SANDBOX_TOKEN"
portal_id = "789012"
```

## Section Reference

### Root Settings

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `default_profile` | string | `"default"` | Profile to use when not specified |

### [output]

Output formatting settings.

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `format` | string | `"json"` | Default output format |
| `color` | string | `"auto"` | Color output mode |
| `timestamps` | string | `"iso8601"` | Timestamp format |

**format values:**

- `json` - Compact JSON (single line)
- `json-pretty` - Formatted JSON with indentation
- `table` - Terminal-friendly table
- `csv` - Comma-separated values

**color values:**

- `auto` - Detect terminal capability
- `always` - Always use colors
- `never` - Never use colors

**timestamps values:**

- `iso8601` - ISO 8601 format (2024-01-15T10:30:00Z)
- `unix` - Unix timestamp (1705315800)
- `relative` - Relative time (2 hours ago)

### [api]

API connection settings.

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `base_url` | string | `"https://api.hubapi.com"` | HubSpot API base URL |
| `timeout_seconds` | integer | `30` | Request timeout |
| `max_retries` | integer | `3` | Maximum retry attempts |
| `retry_delay_ms` | integer | `500` | Initial retry delay |
| `max_retry_delay_ms` | integer | `30000` | Maximum retry delay |

### [cache]

Caching settings.

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `enabled` | boolean | `true` | Enable caching |
| `directory` | string | (system default) | Cache directory path |
| `metadata_ttl_seconds` | integer | `3600` | TTL for properties/schemas |
| `objects_ttl_seconds` | integer | `300` | TTL for CRM objects |
| `search_ttl_seconds` | integer | `60` | TTL for search results |
| `rate_limit_ttl_seconds` | integer | `60` | TTL for rate limit info |

### [logging]

Logging configuration.

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `level` | string | `"warn"` | Minimum log level |
| `file` | string | (none) | Log file path |
| `format` | string | `"pretty"` | Log output format |

**level values:** `trace`, `debug`, `info`, `warn`, `error`

**format values:**

- `pretty` - Human-readable colored output
- `json` - JSON format (for log aggregation)
- `compact` - Single-line format

### [profiles.*]

Profile-specific settings. Replace `*` with profile name.

| Key | Type | Description |
|-----|------|-------------|
| `access_token` | string | Direct token value (not recommended) |
| `access_token_env` | string | Environment variable containing token |
| `portal_id` | string | HubSpot portal/account ID |
| `api_base_url` | string | Override API base URL |

## Configuration Precedence

When the same setting is specified in multiple places, this order applies:

1. **Command-line argument**: `hubspot --output table crm contacts list`
2. **Environment variable**: `HUBSPOT_OUTPUT_FORMAT=table`
3. **Profile setting**: `[profiles.myprofile]` section
4. **Config file default**: Top-level section like `[output]`
5. **Built-in default**: Hardcoded in application

## Validation

hubspot-cli validates configuration on load. Invalid settings produce errors:

```json
{
  "success": false,
  "error": {
    "code": "CONFIG_INVALID",
    "message": "Invalid value for output.format: 'xml'",
    "suggestions": ["Valid values: json, json-pretty, table, csv"]
  }
}
```
