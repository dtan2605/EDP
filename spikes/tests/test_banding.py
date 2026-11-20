import numpy as np
from s5_f16_banding import pipeline, to_srgb8


def test_f32_pipeline_matches_f64_reference():
    x = np.linspace(0.0, 0.05, 2048)
    assert np.abs(pipeline(x, np.float64, 8.0) - pipeline(x, np.float32, 8.0)).max() < 1e-5


def test_to_srgb8_endpoints():
    assert to_srgb8(np.array([0.0, 1.0])).tolist() == [0, 255]


def test_pipeline_output_never_exceeds_one():
    assert pipeline(np.array([0.5, 1.0]), np.float32, 8.0).max() <= 1.0
