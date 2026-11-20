"""Spike S-8, phần xem bằng mắt: với vài ảnh RAW, ghép (ảnh | mặt nạ phóng song tuyến tính | guided r8 eps1e-3 | guided r16 eps1e-2), hàng trên là mặt nạ da, hàng dưới là mặt nạ người.
Ảnh có thể chứa người: công cụ này chỉ ghi tệp (chủ dự án xem), không in gì ngoài mã ảnh.
Dùng: py -X utf8 tools/mask/guided_view.py <thư mục có <mã>.f32 và <mã>.json> <model .onnx> <thư mục ra> <mã1:EV1,mã2:EV2,...>
"""
import importlib.util
import json
import sys
from pathlib import Path

import cv2
import numpy as np
import onnxruntime as ort
from PIL import Image

HERE = Path(__file__).resolve().parent


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


sp = load("subject_probe")  # prepare_chunked, load_f32
gp = load("guided_probe")  # softmax_masks, upsample_bilinear, guided
sr = sp.sr
LONG = 640


def main():
    d, model, out, items = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]), sys.argv[4].split(",")
    out.mkdir(parents=True, exist_ok=True)
    sess = ort.InferenceSession(model, providers=["CPUExecutionProvider"])
    inp = sess.get_inputs()[0].name
    for item in items:
        code, ev = item.split(":")
        img = sp.load_f32(d / f"{code}.f32")
        skin, person = gp.softmax_masks(sess.run(None, {inp: sp.prepare_chunked(img, float(ev))})[0])
        h0, w0 = img.shape[:2]
        k = LONG / max(h0, w0)
        h, w = round(h0 * k), round(w0 * k)
        small = cv2.resize(img, (w, h), interpolation=cv2.INTER_AREA).astype(np.float64)
        srgb = np.clip(small @ sr.M_REC2020_TO_SRGB.T, 0, 1)
        enc = np.where(srgb > 0.0031308, 1.055 * np.power(srgb, 1 / 2.4) - 0.055, 12.92 * srgb)
        rgb8 = np.clip(enc * 255 + 0.5, 0, 255).astype(np.uint8)
        guide = enc @ np.array([0.2126, 0.7152, 0.0722])
        rows = []
        for m in (skin, person):
            a = gp.upsample_bilinear(m, h, w)
            b1 = gp.guided(guide, a, 8, 1e-3)
            b2 = gp.guided(guide, a, 16, 1e-2)
            g = lambda q: np.repeat((np.clip(q, 0, 1) * 255 + 0.5).astype(np.uint8)[..., None], 3, axis=2)
            rows.append(np.concatenate([rgb8, g(a), g(b1), g(b2)], axis=1))
        sheet = np.concatenate(rows, axis=0)
        Image.fromarray(sheet).save(out / f"{code}_mask_guided.jpg", quality=90)
        print(code, "ghi", sheet.shape)


if __name__ == "__main__":
    main()
