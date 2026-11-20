import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
IDS = ["S-1", "S-2", "S-3", "S-4", "S-5"]


def load(doc_dir):
    rows = []
    for sid in IDS:
        p = Path(doc_dir) / f"{sid}.json"
        if p.exists():
            d = json.loads(p.read_text(encoding="utf-8"))
            rows.append((sid, d["verdict"], d["date"], ", ".join(d["evidence"])))
        else:
            rows.append((sid, "NOT_RUN", "", ""))
    return rows


def render(rows):
    lines = ["| Spike | Kết quả | Ngày | Bằng chứng |", "|---|---|---|---|"]
    lines += [f"| {a} | {b} | {c} | {d} |" for a, b, c, d in rows]
    return "\n".join(lines)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    print(render(load(ROOT / "docs" / "spikes")))
