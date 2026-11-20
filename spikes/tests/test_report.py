import json
import pytest
from common.report import write_report, write_json_result


def test_write_report_has_versions_and_body(tmp_path):
    p = tmp_path / "sub" / "r.md"
    write_report(p, "S-X", "Thử", "## Kết quả\n\nnội dung")
    t = p.read_text(encoding="utf-8")
    assert t.startswith("# S-X — Thử")
    assert "| numpy |" in t and "nội dung" in t


def test_write_json_result_roundtrip(tmp_path):
    p = tmp_path / "r.json"
    write_json_result(p, "S-X", "PASS", ["file.md"], {"a": 1})
    d = json.loads(p.read_text(encoding="utf-8"))
    assert d["spike"] == "S-X" and d["verdict"] == "PASS" and d["numbers"] == {"a": 1}


def test_write_json_result_rejects_unknown_verdict(tmp_path):
    with pytest.raises(ValueError):
        write_json_result(tmp_path / "r.json", "S-X", "MAYBE", [], {})
