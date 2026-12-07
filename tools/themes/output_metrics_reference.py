"""Tham chiếu numpy độc lập cho `edp-analyze::output_metrics` và `noise_sigma` (spec GĐ1d17 mục 3.1 và 3.2).
Dùng: py -3 -X utf8 tools/themes/output_metrics_reference.py <thư mục>
Với mỗi <tên>.f32 + <tên>.json (width, height; f32 little-endian HxWx3, tuyến tính Rec.2020) trong thư mục:
  - noise_sigma(ảnh, ev) với ev = trường exposure_ev của <tên>.json (mặc định 0);
  - nếu có <tên>.out.f32 + <tên>.out.json (ảnh KẾT QUẢ sRGB đã mã hóa, 0..1): output_metrics của nó.
Ghi output_reference.json: {tên: {"noise_sigma": x, "output": {...} | null}}.
Công thức khớp crates/edp-analyze/src/output.rs (histogram 4096 ngăn, bách phân vị là điểm giữa ngăn đầu tiên đạt ceil(p·n),
lưới lấy mẫu k = ceil(cạnh dài / 1024), bỏ 10% |Laplace| lớn nhất bằng sắp xếp, mẫu số 6 × số điểm giữ lại)."""
import json
import math
import sys
from pathlib import Path

import numpy as np

OUT_BINS = 4096
WARMTH_MAX_CHROMA = 0.08
WARMTH_L_MIN = 0.2
WARMTH_L_MAX = 0.95
WARMTH_MIN_FRACTION = 0.02
CLIP_HI = 0.995
CLIP_LO = 0.005
NOISE_LONG_EDGE = 1024
NOISE_DROP_TOP = 0.10
LUMA2020 = np.array([0.2627, 0.6780, 0.0593])


def srgb_decode(v):
    v = np.clip(v, 0.0, 1.0)
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def oklab_linear(rgb):
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    l = np.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    m = np.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    s = np.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    L = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s
    A = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s
    B = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s
    return L, A, B


def hist_quantile(hist, n, p):
    target = max(math.ceil(p * n), 1)
    cum = np.cumsum(hist)
    idx = int(np.searchsorted(cum, target, side="left"))  # ngăn đầu tiên có cum >= target
    if idx >= OUT_BINS:
        return 1.0 - 0.5 / OUT_BINS
    return (idx + 0.5) / OUT_BINS


def output_metrics(srgb):
    """srgb: mảng float64 HxWx3 đã mã hóa sRGB, 0..1 (không kẹp trước: kẹp như Rust)."""
    h, w, _ = srgb.shape
    n = h * w
    lin = srgb_decode(srgb.reshape(-1, 3).astype(np.float64))
    L, A, B = oklab_linear(lin)
    bins = np.minimum((np.clip(L, 0.0, 1.0) * OUT_BINS).astype(np.int64), OUT_BINS - 1)
    hist = np.bincount(bins, minlength=OUT_BINS).astype(np.int64)
    chroma = np.sqrt(A * A + B * B)
    mx = srgb.reshape(-1, 3).max(axis=1).astype(np.float32)
    warm = (chroma < WARMTH_MAX_CHROMA) & (L >= WARMTH_L_MIN) & (L <= WARMTH_L_MAX)
    warm_n = int(warm.sum())
    warmth = float(B[warm].mean()) if (warm_n > 0 and warm_n >= WARMTH_MIN_FRACTION * n) else None
    return {
        "l_median": hist_quantile(hist, n, 0.5),
        "l_spread": hist_quantile(hist, n, 0.95) - hist_quantile(hist, n, 0.05),
        "chroma_mean": float(chroma.sum() / n),
        "warmth": warmth,
        "clip_hi": float((mx >= np.float32(CLIP_HI)).sum() / n),
        "clip_lo": float((mx <= np.float32(CLIP_LO)).sum() / n),
    }


def noise_sigma(rgb, ev):
    h, w, _ = rgb.shape
    k = max(math.ceil(max(w, h) / NOISE_LONG_EDGE), 1)
    sub = rgb[::k, ::k]
    sh, sw, _ = sub.shape
    if sw < 3 or sh < 3:
        return 0.0
    y = np.clip((sub @ LUMA2020) * (2.0 ** ev), 0.0, 1.0)
    lap = (
        y[:-2, :-2] - 2 * y[:-2, 1:-1] + y[:-2, 2:]
        - 2 * y[1:-1, :-2] + 4 * y[1:-1, 1:-1] - 2 * y[1:-1, 2:]
        + y[2:, :-2] - 2 * y[2:, 1:-1] + y[2:, 2:]
    )
    r = np.sort(np.abs(lap).ravel())
    keep = int(math.floor(r.size * (1.0 - NOISE_DROP_TOP)))
    if keep == 0:
        return 0.0
    return math.sqrt(math.pi / 2) * float(r[:keep].sum()) / (6.0 * keep)


def read_f32(path, meta):
    data = np.fromfile(path, dtype="<f4").astype(np.float64)
    return data.reshape(int(meta["height"]), int(meta["width"]), 3)


def main():
    folder = Path(sys.argv[1])
    result = {}
    for f32 in sorted(folder.glob("*.f32")):
        if f32.name.endswith(".out.f32"):
            continue
        name = f32.stem
        meta = json.loads((folder / f"{name}.json").read_text(encoding="utf-8"))
        rgb = read_f32(f32, meta)
        ev = float(meta.get("exposure_ev", 0.0))
        entry = {"noise_sigma": noise_sigma(rgb, ev), "output": None}
        out_f32 = folder / f"{name}.out.f32"
        out_json = folder / f"{name}.out.json"
        if out_f32.exists() and out_json.exists():
            out_meta = json.loads(out_json.read_text(encoding="utf-8"))
            entry["output"] = output_metrics(read_f32(out_f32, out_meta))
        result[name] = entry
        print(f"{name}: noise_sigma {entry['noise_sigma']:.8f} ev {ev}")
    (folder / "output_reference.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(f"ghi {folder / 'output_reference.json'} ({len(result)} ảnh)")


if __name__ == "__main__":
    main()
