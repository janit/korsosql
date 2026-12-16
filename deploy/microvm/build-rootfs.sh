#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")/../.." && pwd)"
out="${1:?usage: deploy/microvm/build-rootfs.sh OUTPUT.ext4}"
cd "$here"
cargo build --release --target wasm32-unknown-unknown -p korsosql-translate
[ -f site/vendor/turso/turso.js ] || site/fetch-vendor.sh
uv run --with markdown site/build.py
cargo build --release --target x86_64-unknown-linux-musl -p korsosql-server
tree="$(mktemp -d)"
trap 'rm -rf "$tree"' EXIT
mkdir -p "$tree/etc" "$tree/seed" "$tree/dev" "$tree/proc" "$tree/sys" "$tree/tmp"
install -m 0555 target/x86_64-unknown-linux-musl/release/korsosql-server "$tree/korsosql-server"
install -m 0444 site/try/steissi.ksql site/try/steissi-1337.ksql "$tree/seed/"
install -m 0444 /usr/share/zoneinfo/Europe/Helsinki "$tree/etc/localtime"
rm -f "$out"
truncate -s 96M "$out"
mkfs.ext4 -q -F -L korsoroot -E root_owner=0:0 -d "$tree" "$out"
echo "rootfs in $out"
