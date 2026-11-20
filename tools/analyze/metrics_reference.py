"""Tham chiếu độc lập (numpy) cho ba số liệu mới của `edp-analyze` (spec GĐ2b mục 3.9 điểm 3): `clipped_shadows`, `mean_saturation`, `mean_hue_warmth`.
Dùng: py -3 -X utf8 tools/analyze/metrics_reference.py <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
Với mỗi ảnh và mỗi EV trong EVS: nhân 2^EV bằng float32 như Rust, kẹp kênh vào [0, 1], đổi Rec.2020 tuyến tính sang Oklab bằng ma trận suy ra TỪ primaries
(Rec.2020 và ma trận XYZ→LMS của Oklab: không chép từ mã Rust), lấy mẫu mỗi 4 pixel theo cả hai chiều (hàng y % 4 == 0 và cột x % 4 == 0).
Ghi `metrics_reference.json` vào cùng thư mục cho test `crates/edp-analyze/tests/metrics_reference.rs`. Chỉ in số, không ghi ảnh."""
import json
import sys
from pathlib import Path

import numpy as np

NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
EVS = [-1.0, 0.0, 1.5]
SHADOW = np.float32(2.0**-10)

# Rec.2020 (ITU-R BT.2020) primaries và điểm trắng D65
PRIM = np.array([[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]])
WHITE = np.array([0.3127, 0.3290])
# XYZ (D65) -> LMS của Oklab (Ottosson)
M1 = np.array([[0.8189330101, 0.3618667424, -0.1288597137], [0.0329845436, 0.9293118715, 0.0361456387], [0.0482003018, 0.2643662691, 0.6338517070]])
M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]])


def rgb_to_xyz(prim, white):
    def xyz(xy):
        return np.array([xy[0] / xy[1], 1.0, (1 - xy[0] - xy[1]) / xy[1]])

    cols = np.stack([xyz(p) for p in prim], axis=1)
    s = np.linalg.solve(cols, xyz(white))
    return cols * s


M_RGB_TO_LMS = M1 @ rgb_to_xyz(PRIM, WHITE)


def metrics(img, ev):
    g = np.float32(2.0**ev)
    n = img.shape[0] * img.shape[1]
    m = np.maximum(img.max(axis=2), np.float32(0.0))
    dark = int(np.count_nonzero(m * g < SHADOW))
    s = (img[::4, ::4, :] * g).astype(np.float64)
    s = np.clip(s, 0.0, 1.0).reshape(-1, 3)
    lab = np.cbrt(s @ M_RGB_TO_LMS.T) @ M2.T
    a, b = lab[:, 1], lab[:, 2]
    c = np.hypot(a, b)
    warm = (a * 0.5 + b * np.sin(np.radians(60.0))) > 0.0
    sum_c = float(c.sum())
    mean_c = sum_c / c.size
    return {
        "clipped_shadows": dark / n,
        "mean_saturation": mean_c,
        "mean_hue_warmth": float(c[warm].sum()) / sum_c if mean_c >= 1e-3 else 0.5,
    }


def main(d):
    d = Path(d)
    out = {}
    print("ảnh | EV | clipped_shadows | mean_saturation | mean_hue_warmth")
    for name in NAMES:
        meta = json.loads((d / f"{name}.json").read_text(encoding="utf-8"))
        img = np.fromfile(d / f"{name}.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3)
        out[name] = {}
        for ev in EVS:
            r = metrics(img, ev)
            out[name][f"ev_{ev}"] = r
            print(f"{name} | {ev:+.1f} | {r['clipped_shadows']:.6f} | {r['mean_saturation']:.6f} | {r['mean_hue_warmth']:.6f}")
    (d / "metrics_reference.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("đã ghi", d / "metrics_reference.json")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
