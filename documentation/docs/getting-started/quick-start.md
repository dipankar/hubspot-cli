# Quick Start

This guide walks you through the essential hubspot-cli commands to get you productive quickly.

## Prerequisites

Before continuing, make sure you have:

1. [Installed hubspot-cli](installation.md)
2. [Configured authentication](authentication.md)

## Your First Commands

### Check Authentication

Verify your token is working:

```bash
hubspot auth status
```

Expected output:
```json
{
  "success": true,
  "data": {
    "authenticated": true,
    "token_prefix": "pat-na1-***",
    "profile": "default"
  }
}
```

### List Contacts

Retrieve contacts from your HubSpot portal:

```bash
hubspot crm contacts list --limit 5
```

### Get a Specific Contact

Fetch details for a single contact by ID:

```bash
hubspot crm contacts get 12345
```

### Create a Contact

Add a new contact:

```bash
hubspot crm contacts create \
  --email "jane@example.com" \
  --firstname "Jane" \
  --lastname "Doe" \
  --company "Acme Inc"
```

### Search Contacts

Find contacts matching criteria:

```bash
hubspot crm contacts search --query "email:*@example.com"
```

### Update a Contact

Modify an existing contact:

```bash
hubspot crm contacts update 12345 \
  --properties '{"phone": "+1-555-0123"}'
```

### Delete a Contact

Remove a contact (requires confirmation):

```bash
hubspot crm contacts delete 12345 --yes
```

## Exploring the API

### Discover Available Objects

See what CRM object types are available:

```bash
hubspot discover objects
```

### List Object Properties

View available properties for an object type:

```bash
hubspot discover properties contacts
```

### Check Rate Limits

Monitor your API usage:

```bash
hubspot discover rate-limits
```

## Output Formats

### JSON (Default)

Compact, machine-readable output:

```bash
hubspot crm contacts list --output json
```

### Pretty JSON

Formatted for human readability:

```bash
hubspot crm contacts list --output json-pretty
```

### Table

Terminal-friendly table format:

```bash
hubspot crm contacts list --output table
```

### CSV

Spreadsheet-compatible output:

```bash
hubspot crm contacts list --output csv
```

## Next Steps

- Learn about [configuration options](../configuration/index.md)
- Explore [CRM commands](../commands/crm/index.md) in detail
- Set up [multiple profiles](../configuration/profiles.md) for different accounts
- Check the [LLM integration guide](../llm-integration/index.md) for automation
