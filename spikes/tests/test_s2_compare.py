import numpy as np
from s2_gpu_parity.compare import compare, verdict


def test_identical_arrays_pass():
    a = np.random.default_rng(0).random(3000, dtype=np.float32)
    m = compare(a, a)
    assert m["max_abs"] == 0.0 and m["max_level8"] == 0 and m["max_de2000"] == 0.0
    assert verdict(m) is True


def test_two_level_offset_fails():
    a = np.full(300, 0.5, dtype=np.float32)
    b = a.copy()
    b[0] += 0.01  # 2.55 mức 8-bit
    assert verdict(compare(a, b)) is False
