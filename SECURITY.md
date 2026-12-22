# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.4.x   | :white_check_mark: |
| < 0.4.0 | :x:                |

## Reporting a Vulnerability

If you discover a security vulnerability in `hubspot-cli`, please report it privately through GitHub: **[Report a vulnerability](https://github.com/dipankar/hubspot-cli/security/advisories/new)** (Security tab → "Report a vulnerability"). Please do not open a public issue for a security problem.

Please include:
- A description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if any)

We will respond within 48 hours and aim to release a fix within 7 days for critical issues.

## Security Practices

- **Tokens are never logged**: HubSpot access tokens are handled via `secrecy::SecretString` and are never written to logs or error output.
- **Cache isolation**: Cache directories are scoped by account hash to prevent cross-account leakage.
- **No `unsafe` code**: The codebase contains zero `unsafe` blocks.
- **Dependency auditing**: `cargo-deny` and `cargo-audit` run on every CI build.
- **Minimal attack surface**: The CLI does not listen on network ports or execute user-provided code.

## Disclosure Timeline

1. **Day 0**: Vulnerability reported privately.
2. **Day 1-2**: Acknowledgment and initial assessment.
3. **Day 3-5**: Fix developed and tested.
4. **Day 6-7**: Coordinated disclosure with reporter; patch released.

## Hall of Fame

We thank the following individuals for responsibly disclosing security issues:

*(none yet — be the first!)*
