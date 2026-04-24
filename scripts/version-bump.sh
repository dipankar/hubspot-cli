#!/usr/bin/env bash
set -euo pipefail

# Bump the version in both Cargo.toml and package.json, then update Cargo.lock.
# Usage: ./scripts/version-bump.sh 0.4.0

if [ $# -ne 1 ]; then
    echo "Usage: $0 <version>"
    echo "Example: $0 0.4.0"
    exit 1
fi

NEW_VERSION="$1"

echo "Bumping version to ${NEW_VERSION} ..."

# Update Cargo.toml
sed -i "s/^version = \"[^\"]*\"/version = \"${NEW_VERSION}\"/" Cargo.toml
echo "  Cargo.toml updated"

# Update package.json
sed -i "s/\"version\": \"[^\"]*\"/\"version\": \"${NEW_VERSION}\"/" package.json
echo "  package.json updated"

# Update Cargo.lock
cargo update -w 2>/dev/null || true
echo "  Cargo.lock updated"

# Validate
CARGO_VER=$(grep '^version = ' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
NPM_VER=$(grep '"version"' package.json | head -1 | sed 's/.*"\([^"]*\)".*/\1/')

if [ "${CARGO_VER}" != "${NEW_VERSION}" ] || [ "${NPM_VER}" != "${NEW_VERSION}" ]; then
    echo "ERROR: version mismatch after bump!"
    echo "  Cargo.toml: ${CARGO_VER}"
    echo "  package.json: ${NPM_VER}"
    exit 1
fi

echo "Version bumped to ${NEW_VERSION} successfully."
