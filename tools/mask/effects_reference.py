"""Kiểm độc lập hình dạng hiệu ứng GĐ1d10a (spec mục 3.1 đến 3.5) bằng numpy.

Đọc tệp do test Rust `dump_reference_for_python` (crates/edp-core/src/effects.rs) ghi:
    EDP_EFFECTS_DIR=<thư mục> cargo test -p edp-core --lib dump_reference -- --ignored
    py -3 tools/mask/effects_reference.py <thư mục>\\effects_ref.json

Tính lại mặt nạ người trên lưới (resample song tuyến tính), expand, feather (ba lượt box blur, biên nhân đôi)
và năm hình dạng bằng công thức, rồi so với Rust. Lưu float32 đúng chỗ Rust lưu, nên chênh kỳ vọng rất nhỏ.
Thoát mã 1 nếu chênh tối đa của hình dạng nào ≥ 1e-5.
"""

import json
import math
import sys

import numpy as np

EDGE = 0.05  # EDGE_FRACTION trong mask_resolve.rs


def rround(x):
    """Làm tròn nửa ra xa số 0, như f64::round của Rust."""
    return math.copysign(math.floor(abs(x) + 0.5), x)


def resample(base, bw, bh, gw, gh):
    """Mask::sample tại tâm ô của lưới gw × gh (song tuyến, biên kẹp), trả float32."""
    u = (np.arange(gw) + 0.5) / gw
    v = (np.arange(gh) + 0.5) / gh
    fx = u[None, :] * bw - 0.5
    fy = v[:, None] * bh - 0.5
    x0 = np.floor(fx)
    y0 = np.floor(fy)
    tx = fx - x0
    ty = fy - y0

    def at(xi, yi):
        xc = np.clip(xi, 0, bw - 1).astype(int)
        yc = np.clip(yi, 0, bh - 1).astype(int)
        return base[yc, xc]

    top = at(x0, y0) * (1.0 - tx) + at(x0 + 1, y0) * tx
    bottom = at(x0, y0 + 1) * (1.0 - tx) + at(x0 + 1, y0 + 1) * tx
    s = top * (1.0 - ty) + bottom * ty
    return np.clip(s, 0.0, 1.0).astype(np.float32)


def expand(m, e):
    """Expand của mask_resolve.rs: đĩa các ô dx² + dy² ≤ ρ², biên kẹp, max khi e > 0, min khi e < 0."""
    gh, gw = m.shape
    rho = abs(e) / 50.0 * EDGE * max(gw, gh)
    ri = math.floor(rho)
    if ri < 1:
        return m.copy()
    out = m.copy()
    for dy in range(-ri, ri + 1):
        hw = math.floor(math.sqrt(max(rho * rho - dy * dy, 0.0)))
        yy = np.clip(np.arange(gh) + dy, 0, gh - 1)
        for dx in range(-hw, hw + 1):
            xx = np.clip(np.arange(gw) + dx, 0, gw - 1)
            cand = m[np.ix_(yy, xx)]
            out = np.maximum(out, cand) if e > 0 else np.minimum(out, cand)
    return out.astype(np.float32)


def boxes_for_gauss(sigma):
    n = 3.0
    w_ideal = math.sqrt(12.0 * sigma * sigma / n + 1.0)
    wl = math.floor(w_ideal)
    if wl % 2 == 0:
        wl -= 1
    wl = max(wl, 1)
    wu = wl + 2
    m = rround((12.0 * sigma * sigma - n * wl * wl - 4.0 * n * wl - 3.0 * n) / (-4.0 * wl - 4.0))
    return [wl if i < m else wu for i in range(3)]


def box_rows(src, r):
    """Box blur theo hàng, bán kính r, biên nhân đôi ô biên, cộng dồn f64, trả float32 (như box_rows của Rust)."""
    if r == 0:
        return src.copy()
    h, w = src.shape
    k = 2 * r + 1
    idx = np.clip(np.arange(-r, w + r), 0, w - 1)
    padded = src[:, idx].astype(np.float64)
    c = np.concatenate([np.zeros((h, 1)), np.cumsum(padded, axis=1)], axis=1)
    out = (c[:, 2 * r + 1: 2 * r + 1 + w] - c[:, 0:w]) / k
    return out.astype(np.float32)


def feather(m, f):
    gh, gw = m.shape
    sigma = f / 100.0 * EDGE * max(gw, gh)
    if sigma <= 0.0:
        return m.copy()
    cur = m
    for size in boxes_for_gauss(sigma):
        r = (size - 1) // 2
        cur = box_rows(cur, r)
        cur = box_rows(cur.T, r).T
    return cur


