"""Bảng ghép so sánh phơi sáng cũ và mới (spec GĐ2f mục 3.3). Ghép các ảnh do `exposure_compare` sinh: mỗi ảnh một tệp `<tên>_so_sanh.jpg`, mỗi hàng một chủ đề,
hai ô: trái là CŨ (GĐ2a và luật cũ), phải là MỚI (mặc định GĐ2f và luật tông). Ảnh có thể chứa người: công cụ này không hiển thị gì, chỉ ghi tệp.

Dùng: py -X utf8 tools/themes/compare_sheets.py <thư mục do exposure_compare ghi> <thư mục đích> <tên1,tên2,...>"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

THEMES = ["studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"]
ROW_H = 420


def main(d, dest, names):
    d, dest = Path(d), Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    for n in names:
        rows = []
        for t in THEMES:
            a, b = (Image.open(d / f"{n}_{t}_{k}.jpg").convert("RGB") for k in ("cu", "moi"))
            a, b = (im.resize((round(im.width * ROW_H / im.height), ROW_H)) for im in (a, b))
            row = Image.new("RGB", (a.width + b.width + 8, ROW_H), (30, 30, 30))
            row.paste(a, (0, 0))
            row.paste(b, (a.width + 8, 0))
            dr = ImageDraw.Draw(row)
            for x, label in ((4, f"{t} CU"), (a.width + 12, f"{t} MOI")):
                dr.rectangle((x - 2, 2, x + 150, 16), fill=(0, 0, 0))
                dr.text((x, 4), label, fill=(255, 255, 255))
            rows.append(row)
        sheet = Image.new("RGB", (max(r.width for r in rows), sum(r.height for r in rows) + 6 * (len(rows) - 1)), (30, 30, 30))
        y = 0
        for r in rows:
            sheet.paste(r, (0, y))
            y += r.height + 6
        sheet.save(dest / f"{n}_so_sanh.jpg", quality=86)
    print(f"đã ghi {len(names)} bảng ghép vào {dest}")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    main(sys.argv[1], sys.argv[2], sys.argv[3].split(","))
