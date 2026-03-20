# Error Handling

hubspot-cli provides structured error responses designed for programmatic handling by LLM agents and automation scripts.

## Error Response Structure

```json
{
  "success": false,
  "error": {
    "code": "RATE_LIMIT_EXCEEDED",
    "message": "API rate limit exceeded",
    "category": "rate_limit",
    "http_status": 429,
    "suggestions": [
      "Wait 60 seconds before retrying",
      "Use batch operations to reduce API calls"
    ],
    "retry": {
      "retryable": true,
      "retry_after_seconds": 60,
      "max_retries": 3
    }
  }
}
```

## Error Fields

| Field | Type | Description |
|-------|------|-------------|
| `code` | string | Machine-readable error code |
| `message` | string | Human-readable description |
| `category` | string | Error classification |
| `http_status` | number | HTTP status code (if applicable) |
| `suggestions` | array | Actionable resolution steps |
| `retry` | object | Retry information (if retryable) |
| `field_errors` | array | Field-level validation errors |

## Error Categories

| Category | Description | Typical Action |
|----------|-------------|----------------|
| `authentication` | Invalid or missing credentials | Re-authenticate |
| `authorization` | Insufficient permissions | Add required scopes |
| `validation` | Invalid input data | Fix input and retry |
| `not_found` | Resource doesn't exist | Check ID |
| `rate_limit` | Too many requests | Wait and retry |
| `server_error` | HubSpot server error | Retry later |
| `network_error` | Connection issues | Check network |
| `configuration_error` | Config file issues | Fix configuration |

## Common Error Codes

### Authentication Errors

| Code | HTTP | Description |
|------|------|-------------|
| `NO_CREDENTIALS` | 401 | No access token configured |
| `INVALID_TOKEN` | 401 | Token is invalid or expired |
| `INSUFFICIENT_SCOPE` | 403 | Missing required API scopes |

### API Errors

| Code | HTTP | Description |
|------|------|-------------|
| `RATE_LIMIT_EXCEEDED` | 429 | API rate limit reached |
| `NOT_FOUND` | 404 | Resource not found |
| `BAD_REQUEST` | 400 | Invalid request data |
| `SERVER_ERROR` | 5xx | HubSpot server error |
| `NETWORK_ERROR` | - | Connection failed |
| `TIMEOUT` | 408 | Request timed out |

### Validation Errors

| Code | Description |
|------|-------------|
| `INVALID_ARGUMENT` | Invalid CLI argument |
| `MISSING_ARGUMENT` | Required argument missing |
| `INVALID_JSON` | Malformed JSON input |
| `INVALID_PROPERTY` | Unknown property name |

### Configuration Errors

| Code | Description |
|------|-------------|
| `CONFIG_NOT_FOUND` | Config file missing |
| `CONFIG_INVALID` | Invalid config syntax |
| `PROFILE_NOT_FOUND` | Profile doesn't exist |

## Handling Errors

### Python Example

```python
import json
import subprocess
import time

def run_hubspot(args, max_retries=3):
    for attempt in range(max_retries):
        result = subprocess.run(
            ["hubspot"] + args,
            capture_output=True,
            text=True
        )

        response = json.loads(result.stdout)

        if response["success"]:
            return response["data"]

        error = response["error"]

        # Handle retryable errors
        if error.get("retry", {}).get("retryable"):
            wait_time = error["retry"].get("retry_after_seconds", 5)
            if attempt < max_retries - 1:
                time.sleep(wait_time)
                continue

        # Handle specific error codes
        if error["code"] == "NOT_FOUND":
            return None

        if error["code"] == "NO_CREDENTIALS":
            raise AuthenticationError(error["message"])

        raise HubspotError(error["code"], error["message"])

    raise MaxRetriesExceeded()
```

### Decision Tree

```
Error Response
│
├─ Is retry.retryable == true?
│  ├─ Yes → Wait retry_after_seconds, retry
│  └─ No → Handle based on category
│
├─ category == "authentication"
│  └─ Re-authenticate or check token
│
├─ category == "authorization"
│  └─ Check required scopes, regenerate token
│
├─ category == "validation"
│  └─ Fix input based on suggestions/field_errors
│
├─ category == "not_found"
│  └─ Resource doesn't exist, handle accordingly
│
├─ category == "rate_limit"
│  └─ Wait and retry (should be handled by retryable)
│
├─ category == "server_error"
│  └─ Wait and retry
│
└─ category == "network_error"
   └─ Check connection, retry
```

## Field-Level Errors

For validation errors, `field_errors` provides details:

```json
{
  "success": false,
  "error": {
    "code": "BAD_REQUEST",
    "message": "Invalid request data",
    "category": "validation",
    "field_errors": [
      {
        "field": "email",
        "message": "Invalid email format",
        "code": "INVALID_EMAIL"
      },
      {
        "field": "phone",
        "message": "Phone number too long",
        "code": "MAX_LENGTH"
      }
    ]
  }
}
```

## Exit Codes

hubspot-cli returns specific exit codes for scripting:

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Configuration error |
| 3 | Authentication error |
| 4 | Authorization error |
| 5 | Validation error |
| 6 | Not found error |
| 7 | Rate limit error |
| 8 | Server error |
| 9 | Network error |
| 10 | Timeout error |

Use in shell scripts:

```bash
hubspot crm contacts get 12345
case $? in
    0) echo "Success" ;;
    6) echo "Contact not found" ;;
    7) sleep 60 && retry ;;
    *) echo "Error occurred" ;;
esac
```

## Best Practices

1. **Always check `success` first** - Don't assume data exists
2. **Use `code` for logic** - Not `message` (which may change)
3. **Respect retry guidance** - Use `retry_after_seconds` when provided
4. **Log errors with context** - Include `request_id` if present
5. **Follow suggestions** - They provide actionable resolution steps
