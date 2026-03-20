# Auth Commands

Authentication management commands for hubspot-cli.

## Commands

### auth status

Check the current authentication status.

```bash
hubspot auth status
```

**Output:**
```json
{
  "success": true,
  "data": {
    "authenticated": true,
    "token_prefix": "pat-na1-***",
    "profile": "default"
  }
}
```

### auth token

Manage the access token.

#### Show Token (Masked)

```bash
hubspot auth token --show
```

**Output:**
```json
{
  "success": true,
  "data": {
    "token": "pat-na1-****-****-****-************",
    "source": "environment"
  }
}
```

#### Set Token

```bash
hubspot auth token --set <TOKEN>
```

Or interactively:
```bash
hubspot auth token --set
# Prompts for token input
```

### auth logout

Clear stored credentials for the current profile.

```bash
hubspot auth logout
```

**Options:**

| Option | Description |
|--------|-------------|
| `--all` | Clear credentials for all profiles |

**Output:**
```json
{
  "success": true,
  "data": {
    "message": "Credentials cleared for profile 'default'"
  }
}
```

## Authentication Sources

hubspot-cli checks for credentials in this order:

1. **Command-line argument** - `--token` flag (if supported)
2. **Environment variable** - `HUBSPOT_ACCESS_TOKEN`
3. **Profile config** - Token or env var name in profile settings
4. **Config file** - Default profile settings

## Using Profiles

Switch between different HubSpot accounts:

```bash
# Use production profile
hubspot --profile production auth status

# Use sandbox profile
hubspot --profile sandbox auth status
```

See [Profiles](../configuration/profiles.md) for setting up multiple accounts.

## Error Responses

### No Credentials

```json
{
  "success": false,
  "error": {
    "code": "NO_CREDENTIALS",
    "message": "No credentials configured",
    "suggestions": [
      "Set HUBSPOT_ACCESS_TOKEN environment variable",
      "Create a private access token at https://app.hubspot.com/private-apps/"
    ]
  }
}
```

### Invalid Token

```json
{
  "success": false,
  "error": {
    "code": "INVALID_TOKEN",
    "message": "Invalid or expired access token",
    "suggestions": [
      "Generate a new private access token",
      "Run 'hubspot auth status' to check token validity"
    ]
  }
}
```
