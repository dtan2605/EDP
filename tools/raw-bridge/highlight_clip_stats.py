"""Thống kê vùng cháy trên dữ liệu thô của một tệp RAW (chỉ in số, không ghi ảnh): tỷ lệ photosite chạm mức trắng theo kênh CFA,
khối 2x2 cháy một phần hay cháy hết, và tỷ lệ photosite vượt 1.0 sau khi nhân hệ số cân bằng trắng của máy (chuẩn hóa theo kênh xanh).
Dùng (từ thư mục gốc dự án, bằng venv của spikes): spikes\\.venv\\Scripts\\python.exe -X utf8 tools\\raw-bridge\\highlight_clip_stats.py <thư mục chứa đúng một tệp RAW>
Nhận thư mục (không nhận tên tệp) để tránh lỗi mã hóa tên tệp Unicode trên Windows PowerShell 5.1. Chỉ chạy trên tệp mẫu của chủ dự án."""
import sys
from pathlib import Path

import numpy as np
import rawpy

sys.stdout.reconfigure(encoding="utf-8")
files = sorted(p for p in Path(sys.argv[1]).iterdir() if p.is_file())
if len(files) != 1:
    raise SystemExit(f"cần đúng một tệp trong {sys.argv[1]}, thấy {len(files)}")
path = files[0]
with rawpy.imread(str(path)) as raw:
    img = raw.raw_image_visible.astype(np.int32)
    colors = raw.raw_colors_visible
    white = int(raw.white_level)
    black = list(raw.black_level_per_channel)
    desc = raw.color_desc.decode()
    wb = list(raw.camera_whitebalance)
    print(f"{path.suffix}: {raw.sizes.width}x{raw.sizes.height} white_level={white} black={black} max_in_data={int(raw.raw_image.max())} colors={desc}")
    print("camera_whitebalance (hệ số của máy):", [round(x, 3) for x in wb])
    for name, thr in (("== white", white), (">=98% white", int(white * 0.98)), (">=90% white", int(white * 0.90))):
        clipped = img >= thr
        parts = [f"{desc[c]}:{clipped[colors == c].mean():.5f}" for c in range(len(desc))]
        print(f"  [{name}] tỷ lệ photosite theo kênh: " + " ".join(parts) + f" | tổng {clipped.mean():.5f}")
    h, w = (img.shape[0] // 2) * 2, (img.shape[1] // 2) * 2
    cl = (img[:h, :w] >= white).reshape(h // 2, 2, w // 2, 2)
    n = cl.sum(axis=(1, 3))
    print(f"  khối 2x2 có cháy {(n > 0).mean():.5f} | cháy một phần {((n > 0) & (n < 4)).mean():.5f} | cháy hết 4/4 {(n == 4).mean():.5f}")
    bl = np.array(black, dtype=np.float32)
    span = float(white - np.mean(black))
    lin = (img - bl[colors]).clip(min=0) / span
    mult = np.array(wb[:3] + [wb[1]], dtype=np.float32)
    mult = mult / mult[1]
    scaled = lin * mult[colors]
    over = scaled > 1.0
    raw_clip = img >= white
    print(f"  sau nhân hệ số WB (G=1): photosite vượt 1.0 {over.mean():.5f}, trong đó chưa chạm trần thô {(over & ~raw_clip).mean():.5f}")
    print("  hệ số WB chuẩn hóa:", [round(float(x), 3) for x in mult[:3]])
