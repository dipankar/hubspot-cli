# Authentication

hubspot-cli uses HubSpot Private Access Tokens for authentication. This guide explains how to create and configure your token.

## Creating a Private Access Token

1. Log in to your [HubSpot account](https://app.hubspot.com/)
2. Navigate to **Settings** > **Integrations** > **Private Apps**
3. Click **Create a private app**
4. Give your app a name (e.g., "CLI Access")
5. Under **Scopes**, select the permissions you need:
   - `crm.objects.contacts.read` - Read contacts
   - `crm.objects.contacts.write` - Create/update/delete contacts
   - `crm.objects.companies.read` - Read companies
   - `crm.objects.companies.write` - Create/update/delete companies
   - `crm.objects.deals.read` - Read deals
   - `crm.objects.deals.write` - Create/update/delete deals
   - `crm.schemas.read` - Read object schemas (for discovery)
6. Click **Create app**
7. Copy the generated access token

!!! warning "Token Security"
    Your access token provides full access to your HubSpot data based on the scopes you selected. Never share it or commit it to version control.

## Configuring Authentication

### Option 1: Environment Variable (Recommended)

Set the `HUBSPOT_ACCESS_TOKEN` environment variable:

```bash
export HUBSPOT_ACCESS_TOKEN="pat-na1-xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
```

Add this to your shell profile (`~/.bashrc`, `~/.zshrc`, etc.) for persistence.

### Option 2: Config File

Create a configuration file at `~/.config/hubspot-cli/config.toml`:

```toml
[profiles.default]
access_token_env = "HUBSPOT_ACCESS_TOKEN"
```

This tells hubspot-cli to read the token from the environment variable.

### Option 3: Store the Token in the Config File

```bash
printf %s "$TOKEN" | hubspot auth token --set -
```

This writes the token to the active profile in the config file with mode
0600. `HUBSPOT_ACCESS_TOKEN`, when set, takes precedence over it.

## Verifying Authentication

Check that authentication is working:

```bash
hubspot auth status
```

Expected output for successful authentication:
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

## Required Scopes by Command

| Command | Required Scopes |
|---------|-----------------|
| `crm contacts list/get` | `crm.objects.contacts.read` |
| `crm contacts create/update/delete` | `crm.objects.contacts.write` |
| `crm companies list/get` | `crm.objects.companies.read` |
| `crm companies create/update/delete` | `crm.objects.companies.write` |
| `crm deals list/get` | `crm.objects.deals.read` |
| `crm deals create/update/delete` | `crm.objects.deals.write` |
| `discover properties` | `crm.schemas.read` |
| `discover objects` | `crm.schemas.read` |

## Multiple Accounts

If you work with multiple HubSpot portals, use [profiles](../configuration/profiles.md) to manage separate credentials.

## Troubleshooting

### "No credentials configured"

```json
{
  "success": false,
  "error": {
    "code": "NO_CREDENTIALS",
    "message": "No credentials configured"
  }
}
```

**Solution**: Set the `HUBSPOT_ACCESS_TOKEN` environment variable or configure a profile.

### "Invalid or expired token"

```json
{
  "success": false,
  "error": {
    "code": "INVALID_TOKEN",
    "message": "Invalid or expired access token"
  }
}
```

**Solution**: Generate a new private access token in HubSpot settings.

### "Insufficient permissions"

```json
{
  "success": false,
  "error": {
    "code": "INSUFFICIENT_SCOPE",
    "message": "Your access token lacks required permissions"
  }
}
```

**Solution**: Regenerate your private access token with the required scopes.
