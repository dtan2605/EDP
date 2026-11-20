import subprocess
from pathlib import Path

import wgpu

from common.report import write_report

ROOT = Path(__file__).resolve().parents[1]
BROWSERS = {
    "Chrome": r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    "Edge": r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
}


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    return (r.stdout or r.stderr).strip()


def adapter_rows():
    rows = ["| Thiết bị | Backend | Loại | shader-f16 | Max storage buffer binding (bytes) |", "|---|---|---|---|---|"]
    for a in wgpu.gpu.enumerate_adapters_sync():
        i = a.info
        f16 = "có" if "shader-f16" in a.features else "không"
        rows.append(f"| {i['device']} | {i['backend_type']} | {i['adapter_type']} | {f16} | {a.limits.get('max-storage-buffer-binding-size')} |")
    return rows


def browser_rows():
    rows = ["| Trình duyệt | Phiên bản |", "|---|---|"]
    for name, path in BROWSERS.items():
        if Path(path).exists():
            v = run(["powershell", "-NoProfile", "-Command", f"(Get-Item '{path}').VersionInfo.ProductVersion"])
        else:
            v = "không tìm thấy"
        rows.append(f"| {name} | {v} |")
    return rows


def main():
    nv = run(["nvidia-smi", "--query-gpu=name,driver_version,memory.total", "--format=csv"])
    body = ("## GPU (wgpu)\n\n" + "\n".join(adapter_rows()) +
            "\n\n## nvidia-smi\n\n~~~\n" + nv + "\n~~~\n\n## Trình duyệt\n\n" + "\n".join(browser_rows()))
    out = ROOT / "docs" / "spikes" / "00-environment.md"
    write_report(out, "ENV", "Môi trường chạy spike GĐ0", body)
    print("wrote", out)


if __name__ == "__main__":
    main()
