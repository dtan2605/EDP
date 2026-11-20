"""Sinh băm tham chiếu cho kiểm chứng (c) `edp-raw`: giải mã từng tệp RAW mẫu bằng rawpy (cùng tham số S-1, cùng hàm với
`raw_to_f32.py`), ở độ phân giải đầy đủ, rồi băm SHA-256 của dữ liệu f32 little-endian RGB xen kẽ (đúng các byte của tệp `.f32`).
Chỉ ghi băm và kích thước vào JSON, không ghi ảnh (trừ khi dùng --dump-dir để chẩn đoán khi băm lệch).

Dùng (từ thư mục gốc dự án):
    spikes\\.venv\\Scripts\\python.exe tools\\raw-bridge\\make_reference_hashes.py spikes\\samples crates\\edp-raw\\tests\\reference_hashes.json [--dump-dir target\\review\\c-ref]
Mỗi phần mở rộng (nef, arw, cr2, cr3) phải có đúng một tệp trong thư mục mẫu. Chỉ chạy trên tệp mẫu của chủ dự án; không gửi ảnh đi đâu.
"""
import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from raw_to_f32 import decode_linear_rec2020, write_f32  # noqa: E402

EXTS = ["nef", "arw", "cr2", "cr3"]


def find_sample(samples, ext):
    found = [p for p in samples.iterdir() if p.is_file() and p.suffix.lower() == "." + ext]
    if len(found) != 1:
        raise SystemExit(f"cần đúng một tệp .{ext} trong {samples}, thấy {len(found)}")
    return found[0]


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("samples")
    ap.add_argument("out_json")
    ap.add_argument("--dump-dir", help="ghi thêm tệp .f32 và .json để chẩn đoán (chỉ trong target)")
    a = ap.parse_args()
    import rawpy

    entries = []
    for ext in EXTS:
        path = find_sample(Path(a.samples), ext)
        img = decode_linear_rec2020(path)
        data = np.ascontiguousarray(img, dtype="<f4")
        entries.append({
            "ext": ext,
            "width": int(data.shape[1]),
            "height": int(data.shape[0]),
            "sha256": hashlib.sha256(data.tobytes()).hexdigest(),
        })
        print(ext, entries[-1]["width"], entries[-1]["height"], entries[-1]["sha256"])
        if a.dump_dir:
            write_f32(Path(a.dump_dir), ext, data)
    doc = {
        "rawpy": rawpy.__version__,
        "libraw": ".".join(str(x) for x in rawpy.libraw_version),
        "definition": "SHA-256 của f32 little-endian RGB xen kẽ, ảnh 16-bit chia 65535, rawpy postprocess: use_camera_wb, no_auto_bright, 16-bit, Rec2020, gamma (1,1), AHD, hướng của tệp",
        "files": entries,
    }
    Path(a.out_json).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out_json).write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("đã ghi", a.out_json)
    return 0


if __name__ == "__main__":
    sys.exit(main())
