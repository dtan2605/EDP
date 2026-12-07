"""Tham chiếu numpy cho `edp_inpaint::harmonic_fill` (GĐ1d15, spec mục 3 bước 4).

Cùng thuật toán với crate Rust: khởi tạo lỗ bằng trung bình các điểm ngoài lỗ kề lỗ (mỗi điểm một lần),
SOR ω = 1,9 với 4 láng giềng (trên, dưới, trái, phải), quét hàng trước trong khung bao lỗ nở 1 px,
dừng khi thay đổi lớn nhất của một lượt < 1e-4 hoặc sau 5000 lượt. Tính bằng float64.

Cách chạy:
    py -3 tools/inpaint/harmonic_reference.py target/review/g1d15/harmonic_ref.json

JSON: {"cases": [{"name", "w", "h", "rgb_in", "hole", "rgb_out"}]}; rgb xen kẽ r,g,b theo hàng trước;
hole là danh sách 0/1 cùng số điểm (w*h).
"""
import json
import os
import sys

import numpy as np

OMEGA = 1.9
TOL = 1e-4
MAX_SWEEPS = 5000


def neighbours(x, y, w, h):
    out = []
    if y > 0:
        out.append((x, y - 1))
    if y + 1 < h:
        out.append((x, y + 1))
    if x > 0:
        out.append((x - 1, y))
    if x + 1 < w:
        out.append((x + 1, y))
    return out


def harmonic(rgb, hole):
    """rgb: (h, w, 3) float64; hole: (h, w) bool. Trả (h, w, 3) float64."""
    h, w, _ = rgb.shape
    ys, xs = np.nonzero(hole)
    out = rgb.astype(np.float64).copy()
    if ys.size == 0:
        return out
    by0, by1 = max(ys.min() - 1, 0), min(ys.max() + 1, h - 1)
    bx0, bx1 = max(xs.min() - 1, 0), min(xs.max() + 1, w - 1)
    v = out.copy()
    boundary = set()
    for y in range(by0, by1 + 1):
        for x in range(bx0, bx1 + 1):
            if hole[y, x]:
                for nx, ny in neighbours(x, y, w, h):
                    if not hole[ny, nx]:
                        boundary.add((ny, nx))
    if boundary:
        mean = np.zeros(3)
        for (y, x) in sorted(boundary):
            mean += v[y, x]
        mean /= len(boundary)
    else:
        mean = np.zeros(3)
    for y in range(by0, by1 + 1):
        for x in range(bx0, bx1 + 1):
            if hole[y, x]:
                v[y, x] = mean
    for _ in range(MAX_SWEEPS):
        max_delta = 0.0
        for y in range(by0, by1 + 1):
            for x in range(bx0, bx1 + 1):
                if not hole[y, x]:
                    continue
                nb = neighbours(x, y, w, h)
                s = np.zeros(3)
                for nx, ny in nb:
                    s += v[ny, nx]
                gs = s / len(nb)
                old = v[y, x].copy()
                new = (1.0 - OMEGA) * old + OMEGA * gs
                max_delta = max(max_delta, float(np.max(np.abs(new - old))))
                v[y, x] = new
        if max_delta < TOL:
            break
    out[hole] = v[hole]
    return out


def make_cases(rng):
    cases = []

    def add(name, w, h, hole_fn):
        rgb = rng.random((h, w, 3)).astype(np.float32).astype(np.float64)
        hole = np.zeros((h, w), dtype=bool)
        for y in range(h):
            for x in range(w):
                hole[y, x] = hole_fn(x, y)
        cases.append((name, w, h, rgb, hole))

    add("circle_40x30", 40, 30, lambda x, y: (x - 20) ** 2 + (y - 15) ** 2 <= 36)
    add("rect_64x48", 64, 48, lambda x, y: 20 <= x < 34 and 10 <= y < 30)
    add("two_disks_50x50", 50, 50, lambda x, y: (x - 10) ** 2 + (y - 10) ** 2 <= 16 or (x - 40) ** 2 + (y - 35) ** 2 <= 25)
    add("border_32x32", 32, 32, lambda x, y: x < 8 and 20 <= y < 30)
    add("almost_all_24x20", 24, 20, lambda x, y: 1 <= x < 23 and 1 <= y < 19)
    return cases


def main():
    if len(sys.argv) != 2:
        print("cách dùng: py -3 tools/inpaint/harmonic_reference.py <json ra>")
        return 2
    rng = np.random.default_rng(15)
    out_cases = []
    for name, w, h, rgb, hole in make_cases(rng):
        rgb_out = harmonic(rgb, hole)
        out_cases.append({
            "name": name,
            "w": w,
            "h": h,
            "rgb_in": [float(v) for v in rgb.reshape(-1)],
            "hole": [1 if b else 0 for b in hole.reshape(-1)],
            "rgb_out": [float(v) for v in rgb_out.reshape(-1)],
        })
    path = sys.argv[1]
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"cases": out_cases}, f)
    print(f"ghi {len(out_cases)} ca vào {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
