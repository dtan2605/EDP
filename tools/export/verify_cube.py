"""Kiểm độc lập `.cube` (spec GĐ1d2 mục 3.6). Dùng numpy, tifffile, scikit-image; không dùng mã Rust. Chỉ in số, không mở ảnh để xem.

Dùng:
  py -X utf8 tools/export/verify_cube.py <thư mục của cube_check> [--max-mean 0.25] [--max-p99 1.0] [--max-rust-delta 0.05]
  py -X utf8 tools/export/verify_cube.py <thư mục của cube_check> --affinity <tệp TIFF xuất từ Affinity> --key <mã.chủ đề> [--max-mean 0.25] [--max-p99 1.0]

Chế độ 1: với mỗi `<khoá>.cube` (khoá = `<mã>.<chủ đề>`) trong thư mục, đọc `<khoá>.base.tif` (ảnh nền), `<khoá>.ref.tif` (tham chiếu toàn cục) và, nếu có, `<khoá>.lutapplied.tif`
(LUT áp lên ảnh nền do Rust). Áp LUT bằng numpy theo tetrahedral và tam tuyến, so với ref bằng ΔE2000 của scikit-image, chia theo điểm bị kẹp (kênh lớn nhất của ảnh nền ≥ 0,999).
  HỎNG khi: ở điểm KHÔNG bị kẹp (tetrahedral) ΔE2000 trung bình ≥ `--max-mean` hoặc p99 ≥ `--max-p99`; hoặc Python tetrahedral so với Rust (`lutapplied.tif`) có ΔE2000 tối đa ≥ `--max-rust-delta`.
  ΔE2000 tối đa và tỷ lệ điểm có ΔE > 1 chỉ báo, không có ngưỡng (spec GĐ1d2 mục 9, R2). Điểm bị kẹp cũng chỉ báo.
Chế độ 2 (`--affinity`): so tệp Affinity xuất ra với Python áp cùng `.cube` lên cùng `.base.tif` (HỎNG theo cùng ngưỡng trung bình và p99 ở điểm không bị kẹp); so với `ref.tif` chỉ báo.
Thoát 0 nếu không có kiểm tra hỏng."""
import sys
from pathlib import Path

import numpy as np
import tifffile
from skimage.color import deltaE_ciede2000, rgb2lab

CLIP = 0.999


def read_cube(path):
    size, rows = None, []
    for raw in Path(path).read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or line.startswith("TITLE") or line.startswith("DOMAIN_"):
            continue
        if line.startswith("LUT_3D_SIZE"):
            size = int(line.split()[1])
            continue
        rows.append([float(v) for v in line.split()])
    assert size is not None and len(rows) == size ** 3, f"{path}: LUT_3D_SIZE và số dòng không khớp"
    return np.array(rows, dtype=np.float64).reshape(size, size, size, 3)  # [b][g][r]


def read_tif(path):
    a = tifffile.imread(path)
    assert a.ndim == 3 and a.shape[2] == 3 and a.dtype == np.uint16, f"{path}: cần TIFF 16-bit 3 kênh, có {a.shape} {a.dtype}"
    return a.astype(np.float64) / 65535.0


def apply_trilinear(lut, rgb):
    n = lut.shape[0]
    x = np.clip(rgb, 0, 1) * (n - 1)
    i = np.minimum(np.floor(x).astype(int), n - 2)
    f = x - i
    out = 0.0
    for db in (0, 1):
        for dg in (0, 1):
            for dr in (0, 1):
                w = (f[..., 0] if dr else 1 - f[..., 0]) * (f[..., 1] if dg else 1 - f[..., 1]) * (f[..., 2] if db else 1 - f[..., 2])
                out = out + w[..., None] * lut[i[..., 2] + db, i[..., 1] + dg, i[..., 0] + dr]
    return out


def apply_tetra(lut, rgb):
    n = lut.shape[0]
    x = np.clip(rgb, 0, 1) * (n - 1)
    i = np.minimum(np.floor(x).astype(int), n - 2)
    f = x - i
    r, g, b = i[..., 0], i[..., 1], i[..., 2]
    fr, fg, fb = (f[..., k][..., None] for k in range(3))

    def at(dr, dg, db):
        return lut[b + db, g + dg, r + dr]

    c000, c100, c010, c001 = at(0, 0, 0), at(1, 0, 0), at(0, 1, 0), at(0, 0, 1)
    c110, c101, c011, c111 = at(1, 1, 0), at(1, 0, 1), at(0, 1, 1), at(1, 1, 1)
    a1 = c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110)  # fr >= fg >= fb
    a2 = c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101)  # fr >= fb > fg
    a3 = c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101)  # fb > fr >= fg
    a4 = c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110)  # fg > fr >= fb
    a5 = c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011)  # fg >= fb > fr
    a6 = c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011)  # fb > fg > fr
    frge_g, fgge_b, frge_b = (fr >= fg), (fg >= fb), (fr >= fb)
    return np.select(
        [frge_g & fgge_b, frge_g & ~fgge_b & frge_b, frge_g & ~fgge_b & ~frge_b, ~frge_g & frge_b, ~frge_g & ~frge_b & fgge_b],
        [a1, a2, a3, a4, a5],
        default=a6,
    )


