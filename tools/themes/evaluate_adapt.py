"""GĐ1d17 tiêu chí 3: trên NỬA KIỂM (vị trí chẵn đếm từ 1), so `before` (chủ đề v3, cùng khoảng đích v4) với `after` (v4 thích ứng).
In: tỷ lệ cặp (ảnh, chủ đề) có từng số đo trong khoảng và mọi số đo trong khoảng; IQR của l_median, l_spread, chroma_mean theo chủ đề.
l_median: 'trong khoảng' = >= cận dưới (vòng không hạ ảnh sáng, spec 3.4); ghi thêm số ca vượt cận trên.

py -3 tools/themes/evaluate_adapt.py --before <metrics.csv của v3> --after <metrics.csv của v4> --targets <themes_v4/targets_summary.json>
"""
import argparse, csv, json
import numpy as np

ORDER = ["nef", "arw", "cr2", "cr3", "r6"] + [f"x{i:02d}" for i in range(1, 38)]
TEST = {c for i, c in enumerate(ORDER) if i % 2 == 1}


def inr(row, t, m):
    if m == "l_median":
        return float(row[m]) >= t[m][0]
    if m == "warmth" and row[m] == "":
        return True
    if m == "clip_hi":
        return float(row[m]) <= t["clip_hi_max"]
    return t[m][0] <= float(row[m]) <= t[m][1]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--before", required=True)
    ap.add_argument("--after", required=True)
    ap.add_argument("--targets", required=True)
    ap.add_argument("--split", default="test", choices=["test", "cal", "all"])
    a = ap.parse_args()
    tg = json.load(open(a.targets, encoding="utf-8"))
    keep = TEST if a.split == "test" else (set(ORDER) - TEST if a.split == "cal" else set(ORDER))
    load = lambda p, v: [r for r in csv.DictReader(open(p, encoding="utf-8")) if r["variant"] == v and r["code"] in keep]
    sets = {"before": load(a.before, "before"), "after": load(a.after, "after")}
    ms = ["l_median", "l_spread", "chroma_mean", "warmth", "clip_hi"]
    print(f"nửa {a.split}: {len({r['code'] for r in sets['after']})} ảnh × {len(tg)} chủ đề")
    for name, rows in sets.items():
        per = {m: np.mean([inr(r, tg[r["theme"]], m) for r in rows]) for m in ms}
        allin = np.mean([all(inr(r, tg[r["theme"]], m) for m in ms) for r in rows])
        over = sum(float(r["l_median"]) > tg[r["theme"]]["l_median"][1] for r in rows)
        print(f"{name:7s} " + " ".join(f"{m} {per[m]*100:5.1f}%" for m in ms) + f" | mọi số đo {allin*100:5.1f}% | l_median trên cận trên {over}")
    for th in sorted(tg):
        line = th
        for m in ["l_median", "l_spread", "chroma_mean"]:
            iq = lambda rows: np.subtract(*np.percentile([float(r[m]) for r in rows if r["theme"] == th], [75, 25]))
            line += f" | {m} IQR {iq(sets['before']):.4f}->{iq(sets['after']):.4f}"
        print(line)
    rounds = [int(r["rounds"]) for r in sets["after"]]
    print("số lần đo mỗi cặp: trung vị", np.median(rounds), "lớn nhất", max(rounds))
    ex = [float(r["exposure"]) for r in sets["after"]]
    exb = {(r["code"], r["theme"]): float(r["exposure"]) for r in sets["before"]}
    d = [float(r["exposure"]) - exb[(r["code"], r["theme"])] for r in sets["after"]]
    print(f"ΔEV sau-trước: trung vị {np.median(d):+.2f}, nhỏ nhất {min(d):+.2f}, lớn nhất {max(d):+.2f}")


if __name__ == "__main__":
    main()
