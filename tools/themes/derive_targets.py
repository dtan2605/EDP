"""GĐ1d17 Task 4: tính `target` của 5 chủ đề từ số đo (spec mục 4), không đặt tay.

- Khoảng đích mỗi số đo = [P25, P75] của biến thể `before` (chủ đề hiện tại) trên NỬA HIỆU CHUẨN (vị trí lẻ, đếm từ 1, theo thứ tự
  nef, arw, cr2, cr3, r6, x01..x37).
- clip_hi_max = max(P75 của clip_hi, 0.005). Nhiễu: sigma_lo/hi = P50/P90 của `noise_sigma_full` (chung cho 5 chủ đề).
- Độ dốc: trung vị của gains.csv trên nửa hiệu chuẩn.
Ghi bản chủ đề có `target` (version +1) vào --out (chèn dòng, giữ định dạng tệp gốc) và in bảng.

py -3 tools/themes/derive_targets.py --metrics <metrics.csv> --gains <gains.csv> --themes themes --out target/review/g1d17/themes_v4
"""
import argparse, csv, json, re, shutil
from pathlib import Path
import numpy as np

ORDER = ["nef", "arw", "cr2", "cr3", "r6"] + [f"x{i:02d}" for i in range(1, 38)]
CAL = {c for i, c in enumerate(ORDER) if i % 2 == 0}  # vị trí 1, 3, 5, ... (đếm từ 1)
METRICS = ["l_median", "l_spread", "chroma_mean", "warmth"]
NOISE = {"denoise_luma_max": 40, "denoise_chroma_max": 50, "sharpen_min": 25}  # spec mục 3.3


def r4(x):
    return float(f"{x:.4g}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--metrics", required=True)
    ap.add_argument("--gains", required=True)
    ap.add_argument("--themes", default="themes")
    ap.add_argument("--out", required=True)
    ap.add_argument("--no-bump", action="store_true")
    a = ap.parse_args()
    rows = [r for r in csv.DictReader(open(a.metrics, encoding="utf-8")) if r["variant"] == "before" and r["code"] in CAL]
    themes = sorted({r["theme"] for r in rows})
    noise = [float(r["noise_sigma_full"]) for r in rows if r["theme"] == themes[0]]
    s_lo, s_hi = np.percentile(noise, 50), np.percentile(noise, 90)
    print(f"nửa hiệu chuẩn: {len({r['code'] for r in rows})} ảnh; noise sigma P50 {s_lo:.5f} P90 {s_hi:.5f}")
    out = Path(a.out)
    if out.exists():
        shutil.rmtree(out)
    shutil.copytree(a.themes, out)
    summary = {}
    for th in themes:
        sub = [r for r in rows if r["theme"] == th]
        tgt = {}
        for m in METRICS:
            v = np.array([float(r[m]) for r in sub if r[m] != ""])
            tgt[m] = [r4(np.percentile(v, 25)), r4(np.percentile(v, 75))]
        clip = np.array([float(r["clip_hi"]) for r in sub])
        tgt["clip_hi_max"] = r4(max(np.percentile(clip, 75), 0.005))
        nz = np.array([float(r["noise_sigma_full"]) for r in sub])  # theo từng chủ đề: mức nhiễu phụ thuộc phơi sáng của chủ đề (GĐ1d20)
        tgt["noise"] = {"sigma_lo": r4(np.percentile(nz, 50)), "sigma_hi": r4(np.percentile(nz, 90)), **NOISE}
        summary[th] = tgt
        p = out / th / "theme.json"
        s = p.read_text(encoding="utf-8")
        nl = "\r\n" if "\r\n" in s else "\n"
        old = re.search(r'^  "target":\s*(\{.*\}),?\s*$', s, flags=re.M)
        if old:  # giữ mức khử nhiễu và làm nét riêng của chủ đề nếu đã đặt (GĐ1d20)
            on = json.loads(old.group(1)).get("noise", {})
            for k in NOISE:
                if k in on:
                    tgt["noise"][k] = on[k]
        s = re.sub(r'^  "target":.*\r?\n', "", s, count=1, flags=re.M)  # bỏ dòng target cũ
        if not a.no_bump:
            ver = int(re.search(r'"version":\s*(\d+)', s).group(1))
            s = re.sub(r'"version":\s*\d+', f'"version": {ver + 1}', s, count=1)
        line ='  "target": ' + json.dumps(tgt, ensure_ascii=False) + ","
        s = s.replace('  "rules": [', line + nl + '  "rules": [', 1)
        assert '"target"' in s, th
        p.write_text(s, encoding="utf-8", newline="")
        print(th, json.dumps(tgt))
    g = [r for r in csv.DictReader(open(a.gains, encoding="utf-8")) if r["code"] in CAL]
    for k in ["d_spread_per_contrast", "d_chroma_per_vibrance", "d_warmth_per_mired"]:
        v = np.array([float(r[k]) for r in g if r[k] not in ("", "nan")])
        print(f"{k}: trung vị {np.median(v):.6g} (P25 {np.percentile(v, 25):.6g}, P75 {np.percentile(v, 75):.6g}, n {len(v)})")
    (out / "targets_summary.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