def smoothstep(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def light(angle_deg):
    a = angle_deg * math.pi / 180.0
    return math.sin(a), -math.cos(a)


def normal_dot(p32, lx, ly):
    f = feather(p32, 12.0).astype(np.float64)
    gh, gw = f.shape
    xp = np.minimum(np.arange(gw) + 1, gw - 1)
    xm = np.maximum(np.arange(gw) - 1, 0)
    yp = np.minimum(np.arange(gh) + 1, gh - 1)
    ym = np.maximum(np.arange(gh) - 1, 0)
    gx = (f[:, xp] - f[:, xm]) / 2.0
    gy = (f[yp, :] - f[ym, :]) / 2.0
    m = np.sqrt(gx * gx + gy * gy)
    with np.errstate(divide="ignore", invalid="ignore"):
        nl = -(gx * lx + gy * ly) / m
    return np.where(m < 1e-4, 0.0, nl)


def grid_uv(gw, gh):
    u = (np.arange(gw)[None, :] + 0.5) / gw + np.zeros((gh, 1))
    v = (np.arange(gh)[:, None] + 0.5) / gh + np.zeros((1, gw))
    return u, v


def aspect(gw, gh):
    long = max(gw, gh)
    return gw / long, gh / long


def rim(p32, s, gw, gh):
    lx, ly = light(s["angle"])
    e_in = 5.0 + 35.0 * s["width"] / 100.0
    eroded = expand(p32, -e_in)
    raw = np.maximum(p32 - eroded, np.float32(0.0))
    inner = feather(raw, 25.0).astype(np.float64)
    nl = normal_dot(p32, lx, ly)
    t = 0.8 - 1.8 * s["spread"] / 100.0
    m = float(inner.max())
    if m < 1e-4:
        return np.zeros((gh, gw))
    d = np.clip((nl - t) / (1.0 - t), 0.0, 1.0)
    return np.clip(inner * d / m, 0.0, 1.0)


def halo(p32, s, gw, gh):
    lx, ly = light(s["angle"])
    e_out = 5.0 + 25.0 * s["size"] / 100.0
    f_out = 20.0 + 60.0 * s["size"] / 100.0
    grown = feather(expand(p32, e_out), f_out).astype(np.float64)
    h = grown * (1.0 - 0.85 * p32.astype(np.float64))
    nl = normal_dot(p32, lx, ly)
    d = np.clip((nl + 1.0) / 2.0, 0.0, 1.0)
    k = s["directional"] / 100.0
    return np.clip(h * (1.0 - k + k * d), 0.0, 1.0)


def linear(s, gw, gh):
    lx, ly = light(s["angle"])
    sx, sy = aspect(gw, gh)
    u, v = grid_uv(gw, gh)
    p = (u - 0.5) * sx * lx + (v - 0.5) * sy * ly
    r = 0.3 + 1.2 * s["reach"] / 100.0
    q = np.clip(1.0 - (0.6 - p) / r, 0.0, 1.0)
    return q * q


def radial(s, gw, gh):
    sx, sy = aspect(gw, gh)
    u, v = grid_uv(gw, gh)
    cx, cy = s["x"] / 100.0, s["y"] / 100.0
    big_r = 0.03 + 0.97 * s["radius"] / 100.0
    soft = max(0.02, s["softness"] / 100.0)
    dist = np.sqrt(((u - cx) * sx) ** 2 + ((v - cy) * sy) ** 2)
    val = 1.0 - smoothstep(big_r * (1.0 - soft), big_r, dist)
    return 1.0 - val if s["invert"] else val


def flare(s, gw, gh):
    sx, sy = aspect(gw, gh)
    u, v = grid_uv(gw, gh)
    cx, cy = s["x"] / 100.0, s["y"] / 100.0
    g = 0.02 + 0.12 * s["size"] / 100.0
    ax, ay = 0.5 - cx, 0.5 - cy
    wd = 0.35 + 0.3 * s["size"] / 100.0
    dxs = (u - cx) * sx
    dys = (v - cy) * sy
    dist = np.sqrt(dxs * dxs + dys * dys)
    q = 1.0 / (1.0 + (dist / g) ** 2)
    glow = q * q
    streak = (s["streak"] / 100.0) * (1.0 / (1.0 + (dys / 0.006) ** 2)) * (1.0 / (1.0 + (dxs / wd) ** 2))
    ghost = np.zeros((gh, gw))
    for t, rr, ww in [(0.7, 0.05, 0.5), (1.2, 0.035, 0.35), (1.8, 0.07, 0.25)]:
        rho = rr * (0.5 + s["size"] / 100.0)
        w = ww * s["ghosts"] / 100.0
        d = np.sqrt(((u - (cx + t * ax)) * sx) ** 2 + ((v - (cy + t * ay)) * sy) ** 2)
        ghost = ghost + w * (1.0 - smoothstep(rho * 0.5, rho, d))
    return np.clip(glow + streak + ghost, 0.0, 1.0)


def main():
    path = sys.argv[1]
    with open(path, encoding="utf-8") as fh:
        doc = json.load(fh)
    gw, gh, pw, ph = doc["gw"], doc["gh"], doc["pw"], doc["ph"]
    base = np.array(doc["person"], dtype=np.float64).reshape(ph, pw)
    p32 = resample(base, pw, ph, gw, gh)
    fns = {"rim": rim, "halo": halo}
    worst = {}
    for name, case in doc["cases"].items():
        s = case
        if name in ("rim", "halo"):
            mine = fns[name](p32, s, gw, gh)
        elif name == "linear":
            mine = linear(s, gw, gh)
        elif name == "radial":
            mine = radial(s, gw, gh)
        else:
            mine = flare(s, gw, gh)
        ref = np.array(case["data"], dtype=np.float64).reshape(gh, gw)
        worst[name] = float(np.max(np.abs(mine - ref)))
    for name, diff in worst.items():
        print(f"{name:8s} chênh tối đa {diff:.3e}")
    ok = all(d < 1e-5 for d in worst.values())
    print("ĐẠT" if ok else "HỎNG")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
