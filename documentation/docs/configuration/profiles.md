# Profiles

Profiles allow you to manage multiple HubSpot accounts or configurations from a single hubspot-cli installation.

## Why Use Profiles?

- **Multiple accounts**: Work with production and sandbox portals
- **Different credentials**: Separate tokens for different permissions
- **Team environments**: Developer vs. admin access levels
- **Client work**: Manage multiple client HubSpot accounts

## Defining Profiles

Profiles are defined in the config file under `[profiles.*]` sections:

```toml
# ~/.config/hubspot-cli/config.toml

default_profile = "default"

[profiles.default]
access_token_env = "HUBSPOT_ACCESS_TOKEN"

[profiles.production]
access_token_env = "HUBSPOT_PROD_TOKEN"
portal_id = "123456"

[profiles.sandbox]
access_token_env = "HUBSPOT_SANDBOX_TOKEN"
portal_id = "789012"

[profiles.client_acme]
access_token_env = "HUBSPOT_ACME_TOKEN"
portal_id = "456789"
```

## Using Profiles

### Command-Line Selection

Use `--profile` or `-p` to select a profile:

```bash
# Use production profile
hubspot --profile production crm contacts list

# Short form
hubspot -p sandbox crm contacts list
```

### Environment Variable

Set the default profile via environment:

```bash
export HUBSPOT_PROFILE=production
hubspot crm contacts list  # Uses production profile
```

### Config File Default

Set the default in config.toml:

```toml
default_profile = "production"
```

## Profile Settings

Each profile can override these settings:

| Setting | Description |
|---------|-------------|
| `access_token` | Direct token value (not recommended) |
| `access_token_env` | Environment variable containing the token |
| `portal_id` | HubSpot portal/account ID |
| `api_base_url` | Override API base URL |

### Token Configuration

**Recommended: Environment Variable Reference**

```toml
[profiles.production]
access_token_env = "HUBSPOT_PROD_TOKEN"
```

Then set the environment variable:
```bash
export HUBSPOT_PROD_TOKEN="pat-na1-xxxxxxxx"
```

**Not Recommended: Direct Token**

```toml
[profiles.production]
access_token = "pat-na1-xxxxxxxx"  # Avoid this!
```

!!! warning "Security"
    Never commit access tokens to version control. Always use environment variable references.

## Profile Isolation

### Cache Isolation

Each profile's cache is isolated using a hash of the access token. This prevents data leakage between accounts:

```
~/.cache/hubspot-cli/
├── a1b2c3d4/  # Profile 1 cache (token hash)
└── e5f6g7h8/  # Profile 2 cache (token hash)
```

### Switching Profiles

When switching profiles, hubspot-cli automatically uses the correct cache:

```bash
# Uses production cache
hubspot -p production crm contacts list

# Uses sandbox cache
hubspot -p sandbox crm contacts list
```

## Example Setups

### Development + Production

```toml
default_profile = "development"

[profiles.development]
access_token_env = "HUBSPOT_DEV_TOKEN"

[profiles.production]
access_token_env = "HUBSPOT_PROD_TOKEN"
```

```bash
# Set up environment
export HUBSPOT_DEV_TOKEN="pat-na1-dev..."
export HUBSPOT_PROD_TOKEN="pat-na1-prod..."

# Daily work (uses development)
hubspot crm contacts list

# Deploy script (uses production)
hubspot -p production crm contacts update 123 --properties '{...}'
```

### Multiple Clients

```toml
default_profile = "internal"

[profiles.internal]
access_token_env = "HUBSPOT_INTERNAL_TOKEN"
portal_id = "123456"

[profiles.client_acme]
access_token_env = "HUBSPOT_ACME_TOKEN"
portal_id = "234567"

[profiles.client_globex]
access_token_env = "HUBSPOT_GLOBEX_TOKEN"
portal_id = "345678"
```

### CI/CD Pipeline

```toml
[profiles.ci]
access_token_env = "HUBSPOT_CI_TOKEN"  # Set in CI secrets

[profiles.staging]
access_token_env = "HUBSPOT_STAGING_TOKEN"

[profiles.production]
access_token_env = "HUBSPOT_PRODUCTION_TOKEN"
```

## Verifying Profile

Check which profile is active:

```bash
hubspot auth status
```

```json
{
  "success": true,
  "data": {
    "authenticated": true,
    "profile": "production",
    "token_prefix": "pat-na1-***"
  }
}
```

## Troubleshooting

### Profile Not Found

```json
{
  "success": false,
  "error": {
    "code": "PROFILE_NOT_FOUND",
    "message": "Profile 'staging' not found"
  }
}
```

**Solution**: Check the profile name in your config file.

### Missing Token

```json
{
  "success": false,
  "error": {
    "code": "NO_CREDENTIALS",
    "message": "No credentials configured for profile 'production'"
  }
}
```

**Solution**: Set the environment variable referenced in `access_token_env`.
