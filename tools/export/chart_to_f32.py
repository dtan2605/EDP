"""Đổi một TIFF 16-bit RGB (sRGB đã mã hóa) thành `<tên>.f32` và `<tên>.json` (width, height) để `export_files` dùng làm nguồn (spec GĐ1d mục 3.8 điểm 4).
Dùng: py -3 -X utf8 tools/export/chart_to_f32.py <tệp .tif> <thư mục đích> <tên>
Giá trị f32 là `u16 / 65535` (sRGB đã mã hóa, trong [0, 1]), xen kẽ RGB, little-endian, cùng định dạng các tệp `.f32` khác của dự án. Chỉ in số."""
import json
import sys
from pathlib import Path

import numpy as np
import tifffile


def main(tif, out, name):
    a = tifffile.imread(tif)
    if a.dtype != np.uint16 or a.ndim != 3 or a.shape[2] != 3:
        print(f"cần TIFF 16-bit RGB, nhận dtype {a.dtype}, shape {a.shape}")
        return 2
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    (a.astype(np.float32) / np.float32(65535.0)).astype("<f4").tofile(out / f"{name}.f32")
    (out / f"{name}.json").write_text(json.dumps({"width": int(a.shape[1]), "height": int(a.shape[0])}), encoding="utf-8")
    print(f"{name}: {a.shape[1]}x{a.shape[0]}, giá trị u16 nhỏ nhất {int(a.min())}, lớn nhất {int(a.max())}")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(*sys.argv[1:]))
