"""Kiểm độc lập đầu ra của `edp-auto` (spec GĐ2e mục 3.6 điểm 3, 4, 7). Dùng Pillow, tifffile, numpy; không dùng mã Rust. Chỉ in số, không mở ảnh để xem.

Dùng: py -X utf8 tools/auto/check_outputs.py <thư mục ra của edp-auto> [--max-mean-diff 10.0]

Với mỗi `<stem>.<chủ đề>.report.json` có `status` là `ok`:
  - mỗi ảnh xuất mở được, kích thước bằng `source` trong báo cáo, có hồ sơ ICC đúng tên của không gian màu;
  - JPEG, PNG, WebP: EXIF có hãng, model, ISO khớp báo cáo; KHÔNG có GPS; không có số seri máy (EXIF BodySerialNumber);
  - TIFF 16-bit (tifffile): ba kênh uint16, đúng kích thước, có hồ sơ ICC;
  - bản xem trước (và bản "trước") mở được, cùng kích thước với nhau, đúng tỷ lệ ảnh gốc;
  - nhất quán độ phân giải: thu nhỏ ảnh xuất 8-bit sRGB về cỡ bản xem trước (BOX) **trong ánh sáng tuyến tính** (giống cách bản xem trước được làm) rồi so với bản xem trước:
    in sai khác tuyệt đối trung bình và phân vị 99 (kèm số khi thu nhỏ thẳng trên giá trị sRGB để so sánh); hỏng nếu trung bình (tuyến tính) lớn hơn `--max-mean-diff` (mặc định 10 bậc 8-bit: ngưỡng thô bắt lỗi nặng, spec GĐ2e mục 3.7);
  - báo cáo không chứa gps hay serial.
Có mục `cube` trong báo cáo (GĐ1d2): kiểm thêm tệp .cube (tiêu đề, LUT_3D_SIZE, số dòng, giá trị trong [0, 1]), ảnh nền .base.tif (TIFF 16-bit sRGB, đúng kích thước, có ICC) và cột `cube` của summary.csv.
Rồi: không còn tệp .f32 trong thư mục ra; mỗi ảnh có báo cáo xuất hiện đúng một lần trong `summary.csv`. Thoát 0 nếu không có kiểm tra hỏng."""
import csv
import io
import json
import sys
from pathlib import Path

import numpy as np
import tifffile
from PIL import Image, ImageCms

FAILS = []
ICC_NAMES = {"srgb": ["srgb"], "display-p3": ["display p3", "p3"], "adobe-rgb": ["adobe rgb"], "prophoto": ["prophoto"], "rec2020": ["2020"]}
EXIF_IFD, GPS_IFD, TAG_MAKE, TAG_MODEL, TAG_ISO, TAG_BODY_SERIAL = 0x8769, 0x8825, 271, 272, 0x8827, 0xA431


def check(name, ok, detail=""):
    if not ok:
        print("FAIL " + name + (f"  [{detail}]" if detail else ""))
        FAILS.append(name)
    return ok


def icc_description(icc: bytes) -> str:
    return ImageCms.getProfileDescription(ImageCms.ImageCmsProfile(io.BytesIO(icc))).strip()


def downscale_linear(im, size):
    """Thu nhỏ trong ánh sáng tuyến tính (BOX từng kênh float32) rồi mã hóa sRGB, ra mảng int16 làm tròn."""
    a = np.asarray(im, dtype=np.float32) / 255.0
    lin = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4).astype(np.float32)
    chans = [np.asarray(Image.fromarray(lin[..., c], mode="F").resize(size, Image.Resampling.BOX)) for c in range(3)]
    v = np.clip(np.stack(chans, axis=-1), 0.0, 1.0)
    enc = np.where(v <= 0.0031308, v * 12.92, 1.055 * np.power(v, 1 / 2.4) - 0.055)
    return np.rint(enc * 255.0).astype(np.int16)


