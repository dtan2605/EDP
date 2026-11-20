import argparse
import json
import sys
from pathlib import Path

import numpy as np
import tifffile

from common.color import delta_e2000_srgb
from common.report import write_json_result
from s3_linear_dng.chart import chart_values, patch_means
from s3_linear_dng.cube import apply_lut, warm_lut, identity_lut

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs" / "spikes"
MAX_DE2000 = 1.0  # color-pipeline.md mục 8


def compare_patches(ref, got):
    de = delta_e2000_srgb(np.asarray(ref), np.asarray(got))
    return {"max_de2000": float(de.max()), "mean_de2000": float(de.mean()), "per_patch": [round(float(v), 4) for v in de]}


def update_s3_json(path, name, result):
    path = Path(path)
    doc = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {"numbers": {}}
    numbers = doc.get("numbers", {})
    numbers[name] = {"max_de2000": result["max_de2000"]}
    control = numbers.get("control")
    dngs = [numbers[k]["max_de2000"] for k in ("dng_a", "dng_b") if k in numbers]
    numbers.pop("note", None)
    if control is not None and control["max_de2000"] >= MAX_DE2000:
        # giao thức mục A: đối chứng lệch nghĩa là chuỗi xuất sai, không phải lỗi của DNG
        verdict = "PENDING_OWNER"
        numbers["note"] = "Bước đối chứng lệch (ΔE2000 >= 1): phải sửa chuỗi xuất/profile trước, chưa kết luận gì về DNG."
    elif control is not None and dngs:
        verdict = "PASS" if min(dngs) < MAX_DE2000 else "FAIL"
    else:
        verdict = "PENDING_OWNER"
    write_json_result(path, "S-3", verdict, ["docs/spikes/S-3-protocol.md"], numbers)


def reference_for(name):
    base = chart_values()
    if name == "cube_warm":
        return apply_lut(warm_lut(33), base)
    return base  # control, dng_a, dng_b, cube_identity: đúng bằng bảng màu gốc


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser()
    ap.add_argument("--name", required=True, choices=["control", "dng_a", "dng_b", "cube_identity", "cube_warm"])
    ap.add_argument("--file", required=True, help="TIFF xuất từ Affinity 3.3, cùng kích thước 600x400")
    a = ap.parse_args()
    img = tifffile.imread(a.file)
    scale = 65535.0 if img.dtype == np.uint16 else 255.0
    img = img[..., :3].astype(np.float64) / scale
    if img.shape != (400, 600, 3):
        raise SystemExit(f"kích thước {img.shape} khác (400, 600, 3); xuất lại không đổi kích thước")
    res = compare_patches(reference_for(a.name), patch_means(img))
    print(json.dumps({"name": a.name, "max_de2000": res["max_de2000"], "mean_de2000": res["mean_de2000"]}, indent=2))
    update_s3_json(DOCS / "S-3.json", a.name, res)


if __name__ == "__main__":
    main()
