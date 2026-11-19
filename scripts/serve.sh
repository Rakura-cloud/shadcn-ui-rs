#!/usr/bin/env bash
# Serves preview/ over HTTPS (self-signed) on :8000. Usage: scripts/serve.sh [lan-ip]
set -e
cd "$(dirname "$0")/.."
IP="${1:-$(ip -4 route get 1.1.1.1 | grep -oP "src \K\S+")}"
D="${TMPDIR:-/tmp}/shadcn-rune-cert"; mkdir -p "$D"
[ -f "$D/c.pem" ] || openssl req -x509 -newkey rsa:2048 -nodes -days 30 -subj "/CN=$IP" \
  -addext "subjectAltName=IP:$IP,DNS:localhost" -keyout "$D/k.pem" -out "$D/c.pem" 2>/dev/null
echo "https://localhost:8000/site/  and  https://$IP:8000/site/  (accept the certificate warning)"
python3 - "$D" <<'PY'
import ssl, sys, functools
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
s = ThreadingHTTPServer(("0.0.0.0", 8000), functools.partial(SimpleHTTPRequestHandler, directory="preview"))
c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); c.load_cert_chain(sys.argv[1] + "/c.pem", sys.argv[1] + "/k.pem")
s.socket = c.wrap_socket(s.socket, server_side=True); s.serve_forever()
PY
