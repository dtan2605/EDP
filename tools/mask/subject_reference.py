"""Tham chiếu numpy độc lập cho `skin_luma` và `person_fraction` (spec GĐ2g mục 3.4, tiêu chí 4).

Dùng 100 ảnh FaceSynthetics đã đổi sang `.f32` (thư mục `EDP_SKIN_REF` do `tools/mask/skin_reference.py` sinh): chuẩn bị ảnh như GĐ2d (nhân 2^EV, kẹp, trung bình theo diện tích về 256 x 256,
Rec.2020 -> sRGB, mã hóa, 2v-1), chạy onnxruntime (CPU), softmax từng ô, mặt nạ da = p2 + p3, mặt nạ người = 1 - p0, rồi tính:
- `person_fraction`: phần các ô mặt nạ người có giá trị từ 0,5 trở lên;
- `skin_luma`: trung vị (phần tử thứ n // 2 của dãy tăng) của luma Rec.2020 (0,2627; 0,6780; 0,0593) x 2^EV tại các điểm lấy mẫu (x, y là bội của 4) có mặt nạ da lấy mẫu song tuyến tính >= 0,5;
  None nếu số điểm da ít hơn 0,25% số điểm lấy mẫu. Không dùng mã Rust.

Dùng: py -X utf8 tools/mask/subject_reference.py <thư mục EDP_SKIN_REF> <tệp model .onnx> <tệp ra .json> [EV, mặc định 0,5]
"""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np
import onnxruntime as ort

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("skin_reference", HERE / "skin_reference.py")
sr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sr)

LUMA = (0.2627, 0.6780, 0.0593)
THRESH, MIN_FRACTION, STEP = 0.5, 0.0025, 4
N = 256


def softmax_masks(y):
    y = y[0].astype(np.float64)
    e = np.exp(y - y.max(-1, keepdims=True))
    p = e / e.sum(-1, keepdims=True)
    return np.clip(p[..., 2] + p[..., 3], 0, 1).astype(np.float32), np.clip(1.0 - p[..., 0], 0, 1).astype(np.float32)


def sample_bilinear(mask, w, h):
    """Giá trị mặt nạ (256 x 256) tại tâm các pixel (x, y) là bội của STEP của ảnh w x h (kẹp biên), như Mask::sample."""
    xs, ys = np.arange(0, w, STEP), np.arange(0, h, STEP)
    fx = (xs + 0.5) / w * N - 0.5
    fy = (ys + 0.5) / h * N - 0.5
    x0, y0 = np.floor(fx).astype(int), np.floor(fy).astype(int)
    tx, ty = fx - np.floor(fx), fy - np.floor(fy)
    cl = lambda a: np.clip(a, 0, N - 1)
    m = mask.astype(np.float64)
    a = m[cl(y0)[:, None], cl(x0)[None, :]]
    b = m[cl(y0)[:, None], cl(x0 + 1)[None, :]]
    c = m[cl(y0 + 1)[:, None], cl(x0)[None, :]]
    d = m[cl(y0 + 1)[:, None], cl(x0 + 1)[None, :]]
    top = a * (1 - tx)[None, :] + b * tx[None, :]
    bottom = c * (1 - tx)[None, :] + d * tx[None, :]
    return top * (1 - ty)[:, None] + bottom * ty[:, None], xs, ys


def main():
    data_dir, model, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    ev = float(sys.argv[4]) if len(sys.argv) > 4 else 0.5
    ref = json.loads((data_dir / "reference.json").read_text(encoding="utf-8"))
    h, w = ref["height_width"]
    sess = ort.InferenceSession(str(model), providers=["CPUExecutionProvider"])
    name = sess.get_inputs()[0].name
    res = {}
    for stem in ref["files"]:
        img = np.fromfile(data_dir / f"{stem}.f32", dtype="<f4").reshape(h, w, 3)
        skin, person = softmax_masks(sess.run(None, {name: sr.prepare(img, ev)})[0])
        pf = float((person >= THRESH).mean())
        sk, xs, ys = sample_bilinear(skin, w, h)
        sel = sk >= THRESH
        samples = int(sel.size)
        lum = (img[np.ix_(ys, xs)].astype(np.float64) * np.array(LUMA)).sum(-1) * (2.0 ** ev)
        vals = np.sort(lum[sel])
        count = int(vals.size)
        luma = None if count == 0 or count < MIN_FRACTION * samples else float(vals[count // 2])
        res[stem] = {"person_fraction": pf, "skin_luma": luma, "count": count, "samples": samples}
    out.write_text(json.dumps({"model_sha256": ref["model_sha256"], "ev": ev, "height_width": [h, w], "results": res}, indent=1), encoding="utf-8")
    n_luma = sum(v["skin_luma"] is not None for v in res.values())
    print(f"{len(res)} ảnh, EV {ev}: {n_luma} ảnh có skin_luma; ghi {out}")


if __name__ == "__main__":
    main()
