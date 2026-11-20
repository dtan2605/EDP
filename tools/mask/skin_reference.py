"""Tham chiếu numpy độc lập cho `edp-mask` (spec GĐ2d mục 3.5, 3.8 điểm 2 và 3).

Đổi 100 ảnh FaceSynthetics (sRGB 8-bit, ảnh tổng hợp) sang `.f32` tuyến tính Rec.2020 (định dạng `ImageBuf` của dự án), rồi tự cài bước chuẩn bị ảnh
của mục 3.2 (nhân 2^EV, kẹp, trung bình theo diện tích, ma trận, mã hóa sRGB, 2v-1) và chạy onnxruntime (CPU) để lấy `skin_fraction` tham chiếu.
Không dùng mã Rust. Ghi `reference.json` kèm tỷ lệ da theo nhãn.

Dùng: py -X utf8 tools/mask/skin_reference.py <thư mục ảnh FaceSynthetics> <tệp model .onnx> <thư mục ra>
"""
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
import onnxruntime as ort
from PIL import Image

ort.set_default_logger_severity(3)  # chỉ lỗi (onnxruntime in cảnh báo `tf_half_pixel_for_nn` cho model này)
N = 256
GT_SKIN = (1, 2, 7, 8, 12)  # ánh xạ nhãn của S-4
SKIN_CLASSES = (2, 3)
EV = 0.0

D65 = (0.3127, 0.3290)
SRGB_P = ((0.640, 0.330), (0.300, 0.600), (0.150, 0.060))
BT2020_P = ((0.708, 0.292), (0.170, 0.797), (0.131, 0.046))


def rgb_to_xyz(p, white):
    xy = lambda c: np.array([c[0] / c[1], 1.0, (1 - c[0] - c[1]) / c[1]])
    prim = np.stack([xy(c) for c in p], axis=1)  # cột = màu cơ bản
    w = xy(white)
    s = np.linalg.solve(prim, w)
    return prim * s


M_REC2020_TO_SRGB = np.linalg.inv(rgb_to_xyz(SRGB_P, D65)) @ rgb_to_xyz(BT2020_P, D65)
M_SRGB_TO_REC2020 = np.linalg.inv(M_REC2020_TO_SRGB)


def srgb_decode(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def srgb_encode(v):
    return np.where(v > 0.0031308, 1.055 * np.power(v, 1 / 2.4) - 0.055, 12.92 * v)


def area_matrix(n):
    """Ma trận N × n: hàng i có trọng số phủ diện tích của ô i trên n pixel, chuẩn hóa tổng bằng 1."""
    step = n / N
    m = np.zeros((N, n), dtype=np.float64)
    for i in range(N):
        a, b = i * step, (i + 1) * step
        for s in range(int(np.floor(a)), min(int(np.ceil(b)), n)):
            m[i, s] = min(s + 1, b) - max(s, a)
    return m / step


def prepare(img_lin, ev):
    """img_lin: H × W × 3 float tuyến tính Rec.2020 -> 1 × 256 × 256 × 3 float32 trong [-1, 1] (mục 3.2)."""
    h, w, _ = img_lin.shape
    x = np.clip(np.where(np.isfinite(img_lin), img_lin.astype(np.float64) * (2.0 ** ev), 0.0), 0.0, 1.0)
    wy, wx = area_matrix(h), area_matrix(w)
    small = np.einsum("ih,hwc,jw->ijc", wy, x, wx, optimize=True)
    srgb_lin = np.clip(small @ M_REC2020_TO_SRGB.T, 0.0, 1.0)
    return (2.0 * srgb_encode(srgb_lin) - 1.0).astype(np.float32)[None]


def main():
    data_dir, model, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    sess = ort.InferenceSession(str(model), providers=["CPUExecutionProvider"])
    name = sess.get_inputs()[0].name
    files, ref, gt, hw = [], [], [], None
    for i in range(100):
        stem = f"{i:06d}"
        srgb = np.array(Image.open(data_dir / f"{stem}.png").convert("RGB")).astype(np.float64) / 255.0
        lin2020 = (srgb_decode(srgb) @ M_SRGB_TO_REC2020.T).astype(np.float32)
        lin2020.tofile(out / f"{stem}.f32")  # HWC, little-endian (máy x86)
        back = np.fromfile(out / f"{stem}.f32", dtype="<f4").reshape(lin2020.shape)
        x = prepare(back, EV)
        y = sess.run(None, {name: x})[0]
        cls = y.argmax(-1)
        ref.append(float(np.isin(cls, SKIN_CLASSES).mean()))
        seg = np.array(Image.open(data_dir / f"{stem}_seg.png"))
        seg = seg[..., 0] if seg.ndim == 3 else seg
        gt.append(float(np.isin(seg, GT_SKIN).mean()))
        files.append(stem)
        hw = list(lin2020.shape[:2])
    ref_a, gt_a = np.array(ref), np.array(gt)
    summary = {
        "model_sha256": hashlib.sha256(model.read_bytes()).hexdigest(),
        "ev": EV,
        "height_width": hw,
        "files": files,
        "ref_fraction": ref,
        "gt_fraction": gt,
        "corr_ref_vs_gt": float(np.corrcoef(ref_a, gt_a)[0, 1]),
        "mae_ref_vs_gt": float(np.abs(ref_a - gt_a).mean()),
        "bias_ref_vs_gt": float((ref_a - gt_a).mean()),
    }
    (out / "reference.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    print("100 ảnh: tương quan tham chiếu so nhãn %.4f, MAE %.4f, bias %+.4f" % (summary["corr_ref_vs_gt"], summary["mae_ref_vs_gt"], summary["bias_ref_vs_gt"]))


if __name__ == "__main__":
    main()
