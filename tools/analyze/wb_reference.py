"""Tham chiếu độc lập (numpy và Python thuần) cho `estimate_wb` của `edp-analyze` (spec GĐ2c mục 3.8 điểm 2).
Dùng: py -3 -X utf8 tools/analyze/wb_reference.py <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
Với mỗi ảnh và mỗi EV trong EVS: nhân 2^EV bằng float32 như Rust, lấy mẫu mỗi 4 pixel theo cả hai chiều, chọn điểm gần trung tính (không cháy, không quá tối,
chroma Oklab nhỏ), lấy màu trung bình, rồi giải (kelvin, tint) đưa màu đó về trung tính bằng CÙNG thuật toán như Rust (Newton, Jacobi sai phân trung tâm, điểm đầu
6500 K và tint 0, tối đa 60 lần lặp, bước tối đa 50). Hàm Planckian (Kim và cộng sự), ma trận Bradford và ma trận Rec.2020 được viết lại ở đây từ nguồn công bố
(primaries và điểm trắng suy ra ma trận; KHÔNG chép từ mã Rust). Ghi `wb_reference.json` vào cùng thư mục cho test `crates/edp-analyze/tests/wb_reference.rs`.
Chỉ in số, không ghi ảnh."""
import json
import math
import sys
from pathlib import Path

import numpy as np

NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
EVS = [-1.0, 0.0, 1.5]

# Ngưỡng của spec GĐ2c mục 3.1 và 3.2
MAX_VALUE = np.float32(0.9)
MIN_LUMA = np.float32(0.05)
MAX_CHROMA = 0.02
MIN_COUNT = 500
MIN_FRACTION = 0.02
DEAD_MIRED, DEAD_TINT = 10.0, 5.0
CAP_MIRED, CAP_TINT = 60.0, 40.0
LUMA = [np.float32(0.2627), np.float32(0.6780), np.float32(0.0593)]

# Rec.2020 (ITU-R BT.2020) primaries và điểm trắng D65; Oklab M1, M2 (Ottosson)
PRIM = [[0.708, 0.292], [0.170, 0.797], [0.131, 0.046]]
D65 = [0.3127, 0.3290]
M1 = np.array([[0.8189330101, 0.3618667424, -0.1288597137], [0.0329845436, 0.9293118715, 0.0361456387], [0.0482003018, 0.2643662691, 0.6338517070]])
M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]])
BRADFORD = np.array([[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]])
KMIN, KMAX = 1667.0, 25000.0
REF_K = 6500.0
DUV150 = 0.015


def xyz_of(xy):
    return np.array([xy[0] / xy[1], 1.0, (1.0 - xy[0] - xy[1]) / xy[1]])


def rgb_to_xyz():
    cols = np.stack([xyz_of(p) for p in PRIM], axis=1)
    s = np.linalg.solve(cols, xyz_of(D65))
    return cols * s


RGB_TO_XYZ = rgb_to_xyz()
M_RGB_TO_LMS = M1 @ RGB_TO_XYZ


def kim_xy(t):
    t = min(max(t, KMIN), KMAX)
    if t <= 4000.0:
        x = -0.2661239e9 / t**3 - 0.2343580e6 / t**2 + 0.8776956e3 / t + 0.179910
    else:
        x = -3.0258469e9 / t**3 + 2.1070379e6 / t**2 + 0.2226347e3 / t + 0.240390
    if t <= 2222.0:
        y = -1.1063814 * x**3 - 1.34811020 * x**2 + 2.18555832 * x - 0.20219683
    elif t <= 4000.0:
        y = -0.9549476 * x**3 - 1.37418593 * x**2 + 2.09137015 * x - 0.16748867
    else:
        y = 3.0817580 * x**3 - 5.87338670 * x**2 + 3.75112997 * x - 0.37001483
    return x, y


def xy_to_uv(xy):
    d = -2.0 * xy[0] + 12.0 * xy[1] + 3.0
    return 4.0 * xy[0] / d, 6.0 * xy[1] / d


def uv_to_xy(uv):
    d = 2.0 * uv[0] - 8.0 * uv[1] + 4.0
    return 3.0 * uv[0] / d, 2.0 * uv[1] / d


def locus_normal(t):
    a = xy_to_uv(kim_xy(max(t - 10.0, KMIN)))
    b = xy_to_uv(kim_xy(min(t + 10.0, KMAX)))
    tu, tv = b[0] - a[0], b[1] - a[1]
    n = math.hypot(tu, tv)
    nu, nv = -tv / n, tu / n
    if nv < 0.0:
        nu, nv = -nu, -nv
    return nu, nv


def white_xy(kelvin, tint):
    t = min(max(kelvin, KMIN), KMAX)
    u, v = xy_to_uv(kim_xy(t))
    nu, nv = locus_normal(t)
    duv = tint / 150.0 * DUV150
    return uv_to_xy((u + duv * nu, v + duv * nv))


