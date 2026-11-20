"""Chạy `skin_review` trên bộ ảnh RAW mở rộng (spec GĐ2d mục 3.9). Chỉ in số; không mở ảnh.

Tập ảnh: mọi tệp RAW (.arw .cr2 .cr3 .nef .dng) dưới `<thư mục samples>` mà KHÔNG có trong `manifest.csv` (cột `file`, đường dẫn tương đối kiểu `a/b.cr3`),
trừ thư mục `masks_eval`; sắp theo đường dẫn tương đối, đặt mã `x01`, `x02`, ... Tài liệu của dự án chỉ dùng mã; bảng ánh xạ `mapping.csv` nằm trong thư mục ra (cục bộ).

Với từng ảnh, LẦN LƯỢT: `edp-raw-cli decode` (mặc định Rebuild(7)) ra `.f32` tạm -> đổi tên thành `<mã>.f32` và `<mã>.json` -> `skin_review` cho đúng ảnh đó -> xóa `.f32`
(một ảnh 60 MP ở f32 chiếm khoảng 0,7 GB). Có `<thư mục ra>/<mã>/report.json` sẵn thì dùng lại (chạy tiếp sau khi bị ngắt).
Ghi `<thư mục ra>/summary.csv` (mã, định dạng, hãng, model, kích thước, skin_fraction, trạng thái protect-skin, EV, giây giải mã, giây suy luận, trạng thái) và in thống kê.

Dùng: py -X utf8 tools/mask/skin_extended.py <thư mục samples> <edp-raw-cli.exe> <skin_review.exe> <model .onnx> <thư mục ra> [--theme neutral-muse] [--long-edge 1280]
Cần `E:\\msys64\\mingw64\\bin` trong PATH (`. E:\\tools\\edp-env.ps1`) để `edp-raw-cli` nạp LibRaw."""
import csv
import json
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

EXTS = {".arw", ".cr2", ".cr3", ".nef", ".dng"}
FIELDS = ["code", "format", "make", "model", "width", "height", "skin_fraction", "protect_skin", "exposure_ev", "decode_seconds", "review_seconds", "status"]


def run(cmd, timeout):
    t = time.time()
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=timeout)
    return r, time.time() - t


def main():
    args = sys.argv[1:]
    if len(args) < 5:
        print(__doc__)
        sys.exit(64)
    samples, cli, review, model, out = Path(args[0]), args[1], args[2], args[3], Path(args[4])
    extra = args[5:]
    listed = {row["file"].replace("\\", "/") for row in csv.DictReader(open(samples / "manifest.csv", encoding="utf-8"))}
    files = sorted(p for p in samples.rglob("*") if p.is_file() and p.suffix.lower() in EXTS and "masks_eval" not in p.parts and p.relative_to(samples).as_posix() not in listed)
    out.mkdir(parents=True, exist_ok=True)
    tmp = out / "tmp"
    with open(out / "mapping.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["code", "relative_path", "format", "size_bytes"])
        for i, p in enumerate(files, 1):
            w.writerow([f"x{i:02d}", p.relative_to(samples).as_posix(), p.suffix.lower().lstrip("."), p.stat().st_size])
    print(f"{len(files)} ảnh RAW không có trong manifest.csv")
    rows = []
    for i, p in enumerate(files, 1):
        code = f"x{i:02d}"
        row = {k: "" for k in FIELDS}
        row.update(code=code, format=p.suffix.lower().lstrip("."))
        dst = out / code
        rep = dst / "report.json"
        try:
            if not rep.exists():
                shutil.rmtree(tmp, ignore_errors=True)
                tmp.mkdir(parents=True)
                r, row["decode_seconds"] = run([cli, "decode", str(p), "--out", str(tmp)], 900)
                if r.returncode != 0:
                    row["status"] = "decode_error: " + (r.stderr.strip().splitlines() or ["?"])[-1][:200]
                    rows.append(row)
                    print(code, row["status"])
                    continue
                for ext in (".f32", ".json"):
                    (tmp / (p.stem + ext)).rename(tmp / (code + ext))
                meta = json.loads((tmp / f"{code}.json").read_text(encoding="utf-8"))
                dst.mkdir(parents=True, exist_ok=True)
                shutil.copy(tmp / f"{code}.json", dst / "decode_meta.json")
                r, row["review_seconds"] = run([review, str(dst), str(tmp), model, "--names", code] + extra, 900)
                shutil.rmtree(tmp, ignore_errors=True)
                if r.returncode != 0 or not rep.exists():
                    row["status"] = "review_error: " + (r.stderr.strip().splitlines() or ["?"])[-1][:200]
                    rows.append(row)
                    print(code, row["status"])
                    continue
            meta = json.loads((dst / "decode_meta.json").read_text(encoding="utf-8"))
            entry = json.loads(rep.read_text(encoding="utf-8"))[code]
            ps = entry.get("protect_skin")
            row.update(make=meta.get("make", ""), model=meta.get("model", ""), width=entry["width"], height=entry["height"], skin_fraction=entry["skin_fraction"],
                       protect_skin=json.dumps(ps, ensure_ascii=False) if isinstance(ps, dict) else (ps or ""), exposure_ev=entry["exposure_ev"], status="ok")
        except subprocess.TimeoutExpired:
            row["status"] = "timeout"
        rows.append(row)
        s = row["skin_fraction"]
        print(code, row["format"], row["model"], f"{row['width']}x{row['height']}", "skin_fraction", f"{s:.4f}" if s != "" else "?", row["protect_skin"], row["status"],
              "giải mã %s s, suy luận %s s" % (f"{row['decode_seconds']:.1f}" if row["decode_seconds"] != "" else "-", f"{row['review_seconds']:.1f}" if row["review_seconds"] != "" else "-"), flush=True)
        with open(out / "summary.csv", "w", encoding="utf-8", newline="") as f:
            w = csv.DictWriter(f, fieldnames=FIELDS)
            w.writeheader()
            w.writerows(rows)
    with open(out / "summary.csv", "w", encoding="utf-8", newline="") as f:
        w = csv.DictWriter(f, fieldnames=FIELDS)
        w.writeheader()
        w.writerows(rows)
    ok = [r for r in rows if r["status"] == "ok"]
    vals = sorted(r["skin_fraction"] for r in ok)
    print("-" * 60)
    print(f"{len(ok)} / {len(rows)} ảnh chạy được; lỗi: {[(r['code'], r['status']) for r in rows if r['status'] != 'ok']}")
    if vals:
        print(f"skin_fraction: nhỏ nhất {vals[0]:.4f}, trung vị {statistics.median(vals):.4f}, lớn nhất {vals[-1]:.4f}")
        print(f"nhóm: < 0,02: {sum(v < 0.02 for v in vals)}; 0,02 đến 0,05: {sum(0.02 <= v <= 0.05 for v in vals)}; > 0,05: {sum(v > 0.05 for v in vals)}")
    dec = [r["decode_seconds"] for r in rows if r["decode_seconds"] != ""]
    rev = [r["review_seconds"] for r in rows if r["review_seconds"] != ""]
    if dec:
        print(f"giải mã trung vị {statistics.median(dec):.1f} s (nhiều nhất {max(dec):.1f}); skin_review trung vị {statistics.median(rev):.1f} s (nhiều nhất {max(rev):.1f})")
    sys.exit(0 if len(ok) == len(rows) else 1)


if __name__ == "__main__":
    main()
