"""Spike S-7 (spec GĐ2g mục 3.8): đo mặt nạ mềm của model MediaPipe Multiclass cho lớp da và lớp người. Chỉ in số và mã ảnh `xNN` (hoặc nef, arw, cr2, cr3, r6); không mở ảnh, không in tên tệp.

Tái dùng bước chuẩn bị ảnh đã kiểm của GĐ2d (`tools/mask/skin_reference.py`: nhân 2^EV, kẹp, trung bình theo diện tích về 256 x 256, Rec.2020 -> sRGB, mã hóa, 2v-1), tính theo khối hàng để bớt bộ nhớ.

Dùng: py -X utf8 tools/mask/subject_probe.py <thư mục samples> <edp-raw-cli.exe> <model .onnx> <thư mục e1 (nef arw cr2 cr3 r6 .f32 và .json)> <thư mục report của edp-auto (run42 GĐ2f)> <mapping.csv của GĐ2d> <thư mục facesynthetics_100_raw> <thư mục ra>
Cần `E:\\msys64\\mingw64\\bin` trong PATH (`. E:\\tools\\edp-env.ps1`) để `edp-raw-cli` nạp LibRaw. EV chuẩn hóa lấy từ `analysis.exposure_ev` trong `*.neutral-muse.report.json`."""
import csv
import importlib.util
import json
import shutil
import statistics
import subprocess
import sys
from pathlib import Path

import numpy as np
import onnxruntime as ort
from PIL import Image

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("skin_reference", HERE / "skin_reference.py")
sr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sr)

N = sr.N
OLD = ["nef", "arw", "cr2", "cr3", "r6"]  # theo thứ tự các dòng của manifest.csv


def prepare_chunked(img_lin, ev, rows=512):
    """Cùng kết quả với sr.prepare (mục 3.2) nhưng cộng dồn theo khối hàng (kẹp từng phần tử nên chia khối là chính xác)."""
    h, w, _ = img_lin.shape
    wy, wx = sr.area_matrix(h), sr.area_matrix(w)
    small = np.zeros((N, N, 3), dtype=np.float64)
    for a in range(0, h, rows):
        b = min(a + rows, h)
        x = np.clip(np.where(np.isfinite(img_lin[a:b]), img_lin[a:b].astype(np.float64) * (2.0 ** ev), 0.0), 0.0, 1.0)
        small += np.einsum("ih,hwc,jw->ijc", wy[:, a:b], x, wx, optimize=True)
    srgb_lin = np.clip(small @ sr.M_REC2020_TO_SRGB.T, 0.0, 1.0)
    return (2.0 * sr.srgb_encode(srgb_lin) - 1.0).astype(np.float32)[None]


def stats(y):
    """y: 1 x 256 x 256 x 6 đầu ra của model."""
    y = y[0].astype(np.float64)
    # Đầu ra thô của model là logit (không phải xác suất; tổng 6 lớp khác 1): ghi thống kê thô rồi áp softmax tất định theo từng ô.
    raw_min, raw_max, raw_sum_min, raw_sum_max = float(y.min()), float(y.max()), float(y.sum(-1).min()), float(y.sum(-1).max())
    e = np.exp(y - y.max(-1, keepdims=True))
    p = e / e.sum(-1, keepdims=True)
    s = p.sum(-1)
    y = p
    skin = p[..., 2] + p[..., 3]
    person = 1.0 - p[..., 0]
    arg = y.argmax(-1)
    return {
        "sum_min": raw_sum_min, "sum_max": raw_sum_max, "val_min": raw_min, "val_max": raw_max, "psum_min": float(s.min()), "psum_max": float(s.max()),
        "skin_soft": float(skin.mean()), "skin_arg": float(np.isin(arg, (2, 3)).mean()),
        "person_soft": float(person.mean()), "person_arg": float((arg != 0).mean()),
        "person_ge05": float((person >= 0.5).mean()), "person_edge": float(((person > 0.2) & (person < 0.8)).mean()),
        "skin_ge05": float((skin >= 0.5).mean()), "skin_edge": float(((skin > 0.2) & (skin < 0.8)).mean()),
    }, skin, person


def iou(a, b):
    inter, union = float((a & b).sum()), float((a | b).sum())
    return inter / union if union else 1.0


def run_image(sess, name, img, ev):
    y = sess.run(None, {name: prepare_chunked(img, ev)})[0]
    return stats(y)


def load_f32(path):
    meta = json.loads(path.with_suffix(".json").read_text(encoding="utf-8"))
    return np.fromfile(path, dtype="<f4").reshape(meta["height"], meta["width"], 3)


