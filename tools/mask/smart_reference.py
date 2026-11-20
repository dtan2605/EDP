"""Tham chieu doc lap (numpy + scipy, float64) cho co thong minh (GD1d6c3b2, spec muc 4): anh dan duong, cat net theo bien.
Viet lai tu dinh nghia trong spec, KHONG doc ma Rust. Sinh crates/edp-core/tests/data/smart_reference.json cho test smart_reference.rs.
Anh thu la cac khoi mau phang (khong nhieu) de quyet dinh m khong nam sat nguong (so sanh f32 va f64 khong lat o nao).
Dung: spikes\\.venv\\Scripts\\python.exe -X utf8 tools\\mask\\smart_reference.py [tep ra]"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import dijkstra

root = Path(__file__).resolve().parents[2]
out = Path(sys.argv[1]) if len(sys.argv) > 1 else root / "crates" / "edp-core" / "tests" / "data" / "smart_reference.json"

STEP = 0.05
CORE_FRAC, CORE_MIN = 0.2, 1.5


def axis_w(src, dst):
    """Ma tran trung binh theo dien tich (dst x src)."""
    ratio = src / dst
    W = np.zeros((dst, src))
    for k in range(dst):
        a, b = k * ratio, (k + 1) * ratio
        for i in range(int(np.floor(a)), min(int(np.ceil(b)), src)):
            W[k, i] = max(min(b, i + 1) - max(a, i), 0.0) / (b - a)
    return W


def guide(img, gw, gh):
    """img: (sh, sw, 3) tuyen tinh. Tra (gh, gw, 3) dac trung 100*sqrt(clamp)."""
    sh, sw, _ = img.shape
    tmp = np.einsum("gx,yxc->ygc", axis_w(sw, gw), img)  # (sh, gw, 3)
    avg = np.einsum("hy,ygc->hgc", axis_w(sh, gh), tmp)  # (gh, gw, 3)
    return 100.0 * np.sqrt(np.clip(avg, 0.0, 1.0))


def stroke_cov(gw, gh, st):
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
    dist = np.full((gh, gw), np.inf)
    for a, b in segs:
        dx, dy = b[0] - a[0], b[1] - a[1]
        len2 = dx * dx + dy * dy
        t = np.clip(((cx - a[0]) * dx + (cy - a[1]) * dy) / len2, 0.0, 1.0) if len2 > 0 else np.zeros((gh, gw))
        d = np.sqrt((cx - (a[0] + t * dx)) ** 2 + (cy - (a[1] + t * dy)) ** 2)
        s = np.clip((d - inner) / w, 0.0, 1.0)
        v = np.where(d >= r, 0.0, np.where(d <= inner, 1.0, 1.0 - s * s * (3.0 - 2.0 * s)))
        cov = np.maximum(cov, v)
        dist = np.minimum(dist, d)
    return cov, dist, r


def delta_of(snap):
    t = min(max((snap - 1.0) / 99.0, 0.0), 1.0)
    return 4.0 + 44.0 * (1.0 - t) ** 2


def geodesic(feat, dom, seeds):
    gh, gw = dom.shape
    idx = -np.ones((gh, gw), int)
    cells = np.argwhere(dom)
    idx[dom] = np.arange(len(cells))
    rows, cols, wts = [], [], []
    for dy, dx in ((0, 1), (1, 0)):
        a = dom[: gh - dy, : gw - dx]
        b = dom[dy:, dx:]
        both = a & b
        ia, ib = idx[: gh - dy, : gw - dx][both], idx[dy:, dx:][both]
        c = np.linalg.norm(feat[: gh - dy, : gw - dx][both] - feat[dy:, dx:][both], axis=-1) + STEP
        rows += [ia, ib]
        cols += [ib, ia]
        wts += [c, c]
    g = coo_matrix((np.concatenate(wts), (np.concatenate(rows), np.concatenate(cols))), shape=(len(cells), len(cells))).tocsr()
    src = idx[seeds]
    d = dijkstra(g, directed=True, indices=src, min_only=True)
    full = np.full((gh, gw), np.inf)
    full[dom] = d
    return full


def smooth3(m):
    p = np.pad(m, 1, mode="edge")
    t = 0.25 * p[1:-1, :-2] + 0.5 * p[1:-1, 1:-1] + 0.25 * p[1:-1, 2:]
    tp = np.pad(t, ((1, 1), (0, 0)), mode="edge")
    return 0.25 * tp[:-2] + 0.5 * tp[1:-1] + 0.25 * tp[2:]


def snapped_cov(feat, st):
    gh, gw = feat.shape[:2]
    cov, dist, r = stroke_cov(gw, gh, st)
    F = cov > 0
    if not F.any():
        return cov
    p = np.pad(F, 1)
    near = p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    ring = near & ~F
    core = F & (dist <= max(CORE_FRAC * r, CORE_MIN))
    if not core.any() or not ring.any():
        return cov
    dom = F | ring
    dfg, dbg = geodesic(feat, dom, core), geodesic(feat, dom, ring)
    m = (F & np.isfinite(dfg) & (dfg <= dbg + delta_of(st["snap"]))).astype(float)
    m[core] = 1.0
    return cov * smooth3(m)


def apply(base, feat, strokes):
    m = base.copy()
    for st in strokes:
        c = snapped_cov(feat, st) if st["snap"] > 0 else stroke_cov(m.shape[1], m.shape[0], st)[0]
        m = np.maximum(m, c) if st["mode"] == "add" else m * (1.0 - c)
    return m


def blocks(sw, sh):
    """Anh tuyen tinh: nen xanh, hinh chu nhat do (x 30..65%, y 25..80%), hinh vuong vang o goc tren phai."""
    img = np.empty((sh, sw, 3))
    img[:] = (0.05, 0.10, 0.45)
    x0, x1, y0, y1 = int(0.30 * sw), int(0.65 * sw), int(0.25 * sh), int(0.80 * sh)
    img[y0:y1, x0:x1] = (0.80, 0.25, 0.15)
    img[: int(0.2 * sh), int(0.8 * sw):] = (0.9, 0.8, 0.1)
    return img


def blocks_low(sw, sh):
    """Anh tuong phan thap: nen xam, hinh chu nhat nhat hon (cung vi tri), de do nhay (snap) quyet dinh."""
    img = np.empty((sh, sw, 3))
    img[:] = (0.30, 0.30, 0.30)
    x0, x1, y0, y1 = int(0.30 * sw), int(0.65 * sw), int(0.25 * sh), int(0.80 * sh)
    img[y0:y1, x0:x1] = (0.36, 0.30, 0.30)
    return img


def case(name, sw, sh, gw, gh, strokes, base="zeros", low=False):
    img = blocks_low(sw, sh) if low else blocks(sw, sh)
    feat = guide(img, gw, gh)
    b = np.zeros((gh, gw)) if base == "zeros" else np.ones((gh, gw))
    res = apply(b, feat, strokes)
    return {"name": name, "src_w": sw, "src_h": sh, "gw": gw, "gh": gh, "image": [round(float(v), 6) for v in img.ravel()], "base": base, "strokes": strokes,
            "expected": [float(v) for v in res.ravel()]}


def st(mode, radius, hardness, snap, pts):
    return {"mode": mode, "radius": radius, "hardness": hardness, "snap": snap, "pts": pts}


def main():
    cases = []
    # canh trai cua hinh chu nhat o x = 0,30; net di doc canh, tam nam trong hinh chu nhat (x = 0,34), tran ra ngoai
    edge_l = [3400, 3000, 3400, 7000]
    cases.append(case("same_size_snap50", 48, 36, 48, 36, [st("add", 1000, 50, 50, edge_l)]))
    cases.append(case("non_integer_downscale_snap80", 71, 53, 48, 36, [st("add", 1000, 50, 80, edge_l)]))
    cases.append(case("weak_snap1", 48, 36, 48, 36, [st("add", 1000, 50, 1, edge_l)]))
    cases.append(case("strong_snap100", 48, 36, 48, 36, [st("add", 1000, 50, 100, edge_l)]))
    cases.append(case("erase_smart", 48, 36, 48, 36, [st("add", 2500, 100, 0, [5000, 5000]), st("erase", 1000, 50, 50, edge_l)], base="zeros"))
    cases.append(case("soft_interior", 48, 36, 48, 36, [st("add", 1200, 0, 50, [4200, 5000, 5400, 5000])]))
    cases.append(case("touches_grid_border", 48, 36, 48, 36, [st("add", 1200, 50, 60, [300, 5000, 1500, 5000])]))
    for sn in (1, 50, 100):
        cases.append(case(f"low_contrast_snap{sn}", 48, 36, 48, 36, [st("add", 1000, 50, sn, edge_l)], low=True))
    cases.append(case("curvy_two_edges_hard", 48, 36, 48, 36, [st("add", 900, 100, 50, [3400, 3000, 3400, 7000, 6000, 7000, 6000, 3000])]))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"cases": cases}), encoding="utf-8")
    for c in cases:
        e = np.array(c["expected"])
        print(f"{c['name']:30s} cells {c['gw']}x{c['gh']}  sum {e.sum():8.2f}  max {e.max():.3f}")


if __name__ == "__main__":
    main()
