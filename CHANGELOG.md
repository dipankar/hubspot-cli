# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Comprehensive GA readiness improvements including security hardening, expanded test coverage, and release automation
- `cargo-deny` configuration for license and security auditing
- SHA256 checksum generation for release artifacts
- `CONTRIBUTING.md` and `LICENSE` (MIT) files

### Fixed
- Version mismatch between `Cargo.toml` and `package.json`
- Potential panic in MCP tool dispatch replaced with proper error handling
- Hardcoded `retry_after_seconds` in rate-limit error responses now uses actual `Retry-After` header value
- Race condition in rate limiting where concurrent requests could bypass the governor
- Token validation strengthened to check HubSpot private app token prefixes
- Retry logic now covers transient network and connection failures

### Changed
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
