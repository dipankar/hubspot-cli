# Commands Overview

hubspot-cli organizes commands into domains, each focused on a specific area of the HubSpot API.

## Command Structure

```
hubspot <domain> <object> <action> [options]
```

## Available Domains

### [Auth](auth.md)

Authentication management commands.

```bash
hubspot auth status    # Check authentication status
hubspot auth token     # Manage access token
hubspot auth logout    # Clear credentials
```

### [CRM](crm/index.md)

Customer Relationship Management operations for contacts, companies, deals, and more.

```bash
hubspot crm contacts list      # List contacts
hubspot crm companies get 123  # Get a company
hubspot crm deals create       # Create a deal
```

### [Discover](discover.md)

API discovery commands to explore available objects, properties, and capabilities.

```bash
hubspot discover objects              # List CRM object types
hubspot discover properties contacts  # List contact properties
hubspot discover rate-limits          # Check rate limit status
```

### [Config](config.md)

Configuration management commands.

```bash
hubspot config show        # Display current config
hubspot config init        # Initialize config file
hubspot config clear-cache # Clear cache
```

## Global Options

These options apply to all commands:

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--output` | `-o` | Output format: `json`, `json-pretty`, `table`, `csv` | `json` |
| `--profile` | `-p` | Use specific auth profile | `default` |
| `--quiet` | `-q` | Suppress non-essential output | `false` |
| `--verbose` | `-v` | Enable debug output | `false` |
| `--no-cache` | | Bypass caching | `false` |
| `--dry-run` | | Preview without executing | `false` |
| `--help-json` | | Output help as JSON | `false` |

## Getting Help

### Standard Help

```bash
hubspot --help
hubspot crm --help
hubspot crm contacts --help
hubspot crm contacts list --help
```

### JSON Help (for LLM Agents)

```bash
hubspot --help-json
hubspot crm contacts --help-json
```

This outputs help information in a structured JSON format that LLM agents can parse.
