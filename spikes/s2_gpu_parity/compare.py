import numpy as np

from common.color import delta_e2000_srgb

MAX_DE2000 = 1.0   # color-pipeline.md mục 8
MAX_LEVEL8 = 1


def compare(a, b):
    """a, b: mảng float32 phẳng chứa giá trị sRGB mã hóa trong [0,1], độ dài chia hết cho 3."""
    assert a.shape == b.shape and a.size % 3 == 0
    a64, b64 = a.astype(np.float64), b.astype(np.float64)
    de = delta_e2000_srgb(a64.reshape(-1, 3), b64.reshape(-1, 3))
    return {"max_abs": float(np.abs(a64 - b64).max()),
            "max_level8": int(np.abs(np.round(a64 * 255) - np.round(b64 * 255)).max()),
            "max_de2000": float(de.max()), "mean_de2000": float(de.mean())}


def verdict(m):
    return m["max_de2000"] < MAX_DE2000 and m["max_level8"] <= MAX_LEVEL8
