# Exit Codes

hubspot-cli uses standard exit codes for shell scripting and automation.

## Exit Code Reference

| Code | Name | Description |
|------|------|-------------|
| 0 | Success | Command completed successfully |
| 1 | GeneralError | Unspecified error |
| 2 | ConfigurationError | Config file or profile issues; also command-line usage errors reported by the argument parser |
| 3 | AuthenticationError | Token invalid or missing |
| 4 | AuthorizationError | Insufficient permissions |
| 5 | ValidationError | Invalid input or arguments |
| 6 | NotFoundError | Resource not found |
| 7 | RateLimitError | API rate limit exceeded |
| 8 | ServerError | HubSpot server error |
| 9 | NetworkError | Connection/network issues |
| 10 | TimeoutError | Request timed out |

## Error Code Mapping

| Exit Code | Error Codes |
|-----------|-------------|
| 0 | (success) |
| 1 | `API_ERROR` (other HTTP 4xx), `INVALID_RESPONSE`, `PARTIAL_FAILURE`, `NOT_IMPLEMENTED`, `ABORTED`, `IO_ERROR`, `CACHE_ERROR` |
| 2 | `CONFIG_NOT_FOUND`, `CONFIG_INVALID`, `CONFIG_PARSE_ERROR`, `PROFILE_NOT_FOUND` |
| 3 | `NO_CREDENTIALS`, `INVALID_TOKEN` |
| 4 | `INSUFFICIENT_SCOPE` |
| 5 | `BAD_REQUEST`, `CONFLICT`, `INVALID_ARGUMENT`, `MISSING_ARGUMENT`, `INVALID_JSON`, `INVALID_PROPERTY` |
| 6 | `NOT_FOUND` |
| 7 | `RATE_LIMIT_EXCEEDED` |
| 8 | `SERVER_ERROR` |
| 9 | `NETWORK_ERROR` |
| 10 | `TIMEOUT` |

## HTTP Status Mapping

| HTTP status | Error code | Exit code |
|-------------|------------|-----------|
| 400, 422 | `BAD_REQUEST` | 5 |
| 401 | `INVALID_TOKEN` | 3 |
| 403 | `INSUFFICIENT_SCOPE` | 4 |
| 404 | `NOT_FOUND` | 6 |
| 409 | `CONFLICT` | 5 |
| 429 | `RATE_LIMIT_EXCEEDED` | 7 |
| 5xx | `SERVER_ERROR` | 8 |
| other 4xx | `API_ERROR` | 1 |

Before an error is reported the client retries: 429 for every request (waiting for `Retry-After`; never for HubSpot's `DAILY` limit), and 502/503/504 or timeouts only for idempotent requests. Creates and merges are not repeated after an ambiguous failure.

## Partial Failures

Batch commands send inputs in chunks of 100 and try every chunk. If any input fails, the full report (with `status: "PARTIAL"` or `"FAILED"`, per-chunk results and HubSpot's per-item errors) is printed on stdout with `"success": false`, and the command exits 1 with `PARTIAL_FAILURE` on stderr. If every chunk failed for the same reason, the exit code is that error's code instead.

## Usage in Scripts

### Bash

```bash
#!/bin/bash

hubspot crm contacts get "$CONTACT_ID"
exit_code=$?

case $exit_code in
    0)
        echo "Success"
        ;;
    3)
        echo "Authentication failed - check your token"
        exit 1
        ;;
    6)
        echo "Contact not found"
        # Handle missing contact
        ;;
    7)
        echo "Rate limited - waiting..."
        sleep 60
        # Retry
        ;;
    *)
        echo "Error occurred (code: $exit_code)"
        exit 1
        ;;
esac
```

### Bash with JSON Parsing

```bash
#!/bin/bash

result=$(hubspot crm contacts get "$CONTACT_ID" 2>&1)
exit_code=$?

if [ $exit_code -eq 0 ]; then
    email=$(echo "$result" | jq -r '.data.properties.email')
    echo "Contact email: $email"
else
    error_code=$(echo "$result" | jq -r '.error.code')
    error_msg=$(echo "$result" | jq -r '.error.message')
    echo "Error: $error_code - $error_msg"
fi
```

### Makefile

```makefile
.PHONY: sync-contacts

sync-contacts:
	@hubspot crm contacts list -l 100 > contacts.json || \
		(echo "Failed to fetch contacts" && exit 1)

check-auth:
	@hubspot auth status > /dev/null 2>&1 || \
		(echo "Not authenticated" && exit 3)
```

### Python

```python
import subprocess
import sys

result = subprocess.run(
    ["hubspot", "crm", "contacts", "get", contact_id],
    capture_output=True,
    text=True
)

if result.returncode == 0:
    # Success
    data = json.loads(result.stdout)
    process_contact(data["data"])

elif result.returncode == 6:
    # Not found
    print(f"Contact {contact_id} not found")

elif result.returncode == 7:
    # Rate limited
    error = json.loads(result.stdout)
    wait = error["error"]["retry"]["retry_after_seconds"]
    time.sleep(wait)
    # Retry

elif result.returncode == 3:
    # Auth error
    print("Authentication failed")
    sys.exit(1)

else:
    # Other error
    print(f"Error (code {result.returncode}): {result.stderr}")
    sys.exit(1)
```

### GitHub Actions

```yaml
jobs:
  sync:
    runs-on: ubuntu-latest
    steps:
      - name: Check authentication
        run: |
          hubspot auth status
        env:
          HUBSPOT_ACCESS_TOKEN: ${{ secrets.HUBSPOT_TOKEN }}
        continue-on-error: false

      - name: Fetch contacts
        id: fetch
        run: |
          hubspot crm contacts list -l 100 > contacts.json
        continue-on-error: true

      - name: Handle rate limit
        if: steps.fetch.outcome == 'failure'
        run: |
          exit_code="${{ steps.fetch.outputs.exit-code }}"
          if [ "$exit_code" = "7" ]; then
            echo "Rate limited, waiting..."
            sleep 60
            hubspot crm contacts list -l 100 > contacts.json
          else
            exit 1
          fi
```

## Retryable Exit Codes

These exit codes indicate potentially transient errors:

| Code | Name | Retry Strategy |
|------|------|----------------|
| 7 | RateLimitError | Wait `retry_after_seconds` from error response |
| 8 | ServerError | Exponential backoff (30s, 60s, 120s) |
| 9 | NetworkError | Immediate retry with backoff |
| 10 | TimeoutError | Immediate retry |

### Retry Script

```bash
#!/bin/bash

max_retries=3
retry_count=0

while [ $retry_count -lt $max_retries ]; do
    hubspot crm contacts list -l 100 > contacts.json
    exit_code=$?

    case $exit_code in
        0)
            echo "Success"
            exit 0
            ;;
        7|8|9|10)
            retry_count=$((retry_count + 1))
            echo "Retrying ($retry_count/$max_retries)..."
            sleep $((retry_count * 30))
            ;;
        *)
            echo "Non-retryable error (code: $exit_code)"
            exit $exit_code
            ;;
    esac
done

echo "Max retries exceeded"
exit 1
```

## CI/CD Considerations

### Fail Fast

For critical operations, fail immediately on any error:

```bash
set -e  # Exit on any error
hubspot auth status
hubspot crm contacts list > contacts.json
```

### Graceful Degradation

For non-critical operations, continue on certain errors:

```bash
hubspot crm contacts list > contacts.json || {
    exit_code=$?
    if [ $exit_code -eq 6 ]; then
        echo "No contacts found, continuing..."
    else
        exit $exit_code
    fi
}
```
