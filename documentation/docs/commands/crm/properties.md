# Properties

Manage CRM object properties (schema) in HubSpot.

Properties define the fields available on CRM objects like contacts, companies, and deals.

## Commands

### properties list

List all properties for an object type.

```bash
hubspot crm properties list <OBJECT_TYPE> [OPTIONS]
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `OBJECT_TYPE` | The object type: `contacts`, `companies`, `deals`, `tickets`, etc. |

**Options:**

| Option | Description |
|--------|-------------|
| `--type` | Filter by property type |
| `--group` | Filter by property group |
| `--custom-only` | Show only custom properties |

**Examples:**

```bash
# List all contact properties
hubspot crm properties list contacts

# List only custom properties
hubspot crm properties list contacts --custom-only

# List string properties only
hubspot crm properties list contacts --type string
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
      "field_type": "text",
      "group_name": "contactinformation",
      "description": "Contact's email address",
      "is_custom": false,
      "read_only": false,
      "hidden": false
    }
  ]
}
```

### properties get

Get details for a specific property.

```bash
hubspot crm properties get <OBJECT_TYPE> <PROPERTY_NAME>
```

**Examples:**

```bash
# Get email property details
hubspot crm properties get contacts email

# Get custom property
hubspot crm properties get contacts my_custom_field
```

**Response:**

```json
{
  "success": true,
  "data": {
    "name": "email",
    "label": "Email",
    "type": "string",
    "field_type": "text",
    "group_name": "contactinformation",
    "description": "Contact's email address",
    "is_custom": false,
    "read_only": false,
    "hidden": false,
    "options": [],
    "has_unique_value": true,
    "created_at": "2020-01-01T00:00:00Z",
    "updated_at": "2020-01-01T00:00:00Z"
  }
}
```

## Property Types

| Type | Description | Example |
|------|-------------|---------|
| `string` | Text value | Email, name |
| `number` | Numeric value | Amount, count |
| `date` | Date only | Birth date |
| `datetime` | Date and time | Created timestamp |
| `enumeration` | Selection from options | Status, stage |
| `bool` | Boolean | Yes/No |
| `phone_number` | Phone number | Contact phone |

## Field Types

| Field Type | Description |
|------------|-------------|
| `text` | Single line text |
| `textarea` | Multi-line text |
| `select` | Dropdown selection |
| `radio` | Radio buttons |
| `checkbox` | Checkboxes |
| `number` | Numeric input |
| `date` | Date picker |
| `file` | File upload |

## Property Groups

Properties are organized into groups:

| Group | Description |
|-------|-------------|
| `contactinformation` | Core contact fields |
| `companyinformation` | Core company fields |
| `dealinformation` | Core deal fields |
| `sales_properties` | Sales-related fields |
| `conversion_information` | Lead conversion data |

## Using Property Data

### Discover Available Properties

Before creating or updating records, use property discovery:

```bash
# Get all available properties
hubspot crm properties list contacts

# Check if a property exists
hubspot crm properties get contacts my_field
```

### Using Properties in Commands

Reference properties by their `name` (not `label`):

```bash
# Use 'email' not 'Email'
hubspot crm contacts list -P email,firstname,lastname

# Use 'numberofemployees' not 'Number of Employees'
hubspot crm companies list -P name,numberofemployees
```

### Property Validation

When creating/updating records, values must match property types:

```bash
# String property
--properties '{"email":"user@example.com"}'

# Number property
--properties '{"numberofemployees":"100"}'

# Date property (ISO format)
--properties '{"closedate":"2024-03-31"}'

# Enumeration (use internal value)
--properties '{"lifecyclestage":"lead"}'
```
