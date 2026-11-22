"""Serves /slow.png after 1 s on port 8002 (8001 is the preview server), so a reference page can hold its load event (and so
the headless screenshot) until components that mount after a measuring pass have rendered."""
import base64, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PNG = base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=")


class Slow(BaseHTTPRequestHandler):
    def do_GET(self):
        time.sleep(1.0)
        self.send_response(200)
        self.send_header("Content-Type", "image/png")
        self.send_header("Content-Length", str(len(PNG)))
        self.end_headers()
        self.wfile.write(PNG)

    def log_message(self, *args):
        pass


ThreadingHTTPServer(("127.0.0.1", 8002), Slow).serve_forever()
