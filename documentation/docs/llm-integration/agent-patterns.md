# Agent Patterns

Common patterns for integrating hubspot-cli with LLM agents and automation systems.

## Discovery Pattern

Before performing operations, discover available capabilities:

```python
def discover_hubspot():
    """Learn what HubSpot can do."""

    # What objects exist?
    objects = run_cmd("hubspot discover objects")

    # For each object, what properties are available?
    properties = {}
    for obj in objects["data"]:
        props = run_cmd(f"hubspot discover properties {obj['name']}")
        properties[obj["name"]] = props["data"]

    return {
        "objects": objects["data"],
        "properties": properties
    }
```

### Use Case

An LLM agent can call `discover_hubspot()` to understand:
- What CRM objects exist (contacts, companies, custom objects)
- What fields are available on each object
- What values are valid for enumeration fields

## CRUD Pattern

Standard create-read-update-delete operations:

```python
class HubspotCRM:
    def __init__(self, object_type):
        self.object_type = object_type

    def list(self, limit=10, properties=None, cursor=None):
        cmd = f"hubspot crm {self.object_type} list -l {limit}"
        if properties:
            cmd += f" -P {','.join(properties)}"
        if cursor:
            cmd += f" --after {cursor}"
        return run_cmd(cmd)

    def get(self, id, properties=None):
        cmd = f"hubspot crm {self.object_type} get {id}"
        if properties:
            cmd += f" -P {','.join(properties)}"
        return run_cmd(cmd)

    def create(self, properties):
        props_json = json.dumps(properties)
        cmd = f"hubspot crm {self.object_type} create --properties '{props_json}'"
        return run_cmd(cmd)

    def update(self, id, properties):
        props_json = json.dumps(properties)
        cmd = f"hubspot crm {self.object_type} update {id} --properties '{props_json}'"
        return run_cmd(cmd)

    def delete(self, id):
        cmd = f"hubspot crm {self.object_type} delete {id} --yes"
        return run_cmd(cmd)

# Usage
contacts = HubspotCRM("contacts")
result = contacts.create({
    "email": "new@example.com",
    "firstname": "New",
    "lastname": "Contact"
})
```

## Pagination Pattern

Iterate through all records:

```python
def get_all_records(object_type, properties=None, batch_size=100):
    # Simpler: `hubspot crm <object> list --all` follows every cursor itself.
    """Fetch all records of a type."""
    all_records = []
    cursor = None

    while True:
        cmd = f"hubspot crm {object_type} list -l {batch_size}"
        if properties:
            cmd += f" -P {','.join(properties)}"
        if cursor:
            cmd += f" --after {cursor}"

        result = run_cmd(cmd)

        if not result["success"]:
            raise Exception(result["error"])

        all_records.extend(result["data"])

        paging = result.get("paging", {})
        if not paging.get("has_more"):
            break

        cursor = paging["next_cursor"]

    return all_records

# Usage
all_contacts = get_all_records("contacts", ["email", "firstname", "lastname"])
```

## Search Pattern

Find records matching criteria:

```python
def search_records(object_type, filters, properties=None):
    """Search with filters."""
    filter_groups = [{"filters": filters}]
    filter_json = json.dumps(filter_groups)

    cmd = f"hubspot crm {object_type} search --filter-groups '{filter_json}'"
    if properties:
        cmd += f" -P {','.join(properties)}"

    return run_cmd(cmd)

# Find contacts at a company
result = search_records("contacts", [
    {"propertyName": "company", "operator": "EQ", "value": "Acme Inc"}
], ["email", "firstname", "lastname"])

# Find high-value deals
result = search_records("deals", [
    {"propertyName": "amount", "operator": "GTE", "value": "50000"},
    {"propertyName": "dealstage", "operator": "NEQ", "value": "closedlost"}
], ["dealname", "amount", "dealstage"])
```

## Rate Limit Pattern

Respect API limits:

