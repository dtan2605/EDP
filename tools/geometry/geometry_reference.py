"""GĐ1d22a: bản tham chiếu numpy (float64) cho hình học ảnh: xoay 90°, chỉnh nghiêng, cắt khung.
Cài lại độc lập công thức của spec docs/superpowers/specs/2026-11-26-edp-gd1d22-crop-rotate-design.md mục 2,
KHÔNG dùng mã Rust. Rust (`edp_core::geometry::apply_geometry`) phải khớp: nội suy lệch <= 1e-6, đường nhanh
(angle = 0) bằng nhau từng bit.

Dùng: py -3 tools/geometry/geometry_reference.py <thư mục ra>
Ghi: cases.json (danh sách ca: tên, w, h, geometry đúng dạng JSON của Recipe, tệp vào/ra, kích thước ra),
     <ca>.in.f32 (ảnh vào, float32 little-endian, RGB xen kẽ, dòng trên trước), <ca>.out.f32, <ca>.out.json.
Ảnh thử là tổng hợp tất định (gradient + nhiễu LCG), không dùng ảnh thật.
"""
import json
import math
import os
import sys

import numpy as np

A = -0.5  # tham số Catmull-Rom


def cubic(x):
    x = np.abs(x)
    near = (A + 2.0) * x ** 3 - (A + 3.0) * x ** 2 + 1.0
    far = A * x ** 3 - 5.0 * A * x ** 2 + 8.0 * A * x - 4.0 * A
    return np.where(x <= 1.0, near, np.where(x < 2.0, far, 0.0))


def rot_dims(k, w, h):
    return (h, w) if k % 2 == 1 else (w, h)


def frame_to_src(k, W, H, x, y):
    """Điểm liên tục trong hệ sau rotate90 (kích thước W'×H') về ảnh gốc W×H (chiều kim đồng hồ)."""
    if k == 0:
        return x, y
    if k == 1:
        return y, H - x
    if k == 2:
        return W - x, H - y
    return W - y, x


def out_size(g, W, H):
    k = g["rotate90"] % 4
    Wp, Hp = rot_dims(k, W, H)
    c = g.get("crop")
    if c is None:
        return Wp, Hp
    return max(1, int(math.floor(c["w"] * Wp + 0.5))), max(1, int(math.floor(c["h"] * Hp + 0.5)))


def inside_all(g, W, H):
    """Kiểm 4 góc khung nằm trọn trong ảnh đã xoay (dung sai 1e-9). Trả True/False."""
    c = g.get("crop")
    if c is None:
        return True
    k = g["rotate90"] % 4
    Wp, Hp = rot_dims(k, W, H)
    th = math.radians(g["angle"])
    s, co = math.sin(th), math.cos(th)
    hw, hh = c["w"] * Wp / 2.0, c["h"] * Hp / 2.0
    pcx, pcy = c["cx"] * Wp, c["cy"] * Hp
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            dx = pcx + sx * hw - Wp / 2.0
            dy = pcy + sy * hh - Hp / 2.0
            x = Wp / 2.0 + co * dx + s * dy
            y = Hp / 2.0 - s * dx + co * dy
            if x < -1e-9 or x > Wp + 1e-9 or y < -1e-9 or y > Hp + 1e-9:
                return False
    return True


def apply(img, g):
    """img: (H, W, 3) float64. Trả (ow, oh) và ảnh ra (oh, ow, 3) float64."""
    H, W = img.shape[:2]
    k = g["rotate90"] % 4
    Wp, Hp = rot_dims(k, W, H)
    ow, oh = out_size(g, W, H)
    c = g.get("crop") or dict(cx=0.5, cy=0.5, w=1.0, h=1.0)
    if g["angle"] == 0:
        x0 = min(max(int(math.floor(c["cx"] * Wp - ow / 2.0 + 0.5)), 0), max(Wp - ow, 0))
        y0 = min(max(int(math.floor(c["cy"] * Hp - oh / 2.0 + 0.5)), 0), max(Hp - oh, 0))
        fx = (x0 + np.arange(ow) + 0.5)[None, :] * np.ones((oh, 1))
        fy = (y0 + np.arange(oh) + 0.5)[:, None] * np.ones((1, ow))
        sx, sy = frame_to_src(k, W, H, fx, fy)
        ix = np.floor(sx).astype(np.int64)
        iy = np.floor(sy).astype(np.int64)
        return ow, oh, img[iy, ix]
    th = math.radians(g["angle"])
    s, co = math.sin(th), math.cos(th)
    u = (np.arange(ow) + 0.5)[None, :] * np.ones((oh, 1))
    v = (np.arange(oh) + 0.5)[:, None] * np.ones((1, ow))
    px = c["cx"] * Wp + (u - ow / 2.0)
    py = c["cy"] * Hp + (v - oh / 2.0)
    dx, dy = px - Wp / 2.0, py - Hp / 2.0
    spx = Wp / 2.0 + co * dx + s * dy
    spy = Hp / 2.0 - s * dx + co * dy
    sx, sy = frame_to_src(k, W, H, spx, spy)
    xi, yi = sx - 0.5, sy - 0.5
    x0f, y0f = np.floor(xi), np.floor(yi)
    fxw, fyw = xi - x0f, yi - y0f
    x0, y0 = x0f.astype(np.int64), y0f.astype(np.int64)
    wx = [cubic(fxw + 1), cubic(fxw), cubic(1 - fxw), cubic(2 - fxw)]
    wy = [cubic(fyw + 1), cubic(fyw), cubic(1 - fyw), cubic(2 - fyw)]
    acc = np.zeros((oh, ow, 3))
    for m in range(4):
        yy = np.clip(y0 - 1 + m, 0, H - 1)
        for n in range(4):
            xx = np.clip(x0 - 1 + n, 0, W - 1)
            acc += (wy[m] * wx[n])[..., None] * img[yy, xx]
    return ow, oh, np.clip(acc, 0.0, 1.0)


