#!/usr/bin/env bash
# Serves preview/ over HTTPS on :8000 through Caddy (certificate from Caddy's local CA).
# Usage: scripts/serve.sh [lan-ip]. First time: scripts/serve.sh trust (installs the CA, needs sudo).
set -e
cd "$(dirname "$0")/.."
command -v caddy >/dev/null || { echo "caddy is not installed (Arch: sudo pacman -S caddy)"; exit 1; }
export LAN_IP="${1:-$(ip -4 route get 1.1.1.1 | grep -oP "src \K\S+")}"
export CA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/caddy/pki/authorities/local"

if [ "$1" = trust ]; then
  [ -f "$CA_DIR/root.crt" ] || { echo "start the server once first, so Caddy creates its CA"; exit 1; }
  sudo trust anchor --store "$CA_DIR/root.crt"   # system store (curl, Firefox through p11-kit)
  mkdir -p ~/.pki/nssdb && certutil -d sql:$HOME/.pki/nssdb -A -n "Caddy local CA" -t "C,," -i "$CA_DIR/root.crt"   # Chromium based browsers
  echo "trusted. Restart the browsers."; exit 0
fi

echo "https://localhost:8000/site/  and  https://$LAN_IP:8000/site/"
echo "phone: install https://$LAN_IP:8000/rune-ca.crt once, then trust it in the phone's settings"
exec caddy run --config scripts/Caddyfile --adapter caddyfile
