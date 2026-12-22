# Contributing to hubspot-cli

Thank you for your interest in contributing! This project is built for the AI-first era of software development, and we welcome improvements from humans and AI agents alike.

## Quick Start

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Make your changes
4. Run the full quality suite:
   ```bash
   cargo fmt --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test --all-features
   cargo audit
   ```
5. Submit a Pull Request

## Development Setup

```bash
git clone https://github.com/dipankar/hubspot-cli
cd hubspot-cli
cargo build --release
```

## Code Quality Standards

- **Formatting**: `cargo fmt` must pass
- **Linting**: `cargo clippy --all-targets --all-features -- -D warnings` must pass with zero warnings
- **Tests**: All new functionality must include tests. Run `cargo test --all-features`
- **Security**: Run `cargo audit` before submitting; zero vulnerabilities allowed
- **Documentation**: Update README, CLI help text, and MkDocs site for user-facing changes
- **Error Handling**: No `unwrap()`, `expect()`, or `panic!()` in production code paths reachable via CLI or MCP input

## Testing Guidelines

- Use `wiremock` for HTTP integration tests
- Use `assert_cmd` / `predicates` for CLI integration tests
- Use `tokio-test` for async unit tests
- Mock external APIs; do not make live network calls in tests
- Test error paths (401, 403, 404, 429, 500, timeouts) alongside success paths
- Test MCP JSON-RPC methods with structured requests/responses

## Commit Messages

Follow conventional commits where possible:
- `feat:` new feature
- `fix:` bug fix
- `docs:` documentation only
- `test:` adding or correcting tests
- `refactor:` code change that neither fixes a bug nor adds a feature
- `chore:` build process or auxiliary tool changes

## Release Process

Releases are automated via GitHub Actions:
1. Update the version in `Cargo.toml`
2. Update `CHANGELOG.md`: move the `[Unreleased]` entries into a new `## [X.Y.Z] - YYYY-MM-DD` section
3. Tag: `git tag -a vX.Y.Z -m "Release vX.Y.Z"`
4. Push tag: `git push origin vX.Y.Z`
5. The release workflow builds, tests, and publishes to GitHub Releases and crates.io. The draft release's notes are that CHANGELOG section; if the section is missing, the workflow stops before building or publishing anything.

This project is not published to npm (the `hubspot-cli` npm name belongs to another project).

## Security

- Tokens and secrets must never be logged or included in error messages
- Use `secrecy::SecretString` for credential storage
- Report security vulnerabilities privately to the maintainers

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

## Finding work

Open work for this project is on the public roadmap board: https://github.com/users/dipankar/projects/4

- `good first issue`: small and well defined, a good first contribution
- `help wanted`: the maintainer would welcome a contribution
- `agent-ready`: scoped with file pointers and acceptance criteria, suitable for a coding agent (see [AGENTS.md](AGENTS.md))

Comment on an issue to claim it before you start. If you'd like mentoring while you contribute, see the [Open Source Mentorship Programme](https://github.com/dipankar/.github/discussions/2). The general guide for all of these CLIs is at https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md.
