# Troubleshooting

Common issues and solutions for hubspot-cli.

## Quick Diagnostics

Run these commands to diagnose issues:

```bash
# Check version
hubspot --version

# Check authentication
hubspot auth status

# Check configuration
hubspot config show

# Check rate limits
hubspot discover rate-limits

# View paths
hubspot config path
```

## Common Issues

### Authentication

- [No credentials configured](#no-credentials)
- [Invalid or expired token](#invalid-token)
- [Insufficient permissions](#insufficient-permissions)

### API

- [Rate limit exceeded](#rate-limit)
- [Resource not found](#not-found)
- [Request timeout](#timeout)

### Configuration

- [Config file not found](#config-not-found)
- [Profile not found](#profile-not-found)

### Data

- [Stale or cached data](#stale-data)
- [Missing properties](#missing-properties)

## Sections

- **[Common Errors](common-errors.md)** - Detailed error solutions
- **[FAQ](faq.md)** - Frequently asked questions

## Getting Help

If you can't resolve an issue:

1. Check the [error codes reference](../api-reference/error-codes.md)
2. Search [GitHub Issues](https://github.com/yourusername/hubspot-cli/issues)
3. Create a new issue with:
   - Command that failed
   - Full error output (redact tokens)
   - hubspot-cli version
   - Operating system

---

## No Credentials

**Error:** `NO_CREDENTIALS - No credentials configured`

**Solutions:**

1. Set environment variable:
   ```bash
   export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"
   ```

2. Or configure in config file:
   ```toml
   [profiles.default]
   access_token_env = "HUBSPOT_ACCESS_TOKEN"
   ```

3. Verify:
   ```bash
   hubspot auth status
   ```

---

## Invalid Token

**Error:** `INVALID_TOKEN - Invalid or expired access token`

**Solutions:**

1. Generate a new token at [HubSpot Private Apps](https://app.hubspot.com/private-apps/)
2. Update your environment:
   ```bash
   export HUBSPOT_ACCESS_TOKEN="pat-na1-new-token"
   ```
3. Verify:
   ```bash
   hubspot auth status
   ```

---

## Insufficient Permissions

**Error:** `INSUFFICIENT_SCOPE - Your access token lacks required permissions`

**Solutions:**

1. Note the required scopes from the error message
2. Go to HubSpot > Settings > Integrations > Private Apps
3. Edit your app and add the missing scopes
4. Generate a new token
5. Update your configuration

---

## Rate Limit

**Error:** `RATE_LIMIT_EXCEEDED - API rate limit exceeded`

**Solutions:**

1. **Wait and retry:** The error includes `retry_after_seconds`
2. **Check status:**
   ```bash
   hubspot discover rate-limits
   ```
3. **Reduce calls:**
   - Use caching (`enabled = true` in config)
   - Use batch operations
   - Request only needed properties
   - Increase pagination limit

---

## Not Found

**Error:** `NOT_FOUND - Contact with id '12345' not found`

**Solutions:**

1. Verify the ID is correct
2. Check if the record was deleted
3. List records to find valid IDs:
   ```bash
   hubspot crm contacts list -l 10
   ```

---

## Timeout

**Error:** `TIMEOUT - Request timed out after 30 seconds`

**Solutions:**

1. **Retry:** Often resolves on retry
2. **Reduce data:**
   ```bash
   hubspot crm contacts list -l 10 -P email,firstname
   ```
3. **Increase timeout:**
   ```toml
   [api]
   timeout_seconds = 60
   ```
4. **Check network:** Verify connectivity to api.hubapi.com

---

## Config Not Found

**Error:** `CONFIG_NOT_FOUND - Configuration file not found`

**Solutions:**

1. Create config file:
   ```bash
   hubspot config init
   ```
2. Or use environment variables only:
   ```bash
   export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"
   ```

---

## Profile Not Found

**Error:** `PROFILE_NOT_FOUND - Profile 'production' not found`

**Solutions:**

1. Check available profiles:
   ```bash
   hubspot config show
   ```
2. Add the profile to config.toml:
   ```toml
   [profiles.production]
   access_token_env = "HUBSPOT_PROD_TOKEN"
   ```
3. Or use the correct profile name

---

## Stale Data

**Symptom:** Data doesn't reflect recent changes in HubSpot

**Solutions:**

1. Bypass cache:
   ```bash
   hubspot --no-cache crm contacts list
   ```
2. Clear cache:
   ```bash
   hubspot config clear-cache
   ```
3. Disable caching temporarily:
   ```bash
   export HUBSPOT_NO_CACHE=true
   ```

---

## Missing Properties

**Symptom:** Expected properties not in response

**Solutions:**

1. Request specific properties:
   ```bash
   hubspot crm contacts list -P email,firstname,lastname,custom_field
   ```
2. Discover available properties:
   ```bash
   hubspot discover properties contacts
   ```
3. Check property name (use internal name, not label):
   ```bash
   hubspot discover properties contacts | grep -i "phone"
   ```
