# Installation

## Requirements

- Rust 1.75 or later (for building from source)
- A HubSpot account with API access
- A private access token from HubSpot

## Installation Methods

### From crates.io (Recommended)

The simplest way to install hubspot-cli:

```bash
cargo install hubspot
```

This downloads, compiles, and installs the latest stable version.

### From Source

Clone and build from the repository:

```bash
git clone https://github.com/yourusername/hubspot-cli
cd hubspot-cli
cargo install --path .
```

For a development build without installing:

```bash
cargo build --release
./target/release/hubspot --version
```

### Pre-built Binaries

Pre-built binaries are available on the [GitHub Releases](https://github.com/yourusername/hubspot-cli/releases) page for:

- Linux (x86_64, aarch64)
- macOS (x86_64, aarch64)
- Windows (x86_64)

Download the appropriate binary, extract it, and add it to your PATH.

## Verifying Installation

After installation, verify hubspot-cli is working:

```bash
# Check version
hubspot --version
```

Expected output:
```
hubspot 0.1.0
```

```bash
# View help
hubspot --help
```

## Updating

To update to the latest version:

```bash
# From crates.io
cargo install hubspot --force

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
