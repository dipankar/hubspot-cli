# Error Codes

Complete reference of machine-readable error codes returned by hubspot-cli.

## Authentication Errors

| Code | HTTP | Category | Description |
|------|------|----------|-------------|
| `NO_CREDENTIALS` | 401 | authentication | No access token configured |
| `INVALID_TOKEN` | 401 | authentication | Token is invalid or expired |
| `INSUFFICIENT_SCOPE` | 403 | authorization | Missing required API scopes |

### NO_CREDENTIALS

```json
{
  "code": "NO_CREDENTIALS",
  "message": "No credentials configured",
  "category": "authentication",
  "http_status": 401,
  "suggestions": [
    "Set HUBSPOT_ACCESS_TOKEN environment variable",
    "Create a private access token at https://app.hubspot.com/private-apps/"
  ]
}
```

### INVALID_TOKEN

```json
{
  "code": "INVALID_TOKEN",
  "message": "Invalid or expired access token",
  "category": "authentication",
  "http_status": 401,
  "suggestions": [
    "Generate a new private access token",
    "Run 'hubspot auth status' to check token validity"
  ]
}
```

### INSUFFICIENT_SCOPE

```json
{
  "code": "INSUFFICIENT_SCOPE",
  "message": "Your access token lacks required permissions",
  "category": "authorization",
  "http_status": 403,
  "suggestions": [
    "Required scopes: crm.objects.contacts.write",
    "Current scopes: crm.objects.contacts.read",
    "Regenerate your access token with the required scopes"
  ]
}
```

## API Errors

| Code | HTTP | Category | Description |
|------|------|----------|-------------|
| `RATE_LIMIT_EXCEEDED` | 429 | rate_limit | API rate limit reached |
| `NOT_FOUND` | 404 | not_found | Resource doesn't exist |
| `BAD_REQUEST` | 400 | validation | Invalid request data |
| `SERVER_ERROR` | 5xx | server_error | HubSpot server error |
| `NETWORK_ERROR` | - | network_error | Connection failed |
| `TIMEOUT` | 408 | network_error | Request timed out |

### RATE_LIMIT_EXCEEDED

```json
{
  "code": "RATE_LIMIT_EXCEEDED",
  "message": "API rate limit exceeded",
  "category": "rate_limit",
  "http_status": 429,
  "suggestions": [
    "Wait 60 seconds before retrying",
    "Use batch operations to reduce API calls",
    "Check rate limit status with 'hubspot discover rate-limits'"
  ],
  "retry": {
    "retryable": true,
    "retry_after_seconds": 60,
    "max_retries": 3
  }
}
```

### NOT_FOUND

```json
{
  "code": "NOT_FOUND",
  "message": "Contact with id '99999' not found",
  "category": "not_found",
  "http_status": 404,
  "suggestions": [
    "Verify the Contact ID is correct",
    "Use 'hubspot crm contacts list' to find valid IDs",
    "Check if the resource was deleted"
  ]
}
```

### BAD_REQUEST

```json
{
  "code": "BAD_REQUEST",
  "message": "Invalid request data",
  "category": "validation",
  "http_status": 400,
  "suggestions": [
    "Check the input data format",
    "Use 'hubspot discover properties contacts' to see valid properties"
  ],
  "field_errors": [
    {
      "field": "email",
      "message": "Invalid email format",
      "code": "INVALID_EMAIL"
    }
  ]
}
```

### SERVER_ERROR

```json
{
  "code": "SERVER_ERROR",
  "message": "HubSpot service temporarily unavailable",
  "category": "server_error",
  "http_status": 503,
  "request_id": "abc-123-def",
  "suggestions": [
    "Try again in a few minutes",
    "Reference correlation ID for support: abc-123-def"
  ],
  "retry": {
    "retryable": true,
    "retry_after_seconds": 30,
    "max_retries": 3
  }
}
```

### NETWORK_ERROR

```json
{
  "code": "NETWORK_ERROR",
  "message": "Failed to connect to HubSpot API",
  "category": "network_error",
  "suggestions": [
    "Check your internet connection",
    "Verify the API endpoint is accessible",
    "Check if a proxy or firewall is blocking the request"
  ],
  "retry": {
    "retryable": true,
    "retry_after_seconds": 5,
    "max_retries": 3
  }
}
```

### TIMEOUT

