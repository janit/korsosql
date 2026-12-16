#!/usr/bin/env bash
set -euo pipefail
host="${1:?usage: deploy/deploy.sh user@host [ssh options...]}"
shift
here="$(cd "$(dirname "$0")/.." && pwd)"
cd "$here"
cargo build --release --target wasm32-unknown-unknown -p korsosql-translate
[ -f site/vendor/turso/turso.js ] || site/fetch-vendor.sh
uv run --with markdown site/build.py
cargo build --release -p korsosql-server
scp "$@" target/release/korsosql-server "$host:/usr/local/bin/korsosql-server.new"
scp "$@" site/try/steissi.ksql site/try/steissi-1337.ksql deploy/korsosql.service deploy/korsosql.Caddyfile "$host:/tmp/"
ssh "$@" "$host" 'set -e
install -d -m 0755 /etc/korsosql
install -m 0644 /tmp/steissi.ksql /tmp/steissi-1337.ksql /etc/korsosql/
if [ ! -f /etc/korsosql/korsosql.env ]; then
  umask 077
  echo "KORSOSQL_WRITER_TOKEN=$(openssl rand -hex 24)" > /etc/korsosql/korsosql.env
fi
install -m 0644 /tmp/korsosql.service /etc/systemd/system/korsosql.service
mv /usr/local/bin/korsosql-server.new /usr/local/bin/korsosql-server
chmod 0755 /usr/local/bin/korsosql-server
systemctl daemon-reload
systemctl enable korsosql.service >/dev/null
systemctl restart korsosql.service
if ! cmp -s /tmp/korsosql.Caddyfile /etc/caddy/korsosql.Caddyfile; then
  install -m 0644 /tmp/korsosql.Caddyfile /etc/caddy/korsosql.Caddyfile
fi
backup="/etc/caddy/Caddyfile.pre-korsosql-$(date +%F)"
if ! grep -q "import korsosql.Caddyfile" /etc/caddy/Caddyfile; then
  cp -p /etc/caddy/Caddyfile "$backup"
  sed -i "s/^\(\s*\)import runornot.Caddyfile$/&\n\1import korsosql.Caddyfile/" /etc/caddy/Caddyfile
  grep -q "import korsosql.Caddyfile" /etc/caddy/Caddyfile || { echo "could not add the import line"; exit 1; }
fi
if ! caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile >/dev/null 2>/tmp/korsosql-caddy.err; then
  cat /tmp/korsosql-caddy.err
  [ -f "$backup" ] && cp -p "$backup" /etc/caddy/Caddyfile
  rm -f /etc/caddy/korsosql.Caddyfile
  echo "caddy config invalid: restored the previous Caddyfile, caddy not reloaded"
  exit 1
fi
systemctl reload caddy
sleep 2
systemctl is-active korsosql.service
curl -fsS -o /dev/null -w "local %{http_code}\n" http://127.0.0.1:8097/
'
