# Companies

Manage company records in HubSpot CRM.

## Commands

### companies list

List companies with pagination.

```bash
hubspot crm companies list [OPTIONS]
```

**Options:**

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--limit` | `-l` | Maximum results (1-100) | 10 |
| `--after` | | Pagination cursor | |
| `--properties` | `-P` | Properties to include | |
| `--archived` | | Include archived companies | false |

**Examples:**

```bash
# List companies
hubspot crm companies list

# List with specific properties
hubspot crm companies list -P name,domain,industry,numberofemployees
```

### companies get

Get a single company by ID.

```bash
hubspot crm companies get <ID> [OPTIONS]
```

**Options:**

| Option | Short | Description |
|--------|-------|-------------|
| `--properties` | `-P` | Properties to include |

**Examples:**

```bash
hubspot crm companies get 12345
hubspot crm companies get 12345 -P name,domain,industry
```

### companies create

Create a new company.

```bash
hubspot crm companies create [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--name` | Company name |
| `--domain` | Company website domain |
| `--properties` | Additional properties as JSON |

**Examples:**

```bash
# Create with name and domain
hubspot crm companies create \
  --name "Acme Corporation" \
  --domain "acme.com"

# Create with additional properties
hubspot crm companies create \
  --properties '{"name":"Acme Corp","domain":"acme.com","industry":"Technology","numberofemployees":"100"}'
```

### companies update

Update an existing company.

```bash
hubspot crm companies update <ID> --properties <JSON>
```

**Examples:**

```bash
hubspot crm companies update 12345 \
  --properties '{"industry":"Software","numberofemployees":"150"}'
```

### companies delete

Delete a company.

```bash
hubspot crm companies delete <ID> [--yes]
```

### companies search

Search for companies.

```bash
hubspot crm companies search [OPTIONS]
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

**Examples:**

```bash
# Search by name
hubspot crm companies search --query "Acme"

# Search by industry
hubspot crm companies search \
  --filter-groups '[{"filters":[{"propertyName":"industry","operator":"EQ","value":"Technology"}]}]'
```

## Common Properties

| Property | Description |
|----------|-------------|
| `name` | Company name |
| `domain` | Website domain |
| `industry` | Industry category |
| `numberofemployees` | Employee count |
| `annualrevenue` | Annual revenue |
| `city` | City |
| `state` | State/Region |
| `country` | Country |
| `phone` | Phone number |
| `createdate` | Creation timestamp |

Use `hubspot discover properties companies` to see all available properties.
