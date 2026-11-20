"""S-6 B2: kiểm model.onnx bằng onnxruntime (CPUExecutionProvider) so với tham chiếu LiteRT.

Mã spike ném đi. Dùng: python -X utf8 s6_onnx_check.py
Đọc spikes/out/s6/input và spikes/out/s6/ref (chế độ B đã chọn).
Ghi spikes/out/s6/onnx_out/NNNNNN.f32 (NHWC, 256x256x6, đã chuyển trục nếu cần).
In: bố cục đầu vào/đầu ra của ONNX, chênh tuyệt đối tối đa so với ref.
"""

import json
from pathlib import Path

import numpy as np
import onnxruntime as ort

SPIKE = Path(__file__).resolve().parent
OUT = SPIKE / "out" / "s6"
MODEL = OUT / "model.onnx"
IN_DIR = OUT / "input"
REF_DIR = OUT / "ref"
ONNX_OUT = OUT / "onnx_out"
N = 100


def main():
    sess = ort.InferenceSession(str(MODEL), providers=["CPUExecutionProvider"])
    i0 = sess.get_inputs()[0]
    o0 = sess.get_outputs()[0]
    print(f"onnx input  name={i0.name} shape={i0.shape} type={i0.type}")
    print(f"onnx output name={o0.name} shape={o0.shape} type={o0.type}")
    print(f"providers={sess.get_providers()} ort={ort.__version__}")

    in_shape = list(i0.shape)
    nchw_in = in_shape[1] == 3
    out_shape = list(o0.shape)
    nchw_out = out_shape[1] == 6
    print(f"layout: input {'NCHW' if nchw_in else 'NHWC'}, output {'NCHW' if nchw_out else 'NHWC'}")

    ONNX_OUT.mkdir(parents=True, exist_ok=True)
    max_abs = []
    argmax_pct = []
    for i in range(N):
        x = np.fromfile(IN_DIR / f"{i:06d}.f32", dtype="<f4").reshape(1, 256, 256, 3)
        feed = x.transpose(0, 3, 1, 2).copy() if nchw_in else x
        y = sess.run(None, {i0.name: feed})[0]
        if nchw_out:
            y = y.transpose(0, 2, 3, 1)
        y = np.ascontiguousarray(y.reshape(256, 256, 6).astype("<f4"))
        y.tofile(ONNX_OUT / f"{i:06d}.f32")

        ref = np.fromfile(REF_DIR / f"{i:06d}.f32", dtype="<f4").reshape(256, 256, 6)
        max_abs.append(float(np.max(np.abs(y - ref))))
        argmax_pct.append(float(np.mean(np.argmax(y, -1) == np.argmax(ref, -1))))

    res = {
        "onnx_input_shape": in_shape,
        "onnx_output_shape": out_shape,
        "layout_input": "NCHW" if nchw_in else "NHWC",
        "layout_output": "NCHW" if nchw_out else "NHWC",
        "max_abs_diff_vs_litert": float(np.max(max_abs)),
        "max_abs_diff_per_image": max_abs,
        "argmax_same_pct_min": float(np.min(argmax_pct)),
        "argmax_same_pct_mean": float(np.mean(argmax_pct)),
    }
    (OUT / "onnx_check.json").write_text(json.dumps(res, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"max_abs_diff_vs_litert={res['max_abs_diff_vs_litert']:.6e}")
    print(f"argmax_same_pct min={res['argmax_same_pct_min']:.6f} mean={res['argmax_same_pct_mean']:.6f}")


if __name__ == "__main__":
    main()
