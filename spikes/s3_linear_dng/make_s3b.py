"""Spike S-3b (mã ném đi): bộ DNG biến thể để tìm nguyên nhân Affinity 3.3.3 lệch ở các ô bão hòa sát biên gam và Tone Curve mặc định.
Chạy từ thư mục `spikes`:  .venv\\Scripts\\python.exe -X utf8 -m s3_linear_dng.make_s3b
Mỗi biến thể là một DNG LinearRaw của cùng bảng màu 24 ô, chỉ khác cách khai báo (không gian "camera", ma trận, kiểu dữ liệu).
"""
import sys
from pathlib import Path

import numpy as np
import tifffile

from common.color import srgb_to_linear
from s3_linear_dng.chart import chart_image

OUT = Path(__file__).resolve().parents[1] / "out" / "s3b"

SRGB_TO_XYZ_D50 = np.array([[0.4360747, 0.3850649, 0.1430804],
                            [0.2225045, 0.7168786, 0.0606169],
                            [0.0139322, 0.0971045, 0.7141733]])
# ProPhoto (ROMM) gốc D50
PROPHOTO_TO_XYZ_D50 = np.array([[0.7977605, 0.1351858, 0.0313493],
                                [0.2880711, 0.7118432, 0.0000857],
                                [0.0000000, 0.0000000, 0.8251046]])


def _srational(values, scale=100000):
    return [(int(round(v * scale)), scale) for v in np.asarray(values, dtype=np.float64).flatten()]


def write_dng(path, lin_srgb, space="srgb", dtype="u16", forward_matrix=False, tone_curve_identity=False):
    """lin_srgb: ảnh sRGB tuyến tính (H,W,3). `space`: không gian của dữ liệu ghi trong tệp (cũng là "không gian camera" khai báo)."""
    to_xyz = {"srgb": SRGB_TO_XYZ_D50, "prophoto": PROPHOTO_TO_XYZ_D50}[space]
    xyz = lin_srgb.reshape(-1, 3) @ SRGB_TO_XYZ_D50.T
    cam = (xyz @ np.linalg.inv(to_xyz).T).reshape(lin_srgb.shape)  # dữ liệu trong không gian khai báo
    if dtype == "u16":
        data = np.clip(np.round(cam * 65535.0), 0, 65535).astype(np.uint16)
    else:
        data = cam.astype(np.float32)  # giữ giá trị âm nếu có (ở đây gần như không có)
    extratags = [
        (50706, 1, 4, (1, 4, 0, 0), True),                                   # DNGVersion
        (50707, 1, 4, (1, 1, 0, 0), True),                                   # DNGBackwardVersion
        (50708, 2, 0, f"EDP S-3b {space} {dtype}", True),                    # UniqueCameraModel
        (50721, 10, 9, _srational(np.linalg.inv(to_xyz)), True),             # ColorMatrix1: XYZ(D50) -> camera
        (50728, 5, 3, [(1, 1), (1, 1), (1, 1)], True),                       # AsShotNeutral
        (50778, 3, 1, 23, True),                                             # CalibrationIlluminant1 = D50
    ]
    if forward_matrix:
        extratags.append((50964, 10, 9, _srational(to_xyz), True))           # ForwardMatrix1: camera -> XYZ(D50)
    if dtype == "f32":
        extratags.append((50717, 5, 1, [(1, 1)], True))                      # WhiteLevel = 1.0 (số thực)
    if tone_curve_identity:
        extratags += [(50936, 2, 0, "EDP linear", True), (50940, 11, 4, (0.0, 0.0, 1.0, 1.0), True)]
    tifffile.imwrite(path, data, photometric=tifffile.PHOTOMETRIC.LINEAR_RAW, planarconfig="contig", extratags=extratags, metadata=None)


VARIANTS = {
    "s3b_01_ref_a": dict(space="srgb", dtype="u16"),                                   # như chart_linear_A.dng (đối chứng)
    "s3b_02_forwardmatrix": dict(space="srgb", dtype="u16", forward_matrix=True),
    "s3b_03_prophoto16": dict(space="prophoto", dtype="u16", forward_matrix=False),
    "s3b_04_float32_srgb": dict(space="srgb", dtype="f32"),
    "s3b_05_float32_prophoto": dict(space="prophoto", dtype="f32"),
}


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    OUT.mkdir(parents=True, exist_ok=True)
    lin = srgb_to_linear(chart_image())
    for name, kw in VARIANTS.items():
        write_dng(OUT / f"{name}.dng", lin, **kw)
        print("wrote", name, kw)
    # đối chứng TIFF 16-bit sRGB để chuỗi xuất của Affinity được kiểm lại cùng lúc
    from s3_linear_dng.dng import write_srgb_tiff16
    write_srgb_tiff16(OUT / "s3b_00_control_srgb16.tif", chart_image())
    print("wrote control; files in", OUT)


if __name__ == "__main__":
    main()
