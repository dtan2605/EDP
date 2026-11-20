import numpy as np
from common.color import srgb_to_linear, linear_to_srgb, delta_e2000_srgb, REC2020_TO_SRGB


def test_srgb_roundtrip():
    x = np.linspace(0, 1, 101)
    assert np.allclose(linear_to_srgb(srgb_to_linear(x)), x, atol=1e-9)


def test_known_points():
    assert abs(float(srgb_to_linear(0.5)) - 0.21404114) < 1e-6
    assert abs(float(linear_to_srgb(1.0)) - 1.0) < 1e-12


def test_delta_e_zero_for_identical_and_works_on_n_by_3():
    a = np.random.default_rng(1).random((1000, 3))
    d = delta_e2000_srgb(a, a)
    assert d.shape == (1000,)
    assert float(d.max()) == 0.0


def test_delta_e_positive_for_different():
    assert float(delta_e2000_srgb(np.array([0.5, 0.5, 0.5]), np.array([0.55, 0.5, 0.5]))) > 0.5


def test_rec2020_white_maps_to_srgb_white():
    assert np.allclose(REC2020_TO_SRGB @ np.ones(3), 1.0, atol=1e-3)
