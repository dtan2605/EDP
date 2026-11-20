"""S-6 B4: so sánh đầu ra Rust (tract-onnx) với LiteRT, tính tiêu chí.

Mã spike ném đi. Dùng: python -X utf8 s6_compare.py <thư mục ra Rust .f32>
Đọc: spikes/out/s6/ref (LiteRT), spikes/out/s6/litert_B_skin.json (skin của LiteRT),
     spikes/out/s6/onnx_check.json (S6-0).
Ghi: spikes/out/s6/compare.json (in ra số liệu).
"""

import json
import sys
from pathlib import Path

import numpy as np

SPIKE = Path(__file__).resolve().parent
OUT = SPIKE / "out" / "s6"
REF_DIR = OUT / "ref"
N = 100


def main():
    rust_dir = Path(sys.argv[1])
    max_abs, argmax_pct = [], []
    for i in range(N):
        r = np.fromfile(rust_dir / f"{i:06d}.f32", dtype="<f4").reshape(256, 256, 6)
        ref = np.fromfile(REF_DIR / f"{i:06d}.f32", dtype="<f4").reshape(256, 256, 6)
        max_abs.append(float(np.max(np.abs(r - ref))))
        argmax_pct.append(float(np.mean(np.argmax(r, -1) == np.argmax(ref, -1))))

    lite = json.loads((OUT / "litert_B_skin.json").read_text(encoding="utf-8"))
    rs = json.loads((OUT / "rust_skin.json").read_text(encoding="utf-8"))
    frac_r = np.array(rs["skin_fraction_pred"])
    frac_gt = np.array(rs["skin_fraction_gt"])
    corr = float(np.corrcoef(frac_r, frac_gt)[0, 1])
    mae = float(np.mean(np.abs(frac_r - frac_gt)))
    lite_frac = np.array(lite["skin_fraction_pred"])
    corr_lite = float(np.corrcoef(lite_frac, frac_gt)[0, 1])
    mae_lite = float(np.mean(np.abs(lite_frac - frac_gt)))
    onnx = json.loads((OUT / "onnx_check.json").read_text(encoding="utf-8"))

    res = {
        "S6-0_onnx_vs_litert_max_abs": onnx["max_abs_diff_vs_litert"],
        "S6-0_onnx_argmax_same_min": onnx["argmax_same_pct_min"],
        "S6-2_rust_vs_litert_max_abs": float(np.max(max_abs)),
        "S6-2_rust_vs_litert_max_abs_mean": float(np.mean(max_abs)),
        "S6-2_rust_argmax_same_min": float(np.min(argmax_pct)),
        "S6-2_rust_argmax_same_mean": float(np.mean(argmax_pct)),
        "S6-3_skin_miou_rust": rs["skin_miou"],
        "S6-3_skin_miou_litert": lite["skin_miou"],
        "S6-3_diff": rs["skin_miou"] - lite["skin_miou"],
        "skin_fraction_corr_rust": corr,
        "skin_fraction_mae_rust": mae,
        "skin_fraction_corr_litert": corr_lite,
        "skin_fraction_mae_litert": mae_lite,
        "skin_miou_s4_reference": 0.8181,
    }
    (OUT / "compare.json").write_text(json.dumps(res, indent=1) + "\n", encoding="utf-8", newline="\n")
    for k, v in res.items():
        print(f"{k} = {v}")


if __name__ == "__main__":
    main()
