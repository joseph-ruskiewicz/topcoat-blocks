"""Serve the static docs and examples on localhost after exporting the site."""

from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit, parse_qs
from routes import config
import re
import sys

root = Path(__file__).resolve().parents[1]
routes = config()["routes"]


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=root / "dist", **kwargs)

    def do_GET(self):
        request = urlsplit(self.path)
        params = parse_qs(request.query)
        for rule in routes:
            if rule.get("status") == 307 and re.fullmatch(rule["src"], request.path):
                self.send_response(307)
                self.send_header("Location", rule["headers"]["Location"])
                self.end_headers()
                return
            if not rule.get("dest", "").endswith(".html"):
                continue
            match = re.fullmatch(rule["src"], request.path)
            if not match:
                continue
            if all(f["value"] in params.get(f["key"], []) for f in rule.get("has", [])):
                self.path = re.sub(r"\$(\d+)", lambda m: match[int(m[1])], rule["dest"])
                break
        super().do_GET()


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 39765
    with ThreadingHTTPServer(("127.0.0.1", port), Handler) as httpd:
        print(f"Docs at http://127.0.0.1:{port}/docs", flush=True)
        httpd.serve_forever()