def main():
    a = sys.argv[1:]
    if len(a) != 8:
        print(__doc__)
        sys.exit(64)
    samples, cli, model, e1, reports, mapping, synth, out = (Path(a[0]), a[1], a[2], Path(a[3]), Path(a[4]), Path(a[5]), Path(a[6]), Path(a[7]))
    out.mkdir(parents=True, exist_ok=True)
    sess = ort.InferenceSession(model, providers=["CPUExecutionProvider"])
    name = sess.get_inputs()[0].name

    # ---- phần A: 100 ảnh tổng hợp có nhãn (S-4, GĐ2d)
    rows_a, iou_skin, iou_person, soft_skin, soft_person = [], [], [], [], []
    for i in range(100):
        stem = f"{i:06d}"
        srgb = np.array(Image.open(synth / f"{stem}.png").convert("RGB")).astype(np.float64) / 255.0
        lin = (sr.srgb_decode(srgb) @ sr.M_SRGB_TO_REC2020.T).astype(np.float32)
        st, skin, person = stats(sess.run(None, {name: prepare_chunked(lin, 0.0)})[0])
        seg = np.array(Image.open(synth / f"{stem}_seg.png"))
        seg = seg[..., 0] if seg.ndim == 3 else seg
        gt_skin = np.isin(seg, sr.GT_SKIN).astype(np.float64)
        gt_person = (seg != 0).astype(np.float64)
        h, w = gt_skin.shape
        down = lambda m: np.einsum("ih,hw,jw->ij", sr.area_matrix(h), m, sr.area_matrix(w), optimize=True)
        gs, gp = down(gt_skin) >= 0.5, down(gt_person) >= 0.5
        iou_skin.append(iou(skin >= 0.5, gs))
        iou_person.append(iou(person >= 0.5, gp))
        soft_skin.append(float(np.minimum(skin, gs).sum() / max(np.maximum(skin, gs).sum(), 1e-9)))
        soft_person.append(float(np.minimum(person, gp).sum() / max(np.maximum(person, gp).sum(), 1e-9)))
        rows_a.append({"id": stem, **st})
    summ_a = {
        "n": 100, "sum_min": min(r["sum_min"] for r in rows_a), "sum_max": max(r["sum_max"] for r in rows_a),
        "val_min": min(r["val_min"] for r in rows_a), "val_max": max(r["val_max"] for r in rows_a), "psum_min": min(r["psum_min"] for r in rows_a), "psum_max": max(r["psum_max"] for r in rows_a),
        "iou_skin_mean": statistics.mean(iou_skin), "iou_skin_median": statistics.median(iou_skin),
        "iou_person_mean": statistics.mean(iou_person), "iou_person_median": statistics.median(iou_person),
        "soft_iou_skin_mean": statistics.mean(soft_skin), "soft_iou_person_mean": statistics.mean(soft_person),
        "person_edge_mean": statistics.mean(r["person_edge"] for r in rows_a), "skin_edge_mean": statistics.mean(r["skin_edge"] for r in rows_a),
    }

    # ---- phần B: 42 ảnh RAW
    ev_of = {}
    for rp in reports.glob("*.neutral-muse.report.json"):
        r = json.loads(rp.read_text(encoding="utf-8"))
        if r.get("status") == "ok":
            ev_of[rp.name.split(".neutral-muse.")[0]] = r["analysis"]["exposure_ev"]
    code_stem = {r["code"]: Path(r["relative_path"]).stem for r in csv.DictReader(open(mapping, encoding="utf-8"))}
    code_path = {r["code"]: samples / r["relative_path"] for r in csv.DictReader(open(mapping, encoding="utf-8"))}
    manifest = list(csv.DictReader(open(samples / "manifest.csv", encoding="utf-8")))
    old_stem = {OLD[i]: Path(row["file"].replace("\\", "/")).stem for i, row in enumerate(manifest[:5])}
    jobs = [(c, code_stem[c], code_path[c]) for c in sorted(code_stem)] + [(c, old_stem[c], None) for c in OLD]
    rows_b = []
    tmp = out / "tmp"
    for code, stem, path in jobs:
        if stem not in ev_of:
            rows_b.append({"id": code, "status": "không có EV"})
            continue
        try:
            if path is None:
                img = load_f32(e1 / f"{code}.f32")
            else:
                shutil.rmtree(tmp, ignore_errors=True)
                tmp.mkdir(parents=True)
                r = subprocess.run([cli, "decode", str(path), "--out", str(tmp)], capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=900)
                if r.returncode != 0:
                    rows_b.append({"id": code, "status": f"giải mã lỗi {r.returncode}"})
                    continue
                f32 = next(tmp.glob("*.f32"))
                img = load_f32(f32)
            st, _, _ = stats(sess.run(None, {name: prepare_chunked(img, ev_of[stem])})[0])
            rows_b.append({"id": code, "ev": ev_of[stem], "status": "ok", **st})
            print(code, "person_soft %.4f skin_soft %.4f" % (st["person_soft"], st["skin_soft"]), flush=True)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    ok = [r for r in rows_b if r.get("status") == "ok"]
    keys = ["id", "status", "ev", "sum_min", "sum_max", "val_min", "val_max", "psum_min", "psum_max", "skin_soft", "skin_arg", "skin_ge05", "skin_edge", "person_soft", "person_arg", "person_ge05", "person_edge"]
    with open(out / "s7_images.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys, extrasaction="ignore")
        w.writeheader()
        w.writerows(rows_b)
    ps = sorted(r["person_soft"] for r in ok)
    q = lambda v, p: v[min(len(v) - 1, int(p * len(v)))]
    summ_b = {"n_ok": len(ok), "n": len(rows_b), "person_soft_quantiles": {str(p): q(ps, p) for p in (0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0)},
              "sum_min": min(r["sum_min"] for r in ok), "sum_max": max(r["sum_max"] for r in ok), "psum_min": min(r["psum_min"] for r in ok), "psum_max": max(r["psum_max"] for r in ok),
              "named": {r["id"]: {k: round(r[k], 4) for k in ("ev", "person_soft", "person_ge05", "skin_soft", "skin_ge05", "person_edge")} for r in ok if r["id"] in ("x30", "x07", "x04", "nef", "x13", "x28", "x32")}}
    (out / "s7_summary.json").write_text(json.dumps({"A": summ_a, "B": summ_b}, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({"A": summ_a, "B": summ_b}, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
