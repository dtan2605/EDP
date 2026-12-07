"""GDd1d14: ban tham chieu numpy (float64) cho ba hinh dang anh sang co hoa van: dapple (nang xuyen la), window (nang xuyen cua so), shafts (tia nang).
Nguon su that cua cong thuc; Rust (`edp_core::mask_resolve`) phai khop (lech toi da <= 1e-5). Chi dung + - x /, so sanh, sqrt, floor, bam so nguyen.
Dung: py -3 tools/effects/gobo_reference.py <ra.json>   (ghi cac ca thu: kieu, shape, luoi gw x gh, mat na)
Toa do: u = (x + 0.5)/gw, v = (y + 0.5)/gh; X = u*SX, Y = v*SY; SX = gw/max(gw,gh), SY = gh/max(gw,gh)."""
import json, math, sys
import numpy as np

DEFAULTS = {
    "shafts": dict(x=88.0, y=0.0, length=95.0, size=30.0, softness=70.0, density=28.0, seed=5.0, invert=False),
    "dapple": dict(size=18.0, density=55.0, softness=30.0, angle=60.0, reach=80.0, seed=3.0, invert=False),
    "window": dict(x=55.0, y=42.0, width=62.0, height=68.0, columns=2.0, rows=3.0, bars=22.0, angle=60.0, softness=30.0, invert=False),
}

def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)

def hash01(ix, iy, seed):
    """ix, iy: mang so nguyen (int64); quan 32-bit nhu u32. seed: so nguyen."""
    m = np.uint64(0xFFFFFFFF)
    a = (ix.astype(np.int64).astype(np.uint64) & m) * np.uint64(73856093) & m
    b = (iy.astype(np.int64).astype(np.uint64) & m) * np.uint64(19349663) & m
    c = np.uint64((int(seed) * 83492791) & 0xFFFFFFFF)
    x = (a ^ b ^ c) & m
    x ^= x >> np.uint64(16); x = (x * np.uint64(0x7feb352d)) & m
    x ^= x >> np.uint64(15); x = (x * np.uint64(0x846ca68b)) & m
    x ^= x >> np.uint64(16)
    return (x & np.uint64(0xFFFF)).astype(np.float64) / 65535.0

