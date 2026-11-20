"""Spike S-11, vòng 2 (mã ném đi): cọ "cắt theo biên" (snap): nét bôi dày 2R đặt SÁT biên vật thể nên tràn ra ngoài; kết quả mong muốn = phần vật thể nằm dưới nét bôi.

Khác vòng 1 (`probe.py`, nét nằm sâu trong vật thể, lan ra cả cửa sổ): ở đây vùng cho phép F = dấu nét bôi (đường gấp khúc dày 2R), kết quả chỉ nằm trong F; IoU đo trong F: dự đoán so với (nhãn ∩ F).
Hạt giống tiền cảnh = lõi nét (đường tâm dày 3 px, nằm trong vật thể); hạt giống nền = mọi điểm ngoài F trong khung cắt. Tâm nét cách biên vật thể 0,3R đến 1,0R (nên tràn ra ngoài).
Mốc: "chỉ cọ thường" (kết quả = F, không bắt biên) và "tô trọn F".
B3 khoảng cách trắc địa với chi phí cạnh = ΔLab + 0,05 và luật FG nếu d_fg <= d_bg + delta (delta dò lưới); các ứng viên khác như vòng 1.
Dùng: spikes\\.venv\\Scripts\\python.exe -X utf8 spikes\\s11_smart_brush\\probe_snap.py <thư mục facesynthetics_100_raw> <thư mục ra>
"""
import json
import sys
import time
from pathlib import Path

import cv2
import numpy as np
from PIL import Image
from scipy import ndimage
from scipy.sparse.csgraph import dijkstra
from skimage.color import rgb2lab

sys.path.insert(0, str(Path(__file__).resolve().parent))
import probe as P  # noqa: E402

R = P.R


def snap_scribble(target, rng):
    """Đường gấp khúc 3 đoạn có tâm trong vật thể và cách biên 0,3R đến 1,0R. Trả (dấu F, lõi) hoặc None."""
    dist = ndimage.distance_transform_edt(target)
    ok = (dist >= 0.3 * R) & (dist <= 1.0 * R)
    ys, xs = np.nonzero(ok)
    if len(ys) < 50:
        return None
    for _ in range(60):
        i = rng.integers(len(ys))
        pts = [(int(xs[i]), int(ys[i]))]
        for _ in range(3):
            for _ in range(40):
                ang = rng.uniform(0, 2 * np.pi)
                ln = rng.uniform(15, 50)
                nx, ny = int(pts[-1][0] + ln * np.cos(ang)), int(pts[-1][1] + ln * np.sin(ang))
                if 0 <= nx < target.shape[1] and 0 <= ny < target.shape[0] and ok[ny, nx]:
                    seg = np.zeros(target.shape, np.uint8)
                    cv2.line(seg, pts[-1], (nx, ny), 1, 3)
                    if target[seg.astype(bool)].all():
                        pts.append((nx, ny))
                        break
        if len(pts) >= 3:
            arr = np.array(pts, np.int32)
            core, foot = np.zeros(target.shape, np.uint8), np.zeros(target.shape, np.uint8)
            cv2.polylines(core, [arr], False, 1, 3)
            cv2.polylines(foot, [arr], False, 1, 2 * R)
            core, foot = core.astype(bool), foot.astype(bool)
            if target[core].all() and (foot & ~target).sum() > 0.05 * foot.sum():  # có tràn ra ngoài thật
                global LAST_PTS
                LAST_PTS = list(pts)
                return foot, core
    return None


LAST_PTS = None


def snap_scribble_pts(target, rng):
    """Như `snap_scribble` nhưng trả các điểm (x, y) của đường gấp khúc (để dựng nét vector)."""
    r = snap_scribble(target, rng)
    return list(LAST_PTS) if r else None


def crop_of(foot):
    ys, xs = np.nonzero(foot)
    h, w = foot.shape
    return max(ys.min() - 2, 0), min(ys.max() + 3, h), max(xs.min() - 2, 0), min(xs.max() + 3, w)


def m_flood(lab, core, foot, tau):
    d = np.linalg.norm(lab - lab[core].mean(0), axis=-1)
    ok = (d < tau) & foot
    cc, _ = ndimage.label(ok)
    ids = np.unique(cc[core & ok])
    return np.isin(cc, ids[ids > 0]) | core


def m_geo(lab, core, foot, delta):
    h, w, _ = lab.shape
    g = P.graph(lab, 0, None)
    # chi phí cạnh = ΔLab + 0,5 trong P.graph; trừ 0,45 để còn ΔLab + 0,05
    g.data = np.maximum(g.data - 0.45, 0.05)
    df = dijkstra(g, directed=True, indices=np.flatnonzero(core.ravel()), min_only=True)
    bg = ~foot
    if not bg.any():
        return foot
    db = dijkstra(g, directed=True, indices=np.flatnonzero(bg.ravel()), min_only=True)
    return ((df <= db + delta).reshape(h, w) & foot) | core


def m_slic(lab, core, foot, tau, rgb8):
    return P.method_c(lab, core, tau, rgb8) & foot | core


