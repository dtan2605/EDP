import json
from pathlib import Path

import numpy as np

from s4_mask_model.eval_mediapipe import iou_with_ignore, tercile_groups

JSON_PATH = Path(__file__).resolve().parents[2] / "docs" / "spikes" / "S-4-mediapipe-eval.json"


def test_iou_with_ignore_drops_ignored_pixels():
    pred = np.array([[1, 1, 0, 0]], bool)
    gt = np.array([[1, 0, 0, 1]], bool)
    ignore = np.array([[0, 0, 0, 1]], bool)
    # Bỏ pixel cuối: pred∧gt=1, pred∨gt=2 -> 0.5
    assert abs(iou_with_ignore(pred, gt, ignore) - 0.5) < 1e-12
    # Không bỏ pixel nào: pred∧gt=1, pred∨gt=3 -> 1/3
    assert abs(iou_with_ignore(pred, gt, np.zeros_like(ignore)) - 1 / 3) < 1e-12


def test_tercile_groups_equal_split_by_luminance():
    lum = [10.0, 90.0, 50.0, 30.0, 70.0, 20.0]
    names = tercile_groups(lum)
    # Sắp tăng dần: 10,20 (toi); 30,50 (vua); 70,90 (sang)
    assert list(names) == ["toi", "sang", "vua", "vua", "sang", "toi"]


def test_eval_json_has_required_keys():
    data = json.loads(JSON_PATH.read_text(encoding="utf-8"))
    required = {
        "dataset_url", "images", "model_sha256", "runtime_versions", "mapping",
        "skin_miou", "hair_miou", "background_miou", "skin_miou_by_group",
        "worst_group_name", "worst_group_skin_miou", "latency_ms_median",
        "ignore_pixel_fraction", "skin_miou_ge_0_7723", "worst_group_within_0_102",
    }
    assert required <= set(data)
    assert set(data["skin_miou_by_group"]) == {"toi", "vua", "sang"}
