# Environment Variables

hubspot-cli can be configured entirely through environment variables, making it ideal for containers, CI/CD pipelines, and automated environments.

## Variable Reference

### Authentication

| Variable | Description | Example |
|----------|-------------|---------|
| `HUBSPOT_ACCESS_TOKEN` | HubSpot private access token | `pat-na1-xxxxxxxx` |
| `HUBSPOT_PROFILE` | Active profile name | `production` |

### Output

| Variable | Description | Values |
|----------|-------------|--------|
| `HUBSPOT_OUTPUT_FORMAT` | Default output format | `json`, `json-pretty`, `table`, `csv` |
| `NO_COLOR` | Disable colored output | `1` (any value) |

### Caching

| Variable | Description | Values |
|----------|-------------|--------|
| `HUBSPOT_NO_CACHE` | Disable caching | `true`, `1` |

### API

| Variable | Description | Default |
|----------|-------------|---------|
| `HUBSPOT_API_BASE_URL` | API base URL override | `https://api.hubapi.com` |
| `HUBSPOT_TIMEOUT` | Request timeout (seconds) | `30` |

### Logging

| Variable | Description | Values |
|----------|-------------|--------|
| `HUBSPOT_LOG_LEVEL` | Log level | `trace`, `debug`, `info`, `warn`, `error` |
| `RUST_LOG` | Standard Rust logging (advanced) | `hubspot=debug` |

## Common Configurations

### Local Development

```bash
# .env or shell profile
export HUBSPOT_ACCESS_TOKEN="pat-na1-your-token"
export HUBSPOT_OUTPUT_FORMAT="json-pretty"
export HUBSPOT_LOG_LEVEL="debug"
```

### CI/CD Pipeline

```bash
# Set in CI secrets, not in code
export HUBSPOT_ACCESS_TOKEN="${HUBSPOT_TOKEN}"  # From CI secrets
export HUBSPOT_OUTPUT_FORMAT="json"
export HUBSPOT_NO_CACHE="true"
export NO_COLOR="1"
```

### Docker Container

```dockerfile
ENV HUBSPOT_OUTPUT_FORMAT=json
ENV HUBSPOT_NO_CACHE=true
ENV NO_COLOR=1
```

```bash
docker run -e HUBSPOT_ACCESS_TOKEN="$TOKEN" hubspot-cli crm contacts list
```

### Kubernetes

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: hubspot-credentials
type: Opaque
stringData:
  access-token: pat-na1-xxxxxxxx
---
apiVersion: batch/v1
kind: Job
metadata:
  name: hubspot-sync
spec:
  template:
    spec:
      containers:
      - name: hubspot-cli
        image: hubspot-cli:latest
        env:
        - name: HUBSPOT_ACCESS_TOKEN
          valueFrom:
            secretKeyRef:
              name: hubspot-credentials
              key: access-token
        - name: HUBSPOT_OUTPUT_FORMAT
          value: "json"
        - name: HUBSPOT_NO_CACHE
          value: "true"
```

### GitHub Actions

```yaml
jobs:
  sync:
    runs-on: ubuntu-latest
    env:
      HUBSPOT_ACCESS_TOKEN: ${{ secrets.HUBSPOT_TOKEN }}
      HUBSPOT_OUTPUT_FORMAT: json
      HUBSPOT_NO_CACHE: true
    steps:
      - name: Sync contacts
        run: hubspot crm contacts list > contacts.json
```

## Profile-Specific Tokens

Use different environment variables per profile:

```toml
# config.toml
[profiles.production]
access_token_env = "HUBSPOT_PROD_TOKEN"

[profiles.sandbox]
access_token_env = "HUBSPOT_SANDBOX_TOKEN"
```

```bash
# Environment
export HUBSPOT_PROD_TOKEN="pat-na1-prod..."
export HUBSPOT_SANDBOX_TOKEN="pat-na1-sandbox..."

# Usage
hubspot -p production crm contacts list
hubspot -p sandbox crm contacts list
```

## Precedence

Environment variables take precedence over config file settings but are overridden by command-line arguments:

1. **Command-line**: `hubspot --output table ...`
2. **Environment**: `HUBSPOT_OUTPUT_FORMAT=json-pretty`
3. **Config file**: `[output] format = "json"`
4. **Default**: `json`

## Loading .env Files

hubspot-cli automatically loads `.env` files from the current directory:

```bash
# .env
HUBSPOT_ACCESS_TOKEN=pat-na1-xxxxxxxx
HUBSPOT_OUTPUT_FORMAT=json-pretty
```

```bash
# Automatically loaded when running from this directory
hubspot crm contacts list
```

## Security Best Practices

1. **Never commit tokens**: Add `.env` to `.gitignore`
2. **Use CI secrets**: Store tokens in CI/CD secret management
3. **Rotate tokens**: Regularly regenerate access tokens
4. **Minimum scopes**: Request only needed permissions
5. **Audit access**: Monitor token usage in HubSpot

```bash
# .gitignore
.env
.env.*
*.env
```
