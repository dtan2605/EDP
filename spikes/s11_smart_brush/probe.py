"""Spike S-11 (cọ thông minh, mã ném đi): thuật toán nào bắt biên vật thể tốt nhất từ một nét bôi nằm trong vật thể?

Dữ liệu: 100 ảnh FaceSynthetics 512 x 512 có nhãn (S-4). Mục tiêu mỗi ảnh: da (hợp), người (nhãn != 0) và từng nhãn chiếm >= 3% diện tích (trừ nền).
Nét bôi giả lập: đường gấp khúc 3 đoạn, tâm nằm trong mục tiêu đã co lại (khoảng cách >= R + 2), dày 2R (R = 8 px, 1,6% cạnh dài), nằm trọn trong mục tiêu.
Cửa sổ làm việc: khung bao nét bôi nới ra PAD = 6R mỗi phía; IoU đo TRONG cửa sổ (mục tiêu và vùng dự đoán đều cắt theo cửa sổ).
Bốn ứng viên: A lan theo màu (flood fill Lab), B khoảng cách trắc địa tiền cảnh so với nền (hạt giống nền = viền cửa sổ), C siêu điểm ảnh SLIC + lan theo màu, D GrabCut (OpenCV, mức trần để so).
Ngưỡng của từng cách chọn trên 50 ảnh đầu (dò lưới), báo kết quả trên 50 ảnh sau (không dò). Thời gian là Python (scipy, OpenCV), chỉ để so tương đối, KHÔNG phải thời gian Rust.
Dùng: spikes\\.venv\\Scripts\\python.exe -X utf8 spikes\\s11_smart_brush\\probe.py <thư mục facesynthetics_100_raw> <thư mục ra>
"""
import json
import sys
import time
from pathlib import Path

import cv2
import numpy as np
from PIL import Image
from scipy import ndimage
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra
from skimage.color import rgb2lab
from skimage.segmentation import slic

R = 8
PAD = 6 * R
GT_SKIN = (1, 2, 7, 8, 12)


def scribble(target, rng):
    """Đường gấp khúc 3 đoạn nằm trọn trong `target` (dày 2R). Trả None nếu mục tiêu quá nhỏ."""
    dist = ndimage.distance_transform_edt(target)
    ys, xs = np.nonzero(dist >= R + 2)
    if len(ys) < 50:
        return None
    for _ in range(40):
        i = rng.integers(len(ys))
        pts = [(int(xs[i]), int(ys[i]))]
        for _ in range(3):
            for _ in range(30):
                ang = rng.uniform(0, 2 * np.pi)
                ln = rng.uniform(20, 70)
                nx, ny = int(pts[-1][0] + ln * np.cos(ang)), int(pts[-1][1] + ln * np.sin(ang))
                if 0 <= nx < target.shape[1] and 0 <= ny < target.shape[0] and dist[ny, nx] >= R + 2:
                    seg = np.zeros(target.shape, np.uint8)
                    cv2.line(seg, pts[-1], (nx, ny), 1, 2 * R)
                    if target[seg.astype(bool)].all():
                        pts.append((nx, ny))
                        break
        if len(pts) >= 3:
            st = np.zeros(target.shape, np.uint8)
            cv2.polylines(st, [np.array(pts, np.int32)], False, 1, 2 * R)
            st = st.astype(bool)
            if target[st].all():
                return st
    return None


def window_of(st):
    ys, xs = np.nonzero(st)
    h, w = st.shape
    return max(ys.min() - PAD, 0), min(ys.max() + PAD + 1, h), max(xs.min() - PAD, 0), min(xs.max() + PAD + 1, w)


def method_a(lab, st, tau):
    d = np.linalg.norm(lab - lab[st].mean(0), axis=-1)
    lab_cc, _ = ndimage.label(d < tau)
    ids = np.unique(lab_cc[st & (d < tau)])
    return np.isin(lab_cc, ids[ids > 0]) | st


