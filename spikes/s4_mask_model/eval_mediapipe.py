"""S-4: đánh giá MediaPipe Multiclass Selfie Segmentation trên bộ FaceSynthetics 100 ảnh.

Dữ liệu tổng hợp (khuôn mặt render), không phải ảnh thật. Chạy CPU.
Ánh xạ nhãn gt -> lớp mô hình là GIẢ ĐỊNH của spike (ghi trong bằng chứng), không phải kết luận.
Không ghi verdict PASS/FAIL ở đây: chỉ số liệu và hai boolean so với đề xuất đã duyệt.
"""

import datetime
import hashlib
import importlib.metadata
import json
import platform
import statistics
import sys
import time
from pathlib import Path

import mediapipe as mp
import numpy as np
from mediapipe.tasks.python import BaseOptions
from mediapipe.tasks.python.vision import ImageSegmenter, ImageSegmenterOptions
from mediapipe.tasks.python.vision.core.vision_task_running_mode import VisionTaskRunningMode
from PIL import Image

from s4_mask_model.metrics import iou, mean_iou_by_group

SPIKE_DIR = Path(__file__).resolve().parents[1]
ROOT_DIR = Path(__file__).resolve().parents[2]
MODEL_PATH = SPIKE_DIR / "s4_mask_model" / "models" / "selfie_multiclass_256x256.tflite"
MODEL_SHA256 = "c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0"
DATA_DIR = SPIKE_DIR / "samples" / "masks_eval" / "facesynthetics_100_raw"
DATASET_URL = "https://facesyntheticspubwedata.z6.web.core.windows.net/iccv-2021/dataset_100.zip"
OUT_JSON = ROOT_DIR / "docs" / "spikes" / "S-4-mediapipe-eval.json"
OUT_MD = ROOT_DIR / "docs" / "spikes" / "S-4-mediapipe-eval.md"
OVERLAY_DIR = SPIKE_DIR / "out" / "s4" / "overlay"
N_IMAGES = 100
OVERLAY_COUNT = 12

IGNORE = 255
GT_SKIN = (1, 2, 7, 8, 12)
GT_HAIR = (13,)
GT_BG = (0,)
PRED_SKIN = (2, 3)
PRED_HAIR = (1,)
PRED_BG = (0,)
GROUPS = ("toi", "vua", "sang")

# Ngưỡng đề xuất đã duyệt (chỉ so sánh, không kết luận ở đây).
SKIN_THRESHOLD = 0.7723
WORST_GAP = 0.102

# Màu cố định cho overlay (RGB).
PRED_COLORS = np.array([
    [0, 0, 0],        # 0 background
    [60, 90, 220],    # 1 hair
    [240, 170, 90],   # 2 body-skin
    [250, 120, 60],   # 3 face-skin
    [60, 180, 80],    # 4 clothes
    [160, 60, 200],   # 5 others
], dtype=np.uint8)
GT_BG_COLOR = np.array([0, 0, 0], dtype=np.uint8)
GT_SKIN_COLOR = np.array([250, 120, 60], dtype=np.uint8)
GT_HAIR_COLOR = np.array([60, 90, 220], dtype=np.uint8)
GT_OTHER_COLOR = np.array([128, 128, 128], dtype=np.uint8)
GT_IGNORE_COLOR = np.array([255, 255, 255], dtype=np.uint8)


def iou_with_ignore(pred, gt, ignore):
    """IoU chỉ trên pixel không bị IGNORE. ignore: mask True tại pixel bỏ qua."""
    valid = ~np.asarray(ignore, dtype=bool)
    return iou(np.asarray(pred, dtype=bool)[valid], np.asarray(gt, dtype=bool)[valid])


def tercile_groups(luminance):
    """Chia chỉ số ảnh thành 3 nhóm gần bằng nhau theo độ sáng tăng dần.

    Trả về mảng tên nhóm (toi/vua/sang) cùng độ dài với luminance.
    Đây là proxy theo độ sáng, KHÔNG phải thang tông da.
    """
    lum = np.asarray(luminance, dtype=float)
    order = np.argsort(lum, kind="stable")
    parts = np.array_split(order, 3)
    names = np.empty(len(lum), dtype=object)
    for name, idx in zip(GROUPS, parts):
        names[idx] = name
    return names


