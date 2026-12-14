# Getting Started

This guide will help you install hubspot-cli, configure authentication, and run your first commands.

## Prerequisites

Before you begin, you'll need:

- **Rust 1.75+** (for building from source) or access to pre-built binaries
- **A HubSpot account** with API access
- **A Private Access Token** from HubSpot

## Steps

1. **[Install hubspot-cli](installation.md)** - Get the CLI installed on your system
2. **[Set up authentication](authentication.md)** - Configure your HubSpot access token
3. **[Run your first commands](quick-start.md)** - Try out the basic operations

## Minimum Viable Setup

The fastest way to get started:

```bash
# Install
cargo install hubspot-cli

# Configure token
export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"

# Verify
hubspot auth status
```

## Next Steps

Once you're up and running, explore:

- [Configuration options](../configuration/index.md) for customizing behavior
- [CRM commands](../commands/crm/index.md) for working with contacts, companies, and deals
- [Discovery commands](../commands/discover.md) for exploring the API