def graph(lab, beta, mu):
    h, w, _ = lab.shape
    idx = np.arange(h * w).reshape(h, w)
    rows, cols, wts = [], [], []
    node = np.linalg.norm(lab - mu, axis=-1) if beta else None
    for dy, dx in ((0, 1), (1, 0)):
        a = idx[: h - dy, : w - dx].ravel()
        b = idx[dy:, dx:].ravel()
        c = np.linalg.norm(lab[: h - dy, : w - dx] - lab[dy:, dx:], axis=-1).ravel() + 0.5
        if beta:
            c = c + beta * 0.5 * (node[: h - dy, : w - dx].ravel() + node[dy:, dx:].ravel())
        rows += [a, b]
        cols += [b, a]
        wts += [c, c]
    return coo_matrix((np.concatenate(wts), (np.concatenate(rows), np.concatenate(cols))), shape=(h * w, h * w)).tocsr()


def method_b(lab, st, kappa, beta):
    h, w, _ = lab.shape
    g = graph(lab, beta, lab[st].mean(0) if beta else None)
    border = np.zeros((h, w), bool)
    border[0, :] = border[-1, :] = border[:, 0] = border[:, -1] = True
    border &= ~st
    df = dijkstra(g, directed=True, indices=np.flatnonzero(st.ravel()), min_only=True)
    db = dijkstra(g, directed=True, indices=np.flatnonzero(border.ravel()), min_only=True)
    return (df < kappa * db).reshape(h, w) | st


def method_c(lab, st, tau, rgb8):
    h, w, _ = lab.shape
    n = max(int(h * w / 144), 20)
    sp = slic(rgb8, n_segments=n, compactness=10, start_label=0, convert2lab=True)
    k = sp.max() + 1
    cnt = np.bincount(sp.ravel(), minlength=k).astype(float)
    mean = np.stack([np.bincount(sp.ravel(), weights=lab[..., c].ravel(), minlength=k) for c in range(3)], 1) / np.maximum(cnt, 1)[:, None]
    adj = set()
    for a, b in ((sp[:, :-1], sp[:, 1:]), (sp[:-1, :], sp[1:, :])):
        m = a != b
        adj |= set(zip(a[m].tolist(), b[m].tolist())) | set(zip(b[m].tolist(), a[m].tolist()))
    nb = [[] for _ in range(k)]
    for a, b in adj:
        nb[a].append(b)
    covered = np.bincount(sp[st], minlength=k) / np.maximum(cnt, 1)
    fg = set(np.flatnonzero(covered >= 0.3).tolist())
    if not fg:
        return st
    mu = lab[st].mean(0)
    stack = list(fg)
    while stack:
        s = stack.pop()
        for t in nb[s]:
            if t not in fg and np.linalg.norm(mean[t] - mu) < tau:
                fg.add(t)
                stack.append(t)
    return np.isin(sp, list(fg)) | st


def method_d(rgb8, st):
    h, w, _ = st.shape + (0,)
    mask = np.full(st.shape, cv2.GC_PR_BGD, np.uint8)
    mask[ndimage.binary_dilation(st, iterations=2 * R)] = cv2.GC_PR_FGD
    mask[st] = cv2.GC_FGD
    mask[0, :] = mask[-1, :] = mask[:, 0] = mask[:, -1] = cv2.GC_BGD
    mask[st] = cv2.GC_FGD
    bgd, fgd = np.zeros((1, 65)), np.zeros((1, 65))
    cv2.grabCut(cv2.cvtColor(rgb8, cv2.COLOR_RGB2BGR), mask, None, bgd, fgd, 3, cv2.GC_INIT_WITH_MASK)
    return (mask == cv2.GC_FGD) | (mask == cv2.GC_PR_FGD)


