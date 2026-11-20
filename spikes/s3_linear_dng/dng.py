import numpy as np
import tifffile
from PIL import ImageCms

SRGB_TO_XYZ_D50 = np.array([[0.4360747, 0.3850649, 0.1430804],
                            [0.2225045, 0.7168786, 0.0606169],
                            [0.0139322, 0.0971045, 0.7141733]])


def _srational(values, scale=10000):
    return [(int(round(v * scale)), scale) for v in np.asarray(values, dtype=np.float64).flatten()]


def write_linear_dng(path, linear_srgb, tone_curve_identity=False, model="EDP S-3 linear sRGB"):
    """Linear DNG 16-bit. Dữ liệu là sRGB tuyến tính; ColorMatrix1 ánh xạ XYZ(D50) sang chính không gian đó."""
    data = np.clip(np.round(np.asarray(linear_srgb) * 65535.0), 0, 65535).astype(np.uint16)
    extratags = [
        (50706, 1, 4, (1, 4, 0, 0), True),                           # DNGVersion
        (50707, 1, 4, (1, 1, 0, 0), True),                           # DNGBackwardVersion
        (50708, 2, 0, model, True),                                  # UniqueCameraModel
        (50721, 10, 9, _srational(np.linalg.inv(SRGB_TO_XYZ_D50)), True),  # ColorMatrix1
        (50728, 5, 3, [(1, 1), (1, 1), (1, 1)], True),               # AsShotNeutral
        (50778, 3, 1, 23, True),                                     # CalibrationIlluminant1 = D50
    ]
    if tone_curve_identity:
        extratags += [(50936, 2, 0, "EDP linear", True),             # ProfileName
                      (50940, 11, 4, (0.0, 0.0, 1.0, 1.0), True)]    # ProfileToneCurve (đường chéo)
    tifffile.imwrite(path, data, photometric=tifffile.PHOTOMETRIC.LINEAR_RAW, planarconfig="contig",
                     extratags=extratags, metadata=None)


def write_srgb_tiff16(path, srgb_encoded):
    data = np.clip(np.round(np.asarray(srgb_encoded) * 65535.0), 0, 65535).astype(np.uint16)
    icc = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes()
    tifffile.imwrite(path, data, photometric="rgb", iccprofile=icc, metadata=None)
