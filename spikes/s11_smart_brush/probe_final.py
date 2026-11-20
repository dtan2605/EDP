"""S-11 vòng cuối (mã ném đi; tiêu chí 4 của spec GĐ1d6c3b2): đo chất lượng bằng chính thuật toán ĐÃ CÀI (bản numpy tham chiếu `tools/mask/smart_reference.py`: miền tính chỉ gồm dấu cọ và vòng viền 1 ô,
lõi 0,2R, δ theo `snap`, làm mịn [1 2 1]/4) trên 100 ảnh có nhãn và nét giả lập của S-11 (đường gấp khúc 3 đoạn, tâm cách biên 0,3R đến 1,0R, R = 8 px, dấu cọ cứng), 50 ảnh sau.
Đo: phần tràn được cắt, vật thể mất oan, IoU trong dấu cọ, ở snap 1, 25, 50, 75, 100.
Dùng: spikes\\.venv\\Scripts\\python.exe -X utf8 spikes\\s11_smart_brush\\probe_final.py <thư mục facesynthetics_100_raw> <tệp json ra>"""
import importlib.util
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.argv_backup = sys.argv
spec = importlib.util.spec_from_file_location("sref", ROOT / "tools" / "mask" / "smart_reference.py")
sref = importlib.util.module_from_spec(spec)
sys.argv = [sys.argv[0], str(ROOT / "target" / "review" / "g1d6c3b2" / "_unused.json")]
spec.loader.exec_module(sref)
sys.argv = sys.argv_backup
sys.path.insert(0, str(HERE))
import probe as P  # noqa: E402
import probe_snap as S  # noqa: E402

SNAPS = (1, 25, 50, 75, 100)


def feat_of(rgb8):
    c = rgb8.astype(np.float64) / 255.0
    lin = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return 100.0 * np.sqrt(lin)


def stroke_from_mask_points(pts, w):
    """pts: danh sách (x, y) pixel → nét vector (phần mười nghìn), bán kính R pixel, dấu cọ cứng."""
    flat = []
    for x, y in pts:
        flat += [int(round(x / w * 10000)), int(round(y / w * 10000))]
    return {"mode": "add", "radius": int(round(S.R / w * 10000)), "hardness": 100, "pts": flat}


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    res = {s: {"spill": [], "lost": [], "iou": []} for s in SNAPS}
    plain_iou = []
    ncases = 0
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
        feat = feat_of(rgb8)
        for name, tg in targets.items():
            got = S.snap_scribble_pts(tg, rng) if hasattr(S, "snap_scribble_pts") else None
            if got is None:
                continue
            pts = got
            st = stroke_from_mask_points(pts, w)
            cov, _, _ = sref.stroke_cov(w, h, {**st, "snap": 0})
            foot = cov > 0
            gt = tg & foot
            spill = foot & ~tg
            if spill.sum() == 0:
                continue
            ncases += 1
            plain_iou.append(float(np.minimum(cov, gt.astype(float)).sum() / max(np.maximum(cov, gt.astype(float)).sum(), 1e-9)))
            for sn in SNAPS:
                c = sref.snapped_cov(feat, {**st, "snap": sn})
                # theo độ phủ liên tục so với cọ thường (không nhị phân hóa: viền mềm 1 ô của dấu cọ không bị tính là mất)
                res[sn]["spill"].append(1.0 - c[spill].sum() / max(cov[spill].sum(), 1e-9))
                res[sn]["lost"].append(1.0 - c[gt].sum() / max(cov[gt].sum(), 1e-9))
                inter = np.minimum(c, gt.astype(float)).sum()
                res[sn]["iou"].append(float(inter / max(np.maximum(c, gt.astype(float)).sum(), 1e-9)))
    summary = {"cases": ncases, "plain_iou": float(np.mean(plain_iou)), "by_snap": {str(s): {k: float(np.mean(v)) for k, v in d.items()} for s, d in res.items()}}
    Path(out).write_text(json.dumps(summary, indent=1), encoding="utf-8")
    print("cases", ncases, "plain IoU", round(summary["plain_iou"], 4))
    for s in SNAPS:
        d = summary["by_snap"][str(s)]
        print(f"snap {s:3d}: tran duoc cat {d['spill']:.3f} | vat the mat oan {d['lost']:.3f} | IoU {d['iou']:.3f}")


if __name__ == "__main__":
    main()
