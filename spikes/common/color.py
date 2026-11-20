import numpy as np
from skimage import color as skcolor

REC2020_TO_XYZ = np.array([[0.636958, 0.144617, 0.168881],
                           [0.262700, 0.677998, 0.059302],
                           [0.000000, 0.028073, 1.060985]])
XYZ_TO_SRGB = np.array([[3.240970, -1.537383, -0.498611],
                        [-0.969244, 1.875968, 0.041555],
                        [0.055630, -0.203977, 1.056972]])
REC2020_TO_SRGB = XYZ_TO_SRGB @ REC2020_TO_XYZ


def srgb_to_linear(x):
    x = np.asarray(x, dtype=np.float64)
    return np.where(x <= 0.04045, x / 12.92, ((x + 0.055) / 1.055) ** 2.4)


def linear_to_srgb(x):
    x = np.clip(np.asarray(x, dtype=np.float64), 0.0, 1.0)
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * x ** (1 / 2.4) - 0.055)


def delta_e2000_srgb(a, b):
    """a, b: arrays (...,3) of sRGB-encoded values in [0,1]. Returns ΔE2000 array (...)."""
    la = skcolor.rgb2lab(np.clip(np.asarray(a, dtype=np.float64), 0, 1))
    lb = skcolor.rgb2lab(np.clip(np.asarray(b, dtype=np.float64), 0, 1))
    return skcolor.deltaE_ciede2000(la, lb)
