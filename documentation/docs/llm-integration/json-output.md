# JSON Output Format

All hubspot-cli commands output structured JSON by default, designed for machine consumption.

## Response Structure

### Success Response

```json
{
  "success": true,
  "data": { ... }
}
```

### Success Response with Pagination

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
    "code": "ERROR_CODE",
    "message": "Human-readable message",
    "category": "error_category",
    "suggestions": ["Actionable suggestion"],
    "retry": { ... }
  }
}
```

## Data Formats

### Single Object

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

```json
{
  "success": true,
  "data": {
    "message": "Contact 12345 deleted"
  }
}
```

## Property Values

### String Properties

```json
{
  "email": "jane@example.com",
  "firstname": "Jane"
}
```

### Numeric Properties

Numbers are returned as strings (HubSpot API convention):

```json
{
  "numberofemployees": "150",
  "annualrevenue": "5000000"
}
```

### Date Properties

ISO 8601 format:

```json
{
  "createdate": "2024-01-15T10:30:00Z",
  "closedate": "2024-03-31"
}
```

### Enumeration Properties

Internal value (not display label):

```json
{
  "lifecyclestage": "lead",
  "dealstage": "qualifiedtobuy"
}
```

### Empty/Null Properties

Missing or null properties may be:

```json
{
  "phone": null,
  "company": ""
}
```

## Output Modes

### JSON (Default)

Compact, single-line JSON:

```bash
hubspot crm contacts list --output json
```

```json
{"success":true,"data":[...],"paging":{...}}
```

### JSON Pretty

Formatted with indentation:

```bash
hubspot crm contacts list --output json-pretty
```

```json
{
  "success": true,
  "data": [
    ...
  ],
  "paging": {
    ...
  }
}
```

### Table

Human-readable table (not JSON):

```bash
hubspot crm contacts list --output table
```

```
┌─────────┬──────────────────────┬───────────┐
│ ID      │ Email                │ Name      │
├─────────┼──────────────────────┼───────────┤
│ 12345   │ jane@example.com     │ Jane Doe  │
└─────────┴──────────────────────┴───────────┘
```

### CSV

Comma-separated values (not JSON):

```bash
hubspot crm contacts list --output csv
```

```csv
id,email,firstname,lastname
12345,jane@example.com,Jane,Doe
```

## JSON Help

Get command help in JSON format for agent parsing:

```bash
hubspot crm contacts --help-json
```

```json
{
  "name": "contacts",
  "description": "Manage HubSpot contacts",
  "subcommands": [
    {
      "name": "list",
      "description": "List contacts",
      "options": [
        {
          "name": "--limit",
          "short": "-l",
          "description": "Maximum results (above 100 pages automatically)",
          "default": "10"
        }
      ]
    }
  ]
}
```

## Parsing Tips

### Python

```python
import json
import subprocess

def run_hubspot(args):
    result = subprocess.run(
        ["hubspot"] + args,
        capture_output=True,
        text=True
    )
    return json.loads(result.stdout)

# Usage
response = run_hubspot(["crm", "contacts", "list", "-l", "5"])
if response["success"]:
    for contact in response["data"]:
        print(contact["properties"]["email"])
```

### JavaScript/Node.js

```javascript
const { execSync } = require('child_process');

function runHubspot(args) {
  const result = execSync(`hubspot ${args.join(' ')}`);
  return JSON.parse(result.toString());
}

// Usage
const response = runHubspot(['crm', 'contacts', 'list', '-l', '5']);
if (response.success) {
  response.data.forEach(contact => {
    console.log(contact.properties.email);
  });
}
```

### Bash/jq

```bash
# Get all email addresses
hubspot crm contacts list -l 100 | jq -r '.data[].properties.email'

# Check if successful
hubspot crm contacts get 12345 | jq -e '.success' && echo "Found!"

# Handle errors
result=$(hubspot crm contacts get 99999)
if echo "$result" | jq -e '.success' > /dev/null; then
  echo "Contact found"
else
  echo "Error: $(echo "$result" | jq -r '.error.message')"
fi
```
