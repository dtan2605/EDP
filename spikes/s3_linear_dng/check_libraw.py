"""Spike S-3b (mã ném đi): đọc từng DNG biến thể bằng LibRaw (qua edp-raw-cli) và so với bảng màu gốc.
Đây là phép thử NGỮ NGHĨA của tệp với một bộ đọc độc lập, không phải Affinity. Cần PATH của MSYS2 (`. E:\\tools\\edp-env.ps1`) và edp-raw-cli bản release.
Chạy từ `spikes`:  .venv\\Scripts\\python.exe -X utf8 -m s3_linear_dng.check_libraw
"""
import json
import subprocess
import sys
from pathlib import Path

import numpy as np

from common.color import REC2020_TO_SRGB, delta_e2000_srgb, linear_to_srgb
from s3_linear_dng.chart import chart_values, patch_means

ROOT = Path(__file__).resolve().parents[2]
CLI = ROOT / "target" / "release" / "edp-raw-cli.exe"
OUT = Path(__file__).resolve().parents[1] / "out" / "s3b"
TMP = OUT / "libraw"


def decode(dng):
    TMP.mkdir(exist_ok=True)
    r = subprocess.run([str(CLI), "decode", str(dng), "--out", str(TMP), "--highlight", "clip"], capture_output=True, text=True)
    if r.returncode != 0:
        return None, (r.stderr or r.stdout).strip().splitlines()[-1:]
    info = json.loads((TMP / f"{dng.stem}.json").read_text(encoding="utf-8"))
    w, h = info["width"], info["height"]
    lin2020 = np.fromfile(TMP / f"{dng.stem}.f32", dtype="<f4").reshape(h, w, 3).astype(np.float64)
    srgb_lin = lin2020 @ REC2020_TO_SRGB.T
    return linear_to_srgb(srgb_lin), (w, h)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ref = chart_values()
    for dng in sorted(OUT.glob("s3b_0*.dng")):
        img, meta = decode(dng)
        if img is None:
            print(f"{dng.stem}: LibRaw KHÔNG đọc được: {meta}")
            continue
        got = patch_means(img)
        de = delta_e2000_srgb(ref, got)
        worst = int(np.argmax(de))
        print(f"{dng.stem}: kích thước {meta}, ΔE2000 max {de.max():.4f} (ô {worst}), mean {de.mean():.4f}, ô ≥ 1: {[int(i) for i in np.where(de >= 1)[0]]}")


if __name__ == "__main__":
    main()
