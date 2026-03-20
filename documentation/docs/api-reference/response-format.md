# Response Format

All hubspot-cli commands return structured JSON responses following consistent patterns.

## Base Structure

Every response contains a `success` boolean:

```json
{
  "success": true | false,
  ...
}
```

## Success Responses

### Single Object

When retrieving a single record:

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
    "updated_at": "2024-01-16T14:22:00Z",
    "archived": false
  }
}
```

### Object List

When retrieving multiple records:

```json
{
  "success": true,
  "data": [
    {
      "id": "12345",
      "properties": { ... }
    },
    {
      "id": "12346",
      "properties": { ... }
    }
  ],
  "paging": {
    "has_more": true,
    "next_cursor": "NTAw"
  }
}
```

### Search Results

When searching:

```json
{
  "success": true,
  "data": [
    {
      "id": "12345",
      "properties": { ... }
    }
  ],
  "paging": {
    "has_more": false,
    "total": 1
  }
}
```

### Operation Result

For create/update/delete operations:

```json
{
  "success": true,
  "data": {
    "id": "67890",
    "properties": { ... },
    "created_at": "2024-01-20T08:00:00Z"
  }
}
```

Or for delete:

```json
{
  "success": true,
  "data": {
    "message": "Contact 12345 deleted"
  }
}
```

### Status/Info Response

For status and discovery commands:

```json
{
  "success": true,
  "data": {
    "authenticated": true,
    "profile": "default",
    "token_prefix": "pat-na1-***"
  }
}
```

## Error Response

All errors follow this structure:

```json
{
  "success": false,
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable description",
    "category": "error_category",
    "http_status": 404,
    "request_id": "abc-123",
    "suggestions": [
      "First suggestion",
      "Second suggestion"
    ],
    "docs_url": "https://developers.hubspot.com/...",
    "retry": {
      "retryable": true,
      "retry_after_seconds": 60,
      "max_retries": 3
    },
    "field_errors": [
      {
        "field": "email",
        "message": "Invalid format",
        "code": "INVALID_EMAIL"
      }
    ]
  }
}
```

### Error Fields

| Field | Type | Always Present | Description |
|-------|------|----------------|-------------|
| `code` | string | Yes | Machine-readable error code |
| `message` | string | Yes | Human-readable description |
| `category` | string | Yes | Error classification |
| `http_status` | number | No | HTTP status code |
| `request_id` | string | No | Correlation ID for support |
| `suggestions` | array | Yes | Resolution suggestions |
| `docs_url` | string | No | Relevant documentation |
| `retry` | object | No | Retry information |
| `field_errors` | array | No | Field-level errors |

## Object Structure

### CRM Object

```json
{
  "id": "12345",
  "properties": {
    "property_name": "property_value",
    ...
  },
  "created_at": "2024-01-15T10:30:00Z",
  "updated_at": "2024-01-16T14:22:00Z",
  "archived": false,
  "archived_at": null
}
```

### Property Definition

```json
{
  "name": "email",
  "label": "Email",
  "type": "string",
  "field_type": "text",
  "group_name": "contactinformation",
  "description": "Contact email address",
  "is_custom": false,
  "read_only": false,
  "hidden": false,
  "has_unique_value": true,
  "options": []
}
```

### Enumeration Property

```json
{
  "name": "lifecyclestage",
  "label": "Lifecycle Stage",
  "type": "enumeration",
  "options": [
    {"value": "subscriber", "label": "Subscriber", "display_order": 0},
    {"value": "lead", "label": "Lead", "display_order": 1},
    {"value": "customer", "label": "Customer", "display_order": 5}
  ]
}
```

## Paging Object

```json
{
  "paging": {
    "has_more": true,
    "next_cursor": "NTAw",
    "total": 150
  }
}
```

| Field | Type | Description |
|-------|------|-------------|
| `has_more` | boolean | More results available |
| `next_cursor` | string | Cursor for next page |
| `total` | number | Total count (search only) |

## Data Types

### Strings

All string values, including numbers from HubSpot:

```json
{
  "email": "user@example.com",
  "numberofemployees": "150",
  "annualrevenue": "5000000"
}
```

### Dates

ISO 8601 format:

```json
{
  "createdate": "2024-01-15T10:30:00Z",
  "closedate": "2024-03-31"
}
```

### Booleans

JSON boolean values:

```json
{
  "archived": false,
  "has_more": true
}
```

### Null Values

Absent or null properties:

```json
{
  "phone": null,
  "company": ""
}
```

### Arrays

JSON arrays:

```json
{
  "data": [...],
  "suggestions": ["First", "Second"]
}
```

## Output Modes

### json (default)

Compact single-line JSON:

```
{"success":true,"data":{...}}
```

### json-pretty

Formatted with indentation:

```json
{
  "success": true,
  "data": {
    ...
  }
}
```

### table

Human-readable table (not JSON):

```
┌─────────┬──────────────────────┐
│ ID      │ Email                │
├─────────┼──────────────────────┤
│ 12345   │ jane@example.com     │
└─────────┴──────────────────────┘
```

### csv

Comma-separated values (not JSON):

```
id,email,firstname
12345,jane@example.com,Jane
```
