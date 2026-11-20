"""Chạy trang thử WebGPU trên Chrome và Edge bằng Playwright, lưu kết quả để so với golden.

Dùng (từ thư mục gốc workspace, bằng venv của spikes):
    spikes\\.venv\\Scripts\\python.exe tools\\browser-test\\run_browsers.py <thư mục web> [chrome msedge]
<thư mục web> phải có index.html, pkg/ (đầu ra wasm-bindgen --target web) và inputs/ (export_web_inputs).
Kết quả mỗi trình duyệt nằm ở <thư mục web>/out/<tên>/<key>.f32 và <thư mục web>/out/<tên>.json (thông tin).
"""
import http.server
import json
import re
import sys
import threading
from pathlib import Path

from playwright.sync_api import sync_playwright

PORT = 8766
NAME_RE = re.compile(r"^[a-z0-9_]+$")
KEY_RE = re.compile(r"^[A-Za-z0-9_]+$")
CHANNELS = {"chrome": "chrome", "msedge": "msedge"}
MAX_BODY = 64 * 1024 * 1024


def make_handler(web: Path):
    web = web.resolve()
    ctypes = {".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json"}

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            rel = self.path.split("?")[0].lstrip("/") or "index.html"
            f = (web / rel).resolve()
            if web not in f.parents and f != web or not f.is_file():
                self.send_response(404)
                self.end_headers()
                return
            body = f.read_bytes()
            self.send_response(200)
            self.send_header("Content-Type", ctypes.get(f.suffix, "application/octet-stream"))
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            m = re.match(r"^/result\?name=([a-z0-9_]+)&key=([A-Za-z0-9_%]+)$", self.path)
            if not m:
                self.send_response(404)
                self.end_headers()
                return
            name, key = m.group(1), m.group(2)
            if not NAME_RE.match(name) or not KEY_RE.match(key):
                self.send_response(400)
                self.end_headers()
                return
            n = int(self.headers.get("Content-Length", "0"))
            if n <= 0 or n > MAX_BODY:
                self.send_response(413)
                self.end_headers()
                return
            body = self.rfile.read(n)
            out = web / "out" / name
            out.mkdir(parents=True, exist_ok=True)
            (out / f"{key}.f32").write_bytes(body)
            self.send_response(204)
            self.end_headers()

        def log_message(self, *a):
            pass

    return Handler


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    web = Path(sys.argv[1])
    names = sys.argv[2:] or list(CHANNELS)
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), make_handler(web))
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    ok = True
    with sync_playwright() as p:
        for name in names:
            info = {"browser": name}
            try:
                b = p.chromium.launch(channel=CHANNELS[name], headless=True)
                page = b.new_page()
                page.goto(f"http://127.0.0.1:{PORT}/?name={name}")
                page.wait_for_function("window.__done === true || window.__error !== null", timeout=300000)
                info["version"] = b.version
                info["adapter"] = page.evaluate("window.__adapter")
                info["adapter_webgpu_info"] = page.evaluate("window.__adapter_js")
                info["error"] = page.evaluate("window.__error")
                b.close()
            except Exception as e:  # noqa: BLE001
                info["error"] = repr(e)[:500]
            ok = ok and not info.get("error")
            (web / "out").mkdir(parents=True, exist_ok=True)
            (web / "out" / f"{name}.json").write_text(json.dumps(info, ensure_ascii=False, indent=2), encoding="utf-8")
            print(json.dumps(info, ensure_ascii=False))
    srv.shutdown()
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
