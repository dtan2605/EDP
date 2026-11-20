"""Spike GD1d6b tieu chi 4: so xem truoc CPU (co va khong khu nhieu) voi anh day du (edp-auto, GPU) thu nho. Khong in ten tep RAW.
Chay tu PowerShell da nap edp-env.ps1:  python spike_accuracy.py <files.txt> <thu muc ra> <chi so,chi so,...>
Can: target\\release\\edp-auto.exe, target\\debug\\examples\\preview_accuracy.exe, mo hinh o models, EDP_RAW_CLI."""
import json
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(r"E:\Project\EDP")
files = [Path(l) for l in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines() if l.strip()]
out = Path(sys.argv[2])
idxs = [int(x) for x in sys.argv[3].split(",")]
out.mkdir(parents=True, exist_ok=True)
rows = []
for i in idxs:
    work = out / f"a{i}"
    work.mkdir(exist_ok=True)
    raw = work / f"a{i}{files[i].suffix.lower()}"
    if not raw.exists():
        shutil.copy(files[i], raw)
    auto = work / "auto"
    r = subprocess.run([str(ROOT / "target/release/edp-auto.exe"), str(raw), "--theme", "neutral-muse", "--format", "jpeg", "--no-preview", "--models", str(ROOT / "models"), "--out", str(auto), "--overwrite"], capture_output=True, text=True)
    print(f"a{i}: edp-auto exit {r.returncode}", flush=True)
    stem = f"a{i}.neutral-muse"
    jpg, rec, rep = auto / f"{stem}.jpg", auto / f"{stem}.recipe.json", auto / f"{stem}.report.json"
    ev = float(json.loads(rep.read_text(encoding="utf-8"))["analysis"]["exposure_ev"])
    r = subprocess.run([str(ROOT / "target/debug/examples/preview_accuracy.exe"), sys.argv[1], str(ROOT / "models/selfie_multiclass_256x256.onnx"), str(i), str(rec), str(work / "prev"), repr(ev)], capture_output=True, text=True)
    print(f"a{i}: preview_accuracy exit {r.returncode}", flush=True)
    if r.returncode != 0:
        print(r.stderr[-400:])
        continue
    ref_full = Image.open(jpg).convert("RGB")
    for size in (640, 1280):
        for label in ("full", "nodenoise"):
            p = Image.open(work / "prev" / f"{label}_{size}.png").convert("RGB")
            ref = ref_full.resize(p.size, Image.LANCZOS)
            d = np.abs(np.asarray(p, dtype=np.float32) - np.asarray(ref, dtype=np.float32))
            rows.append((i, size, label, float(d.mean()), float(np.percentile(d, 95)), float(d.max())))
            print(f"a{i} {size} {label}: mean {d.mean():.2f} p95 {np.percentile(d, 95):.1f} max {d.max():.0f}", flush=True)
print("\nTONG HOP (trung binh theo anh)")
for size in (640, 1280):
    for label in ("full", "nodenoise"):
        sel = [r for r in rows if r[1] == size and r[2] == label]
        if sel:
            print(f"{size} {label}: mean {np.mean([r[3] for r in sel]):.2f} (min {min(r[3] for r in sel):.2f}, max {max(r[3] for r in sel):.2f}) p95 {np.mean([r[4] for r in sel]):.1f} n={len(sel)}")
