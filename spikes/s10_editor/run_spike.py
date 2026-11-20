"""Spike GD1d6c1: chay trang do Editor (WASM, WebGPU) tren Chrome va Edge bang Playwright, ghi ket qua JSON.
Chay (tu PowerShell da nap edp-env.ps1, bang venv cua spikes): python run_spike.py <thu muc web> <thu muc ra> [chrome msedge]
<thu muc web> phai co index.html, pkg/ (wasm-bindgen --target web) va assets/ (spike_assets). Khong in ten tep RAW."""
import functools
import http.server
import json
import sys
import threading
from pathlib import Path

from playwright.sync_api import sync_playwright

PORT = 8767
CHANNELS = {"chrome": "chrome", "msedge": "msedge"}


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    web = Path(sys.argv[1]).resolve()
    out = Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    names = sys.argv[3:] or list(CHANNELS)

    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a):
            pass

    Quiet.extensions_map = {**Quiet.extensions_map, ".wasm": "application/wasm", ".js": "text/javascript", ".json": "application/json"}
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), functools.partial(Quiet, directory=str(web)))
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    ok = True
    with sync_playwright() as p:
        for name in names:
            info = {"browser": name}
            try:
                b = p.chromium.launch(channel=CHANNELS[name], headless=True)
                page = b.new_page()
                logs = []
                page.on("console", lambda m: logs.append(m.text[:300]) if m.type in ("error", "warning") else None)
                page.goto(f"http://127.0.0.1:{PORT}/")
                page.wait_for_function("window.__done === true || window.__error !== null", timeout=1_500_000)
                info["version"] = b.version
                info["error"] = page.evaluate("window.__error")
                info["results"] = page.evaluate("window.__results")
                info["console"] = logs[:20]
                b.close()
            except Exception as e:  # noqa: BLE001
                info["error"] = repr(e)[:500]
            ok = ok and not info.get("error")
            (out / f"results_{name}.json").write_text(json.dumps(info, ensure_ascii=False, indent=1), encoding="utf-8")
            print(name, "ok" if not info.get("error") else "LOI: " + str(info["error"])[:300])
    srv.shutdown()
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
