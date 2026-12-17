#!/usr/bin/env bash
set -euo pipefail
TURSO_VERSION="0.8.4"
CHEET_REPOSITORY="https://github.com/janit/cheet.git"
CHEET_COMMIT="709defdcaf888a7146c5140b6c58a07e9ddbe989"

here="$(cd "$(dirname "$0")" && pwd)"
vendor="$here/vendor"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
rm -rf "$vendor"
mkdir -p "$vendor/turso" "$vendor/cheet"
(cd "$work" && npm pack --silent "@tursodatabase/database-wasm@$TURSO_VERSION" >/dev/null)
tar xzf "$work"/tursodatabase-database-wasm-*.tgz -C "$work"
cp "$work/package/bundle/main.es.js" "$vendor/turso/turso.js"
cp "$work/package/package.json" "$vendor/turso/package.json"

git clone --quiet "$CHEET_REPOSITORY" "$work/cheet"
git -C "$work/cheet" checkout --quiet "$CHEET_COMMIT"
(cd "$work/cheet" && cargo +stable build --quiet --release --target wasm32-unknown-unknown)
cp "$work/cheet/target/wasm32-unknown-unknown/release/cheet.wasm" "$vendor/cheet/cheet.wasm"
cp "$work/cheet/js/cheet.js" "$work/cheet/js/cheet-worklet.js" "$work/cheet/LICENSE" "$vendor/cheet/"
echo "$CHEET_COMMIT" > "$vendor/cheet/COMMIT"
echo "vendor files in $vendor"