def m_grab(rgb8, core, foot):
    mask = np.full(core.shape, cv2.GC_BGD, np.uint8)
    mask[foot] = cv2.GC_PR_FGD
    mask[core] = cv2.GC_FGD
    bgd, fgd = np.zeros((1, 65)), np.zeros((1, 65))
    cv2.grabCut(cv2.cvtColor(rgb8, cv2.COLOR_RGB2BGR), mask, None, bgd, fgd, 3, cv2.GC_INIT_WITH_MASK)
    return ((mask == cv2.GC_FGD) | (mask == cv2.GC_PR_FGD)) & foot


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    cases = []
    for i in range(100):
        rgb8 = np.array(Image.open(src / f"{i:06d}.png").convert("RGB"))
        seg = np.array(Image.open(src / f"{i:06d}_seg.png"))
        seg = seg[..., 0] if seg.ndim == 3 else seg
        targets = {"skin": np.isin(seg, P.GT_SKIN), "person": seg != 0}
        for lb in np.unique(seg):
            if lb not in (0, 255) and (seg == lb).mean() >= 0.03:
                targets[f"label{lb}"] = seg == lb
        rng = np.random.default_rng(2000 + i)
        for name, tg in targets.items():
            r = snap_scribble(tg, rng)
            if r:
                cases.append((i, name, rgb8, tg, r[0], r[1]))
    print(f"{len(cases)} ca, {len({c[0] for c in cases})} ảnh", flush=True)
    cand = {
        "A_flood": [("tau", t) for t in (4, 6, 10, 15, 20, 30)],
        "B3_geo": [("delta", d) for d in (1, 2, 4, 8, 16, 32)],
        "C_slic": [("tau", t) for t in (4, 6, 10, 15, 20, 30)],
        "D_grabcut": [("-", 0)],
    }
    rows, base = [], []
    for ci, (i, name, rgb8, tg, foot, core) in enumerate(cases):
        y0, y1, x0, x1 = crop_of(foot)
        c_rgb, c_tg, c_ft, c_co = rgb8[y0:y1, x0:x1], tg[y0:y1, x0:x1], foot[y0:y1, x0:x1], core[y0:y1, x0:x1]
        lab = rgb2lab(c_rgb.astype(np.float64) / 255.0)
        gt = c_tg & c_ft
        split = "tune" if i < 50 else "eval"
        base.append((split, P.iou(c_ft, gt), P.iou(c_co, gt)))
        for m, params in cand.items():
            for pn, pv in params:
                t = time.perf_counter()
                if m == "A_flood":
                    pr = m_flood(lab, c_co, c_ft, pv)
                elif m == "B3_geo":
                    pr = m_geo(lab, c_co, c_ft, pv)
                elif m == "C_slic":
                    pr = m_slic(lab, c_co, c_ft, pv, c_rgb)
                else:
                    pr = m_grab(c_rgb, c_co, c_ft)
                ms = (time.perf_counter() - t) * 1000
                rows.append((m, f"{pn}={pv}", split, P.iou(pr, gt), ms))
        if ci % 50 == 0:
            print(f"  ca {ci}/{len(cases)}", flush=True)
    res = {"cases": len(cases), "R": R, "baseline_plain_brush_iou": {s: float(np.mean([b[1] for b in base if b[0] == s])) for s in ("tune", "eval")},
           "baseline_core_only_iou": {s: float(np.mean([b[2] for b in base if b[0] == s])) for s in ("tune", "eval")}, "methods": {}}
    for m in cand:
        by = {}
        for r in rows:
            if r[0] == m:
                by.setdefault(r[1], []).append(r)
        tune = {p: np.mean([x[3] for x in v if x[2] == "tune"]) for p, v in by.items()}
        best = max(tune, key=tune.get)
        ious = np.array([x[3] for x in by[best] if x[2] == "eval"])
        res["methods"][m] = {"best_param_on_tune": best, "tune_iou": float(tune[best]), "eval_iou_mean": float(ious.mean()), "eval_iou_median": float(np.median(ious)),
                             "eval_share_iou_ge_0.8": float((ious >= 0.8).mean()), "eval_share_iou_lt_0.5": float((ious < 0.5).mean()),
                             "mean_ms_python": float(np.mean([x[4] for x in by[best]])), "all_params_tune_iou": {p: float(v) for p, v in tune.items()}}
    (out / "s11_snap_summary.json").write_text(json.dumps(res, indent=1, ensure_ascii=False), encoding="utf-8")
    print("mốc cọ thường (F):", res["baseline_plain_brush_iou"], "| chỉ lõi:", res["baseline_core_only_iou"])
    for m, v in res["methods"].items():
        print(m, v["best_param_on_tune"], "tune", round(v["tune_iou"], 4), "| eval mean", round(v["eval_iou_mean"], 4), "median", round(v["eval_iou_median"], 4),
              ">=0.8:", round(v["eval_share_iou_ge_0.8"], 3), "<0.5:", round(v["eval_share_iou_lt_0.5"], 3), "| ms", round(v["mean_ms_python"], 1))
        print("   lưới:", {k: round(x, 3) for k, x in v["all_params_tune_iou"].items()})


if __name__ == "__main__":
    main()
