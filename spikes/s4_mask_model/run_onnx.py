import argparse
import csv
import json
import statistics
import subprocess
import sys
import time
from pathlib import Path

import numpy as np
import onnxruntime as ort
from PIL import Image

from s4_mask_model.metrics import iou, mean_iou_by_group

ROOT = Path(__file__).resolve().parents[2]


def vram_used_mib():
    r = subprocess.run(["nvidia-smi", "--query-gpu=memory.used", "--format=csv,noheader,nounits"], capture_output=True, text=True)
    return int(r.stdout.strip().splitlines()[0])


def preprocess(img, size, mean, std):
    x = np.asarray(img.convert("RGB").resize((size, size), Image.BILINEAR), dtype=np.float32) / 255.0
    x = (x - np.array(mean, np.float32)) / np.array(std, np.float32)
    return x.transpose(2, 0, 1)[None]


def postprocess(out, size_wh, sigmoid):
    m = np.squeeze(out).astype(np.float32)
    if sigmoid:
        m = 1.0 / (1.0 + np.exp(-m))
    m = (m - m.min()) / max(float(m.max() - m.min()), 1e-8)
    return np.asarray(Image.fromarray((m * 255).astype(np.uint8)).resize(size_wh, Image.BILINEAR)) > 127


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", required=True)
    ap.add_argument("--eval-dir", required=True, help="thư mục chứa images/, masks/, groups.csv")
    ap.add_argument("--size", type=int, required=True)
    ap.add_argument("--mean", type=float, nargs=3, required=True)
    ap.add_argument("--std", type=float, nargs=3, required=True)
    ap.add_argument("--sigmoid", action="store_true")
    ap.add_argument("--provider", choices=["dml", "cpu"], default="dml")
    ap.add_argument("--device-id", type=int, default=0)
    ap.add_argument("--out", required=True, help="tệp JSON kết quả")
    a = ap.parse_args()

    providers = ([("DmlExecutionProvider", {"device_id": a.device_id})] if a.provider == "dml" else []) + ["CPUExecutionProvider"]
    before = vram_used_mib()
    sess = ort.InferenceSession(a.model, providers=providers)
    name_in = sess.get_inputs()[0].name
    eval_dir = Path(a.eval_dir)
    groups = {r["name"]: r["group"] for r in csv.DictReader(open(eval_dir / "groups.csv", encoding="utf-8-sig"))}
    rows, lat = [], []
    for name, group in groups.items():
        img = Image.open(eval_dir / "images" / f"{name}.jpg")
        gt = np.asarray(Image.open(eval_dir / "masks" / f"{name}.png").convert("L")) > 127
        x = preprocess(img, a.size, a.mean, a.std)
        sess.run(None, {name_in: x})  # khởi động
        t = time.perf_counter()
        out = sess.run(None, {name_in: x})[0]
        lat.append(time.perf_counter() - t)
        rows.append((group, iou(postprocess(out, img.size, a.sigmoid), gt)))
    after = vram_used_mib()
    result = {"model": a.model, "providers_used": sess.get_providers(), "images": len(rows),
              "miou_by_group": mean_iou_by_group(rows), "latency_ms_median": round(statistics.median(lat) * 1000, 2),
              "vram_delta_mib_nvidia_smi": after - before}
    Path(a.out).write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
