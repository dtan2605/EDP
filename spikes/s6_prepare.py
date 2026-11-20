"""S-6 B1: chuẩn bị đầu vào và tham chiếu LiteRT cho 100 ảnh FaceSynthetics.

Mã spike ném đi. Dùng: python -X utf8 s6_prepare.py <A|B>
  A = x/255        (dải [0,1])
  B = x/127.5 - 1  (dải [-1,1])
Ghi: spikes/out/s6/<mode>/input/NNNNNN.f32 (NHWC, 256x256x3, f32 little-endian)
     spikes/out/s6/<mode>/ref/NNNNNN.f32   (đầu ra thô LiteRT, NHWC 256x256x6, f32)
Resize: PIL bilinear 512 -> 256 trên ảnh RGB uint8, rồi chuẩn hóa.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image
from ai_edge_litert.interpreter import Interpreter

ROOT = Path(__file__).resolve().parents[1]
SPIKE = Path(__file__).resolve().parent
MODEL = SPIKE / "s4_mask_model" / "models" / "selfie_multiclass_256x256.tflite"
DATA = SPIKE / "samples" / "masks_eval" / "facesynthetics_100_raw"
OUT = SPIKE / "out" / "s6"
N = 100


def normalize(x_u8, mode):
    x = x_u8.astype(np.float32)
    if mode == "A":
        return x / 255.0
    if mode == "B":
        return x / 127.5 - 1.0
    raise ValueError(mode)


def main():
    mode = sys.argv[1]
    if mode not in ("A", "B"):
        raise SystemExit("dùng: s6_prepare.py <A|B>")
    in_dir = OUT / mode / "input"
    ref_dir = OUT / mode / "ref"
    in_dir.mkdir(parents=True, exist_ok=True)
    ref_dir.mkdir(parents=True, exist_ok=True)

    interp = Interpreter(model_path=str(MODEL), num_threads=1)
    interp.allocate_tensors()
    inp = interp.get_input_details()[0]
    outp = interp.get_output_details()[0]
    print(f"input  {inp['name']} shape={inp['shape'].tolist()} dtype={inp['dtype'].__name__}")
    print(f"output {outp['name']} shape={outp['shape'].tolist()} dtype={outp['dtype'].__name__}")
    print(f"chuẩn hóa mode={mode}")

    for i in range(N):
        img = Image.open(DATA / f"{i:06d}.png").convert("RGB")
        if img.size != (512, 512):
            raise RuntimeError(f"{i}: kích thước {img.size}, kỳ vọng 512x512")
        small = img.resize((256, 256), Image.BILINEAR)
        x = normalize(np.asarray(small, dtype=np.uint8), mode)[None, ...].astype(np.float32)
        x = np.ascontiguousarray(x)
        x.astype("<f4").tofile(in_dir / f"{i:06d}.f32")

        interp.set_tensor(inp["index"], x)
        interp.invoke()
        y = interp.get_tensor(outp["index"]).astype("<f4")
        if y.shape != (1, 256, 256, 6):
            raise RuntimeError(f"{i}: shape đầu ra {y.shape}")
        y.tofile(ref_dir / f"{i:06d}.f32")

    print(f"đã ghi {N} đầu vào vào {in_dir}")
    print(f"đã ghi {N} tham chiếu vào {ref_dir}")


if __name__ == "__main__":
    main()
