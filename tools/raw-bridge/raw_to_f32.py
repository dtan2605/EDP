"""Cầu nối RAW tạm cho gói ảnh duyệt GĐ1b1 (mã ném đi, không thay `edp-raw` của phần (c)).

Giải mã một tệp RAW bằng rawpy (LibRaw) giống bước decode của spike S-1: cân bằng trắng của máy, không tự sáng,
16-bit, Rec.2020 tuyến tính, demosaic AHD; chuyển sang float32 trong [0, 1]; thu nhỏ bằng trung bình khối trong ánh sáng
tuyến tính (đúng về vật lý); ghi `<tên>.f32` (RGB float32 little-endian xen kẽ) và `<tên>.json` ({"width","height"}).

Dùng (từ thư mục gốc dự án, bằng venv của spikes):
    spikes\\.venv\\Scripts\\python.exe tools\\raw-bridge\\raw_to_f32.py <tệp RAW> --out target\\review\\b1\\raw [--long-edge 800]
    spikes\\.venv\\Scripts\\python.exe tools\\raw-bridge\\raw_to_f32.py --selftest <thư mục> (kiểm logic, không cần RAW)
Chỉ chạy trên tệp mà chủ dự án chọn. Không mở, không gửi ảnh đi đâu; chỉ ghi tệp số ra máy.
"""
import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np


def block_average(a, f):
    """Trung bình khối f x f của ảnh (H, W, 3) float32; cắt phần dư ở rìa phải và dưới."""
    h, w = a.shape[0] // f * f, a.shape[1] // f * f
    return a[:h, :w].reshape(h // f, f, w // f, f, 3).mean(axis=(1, 3), dtype=np.float32)


def factor_for(shape, long_edge):
    return max(1, math.ceil(max(shape[0], shape[1]) / long_edge))


def downsample(a, long_edge):
    f = factor_for(a.shape, long_edge)
    return block_average(a, f) if f > 1 else a


def write_f32(out_dir, name, a):
    out_dir.mkdir(parents=True, exist_ok=True)
    a = np.ascontiguousarray(a, dtype="<f4")
    (out_dir / f"{name}.f32").write_bytes(a.tobytes())
    (out_dir / f"{name}.json").write_text(json.dumps({"width": int(a.shape[1]), "height": int(a.shape[0])}), encoding="utf-8")


def decode_linear_rec2020(path):
    import rawpy  # chỉ cần khi giải mã thật

    with rawpy.imread(str(path)) as raw:
        rgb16 = raw.postprocess(use_camera_wb=True, no_auto_bright=True, output_bps=16,
                                output_color=rawpy.ColorSpace.Rec2020, gamma=(1, 1),
                                demosaic_algorithm=rawpy.DemosaicAlgorithm.AHD)
    return rgb16.astype(np.float32) / 65535.0


def selftest(out_dir):
    # 1) trung bình khối đúng trên mảng hằng và mảng dốc
    c = np.full((8, 8, 3), 0.25, dtype=np.float32)
    assert np.allclose(block_average(c, 4), 0.25) and block_average(c, 4).shape == (2, 2, 3)
    ramp = np.tile(np.arange(8, dtype=np.float32)[None, :, None], (8, 1, 3))
    avg = block_average(ramp, 2)
    assert np.allclose(avg[0, :, 0], [0.5, 2.5, 4.5, 6.5]), avg[0, :, 0]
    # 2) cắt phần dư và hệ số thu nhỏ
    assert block_average(np.zeros((9, 10, 3), np.float32), 4).shape == (2, 2, 3)
    assert factor_for((4000, 6000), 800) == 8 and factor_for((500, 700), 800) == 1
    assert downsample(np.zeros((4000, 6000, 3), np.float32), 800).shape == (500, 750, 3)
    # 3) ghi và đọc lại tiêu đề, độ dài tệp
    sample = np.stack([np.linspace(0, 1, 96, dtype=np.float32)[None, :].repeat(64, 0)] * 3, axis=-1)
    write_f32(out_dir, "selftest_sample", sample)
    meta = json.loads((out_dir / "selftest_sample.json").read_text(encoding="utf-8"))
    assert meta == {"width": 96, "height": 64}
    back = np.frombuffer((out_dir / "selftest_sample.f32").read_bytes(), dtype="<f4").reshape(64, 96, 3)
    assert np.array_equal(back, sample)
    print("selftest đạt; đã ghi mẫu tổng hợp vào", out_dir / "selftest_sample.f32")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("raw", nargs="?", help="tệp RAW do chủ dự án chọn")
    ap.add_argument("--out", help="thư mục đích")
    ap.add_argument("--long-edge", type=int, default=800)
    ap.add_argument("--selftest", metavar="DIR", help="kiểm logic và ghi mẫu tổng hợp vào DIR")
    a = ap.parse_args()
    if a.selftest:
        selftest(Path(a.selftest))
        return 0
    if not a.raw or not a.out:
        ap.error("cần <tệp RAW> và --out (hoặc dùng --selftest)")
    img = downsample(decode_linear_rec2020(a.raw), a.long_edge)
    name = Path(a.raw).stem
    write_f32(Path(a.out), name, img)
    print(f"đã ghi {name}.f32 ({img.shape[1]}x{img.shape[0]}) vào {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
