# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Host side of the spike: serves files to the test VM and stores what it sends back.

Listens on 127.0.0.1 only; the VM reaches it through VirtualBox NAT as 10.0.2.2.
GET /<name> serves <serve-dir>/<name>; PUT /put/<label>/<name> writes <results-dir>/<label>/<name>.
Usage: python -I serve.py <serve-dir> <results-dir> [port]
"""

import http.server
import pathlib
import re
import sys

SERVE = pathlib.Path(sys.argv[1]).resolve()
RESULTS = pathlib.Path(sys.argv[2]).resolve()
PORT = int(sys.argv[3]) if len(sys.argv) > 3 else 8765
SEGMENT = re.compile(r"^[A-Za-z0-9._-]+$")
MAX_UPLOAD = 64 * 1024 * 1024


class Handler(http.server.BaseHTTPRequestHandler):
    def _segments(self, prefix):
        parts = self.path.split("?", 1)[0].strip("/").split("/")
        if parts[: len(prefix)] != prefix:
            return None
        rest = parts[len(prefix) :]
        if not rest or not all(SEGMENT.match(p) and p not in (".", "..") for p in rest):
            return None
        return rest

    def do_GET(self):
        rest = self._segments([])
        target = SERVE.joinpath(*rest) if rest else None
        if target is None or not target.is_file():
            self.send_error(404)
            return
        data = target.read_bytes()
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_PUT(self):
        rest = self._segments(["put"])
        length = int(self.headers.get("Content-Length", "0"))
        if rest is None or len(rest) != 2 or length > MAX_UPLOAD:
            self.send_error(400)
            return
        target = RESULTS.joinpath(*rest)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(self.rfile.read(length))
        self.send_response(201)
        self.send_header("Content-Length", "0")
        self.end_headers()


http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
