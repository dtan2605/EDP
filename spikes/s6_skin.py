"""S-6: skin mIoU và tỷ lệ da từ đầu ra thô (256x256x6, f32 LE, NHWC).

Mã spike ném đi. Dùng: python -X utf8 s6_skin.py <thư mục đầu ra .f32> <tên>
Ghi spikes/out/s6/<tên>_skin.json. In skin mIoU và số liệu tỷ lệ da.
Cách làm: argmax trên lưới 256x256; nội suy lên 512x512 bằng nearest (lặp mỗi
ô 2x2, tương đương PIL NEAREST khi phóng đúng 2x); ánh xạ nhãn và IoU theo S-4
(eval_mediapipe.py): GT_SKIN=(1,2,7,8,12), PRED_SKIN=(2,3), bỏ pixel IGNORE 255.
"""

import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

SPIKE = Path(__file__).resolve().parent
DATA = SPIKE / "samples" / "masks_eval" / "facesynthetics_100_raw"
OUT = SPIKE / "out" / "s6"
N = 100
IGNORE = 255
GT_SKIN = (1, 2, 7, 8, 12)
PRED_SKIN = (2, 3)


def iou(pred, gt):
    union = np.logical_or(pred, gt).sum()
    return 1.0 if union == 0 else float(np.logical_and(pred, gt).sum() / union)


def main():
    ref_dir = Path(sys.argv[1])
    name = sys.argv[2]
    ious, fracs_pred, fracs_gt, cls_full = [], [], [], []
    for i in range(N):
        y = np.fromfile(ref_dir / f"{i:06d}.f32", dtype="<f4").reshape(256, 256, 6)
        cls = np.argmax(y, axis=-1).astype(np.uint8)
        cls_full.append(cls)
        pred256 = np.isin(cls, PRED_SKIN)
        pred = np.repeat(np.repeat(pred256, 2, axis=0), 2, axis=1)

        seg = np.asarray(Image.open(DATA / f"{i:06d}_seg.png"))
        if seg.ndim == 3:
            seg = seg[..., 0]
        seg = seg.astype(np.uint16)
        ignore = seg == IGNORE
        gt = np.isin(seg, GT_SKIN)
        valid = ~ignore
        ious.append(iou(pred[valid], gt[valid]))
        fracs_pred.append(float(pred[valid].mean()))
        fracs_gt.append(float(gt[valid].mean()))

    res = {
        "name": name,
        "ref_dir": str(ref_dir),
        "skin_miou": float(np.mean(ious)),
        "skin_fraction_pred_mean": float(np.mean(fracs_pred)),
        "skin_fraction_gt_mean": float(np.mean(fracs_gt)),
        "skin_fraction_pred": fracs_pred,
        "skin_fraction_gt": fracs_gt,
        "skin_iou": ious,
    }
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{name}_skin.json").write_text(
        json.dumps(res, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n"
    )
    print(f"{name}: skin_miou={res['skin_miou']:.6f} n={N}")
    print(f"{name}: frac_pred_mean={res['skin_fraction_pred_mean']:.6f} frac_gt_mean={res['skin_fraction_gt_mean']:.6f}")


if __name__ == "__main__":
    main()
