"""Spike S-15 (ma nem di): so sanh cach xoa vat the va bu nen tren anh that cua chu du an.
Moi diem: che mot dom tron ban kinh r (pixel anh goc) o cho con nguyen, va bang tung phuong phap tren vung cat 512x512,
dan lai CHI trong mat na (mep mem 3 px) nen ngoai vung khong doi; do sai lech trong vung so voi anh goc (dap an).
Diem 'fly' la con ruoi that (khong co dap an): chi xem bang mat.
Dung: python spikes/s15_inpaint/s15.py <anh.jpg> <thu muc ra>"""
import json, os, sys, time
import numpy as np, cv2
import onnxruntime as ort

ort.set_default_logger_severity(3)
MODELS = r"E:\tools\models\s15"
SRC, OUT = sys.argv[1], sys.argv[2]
os.makedirs(OUT, exist_ok=True)
img = cv2.imread(SRC)[:, :, ::-1].copy()  # RGB uint8
H, W = img.shape[:2]

POINTS = {  # toa do anh goc 5568x3712
    "hair_L": (2502, 917), "hair_R": (3183, 1150), "finger_L": (2780, 1223), "finger_R": (3253, 1195),
    "cheek": (2947, 890), "lip": (3002, 1056), "eye": (3141, 806), "sash_S": (2585, 3002),
    "ground": (834, 2502), "fly": (4258, 3391),
}
RADII = [35, 60]
C = 512

so = ort.SessionOptions(); so.log_severity_level = 3
migan = ort.InferenceSession(os.path.join(MODELS, "migan_pipeline_v2.onnx"), so, providers=["CPUExecutionProvider"])
lama = ort.InferenceSession(os.path.join(MODELS, "inpainting_lama_2025jan.onnx"), so, providers=["CPUExecutionProvider"])
lama32 = ort.InferenceSession(os.path.join(MODELS, "lama_fp32.onnx"), so, providers=["CPUExecutionProvider"])

