"""Spike S-3b (mã ném đi): so mọi TIFF xuất từ Affinity trong `out\\s3b\\affinity_export` với bảng màu gốc (ΔE2000 theo ô). Không ghi S-3.json.
Chạy từ `spikes`:  .venv\\Scripts\\python.exe -X utf8 -m s3_linear_dng.compare_s3b
"""
import sys
from pathlib import Path

import numpy as np
import tifffile

from common.color import delta_e2000_srgb
from s3_linear_dng.chart import chart_values, patch_means

DIR = Path(__file__).resolve().parents[1] / "out" / "s3b" / "affinity_export"
MAX_DE2000 = 1.0


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ref = chart_values()
    files = sorted(DIR.glob("*.tif*"))
    if not files:
        raise SystemExit(f"chưa có tệp nào trong {DIR}")
    for f in files:
        img = tifffile.imread(f)
        scale = 65535.0 if img.dtype == np.uint16 else 255.0
        img = img[..., :3].astype(np.float64) / scale
        if img.shape != (400, 600, 3):
            print(f"{f.name}: kích thước {img.shape} khác (400, 600, 3), bỏ qua")
            continue
        de = delta_e2000_srgb(ref, patch_means(img))
        bad = [int(i) for i in np.where(de >= MAX_DE2000)[0]]
        print(f"{f.name}: max {de.max():.4f} (ô {int(np.argmax(de))}), mean {de.mean():.4f}, ô >= 1: {bad}, {'ĐẠT' if de.max() < MAX_DE2000 else 'chưa đạt'}")


if __name__ == "__main__":
    main()
