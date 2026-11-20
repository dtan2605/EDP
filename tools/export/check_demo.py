"""Kiểm nhanh (chỉ số, không xem ảnh) đầu ra của ví dụ `export_demo` (spec GĐ1d mục 3.8 điểm 3).
Dùng: py -3 -X utf8 tools/export/check_demo.py <thư mục đích của export_demo> [tên1,tên2,...]   (mặc định nef,arw,cr2,cr3,r6)
Với mỗi ảnh: out.tif phải là uint16 (h, w, 3) và các tệp còn lại cùng kích thước (w, h); mọi tệp nhúng ICC sRGB của `edp-export`;
EXIF có Make và Orientation=1; **không tệp nào có GPS giả** (JPEG, PNG, WebP không bao giờ có GPS; TIFF chỉ có khi nguồn có GPS hợp lệ, ở 5 ảnh mẫu thì không)."""
import io
import sys
from pathlib import Path

import numpy as np
import tifffile
from PIL import Image, ImageCms

FAILS = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


def main(d, names):
    d = Path(d)
    for name in names:
        p = d / name
        t = tifffile.imread(p / "out.tif")
        h, w = t.shape[0], t.shape[1]
        check(f"{name}: out.tif là uint16 (h, w, 3)", t.dtype == np.uint16 and t.ndim == 3 and t.shape[2] == 3, f"{t.dtype} {t.shape}")
        for f in ("out8.png", "out16.png", "out.jpg", "out.webp"):
            im = Image.open(p / f)
            check(f"{name}/{f}: kích thước {w}x{h}", im.size == (w, h), str(im.size))
            icc = im.info.get("icc_profile")
            ok = icc is not None and "sRGB" in ImageCms.getProfileDescription(ImageCms.ImageCmsProfile(io.BytesIO(icc)))
            check(f"{name}/{f}: có ICC sRGB", ok)
            e = im.getexif()
            check(f"{name}/{f}: Make có và Orientation=1, không GPS", bool(e.get(271)) and e.get(274) == 1 and len(e.get_ifd(0x8825)) == 0, f"{e.get(271)!r}")
        with tifffile.TiffFile(p / "out.tif") as tf:
            icc = bytes(tf.pages[0].tags[34675].value)
        check(f"{name}/out.tif: có ICC sRGB", "sRGB" in ImageCms.getProfileDescription(ImageCms.ImageCmsProfile(io.BytesIO(icc))))
        e = Image.open(p / "out.tif").getexif()
        check(f"{name}/out.tif: Make có, GPS đúng như nguồn (không có GPS hợp lệ ở ảnh mẫu)", bool(e.get(271)) and len(e.get_ifd(0x8825)) == 0)
        print(f"INFO {name}: {w}x{h}; out.tif {(p / 'out.tif').stat().st_size} byte; out.jpg {(p / 'out.jpg').stat().st_size} byte; out.webp {(p / 'out.webp').stat().st_size} byte")
    print("-" * 40)
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1], sys.argv[2].split(",") if len(sys.argv) == 3 else ["nef", "arw", "cr2", "cr3", "r6"]))
