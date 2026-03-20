# Common Errors

Detailed solutions for frequently encountered errors.

## Authentication Errors

### NO_CREDENTIALS

```json
{
  "code": "NO_CREDENTIALS",
  "message": "No credentials configured"
}
```

**Cause:** No access token is configured.

**Solutions:**

1. **Environment Variable (Recommended)**
   ```bash
   export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"
   ```

2. **Config File**
   ```toml
   # ~/.config/hubspot-cli/config.toml
   [profiles.default]
   access_token_env = "HUBSPOT_ACCESS_TOKEN"
   ```

3. **Verify**
   ```bash
   hubspot auth status
   ```

---

### INVALID_TOKEN

```json
{
  "code": "INVALID_TOKEN",
  "message": "Invalid or expired access token"
}
```

**Causes:**
- Token was revoked
- Token expired
- Token is malformed
- Wrong token for this portal

**Solutions:**

1. Generate new token at HubSpot > Settings > Integrations > Private Apps
2. Update environment:
   ```bash
   export HUBSPOT_ACCESS_TOKEN="pat-na1-new-token-here"
   ```
3. Verify:
   ```bash
   hubspot auth status
   ```

---

### INSUFFICIENT_SCOPE

```json
{
  "code": "INSUFFICIENT_SCOPE",
  "message": "Your access token lacks required permissions",
  "suggestions": [
    "Required scopes: crm.objects.contacts.write",
    "Current scopes: crm.objects.contacts.read"
  ]
}
```

**Cause:** Token doesn't have required permissions.

**Solutions:**

1. Go to HubSpot > Settings > Integrations > Private Apps
2. Select your app
3. Click "Edit scopes"
4. Add the missing scope (shown in error)
5. Save and generate a new token
6. Update your configuration

**Common Scopes:**

| Operation | Required Scope |
|-----------|---------------|
| Read contacts | `crm.objects.contacts.read` |
| Write contacts | `crm.objects.contacts.write` |
| Read companies | `crm.objects.companies.read` |
| Write companies | `crm.objects.companies.write` |
| Read schemas | `crm.schemas.read` |

---

## API Errors

### RATE_LIMIT_EXCEEDED

```json
{
  "code": "RATE_LIMIT_EXCEEDED",
  "message": "API rate limit exceeded",
  "retry": {
    "retryable": true,
    "retry_after_seconds": 60
  }
}
```

**Cause:** Too many API requests.

**Solutions:**

1. **Wait:** Respect `retry_after_seconds`
   ```bash
   sleep 60
   hubspot crm contacts list
   ```

2. **Check status:**
   ```bash
   hubspot discover rate-limits
   ```

3. **Enable caching:**
   ```toml
   [cache]
   enabled = true
   ```

4. **Reduce requests:**
   - Use larger page sizes (`--limit 100`)
   - Request only needed properties
   - Cache results in your application

---

### NOT_FOUND

```json
{
  "code": "NOT_FOUND",
  "message": "Contact with id '99999' not found"
}
```

**Causes:**
- Record was deleted
- ID is incorrect
- Wrong object type

**Solutions:**

1. Verify the ID:
   ```bash
   hubspot crm contacts list -l 5
   ```

2. Check archived records:
   ```bash
   hubspot crm contacts get 99999 --archived
   ```

3. Ensure correct object type (contact vs company)

---

### BAD_REQUEST

```json
{
  "code": "BAD_REQUEST",
  "message": "Invalid request data",
  "field_errors": [
    {"field": "email", "message": "Invalid email format"}
  ]
}
```

**Cause:** Invalid input data.

**Solutions:**

1. Check field errors in response
2. Verify property names:
   ```bash
   hubspot discover properties contacts
   ```
3. Validate JSON syntax:
   ```bash
   echo '{"email":"test@example.com"}' | jq .
   ```
4. Check required fields for object type

---

### SERVER_ERROR

```json
{
  "code": "SERVER_ERROR",
  "message": "HubSpot service temporarily unavailable",
  "http_status": 503
}
```

