"""Tham chieu doc lap (numpy, float64) cho bo dung mat na cua co (GD1d6c3b, spec muc 4): net co, Expand, Feather.
Viet lai tu dinh nghia trong spec, KHONG doc ma Rust. Sinh crates/edp-core/tests/data/brush_reference.json cho test brush_reference.rs.
Dung: spikes\\.venv\\Scripts\\python.exe -X utf8 tools\\mask\\brush_reference.py [tep ra]"""
import json
import sys
from pathlib import Path

import numpy as np

root = Path(__file__).resolve().parents[2]
out = Path(sys.argv[1]) if len(sys.argv) > 1 else root / "crates" / "edp-core" / "tests" / "data" / "brush_reference.json"
EDGE = 0.05


def stroke_cov(gw, gh, st):
    """Do phu cua mot net: max tren cac doan cua a(d), d = khoang cach tam o den doan."""
    long = max(gw, gh)
    r = st["radius"] / 10000.0 * long
    hard = min(max(st["hardness"] / 100.0, 0.0), 1.0)
    w = max(r * (1.0 - hard), 1.0)
    inner = r - w
    pts = [(st["pts"][i] / 10000.0 * gw, st["pts"][i + 1] / 10000.0 * gh) for i in range(0, len(st["pts"]), 2)]
    segs = [(pts[0], pts[0])] if len(pts) == 1 else list(zip(pts[:-1], pts[1:]))
    cx = np.arange(gw)[None, :] + 0.5
    cy = np.arange(gh)[:, None] + 0.5
    cov = np.zeros((gh, gw))
    for a, b in segs:
        dx, dy = b[0] - a[0], b[1] - a[1]
        len2 = dx * dx + dy * dy
        t = np.clip(((cx - a[0]) * dx + (cy - a[1]) * dy) / len2, 0.0, 1.0) if len2 > 0 else np.zeros((gh, gw))
        d = np.sqrt((cx - (a[0] + t * dx)) ** 2 + (cy - (a[1] + t * dy)) ** 2)
        s = np.clip((d - inner) / w, 0.0, 1.0)
        v = np.where(d >= r, 0.0, np.where(d <= inner, 1.0, 1.0 - s * s * (3.0 - 2.0 * s)))
        cov = np.maximum(cov, v)
    return cov


def apply_strokes(base, strokes):
    gh, gw = base.shape
    m = base.copy()
    for st in strokes:
        c = stroke_cov(gw, gh, st)
        m = np.maximum(m, c) if st["mode"] == "add" else m * (1.0 - c)
    return m


def expand(m, e):
    gh, gw = m.shape
    rho = abs(e) / 50.0 * EDGE * max(gw, gh)
    ri = int(np.floor(rho))
    if ri < 1:
        return m.copy()
    p = np.pad(m, ri, mode="edge")
    res = m.copy()
    f = np.maximum if e > 0 else np.minimum
    for dy in range(-ri, ri + 1):
        for dx in range(-ri, ri + 1):
            if dx * dx + dy * dy <= rho * rho:
                res = f(res, p[ri + dy: ri + dy + gh, ri + dx: ri + dx + gw])
    return res


def boxes(sigma):
    n = 3
    wi = np.sqrt(12 * sigma * sigma / n + 1)
    wl = int(np.floor(wi))
    if wl % 2 == 0:
        wl -= 1
    wl = max(wl, 1)
    wu = wl + 2
    m = int(np.round((12 * sigma * sigma - n * wl * wl - 4 * n * wl - 3 * n) / (-4.0 * wl - 4.0)))
    return [wl if i < m else wu for i in range(n)]


def box_rows(m, r):
    if r == 0:
        return m.copy()
    p = np.pad(m, ((0, 0), (r, r)), mode="edge")
    c = np.concatenate([np.zeros((m.shape[0], 1)), np.cumsum(p, axis=1)], axis=1)
    k = 2 * r + 1
    return (c[:, k:] - c[:, :-k]) / k


def feather(m, f):
    gh, gw = m.shape
    sigma = f / 100.0 * EDGE * max(gw, gh)
    if sigma <= 0:
        return m.copy()
    cur = m
    for size in boxes(sigma):
        r = (size - 1) // 2
        cur = box_rows(cur, r)
        cur = box_rows(cur.T, r).T
    return cur


def blob(gw, gh):
    """Mat na mau tat dinh (khong ngau nhien): hai khoi va mot vet mem, lam tron 4 chu so."""
    y, x = np.mgrid[0:gh, 0:gw]
    m = np.zeros((gh, gw))
    m[(x >= 8) & (x < 26) & (y >= 6) & (y < 24)] = 1.0
    m[(x >= 34) & (x < 52) & (y >= 20) & (y < 40)] = 0.6
    m += 0.4 * np.exp(-(((x - 30) / 9.0) ** 2 + ((y - 10) / 5.0) ** 2))
    m[0:3, :] = 0.0
    m[:, gw - 2:] = 1.0
    return np.round(np.clip(m, 0.0, 1.0), 4)


def r6(a):
    return [round(float(v), 6) for v in a.reshape(-1)]


cases = []
sgw, sgh = 40, 30
zero = np.zeros((sgh, sgw))
cases.append({"kind": "strokes", "w": sgw, "h": sgh, "base": "zero", "strokes": [
    {"mode": "add", "radius": 1000, "hardness": 100.0, "pts": [5000, 5000]},
]})
cases.append({"kind": "strokes", "w": sgw, "h": sgh, "base": "zero", "strokes": [
    {"mode": "add", "radius": 600, "hardness": 0.0, "pts": [1000, 2000, 5000, 7000, 9000, 3000]},
    {"mode": "add", "radius": 400, "hardness": 60.0, "pts": [200, 9800]},
]})
cases.append({"kind": "strokes", "w": sgw, "h": sgh, "base": "zero", "strokes": [
    {"mode": "add", "radius": 2500, "hardness": 100.0, "pts": [5000, 5000]},
    {"mode": "erase", "radius": 800, "hardness": 40.0, "pts": [3000, 5000, 7000, 5000]},
    {"mode": "add", "radius": 300, "hardness": 100.0, "pts": [5000, 5000, 5000, 5000]},
]})
bw, bh = 60, 45
b = blob(bw, bh)
cases.append({"kind": "strokes", "w": bw, "h": bh, "base": "blob", "strokes": [
    {"mode": "erase", "radius": 900, "hardness": 80.0, "pts": [3000, 3000, 4500, 6000]},
    {"mode": "add", "radius": 700, "hardness": 20.0, "pts": [8000, 8000, 9500, 9500, 9900, 100]},
]})
for e in (40.0, -40.0, 25.0, -25.0):
    cases.append({"kind": "expand", "w": bw, "h": bh, "e": e})
for f in (20.0, 40.0, 60.0, 100.0):
    cases.append({"kind": "feather", "w": bw, "h": bh, "f": f})

for c in cases:
    if c["kind"] == "strokes":
        base = b if c["base"] == "blob" else np.zeros((c["h"], c["w"]))
        exp = apply_strokes(base, c["strokes"])
    elif c["kind"] == "expand":
        exp = expand(b, c["e"])
    else:
        exp = feather(b, c["f"])
    c["expected"] = r6(exp)

doc = {"blob": {"w": bw, "h": bh, "data": [round(float(v), 4) for v in b.reshape(-1)]}, "cases": cases}
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(json.dumps(doc, separators=(",", ":")), encoding="utf-8")
print(f"ghi {out} ({out.stat().st_size} byte, {len(cases)} ca)")
