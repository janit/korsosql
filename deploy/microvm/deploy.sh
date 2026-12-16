#!/usr/bin/env bash
set -euo pipefail
host="${1:?usage: deploy/microvm/deploy.sh user@host [ssh options...]}"
shift
here="$(cd "$(dirname "$0")/../.." && pwd)"
cache="$here/target/microvm"
firecracker_version="v1.18.0"
firecracker_sha256="1ac8eec866dd5eea14efecf6323e22b23eea24054545338a5b34bc5bca6623cd"
kernel_url="https://s3.amazonaws.com/spec.ccfc.min/firecracker-ci/v1.15/x86_64/vmlinux-6.1.155"
kernel_sha256="e20e46d0c36c55c0d1014eb20576171b3f3d922260d9f792017aeff53af3d4f2"
public_ip="${KORSOSQL_PUBLIC_IP:-37.27.49.152}"

mkdir -p "$cache"
cd "$cache"
if ! echo "$firecracker_sha256  firecracker.tgz" | sha256sum -c --quiet 2>/dev/null; then
  curl -fsSL -o firecracker.tgz "https://github.com/firecracker-microvm/firecracker/releases/download/$firecracker_version/firecracker-$firecracker_version-x86_64.tgz"
  echo "$firecracker_sha256  firecracker.tgz" | sha256sum -c --quiet
fi
tar xzf firecracker.tgz
cp "release-$firecracker_version-x86_64/firecracker-$firecracker_version-x86_64" firecracker
if ! echo "$kernel_sha256  vmlinux" | sha256sum -c --quiet 2>/dev/null; then
  curl -fsSL -o vmlinux "$kernel_url"
  echo "$kernel_sha256  vmlinux" | sha256sum -c --quiet
fi
"$here/deploy/microvm/build-rootfs.sh" "$cache/rootfs.ext4"

scp "$@" firecracker vmlinux rootfs.ext4 \
  "$here/deploy/microvm/net-up" "$here/deploy/microvm/net-down" "$here/deploy/microvm/write-config" \
  "$here/deploy/microvm/korsosql-vm.service" "$here/deploy/microvm/korsosql.Caddyfile" \
  "$host:/tmp/"
ssh "$@" "$host" "PUBLIC_IP=$public_ip bash -s" <<'REMOTE'
set -euo pipefail
id korsovm >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin korsovm
install -d -m 0755 /opt/korsosql-vm /usr/local/lib/korsosql-vm /etc/korsosql
install -m 0755 /tmp/firecracker /opt/korsosql-vm/firecracker
install -m 0644 /tmp/vmlinux /tmp/rootfs.ext4 /opt/korsosql-vm/
install -m 0755 /tmp/net-up /tmp/net-down /tmp/write-config /usr/local/lib/korsosql-vm/
echo "PUBLIC_IP=$PUBLIC_IP" > /etc/korsosql/vm.env
if [ ! -f /etc/korsosql/korsosql.env ]; then
  umask 077
  echo "KORSOSQL_WRITER_TOKEN=$(openssl rand -hex 24)" > /etc/korsosql/korsosql.env
fi
install -m 0644 /tmp/korsosql-vm.service /etc/systemd/system/korsosql-vm.service
systemctl daemon-reload
systemctl enable korsosql-vm.service >/dev/null
systemctl restart korsosql-vm.service
ok=0
for _ in $(seq 1 30); do
  if curl -fsS -o /dev/null --max-time 2 http://172.30.97.2:8097/; then ok=1; break; fi
  sleep 1
done
if [ "$ok" != 1 ]; then
  echo "the microVM did not answer: going back to korsosql.service"
  journalctl -u korsosql-vm -n 30 --no-pager -o cat
  systemctl disable --now korsosql-vm.service
  systemctl start korsosql.service
  exit 1
fi
backup="/etc/caddy/korsosql.Caddyfile.pre-microvm"
[ -f "$backup" ] || cp -p /etc/caddy/korsosql.Caddyfile "$backup"
install -m 0644 /tmp/korsosql.Caddyfile /etc/caddy/korsosql.Caddyfile
if ! caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile >/dev/null 2>/tmp/korsosql-caddy.err; then
  cat /tmp/korsosql-caddy.err
  cp -p "$backup" /etc/caddy/korsosql.Caddyfile
  systemctl disable --now korsosql-vm.service
  systemctl start korsosql.service
  echo "caddy config invalid: went back to korsosql.service"
  exit 1
fi
systemctl reload caddy
systemctl disable korsosql.service >/dev/null 2>&1 || true
systemctl is-active korsosql-vm.service
curl -fsS -o /dev/null -w "through caddy %{http_code}\n" --resolve korsosql.256.fi:443:127.0.0.1 https://korsosql.256.fi/
REMOTE