def delta_e(a, b):
    return deltaE_ciede2000(rgb2lab(np.clip(a, 0, 1)), rgb2lab(np.clip(b, 0, 1)))


def stats(v):
    if v.size == 0:
        return "không có điểm"
    return f"n={v.size} trung bình {v.mean():.4f} p95 {np.percentile(v, 95):.4f} p99 {np.percentile(v, 99):.4f} tối đa {v.max():.4f} ΔE>1: {(v > 1.0).mean():.4%}"


def split(de, clipped):
    return de[~clipped], de[clipped]


def report(tag, applied, ref, clipped):
    keep, clip = split(delta_e(applied, ref), clipped)
    print(f"  {tag}: không kẹp: {stats(keep)}")
    print(f"  {tag}: bị kẹp   : {stats(clip)}")
    return keep


def check_distribution(key, what, keep, max_mean, max_p99, fails):
    if keep.size == 0:
        return
    mean, p99 = float(keep.mean()), float(np.percentile(keep, 99))
    if mean >= max_mean:
        fails.append(f"{key}: {what}: ΔE2000 trung bình {mean:.4f} ≥ {max_mean}")
    if p99 >= max_p99:
        fails.append(f"{key}: {what}: ΔE2000 p99 {p99:.4f} ≥ {max_p99}")


def main():
    argv = sys.argv[1:]
    if not argv:
        print(__doc__)
        return 64
    d = Path(argv[0])
    opt = lambda k, default=None: argv[argv.index(k) + 1] if k in argv else default
    max_mean = float(opt("--max-mean", "0.25"))
    max_p99 = float(opt("--max-p99", "1.0"))
    max_rust = float(opt("--max-rust-delta", "0.05"))
    fails = []
    if "--affinity" in argv:
        key = opt("--key")
        lut, base, ref = read_cube(d / f"{key}.cube"), read_tif(d / f"{key}.base.tif"), read_tif(d / f"{key}.ref.tif")
        aff = read_tif(Path(opt("--affinity")))
        assert aff.shape == base.shape, f"kích thước Affinity {aff.shape} khác ảnh nền {base.shape}"
        clipped = base.max(-1) >= CLIP
        py = apply_tetra(lut, base)
        print(f"{key}: Affinity so với Python áp cùng .cube lên cùng ảnh nền (tetrahedral)")
        keep = report("Affinity ↔ Python tetra", aff, py, clipped)
        print(f"{key}: Affinity so với Python (tam tuyến)")
        report("Affinity ↔ Python tam tuyến", aff, apply_trilinear(lut, base), clipped)
        print(f"{key}: Affinity so với tham chiếu toàn cục (chỉ báo)")
        report("Affinity ↔ ref", aff, ref, clipped)
        check_distribution(key, "Affinity khác Python tetrahedral", keep, max_mean, max_p99, fails)
    else:
        keys = sorted(p.name[: -len(".cube")] for p in d.glob("*.cube"))
        assert keys, f"không có .cube trong {d}"
        for key in keys:
            lut, base, ref = read_cube(d / f"{key}.cube"), read_tif(d / f"{key}.base.tif"), read_tif(d / f"{key}.ref.tif")
            clipped = base.max(-1) >= CLIP
            print(f"{key}: LUT {lut.shape[0]}³, điểm bị kẹp {clipped.mean():.4%}")
            tetra = apply_tetra(lut, base)
            keep = report("tetrahedral ↔ ref", tetra, ref, clipped)
            report("tam tuyến   ↔ ref", apply_trilinear(lut, base), ref, clipped)
            check_distribution(key, "tetrahedral so với tham chiếu", keep, max_mean, max_p99, fails)
            rust = d / f"{key}.lutapplied.tif"
            if rust.exists():
                de = delta_e(tetra, read_tif(rust))
                print(f"  Python tetra ↔ Rust: tối đa {de.max():.5f} trung bình {de.mean():.6f}")
                if de.max() >= max_rust:
                    fails.append(f"{key}: Python và Rust lệch {de.max():.5f} ≥ {max_rust}")
    for f in fails:
        print("FAIL " + f)
    print(f"{len(fails)} kiểm tra hỏng")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
