"""Dung danh sach 10 RAW cho tools/api/e2e_ingest.py: 5 anh goc (cot `file` cua manifest.csv) va x01..x05 (cot `code` va `relative_path`
cua target/review/g2d/ext/mapping.csv). Ghi duong dan vao tep; KHONG in ten hay duong dan tep RAW (CLAUDE.md quy tac 9).
Dung: py -X utf8 tools/api/e2e_files.py <tep ra> [thu muc mau] [mapping.csv]
Mac dinh: thu muc mau = bien EDP_RAW_SAMPLES hoac <goc du an>/spikes/samples; mapping = <goc du an>/target/review/g2d/ext/mapping.csv."""
import csv
import os
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
out = Path(sys.argv[1])
samples = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(os.environ.get("EDP_RAW_SAMPLES", root / "spikes" / "samples"))
mapping = Path(sys.argv[3]) if len(sys.argv) > 3 else Path(os.environ.get("EDP_E2E_MAPPING", root / "target" / "review" / "g2d" / "ext" / "mapping.csv"))
paths = []
with open(samples / "manifest.csv", encoding="utf-8", newline="") as f:
    for r in csv.DictReader(f):
        p = samples / r["file"]
        if p.is_file():
            paths.append(p)
with open(mapping, encoding="utf-8", newline="") as f:
    rows = {r["code"]: r["relative_path"] for r in csv.DictReader(f)}
for code in ["x01", "x02", "x03", "x04", "x05"]:
    p = samples / rows[code]
    assert p.is_file(), code
    paths.append(p)
assert len(paths) == 10, f"can 10 tep, co {len(paths)}"
out.write_text("\n".join(str(p) for p in paths), encoding="utf-8")
print(f"da ghi danh sach {len(paths)} tep")
