# Discover Commands

API discovery commands help you explore HubSpot's capabilities programmatically. These are especially useful for LLM agents that need to understand available objects, properties, and API limits.

## Commands

### discover objects

List all available CRM object types.

```bash
hubspot discover objects
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "name": "contacts",
      "label": "Contacts",
      "is_custom": false
    },
    {
      "name": "companies",
      "label": "Companies",
      "is_custom": false
    },
    {
      "name": "deals",
      "label": "Deals",
      "is_custom": false
    },
    {
      "name": "tickets",
      "label": "Tickets",
      "is_custom": false
    },
    {
      "name": "p_my_custom_object",
      "label": "My Custom Object",
      "is_custom": true
    }
  ]
}
```

### discover properties

List properties for a specific object type.

```bash
hubspot discover properties <OBJECT_TYPE> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `OBJECT_TYPE` | Object type: `contacts`, `companies`, `deals`, etc. |

**Options:**

| Option | Description |
|--------|-------------|
| `--type` | Filter by property type (`string`, `number`, `date`, etc.) |
| `--group` | Filter by property group |
| `--custom-only` | Show only custom properties |

**Examples:**

```bash
# List all contact properties
hubspot discover properties contacts

# List only enumeration properties
hubspot discover properties contacts --type enumeration

# List only custom properties
hubspot discover properties deals --custom-only
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "name": "email",
      "label": "Email",
      "type": "string",
      "group_name": "contactinformation",
      "is_custom": false
    },
    {
      "name": "lifecyclestage",
      "label": "Lifecycle Stage",
      "type": "enumeration",
      "group_name": "contactinformation",
      "is_custom": false,
      "options": [
        {"value": "subscriber", "label": "Subscriber"},
        {"value": "lead", "label": "Lead"},
        {"value": "customer", "label": "Customer"}
      ]
    }
  ]
}
```

### discover associations

List available association types between two object types.

```bash
hubspot discover associations <FROM_TYPE> <TO_TYPE>
```

**Examples:**

```bash
hubspot discover associations contacts companies
hubspot discover associations deals contacts
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "id": "1",
      "label": "Primary",
      "category": "HUBSPOT_DEFINED"
    },
    {
      "id": "279",
      "label": "Previous employer",
      "category": "USER_DEFINED"
    }
  ]
}
```

### discover rate-limits

Check current API rate limit status.

```bash
hubspot discover rate-limits
```

**Response:**

```json
{
  "success": true,
  "data": {
    "daily": {
      "limit": 650000,
      "remaining": 649850,
      "reset_at": "2024-01-21T00:00:00Z"
    },
    "secondly": {
      "limit": 190,
      "remaining": 185,
      "reset_at": "2024-01-20T14:30:10Z"
    }
  }
}
```

### discover scopes

List API scopes available to your access token.

```bash
hubspot discover scopes
```

**Response:**

```json
{
  "success": true,
  "data": {
    "scopes": [
      "crm.objects.contacts.read",
      "crm.objects.contacts.write",
      "crm.objects.companies.read",
      "crm.objects.deals.read",
      "crm.schemas.read"
    ]
  }
}
```

### discover pipelines

List pipelines for an object type (deals, tickets).

```bash
hubspot discover pipelines <OBJECT_TYPE>
```

**Examples:**

```bash
hubspot discover pipelines deals
hubspot discover pipelines tickets
```

**Response:**

```json
{
  "success": true,
  "data": [
    {
      "id": "default",
      "label": "Sales Pipeline",
      "stages": [
        {"id": "appointmentscheduled", "label": "Appointment Scheduled", "display_order": 0},
        {"id": "qualifiedtobuy", "label": "Qualified To Buy", "display_order": 1},
        {"id": "closedwon", "label": "Closed Won", "display_order": 5},
        {"id": "closedlost", "label": "Closed Lost", "display_order": 6}
      ]
    }
  ]
}
```

### discover account

Show HubSpot account information.

```bash
hubspot discover account
```

**Response:**

```json
{
  "success": true,
  "data": {
    "portal_id": "123456",
    "hub_domain": "mycompany.hubspot.com",
    "company_name": "My Company",
    "time_zone": "America/New_York",
    "currency": "USD"
  }
}
```

## Use Cases

### LLM Agent Discovery

An LLM agent can use discovery commands to learn about available objects and properties before performing operations:

```bash
# 1. Discover what objects are available
hubspot discover objects

# 2. Get properties for a specific object
hubspot discover properties contacts

# 3. Understand pipeline stages before creating deals
hubspot discover pipelines deals

# 4. Check rate limits before batch operations
hubspot discover rate-limits
```

### Schema Exploration

```bash
# Find all custom properties on contacts
hubspot discover properties contacts --custom-only

# Find all enumeration fields on deals
hubspot discover properties deals --type enumeration
```

### API Capacity Planning

```bash
# Check remaining daily quota
hubspot discover rate-limits

# Verify token permissions
hubspot discover scopes
```
