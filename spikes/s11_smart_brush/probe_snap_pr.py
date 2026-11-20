"""S-11 vòng 2b (mã ném đi): với tham số tốt nhất, đo phần tràn được cắt (spill removed) và phần vật thể bị mất oan (object lost) trên 50 ảnh sau."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image
from skimage.color import rgb2lab
sys.path.insert(0, str(Path(__file__).resolve().parent))
import probe as P
import probe_snap as S

src = Path(sys.argv[1])
cfg = {"plain_brush": None, "A_flood_30": lambda lab, co, ft, rgb: S.m_flood(lab, co, ft, 30), "B3_d8": lambda lab, co, ft, rgb: S.m_geo(lab, co, ft, 8),
       "B3_d16": lambda lab, co, ft, rgb: S.m_geo(lab, co, ft, 16), "C_slic_20": lambda lab, co, ft, rgb: S.m_slic(lab, co, ft, 20, rgb)}
acc = {k: {"spill_removed": [], "object_lost": [], "iou": []} for k in cfg}
spill_px = []
for i in range(50, 100):
    rgb8 = np.array(Image.open(src / f"{i:06d}.png").convert("RGB"))
    seg = np.array(Image.open(src / f"{i:06d}_seg.png")); seg = seg[..., 0] if seg.ndim == 3 else seg
    targets = {"skin": np.isin(seg, P.GT_SKIN), "person": seg != 0}
    for lb in np.unique(seg):
        if lb not in (0, 255) and (seg == lb).mean() >= 0.03:
            targets[f"label{lb}"] = seg == lb
    rng = np.random.default_rng(2000 + i)
    for name, tg in targets.items():
        r = S.snap_scribble(tg, rng)
        if not r:
            continue
        foot, core = r
        y0, y1, x0, x1 = S.crop_of(foot)
        rgb, t, f, c = rgb8[y0:y1, x0:x1], tg[y0:y1, x0:x1], foot[y0:y1, x0:x1], core[y0:y1, x0:x1]
        lab = rgb2lab(rgb.astype(np.float64) / 255.0)
        gt = t & f
        spill = f & ~t
        spill_px.append(spill.sum())
        for k, fn in cfg.items():
            pr = f.copy() if fn is None else fn(lab, c, f, rgb)
            acc[k]["spill_removed"].append(1.0 - (pr & spill).sum() / max(spill.sum(), 1))
            acc[k]["object_lost"].append(1.0 - (pr & gt).sum() / max(gt.sum(), 1))
            acc[k]["iou"].append(P.iou(pr, gt))
print("ca:", len(spill_px), "| tràn trung bình (px):", round(float(np.mean(spill_px)), 1))
for k, v in acc.items():
    print(f"{k:12s} tràn được cắt {np.mean(v['spill_removed']):.3f} | vật thể mất oan {np.mean(v['object_lost']):.3f} | IoU {np.mean(v['iou']):.3f}")
