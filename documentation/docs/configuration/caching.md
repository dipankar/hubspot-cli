# Caching

hubspot-cli includes an intelligent caching system to reduce API calls and improve performance.

## How Caching Works

### Cache Location

| Platform | Path |
|----------|------|
| Linux | `~/.cache/hubspot-cli/` |
| macOS | `~/Library/Caches/hubspot-cli/` |
| Windows | `%LOCALAPPDATA%\hubspot-cli\cache\` |

### Account Isolation

Cache is isolated per account using a SHA-256 hash of the access token. This prevents data leakage between different HubSpot portals:

```
~/.cache/hubspot-cli/
├── a1b2c3d4e5f6.../  # Account 1
│   ├── metadata/
│   └── objects/
└── f6e5d4c3b2a1.../  # Account 2
    ├── metadata/
    └── objects/
```

### Cache Categories

| Category | Default TTL | Contents |
|----------|-------------|----------|
| Metadata | 1 hour | Properties, schemas, pipelines, association types |
| Objects | 5 minutes | Contacts, companies, deals, tickets |
| Search | 1 minute | Search results |
| Rate Limits | 1 minute | Rate limit status |

## Configuration

### Config File

```toml
[cache]
enabled = true
directory = "~/.cache/hubspot-cli"  # Optional
metadata_ttl_seconds = 3600    # 1 hour
objects_ttl_seconds = 300      # 5 minutes
search_ttl_seconds = 60        # 1 minute
rate_limit_ttl_seconds = 60    # 1 minute
```

### Environment Variable

Disable caching entirely:

```bash
export HUBSPOT_NO_CACHE=true
```

### Command-Line

Bypass cache for a single command:

```bash
hubspot --no-cache crm contacts list
```

## Cache Management

### Clear All Cache

```bash
hubspot config clear-cache --all
```

### Clear Current Account Cache

```bash
hubspot config clear-cache
```

### Clear All Accounts

```bash
hubspot config clear-cache --all-accounts
```

### Clear Specific Category

```bash
# Clear only metadata (properties, schemas)
hubspot config clear-cache --metadata

# Clear only objects (contacts, deals, etc.)
hubspot config clear-cache --objects
```

### View Cache Location

```bash
hubspot config path
```

## When to Use Caching

### Enable Caching When:

- Running multiple commands in succession
- Querying the same data repeatedly
- Working with properties/schemas (rarely change)
- Rate limit concerns

### Disable Caching When:

- Running in CI/CD (data freshness matters)
- Debugging data issues
- After making changes in HubSpot UI
- Running critical updates

## Cache Behavior

### Cache Hits

When cached data is available and not expired:

1. Data returned from cache
2. No API call made
3. Faster response time

### Cache Misses

When cache is empty or expired:

1. API call made
2. Response cached
3. Normal response time

### Write Operations

Create, update, and delete operations:

1. **Always bypass cache** for the API call
2. **Invalidate related cache entries**
3. Return fresh response

## TTL Strategy

### Metadata (1 hour default)

Properties, schemas, and association types rarely change. Longer TTL reduces API calls:

```toml
metadata_ttl_seconds = 3600  # 1 hour
```

### Objects (5 minutes default)

CRM objects change more frequently. Shorter TTL balances freshness and performance:

```toml
objects_ttl_seconds = 300  # 5 minutes
```

### Search Results (1 minute default)

Search results can change frequently as new records are added:

```toml
search_ttl_seconds = 60  # 1 minute
```

## Recommended Settings

### Development

```toml
[cache]
enabled = true
objects_ttl_seconds = 60   # Shorter for faster feedback
search_ttl_seconds = 30    # Very short for testing
```

### Production/Scripts

```toml
[cache]
enabled = true
metadata_ttl_seconds = 7200  # 2 hours
objects_ttl_seconds = 600    # 10 minutes
```

### CI/CD

```toml
[cache]
enabled = false  # Always fresh data
```

Or via environment:

```bash
export HUBSPOT_NO_CACHE=true
```

## Troubleshooting

### Stale Data

If you see outdated data:

```bash
# Clear cache and retry
hubspot config clear-cache
hubspot crm contacts list
```

### Cache Errors

If cache operations fail:

```bash
# Check permissions
ls -la ~/.cache/hubspot-cli/

# Clear and recreate
rm -rf ~/.cache/hubspot-cli/
hubspot crm contacts list
```

### Large Cache Size

Clean up old cache data:

```bash
# View size
du -sh ~/.cache/hubspot-cli/

# Clear all
hubspot config clear-cache --all
```