def _load(i):
    rgb = np.asarray(Image.open(DATA_DIR / f"{i:06d}.png").convert("RGB"), dtype=np.uint8)
    seg_img = Image.open(DATA_DIR / f"{i:06d}_seg.png")
    seg = np.asarray(seg_img)
    if seg.ndim == 3:
        ch0 = seg[..., 0]
        same = np.array_equal(seg[..., 0], seg[..., 1]) and np.array_equal(seg[..., 0], seg[..., 2])
        if not same:
            raise RuntimeError(f"seg {i} có ba kênh khác nhau")
        seg = ch0
    return rgb, seg.astype(np.uint16)


def _masks(seg):
    ignore = seg == IGNORE
    skin = np.isin(seg, GT_SKIN)
    hair = np.isin(seg, GT_HAIR)
    bg = np.isin(seg, GT_BG)
    return ignore, skin, hair, bg


def _colorize(pred_cls, gt_skin, gt_hair, gt_bg, ignore):
    pred_rgb = PRED_COLORS[pred_cls]
    gt_rgb = np.empty(pred_cls.shape + (3,), dtype=np.uint8)
    gt_rgb[:] = GT_OTHER_COLOR
    gt_rgb[gt_bg] = GT_BG_COLOR
    gt_rgb[gt_skin] = GT_SKIN_COLOR
    gt_rgb[gt_hair] = GT_HAIR_COLOR
    gt_rgb[ignore] = GT_IGNORE_COLOR
    return pred_rgb, gt_rgb


