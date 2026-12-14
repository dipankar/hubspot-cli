# Pagination

hubspot-cli uses cursor-based pagination for listing and searching records.

## How Pagination Works

### Request

Use `--limit` and `--after` options:

```bash
# First page
hubspot crm contacts list --limit 50

# Subsequent pages
hubspot crm contacts list --limit 50 --after "NTAw"
```

### Response

Pagination info is in the `paging` object:

```json
{
  "success": true,
  "data": [...],
  "paging": {
    "has_more": true,
    "next_cursor": "NTAw"
  }
}
```

### Paging Fields

| Field | Type | Description |
|-------|------|-------------|
| `has_more` | boolean | More results available |
| `next_cursor` | string | Cursor for next page |
| `total` | number | Total count (search only) |

## Pagination Options

### --limit

Maximum number of records to return. HubSpot pages hold at most 100
records, so larger values are fetched across several pages automatically:

```bash
hubspot crm contacts list --limit 10    # one request
hubspot crm contacts list --limit 250   # three requests (100 + 100 + 50)
```

Default: 10. The returned `next_cursor` points at the first record not
returned, so passing it to `--after` continues without gaps or duplicates.

### --all

Follow `paging.next.after` until HubSpot reports no further page:

```bash
hubspot crm contacts list --all -P email,lifecyclestage
hubspot crm deals search --filter-groups '[...]' --all   # search stops at 10,000 results
```

`--all` is available on `list` for every object type, on `search`, and on
`crm owners list`. Requests are throttled client-side and 429 responses are
retried, so long iterations do not need their own rate-limit handling.

### --after

Cursor from previous response:

```bash
hubspot crm contacts list --after "NTAw"
```

## Complete Iteration

### Bash

```bash
#!/bin/bash

cursor=""
all_contacts="[]"

while true; do
    cmd="hubspot crm contacts list -l 100"
    if [ -n "$cursor" ]; then
        cmd="$cmd --after $cursor"
    fi

    result=$($cmd)

    # Extract data
    page_data=$(echo "$result" | jq '.data')
    all_contacts=$(echo "$all_contacts $page_data" | jq -s 'add')

    # Check for more
    has_more=$(echo "$result" | jq -r '.paging.has_more')
    if [ "$has_more" != "true" ]; then
        break
    fi

    cursor=$(echo "$result" | jq -r '.paging.next_cursor')
done

echo "$all_contacts" > all_contacts.json
echo "Total: $(echo "$all_contacts" | jq 'length')"
```

### Python

```python
import json
import subprocess

def get_all_contacts(properties=None):
    """Fetch all contacts with pagination."""
    all_contacts = []
    cursor = None

    while True:
        cmd = ["hubspot", "crm", "contacts", "list", "-l", "100"]

        if properties:
            cmd.extend(["-P", ",".join(properties)])

        if cursor:
            cmd.extend(["--after", cursor])

        result = subprocess.run(cmd, capture_output=True, text=True)
        data = json.loads(result.stdout)

        if not data["success"]:
            raise Exception(data["error"]["message"])

        all_contacts.extend(data["data"])

        paging = data.get("paging", {})
        if not paging.get("has_more"):
            break

        cursor = paging["next_cursor"]

    return all_contacts

# Usage
contacts = get_all_contacts(["email", "firstname", "lastname"])
print(f"Total contacts: {len(contacts)}")
```

### JavaScript/Node.js

```javascript
const { execSync } = require('child_process');

async function getAllContacts(properties = []) {
  const allContacts = [];
  let cursor = null;

  while (true) {
    let cmd = 'hubspot crm contacts list -l 100';

    if (properties.length) {
      cmd += ` -P ${properties.join(',')}`;
    }

    if (cursor) {
      cmd += ` --after ${cursor}`;
    }

    const result = JSON.parse(execSync(cmd).toString());

    if (!result.success) {
      throw new Error(result.error.message);
    }

    allContacts.push(...result.data);

    const paging = result.paging || {};
    if (!paging.has_more) {
      break;
    }

    cursor = paging.next_cursor;
  }

  return allContacts;
}

// Usage
getAllContacts(['email', 'firstname']).then(contacts => {
  console.log(`Total: ${contacts.length}`);
});
```

## Search Pagination

Search results also support pagination:

```bash
# First page
hubspot crm contacts search --query "company:Acme" --limit 50

# Next page
hubspot crm contacts search --query "company:Acme" --limit 50 --after "cursor..."
```

Search responses include total count:

```json
{
  "success": true,
  "data": [...],
  "paging": {
    "has_more": true,
    "next_cursor": "abc123",
    "total": 150
  }
}
```

## Best Practices

### Use Appropriate Page Size

| Use Case | Recommended Size |
|----------|-----------------|
| Interactive display | 10-25 |
| Data export | 100 |
| Search results | 25-50 |

### Handle Empty Results

```python
result = run_cmd("hubspot crm contacts list")

if not result["data"]:
    print("No contacts found")
else:
    # Process contacts
```

### Avoid Deep Pagination

For very large datasets, consider:

1. Using search with filters
2. Exporting via HubSpot UI
3. Using webhooks for real-time updates

### Rate Limit Awareness

Large iterations make many API calls. Monitor rate limits:

```python
def paginate_with_rate_check():
    contacts = []
    cursor = None

    while True:
        # Check rate limits periodically
        if len(contacts) % 500 == 0:
            limits = run_cmd("hubspot discover rate-limits")
            if (limits["data"]["headers"].get("interval_remaining") or 100) < 10:
                time.sleep(10)

        # Fetch page
        result = get_page(cursor)
        contacts.extend(result["data"])

        if not result["paging"]["has_more"]:
            break

        cursor = result["paging"]["next_cursor"]

    return contacts
```

### Parallel Pagination

For independent data types, paginate in parallel:

```bash
# Parallel in bash
hubspot crm contacts list -l 100 > contacts.json &
hubspot crm companies list -l 100 > companies.json &
hubspot crm deals list -l 100 > deals.json &
wait
```

```python
# Parallel in Python
from concurrent.futures import ThreadPoolExecutor

with ThreadPoolExecutor(max_workers=3) as executor:
    contacts_future = executor.submit(get_all_contacts)
    companies_future = executor.submit(get_all_companies)
    deals_future = executor.submit(get_all_deals)

    contacts = contacts_future.result()
    companies = companies_future.result()
    deals = deals_future.result()
```

## Limitations

- Maximum 100 records per request (larger `--limit` values page automatically)
- Search endpoints stop paging at 10,000 results
- Cursors are opaque strings (don't parse them)
- Cursors may expire after some time
