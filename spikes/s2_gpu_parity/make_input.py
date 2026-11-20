import json
from pathlib import Path

import numpy as np

DATA = Path(__file__).resolve().parent / "data"
N = 3 * 1024 * 1024
GAIN = 1.7


def main():
    DATA.mkdir(exist_ok=True)
    np.random.default_rng(0).random(N, dtype=np.float32).tofile(DATA / "input.f32")
    (DATA / "params.json").write_text(json.dumps({"gain": GAIN}), encoding="utf-8")
    print("wrote", DATA / "input.f32", N * 4, "bytes")


if __name__ == "__main__":
    main()
