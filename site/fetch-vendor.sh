#!/usr/bin/env bash
set -euo pipefail
TURSO_VERSION="0.8.4"
CRICKET_REPOSITORY="https://github.com/janit/cricket.git"
CRICKET_COMMIT="eb0c9bd05f56b8ebbd48df857c8b43edfa43ed6a"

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