def make_input(w, h, seed):
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float64)
    base = np.stack([xx / max(w - 1, 1), yy / max(h - 1, 1), 0.5 * (xx / max(w - 1, 1)) * (yy / max(h - 1, 1))], axis=-1)
    noise = rng.random((h, w, 3)) * 0.08
    return np.clip(base * 0.9 + noise, 0.0, 1.0)


CASES = [
    ("tilt3_k0", 97, 61, {"rotate90": 0, "angle": 3.0, "crop": {"cx": 0.5, "cy": 0.5, "w": 0.6, "h": 0.6}}),
    ("tiltm3_off", 97, 61, {"rotate90": 0, "angle": -3.0, "crop": {"cx": 0.45, "cy": 0.55, "w": 0.5, "h": 0.6}}),
    ("tilt30_c", 120, 80, {"rotate90": 0, "angle": 30.0, "crop": {"cx": 0.5, "cy": 0.5, "w": 0.4, "h": 0.4}}),
    ("tilt45_c", 120, 80, {"rotate90": 0, "angle": 45.0, "crop": {"cx": 0.5, "cy": 0.5, "w": 0.3, "h": 0.3}}),
    ("tiltm45_c", 120, 80, {"rotate90": 0, "angle": -45.0, "crop": {"cx": 0.5, "cy": 0.5, "w": 0.3, "h": 0.3}}),
    ("tilt20_off", 97, 61, {"rotate90": 0, "angle": 20.0, "crop": {"cx": 0.35, "cy": 0.6, "w": 0.3, "h": 0.3}}),
    ("rot1_tilt3", 97, 61, {"rotate90": 1, "angle": 3.0, "crop": {"cx": 0.5, "cy": 0.5, "w": 0.6, "h": 0.5}}),
    ("rot3_tiltm5", 97, 61, {"rotate90": 3, "angle": -5.0, "crop": {"cx": 0.4, "cy": 0.6, "w": 0.5, "h": 0.5}}),
    ("rot2_tilt10", 120, 80, {"rotate90": 2, "angle": 10.0, "crop": {"cx": 0.5, "cy": 0.5, "w": 0.8, "h": 0.8}}),
    ("fast_crop_k0", 120, 80, {"rotate90": 0, "angle": 0.0, "crop": {"cx": 0.3, "cy": 0.6, "w": 0.5, "h": 0.25}}),
    ("fast_rot1_only", 120, 80, {"rotate90": 1, "angle": 0.0}),
    ("fast_rot2_crop", 120, 80, {"rotate90": 2, "angle": 0.0, "crop": {"cx": 0.3, "cy": 0.3, "w": 0.5, "h": 0.4}}),
    ("fast_rot3_crop", 97, 61, {"rotate90": 3, "angle": 0.0, "crop": {"cx": 0.3, "cy": 0.3, "w": 0.5, "h": 0.4}}),
]


def main():
    if len(sys.argv) != 2:
        print("Dùng: py -3 tools/geometry/geometry_reference.py <thư mục ra>")
        return 2
    out_dir = sys.argv[1]
    os.makedirs(out_dir, exist_ok=True)
    entries = []
    worst_hz = 0
    for idx, (name, W, H, g) in enumerate(CASES):
        if not inside_all(g, W, H):
            raise SystemExit(f"ca {name}: khung lòi ra ngoài ảnh đã xoay (sửa tham số)")
        img = make_input(W, H, seed=100 + idx)
        ow, oh, out = apply(img, g)
        assert out.shape == (oh, ow, 3), (out.shape, ow, oh)
        img.astype("<f4").tofile(os.path.join(out_dir, f"{name}.in.f32"))
        out.astype("<f4").tofile(os.path.join(out_dir, f"{name}.out.f32"))
        with open(os.path.join(out_dir, f"{name}.out.json"), "w", encoding="utf-8") as f:
            json.dump({"width": ow, "height": oh}, f)
        entries.append({"name": name, "w": W, "h": H, "geometry": g, "input": f"{name}.in.f32",
                        "output": f"{name}.out.f32", "meta": f"{name}.out.json", "width": ow, "height": oh})
        print(f"{name}: vào {W}x{H} -> ra {ow}x{oh}, ô đầu {out[0, 0].round(6).tolist()}")
    with open(os.path.join(out_dir, "cases.json"), "w", encoding="utf-8") as f:
        json.dump(entries, f, indent=1, ensure_ascii=False)
    print(f"đã ghi {len(entries)} ca vào {out_dir}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
