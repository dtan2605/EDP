"""So ΔE2000 giữa các tệp do Affinity xuất lại và nguồn (phép thử Affinity của GĐ1d1, spec mục 3.8 điểm 4; cùng cách S-3 `spikes/s3_linear_dng/compare_affinity.py`).
Dùng: py -3 -X utf8 tools/export/affinity_compare.py <thư mục bộ tệp có source.f32 và source.json> <thư mục chứa các TIFF Affinity đã xuất>
Mỗi tệp thử `<tên>.<đuôi>` (tiff_none.tif, tiff_lzw.tif, tiff_deflate.tif, tiff_big.tif, png8.png, png16.png, jpeg444.jpg, webp.webp; thêm jpeg420.jpg và tiff_nogps.tif nếu có)
phải có bản Affinity xuất lại tên `<tên>.tif` (ví dụ `png8.tif`, `jpeg444.tif`) trong thư mục thứ hai. Với mỗi tệp in hai số ΔE2000 (sRGB đã mã hóa, từng pixel):
  - so với NGUỒN (bảng màu gốc): gồm cả sai số nén của JPEG và WebP;
  - so với BẢN GIẢI MÃ của chính tệp thử (OpenCV cho TIFF và PNG, Pillow cho JPEG và WebP): chỉ đo cách Affinity xử lý profile ICC và định dạng, không lẫn sai số nén.
Ngưỡng tham chiếu của `color-pipeline.md` mục 8 là ΔE2000 tối đa nhỏ hơn 1 (đối chứng S-3 cho 0,001). Chỉ in số."""
import json
import sys
from pathlib import Path

import cv2
import numpy as np
from PIL import Image
from skimage.color import deltaE_ciede2000, rgb2lab

NAMES = [
    ("tiff_none", "tif"),
    ("tiff_lzw", "tif"),
    ("tiff_deflate", "tif"),
    ("tiff_big", "tif"),
    ("tiff_nogps", "tif"),
    ("png8", "png"),
    ("png16", "png"),
    ("jpeg444", "jpg"),
    ("jpeg420", "jpg"),
    ("webp", "webp"),
]


def load_source(d):
    meta = json.loads((d / "source.json").read_text(encoding="utf-8"))
    return np.fromfile(d / "source.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3).astype(np.float64)


def read_rgb01(path):
    """Đọc tệp thành mảng (h, w, 3) float64 trong [0, 1]; TIFF và PNG 16-bit chia 65535, 8-bit chia 255."""
    p = Path(path)
    if p.suffix.lower() in (".tif", ".tiff", ".png"):
        # OpenCV (libtiff, libpng) đọc đúng 16-bit, LZW, Deflate và BigTIFF; Pillow đọc PNG 16-bit về 8-bit và tifffile thiếu imagecodecs nên không giải LZW
        a = cv2.imread(str(p), cv2.IMREAD_UNCHANGED | cv2.IMREAD_ANYDEPTH)
        assert a is not None, f"OpenCV không đọc được {p}"
        a = a[..., :3][..., ::-1]  # BGR(A) sang RGB
        return a.astype(np.float64) / (65535.0 if a.dtype == np.uint16 else 255.0)
    return np.asarray(Image.open(p).convert("RGB")).astype(np.float64) / 255.0


def de_stats(a, b):
    de = deltaE_ciede2000(rgb2lab(np.clip(a, 0, 1)), rgb2lab(np.clip(b, 0, 1)))
    return de.max(), de.mean(), np.percentile(de, 99), int((de >= 1.0).sum())


def fmt(s):
    return f"max {s[0]:.4f}, trung bình {s[1]:.4f}, p99 {s[2]:.4f}, pixel >= 1: {s[3]}"


def main(src_dir, exp_dir):
    src_dir, exp_dir = Path(src_dir), Path(exp_dir)
    src = load_source(src_dir)
    for name, ext in NAMES:
        test_file = src_dir / f"{name}.{ext}"
        exp = next((exp_dir / f"{name}{e}" for e in (".tif", ".tiff") if (exp_dir / f"{name}{e}").exists()), None)
        if not test_file.exists() or exp is None:
            print(f"{name}: THIẾU ({'tệp thử' if not test_file.exists() else 'bản Affinity xuất ' + name + '.tif'})")
            continue
        got = read_rgb01(exp)
        if got.shape != src.shape:
            print(f"{name}: KÍCH THƯỚC KHÁC nguồn {src.shape} so với Affinity {got.shape}")
            continue
        own = read_rgb01(test_file)
        print(f"{name}:")
        print("   so với nguồn           :", fmt(de_stats(src, got)))
        print("   so với bản giải mã tệp :", fmt(de_stats(own, got)))
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1], sys.argv[2]))
