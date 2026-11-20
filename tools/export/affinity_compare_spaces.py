"""So ΔE2000 giữa các TIFF do Affinity xuất lại (sang sRGB) và bảng màu gốc: phép thử Affinity của GĐ1d1b (spec mục 3.7 điểm 7).
Dùng: py -3 -X utf8 tools/export/affinity_compare_spaces.py <thư mục bộ tệp d1b\\chart> <chart.f32 gốc không đuôi, sRGB mã hóa> <thư mục chứa các TIFF Affinity đã xuất>
Bộ tệp d1b\\chart có `<đích>_tiff16.tif` (đích: srgb, display-p3, adobe-rgb, prophoto, rec2020), mỗi tệp nhúng profile ICC riêng của đích. Chủ dự án mở từng tệp trong
Affinity và xuất lại thành TIFF 16-bit sRGB, tên `<đích>_tiff16.tif` trong thư mục thứ ba. Với mỗi đích in ba số ΔE2000 (từng pixel, sRGB mã hóa):
  - "Affinity so với bảng màu gốc": nếu Affinity hiểu ICC thì gần 0 (còn chút lệch do gamut mapping và f16 ở vài ô sát biên);
  - "Affinity so với bản giải mã đúng ICC": bản giải mã đúng ICC của chính tệp thử = bảng màu gốc qua cùng chuỗi, tính bằng `srgb_tiff16.tif` làm mốc (cùng nội dung sRGB);
  - "nếu bỏ qua ICC (coi giá trị tệp là sRGB)": ΔE2000 giữa bảng màu gốc và giá trị thô của tệp thử đọc như sRGB. Số này LỚN với AdobeRGB, ProPhoto, Rec.2020 và cho biết
    Affinity sẽ lệch bao nhiêu nếu nó bỏ qua profile; đối chiếu với số ở dòng đầu để biết Affinity hiểu hay bỏ qua ICC.
  - "Affinity, đọc theo ICC trong tệp Affinity xuất": Affinity có thể giữ nguyên giá trị và gắn lại profile của không gian màu (không đổi sang sRGB); khi đó phải đọc tệp xuất
    theo profile nhúng của nó (bộ đọc ICC của `verify_colorspaces.py`, đổi sang sRGB) rồi so với bảng màu gốc. Gần 0 nghĩa là Affinity hiểu profile và bảo toàn màu đúng.
Chỉ in số."""
import sys
from pathlib import Path

import cv2
import numpy as np
import tifffile
from skimage.color import deltaE_ciede2000, rgb2lab

sys.path.insert(0, str(Path(__file__).resolve().parent))
from verify_colorspaces import A50_65, PRIMARIES, Icc, rgb_to_xyz, srgb_encode  # noqa: E402

SPACES = ["srgb", "display-p3", "adobe-rgb", "prophoto", "rec2020"]


def read16(path):
    a = cv2.imread(str(path), cv2.IMREAD_UNCHANGED | cv2.IMREAD_ANYDEPTH)
    assert a is not None, f"OpenCV không đọc được {path}"
    a = a[..., :3][..., ::-1]
    return a.astype(np.float64) / (65535.0 if a.dtype == np.uint16 else 255.0)


def read_managed_srgb(path):
    """Đọc TIFF 16-bit, đổi từ profile nhúng trong chính tệp sang sRGB mã hóa [0, 1] (không kẹp gam)."""
    with tifffile.TiffFile(str(path)) as t:
        tag = t.pages[0].tags.get(34675)
        arr = t.pages[0].asarray()
        icc_bytes = None if tag is None else bytes(tag.value)
    if icc_bytes is None:
        return None, "không có ICC"
    icc = Icc(icc_bytes)
    h, w, _ = arr.shape
    xyz50, _ = icc.to_xyz50(arr.reshape(-1, 3).astype(np.float64) / 65535.0)
    lin = (xyz50 @ A50_65.T) @ np.linalg.inv(rgb_to_xyz(*PRIMARIES["srgb"])).T
    return srgb_encode(lin).reshape(h, w, 3), "có ICC"


def stats(a, b):
    de = deltaE_ciede2000(rgb2lab(np.clip(a, 0, 1)), rgb2lab(np.clip(b, 0, 1)))
    return f"max {de.max():.4f}, trung bình {de.mean():.4f}, p99 {np.percentile(de, 99):.4f}, pixel >= 1: {int((de >= 1.0).sum())}"


def main(chart_dir, chart_base, exp_dir):
    chart_dir, exp_dir = Path(chart_dir), Path(exp_dir)
    import json

    meta = json.loads(Path(str(chart_base) + ".json").read_text(encoding="utf-8"))
    src = np.fromfile(str(chart_base) + ".f32", dtype="<f4").reshape(meta["height"], meta["width"], 3).astype(np.float64)
    ref_srgb = read16(chart_dir / "srgb_tiff16.tif")
    for sp in SPACES:
        test = chart_dir / f"{sp}_tiff16.tif"
        exp = next((exp_dir / f"{sp}_tiff16{e}" for e in (".tif", ".tiff") if (exp_dir / f"{sp}_tiff16{e}").exists()), None)
        if exp is None:
            print(f"{sp}: THIẾU bản Affinity xuất {sp}_tiff16.tif")
            continue
        got = read16(exp)
        if got.shape != src.shape:
            print(f"{sp}: KÍCH THƯỚC KHÁC nguồn {src.shape} so với Affinity {got.shape}")
            continue
        print(f"{sp}:")
        print("   Affinity so với bảng màu gốc                 :", stats(src, got))
        print("   Affinity so với bản sRGB đúng của (d1b)      :", stats(ref_srgb, got))
        managed, note = read_managed_srgb(exp)
        if managed is None:
            print("   Affinity, đọc theo ICC trong tệp Affinity xuất:", note)
        else:
            print("   Affinity, đọc theo ICC trong tệp Affinity xuất:", stats(src, managed))
        print("   nếu bỏ qua ICC (giá trị thô tệp thử như sRGB):", stats(src, read16(test)))
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(*sys.argv[1:]))
