#!/usr/bin/env bash
# Builds lookout for one target and packs the release archive and its checksum.
# Used by .github/workflows/release.yml. Usage: VERSION=0.2.0 scripts/package-release.sh <target>
set -euo pipefail
target="${1:?usage: scripts/package-release.sh <target>}"
: "${VERSION:?set VERSION, for example 0.2.0}"

cargo build --release --locked --target "$target"
name="lookout-v${VERSION}-${target}"
mkdir -p "$name"
cp "target/$target/release/lookout" LICENSE README.md assets/lookout.desktop assets/icon.svg assets/icon.png "$name/"
cp -r assets/icons "$name/icons"
tar czf "$name.tar.gz" "$name"
shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256"