def main():
    sys.stdout.reconfigure(encoding="utf-8")

    raw = MODEL_PATH.read_bytes()
    sha = hashlib.sha256(raw).hexdigest()
    if sha != MODEL_SHA256:
        raise RuntimeError(f"sha256 mô hình không khớp: {sha}")
    print(f"Mô hình OK, sha256={sha}")

    options = ImageSegmenterOptions(
        base_options=BaseOptions(model_asset_path=str(MODEL_PATH)),
        running_mode=VisionTaskRunningMode.IMAGE,
        output_confidence_masks=True,
        output_category_mask=False,
    )
    segmenter = ImageSegmenter.create_from_options(options)

    images = [_load(i) for i in range(N_IMAGES)]
    mp_inputs = [mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb) for rgb, _ in images]

    # Warm-up: 1 lần gọi trước khi đo.
    segmenter.segment(mp_inputs[0])

    latencies = []
    mask_sizes = set()
    n_class_mismatch = 0
    total_px = 0
    total_ignore = 0
    per_image = []
    overlay_idx = set(np.linspace(0, N_IMAGES - 1, OVERLAY_COUNT).round().astype(int).tolist())
    OVERLAY_DIR.mkdir(parents=True, exist_ok=True)

    for i, ((rgb, seg), mp_img) in enumerate(zip(images, mp_inputs)):
        t0 = time.perf_counter()
        result = segmenter.segment(mp_img)
        latencies.append((time.perf_counter() - t0) * 1000.0)

        conf = [m.numpy_view() for m in result.confidence_masks]
        if len(conf) != 6:
            raise RuntimeError(f"Số confidence mask là {len(conf)}, kỳ vọng 6")
        stack = np.stack([c.reshape(c.shape[0], c.shape[1]) for c in conf], axis=0)
        mask_sizes.add((int(stack.shape[1]), int(stack.shape[2])))
        pred_cls = np.argmax(stack, axis=0).astype(np.uint8)
        if pred_cls.shape != seg.shape:
            n_class_mismatch += 1
            pred_cls = np.asarray(Image.fromarray(pred_cls).resize(
                (seg.shape[1], seg.shape[0]), Image.NEAREST), dtype=np.uint8)

        ignore, gt_skin, gt_hair, gt_bg = _masks(seg)
        p_skin = np.isin(pred_cls, PRED_SKIN)
        p_hair = np.isin(pred_cls, PRED_HAIR)
        p_bg = np.isin(pred_cls, PRED_BG)

        s = iou_with_ignore(p_skin, gt_skin, ignore)
        h = iou_with_ignore(p_hair, gt_hair, ignore)
        b = iou_with_ignore(p_bg, gt_bg, ignore)

        lum = (0.2126 * rgb[..., 0] + 0.7152 * rgb[..., 1] + 0.0722 * rgb[..., 2]).astype(float)
        skin_lum = float(lum[gt_skin].mean()) if gt_skin.any() else float("nan")

        total_px += seg.size
        total_ignore += int(ignore.sum())
        per_image.append({"id": f"{i:06d}", "skin": s, "hair": h, "bg": b, "lum": skin_lum})

        if i in overlay_idx:
            pred_rgb, gt_rgb = _colorize(pred_cls, gt_skin, gt_hair, gt_bg, ignore)
            canvas = np.concatenate([rgb, pred_rgb, gt_rgb], axis=1)
            Image.fromarray(canvas).save(OVERLAY_DIR / f"{i:06d}_overlay.png")

    segmenter.close()

    lum_values = [r["lum"] for r in per_image]
    if any(np.isnan(lum_values)):
        raise RuntimeError("Có ảnh không có pixel skin gt")
    groups = tercile_groups(lum_values)
    rows = [(str(g), r["skin"]) for r, g in zip(per_image, groups)]

    skin_by_group = mean_iou_by_group(rows)
    skin_miou = float(np.mean([r["skin"] for r in per_image]))
    hair_miou = float(np.mean([r["hair"] for r in per_image]))
    bg_miou = float(np.mean([r["bg"] for r in per_image]))

    group_detail = {}
    for g in GROUPS:
        vals = [v for name, v in rows if name == g]
        group_detail[g] = {"n": len(vals), "skin_miou": float(np.mean(vals))}
    worst_name = min(GROUPS, key=lambda g: group_detail[g]["skin_miou"])
    worst_val = group_detail[worst_name]["skin_miou"]

    latency_median = statistics.median(latencies)

    runtime = {
        "python": platform.python_version(),
        "mediapipe": importlib.metadata.version("mediapipe"),
        "numpy": importlib.metadata.version("numpy"),
        "pillow": importlib.metadata.version("pillow"),
        "device": "CPU",
    }

    result = {
        "dataset_url": DATASET_URL,
        "images": N_IMAGES,
        "model_sha256": sha,
        "runtime_versions": runtime,
        "mapping": (
            "GIẢ ĐỊNH của spike: gt skin = nhãn {1 SKIN, 2 NOSE, 7 RIGHT_EAR, 8 LEFT_EAR, 12 NECK}; "
            "dự đoán skin = lớp mô hình {2 body-skin, 3 face-skin}; gt hair = {13 HAIR}; "
            "dự đoán hair = lớp {1}; gt background = {0}; dự đoán background = lớp {0}. "
            "Pixel nhãn 255 (IGNORE) bị loại khỏi mọi IoU; các nhãn khác không thuộc lớp gt "
            "vẫn giữ trong ảnh."
        ),
        "skin_miou": skin_miou,
        "hair_miou": hair_miou,
        "background_miou": bg_miou,
        "skin_miou_by_group": group_detail,
        "skin_miou_by_group_check": skin_by_group,
        "group_basis": "PROXY theo độ sáng trung bình Rec.709 của pixel skin gt (sRGB 8-bit, không gamma), không phải thang tông da",
        "worst_group_name": worst_name,
        "worst_group_skin_miou": worst_val,
        "latency_ms_median": latency_median,
        "latency_note": "CPU, 1 lần warm-up, median trên 100 lần segment() (không gồm chuyển đổi ảnh)",
        "ignore_pixel_fraction": total_ignore / total_px,
        "mask_size_observed": sorted([list(x) for x in mask_sizes]),
        "masks_resized_to_gt": n_class_mismatch,
        "skin_miou_ge_0_7723": bool(skin_miou >= SKIN_THRESHOLD),
        "worst_group_within_0_102": bool(worst_val >= skin_miou - WORST_GAP),
        "per_image": per_image,
    }

    OUT_JSON.parent.mkdir(parents=True, exist_ok=True)
    with open(OUT_JSON, "w", encoding="utf-8", newline="\n") as f:
        json.dump(result, f, ensure_ascii=False, indent=2)
        f.write("\n")
    write_md(result, groups)

    print(f"skin_miou={skin_miou:.4f} hair_miou={hair_miou:.4f} bg_miou={bg_miou:.4f}")
    for g in GROUPS:
        print(f"  nhóm {g}: n={group_detail[g]['n']} skin_miou={group_detail[g]['skin_miou']:.4f}")
    print(f"worst={worst_name} {worst_val:.4f}; latency_median_ms={latency_median:.2f}")
    print(f"mask size: {sorted(mask_sizes)}; resized: {n_class_mismatch}")
    print(f"Đã ghi: {OUT_JSON}")
    print(f"Đã ghi: {OUT_MD}")
    print(f"Overlay: {OVERLAY_DIR}")


