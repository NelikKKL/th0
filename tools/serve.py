#!/usr/bin/env python3
"""Local dev server for dist/.

 * sends COOP/COEP headers (needed for SharedArrayBuffer / Atomics.wait)
 * serves /assets/<name> from ./assets, case-insensitively like DOS
 * binds to 127.0.0.1 only

Usage: python tools/serve.py [port]
"""
import http.server
import socketserver
import sys
import urllib.parse
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
ASSETS = ROOT / "assets"


class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {
        **http.server.SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
    }

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(DIST), **kwargs)

    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cross-Origin-Resource-Policy", "same-origin")
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def translate_path(self, path):
        p = urllib.parse.unquote(urllib.parse.urlparse(path).path)
        if p.startswith("/assets/"):
            name = p[len("/assets/"):]
            if "/" in name or "\\" in name or name in ("", ".", ".."):
                return str(ASSETS / "__invalid__")
            if ASSETS.is_dir():
                for f in ASSETS.iterdir():
                    if f.is_file() and f.name.lower() == name.lower():
                        return str(f)
            return str(ASSETS / "__missing__")
        return super().translate_path(path)

    def log_message(self, fmt, *args):
        if args and isinstance(args[0], str) and "/assets/" in args[0]:
            return  # asset lookups are noisy
        super().log_message(fmt, *args)


def main() -> int:
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8000
    if not DIST.is_dir():
        print("dist/ not found: run `python tools/build.py` or unpack the CI artifact into dist/",
              file=sys.stderr)
        return 1
    socketserver.TCPServer.allow_reuse_address = True
    with socketserver.TCPServer(("127.0.0.1", port), Handler) as httpd:
        print(f"http://127.0.0.1:{port}/  (Ctrl+C to stop)")
        try:
            httpd.serve_forever()
        except KeyboardInterrupt:
            pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
