"""GĐ1d17: bảng so sánh trước/sau của `adapt_calibrate --png` (<mã>.<chủ đề>.before|after.png): mỗi mã một tệp, mỗi hàng một chủ đề, trái TRUOC (v3), phải SAU (v4 thích ứng).
py -X utf8 tools/themes/adapt_sheets.py <thư mục png> <thư mục đích>"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

THEMES = ["studio-pro", "dreamy-muse", "neutral-muse", "elegant", "warm-film"]
ROW_H = 300


def main(d, dest):
    d, dest = Path(d), Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    codes = sorted({p.name.split(".")[0] for p in d.glob("*.before.png")})
    for c in codes:
        if not all((d / f"{c}.{t}.{k}.png").exists() for t in THEMES for k in ("before", "after")):
            continue  # ảnh chưa render đủ
        rows = []
        for t in THEMES:
            ims = [Image.open(d / f"{c}.{t}.{k}.png").convert("RGB") for k in ("before", "after")]
            ims = [im.resize((round(im.width * ROW_H / im.height), ROW_H)) for im in ims]
            row = Image.new("RGB", (ims[0].width * 2 + 8, ROW_H), (30, 30, 30))
            row.paste(ims[0], (0, 0))
            row.paste(ims[1], (ims[0].width + 8, 0))
            dr = ImageDraw.Draw(row)
            for x, label in ((4, f"{t} TRUOC"), (ims[0].width + 12, f"{t} SAU")):
                dr.rectangle((x - 2, 2, x + 130, 16), fill=(0, 0, 0))
                dr.text((x, 4), label, fill=(255, 255, 255))
            rows.append(row)
        sheet = Image.new("RGB", (max(r.width for r in rows), sum(r.height for r in rows) + 6 * (len(rows) - 1)), (30, 30, 30))
        y = 0
        for r in rows:
            sheet.paste(r, (0, y))
            y += r.height + 6
        sheet.save(dest / f"{c}_truoc_sau.jpg", quality=88)
        print(c)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
