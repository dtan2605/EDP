import numpy as np
import pytest
from s1_raw_decode import load_manifest, classify, safe, brands_status, json_rows


def test_load_manifest_parses_and_strips(tmp_path):
    p = tmp_path / "m.csv"
    p.write_text("file,brand,model,notes\ncanon/a.CR3, Canon ,EOS RP,\n,,,\n", encoding="utf-8")
    rows = load_manifest(p)
    assert rows == [{"file": "canon/a.CR3", "brand": "Canon", "model": "EOS RP", "notes": ""}]


def test_load_manifest_requires_columns(tmp_path):
    p = tmp_path / "m.csv"
    p.write_text("file,brand\na,b\n", encoding="utf-8")
    with pytest.raises(KeyError):
        load_manifest(p)


def test_classify_by_exception_name():
    class LibRawFileUnsupportedError(Exception): ...
    class LibRawDataError(Exception): ...
    assert classify(LibRawFileUnsupportedError()) == "UNSUPPORTED_FORMAT"
    assert classify(LibRawDataError()) == "DECODE_ERROR"
    assert classify(ValueError()) == "OTHER:ValueError"


def test_safe_returns_na_on_error():
    assert safe(lambda: 1 / 0).startswith("n/a")
    assert safe(lambda: 5) == 5


def test_brands_status_requires_one_ok_per_required_brand():
    rows = [{"brand": "Canon", "status": "ok"}, {"brand": "Nikon", "status": "UNSUPPORTED_FORMAT"}]
    st = brands_status(rows, ["Canon", "Nikon", "Sony"])
    assert st == {"Canon": "ok", "Nikon": "fail", "Sony": "no_sample"}


def test_brands_status_file_missing_is_not_a_failure():
    rows = [{"brand": "Canon", "status": "FILE_MISSING"},
            {"brand": "Nikon", "status": "FILE_MISSING"}, {"brand": "Nikon", "status": "DECODE_ERROR"},
            {"brand": "Sony", "status": "FILE_MISSING"}, {"brand": "Sony", "status": "ok"}]
    assert brands_status(rows, ["Canon", "Nikon", "Sony"]) == {"Canon": "no_sample", "Nikon": "fail", "Sony": "ok"}


def test_json_rows_include_error_only_when_present():
    base = {"brand": "Canon", "model": "m", "file": "a", "status": "ok", "seconds": 1, "megapixels": 2}
    out = json_rows([base, dict(base, status="DECODE_ERROR", error="boom")])
    assert "error" not in out[0] and out[1]["error"] == "boom"
