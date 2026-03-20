# FAQ

Frequently asked questions about hubspot-cli.

## General

### What is hubspot-cli?

hubspot-cli is a command-line interface for the HubSpot API, designed specifically for LLM agents and automation. It outputs structured JSON by default and provides machine-readable error codes.

### Why use hubspot-cli instead of the API directly?

- **Simpler authentication** - Just set an environment variable
- **Built-in caching** - Reduces API calls automatically
- **Rate limiting** - Prevents hitting API limits
- **Structured errors** - Consistent, actionable error responses
- **Multiple formats** - JSON, table, CSV output
- **Profile support** - Easy multi-account management

### What HubSpot editions does it support?

hubspot-cli works with all HubSpot editions (Free, Starter, Professional, Enterprise) that support API access. Some features may require higher-tier subscriptions in HubSpot.

---

## Authentication

### Where do I get an access token?

1. Go to HubSpot > Settings > Integrations > Private Apps
2. Create a new private app
3. Select required scopes
4. Copy the generated token

### How do I use multiple HubSpot accounts?

Use profiles in your config file:

```toml
[profiles.client_a]
access_token_env = "HUBSPOT_CLIENT_A_TOKEN"

[profiles.client_b]
access_token_env = "HUBSPOT_CLIENT_B_TOKEN"
```

Then specify the profile:
```bash
hubspot -p client_a crm contacts list
hubspot -p client_b crm contacts list
```

### Is my token stored securely?

hubspot-cli never stores tokens directly in files (unless you put them there). The recommended approach is storing tokens in environment variables and referencing them in the config file via `access_token_env`.

---

## Usage

### How do I see all available commands?

```bash
hubspot --help
hubspot crm --help
hubspot crm contacts --help
```

### How do I get JSON output?

JSON is the default output format. For formatted JSON:

```bash
hubspot crm contacts list --output json-pretty
```

### How do I get specific properties?

Use the `-P` or `--properties` flag:

```bash
hubspot crm contacts list -P email,firstname,lastname,company
```

### How do I search for records?

Use the search command with `--query` or `--filter-groups`:

```bash
# Simple search
hubspot crm contacts search --query "email:*@example.com"

# Advanced filter
hubspot crm contacts search --filter-groups '[{"filters":[{"propertyName":"lifecyclestage","operator":"EQ","value":"customer"}]}]'
```

### How do I handle pagination?

Check `paging.has_more` and use `--after` with the cursor:

```bash
# First page
hubspot crm contacts list -l 100

# Next page (use next_cursor from previous response)
hubspot crm contacts list -l 100 --after "NTAw"
```

---

## Configuration

### Where is the config file?

- Linux/macOS: `~/.config/hubspot-cli/config.toml`
- Windows: `%APPDATA%\hubspot-cli\config.toml`

Check with:
```bash
hubspot config path
```

### How do I create a config file?

```bash
hubspot config init
```

### Can I use hubspot-cli without a config file?

Yes! Set environment variables:

```bash
export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx"
export HUBSPOT_OUTPUT_FORMAT="json-pretty"
```

### How do I change the default output format?

In config file:
```toml
[output]
format = "json-pretty"
```

Or via environment:
```bash
export HUBSPOT_OUTPUT_FORMAT="json-pretty"
```

---

## Caching

### How does caching work?

hubspot-cli caches API responses to disk with TTL-based expiration:
- Metadata (properties, schemas): 1 hour
- Objects (contacts, deals): 5 minutes
- Search results: 1 minute

### How do I disable caching?

Per-command:
```bash
hubspot --no-cache crm contacts list
```

Globally:
```bash
export HUBSPOT_NO_CACHE=true
```

Or in config:
```toml
[cache]
enabled = false
```

### How do I clear the cache?

```bash
hubspot config clear-cache
```

### Is cache shared between accounts?

No. Cache is isolated per account using a hash of the access token.

---

## Performance

### How can I speed up bulk operations?

1. **Use larger page sizes:**
   ```bash
   hubspot crm contacts list -l 100
   ```

2. **Request only needed properties:**
   ```bash
   hubspot crm contacts list -P email,firstname
   ```

3. **Enable caching:**
   ```toml
   [cache]
   enabled = true
   ```

### Why am I getting rate limited?

HubSpot limits API requests. hubspot-cli includes client-side rate limiting, but you can still hit limits with rapid requests.

Solutions:
- Use caching
- Reduce request frequency
- Use batch operations where available

Check status:
```bash
hubspot discover rate-limits
```

---

## Troubleshooting

### Command not found

Add cargo bin to PATH:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

### Invalid JSON errors

Check your JSON syntax:
```bash
echo '{"key":"value"}' | jq .
```

Use single quotes around JSON in shell:
```bash
hubspot crm contacts create --properties '{"email":"test@example.com"}'
```

### Properties not appearing

Request them explicitly:
```bash
hubspot crm contacts list -P email,custom_field_name
```

Find the correct property name:
```bash
hubspot discover properties contacts | grep -i "field"
```

### Stale data

Bypass or clear cache:
```bash
hubspot --no-cache crm contacts list
# or
hubspot config clear-cache
```

---

## LLM Integration

### How do I use hubspot-cli with an LLM agent?

See the [LLM Integration Guide](../llm-integration/index.md). Key points:

1. Use JSON output (default)
2. Check `success` field in responses
3. Handle errors based on `error.code`
4. Use discovery commands to learn capabilities

### How do I get help in JSON format?

```bash
hubspot --help-json
hubspot crm contacts --help-json
```

### What's the best way to handle errors programmatically?

Parse the error response:
```python
result = json.loads(output)
if not result["success"]:
    code = result["error"]["code"]
    if code == "RATE_LIMIT_EXCEEDED":
        wait = result["error"]["retry"]["retry_after_seconds"]
        time.sleep(wait)
    elif code == "NOT_FOUND":
        # Handle missing resource
    else:
        raise Exception(result["error"]["message"])
```

---

## Support

### Where can I report issues?

[GitHub Issues](https://github.com/yourusername/hubspot-cli/issues)

### Where can I find HubSpot API documentation?

[HubSpot Developer Docs](https://developers.hubspot.com/docs/api/overview)
