# AGENTS.md

Guidance for coding agents (and humans) working on hubspot-cli: an unofficial HubSpot CRM CLI and MCP server. The binary is `hubspot`.

## Commands

These match `.github/workflows/ci.yml` and CONTRIBUTING.md. Run them from the repository root before opening a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release --bin hubspot     # binary at target/release/hubspot
```

CI also runs `cargo audit`, `cargo deny check advisories bans licenses sources` (config in `deny.toml`), an MCP stdio smoke test (`initialize` + `tools/list` against `hubspot mcp serve`, expecting at least 40 tools) and a `skill-install --dry-run` check that expects exactly 8 skills. If you add or remove MCP tools or skills, update those checks.

Tests never call HubSpot: HTTP is mocked with `wiremock` and the binary is driven with `assert_cmd` (see `tests/common/mod.rs`, and the `hubspot()` helper in `tests/cli_tests.rs`, which points `HUBSPOT_API_BASE_URL` at an unroutable address and `HUBSPOT_CONFIG_FILE` at a missing file).

The docs site lives in `documentation/` (MkDocs).

## Layout

- `src/main.rs`: entry point, logging (stderr), command dispatch, dry-run reporting and error output
- `src/cli/`: clap definitions; `crm/` has one file per object type (contacts, companies, deals, tickets, products, quotes, line items, custom objects) plus properties, associations and pipelines in `crm/mod.rs`; also `auth/`, `config_cmd/`, `discover/`, `mcp.rs`, `skill.rs`, `global.rs` (global flags)
- `src/api/`: HTTP client with rate limiting, retries and dry-run (`client.rs`), CRM endpoints (`crm/`), shared list/paging types (`common/`)
- `src/auth/`, `src/config/`, `src/cache/`: tokens, profiles and config file, response cache
- `src/error/types.rs`: error types, error codes, exit codes and the JSON error envelope
- `src/output/`: JSON, table and CSV formatters
- `src/mcp/`: MCP server (`server.rs`), tools (`tools.rs`), client config installer (`install.rs`)
- `src/skill/` and `assets/skills/`: agent skills embedded with `include_str!` and installed by `hubspot skill-install`
- `tests/`: integration tests

## Conventions

The CLIs in this family share a contract: JSON results on stdout; errors on stderr as `{"error": {"code", "message", "hint"}}`; exit codes `0` ok, `1` general, `2` usage, `3` auth, `4` not found, `5` rate limited, `6` network; retries with backoff; `--dry-run` for writes.

hubspot-cli follows the output and error-shape parts (JSON is the default output; errors are JSON on stderr in JSON modes and `Error [CODE]: ...` text in table/CSV modes) and has `--dry-run`. Its **exit codes differ**: it uses its own 0-10 scheme (`ExitCode` in `src/error/types.rs`, documented in `documentation/docs/api-reference/exit-codes.md`). Don't change exit codes in passing: that's tracked in issue #9 and decided across all the CLIs in https://github.com/dipankar/.github/discussions/3.

Other rules (from CONTRIBUTING.md):

- Logs go to stderr only; stdout must stay parseable, and it is the MCP stdio stream in `hubspot mcp serve`.
- No `unwrap()`, `expect()` or `panic!()` on paths reachable from CLI or MCP input.
- Tokens use `secrecy::SecretString` and must never appear in logs or error messages.
- Test error paths (401, 403, 404, 429, 5xx, timeouts) as well as success.
- Conventional commit prefixes (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`).
- User-visible changes need a CHANGELOG.md entry under "Unreleased", and updates to the CLI help and the MkDocs pages.

## Don't touch

- `README.md`, the version in `Cargo.toml` and `.github/workflows/release.yml` (the maintainer handles releases).
- The npm shim files (`package.json`, `bin/`, `scripts/`): whether to remove them is being decided in https://github.com/dipankar/.github/discussions/4.
- Real credentials: never commit HubSpot tokens and never call the real API from tests.

## Picking work

Open issues labelled `agent-ready` name the files involved and say what "done" means. Find them on the roadmap board: https://github.com/users/dipankar/projects/4 (or filter this repository's issues by the `agent-ready` label). Comment on the issue to claim it, keep the pull request to one issue, and say in the PR how you tested it.

Contributing guide: [CONTRIBUTING.md](CONTRIBUTING.md) (this repository's own; the general guide for all the CLIs is https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md).
