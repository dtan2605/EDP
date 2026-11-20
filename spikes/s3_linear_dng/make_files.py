import sys
from pathlib import Path

from common.color import srgb_to_linear
from s3_linear_dng.chart import chart_image
from s3_linear_dng.cube import identity_lut, warm_lut, write_cube
from s3_linear_dng.dng import write_linear_dng, write_srgb_tiff16

OUT = Path(__file__).resolve().parents[1] / "out" / "s3"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    OUT.mkdir(parents=True, exist_ok=True)
    img = chart_image()
    write_srgb_tiff16(OUT / "chart_srgb16.tif", img)
    write_linear_dng(OUT / "chart_linear_A.dng", srgb_to_linear(img))
    write_linear_dng(OUT / "chart_linear_B_tonecurve.dng", srgb_to_linear(img), tone_curve_identity=True)
    write_cube(OUT / "identity_33.cube", identity_lut(33), "EDP identity")
    write_cube(OUT / "warm_33.cube", warm_lut(33), "EDP warm")
    print("wrote files to", OUT)


if __name__ == "__main__":
    main()
