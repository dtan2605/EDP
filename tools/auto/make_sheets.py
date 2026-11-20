"""Bảng ghép trước và sau cho chủ dự án duyệt (spec GĐ2e mục 3.6 điểm 8). Ghép bản "trước" (`*.baseline.preview.jpg`) và bản xem trước (`*.preview.jpg`) cạnh nhau.
Ảnh có thể chứa người: chỉ chủ dự án xem; công cụ này không hiển thị gì, chỉ ghi tệp.

Dùng: py -X utf8 tools/auto/make_sheets.py <thư mục ra của edp-auto> <thư mục đích> [--only stem1,stem2]
Mỗi ảnh có đủ hai bản: ghi `<thư mục đích>/sheet_<stem>.jpg` (trái: trước, phải: sau; nhãn "before" và "after"). In số tệp đã ghi."""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw


def main(d, dest, only):
    d, dest = Path(d), Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    n = 0
    for rp in sorted(d.glob("*.report.json")):
        r = json.loads(rp.read_text(encoding="utf-8"))
        stem = rp.name[: -len(".report.json")]
        if only and stem.rsplit(".", 1)[0] not in only:
            continue
        pv, bp = r.get("preview"), r.get("baseline_preview")
        if r.get("status") != "ok" or not pv or not bp:
            continue
        a, b = Image.open(d / bp["file"]).convert("RGB"), Image.open(d / pv["file"]).convert("RGB")
        sheet = Image.new("RGB", (a.width + b.width + 12, max(a.height, b.height)), (30, 30, 30))
        sheet.paste(a, (0, 0))
        sheet.paste(b, (a.width + 12, 0))
        dr = ImageDraw.Draw(sheet)
        for x, label in ((8, "before"), (a.width + 20, "after")):
            dr.rectangle((x - 4, 4, x + 56, 20), fill=(0, 0, 0))
            dr.text((x, 6), label, fill=(255, 255, 255))
        sheet.save(dest / f"sheet_{stem}.jpg", quality=88)
        n += 1
    print(f"đã ghi {n} bảng ghép vào {dest}")


if __name__ == "__main__":
    a = sys.argv[1:]
    if len(a) < 2:
        print(__doc__)
        sys.exit(64)
    only = None
    if "--only" in a:
        i = a.index("--only")
        only = set(a[i + 1].split(","))
        del a[i : i + 2]
    main(a[0], a[1], only)
