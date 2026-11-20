import datetime
import importlib.metadata as md
import json
import platform
import sys
from pathlib import Path

PKGS = ["numpy", "rawpy", "tifffile", "scikit-image", "wgpu", "onnxruntime-directml", "playwright", "pillow"]
VERDICTS = ("PASS", "FAIL", "BLOCKED", "PENDING_OWNER")


def versions():
    out = {"python": sys.version.split()[0], "os": platform.platform()}
    for p in PKGS:
        try:
            out[p] = md.version(p)
        except md.PackageNotFoundError:
            out[p] = "not installed"
    return out


def header(spike_id, title):
    v = versions()
    lines = [f"# {spike_id} — {title}", "", f"Ngày chạy: {datetime.date.today().isoformat()}", "",
             "| Thành phần | Phiên bản |", "|---|---|"]
    lines += [f"| {k} | {v[k]} |" for k in v]
    return "\n".join(lines) + "\n"


def write_report(path, spike_id, title, body_md):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(header(spike_id, title) + "\n" + body_md.rstrip() + "\n")


def write_json_result(path, spike, verdict, evidence, numbers):
    if verdict not in VERDICTS:
        raise ValueError(f"verdict must be one of {VERDICTS}")
    doc = {"spike": spike, "verdict": verdict, "date": datetime.date.today().isoformat(),
           "evidence": list(evidence), "numbers": numbers}
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(doc, f, ensure_ascii=False, indent=2)
