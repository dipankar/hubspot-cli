# Installation

## Requirements

- Rust 1.75 or later (for building from source)
- A HubSpot account with API access
- A private access token from HubSpot

## Installation Methods

### From crates.io (Recommended)

The simplest way to install hubspot-cli:

```bash
cargo install hubspot-cli
```

The crate is `hubspot-cli`; it installs the `hubspot` binary. (`hubspot` on crates.io is an unrelated library, and the `hubspot-cli` package on npm is an unrelated project.)

This downloads, compiles, and installs the latest stable version.

### From Source

Clone and build from the repository:

```bash
git clone https://github.com/dipankar/hubspot-cli
cd hubspot-cli
cargo install --path .
```

For a development build without installing:

```bash
cargo build --release
./target/release/hubspot --version
```

### Pre-built Binaries

No GitHub releases have been published yet. The release workflow (`.github/workflows/release.yml`) is set up to attach binaries for Linux, macOS and Windows once a version tag is pushed. Until then, install from crates.io or from source.

## Verifying Installation

After installation, verify hubspot-cli is working:

```bash
# Check version
hubspot --version
```

Expected output:
```
hubspot 0.3.0
```

```bash
# View help
hubspot --help
```

## Updating

To update to the latest version:

```bash
# From crates.io
cargo install hubspot-cli --force

# From source
git pull
cargo install --path . --force
```

## Uninstalling

```bash
cargo uninstall hubspot
```

## Troubleshooting

### Command not found

If `hubspot` is not found after installation, ensure `~/.cargo/bin` is in your PATH:

```bash
# Add to ~/.bashrc or ~/.zshrc
export PATH="$HOME/.cargo/bin:$PATH"
```

### Compilation errors

If compilation fails, ensure you have:

1. Rust 1.75 or later: `rustup update stable`
2. A C compiler installed (required by some dependencies)
3. OpenSSL development headers (on Linux)

On Ubuntu/Debian:
```bash
sudo apt install build-essential pkg-config libssl-dev
```

On macOS:
```bash
xcode-select --install
```
