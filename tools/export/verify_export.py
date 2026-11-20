"""Kiểm chứng độc lập các tệp do `edp-export` sinh ra (spec GĐ1d mục 3.8 điểm 2). Không dùng mã Rust để đọc lại.
Dùng: py -3 -X utf8 tools/export/verify_export.py <thư mục do `cargo run --release -p edp-export --example export_files` ghi>
Với `--long-edge N` ở bước sinh tệp, kiểm thêm phép thu nhỏ. Công cụ độc lập: tifffile (TIFF không nén và Deflate, thẻ ICC), OpenCV (libtiff, libpng riêng: LZW, BigTIFF, PNG 16-bit), Pillow (ICC, EXIF, JPEG, WebP),
scikit-image (ΔE2000). Pillow đọc TIFF 16-bit RGB về 8-bit nên KHÔNG dùng để so từng bit.
Thoát 0 nếu mọi kiểm tra bắt buộc đạt; JPEG và WebP chỉ ghi ΔE2000 và PSNR (ghi nhận, không có ngưỡng)."""
import io
import json
import sys
from pathlib import Path

import cv2
import numpy as np
import tifffile
from PIL import Image, ImageCms
from skimage.color import deltaE_ciede2000, rgb2lab

FAILS = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


def load_source(d):
    meta = json.loads((d / "source.json").read_text(encoding="utf-8"))
    a = np.fromfile(d / "source.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3)
    return a


def expected16(src):
    """round(clamp(x) * 65535) với phép nhân f32 như Rust, làm tròn nửa lên (x >= 0)."""
    p = np.clip(src, 0.0, 1.0).astype(np.float32) * np.float32(65535.0)
    return np.floor(p.astype(np.float64) + 0.5).astype(np.uint16)


def cv_read(path):
    img = cv2.imread(str(path), cv2.IMREAD_UNCHANGED | cv2.IMREAD_ANYDEPTH)
    assert img is not None, f"OpenCV không đọc được {path}"
    return img[..., ::-1]  # BGR sang RGB


def icc_of(path):
    p = Path(path)
    if p.suffix == ".tif":
        with tifffile.TiffFile(p) as tf:
            return bytes(tf.pages[0].tags[34675].value)
    return Image.open(p).info.get("icc_profile")


def exif_of(path):
    e = Image.open(path).getexif()
    return e, e.get_ifd(0x8769), e.get_ifd(0x8825)


def f(v):
    return float(v)


def main(d):
    d = Path(d)
    src = load_source(d)
    h, w, _ = src.shape
    meta = json.loads((d / "meta.json").read_text(encoding="utf-8"))
    exp16 = expected16(src)
    print(f"nguồn {w}x{h}")

    # 1. TIFF 16-bit và PNG-16: giống từng bit
    for name in ("tiff_none", "tiff_deflate", "tiff_nogps"):
        got = tifffile.imread(d / f"{name}.tif")
        check(f"{name}: 16-bit giống từng bit (tifffile)", got.dtype == np.uint16 and np.array_equal(got, exp16))
    for name in ("tiff_none", "tiff_lzw", "tiff_deflate", "tiff_big"):
        got = cv_read(d / f"{name}.tif")
        check(f"{name}: 16-bit giống từng bit (OpenCV/libtiff)", got.dtype == np.uint16 and np.array_equal(got, exp16))
    got = cv_read(d / "png16.png")
    check("png16: 16-bit giống từng bit (OpenCV/libpng)", got.dtype == np.uint16 and np.array_equal(got, exp16))
    with tifffile.TiffFile(d / "tiff_big.tif") as tf:
        check("tiff_big: là BigTIFF", tf.is_bigtiff)
    with tifffile.TiffFile(d / "tiff_none.tif") as tf:
        check("tiff_none: không phải BigTIFF", not tf.is_bigtiff)

    # 2. PNG-8: lệch tuyệt đối dưới 1,5 mức so với x*255 (dither TPDF cộng làm tròn); đúng 0 và 255 ở giá trị 0 và 1
    got8 = cv_read(d / "png8.png").astype(np.float64)
    ref8 = np.clip(src, 0.0, 1.0).astype(np.float64) * 255.0
    dev = np.abs(got8 - ref8).max()
    check("png8: lệch tối đa dưới 1,5 mức", dev < 1.5, f"{dev:.3f}")
    check("png8: giá trị 0 và 1 giữ nguyên 0 và 255", np.all(got8[src <= 0.0] == 0) and np.all(got8[src >= 1.0] == 255))

    # 3. ICC
    icc_all = {n: icc_of(d / n) for n in ("tiff_none.tif", "png8.png", "jpeg444.jpg", "webp.webp")}
    ref_icc = icc_all["tiff_none.tif"]
    check("ICC: bốn định dạng nhúng cùng một profile", all(v == ref_icc for v in icc_all.values()), str({k: (len(v) if v else None) for k, v in icc_all.items()}))
    prof = ImageCms.ImageCmsProfile(io.BytesIO(ref_icc))
    desc = ImageCms.getProfileDescription(prof).strip()
    check("ICC: mô tả là sRGB", "sRGB" in desc, desc)
    ramp = np.zeros((1, 4096, 3), dtype=np.uint8)
    for i in range(4096):
        ramp[0, i] = [(i * 7) % 256, (i * 13) % 256, (i * 29) % 256]
    t = ImageCms.buildTransform(prof, ImageCms.createProfile("sRGB"), "RGB", "RGB", renderingIntent=ImageCms.Intent.RELATIVE_COLORIMETRIC)
    out = np.asarray(ImageCms.applyTransform(Image.fromarray(ramp), t)).astype(int)
    md = int(np.abs(out - ramp.astype(int)).max())
    check("ICC: biến đổi sang sRGB của Pillow lệch tối đa 1 mức", md <= 1, str(md))

    # 4. EXIF và GPS
    banned = {0xA431, 0xA430, 0xA434, 0xA435, 0x927C, 0x013B}
    for name in ("tiff_none.tif", "tiff_nogps.tif", "png8.png", "png16.png", "jpeg444.jpg", "jpeg420.jpg", "webp.webp"):
        e0, ex, gps = exif_of(d / name)
        ok = e0.get(271) == meta["make"] and e0.get(272) == meta["model"] and e0.get(274) == 1
        check(f"{name}: Make, Model, Orientation=1", ok, f"{e0.get(271)!r} {e0.get(272)!r} {e0.get(274)!r}")
        ok = (
            abs(f(ex.get(33434, 0)) - meta["shutter_s"]) < 1e-9
            and abs(f(ex.get(33437, 0)) - meta["aperture"]) < 1e-6
            and ex.get(34855) == meta["iso"]
            and abs(f(ex.get(37386, 0)) - meta["focal_length_mm"]) < 1e-6
            and ex.get(40961) == 1
            and ex.get(36867) == "2020:09:13 04:21:14"
        )
        check(f"{name}: thẻ Exif (phơi sáng, khẩu độ, ISO, tiêu cự, ColorSpace, ngày giờ)", ok, str({k: ex.get(k) for k in (33434, 33437, 34855, 37386, 40961, 36867)}))
        check(f"{name}: không có số seri, chủ sở hữu, ống kính, MakerNote, Artist", not (banned & (set(e0.keys()) | set(ex.keys()))))
        if name in ("tiff_none.tif",):
            g = meta["gps"]
            ok = (
                gps.get(1) == g["latitude_ref"]
                and gps.get(3) == g["longitude_ref"]
                and all(abs(f(a) - b) < 1e-3 for a, b in zip(gps.get(2, ()), g["latitude"]))
                and all(abs(f(a) - b) < 1e-3 for a, b in zip(gps.get(4, ()), g["longitude"]))
                and abs(f(gps.get(6, 0)) - g["altitude"]) < 0.01
            )
            check(f"{name}: có GPS đúng giá trị (BR-003, FR-030)", ok, str(gps))
        else:
            check(f"{name}: không có GPS", len(gps) == 0, str(gps))

    # 5. Đọc lại JPEG và WebP: kích thước và ghi nhận ΔE2000, PSNR
    ref_lab = rgb2lab(np.clip(src, 0.0, 1.0).astype(np.float64))
    for name in ("jpeg444.jpg", "jpeg420.jpg", "webp.webp"):
        im = Image.open(d / name)
        check(f"{name}: kích thước {w}x{h}", im.size == (w, h), str(im.size))
        a = np.asarray(im.convert("RGB")).astype(np.float64)
        de = deltaE_ciede2000(ref_lab, rgb2lab(a / 255.0))
        mse = float(np.mean((a - ref8) ** 2))
        psnr = 10 * np.log10(255.0 * 255.0 / mse) if mse > 0 else float("inf")
        print(f"INFO {name}: ΔE2000 trung bình {de.mean():.3f}, p99 {np.percentile(de, 99):.3f}, tối đa {de.max():.3f}; PSNR {psnr:.2f} dB (ghi nhận)")

    # 6. Thu nhỏ (nếu có resized.f32): so với Image.resize(LANCZOS) của Pillow (cùng định nghĩa Lanczos3, hỗ trợ tăng theo hệ số thu nhỏ) ở phần giữa ảnh
    if (d / "resized.f32").exists():
        rm = json.loads((d / "resized.json").read_text(encoding="utf-8"))
        dw, dh = rm["width"], rm["height"]
        ours = np.fromfile(d / "resized.f32", dtype="<f4").reshape(dh, dw, 3)
        ref = np.stack([np.asarray(Image.fromarray(src[..., c].astype(np.float32), mode="F").resize((dw, dh), Image.LANCZOS)) for c in range(3)], axis=-1)
        m = 4  # bỏ dải biên: Pillow co hẹp cửa sổ ở biên còn chúng tôi lặp pixel biên
        a, b = ours[m:-m, m:-m], ref[m:-m, m:-m]
        ok_region = np.minimum(a, b) >= 0  # Pillow không kẹp thùy âm
        diff = np.abs(a - b)[ok_region].max()
        check(f"thu nhỏ {w}x{h} sang {dw}x{dh}: khớp Pillow LANCZOS ở phần giữa", dw >= 2 * m and diff < 2e-5, f"lệch tối đa {diff:.2e}")
        check("thu nhỏ: kết quả không âm", float(ours.min()) >= 0.0)

    print("-" * 40)
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
