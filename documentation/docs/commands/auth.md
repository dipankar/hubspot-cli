# Auth Commands

Authentication management commands for hubspot-cli.

## Commands

### auth status

Report where the token comes from and verify it with HubSpot
(`GET /account-info/v3/details`).

```bash
hubspot auth status            # verifies the token
hubspot auth status --offline  # no API call
```

**Output:**
```json
{
  "success": true,
  "data": {
    "authenticated": true,
    "auth_method": "private_access_token",
    "token_configured": true,
    "token_source": "env:HUBSPOT_ACCESS_TOKEN",
    "profile": "default",
    "verified": true,
    "account": {"portalId": 123456, "accountType": "STANDARD", "timeZone": "US/Eastern"}
  }
}
```

Exits 0 when the token works or when no token is configured
(`"authenticated": false`), and 3 (`INVALID_TOKEN`) when HubSpot rejects it.

### auth token

#### Show Token (Masked)

```bash
hubspot auth token --show
```

```json
{
  "success": true,
  "data": {
    "configured": true,
    "token": "pat-na1-****",
    "token_source": "config",
    "profile": "default"
  }
}
```

Only the non-secret `pat-<region>-` prefix is ever printed.

#### Set Token

Store a token for the active profile in the config file. The file is
written with mode 0600 (directory 0700) and existing comments are kept.

```bash
# From stdin: keeps the token out of shell history and `ps`
printf %s "$TOKEN" | hubspot auth token --set -

# Inline
hubspot auth token --set pat-na1-...

# For another profile
printf %s "$SANDBOX_TOKEN" | hubspot --profile sandbox auth token --set -
```

### auth logout

Remove the stored token for the active profile from the config file.
Environment variables are not touched; the output notes if one is still set.

```bash
hubspot auth logout
```

```json
{
  "success": true,
  "data": {
    "removed_stored_token": true,
    "profile": "default",
    "config_file": "/home/me/.config/hubspot-cli/config.toml"
  }
}
```

## Authentication Sources

For the active profile, the token is taken from:

1. **The profile's environment variable**: `access_token_env` in the
   profile, which defaults to `HUBSPOT_ACCESS_TOKEN` for the `default` profile.
2. **The profile's stored token**: `access_token` in the config file
   (written by `auth token --set`).

`--profile`/`HUBSPOT_PROFILE` must name a profile that exists in the config
file, otherwise the command fails with `PROFILE_NOT_FOUND` (exit 2).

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