def iou(a, b):
    u = (a | b).sum()
    return float((a & b).sum() / u) if u else 1.0


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    cases = []
    for i in range(100):
        rgb8 = np.array(Image.open(src / f"{i:06d}.png").convert("RGB"))
        seg = np.array(Image.open(src / f"{i:06d}_seg.png"))
        seg = seg[..., 0] if seg.ndim == 3 else seg
        targets = {"skin": np.isin(seg, GT_SKIN), "person": seg != 0}
        for lb in np.unique(seg):
            if lb not in (0, 255) and (seg == lb).mean() >= 0.03:
                targets[f"label{lb}"] = seg == lb
        rng = np.random.default_rng(1000 + i)
        for name, tg in targets.items():
            st = scribble(tg, rng)
            if st is not None:
                cases.append((i, name, rgb8, tg, st))
    print(f"{len(cases)} ca (ảnh x mục tiêu), {len({c[0] for c in cases})} ảnh")

    cand = {
        "A_flood": [("tau", t) for t in (6, 10, 15, 20, 30)],
        "B_geo": [("kappa", k) for k in (0.6, 0.8, 1.0, 1.3, 1.7)],
        "B2_geo_prior": [("kappa", k) for k in (0.6, 0.8, 1.0, 1.3, 1.7)],
        "C_slic": [("tau", t) for t in (6, 10, 15, 20, 30)],
        "D_grabcut": [("-", 0)],
    }
    rows = []  # (method, param, split, iou, ms, case idx)
    base = []
    labs = {}
    for ci, (i, name, rgb8, tg, st) in enumerate(cases):
        y0, y1, x0, x1 = window_of(st)
        w_rgb, w_tg, w_st = rgb8[y0:y1, x0:x1], tg[y0:y1, x0:x1], st[y0:y1, x0:x1]
        lab = rgb2lab(w_rgb.astype(np.float64) / 255.0)
        split = "tune" if i < 50 else "eval"
        base.append((split, iou(w_st, w_tg)))
        for m, params in cand.items():
            for pn, pv in params:
                t = time.perf_counter()
                if m == "A_flood":
                    pr = method_a(lab, w_st, pv)
                elif m == "B_geo":
                    pr = method_b(lab, w_st, pv, 0)
                elif m == "B2_geo_prior":
                    pr = method_b(lab, w_st, pv, 0.5)
                elif m == "C_slic":
                    pr = method_c(lab, w_st, pv, w_rgb)
                else:
                    pr = method_d(w_rgb, w_st)
                ms = (time.perf_counter() - t) * 1000
                rows.append((m, f"{pn}={pv}", split, iou(pr, w_tg), ms, ci, int(w_tg.size)))
        if ci % 25 == 0:
            print(f"  ca {ci}/{len(cases)}", flush=True)

    res = {"cases": len(cases), "R": R, "pad": PAD, "baseline_stroke_only": {s: float(np.mean([b[1] for b in base if b[0] == s])) for s in ("tune", "eval")}, "methods": {}}
    for m in cand:
        by = {}
        for r in rows:
            if r[0] == m:
                by.setdefault(r[1], []).append(r)
        tune = {p: np.mean([x[3] for x in v if x[2] == "tune"]) for p, v in by.items()}
        best = max(tune, key=tune.get)
        ev = [x for x in by[best] if x[2] == "eval"]
        ious = np.array([x[3] for x in ev])
        res["methods"][m] = {
            "best_param_on_tune": best,
            "tune_iou": float(tune[best]),
            "eval_iou_mean": float(ious.mean()),
            "eval_iou_median": float(np.median(ious)),
            "eval_share_iou_ge_0.8": float((ious >= 0.8).mean()),
            "eval_share_iou_lt_0.5": float((ious < 0.5).mean()),
            "mean_ms_python": float(np.mean([x[4] for x in by[best]])),
            "all_params_tune_iou": {p: float(v) for p, v in tune.items()},
        }
    (out / "s11_summary.json").write_text(json.dumps(res, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(res["baseline_stroke_only"]))
    for m, v in res["methods"].items():
        print(m, v["best_param_on_tune"], "tune", round(v["tune_iou"], 4), "| eval mean", round(v["eval_iou_mean"], 4), "median", round(v["eval_iou_median"], 4),
              ">=0.8:", round(v["eval_share_iou_ge_0.8"], 3), "<0.5:", round(v["eval_share_iou_lt_0.5"], 3), "| ms", round(v["mean_ms_python"], 1))
    # chép nhãn ca để dựng bảng so sánh
    np.save(out / "cases.npy", np.array([(c[0], c[1]) for c in cases], dtype=object), allow_pickle=True)


if __name__ == "__main__":
    main()
