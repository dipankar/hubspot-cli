# Contacts

Manage contact records in HubSpot CRM.

## Commands

### contacts list

List contacts with pagination.

```bash
hubspot crm contacts list [OPTIONS]
```

**Options:**

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--limit` | `-l` | Maximum results (1-100) | 10 |
| `--after` | | Pagination cursor from previous response | |
| `--properties` | `-P` | Comma-separated properties to include | |
| `--archived` | | Include archived contacts | false |

**Examples:**

```bash
# List 10 contacts
hubspot crm contacts list

# List with specific properties
hubspot crm contacts list -P email,firstname,lastname,company

# List 50 contacts
hubspot crm contacts list -l 50

# Paginate through results
hubspot crm contacts list --after "NTAw"
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "id": "12345",
      "properties": {
        "email": "jane@example.com",
        "firstname": "Jane",
        "lastname": "Doe",
        "createdate": "2024-01-15T10:30:00Z"
      },
      "created_at": "2024-01-15T10:30:00Z",
      "updated_at": "2024-01-16T14:22:00Z"
    }
  ],
  "paging": {
    "has_more": true,
    "next_cursor": "NTAw"
  }
}
```

### contacts get

Get a single contact by ID.

```bash
hubspot crm contacts get <ID> [OPTIONS]
```

**Options:**

| Option | Short | Description |
|--------|-------|-------------|
| `--properties` | `-P` | Properties to include |

**Examples:**

```bash
# Get contact with default properties
hubspot crm contacts get 12345

# Get contact with specific properties
hubspot crm contacts get 12345 -P email,firstname,lastname,phone,company
```

**Response:**

```json
{
  "success": true,
  "data": {
    "id": "12345",
    "properties": {
      "email": "jane@example.com",
      "firstname": "Jane",
      "lastname": "Doe"
    },
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-16T14:22:00Z"
  }
}
```

### contacts create

Create a new contact.

```bash
hubspot crm contacts create [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--email` | Contact email address |
| `--firstname` | First name |
| `--lastname` | Last name |
| `--phone` | Phone number |
| `--company` | Company name |
| `--properties` | Additional properties as JSON |

**Examples:**

```bash
# Create with common fields
hubspot crm contacts create \
  --email "jane@example.com" \
  --firstname "Jane" \
  --lastname "Doe" \
  --company "Acme Inc"

# Create with custom properties
hubspot crm contacts create \
  --email "john@example.com" \
  --properties '{"firstname":"John","lastname":"Smith","jobtitle":"Engineer"}'
```

**Response:**

```json
{
  "success": true,
  "data": {
    "id": "67890",
    "properties": {
      "email": "jane@example.com",
      "firstname": "Jane",
      "lastname": "Doe"
    },
    "created_at": "2024-01-20T08:00:00Z",
    "updated_at": "2024-01-20T08:00:00Z"
  }
}
```

### contacts update

Update an existing contact.

```bash
hubspot crm contacts update <ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--properties` | JSON object with properties to update |

**Examples:**

```bash
# Update single property
hubspot crm contacts update 12345 \
  --properties '{"phone":"+1-555-0123"}'

# Update multiple properties
hubspot crm contacts update 12345 \
  --properties '{"phone":"+1-555-0123","company":"New Company","jobtitle":"Manager"}'
```

**Response:**

```json
{
  "success": true,
  "data": {
    "id": "12345",
    "properties": {
      "email": "jane@example.com",
      "phone": "+1-555-0123"
    },
    "updated_at": "2024-01-20T09:00:00Z"
  }
}
```

### contacts delete

Delete a contact.

```bash
hubspot crm contacts delete <ID> [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--yes` | Skip confirmation prompt |

**Examples:**

```bash
# Delete with confirmation
hubspot crm contacts delete 12345

# Delete without confirmation
hubspot crm contacts delete 12345 --yes
```

**Response:**

```json
{
  "success": true,
  "data": {
    "message": "Contact 12345 deleted"
  }
}
```

### contacts search

Search for contacts matching criteria.

```bash
hubspot crm contacts search [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--query` | Simple search query (searches across multiple fields) |
| `--filter-groups` | JSON filter groups for advanced filtering |
| `--properties` | Properties to return |
| `--limit` | Maximum results |
| `--after` | Pagination cursor |
| `--sort` | Sort field and direction (e.g., `createdate:desc`) |

**Examples:**

```bash
# Simple search
hubspot crm contacts search --query "jane@example.com"

# Search by email domain
hubspot crm contacts search --query "email:*@example.com"

# Advanced filter
hubspot crm contacts search \
  --filter-groups '[{"filters":[{"propertyName":"email","operator":"CONTAINS_TOKEN","value":"@example.com"}]}]' \
  --properties email,firstname,lastname \
  --limit 20

# Search with sorting
hubspot crm contacts search \
  --query "company:Acme" \
  --sort "createdate:desc"
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "id": "12345",
      "properties": {
        "email": "jane@example.com",
        "firstname": "Jane"
      }
    }
  ],
  "paging": {
    "has_more": false,
    "total": 1
  }
}
```

## Filter Operators

When using `--filter-groups`, these operators are available:

| Operator | Description | Example Value |
|----------|-------------|---------------|
| `EQ` | Equals | `"value"` |
| `NEQ` | Not equals | `"value"` |
| `LT` | Less than | `100` |
| `LTE` | Less than or equal | `100` |
| `GT` | Greater than | `100` |
| `GTE` | Greater than or equal | `100` |
| `CONTAINS_TOKEN` | Contains | `"@example"` |
| `NOT_CONTAINS_TOKEN` | Does not contain | `"@test"` |
| `HAS_PROPERTY` | Property exists | (no value needed) |
| `NOT_HAS_PROPERTY` | Property doesn't exist | (no value needed) |

## Common Properties

| Property | Description |
|----------|-------------|
| `email` | Email address |
| `firstname` | First name |
| `lastname` | Last name |
| `phone` | Phone number |
| `company` | Company name |
| `jobtitle` | Job title |
| `lifecyclestage` | Lifecycle stage |
| `createdate` | Creation timestamp |
| `lastmodifieddate` | Last modification timestamp |

Use `hubspot discover properties contacts` to see all available properties.
