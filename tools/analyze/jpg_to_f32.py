"""Cầu nối JPG sang f32 cho `edp-analyze` (GĐ2a, spec sửa đổi r1): đọc JPG (giả định sRGB, không có ICC), đổi sang f32 TUYẾN TÍNH Rec.2020
(cùng định dạng `edp-raw-cli decode`: RGB xen kẽ, little-endian), ghi <thư mục>/<tên>.f32 và .json (width, height). KHÔNG phải đường giải mã RAW:
JPG đã qua tone màu của máy hoặc phần mềm nên chỉ dùng làm phép thử gần đúng (ví dụ ảnh nền trắng). Ma trận sRGB sang Rec.2020 tính từ các màu cơ bản
chuẩn (sRGB: R 0,64 0,33; G 0,30 0,60; B 0,15 0,06; BT.2020: R 0,708 0,292; G 0,170 0,797; B 0,131 0,046; điểm trắng D65 0,3127 0,3290). Chỉ in số.
Dùng: py -3 -X utf8 tools/analyze/jpg_to_f32.py <jpg> <thư mục đích> <tên>"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageOps


def rgb_to_xyz(prim, white):
    (xr, yr), (xg, yg), (xb, yb) = prim
    m = np.array([[xr / yr, xg / yg, xb / yb], [1, 1, 1], [(1 - xr - yr) / yr, (1 - xg - yg) / yg, (1 - xb - yb) / yb]])
    w = np.array([white[0] / white[1], 1.0, (1 - white[0] - white[1]) / white[1]])
    return m * np.linalg.solve(m, w)


D65 = (0.3127, 0.3290)
M_SRGB = rgb_to_xyz([(0.64, 0.33), (0.30, 0.60), (0.15, 0.06)], D65)
M_2020 = rgb_to_xyz([(0.708, 0.292), (0.170, 0.797), (0.131, 0.046)], D65)
SRGB_TO_2020 = np.linalg.solve(M_2020, M_SRGB)
LUMA = np.array([0.2627, 0.6780, 0.0593])


def main(jpg, out, name):
    im = ImageOps.exif_transpose(Image.open(jpg)).convert("RGB")
    a = np.asarray(im).astype(np.float64) / 255.0
    lin = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
    rec = lin @ SRGB_TO_2020.T
    h, w = rec.shape[:2]
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    rec.astype("<f4").tofile(out / f"{name}.f32")
    (out / f"{name}.json").write_text(json.dumps({"width": w, "height": h}), encoding="utf-8")
    y = np.maximum(rec.reshape(-1, 3) @ LUMA, 0.0)
    print(f"{name}: {w}x{h}; ma trận sRGB→Rec.2020: {np.round(SRGB_TO_2020, 4).tolist()}")
    print(f"luma tuyến tính: trung vị {float(np.median(y)):.4f}, trung bình {float(y.mean()):.4f}")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    main(*sys.argv[1:])
