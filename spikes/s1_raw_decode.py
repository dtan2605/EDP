import csv
import json
import statistics
import sys
import time
from pathlib import Path

import numpy as np
import rawpy
from PIL import Image

from common.color import linear_to_srgb, REC2020_TO_SRGB
from common.report import write_report, write_json_result

ROOT = Path(__file__).resolve().parents[1]
SAMPLES = ROOT / "spikes" / "samples"
OUT = ROOT / "spikes" / "out" / "s1"
DOCS = ROOT / "docs" / "spikes"
REQUIRED_BRANDS = ["Canon", "Nikon", "Sony"]  # DEC-007


def load_manifest(path):
    rows = []
    with open(path, encoding="utf-8-sig", newline="") as f:
        for r in csv.DictReader(f):
            if not (r["file"] or "").strip():
                continue
            rows.append({"file": r["file"].strip(), "brand": r["brand"].strip(),
                         "model": r["model"].strip(), "notes": (r.get("notes") or "").strip()})
    return rows


def classify(exc):
    name = type(exc).__name__
    if name == "LibRawFileUnsupportedError":
        return "UNSUPPORTED_FORMAT"
    if name in ("LibRawDataError", "LibRawIOError", "LibRawUnsufficientMemoryError"):
        return "DECODE_ERROR"
    return "OTHER:" + name


def safe(fn):
    try:
        return fn()
    except Exception as e:
        return f"n/a ({type(e).__name__})"


def brands_status(rows, required):
    out = {}
    for b in required:
        mine = [r for r in rows if r["brand"] == b]
        real = [r for r in mine if r["status"] != "FILE_MISSING"]  # tệp thiếu là lỗi manifest, không phải lỗi decode
        out[b] = "no_sample" if not real else ("ok" if any(r["status"] == "ok" for r in real) else "fail")
    return out


def json_rows(rows):
    keys = ("brand", "model", "file", "status", "seconds", "megapixels", "error")
    return [{k: r[k] for k in keys if k in r} for r in rows]


def decode(path):
    t0 = time.perf_counter()
    with rawpy.imread(str(path)) as raw:
        rgb = raw.postprocess(use_camera_wb=True, no_auto_bright=True, output_bps=16,
                              output_color=rawpy.ColorSpace.Rec2020, gamma=(1, 1),
                              demosaic_algorithm=rawpy.DemosaicAlgorithm.AHD)
        info = {
            "color_desc": safe(lambda: raw.color_desc.decode("ascii", "replace")),
            "raw_type": safe(lambda: str(raw.raw_type)),
            "sizes": safe(lambda: {k: int(getattr(raw.sizes, k)) for k in ("raw_width", "raw_height", "width", "height", "flip")}),
            "white_level": safe(lambda: int(raw.white_level)),
            "black_level_per_channel": safe(lambda: [int(v) for v in raw.black_level_per_channel]),
            "camera_whitebalance": safe(lambda: [float(v) for v in raw.camera_whitebalance]),
            "rgb_xyz_matrix_is_all_zero": safe(lambda: bool(np.allclose(raw.rgb_xyz_matrix, 0))),
        }
    seconds = time.perf_counter() - t0
    h, w, _ = rgb.shape
    clipped = float((rgb == 65535).any(axis=2).mean())
    return {"rgb": rgb, "seconds": seconds, "megapixels": h * w / 1e6, "clipped_fraction": clipped, "info": info}


def preview(rgb16, dest):
    lin = rgb16.astype(np.float32) / 65535.0
    srgb_lin = np.clip(lin @ REC2020_TO_SRGB.T.astype(np.float32), 0, 1)
    img8 = np.round(linear_to_srgb(srgb_lin) * 255).astype(np.uint8)
    im = Image.fromarray(img8)
    im.thumbnail((1600, 1600))
    dest.parent.mkdir(parents=True, exist_ok=True)
    im.save(dest)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    manifest = SAMPLES / "manifest.csv"
    if not manifest.exists():
        write_json_result(DOCS / "S-1.json", "S-1", "BLOCKED", [],
                          {"reason": "thiếu spikes/samples/manifest.csv; cần file RAW thật của chủ dự án (ASM-011)"})
        print("BLOCKED: thiếu spikes/samples/manifest.csv")
        return 0
    rows = []
    for m in load_manifest(manifest):
        path = SAMPLES / m["file"]
        row = dict(m, status="", seconds=None, megapixels=None, preview="", info={})
        if not path.exists():
            row["status"] = "FILE_MISSING"
        else:
            try:
                d = decode(path)
                row.update(status="ok", seconds=round(d["seconds"], 3), megapixels=round(d["megapixels"], 2),
                           clipped_fraction=round(d["clipped_fraction"], 5), info=d["info"])
                dest = OUT / (Path(m["file"]).stem + ".png")
                preview(d["rgb"], dest)
                row["preview"] = str(dest.relative_to(ROOT))
            except Exception as e:
                row["status"] = classify(e)
                row["error"] = str(e)[:300]
        rows.append(row)
    st = brands_status(rows, REQUIRED_BRANDS)
    all_brands_ok = all(v == "ok" for v in st.values())
    ok_rows = [r for r in rows if r["status"] == "ok"]
    per_mp = [r["seconds"] / r["megapixels"] for r in ok_rows]
    lines = ["| Hãng | Model | Tệp | Trạng thái | Giây | MP | Pixel bão hòa | Xem trước | Kiểm tra mắt | Lỗi |", "|---|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        lines.append(f"| {r['brand']} | {r['model']} | {r['file']} | {r['status']} | {r['seconds']} | {r['megapixels']} | "
                     f"{r.get('clipped_fraction','')} | {r['preview']} | (chủ dự án điền) | {(r.get('error') or '').replace('|', '/').replace(chr(10), ' ')} |")
    missing = [r["file"] for r in rows if r["status"] == "FILE_MISSING"]
    missing_md = ("\n\n## Tệp trong manifest không tìm thấy\n\n" + "\n".join(f"- {f}" for f in missing)) if missing else ""
    body = ("## Kết quả từng tệp (rawpy, LibRaw, demosaic AHD, cân bằng trắng của máy, Rec.2020 tuyến tính 16-bit)\n\n" + "\n".join(lines) + missing_md +
            f"\n\n## Theo hãng cần thiết\n\n" + "\n".join(f"- {b}: {v}" for b, v in st.items()) +
            (f"\n\n## Thời gian đọc\n\nTrung vị {statistics.median(per_mp):.3f} giây mỗi megapixel trên {len(per_mp)} tệp (máy hiện có, 1 lần đọc mỗi tệp; số này là một dữ liệu đầu vào cho Q-009, chưa phải chỉ tiêu).\n" if per_mp else "") +
            "\n## Còn lại\n\nTiêu chí cần cả kiểm tra mắt: chủ dự án xem ảnh trong `spikes/out/s1/` và xác nhận màu, hướng, không viền hay vệt. "
            "Đến khi xác nhận, kết quả là `PENDING_OWNER`. Đọc được không đồng nghĩa màu đúng: hiệu chuẩn màu là việc của GĐ4.\n")
    write_report(DOCS / "S-1-results.md", "S-1", "LibRaw đọc RAW từng hãng", body)
    verdict = "FAIL" if any(v == "fail" for v in st.values()) else ("BLOCKED" if any(v == "no_sample" for v in st.values()) else "PENDING_OWNER")
    write_json_result(DOCS / "S-1.json", "S-1", verdict, ["docs/spikes/S-1-results.md"],
                      {"brands": st, "files": json_rows(rows)})
    print(body)
    return 0


if __name__ == "__main__":
    sys.exit(main())
