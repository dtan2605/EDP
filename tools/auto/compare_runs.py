"""So sánh hai lần chạy `edp-auto` (spec GĐ2f mục 3.4 điểm 5): EV chuẩn hóa và ràng buộc quyết định EV của từng ảnh, lần cũ và lần mới. Chỉ in số và mã ảnh, không in tên tệp.

Dùng: py -X utf8 tools/auto/compare_runs.py <thư mục chạy cũ> <thư mục chạy mới> <mapping.csv của GĐ2d: cột code, relative_path>
Ghép theo tên tệp bỏ đuôi; ảnh có trong `mapping.csv` in bằng mã `xNN`, ảnh cũ khác in `cuNN` (theo thứ tự tên). In: số ảnh ghép được; số ảnh theo ràng buộc cũ và mới
(`limited_by`); số ảnh đổi EV hơn 0,25; EV thay đổi trung bình, nhiều nhất tăng và nhiều nhất giảm (5 ảnh mỗi chiều, mã, EV cũ → mới)."""
import csv
import json
import pathlib
import statistics
import sys
from collections import Counter


def load(d):
    out = {}
    for rp in sorted(pathlib.Path(d).glob("*.report.json")):
        r = json.loads(rp.read_text(encoding="utf-8"))
        if r.get("status") != "ok":
            continue
        out[rp.name.split(".neutral-muse.")[0]] = (r["analysis"]["exposure_ev"], r["analysis"]["limited_by"])
    return out


def main(old_dir, new_dir, mapping):
    old, new = load(old_dir), load(new_dir)
    code_of = {pathlib.PurePosixPath(r["relative_path"]).stem: r["code"] for r in csv.DictReader(open(mapping, encoding="utf-8"))}
    stems = sorted(set(old) & set(new))
    labels, k = {}, 0
    for s in stems:
        if s in code_of:
            labels[s] = code_of[s]
        else:
            k += 1
            labels[s] = f"cu{k:02d}"
    print(f"ghép được {len(stems)} ảnh (cũ {len(old)}, mới {len(new)})")
    print("ràng buộc EV cũ:", dict(Counter(old[s][1] for s in stems)))
    print("ràng buộc EV mới:", dict(Counter(new[s][1] for s in stems)))
    d = {s: new[s][0] - old[s][0] for s in stems}
    print(f"số ảnh đổi EV hơn 0,25: {sum(abs(v) > 0.25 for v in d.values())}; EV đổi trung bình {statistics.mean(d.values()):+.3f}, trung vị {statistics.median(d.values()):+.3f}")
    srt = sorted(stems, key=lambda s: d[s])
    show = lambda s: f"{labels[s]} {old[s][0]:+.2f} → {new[s][0]:+.2f}"
    print("giảm nhiều nhất:", "; ".join(show(s) for s in srt[:5]))
    print("tăng nhiều nhất:", "; ".join(show(s) for s in srt[::-1][:5]))
    print("EV mới lớn nhất:", max(new[s][0] for s in stems), "; nhỏ nhất:", min(new[s][0] for s in stems))


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    main(*sys.argv[1:])
