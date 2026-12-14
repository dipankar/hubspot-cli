# API Reference

Technical reference for hubspot-cli response formats, error codes, and conventions.

## Sections

- **[Response Format](response-format.md)** - JSON response structure
- **[Error Codes](error-codes.md)** - Complete error code reference
- **[Exit Codes](exit-codes.md)** - Shell exit codes
- **[Pagination](pagination.md)** - Handling paginated results

## Quick Reference

### Response Types

| Type | Success Field | Data Field |
|------|---------------|------------|
| Single object | `true` | Object |
| Object list | `true` | Array + paging |
| Operation result | `true` | Message object |
| Error | `false` | Error object |

### Common Options

| Option | Description | Example |
|--------|-------------|---------|
| `--output` | Output format | `json`, `json-pretty`, `table`, `csv` |
| `--profile` | Auth profile | `production` |
| `--no-cache` | Bypass cache | Flag |
| `--limit` | Max results (above 100 pages automatically) | `1+` |
| `--all` | Follow every paging cursor | flag |
| `--after` | Pagination cursor | `NTAw` |
| `--properties` | Fields to return | `email,firstname` |

### Error Categories

| Category | Description |
|----------|-------------|
| `authentication` | Token issues |
| `authorization` | Permission issues |
| `validation` | Invalid input |
| `not_found` | Resource missing |
| `rate_limit` | API throttling |
| `server_error` | HubSpot issues |
| `network_error` | Connection issues |

### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1-2 | Config/general error |
| 3-4 | Auth issues |
| 5 | Validation error |
| 6 | Not found |
| 7 | Rate limited |
| 8-10 | Server/network issues |
