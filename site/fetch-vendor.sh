#!/usr/bin/env bash
set -euo pipefail
TURSO_VERSION="0.8.4"

here="$(cd "$(dirname "$0")" && pwd)"
vendor="$here/vendor"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
rm -rf "$vendor"
mkdir -p "$vendor/turso"
(cd "$work" && npm pack --silent "@tursodatabase/database-wasm@$TURSO_VERSION" >/dev/null)
tar xzf "$work"/tursodatabase-database-wasm-*.tgz -C "$work"
cp "$work/package/bundle/main.es.js" "$vendor/turso/turso.js"
cp "$work/package/package.json" "$vendor/turso/package.json"
echo "vendor files in $vendor"