def crop_box(x, y):
    x0 = min(max(x - C // 2, 0), W - C); y0 = min(max(y - C // 2, 0), H - C)
    return x0, y0

def hole_mask(r):
    yy, xx = np.mgrid[0:C, 0:C]
    d = np.sqrt((xx - C / 2 + 0.5) ** 2 + (yy - C / 2 + 0.5) ** 2)
    return d, (d <= r)

def m_telea(crop, hole):
    return cv2.inpaint(np.ascontiguousarray(crop[:, :, ::-1]), hole.astype(np.uint8) * 255, 5, cv2.INPAINT_TELEA)[:, :, ::-1]

def m_ns(crop, hole):
    return cv2.inpaint(np.ascontiguousarray(crop[:, :, ::-1]), hole.astype(np.uint8) * 255, 5, cv2.INPAINT_NS)[:, :, ::-1]

def m_migan(crop, hole):
    im = crop.transpose(2, 0, 1)[None].astype(np.uint8)
    mk = np.where(hole, 0, 255).astype(np.uint8)[None, None]
    out = migan.run(None, {"image": im, "mask": mk})[0][0]
    return out.transpose(1, 2, 0)

def m_lama(crop, hole, sess=None):
    im = (crop.astype(np.float32) / 255.0).transpose(2, 0, 1)[None]
    mk = hole.astype(np.float32)[None, None]
    out = (sess or lama).run(None, {"image": im, "mask": mk})[0][0]
    out = out.transpose(1, 2, 0)
    if out.max() <= 1.5:  # mot so ban xuat tra 0..1
        out = out * 255.0
    return np.clip(out, 0, 255).round().astype(np.uint8)

def m_lama32(crop, hole):
    return m_lama(crop, hole, lama32)

RING = 6

def dilate(mask, px):
    k = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (2 * px + 1, 2 * px + 1))
    return cv2.dilate(mask.astype(np.uint8), k) > 0

def harmonic_offset(crop, fill, hole, wide, iters=600):
    """Chinh lech tong: mo hinh va vung `wide` (rong hon `hole` RING px); tren vanh wide \\ hole biet dap an nen do d = goc - fill;
    noi suy dieu hoa (Laplace, Jacobi) d vao trong `hole` roi cong bu. Tra ve fill da chinh (chi dung trong hole)."""
    ys, xs = np.where(wide)
    y0, y1, x0, x1 = max(ys.min() - 2, 0), min(ys.max() + 3, C), max(xs.min() - 2, 0), min(xs.max() + 3, C)
    d = crop[y0:y1, x0:x1].astype(np.float64) - fill[y0:y1, x0:x1].astype(np.float64)
    hm = hole[y0:y1, x0:x1]
    v = np.where(hm[..., None], 0.0, d)
    for _ in range(iters):
        avg = 0.25 * (np.roll(v, 1, 0) + np.roll(v, -1, 0) + np.roll(v, 1, 1) + np.roll(v, -1, 1))
        v = np.where(hm[..., None], avg, d)
    out = fill.astype(np.float64).copy()
    out[y0:y1, x0:x1] += np.where(hm[..., None], v, 0.0)
    return np.clip(out, 0, 255).round().astype(np.uint8)

def m_lama_fix(crop, hole):
    wide = dilate(hole, RING)
    return harmonic_offset(crop, m_lama(crop, wide), hole, wide)

def m_migan_fix(crop, hole):
    wide = dilate(hole, RING)
    return harmonic_offset(crop, m_migan(crop, wide), hole, wide)

def m_harm(crop, hole, iters=3000):
    """Noi suy dieu hoa (Laplace, Jacobi) tu vien: ung vien thay Telea trong Rust (khong co OpenCV)."""
    ys, xs = np.where(hole)
    y0, y1, x0, x1 = max(ys.min() - 2, 0), min(ys.max() + 3, C), max(xs.min() - 2, 0), min(xs.max() + 3, C)
    v = crop[y0:y1, x0:x1].astype(np.float64)
    hm = hole[y0:y1, x0:x1]
    known = v.copy()
    v = np.where(hm[..., None], known[~hm].mean(axis=0), known)
    for _ in range(iters):
        avg = 0.25 * (np.roll(v, 1, 0) + np.roll(v, -1, 0) + np.roll(v, 1, 1) + np.roll(v, -1, 1))
        v = np.where(hm[..., None], avg, known)
    out = crop.copy()
    out[y0:y1, x0:x1] = np.clip(v, 0, 255).round().astype(np.uint8)
    return out

METHODS = {"telea": m_telea, "ns": m_ns, "migan": m_migan, "lama": m_lama, "lama_fix": m_lama_fix, "lama32": m_lama32, "harm": m_harm}
if os.environ.get("S15_ONLY"):
    METHODS = {k: METHODS[k] for k in os.environ["S15_ONLY"].split(",")}

def blend(crop, fill, d, r):
    a = np.clip((r + 3 - d) / 3.0, 0, 1)[..., None]  # 1 trong r, mem 3 px ra ngoai
    return (crop * (1 - a) + fill.astype(np.float64) * a).round().astype(np.uint8)

rows = {}
for name, (x, y) in POINTS.items():
    x0, y0 = crop_box(x, y)
    crop = img[y0:y0 + C, x0:x0 + C].copy()
    for r in ([38] if name == "fly" else RADII):
        d, hole = hole_mask(r)
        hole_fill = d <= r + 3
        res = {}
        tiles = [crop]
        for mname, fn in METHODS.items():
            t = time.perf_counter()
            fill = fn(crop, hole_fill)
            ms = (time.perf_counter() - t) * 1000
            out = blend(crop, fill, d, r)
            core = d <= r
            outside = d > r + 3
            diff = np.abs(out.astype(np.int16) - crop.astype(np.int16))
            mae = float(diff[core].mean())
            mse = float((diff[core].astype(np.float64) ** 2).mean())
            psnr = 99.0 if mse == 0 else 10 * np.log10(255 ** 2 / mse)
            res[mname] = {"mae": round(mae, 2), "psnr": round(psnr, 2), "ms": round(ms), "outside_max": int(diff[outside].max())}
            tiles.append(out)
        rows[f"{name}_r{r}"] = res
        z = 3 if r == 35 or name == "fly" else 2
        half = int(r * 2.2)
        cc = C // 2
        zoom = [cv2.resize(np.ascontiguousarray(t[cc - half:cc + half, cc - half:cc + half]), (2 * half * z, 2 * half * z), interpolation=cv2.INTER_NEAREST) for t in tiles]
        sheet = np.hstack([np.pad(t, ((0, 0), (0, 6), (0, 0)), constant_values=20) for t in zoom])
        cv2.imwrite(os.path.join(OUT, f"{name}_r{r}.jpg"), sheet[:, :, ::-1], [cv2.IMWRITE_JPEG_QUALITY, 92])
        print(name, r, {k: (v["mae"], v["psnr"], v["ms"], v["outside_max"]) for k, v in res.items()}, flush=True)
json.dump(rows, open(os.path.join(OUT, "metrics.json"), "w"), indent=1)
