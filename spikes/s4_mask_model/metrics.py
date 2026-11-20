import numpy as np


def iou(pred, gt):
    pred = np.asarray(pred, dtype=bool)
    gt = np.asarray(gt, dtype=bool)
    union = np.logical_or(pred, gt).sum()
    return 1.0 if union == 0 else float(np.logical_and(pred, gt).sum() / union)


def mean_iou_by_group(rows):
    """rows: list[(group, iou)]. Trả về trung bình theo nhóm và khóa 'ALL'."""
    groups = {}
    for g, v in rows:
        groups.setdefault(g, []).append(v)
    out = {g: float(np.mean(v)) for g, v in groups.items()}
    out["ALL"] = float(np.mean([v for _, v in rows]))
    return out
