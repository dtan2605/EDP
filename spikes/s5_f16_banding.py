import sys
from pathlib import Path

import numpy as np
from PIL import Image

from common.color import linear_to_srgb
from common.report import write_report, write_json_result

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "spikes" / "out" / "s5"
DOCS = ROOT / "docs" / "spikes"
VARIANTS = {"plus3ev": 8.0, "plus6ev": 64.0}  # gain trên dải tối tuyến tính 0..0.05
DARK_MAX = 0.05
MAX_LEVEL_DIFF = 1  # color-pipeline.md mục 8


def pipeline(x, dtype, gain):
    """Chuỗi giả lập: phơi sáng, kẹp, đường cong lũy thừa, hạ nhẹ. Mỗi bước ép về `dtype`."""
    x = np.asarray(x).astype(dtype)
    x = (x * dtype(gain)).astype(dtype)
    x = np.clip(x, dtype(0), dtype(1)).astype(dtype)
    x = (x ** dtype(0.6)).astype(dtype)
    x = (x * dtype(0.9)).astype(dtype)
    return x.astype(np.float64)


def to_srgb8(linear):
    return np.round(linear_to_srgb(linear) * 255.0).astype(np.int32)


def analyze(n=4096):
    x = np.linspace(0.0, DARK_MAX, n)
    rows, strips = [], {}
    for name, gain in VARIANTS.items():
        ref = to_srgb8(pipeline(x, np.float32, gain))
        f16 = to_srgb8(pipeline(x, np.float16, gain))
        diff = np.abs(ref - f16)
        rows.append({"variant": name, "gain": gain, "max_level_diff": int(diff.max()),
                     "mean_level_diff": float(diff.mean()),
                     "distinct_levels_f32": int(len(np.unique(ref))),
                     "distinct_levels_f16": int(len(np.unique(f16)))})
        strips[name] = (ref, f16)
    return rows, strips


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    rows, strips = analyze()
    OUT.mkdir(parents=True, exist_ok=True)
    for name, (ref, f16) in strips.items():
        for tag, arr in (("f32", ref), ("f16", f16)):
            Image.fromarray(np.tile(arr.astype(np.uint8), (64, 1))).save(OUT / f"ramp_{tag}_{name}.png")
    ok = all(r["max_level_diff"] <= MAX_LEVEL_DIFF for r in rows)
    table = ["| Biến thể | Gain | Sai khác 8-bit tối đa | Sai khác trung bình | Số mức khác nhau (f32) | Số mức khác nhau (f16) |",
             "|---|---|---|---|---|---|"]
    for r in rows:
        table.append(f"| {r['variant']} | {r['gain']} | {r['max_level_diff']} | {r['mean_level_diff']:.4f} | "
                     f"{r['distinct_levels_f32']} | {r['distinct_levels_f16']} |")
    body = ("## Kết quả\n\n" + "\n".join(table) +
            f"\n\nNgưỡng: sai khác 8-bit tối đa {MAX_LEVEL_DIFF} bậc (color-pipeline.md mục 8). "
            f"Kết luận: **{'ĐẠT' if ok else 'KHÔNG ĐẠT'}**.\n\n"
            "Ảnh dải để mắt kiểm tra bậc nhìn thấy: `spikes/out/s5/ramp_*.png` (mỗi ảnh là một dải 4096 điểm lặp 64 hàng).\n\n"
            "## Giới hạn\n\nMô phỏng float16 bằng numpy trên CPU. Không chứng minh hành vi số học float16 trong shader trên GPU. "
            "Chưa áp dither; so sánh là lượng tử hóa trực tiếp, nên là phép thử khắt khe hơn trường hợp có dither.\n")
    write_report(DOCS / "S-5-results.md", "S-5", "Banding của float16 ở vùng tối", body)
    write_json_result(DOCS / "S-5.json", "S-5", "PASS" if ok else "FAIL", ["docs/spikes/S-5-results.md"],
                      {r["variant"]: r["max_level_diff"] for r in rows})
    print(body)


if __name__ == "__main__":
    main()
