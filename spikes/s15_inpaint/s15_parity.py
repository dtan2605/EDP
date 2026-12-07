"""Spike S-15 (ma nem di): so dau ra LaMa float32 cua tract voi onnxruntime tren cung vung cat 512x512 cua anh that.
Buoc 1 (prep): ghi <ten>.img.f32 va <ten>.mask.f32 cho moi diem; chay onnxruntime, ghi <ten>.ort.f32.
Buoc 2 (sau khi chay vi du Rust s15_tract_parity): so <ten>.tract.f32 voi <ten>.ort.f32 trong vung lo va toan anh.
Dung: python s15_parity.py prep <anh.jpg> <thu muc>  |  python s15_parity.py cmp <thu muc>"""
import os, sys, json
import numpy as np, cv2
import onnxruntime as ort

ort.set_default_logger_severity(3)
MODEL = r"E:\tools\models\s15\lama_fp32.onnx"
POINTS = {"hair_R": (3183, 1150), "finger_R": (3253, 1195), "lip": (3002, 1056), "eye": (3141, 806), "fly": (4258, 3391)}
C, R = 512, 38

def prep(src, out):
    os.makedirs(out, exist_ok=True)
    img = cv2.imread(src)[:, :, ::-1]
    H, W = img.shape[:2]
    so = ort.SessionOptions(); so.log_severity_level = 3
    sess = ort.InferenceSession(MODEL, so, providers=["CPUExecutionProvider"])
    yy, xx = np.mgrid[0:C, 0:C]
    hole = (np.sqrt((xx - C / 2 + 0.5) ** 2 + (yy - C / 2 + 0.5) ** 2) <= R + 3).astype(np.float32)
    for n, (x, y) in POINTS.items():
        x0 = min(max(x - C // 2, 0), W - C); y0 = min(max(y - C // 2, 0), H - C)
        crop = img[y0:y0 + C, x0:x0 + C].astype(np.float32) / 255.0
        im = np.ascontiguousarray(crop.transpose(2, 0, 1)[None])
        mk = hole[None, None]
        im.astype("<f4").tofile(os.path.join(out, f"{n}.img.f32"))
        mk.astype("<f4").tofile(os.path.join(out, f"{n}.mask.f32"))
        o = sess.run(None, {"image": im, "mask": mk})[0]
        o.astype("<f4").tofile(os.path.join(out, f"{n}.ort.f32"))
    np.save(os.path.join(out, "hole.npy"), hole)
    print("prep ok", ",".join(POINTS))

def cmp(out):
    hole = np.load(os.path.join(out, "hole.npy")) > 0.5
    res = {}
    for n in POINTS:
        a = np.fromfile(os.path.join(out, f"{n}.ort.f32"), dtype="<f4").reshape(3, C, C)
        b = np.fromfile(os.path.join(out, f"{n}.tract.f32"), dtype="<f4").reshape(3, C, C)
        d = np.abs(a - b)
        a8 = np.clip(a, 0, 255).round(); b8 = np.clip(b, 0, 255).round()
        d8 = np.abs(a8 - b8)
        res[n] = {"max_abs_f32": float(d.max()), "mean_abs_in_hole": float(d[:, hole].mean()),
                  "max_8bit_in_hole": int(d8[:, hole].max()), "pct_8bit_diff_in_hole": float((d8[:, hole] > 0).mean() * 100)}
        print(n, res[n])
    json.dump(res, open(os.path.join(out, "parity.json"), "w"), indent=1)

if __name__ == "__main__":
    if sys.argv[1] == "prep":
        prep(sys.argv[2], sys.argv[3])
    else:
        cmp(sys.argv[2])
