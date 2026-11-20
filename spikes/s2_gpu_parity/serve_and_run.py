import http.server
import json
import re
import sys
import threading
from pathlib import Path

import numpy as np
from playwright.sync_api import sync_playwright

from common.report import write_report, write_json_result
from s2_gpu_parity.compare import compare, verdict

HERE = Path(__file__).resolve().parent
DATA = HERE / "data"
DOCS = HERE.parents[1] / "docs" / "spikes"
PORT = 8765
CHANNELS = {"chrome": "chrome", "msedge": "msedge"}
NAME_RE = re.compile(r"^[a-z0-9_]+$")


def safe_name(name):
    if not NAME_RE.match(name or ""):
        raise ValueError("unsafe name: " + repr(name))
    return name


class Handler(http.server.BaseHTTPRequestHandler):
    ROUTES = {"/kernel.wgsl": (HERE / "kernel.wgsl", "text/plain"),
              "/data/input.f32": (DATA / "input.f32", "application/octet-stream"),
              "/data/params.json": (DATA / "params.json", "application/json")}

    def do_GET(self):
        path = self.path.split("?")[0]
        if path == "/":
            f, ctype = HERE / "page.html", "text/html"
        else:
            f, ctype = self.ROUTES.get(path, (None, None))
        if f is None or not f.exists():
            self.send_response(404); self.end_headers(); return
        body = f.read_bytes()
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        if not self.path.startswith("/result?name="):
            self.send_response(404); self.end_headers(); return
        name = safe_name(self.path.split("name=", 1)[1])
        body = self.rfile.read(int(self.headers["Content-Length"]))
        (DATA / f"out_browser_{name}.f32").write_bytes(body)
        self.send_response(204); self.end_headers()

    def log_message(self, *a):
        pass


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    base = np.fromfile(DATA / "out_native_nvidia_vulkan.f32", dtype=np.float32)
    rows, all_ok = [], True
    with sync_playwright() as p:
        for name, channel in CHANNELS.items():
            row = {"browser": name}
            try:
                b = p.chromium.launch(channel=channel, headless=True)
                page = b.new_page()
                page.goto(f"http://127.0.0.1:{PORT}/?name={name}")
                page.wait_for_function("window.__done === true || window.__error !== null", timeout=120000)
                err = page.evaluate("window.__error")
                row["browser_version"] = b.version
                row["adapter"] = page.evaluate("window.__adapter")
                b.close()
                if err:
                    row["status"] = "FAILED: " + err
                else:
                    out = np.fromfile(DATA / f"out_browser_{name}.f32", dtype=np.float32)
                    m = compare(base, out)
                    row.update(status="ok", metrics=m, parity_ok=verdict(m))
            except Exception as e:
                row["status"] = "FAILED: " + repr(e)[:300]
            all_ok = all_ok and row.get("parity_ok", False)
            rows.append(row)
    srv.shutdown()
    native = json.loads((DOCS / "S-2-native.json").read_text(encoding="utf-8"))
    native_ok = all(r.get("parity_ok", True) for r in native["results"].values() if r["status"] == "ok")
    lines = ["| Trình duyệt | Phiên bản | Adapter | Trạng thái | ΔE2000 tối đa | Sai khác 8-bit tối đa | Khớp |", "|---|---|---|---|---|---|---|"]
    for r in rows:
        m = r.get("metrics")
        head = f"| {r['browser']} | {r.get('browser_version', 'n/a')} | {r.get('adapter')} | {r['status']} | "
        if m:
            lines.append(head + f"{m['max_de2000']:.4f} | {m['max_level8']} | {'có' if r['parity_ok'] else 'không'} |")
        else:
            lines.append(head + "n/a | n/a | không |")
    body = ("## Trình duyệt (WebGPU) so với native NVIDIA Vulkan\n\n" + "\n".join(lines) +
            "\n\nDung sai: ΔE2000 tối đa nhỏ hơn 1 và sai khác 8-bit tối đa 1 bậc (color-pipeline.md mục 8). "
            f"Native giữa các adapter: {'khớp' if native_ok else 'CÓ ADAPTER KHÔNG KHỚP, xem S-2-native-results.md'}.\n\n"
            "## Giới hạn\n\nKernel thử chỉ gồm nhân hệ số, kẹp và hàm truyền sRGB trên float32, chưa gồm HSL, đường cong, LUT. "
            "Chưa kiểm chứng: build Rust sang `wasm32` (Rust chưa cài trên máy, làm đầu GĐ1) và render theo tile.\n")
    write_report(DOCS / "S-2-results.md", "S-2", "wgpu native và WebGPU: parity", body)
    write_json_result(DOCS / "S-2.json", "S-2", "PASS" if (all_ok and native_ok) else "FAIL",
                      ["docs/spikes/S-2-results.md", "docs/spikes/S-2-native-results.md"],
                      {"browsers": {r["browser"]: r.get("metrics") for r in rows}, "timing_26mp": native["timing_26mp"]})
    print(body)


if __name__ == "__main__":
    main()
