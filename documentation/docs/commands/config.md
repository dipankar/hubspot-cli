# Config Commands

Configuration management commands for hubspot-cli.

## Commands

### config show

Display the current configuration.

```bash
hubspot config show
```

**Response:**

```json
{
  "success": true,
  "data": {
    "config_file": "~/.config/hubspot-cli/config.toml",
    "active_profile": "default",
    "settings": {
      "output": {
        "format": "json",
        "color": "auto"
      },
      "api": {
        "base_url": "https://api.hubapi.com",
        "timeout_seconds": 30
      },
      "cache": {
        "enabled": true,
        "metadata_ttl_seconds": 3600,
        "objects_ttl_seconds": 300
      }
    }
  }
}
```

### config init

Initialize a new configuration file with default settings.

```bash
hubspot config init [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--force` | Overwrite existing config file |

**Example:**

```bash
hubspot config init
```

This creates `~/.config/hubspot-cli/config.toml` with default settings.

### config path

Show configuration file and cache directory paths.

```bash
hubspot config path
```

**Response:**

```json
{
  "success": true,
  "data": {
    "config_file": "/home/user/.config/hubspot-cli/config.toml",
    "config_dir": "/home/user/.config/hubspot-cli",
    "cache_dir": "/home/user/.cache/hubspot-cli"
  }
}
```

### config get

Get a specific configuration value.

```bash
hubspot config get <KEY>
```

**Examples:**

```bash
hubspot config get output.format
hubspot config get cache.enabled
hubspot config get api.timeout_seconds
```

**Response:**

```json
{
  "success": true,
  "data": {
    "key": "output.format",
    "value": "json"
  }
}
```

### config clear-cache

Clear cached data.

```bash
hubspot config clear-cache [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--all` | Clear entire cache directory |
| `--all-accounts` | Clear cache for all accounts (default: current only) |
| `--metadata` | Clear only metadata cache (properties, schemas) |
| `--objects` | Clear only object cache (contacts, deals, etc.) |

**Examples:**

```bash
# Clear cache for current account
hubspot config clear-cache

# Clear all cached data
hubspot config clear-cache --all

# Clear only metadata cache
hubspot config clear-cache --metadata
```

**Response:**

```json
{
  "success": true,
  "data": {
    "message": "Cache cleared",
    "items_removed": 42,
    "space_freed_bytes": 1048576
  }
}
```

## Configuration File

### Location

- **Linux/macOS**: `~/.config/hubspot-cli/config.toml`
- **Windows**: `%APPDATA%\hubspot-cli\config.toml`

### Creating Manually

Create the file with your preferred settings:

```toml
default_profile = "default"

[output]
format = "json"           # json, json-pretty, table, csv
color = "auto"            # auto, always, never
timestamps = "iso8601"    # iso8601, unix, relative

[api]
base_url = "https://api.hubapi.com"
timeout_seconds = 30
max_retries = 3

[cache]
enabled = true
metadata_ttl_seconds = 3600
objects_ttl_seconds = 300
search_ttl_seconds = 60

[logging]
level = "warn"
format = "pretty"

[profiles.default]
access_token_env = "HUBSPOT_ACCESS_TOKEN"

[profiles.production]
access_token_env = "HUBSPOT_PROD_TOKEN"
portal_id = "123456"

[profiles.sandbox]
access_token_env = "HUBSPOT_SANDBOX_TOKEN"
```

## Configuration Hierarchy

Configuration values are resolved in this order (highest to lowest priority):

1. **Command-line arguments**: `--output json-pretty`
2. **Environment variables**: `HUBSPOT_OUTPUT_FORMAT=table`
3. **Profile settings**: Settings in `[profiles.name]`
4. **Config file defaults**: Top-level settings
5. **Built-in defaults**: Hardcoded fallback values

## Environment Variable Reference

| Variable | Description | Example |
|----------|-------------|---------|
| `HUBSPOT_ACCESS_TOKEN` | Access token | `pat-na1-xxx...` |
| `HUBSPOT_PROFILE` | Active profile name | `production` |
| `HUBSPOT_OUTPUT_FORMAT` | Default output format | `json-pretty` |
| `HUBSPOT_NO_CACHE` | Disable caching | `true` |
| `HUBSPOT_API_BASE_URL` | Override API base URL | `https://api.hubapi.com` |

## Cache Management

### Cache Location

- **Linux**: `~/.cache/hubspot-cli/`
- **macOS**: `~/Library/Caches/hubspot-cli/`
- **Windows**: `%LOCALAPPDATA%\hubspot-cli\cache\`

### Cache Categories

| Category | TTL | Contents |
|----------|-----|----------|
| Metadata | 1 hour | Properties, schemas, pipelines |
| Objects | 5 minutes | Contacts, companies, deals |
| Search | 1 minute | Search results |
| Rate Limits | 1 minute | Rate limit status |

### Account Isolation

Cache is isolated per account using a hash of the access token. This prevents data leakage between different HubSpot portals.

### When to Clear Cache

- After making changes in HubSpot's UI
- When switching between accounts
- If experiencing stale data issues
- Before running batch operations
