"""Tham chiếu độc lập (numpy, f64) cho `edp-analyze` (spec GĐ2a mục 3.4 điểm 2).
Dùng: py -3 -X utf8 tools/analyze/exposure_reference.py <thư mục có nef/arw/cr2/cr3/r6/white .f32 và .json>
Đọc ảnh f32 tuyến tính Rec.2020 do `edp-raw-cli decode` sinh, tính trung vị luma và phân vị giá trị lớn nhất ba kênh CHÍNH XÁC
(không dùng histogram), rồi ghi `reference.json` vào cùng thư mục cho test `crates/edp-analyze/tests/real_samples.rs`.
Chỉ in số, không ghi ảnh. `null` trong JSON nghĩa là +vô cực."""
import json
import math
import sys
from pathlib import Path

import numpy as np

LUMA = np.array([0.2627, 0.6780, 0.0593])
NAMES = ["nef", "arw", "cr2", "cr3", "r6", "white"]
SETS = {"l2_ev2": (0.02, 2.0), "l5_ev2": (0.05, 2.0), "l5_ev4": (0.05, 4.0), "l15_ev2": (0.15, 2.0)}  # l15_ev2: mặc định mới của GĐ2f
MID = 0.18


def kth(x, p):
    """Giá trị nhỏ thứ ceil(p * n) (tối thiểu 1), cùng định nghĩa phân vị với histogram của Rust."""
    k = max(math.ceil(p * x.size), 1)
    return float(np.partition(x, k - 1)[k - 1])


def main(d):
    d = Path(d)
    out = {}
    print("ảnh | trung vị Y | EV→0,18 | trần L2% | trần L5% | cuối l2_ev2 | cuối l5_ev2 | cuối l5_ev4 | trung vị sau l5_ev2 | cháy sau l5_ev2")
    for name in NAMES:
        meta = json.loads((d / f"{name}.json").read_text(encoding="utf-8"))
        a = np.fromfile(d / f"{name}.f32", dtype="<f4").reshape(-1, 3).astype(np.float64)
        assert a.shape[0] == meta["width"] * meta["height"], f"{name}: kích thước không khớp"
        y = np.maximum(a @ LUMA, 0.0)
        m = np.maximum(a.max(axis=1), 0.0)
        med = kth(y, 0.5)
        ev_mid = math.log2(MID / med) if med > 0 else None
        entry = {"median_y": med, "mean_y": float(y.mean())}
        caps = {}
        for key, (clip, max_ev) in SETS.items():
            mq = kth(m, 1.0 - clip)
            cap = -math.log2(mq) if mq > 0 else None
            caps[key] = cap
            cands = [v for v in (None if ev_mid is None else max(ev_mid, 0.0), cap) if v is not None]  # trung vị chỉ được tăng sáng (spec sửa đổi r1)
            ev = max(-max_ev, min(max_ev, min(cands) if cands else max_ev))
            entry[key] = {
                "ev_to_mid_gray": ev_mid,
                "ev_highlight_cap": cap,
                "exposure_ev": ev,
                "median_after": med * 2.0**ev,
                "clipped_after": float(np.mean(m * 2.0**ev > 1.0)),
            }
        out[name] = entry
        f = lambda v: "inf" if v is None else f"{v:+.4f}"
        print(
            f"{name} | {med:.5f} | {f(ev_mid)} | {f(caps['l2_ev2'])} | {f(caps['l5_ev2'])} | {entry['l2_ev2']['exposure_ev']:+.4f} | "
            f"{entry['l5_ev2']['exposure_ev']:+.4f} | {entry['l5_ev4']['exposure_ev']:+.4f} | {entry['l5_ev2']['median_after']:.4f} | {entry['l5_ev2']['clipped_after']:.4f}"
        )
    (d / "reference.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    print("đã ghi", d / "reference.json")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    main(sys.argv[1])