```json
{
  "code": "TIMEOUT",
  "message": "Request timed out after 30 seconds",
  "category": "network_error",
  "http_status": 408,
  "suggestions": [
    "Try again - the server may be slow",
    "Use pagination to reduce response size",
    "Check your network connection"
  ],
  "retry": {
    "retryable": true,
    "retry_after_seconds": 5,
    "max_retries": 3
  }
}
```

## Validation Errors

| Code | Category | Description |
|------|----------|-------------|
| `INVALID_ARGUMENT` | validation | Invalid CLI argument |
| `MISSING_ARGUMENT` | validation | Required argument missing |
| `INVALID_JSON` | validation | Malformed JSON input |
| `INVALID_PROPERTY` | validation | Unknown property name |

### INVALID_ARGUMENT

```json
{
  "code": "INVALID_ARGUMENT",
  "message": "Invalid argument 'limit': must be between 1 and 100",
  "category": "validation",
  "suggestions": [
    "Use a value between 1 and 100",
    "Provided value: '500'"
  ]
}
```

### MISSING_ARGUMENT

```json
{
  "code": "MISSING_ARGUMENT",
  "message": "Missing required argument: id",
  "category": "validation",
  "suggestions": [
    "Provide the contact ID",
    "Use --id <value> to provide this argument"
  ]
}
```

### INVALID_JSON

```json
{
  "code": "INVALID_JSON",
  "message": "Invalid JSON: expected ',' or '}' at line 2, column 15",
  "category": "validation",
  "suggestions": [
    "Verify the JSON syntax is correct",
    "Use a JSON validator to check the input"
  ]
}
```

### INVALID_PROPERTY

```json
{
  "code": "INVALID_PROPERTY",
  "message": "Invalid property: emailaddress",
  "category": "validation",
  "suggestions": [
    "Valid properties include: email, firstname, lastname, phone, company",
    "Use 'hubspot discover properties contacts' for full list"
  ]
}
```

## Configuration Errors

| Code | Category | Description |
|------|----------|-------------|
| `CONFIG_NOT_FOUND` | configuration_error | Config file missing |
| `CONFIG_INVALID` | configuration_error | Invalid config syntax |
| `CONFIG_PARSE_ERROR` | configuration_error | Failed to parse config |
| `PROFILE_NOT_FOUND` | configuration_error | Profile doesn't exist |

### CONFIG_NOT_FOUND

```json
{
  "code": "CONFIG_NOT_FOUND",
  "message": "Configuration file not found: ~/.config/hubspot-cli/config.toml",
  "category": "configuration_error",
  "suggestions": [
    "Create a config file at ~/.config/hubspot-cli/config.toml",
    "Run 'hubspot config init' to create a default configuration",
    "Set HUBSPOT_ACCESS_TOKEN environment variable"
  ]
}
```

### PROFILE_NOT_FOUND

```json
{
  "code": "PROFILE_NOT_FOUND",
  "message": "Profile 'production' not found",
  "category": "configuration_error",
  "suggestions": [
    "Run 'hubspot config show' to list available profiles",
    "Create profile 'production' in your config file"
  ]
}
```

## Cache Errors

| Code | Category | Description |
|------|----------|-------------|
| `CACHE_ERROR` | cache_error | Cache operation failed |

### CACHE_ERROR

```json
{
  "code": "CACHE_ERROR",
  "message": "Cache read error: permission denied",
  "category": "cache_error",
  "suggestions": [
    "Try using --no-cache to bypass the cache",
    "Clear the cache directory and try again"
  ],
  "retry": {
    "retryable": true,
    "retry_after_seconds": null,
    "max_retries": 1
  }
}
```

## Error Handling Matrix

| Code | Retryable | Wait | Action |
|------|-----------|------|--------|
| `NO_CREDENTIALS` | No | - | Configure token |
| `INVALID_TOKEN` | No | - | Regenerate token |
| `INSUFFICIENT_SCOPE` | No | - | Add scopes |
| `RATE_LIMIT_EXCEEDED` | Yes | retry_after | Wait and retry |
| `NOT_FOUND` | No | - | Check ID |
| `BAD_REQUEST` | No | - | Fix input |
| `SERVER_ERROR` | Yes | 30s | Wait and retry |
| `NETWORK_ERROR` | Yes | 5s | Check connection |
| `TIMEOUT` | Yes | 5s | Retry |
| `INVALID_*` | No | - | Fix input |
| `CONFIG_*` | No | - | Fix config |
| `CACHE_ERROR` | Yes | - | Use --no-cache |
