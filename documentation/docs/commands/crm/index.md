# CRM Commands

The CRM domain provides commands for managing HubSpot CRM objects including contacts, companies, deals, tickets, and more.

## Available Objects

| Object | Description | Status |
|--------|-------------|--------|
| [contacts](contacts.md) | People in your CRM | Fully implemented |
| [companies](companies.md) | Organizations | Fully implemented |
| [deals](deals.md) | Sales opportunities | Fully implemented |
| tickets | Support tickets | Planned |
| products | Product catalog | Planned |
| quotes | Sales quotes | Planned |
| [properties](properties.md) | Object schemas | Fully implemented |
| [associations](associations.md) | Object relationships | Fully implemented |

## Common Actions

All CRM objects support these standard actions:

### list

Retrieve multiple records with pagination.

```bash
hubspot crm <object> list [OPTIONS]
```

**Common Options:**

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--limit` | `-l` | Maximum results (above 100 pages automatically) | 10 |
| `--all` | | Follow cursors and return every result | |
| `--after` | | Pagination cursor | |
| `--properties` | `-P` | Properties to include | |
| `--archived` | | Include archived records | false |

### get

Retrieve a single record by ID.

```bash
hubspot crm <object> get <ID> [OPTIONS]
```

**Options:**

| Option | Short | Description |
|--------|-------|-------------|
| `--properties` | `-P` | Properties to include |

### create

Create a new record.

```bash
hubspot crm <object> create [OPTIONS]
```

Options vary by object type. Use `--help` for details.

### update

Update an existing record.

```bash
hubspot crm <object> update <ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--properties` | JSON object with properties to update |

### delete

Delete a record.

```bash
hubspot crm <object> delete <ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--yes` | Skip confirmation prompt |

### search

Search for records matching criteria.

```bash
hubspot crm <object> search [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--query` | Simple search query |
| `--filter-groups` | JSON filter groups |
| `--properties` | Properties to return |
| `--limit` | Maximum results |
| `--after` | Pagination cursor |
| `--sort` | Sort field and direction |

## Response Format

All CRM commands return a consistent JSON structure:

### Success Response

```json
{
  "success": true,
  "data": {
    "id": "12345",
    "properties": { ... },
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-16T14:22:00Z"
  }
}
```

### List Response

```json
{
  "success": true,
  "data": [ ... ],
  "paging": {
    "has_more": true,
    "next_cursor": "abc123..."
  }
}
```

### Error Response

```json
{
  "success": false,
  "error": {
    "code": "NOT_FOUND",
    "message": "Contact with id '99999' not found",
    "suggestions": [ ... ]
  }
}
```

## Examples

### List with Properties

```bash
hubspot crm contacts list -l 5 -P email,firstname,lastname
```

### Search with Filters

```bash
hubspot crm contacts search \
  --filter-groups '[{"filters":[{"propertyName":"email","operator":"CONTAINS_TOKEN","value":"@example.com"}]}]' \
  -P email,firstname
```

### Create with Properties

```bash
hubspot crm contacts create \
  --email "jane@example.com" \
  --firstname "Jane" \
  --lastname "Doe"
```

### Update Multiple Properties

```bash
hubspot crm contacts update 12345 \
  --properties '{"phone":"+1-555-0123","company":"Acme Inc"}'
```