def vnoise(x, y, seed):
    ix, iy = np.floor(x), np.floor(y)
    fx, fy = x - ix, y - iy
    fx, fy = fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy)
    a = hash01(ix, iy, seed); b = hash01(ix + 1, iy, seed); c = hash01(ix, iy + 1, seed); d = hash01(ix + 1, iy + 1, seed)
    return (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy

def vnoise1(x, seed):
    ix = np.floor(x); f = x - ix; f = f * f * (3.0 - 2.0 * f)
    z = np.zeros_like(ix)
    return hash01(ix, z, seed) * (1.0 - f) + hash01(ix + 1, z, seed) * f

def grid(gw, gh):
    yy, xx = np.mgrid[0:gh, 0:gw].astype(np.float64)
    u, v = (xx + 0.5) / gw, (yy + 0.5) / gh
    m = max(gw, gh)
    sx, sy = gw / m, gh / m
    return u, v, u * sx, v * sy, sx, sy

def dapple(gw, gh, p):
    u, v, X, Y, SX, SY = grid(gw, gh)
    a = math.radians(p["angle"]); lx, ly = math.sin(a), -math.cos(a)
    pp = (X - 0.5 * SX) * lx + (Y - 0.5 * SY) * ly
    qq = -(X - 0.5 * SX) * ly + (Y - 0.5 * SY) * lx
    f = 3.0 + 22.0 * (1.0 - p["size"] / 100.0)
    s = int(p["seed"])
    n = 0.55 * vnoise(pp * f * 0.7, qq * f * 1.3, s) + 0.30 * vnoise(pp * f * 1.9 + 7.1, qq * f * 3.5 + 3.3, s + 1) + 0.15 * vnoise(pp * f * 4.3 + 1.7, qq * f * 7.9 + 9.2, s + 2)
    thr = 0.80 - 0.55 * p["density"] / 100.0
    wd = 0.02 + 0.18 * p["softness"] / 100.0
    m = sstep(thr - wd, thr + wd, n)
    r = 0.3 + 1.2 * p["reach"] / 100.0
    g = np.clip(1.0 - (0.6 - pp) / r, 0.0, 1.0); g = g * g
    return m * g

def window(gw, gh, p):
    u, v, X, Y, SX, SY = grid(gw, gh)
    a = math.radians(p["angle"]); k = math.sin(a) * 0.8
    cx, cy = p["x"] / 100.0 * SX, p["y"] / 100.0 * SY
    Wd, Hd = 0.1 + 0.7 * p["width"] / 100.0, 0.1 + 0.9 * p["height"] / 100.0
    pp = (X - cx) + k * (Y - cy)
    qq = Y - cy
    e = 0.004 + 0.06 * p["softness"] / 100.0
    def sr(val, lo, hi): return sstep(lo - e, lo + e, val) * (1.0 - sstep(hi - e, hi + e, val))
    m = sr(pp, -Wd / 2, Wd / 2) * sr(qq, -Hd / 2, Hd / 2)
    cols, rows = int(p["columns"]), int(p["rows"])
    bw = p["bars"] / 100.0 * 0.3 * Wd / cols
    for i in range(1, cols):
        c = -Wd / 2 + i * Wd / cols
        m = m * (1.0 - sr(pp, c - bw / 2, c + bw / 2))
    bh = p["bars"] / 100.0 * 0.3 * Hd / rows
    for i in range(1, rows):
        c = -Hd / 2 + i * Hd / rows
        m = m * (1.0 - sr(qq, c - bh / 2, c + bh / 2))
    return m

def shafts(gw, gh, p):
    u, v, X, Y, SX, SY = grid(gw, gh)
    dx, dy = (u - p["x"] / 100.0) * SX, (v - p["y"] / 100.0) * SY
    r = np.sqrt(dx * dx + dy * dy) + 1e-6
    q = dx / (np.abs(dx) + np.abs(dy) + 1e-6)
    pa = np.where(dy < 0, 3.0 + q, 1.0 - q)
    fq = 5.0 + 25.0 * p["size"] / 100.0
    s = int(p["seed"])
    n = 0.65 * vnoise1(pa * fq, s) + 0.35 * vnoise1(pa * fq * 2.3 + 17.0, s + 1)
    thr = 0.85 - 0.5 * p["density"] / 100.0
    wd = 0.03 + 0.25 * p["softness"] / 100.0
    st = sstep(thr - wd, thr + wd, n)
    L = 0.3 + 1.2 * p["length"] / 100.0
    fr = np.clip(1.0 - r / L, 0.0, 1.0) ** 1.5
    return st * fr

GEN = {"dapple": dapple, "window": window, "shafts": shafts}

def mask(kind, gw, gh, shape):
    p = dict(DEFAULTS[kind]); p.update(shape)
    m = GEN[kind](gw, gh, p)
    return 1.0 - m if p.get("invert") else m

CASES = [
    ("dapple", 96, 64, {}),
    ("dapple", 64, 96, {"size": 60.0, "density": 30.0, "softness": 80.0, "angle": 200.0, "reach": 40.0, "seed": 11.0}),
    ("dapple", 80, 80, {"invert": True}),
    ("window", 96, 64, {}),
    ("window", 64, 96, {"x": 30.0, "y": 70.0, "width": 40.0, "height": 30.0, "columns": 3.0, "rows": 1.0, "bars": 60.0, "angle": 300.0, "softness": 80.0}),
    ("window", 80, 80, {"invert": True}),
    ("shafts", 96, 64, {}),
    ("shafts", 64, 96, {"x": 10.0, "y": 100.0, "length": 50.0, "size": 80.0, "softness": 20.0, "density": 60.0, "seed": 42.0}),
    ("shafts", 80, 80, {"x": 50.0, "y": 50.0, "invert": True}),
]

if __name__ == "__main__":
    out = []
    for kind, gw, gh, shape in CASES:
        m = mask(kind, gw, gh, shape)
        assert m.min() >= -1e-12 and m.max() <= 1.0 + 1e-12, (kind, m.min(), m.max())
        out.append({"type": kind, "gw": gw, "gh": gh, "shape": shape, "mask": [float(x) for x in m.ravel()]})
    json.dump(out, open(sys.argv[1], "w"), separators=(",", ":"))
    print("ok", len(out), [round(float(np.mean(c["mask"])), 3) for c in out])
