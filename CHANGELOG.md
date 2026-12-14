# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

Version 0.3.1 in `Cargo.toml`.

### Added
- `--all` on `list`, `search` and `owners list` follows HubSpot's paging cursors; `--limit` above 100 now pages automatically instead of being clamped to 100
- `batch-create`, `batch-update`, `batch-read` (any number of inputs, sent in chunks of 100 with a per-chunk report) and `merge`; these were previously stubs that exited 0
- `--inputs @file.json` and `--inputs -` (stdin) for batch commands
- `auth status` verifies the token against HubSpot (`--offline` to skip); `auth token --set` stores a token in the config file (mode 0600), `--set -` reads it from stdin; `auth logout` removes it
- `--dry-run` prints the exact HTTP request(s) instead of sending them, for every command that would call the API
- Error JSON includes a `hint` field; new error codes `CONFLICT`, `API_ERROR`, `INVALID_RESPONSE`, `PARTIAL_FAILURE`, `NOT_IMPLEMENTED`, `ABORTED`
- MCP: batch and merge tools, `all` and `dry_run` arguments
- `HUBSPOT_CONFIG_FILE`, `HUBSPOT_API_MAX_RETRIES`, `HUBSPOT_API_RETRY_DELAY_MS`
- Comprehensive GA readiness improvements including security hardening, expanded test coverage, and release automation
- `cargo-deny` configuration for license and security auditing
- SHA256 checksum generation for release artifacts
- `CONTRIBUTING.md` and `LICENSE` (MIT) files

### Fixed
- Creates and merges are no longer retried after a 5xx or timeout (could create duplicates); only 429 and connection failures are retried for them
- 429s from HubSpot's `DAILY` policy, or with a `Retry-After` longer than the retry cap, fail fast instead of retrying
- HTTP 409 and other 4xx responses no longer exit 9 (network error)
- `associations create` used POST with a string type ID; it now uses the v4 PUT endpoints
- `--associate` on create was silently ignored
- `search` on most objects, and `create`/`update` on products and line items, panicked in debug builds because of short-flag clashes with global `-q`/`-p`; `--query` is now `-Q` everywhere and `--price`/`--quantity` are long-only
- `HUBSPOT_ACCESS_TOKEN` now overrides a token stored in the config file; an unknown `--profile` is an error instead of silently using no credentials
- `--output table`/`csv` were ignored by list and search
- `discover rate-limits` and `discover account` return data from HubSpot instead of placeholders
- MCP advertised `crm_quotes_search` and `crm_line_items_search`, which have no CLI command, and `discover_associations` passed one object type where two are required
- `config set`, `config reset` and property create/update/delete now exit 1 with `NOT_IMPLEMENTED` instead of printing a message and exiting 0
- Version mismatch between `Cargo.toml` and `package.json`
- Potential panic in MCP tool dispatch replaced with proper error handling
- Hardcoded `retry_after_seconds` in rate-limit error responses now uses actual `Retry-After` header value
- Race condition in rate limiting where concurrent requests could bypass the governor
- Token validation strengthened to check HubSpot private app token prefixes
- Retry logic now covers transient network and connection failures

### Changed
- Errors are printed as single-line JSON in `--output json` mode (pretty in `json-pretty`, plain text in `table`/`csv`)
- Default client-side throttle is 9 requests/s with a burst of 10, to stay under HubSpot's 100 requests per 10 seconds for private apps
- `auth token --show` prints only the `pat-<region>-` prefix of a token
- The release workflow no longer publishes to npm (the `hubspot-cli` npm name belongs to another project)
- Improved secret handling to prevent credential leaks in debug output
- Rate limiter configuration is now configurable via settings

## [0.3.0] - 2024-XX-XX

### Added
- Claude Code skills integration (`skill-install` command)
- Model Context Protocol (MCP) server (`mcp serve`, `mcp install`)
- Multi-account profile support with config file management
- Smart caching layer for API responses
- Rate limiting with automatic backoff and retry
- Batch operations for contacts, companies, deals, tickets, products, quotes, line items
- Custom object CRUD and schema discovery
- Association management (create, list, delete, types)
- Pipeline and stage listing
- Property and owner listing
- CSV and table output formats
- Cross-platform builds (Linux glibc/musl, macOS x86_64/ARM64, Windows)
- npm distribution wrapper for Node.js users

### Changed
- Switched to structured JSON output as default
- Improved error responses with machine-readable codes and actionable suggestions

## [0.2.0] - 2024-XX-XX

### Added
- Expanded CRM object coverage: tickets, products, quotes, line items
- Search functionality with filter groups
- Association listing
- Pipeline listing
- Property discovery
- Owner listing
- Output format selection (JSON, pretty JSON, table)

### Fixed
- Authentication error handling and token masking
- Pagination cursor handling

## [0.1.0] - 2024-XX-XX

### Added
- Initial release with contacts, companies, and deals support
- Basic CRUD operations (list, get, create, update, delete)
- HubSpot API v3 integration
- Environment variable authentication (`HUBSPOT_ACCESS_TOKEN`)
- CLI built with Rust and Clap

[unreleased]: https://github.com/dipankar/hubspot-cli/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/dipankar/hubspot-cli/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/dipankar/hubspot-cli/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/dipankar/hubspot-cli/releases/tag/v0.1.0
