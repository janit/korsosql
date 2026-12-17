#!/usr/bin/env bash
set -euo pipefail
TURSO_VERSION="0.8.4"
CRICKET_REPOSITORY="https://github.com/janit/cricket.git"
CRICKET_COMMIT="0587f6a2b55a1d315b70ec5b49fb0be4b741b85f"

here="$(cd "$(dirname "$0")" && pwd)"
vendor="$here/vendor"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
rm -rf "$vendor"
mkdir -p "$vendor/turso" "$vendor/cricket"
(cd "$work" && npm pack --silent "@tursodatabase/database-wasm@$TURSO_VERSION" >/dev/null)
tar xzf "$work"/tursodatabase-database-wasm-*.tgz -C "$work"
cp "$work/package/bundle/main.es.js" "$vendor/turso/turso.js"
cp "$work/package/package.json" "$vendor/turso/package.json"

git clone --quiet "$CRICKET_REPOSITORY" "$work/cricket"
git -C "$work/cricket" checkout --quiet "$CRICKET_COMMIT"
(cd "$work/cricket" && cargo +stable build --quiet --release --target wasm32-unknown-unknown)
cp "$work/cricket/target/wasm32-unknown-unknown/release/cricket.wasm" "$vendor/cricket/cricket.wasm"
cp "$work/cricket/js/cricket.js" "$work/cricket/js/cricket-worklet.js" "$work/cricket/LICENSE" "$vendor/cricket/"
echo "$CRICKET_COMMIT" > "$vendor/cricket/COMMIT"
echo "vendor files in $vendor"
