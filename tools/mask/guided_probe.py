"""Spike S-8 (GĐ2i): guided filter có cải thiện mép mặt nạ so với phóng song tuyến tính từ lưới 256 x 256 không? Chỉ in số; không mở ảnh.

Phần A (đo, có nhãn): 100 ảnh tổng hợp FaceSynthetics 512 x 512 (S-4, GĐ2d) với nhãn đầy đủ độ phân giải. Mặt nạ da (p2 + p3) và người (1 - p0) mềm 256 x 256 qua softmax
(như S-7); cách hiện tại = phóng song tuyến tính lên 512 (đúng phép của `Mask::sample`); cách mới = guided filter xám (He và cộng sự, bản gốc) dẫn đường bằng luma mã hóa
của chính ảnh, đầu vào là mặt nạ đã phóng song tuyến tính. So với nhãn: IoU ở ngưỡng 0,5, độ chính xác trong dải biên (cách biên nhãn tối đa `BAND` pixel), sai số tuyệt đối trung bình.
Dùng: py -X utf8 tools/mask/guided_probe.py <thư mục facesynthetics_100_raw> <model .onnx> <thư mục ra>
"""
import importlib.util
import json
import sys
import time
from pathlib import Path

import numpy as np
import onnxruntime as ort
from PIL import Image
from scipy import ndimage

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("skin_reference", HERE / "skin_reference.py")
sr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sr)
N = 256
BAND = 4
RADII = (2, 4, 8, 16)  # pixel ở 512 (0,4% đến 3% cạnh)
EPSS = (1e-4, 1e-3, 1e-2, 1e-1)


def softmax_masks(y):
    y = y[0].astype(np.float64)
    e = np.exp(y - y.max(-1, keepdims=True))
    p = e / e.sum(-1, keepdims=True)
    return np.clip(p[..., 2] + p[..., 3], 0, 1), np.clip(1.0 - p[..., 0], 0, 1)


def upsample_bilinear(m, h, w):
    """Giống Mask::sample: tâm ô i ở (i + 0,5) / chiều, kẹp biên."""
    fy = (np.arange(h) + 0.5) / h * N - 0.5
    fx = (np.arange(w) + 0.5) / w * N - 0.5
    y0, x0 = np.floor(fy).astype(int), np.floor(fx).astype(int)
    ty, tx = fy - y0, fx - x0
    cl = lambda a: np.clip(a, 0, N - 1)
    a = m[cl(y0)[:, None], cl(x0)[None, :]]
    b = m[cl(y0)[:, None], cl(x0 + 1)[None, :]]
    c = m[cl(y0 + 1)[:, None], cl(x0)[None, :]]
    d = m[cl(y0 + 1)[:, None], cl(x0 + 1)[None, :]]
    return (a * (1 - tx)[None, :] + b * tx[None, :]) * (1 - ty)[:, None] + (c * (1 - tx)[None, :] + d * tx[None, :]) * ty[:, None]


def box(x, r):
    return ndimage.uniform_filter(x, size=2 * r + 1, mode="nearest")


def guided(guide, p, r, eps):
    mi, mp = box(guide, r), box(p, r)
    var_i = box(guide * guide, r) - mi * mi
    cov = box(guide * p, r) - mi * mp
    a = cov / (var_i + eps)
    b = mp - a * mi
    return np.clip(box(a, r) * guide + box(b, r), 0.0, 1.0)


def iou(a, b):
    u = (a | b).sum()
    return float((a & b).sum() / u) if u else 1.0


def band_of(gt):
    return ndimage.binary_dilation(gt, iterations=BAND) & ~ndimage.binary_erosion(gt, iterations=BAND)


def metrics(q, gt, band):
    pred = q >= 0.5
    return {"iou": iou(pred, gt), "band_acc": float((pred[band] == gt[band]).mean()) if band.any() else 1.0, "mae": float(np.abs(q - gt.astype(np.float64)).mean())}


def main():
    synth, model, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    sess = ort.InferenceSession(model, providers=["CPUExecutionProvider"])
    name = sess.get_inputs()[0].name
    rows = {"base": {"skin": [], "person": []}}
    grid = {(r, e): {"skin": [], "person": []} for r in RADII for e in EPSS}
    times = []
    for i in range(100):
        stem = f"{i:06d}"
        srgb = np.array(Image.open(synth / f"{stem}.png").convert("RGB")).astype(np.float64) / 255.0
        h, w, _ = srgb.shape
        lin = (sr.srgb_decode(srgb) @ sr.M_SRGB_TO_REC2020.T).astype(np.float32)
        skin, person = softmax_masks(sess.run(None, {name: sr.prepare(lin, 0.0)})[0])
        seg = np.array(Image.open(synth / f"{stem}_seg.png"))
        seg = seg[..., 0] if seg.ndim == 3 else seg
        gts = {"skin": np.isin(seg, sr.GT_SKIN), "person": seg != 0}
        guide = srgb @ np.array([0.2126, 0.7152, 0.0722])  # luma mã hóa (sRGB) trong [0, 1]
        for kind, m in (("skin", skin), ("person", person)):
            gt, band = gts[kind], band_of(gts[kind])
            up = upsample_bilinear(m, h, w)
            rows["base"][kind].append(metrics(up, gt, band))
            for (r, e), g in grid.items():
                t = time.perf_counter()
                q = guided(guide, up, r, e)
                times.append(time.perf_counter() - t)
                g[kind].append(metrics(q, gt, band))
    mean = lambda lst, k: float(np.mean([x[k] for x in lst]))
    res = {"n": 100, "size": [h, w], "band_px": BAND, "base": {k: {m: mean(v, m) for m in ("iou", "band_acc", "mae")} for k, v in rows["base"].items()}, "grid": {}}
    for (r, e), g in grid.items():
        res["grid"][f"r{r}_eps{e}"] = {k: {m: mean(v, m) for m in ("iou", "band_acc", "mae")} | {"improved_iou": int(sum(a["iou"] > b["iou"] + 1e-9 for a, b in zip(v, rows["base"][k]))), "worse_iou": int(sum(a["iou"] < b["iou"] - 1e-9 for a, b in zip(v, rows["base"][k])))} for k, v in g.items()}
    res["guided_seconds_per_call_512"] = float(np.mean(times))
    (out / "s8_summary.json").write_text(json.dumps(res, indent=1, ensure_ascii=False), encoding="utf-8")
    print("cơ sở (song tuyến tính):", json.dumps(res["base"]))
    best = {}
    for k in ("skin", "person"):
        key = max(res["grid"], key=lambda c: res["grid"][c][k]["iou"])
        best[k] = (key, res["grid"][key][k])
        print(f"tốt nhất {k} theo IoU: {key}", json.dumps(res["grid"][key][k]))
    print("thời gian guided filter mỗi lần (512 x 512):", res["guided_seconds_per_call_512"])
    print("lưới đầy đủ ở", out / "s8_summary.json")


if __name__ == "__main__":
    main()