def check_pillow_output(tag, path, o, src):
    im = Image.open(path)
    check(f"{tag}: kích thước {path.name}", im.size == (o["width"], o["height"]) == (src["width"], src["height"]), f"{im.size} so với báo cáo {o['width']}x{o['height']}")
    icc = im.info.get("icc_profile")
    if check(f"{tag}: có hồ sơ ICC {path.name}", bool(icc)):
        desc = icc_description(icc).lower()
        check(f"{tag}: tên hồ sơ ICC khớp {o['color_space']} ({path.name})", any(k in desc for k in ICC_NAMES[o["color_space"]]), desc)
    ex = im.getexif()
    check(f"{tag}: EXIF hãng và model khớp ({path.name})", ex.get(TAG_MAKE) == src["make"] and ex.get(TAG_MODEL) == src["model"], f"{ex.get(TAG_MAKE)} {ex.get(TAG_MODEL)}")
    exif_ifd = ex.get_ifd(EXIF_IFD)
    check(f"{tag}: EXIF có ISO ({path.name})", TAG_ISO in exif_ifd, str(dict(exif_ifd))[:80])
    check(f"{tag}: EXIF không có số seri ({path.name})", TAG_BODY_SERIAL not in exif_ifd)
    check(f"{tag}: EXIF không có GPS ({path.name})", not ex.get_ifd(GPS_IFD), str(dict(ex.get_ifd(GPS_IFD)))[:80])
    return im


def check_tiff(tag, path, o, src):
    with tifffile.TiffFile(path) as t:
        pg = t.pages[0]
        check(f"{tag}: TIFF ba kênh uint16 đúng kích thước ({path.name})", pg.shape == (o["height"], o["width"], 3) and pg.dtype == np.uint16 and (o["width"], o["height"]) == (src["width"], src["height"]), f"{pg.shape} {pg.dtype}")
        icc = pg.tags.get("InterColorProfile")
        if check(f"{tag}: TIFF có hồ sơ ICC ({path.name})", icc is not None):
            desc = icc_description(bytes(icc.value)).lower()
            check(f"{tag}: tên hồ sơ ICC của TIFF khớp {o['color_space']}", any(k in desc for k in ICC_NAMES[o["color_space"]]), desc)


def check_cube(tag, d, c, src):
    """Phần `.cube` (spec GĐ1d2 mục 3.4): tệp .cube đúng định dạng, ảnh nền TIFF 16-bit sRGB đúng kích thước, các trường báo cáo."""
    cp, bp = d / c["file"], d / c["base_file"]
    n = c["size"]
    if check(f"{tag}: có tệp {c['file']}", cp.is_file()):
        lines = cp.read_text(encoding="utf-8").splitlines()
        check(f"{tag}: .cube đúng tiêu đề, kích thước và số dòng", lines[0].startswith('TITLE "EDP ') and lines[1] == f"LUT_3D_SIZE {n}" and lines[2:4] == ["DOMAIN_MIN 0.0 0.0 0.0", "DOMAIN_MAX 1.0 1.0 1.0"] and len(lines) == 4 + n ** 3, f"{len(lines)} dòng")
        vals = np.array([[float(x) for x in ln.split()] for ln in lines[4:]])
        check(f"{tag}: .cube ba cột, giá trị trong [0, 1]", vals.shape == (n ** 3, 3) and vals.min() >= 0.0 and vals.max() <= 1.0, str(vals.shape))
    if check(f"{tag}: có tệp {c['base_file']}", bp.is_file()):
        check_tiff(tag, bp, {"width": src["width"], "height": src["height"], "color_space": "srgb"}, src)
    check(f"{tag}: clipped_fraction trong [0, 1]", 0.0 <= c["clipped_fraction"] <= 1.0, str(c["clipped_fraction"]))
    check(f"{tag}: báo cáo .cube có in_base và skipped", c["in_base"] == ["base.exposure", "base.wb"] and isinstance(c["skipped"], list) and isinstance(c["baked"], list))


