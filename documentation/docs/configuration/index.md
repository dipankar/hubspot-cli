# Configuration

hubspot-cli is highly configurable through multiple mechanisms. This section covers all configuration options.

## Configuration Methods

hubspot-cli supports configuration through (in order of priority):

1. **Command-line arguments** - Highest priority, per-command
2. **Environment variables** - Session or system-wide settings
3. **Config file** - Persistent settings in TOML format
4. **Built-in defaults** - Fallback values

## Quick Setup

### Minimal Setup

Set your access token and start using hubspot-cli:

```bash
export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"
hubspot auth status
```

### With Config File

Create a config file for persistent settings:

```bash
hubspot config init
```

Then edit `~/.config/hubspot-cli/config.toml`:

```toml
[profiles.default]
access_token_env = "HUBSPOT_ACCESS_TOKEN"

[output]
format = "json-pretty"
```

## Configuration Sections

- **[Config File](config-file.md)** - Complete reference for config.toml
- **[Profiles](profiles.md)** - Managing multiple HubSpot accounts
- **[Environment Variables](environment.md)** - All supported env vars
- **[Caching](caching.md)** - Cache configuration and management

## Common Configurations

### Developer Setup

Optimized for local development with pretty output:

```toml
[output]
format = "json-pretty"
color = "always"

[cache]
enabled = true
objects_ttl_seconds = 60  # Shorter TTL during development

[logging]
level = "debug"
```

### CI/CD Pipeline

Optimized for automation:

```toml
[output]
format = "json"
color = "never"

[cache]
enabled = false  # Fresh data each run

[logging]
level = "warn"
```

### LLM Agent

Optimized for machine consumption:

```toml
[output]
format = "json"
color = "never"
timestamps = "iso8601"

[cache]
enabled = true

[logging]
level = "error"  # Minimize stderr noise
format = "json"
```
