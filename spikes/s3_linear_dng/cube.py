import numpy as np


def identity_lut(size=33):
    """Shape (S,S,S,3) lập chỉ mục [b][g][r]; làm phẳng theo C-order cho R chạy nhanh nhất (đúng thứ tự .cube)."""
    g = np.linspace(0, 1, size)
    b, gg, r = np.meshgrid(g, g, g, indexing="ij")
    return np.stack([r, gg, b], axis=-1)


def warm_lut(size=33):
    lut = identity_lut(size)
    lut[..., 0] = np.clip(lut[..., 0] * 1.06, 0, 1)
    lut[..., 2] = lut[..., 2] * 0.94
    return lut


def write_cube(path, lut, title="EDP S-3"):
    size = lut.shape[0]
    lines = [f'TITLE "{title}"', f"LUT_3D_SIZE {size}", "DOMAIN_MIN 0.0 0.0 0.0", "DOMAIN_MAX 1.0 1.0 1.0"]
    lines += [f"{r:.6f} {g:.6f} {b:.6f}" for r, g, b in lut.reshape(-1, 3)]
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")


def apply_lut(lut, rgb):
    """Nội suy tam tuyến. rgb (...,3) trong [0,1]."""
    s = lut.shape[0]
    x = np.clip(np.asarray(rgb, dtype=np.float64), 0, 1) * (s - 1)
    i0 = np.minimum(np.floor(x).astype(int), s - 2)
    f = x - i0
    out = 0.0
    for db in (0, 1):
        for dg in (0, 1):
            for dr in (0, 1):
                wr = f[..., 0] if dr else 1 - f[..., 0]
                wg = f[..., 1] if dg else 1 - f[..., 1]
                wb = f[..., 2] if db else 1 - f[..., 2]
                corner = lut[i0[..., 2] + db, i0[..., 1] + dg, i0[..., 0] + dr]
                out = out + (wr * wg * wb)[..., None] * corner
    return out