```python
import time

class RateLimitedClient:
    def __init__(self):
        self.last_check = 0
        self.remaining = 100

    def check_limits(self):
        """Check rate limit status."""
        if time.time() - self.last_check > 60:
            result = run_cmd("hubspot discover rate-limits")
            if result["success"]:
                self.remaining = result["data"]["secondly"]["remaining"]
                self.last_check = time.time()
        return self.remaining

    def run_with_backoff(self, cmd, max_retries=3):
        """Execute with automatic retry on rate limit."""
        for attempt in range(max_retries):
            # Check limits before making request
            if self.check_limits() < 10:
                time.sleep(10)  # Wait if low on quota

            result = run_cmd(cmd)

            if result["success"]:
                return result

            error = result["error"]
            if error["code"] == "RATE_LIMIT_EXCEEDED":
                wait = error.get("retry", {}).get("retry_after_seconds", 60)
                time.sleep(wait)
                continue

            raise Exception(f"{error['code']}: {error['message']}")

        raise Exception("Max retries exceeded")
```

## Batch Operation Pattern

Use the batch commands rather than looping over single updates. They take
any number of inputs, send them in chunks of 100, attempt every chunk, and
report which inputs failed:

```python
import json, subprocess

def batch_update(object_type, updates):
    """Update many records; returns (report, exit_code)."""
    proc = subprocess.run(
        ["hubspot", "crm", object_type, "batch-update", "--inputs", "-"],
        input=json.dumps(updates), capture_output=True, text=True,
    )
    report = json.loads(proc.stdout)["data"] if proc.stdout else None
    return report, proc.returncode

updates = [
    {"id": "123", "properties": {"lifecyclestage": "customer"}},
    {"id": "456", "properties": {"lifecyclestage": "customer"}},
]
report, code = batch_update("contacts", updates)
if code == 1 and report and report["status"] == "PARTIAL":
    failed = [c for c in report["chunks"] if c["status"] != "ok"]
    # each chunk has input_offset/inputs, so the failed inputs can be retried
```

`--inputs -` reads the JSON array from stdin and `--inputs @file.json`
reads it from a file, which avoids command-line length limits. Preview the
requests with `hubspot --dry-run crm contacts batch-update --inputs @file.json`.

## Error Recovery Pattern

Robust error handling:

```python
def resilient_operation(func, *args, **kwargs):
    """Execute with comprehensive error handling."""
    max_retries = kwargs.pop("max_retries", 3)

    for attempt in range(max_retries):
        try:
            result = func(*args, **kwargs)

            if result["success"]:
                return result["data"]

            error = result["error"]
            code = error["code"]

            # Non-retryable errors
            if code in ["NO_CREDENTIALS", "INVALID_TOKEN", "INSUFFICIENT_SCOPE"]:
                raise AuthError(error)

            if code in ["INVALID_ARGUMENT", "MISSING_ARGUMENT", "INVALID_JSON"]:
                raise ValidationError(error)

            if code == "NOT_FOUND":
                return None

            # Retryable errors
            if code in ["RATE_LIMIT_EXCEEDED", "SERVER_ERROR", "TIMEOUT", "NETWORK_ERROR"]:
                if attempt < max_retries - 1:
                    wait = error.get("retry", {}).get("retry_after_seconds", 5)
                    time.sleep(wait * (attempt + 1))  # Exponential backoff
                    continue

            raise HubspotError(error)

        except json.JSONDecodeError:
            if attempt < max_retries - 1:
                continue
            raise

    raise MaxRetriesExceeded()
```

## Sync Pattern

Synchronize data between systems:

```python
def sync_contacts_to_external(external_system):
    """Sync HubSpot contacts to external system."""

    # Get all contacts with relevant properties
    contacts = get_all_records("contacts", [
        "email", "firstname", "lastname", "company",
        "lifecyclestage", "lastmodifieddate"
    ])

    for contact in contacts:
        props = contact["properties"]

        # Transform to external format
        external_record = {
            "hubspot_id": contact["id"],
            "email": props.get("email"),
            "name": f"{props.get('firstname', '')} {props.get('lastname', '')}".strip(),
            "company": props.get("company"),
            "stage": props.get("lifecyclestage"),
            "updated_at": props.get("lastmodifieddate")
        }

        # Upsert to external system
        external_system.upsert("contacts", external_record)

    return len(contacts)
```
