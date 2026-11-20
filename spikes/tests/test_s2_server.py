import pytest
from s2_gpu_parity.serve_and_run import safe_name


def test_safe_name_accepts_simple_names():
    assert safe_name("chrome") == "chrome"
    assert safe_name("msedge_1") == "msedge_1"


@pytest.mark.parametrize("bad", ["../x", "a/b", "A", "", "a b", "a.b"])
def test_safe_name_rejects_path_tricks(bad):
    with pytest.raises(ValueError):
        safe_name(bad)