def wb_matrix(kelvin, tint):
    src = xyz_of(white_xy(kelvin, tint))
    dst = xyz_of(white_xy(REF_K, 0.0))
    rs, rd = BRADFORD @ src, BRADFORD @ dst
    adapt = np.linalg.inv(BRADFORD) @ np.diag(rd / rs) @ BRADFORD
    return np.linalg.inv(RGB_TO_XYZ) @ adapt @ RGB_TO_XYZ


def residual(x, m):
    v = wb_matrix(1e6 / x[0], x[1]) @ m
    return np.array([v[0] / v[1] - 1.0, v[2] / v[1] - 1.0])


def solve_neutral(m):
    """Cùng thuật toán như `solve_neutral` của Rust. Trả (kelvin, tint) hoặc None."""
    if not (m[1] > 0.0):
        return None
    mired_min, mired_max = 1e6 / KMAX, 1e6 / KMIN
    x = np.array([1e6 / REF_K, 0.0])
    for _ in range(60):
        r = residual(x, m)
        if not np.all(np.isfinite(r)):
            return None
        if abs(r[0]) < 1e-12 and abs(r[1]) < 1e-12:
            ok = mired_min <= x[0] <= mired_max and abs(x[1]) <= 150.0
            return (1e6 / x[0], x[1]) if ok else None
        j = np.zeros((2, 2))
        for c in range(2):
            xp, xm = x.copy(), x.copy()
            xp[c] += 0.5
            xm[c] -= 0.5
            j[:, c] = (residual(xp, m) - residual(xm, m)) / 1.0
        det = j[0, 0] * j[1, 1] - j[0, 1] * j[1, 0]
        if not abs(det) > 1e-30:
            return None
        dx = np.array([-(j[1, 1] * r[0] - j[0, 1] * r[1]) / det, -(-j[1, 0] * r[0] + j[0, 0] * r[1]) / det])
        x = x + np.clip(dx, -50.0, 50.0)
        if not x[0] > 1.0:
            return None
    return None


def estimate(img, ev):
    g = np.float32(2.0**ev)
    s = img[::4, ::4, :].reshape(-1, 3)  # float32, mẫu (hàng y % 4 == 0, cột x % 4 == 0)
    sampled = s.shape[0]
    m = np.maximum(s.max(axis=1), np.float32(0.0))
    y = np.maximum(LUMA[0] * s[:, 0] + LUMA[1] * s[:, 1] + LUMA[2] * s[:, 2], np.float32(0.0))
    c = np.clip((s * g).astype(np.float64), 0.0, 1.0)
    lab = np.cbrt(c @ M_RGB_TO_LMS.T) @ M2.T
    chroma = np.hypot(lab[:, 1], lab[:, 2])
    pick = (m * g <= MAX_VALUE) & (y * g >= MIN_LUMA) & (chroma <= MAX_CHROMA)
    count = int(pick.sum())
    out = {"sampled": sampled, "count": count, "fraction": count / sampled, "reason": "TooFewNeutrals", "applied": False, "clamped": False,
           "kelvin": 6500.0, "tint": 0.0, "raw_kelvin": 6500.0, "raw_tint": 0.0, "cast_mired": 0.0}
    if count < MIN_COUNT or count / sampled < MIN_FRACTION:
        return out
    mean = c[pick].sum(axis=0) / count
    sol = solve_neutral(mean)
    if sol is None:
        out["reason"] = "SolveFailed"
        return out
    raw_k, raw_t = sol
    cast = 1e6 / raw_k - 1e6 / REF_K
    out.update({"raw_kelvin": raw_k, "raw_tint": raw_t, "cast_mired": cast})
    if abs(cast) < DEAD_MIRED and abs(raw_t) < DEAD_TINT:
        out["reason"] = "WithinDeadZone"
        return out
    cc, tc = min(max(cast, -CAP_MIRED), CAP_MIRED), min(max(raw_t, -CAP_TINT), CAP_TINT)
    out.update({"reason": "Applied", "applied": True, "clamped": bool(cc != cast or tc != raw_t), "kelvin": 1e6 / (1e6 / REF_K + cc), "tint": tc})
    return out


def main(d):
    d = Path(d)
    out = {}
    print("ảnh | EV | điểm trung tính | tỷ lệ | lý do | kelvin | tint | cast_mired")
    for name in NAMES:
        meta = json.loads((d / f"{name}.json").read_text(encoding="utf-8"))
        img = np.fromfile(d / f"{name}.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3)
        out[name] = {}
        for ev in EVS:
            r = estimate(img, ev)
            out[name][f"ev_{ev}"] = r
            print(f"{name} | {ev:+.1f} | {r['count']} | {r['fraction']:.4f} | {r['reason']} | {r['raw_kelvin']:.2f} | {r['raw_tint']:.3f} | {r['cast_mired']:+.3f}")
    (d / "wb_reference.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("đã ghi", d / "wb_reference.json")
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
