"""S-11 vòng 3 (mã ném đi): như vòng 2b nhưng không gian đặc trưng = 100 * sqrt(sRGB tuyến tính) (chỉ cần sqrt, dùng được ở WASM và native) thay cho Lab; dò lại delta."""
import sys
from pathlib import Path
import numpy as np
from PIL import Image
sys.path.insert(0, str(Path(__file__).resolve().parent))
import probe as P
import probe_snap as S

def feat(rgb8):
    c = rgb8.astype(np.float64) / 255.0
    lin = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return 100.0 * np.sqrt(lin)

src = Path(sys.argv[1])
deltas = (4, 8, 12, 16, 24, 32, 48)
res = {d: {"spill_removed": [], "object_lost": [], "iou": [], "split": []} for d in deltas}
base_iou = {"tune": [], "eval": []}
for i in range(100):
    rgb8 = np.array(Image.open(src / f"{i:06d}.png").convert("RGB"))
    seg = np.array(Image.open(src / f"{i:06d}_seg.png")); seg = seg[..., 0] if seg.ndim == 3 else seg
    targets = {"skin": np.isin(seg, P.GT_SKIN), "person": seg != 0}
    for lb in np.unique(seg):
        if lb not in (0, 255) and (seg == lb).mean() >= 0.03:
            targets[f"label{lb}"] = seg == lb
    rng = np.random.default_rng(2000 + i)
    split = "tune" if i < 50 else "eval"
    for name, tg in targets.items():
        r = S.snap_scribble(tg, rng)
        if not r:
            continue
        foot, core = r
        y0, y1, x0, x1 = S.crop_of(foot)
        f, c, t = foot[y0:y1, x0:x1], core[y0:y1, x0:x1], tg[y0:y1, x0:x1]
        x = feat(rgb8[y0:y1, x0:x1])
        gt, spill = t & f, f & ~t
        base_iou[split].append(P.iou(f, gt))
        for d in deltas:
            pr = S.m_geo(x, c, f, d)
            q = res[d]
            q["spill_removed"].append(1.0 - (pr & spill).sum() / max(spill.sum(), 1)); q["object_lost"].append(1.0 - (pr & gt).sum() / max(gt.sum(), 1)); q["iou"].append(P.iou(pr, gt)); q["split"].append(split)
print("mốc cọ thường IoU:", {k: round(float(np.mean(v)), 3) for k, v in base_iou.items()})
for d in deltas:
    q = res[d]
    out = []
    for sp in ("tune", "eval"):
        ix = [j for j, s in enumerate(q["split"]) if s == sp]
        out.append(f"{sp}: cắt {np.mean([q['spill_removed'][j] for j in ix]):.3f} mất {np.mean([q['object_lost'][j] for j in ix]):.3f} IoU {np.mean([q['iou'][j] for j in ix]):.3f}")
    print(f"delta={d:3d} | " + " | ".join(out))