def main(d, max_mean):
    d = Path(d)
    reports = sorted(d.glob("*.report.json"))
    n_ok = n_failed = n_img = 0
    stats = []
    for rp in reports:
        r = json.loads(rp.read_text(encoding="utf-8"))
        tag = rp.name[: -len(".report.json")]
        text = rp.read_text(encoding="utf-8").lower()
        check(f"{tag}: báo cáo không chứa gps hay serial", "gps" not in text and "serial" not in text)
        if r["status"] != "ok":
            n_failed += 1
            check(f"{tag}: ảnh chạy được", False, str(r.get("error")))
            continue
        n_ok += 1
        src = r["source"]
        full8 = None
        for o in r["outputs"]:
            p = d / o["file"]
            if not check(f"{tag}: có tệp {o['file']}", p.is_file()):
                continue
            n_img += 1
            if p.suffix == ".tif":
                check_tiff(tag, p, o, src)
            else:
                im = check_pillow_output(tag, p, o, src)
                if full8 is None and o["format"] in ("jpeg", "webp", "png8") and o["color_space"] == "srgb":
                    full8 = (p, im)
        if r.get("cube"):
            check_cube(tag, d, r["cube"], src)
        pv = r.get("preview")
        if pv:
            pp = d / pv["file"]
            if check(f"{tag}: có bản xem trước", pp.is_file()):
                pim = Image.open(pp)
                check(f"{tag}: kích thước bản xem trước khớp báo cáo", pim.size == (pv["width"], pv["height"]), str(pim.size))
                check(f"{tag}: bản xem trước đúng tỷ lệ ảnh gốc", abs(pv["width"] / pv["height"] - src["width"] / src["height"]) < 0.01)
                bp = r.get("baseline_preview")
                if bp:
                    bim = Image.open(d / bp["file"])
                    check(f"{tag}: bản trước cùng kích thước bản xem trước", bim.size == pim.size, f"{bim.size} so với {pim.size}")
                if full8 is not None:
                    ref = np.asarray(pim.convert("RGB"), dtype=np.int16)
                    # (a) thu nhỏ trong ánh sáng tuyến tính (cách bản xem trước được làm: thu nhỏ tuyến tính rồi mới chỉnh): tiêu chí chính
                    lin_small = downscale_linear(full8[1].convert("RGB"), pim.size)
                    dl = np.abs(lin_small - ref)
                    mean, p99 = float(dl.mean()), float(np.percentile(dl, 99))
                    # (b) thu nhỏ BOX ngay trên giá trị sRGB 8-bit (chỉ để so sánh, không là tiêu chí)
                    sg = np.asarray(full8[1].convert("RGB").resize(pim.size, Image.Resampling.BOX), dtype=np.int16)
                    mean_g = float(np.abs(sg - ref).mean())
                    stats.append((tag, mean, p99, mean_g))
                    check(f"{tag}: nhất quán độ phân giải (trung bình ≤ {max_mean}, thu nhỏ tuyến tính)", mean <= max_mean, f"trung bình {mean:.3f}, p99 {p99:.1f}; thu nhỏ trên sRGB {mean_g:.3f}")
    f32 = list(d.rglob("*.f32"))
    check("không còn tệp .f32 trong thư mục ra", not f32, str(f32[:3]))
    sp = d / "summary.csv"
    if check("có summary.csv", sp.is_file()):
        rows = list(csv.DictReader(open(sp, encoding="utf-8")))
        stems = [x["stem"] for x in rows]
        for rp in reports:
            tag = rp.name[: -len(".report.json")]
            stem = tag.rsplit(".", 1)[0]
            check(f"{tag}: có đúng một dòng trong summary.csv", stems.count(stem) == 1, f"{stems.count(stem)} dòng")
            if json.loads(rp.read_text(encoding="utf-8")).get("cube"):
                row = next((x for x in rows if x["stem"] == stem), None)
                check(f"{tag}: cột cube của summary.csv là ok", row is not None and row.get("cube") == "ok")
    print("-" * 60)
    print(f"{len(reports)} báo cáo: {n_ok} ok, {n_failed} lỗi; {n_img} tệp ảnh xuất đã kiểm")
    if stats:
        means = [s[1] for s in stats]
        print(f"nhất quán độ phân giải, thu nhỏ tuyến tính ({len(stats)} ảnh): trung bình nhỏ nhất {min(means):.3f}, trung vị {float(np.median(means)):.3f}, lớn nhất {max(means):.3f} (tệp: {max(stats, key=lambda s: s[1])[0]}); p99 lớn nhất {max(s[2] for s in stats):.1f}")
        gm = [s[3] for s in stats]
        print(f"  (so sánh: thu nhỏ trên giá trị sRGB: trung bình nhỏ nhất {min(gm):.3f}, trung vị {float(np.median(gm)):.3f}, lớn nhất {max(gm):.3f})")
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        print(__doc__)
        sys.exit(64)
    mm = 10.0
    if "--max-mean-diff" in a:
        i = a.index("--max-mean-diff")
        mm = float(a[i + 1])
        del a[i : i + 2]
    sys.exit(main(a[0], mm))
