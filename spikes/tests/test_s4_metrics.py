import numpy as np
from s4_mask_model.metrics import iou, mean_iou_by_group


def test_iou_known_values():
    a = np.zeros((4, 4), bool); a[:2] = True
    b = np.zeros((4, 4), bool); b[:, :2] = True
    assert abs(iou(a, b) - (4 / 12)) < 1e-12
    assert iou(a, a) == 1.0


def test_iou_empty_both_is_one():
    z = np.zeros((3, 3), bool)
    assert iou(z, z) == 1.0


def test_mean_iou_by_group():
    r = mean_iou_by_group([("sáng", 0.9), ("sáng", 0.7), ("tối", 0.5)])
    assert abs(r["sáng"] - 0.8) < 1e-12 and r["tối"] == 0.5 and abs(r["ALL"] - (2.1 / 3)) < 1e-12
