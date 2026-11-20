"""Sinh băm tham chiếu cho kiểm chứng (c2) phục hồi vùng cháy: giải mã từng tệp RAW mẫu bằng rawpy với chế độ rebuild n (3, 5, 7, 9),
cùng tham số S-1 (cân bằng trắng của máy, không tự sáng, 16-bit, Rec.2020, gamma tuyến tính, AHD, hướng của tệp), rồi
f32 = f32(v) / 65535.0 * gain với gain = max(R, G, B) / min(R, G, B) của hệ số cân bằng trắng của máy (tính trong float32), và băm SHA-256 của
f32 little-endian RGB xen kẽ. Chỉ ghi băm, kích thước và gain vào JSON, không ghi ảnh.
Dùng (từ thư mục gốc dự án, bằng venv của spikes):
    spikes\\.venv\\Scripts\\python.exe -X utf8 tools\\raw-bridge\\make_reference_highlight_hashes.py spikes\\samples crates\\edp-raw\\tests\\reference_highlight_hashes.json
Thư mục mẫu có đúng một tệp mỗi đuôi nef, arw, cr2, cr3 ở gốc và đúng một tệp trong thư mục con `highlights` (khóa "r6").
Chỉ chạy trên tệp mẫu của chủ dự án; không gửi ảnh đi đâu."""
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
import rawpy

LEVELS = [3, 5, 7, 9]
EXTS = ["nef", "arw", "cr2", "cr3"]


def find_one(folder, ext=None):
    found = [p for p in folder.iterdir() if p.is_file() and (ext is None or p.suffix.lower() == "." + ext)]
    if len(found) != 1:
        raise SystemExit(f"cần đúng một tệp{'' if ext is None else ' .' + ext} trong {folder}, thấy {len(found)}")
    return found[0]


def decode_rebuild(path, n):
    with rawpy.imread(str(path)) as raw:
        rgb16 = raw.postprocess(use_camera_wb=True, no_auto_bright=True, output_bps=16, output_color=rawpy.ColorSpace.Rec2020, gamma=(1, 1),
                                demosaic_algorithm=rawpy.DemosaicAlgorithm.AHD, highlight_mode=rawpy.HighlightMode.Reconstruct(n))
        cam = [np.float32(x) for x in raw.camera_whitebalance[:3]]
    gain = np.float32(max(cam)) / np.float32(min(cam))
    f = rgb16.astype(np.float32) / np.float32(65535.0)
    return np.ascontiguousarray(f * gain, dtype="<f4"), float(gain)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    samples, out_json = Path(sys.argv[1]), Path(sys.argv[2])
    targets = [(ext, find_one(samples, ext)) for ext in EXTS] + [("r6", find_one(samples / "highlights"))]
    entries = []
    for key, path in targets:
        modes = {}
        w = h = 0
        for n in LEVELS:
            data, gain = decode_rebuild(path, n)
            h, w = int(data.shape[0]), int(data.shape[1])
            modes[str(n)] = {"sha256": hashlib.sha256(data.tobytes()).hexdigest(), "gain": gain}
            print(key, n, w, h, gain, modes[str(n)]["sha256"][:16], flush=True)
        entries.append({"key": key, "width": w, "height": h, "modes": modes})
    doc = {
        "rawpy": rawpy.__version__,
        "libraw": ".".join(str(x) for x in rawpy.libraw_version),
        "definition": "SHA-256 của f32 little-endian RGB xen kẽ: f32(v16)/65535.0 * gain, gain = max(R,G,B)/min(R,G,B) của camera_whitebalance (float32); rawpy highlight_mode=Reconstruct(n)",
        "files": entries,
    }
    out_json.parent.mkdir(parents=True, exist_ok=True)
    out_json.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("đã ghi", out_json)
    return 0


if __name__ == "__main__":
    sys.exit(main())