**Cause:** HubSpot API is experiencing issues.

**Solutions:**

1. **Wait and retry:** Usually resolves within minutes
2. **Check HubSpot status:** [status.hubspot.com](https://status.hubspot.com)
3. **Use exponential backoff:**
   ```bash
   for i in 1 2 3; do
     hubspot crm contacts list && break
     sleep $((30 * i))
   done
   ```

---

### NETWORK_ERROR

```json
{
  "code": "NETWORK_ERROR",
  "message": "Failed to connect to HubSpot API"
}
```

**Causes:**
- No internet connection
- Firewall blocking requests
- DNS resolution failure
- Proxy misconfiguration

**Solutions:**

1. Check internet connection
2. Test API access:
   ```bash
   curl -I https://api.hubapi.com
   ```
3. Check proxy settings
4. Verify firewall allows HTTPS to api.hubapi.com

---

### TIMEOUT

```json
{
  "code": "TIMEOUT",
  "message": "Request timed out after 30 seconds"
}
```

**Causes:**
- Slow network
- Large response
- HubSpot API slowness

**Solutions:**

1. **Retry:** Often works on retry
2. **Reduce data:**
   ```bash
   hubspot crm contacts list -l 10 -P email
   ```
3. **Increase timeout:**
   ```toml
   [api]
   timeout_seconds = 60
   ```

---

## Configuration Errors

### CONFIG_NOT_FOUND

```json
{
  "code": "CONFIG_NOT_FOUND",
  "message": "Configuration file not found: ~/.config/hubspot-cli/config.toml"
}
```

**Solutions:**

1. Create config file:
   ```bash
   hubspot config init
   ```

2. Or use environment variables only (no config file needed):
   ```bash
   export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"
   ```

---

### CONFIG_PARSE_ERROR

```json
{
  "code": "CONFIG_PARSE_ERROR",
  "message": "Failed to parse configuration: invalid TOML"
}
```

**Cause:** Syntax error in config.toml.

**Solutions:**

1. Validate TOML syntax:
   ```bash
   cat ~/.config/hubspot-cli/config.toml
   ```

2. Check for common issues:
   - Unquoted strings with special characters
   - Missing closing brackets
   - Duplicate keys

3. Reset to default:
   ```bash
   rm ~/.config/hubspot-cli/config.toml
   hubspot config init
   ```

---

### PROFILE_NOT_FOUND

```json
{
  "code": "PROFILE_NOT_FOUND",
  "message": "Profile 'staging' not found"
}
```

**Solutions:**

1. List available profiles:
   ```bash
   hubspot config show
   ```

2. Add the profile:
   ```toml
   [profiles.staging]
   access_token_env = "HUBSPOT_STAGING_TOKEN"
   ```

3. Or use existing profile:
   ```bash
   hubspot -p default crm contacts list
   ```

---

## Validation Errors

### INVALID_ARGUMENT

```json
{
  "code": "INVALID_ARGUMENT",
  "message": "Invalid argument 'limit': must be between 1 and 100"
}
```

**Solution:** Check argument constraints in help:
```bash
hubspot crm contacts list --help
```

---

### INVALID_JSON

```json
{
  "code": "INVALID_JSON",
  "message": "Invalid JSON: expected ',' or '}' at line 1, column 25"
}
```

**Solutions:**

1. Validate JSON:
   ```bash
   echo '{"key":"value"}' | jq .
   ```

2. Use proper quoting:
   ```bash
   # Correct
   hubspot crm contacts create --properties '{"email":"test@example.com"}'

   # Incorrect
   hubspot crm contacts create --properties "{"email":"test@example.com"}"
   ```

---

### INVALID_PROPERTY

```json
{
  "code": "INVALID_PROPERTY",
  "message": "Invalid property: emailaddress"
}
```

**Solution:** Use correct property name:
```bash
# Find correct name
hubspot discover properties contacts | grep -i email

# Use internal name (email), not label (Email Address)
hubspot crm contacts list -P email
```
