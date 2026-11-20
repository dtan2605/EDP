import json
from summarize import load, render


def test_load_marks_missing_as_not_run_and_render_makes_table(tmp_path):
    (tmp_path / "S-1.json").write_text(json.dumps({"spike": "S-1", "verdict": "PASS", "date": "2026-11-08",
                                                   "evidence": ["a.md"], "numbers": {}}), encoding="utf-8")
    rows = load(tmp_path)
    assert rows[0] == ("S-1", "PASS", "2026-11-08", "a.md")
    assert [r[1] for r in rows[1:]] == ["NOT_RUN"] * 4
    t = render(rows)
    assert t.splitlines()[0].startswith("| Spike |") and "| S-5 | NOT_RUN |" in t