def write_md(r, groups):
    g = r["skin_miou_by_group"]
    lines = [
        "# S-4: đánh giá MediaPipe Multiclass Selfie Segmentation trên FaceSynthetics 100 ảnh",
        "",
        "Đây là số đo thô từ một lần chạy trên CPU. Không có PASS/FAIL trong file này.",
        "",
        "## Nguồn và giấy phép",
        "",
        f"- Bộ dữ liệu: {r['dataset_url']} (100 ảnh, ảnh tổng hợp khuôn mặt render 512x512, không phải người thật).",
        "- Giấy phép bộ dữ liệu: R-UDA, nghiên cứu phi thương mại. Kết quả ở đây chỉ dùng nội bộ cho spike.",
        "- Kết quả này đo trên khuôn mặt tổng hợp, KHÔNG phải ảnh chụp như file RAW của chủ dự án.",
        f"- Mô hình: `selfie_multiclass_256x256.tflite`, sha256 `{r['model_sha256']}`.",
        "- Thư viện: " + ", ".join(f"{k} {v}" for k, v in r["runtime_versions"].items()) + ".",
        "",
        "## Ánh xạ nhãn (GIẢ ĐỊNH của spike)",
        "",
        r["mapping"],
        "",
        "## Số liệu",
        "",
        "| Chỉ số | Giá trị |",
        "|---|---|",
        f"| skin mIoU (trung bình theo ảnh) | {r['skin_miou']:.4f} |",
        f"| hair mIoU | {r['hair_miou']:.4f} |",
        f"| background mIoU | {r['background_miou']:.4f} |",
        f"| Tỷ lệ pixel IGNORE (255) | {r['ignore_pixel_fraction']:.4%} |",
        f"| Độ trễ median (ms, CPU) | {r['latency_ms_median']:.2f} |",
        f"| Kích thước mask quan sát | {r['mask_size_observed']} |",
        f"| Số ảnh mask phải resize về kích thước gt | {r['masks_resized_to_gt']} |",
        f"| skin mIoU nhóm yếu nhất | {r['worst_group_name']} = {r['worst_group_skin_miou']:.4f} |",
        f"| skin_miou_ge_0_7723 | {r['skin_miou_ge_0_7723']} |",
        f"| worst_group_within_0_102 | {r['worst_group_within_0_102']} |",
        "",
        "## skin mIoU theo nhóm độ sáng (PROXY)",
        "",
        "| Nhóm | n | skin mIoU |",
        "|---|---|---|",
    ]
    for name in GROUPS:
        lines.append(f"| {name} | {g[name]['n']} | {g[name]['skin_miou']:.4f} |")
    lines += [
        "",
        "Lưu ý: nhóm chia theo độ sáng trung bình của pixel skin gt (Rec.709 trên sRGB 8-bit, không gamma), "
        "chia ba phần bằng nhau theo thứ tự tăng dần. Đây là proxy theo độ sáng, KHÔNG phải thang tông da. "
        "Bộ dữ liệu không có nhãn tông da nên không thể đo theo tông da.",
        "",
        "## Overlay",
        "",
        f"12 ảnh cách đều được lưu tại `spikes/out/s4/overlay/`. Mỗi ảnh gồm ba phần: render, dự đoán theo lớp (màu cố định), "
        "gt skin/hair/background (xám là pixel không tính vào gt, trắng là IGNORE).",
        "",
        "## Không biết / chưa kiểm",
        "",
        "- Chưa đo trên ảnh RAW thật của chủ dự án; chưa có file RAW theo ASM-011.",
        "- Chưa đo trên GPU hay trình duyệt; số độ trễ chỉ là CPU.",
        "- Không có nhãn tông da; nhóm chỉ là proxy độ sáng.",
        "- Chưa đánh giá các họ mô hình ứng viên khác; chưa xét giấy phép đường đi cho mask AI (CR-GD0-01).",
        "- Chưa có verdict S-4 ở file này; verdict thuộc về quyết định của chủ dự án.",
        "",
    ]
    OUT_MD.write_text("\n".join(lines), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
