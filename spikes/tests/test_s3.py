import json
import numpy as np
import tifffile
from s3_linear_dng.chart import chart_values, chart_image, patch_means
from s3_linear_dng.dng import write_linear_dng, write_srgb_tiff16, SRGB_TO_XYZ_D50
from s3_linear_dng.cube import identity_lut, warm_lut, write_cube, apply_lut
from s3_linear_dng.compare_affinity import compare_patches, update_s3_json


def test_chart_has_24_distinct_patches_and_patch_means_recover_values():
    v = chart_values()
    assert v.shape == (24, 3) and len({tuple(r) for r in v.round(6)}) == 24
    assert np.allclose(patch_means(chart_image()), v, atol=1e-9)


def test_matrix_maps_white_to_d50():
    assert np.allclose(SRGB_TO_XYZ_D50 @ np.ones(3), [0.9642, 1.0, 0.8249], atol=1e-3)


def test_linear_dng_tags_and_roundtrip(tmp_path):
    lin = np.random.default_rng(0).random((48, 64, 3))
    p = tmp_path / "a.dng"
    write_linear_dng(p, lin)
    with tifffile.TiffFile(p) as tf:
        pg = tf.pages[0]
        assert len(tf.pages) == 1 and int(pg.photometric) == 34892 and pg.samplesperpixel == 3
        assert pg.tags[50706].value == b"\x01\x04\x00\x00" and pg.tags[50778].value == 23
        assert np.array_equal(tf.asarray(), np.round(lin * 65535).astype(np.uint16))


def test_linear_dng_tone_curve_variant_adds_profile_tags(tmp_path):
    p = tmp_path / "b.dng"
    write_linear_dng(p, np.zeros((8, 8, 3)), tone_curve_identity=True)
    with tifffile.TiffFile(p) as tf:
        tags = tf.pages[0].tags
        assert 50936 in tags and 50940 in tags


def test_tiff16_embeds_srgb_icc(tmp_path):
    p = tmp_path / "c.tif"
    write_srgb_tiff16(p, np.full((8, 8, 3), 0.5))
    with tifffile.TiffFile(p) as tf:
        pg = tf.pages[0]
        assert pg.dtype == np.uint16 and pg.shape == (8, 8, 3) and 34675 in pg.tags


def test_cube_file_layout_and_lut_math(tmp_path):
    lut = identity_lut(5)
    p = tmp_path / "x.cube"
    write_cube(p, lut, "t")
    lines = p.read_text(encoding="utf-8").splitlines()
    assert lines[1] == "LUT_3D_SIZE 5" and len(lines) == 4 + 5 ** 3
    assert lines[5] == "0.250000 0.000000 0.000000"  # R chạy nhanh nhất
    x = np.random.default_rng(2).random((20, 3))
    assert np.abs(apply_lut(identity_lut(33), x) - x).max() < 1e-12
    assert np.allclose(apply_lut(warm_lut(33), np.array([0.5, 0.5, 0.5])), [0.53, 0.5, 0.47], atol=1e-9)


def test_compare_patches_zero_for_identical_and_positive_when_shifted():
    ref = chart_values()
    assert compare_patches(ref, ref)["max_de2000"] == 0.0
    assert compare_patches(ref, np.clip(ref + 0.05, 0, 1))["max_de2000"] > 1.0


def test_update_s3_json_verdict_logic(tmp_path):
    p = tmp_path / "S-3.json"
    update_s3_json(p, "control", {"max_de2000": 0.2})
    assert json.loads(p.read_text(encoding="utf-8"))["verdict"] == "PENDING_OWNER"
    update_s3_json(p, "dng_a", {"max_de2000": 0.4})
    assert json.loads(p.read_text(encoding="utf-8"))["verdict"] == "PASS"
    update_s3_json(p, "dng_a", {"max_de2000": 7.0})
    assert json.loads(p.read_text(encoding="utf-8"))["verdict"] == "FAIL"


def test_update_s3_json_failed_control_stays_pending(tmp_path):
    for dng in (0.4, 9.0):
        p = tmp_path / f"S-3-{dng}.json"
        update_s3_json(p, "control", {"max_de2000": 5.0})
        update_s3_json(p, "dng_a", {"max_de2000": dng})
        doc = json.loads(p.read_text(encoding="utf-8"))
        assert doc["verdict"] == "PENDING_OWNER"
        assert doc["numbers"]["note"]
