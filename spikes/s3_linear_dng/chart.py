import colorsys

import numpy as np

PATCH = 100
COLS, ROWS = 6, 4


def chart_values():
    """24 màu sRGB mã hóa trong [0,1], shape (24,3). Tổng hợp, KHÔNG phải ColorChecker."""
    vals = []
    for g in (0, 51, 102, 153, 204, 255):
        vals.append((g / 255,) * 3)
    for rgb in ((0.9, 0, 0), (0, 0.9, 0), (0, 0, 0.9), (0, 0.9, 0.9), (0.9, 0, 0.9), (0.9, 0.9, 0)):
        vals.append(rgb)
    for k in range(12):
        vals.append(colorsys.hsv_to_rgb(k / 12, 0.5, 0.7))
    return np.array(vals, dtype=np.float64)


def chart_image():
    vals = chart_values()
    img = np.zeros((ROWS * PATCH, COLS * PATCH, 3))
    for idx, v in enumerate(vals):
        r, c = divmod(idx, COLS)
        img[r * PATCH:(r + 1) * PATCH, c * PATCH:(c + 1) * PATCH] = v
    return img


def patch_means(img):
    """Trung bình 60% giữa của mỗi ô -> (24,3)."""
    m = PATCH // 5
    out = []
    for idx in range(COLS * ROWS):
        r, c = divmod(idx, COLS)
        block = img[r * PATCH + m:(r + 1) * PATCH - m, c * PATCH + m:(c + 1) * PATCH - m]
        out.append(block.reshape(-1, 3).mean(axis=0))
    return np.array(out)
