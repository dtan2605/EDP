"""S-11 điều tra (mã ném đi): vì sao thuật toán đã cài mất oan nhiều hơn spike? Thử biến thể của `snapped_cov` (numpy): (A) bản đã cài; (B) không làm mịn; (C) làm mịn nhưng ngưỡng so với dấu cọ là 0,5 trên (cov × m) so với F;
(D) miền tính là cả khung cắt (như spike); (E) lõi dày 3 px như spike. Báo cắt, mất oan và IoU ở snap 50 trên 50 ảnh sau.
Dùng: spikes\\.venv\\Scripts\\python.exe -X utf8 spikes\\s11_smart_brush\\probe_variants.py <thư mục facesynthetics_100_raw>"""
import importlib.util
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
spec = importlib.util.spec_from_file_location("sref", ROOT / "tools" / "mask" / "smart_reference.py")
sref = importlib.util.module_from_spec(spec)
argv = sys.argv
sys.argv = [argv[0], str(ROOT / "target" / "review" / "g1d6c3b2" / "_unused.json")]
spec.loader.exec_module(sref)
sys.argv = argv
sys.path.insert(0, str(HERE))
import probe as P  # noqa: E402
import probe_final as F  # noqa: E402
import probe_snap as S  # noqa: E402


def variant(feat, st, smooth=True, wide=False, core_px=None):
    gh, gw = feat.shape[:2]
    cov, dist, r = sref.stroke_cov(gw, gh, st)
    Fm = cov > 0
    p = np.pad(Fm, 1)
    near = p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    ring = near & ~Fm
    core_r = max(sref.CORE_FRAC * r, sref.CORE_MIN) if core_px is None else core_px
    core = Fm & (dist <= core_r)
    if wide:
        ys, xs = np.nonzero(Fm)
        box = np.zeros_like(Fm)
        box[max(ys.min() - 1, 0): ys.max() + 2, max(xs.min() - 1, 0): xs.max() + 2] = True
        dom = box
        ring = box & ~Fm
    else:
        dom = Fm | ring
    dfg, dbg = sref.geodesic(feat, dom, core), sref.geodesic(feat, dom, ring)
    m = (Fm & np.isfinite(dfg) & (dfg <= dbg + sref.delta_of(st["snap"]))).astype(float)
    m[core] = 1.0
    if smooth:
        m = sref.smooth3(m)
    return cov * m


def main():
    src = Path(sys.argv[1])
    cfgs = {"A_installed": dict(), "B_no_smooth": dict(smooth=False), "D_wide_domain": dict(wide=True), "E_core3px": dict(core_px=1.5 * 1.0 + 0.0), "BD_no_smooth_wide": dict(smooth=False, wide=True)}
    acc = {k: {"spill": [], "lost": [], "iou": []} for k in cfgs}
    for i in range(50, 100):
        rgb8 = np.array(Image.open(src / f"{i:06d}.png").convert("RGB"))
        seg = np.array(Image.open(src / f"{i:06d}_seg.png"))
        seg = seg[..., 0] if seg.ndim == 3 else seg
        h, w = seg.shape
        targets = {"skin": np.isin(seg, P.GT_SKIN), "person": seg != 0}
        for lb in np.unique(seg):
            if lb not in (0, 255) and (seg == lb).mean() >= 0.03:
                targets[f"label{lb}"] = seg == lb
        rng = np.random.default_rng(2000 + i)
        feat = F.feat_of(rgb8)
        for name, tg in targets.items():
            pts = S.snap_scribble_pts(tg, rng)
            if pts is None:
                continue
            st = {**F.stroke_from_mask_points(pts, w), "snap": 50}
            cov, _, _ = sref.stroke_cov(w, h, {**st, "snap": 0})
            foot = cov > 0
            gt, spill = tg & foot, foot & ~tg
            if spill.sum() == 0:
                continue
            for k, kw in cfgs.items():
                pr = variant(feat, st, **kw) >= 0.5
                acc[k]["spill"].append(1.0 - (pr & spill).sum() / spill.sum())
                acc[k]["lost"].append(1.0 - (pr & gt).sum() / max(gt.sum(), 1))
                acc[k]["iou"].append(P.iou(pr, gt))
    for k, v in acc.items():
        print(f"{k:20s} cat {np.mean(v['spill']):.3f} | mat oan {np.mean(v['lost']):.3f} | IoU {np.mean(v['iou']):.3f}")


if __name__ == "__main__":
    main()
