"""S-4 probe: chạy thử mô hình MediaPipe Multiclass Selfie Segmentation bằng LiteRT trên CPU.

Chỉ dùng ảnh tổng hợp (gradient), không đọc ảnh thật. Độ trễ là số đo thời gian chạy,
KHÔNG phải số đo chất lượng mask. Mọi giá trị không đọc được từ file mô hình ghi là "unknown".
"""

import datetime
import hashlib
import importlib.metadata
import io
import json
import platform
import statistics
import sys
import time
import zipfile
from pathlib import Path

import numpy as np
from ai_edge_litert.interpreter import Interpreter
from PIL import Image

SPIKE_DIR = Path(__file__).resolve().parents[1]
ROOT_DIR = Path(__file__).resolve().parents[2]
MODEL_PATH = SPIKE_DIR / "s4_mask_model" / "models" / "selfie_multiclass_256x256.tflite"
OUT_JSON = ROOT_DIR / "docs" / "spikes" / "S-4-mediapipe-probe.json"
MODEL_URL = (
    "https://storage.googleapis.com/mediapipe-models/image_segmenter/"
    "selfie_multiclass_256x256/float32/latest/selfie_multiclass_256x256.tflite"
)
WARMUP_RUNS = 1
TIMED_RUNS = 20


def _tensor_info(detail):
    quant = detail.get("quantization", (0.0, 0))
    return {
        "name": detail["name"],
        "shape": [int(x) for x in detail["shape"]],
        "dtype": str(np.dtype(detail["dtype"])),
        "quantization": {"scale": float(quant[0]), "zero_point": int(quant[1])},
    }


def _read_metadata(raw: bytes):
    """Trả về (metadata_found, text_or_unknown). Chỉ đọc zip đính kèm, không đoán."""
    if not zipfile.is_zipfile(io.BytesIO(raw)):
        return False, "unknown"
    parts = {}
    with zipfile.ZipFile(io.BytesIO(raw)) as zf:
        for name in zf.namelist():
            if name.lower().endswith((".json", ".txt", ".csv", ".yaml", ".yml")):
                parts[name] = zf.read(name).decode("utf-8", errors="replace")
    if not parts:
        return True, "unknown"
    return True, parts


def _synthetic_input(height, width, dtype):
    # Gradient tổng hợp 1024x768 RGB, không phải ảnh thật.
    y = np.linspace(0.0, 1.0, 768, dtype=np.float32)[:, None]
    x = np.linspace(0.0, 1.0, 1024, dtype=np.float32)[None, :]
    base = np.stack([np.broadcast_to(x, (768, 1024)), np.broadcast_to(y, (768, 1024)),
                     np.full((768, 1024), 0.5, dtype=np.float32)], axis=-1)
    img8 = (base * 255.0).astype(np.uint8)
    resized = np.asarray(Image.fromarray(img8).resize((width, height), Image.BILINEAR))
    if np.dtype(dtype) == np.float32:
        # Placeholder thời gian chạy: [0,1]. Không có chuẩn hóa nào được suy ra từ mô hình.
        arr = resized.astype(np.float32) / 255.0
    else:
        arr = resized.astype(dtype)
    return arr[None, ...]


def main():
    sys.stdout.reconfigure(encoding="utf-8")

    raw = MODEL_PATH.read_bytes()
    file_size = len(raw)
    sha256 = hashlib.sha256(raw).hexdigest()
    print(f"Mô hình: {MODEL_PATH} ({file_size} bytes, sha256={sha256})")

    metadata_found, metadata_text = _read_metadata(raw)
    print(f"Metadata đính kèm (zip): {metadata_found}")

    interp = Interpreter(model_path=str(MODEL_PATH), num_threads=None)
    interp.allocate_tensors()
    inp = interp.get_input_details()
    out = interp.get_output_details()
    if len(inp) != 1 or len(out) != 1:
        raise RuntimeError(f"Số tensor không như dự kiến: input={len(inp)}, output={len(out)}")
    in_info = _tensor_info(inp[0])
    out_info = _tensor_info(out[0])
    print("Input:", in_info)
    print("Output:", out_info)

    _, height, width, _ = in_info["shape"]
    data = _synthetic_input(height, width, inp[0]["dtype"])
    interp.set_tensor(inp[0]["index"], data)

    interp.invoke()  # warm-up
    times_ms = []
    for _ in range(TIMED_RUNS):
        t0 = time.perf_counter()
        interp.invoke()
        times_ms.append((time.perf_counter() - t0) * 1000.0)
    median_ms = statistics.median(times_ms)
    print(f"Độ trễ CPU (median {TIMED_RUNS} lần, synthetic): {median_ms:.3f} ms")

    out_arr = interp.get_tensor(out[0]["index"])
    channels = int(out_arr.shape[-1])
    print(f"Output thực tế shape={list(out_arr.shape)}, số kênh={channels}")
    out_info["observed_shape"] = [int(x) for x in out_arr.shape]
    out_info["observed_channels"] = channels

    result = {
        "model_url": MODEL_URL,
        "file_size_bytes": file_size,
        "sha256": sha256,
        "input": in_info,
        "output": out_info,
        "metadata_found": metadata_found,
        "metadata_text_or_unknown": metadata_text,
        "runtime_package_and_version": f"ai-edge-litert=={importlib.metadata.version('ai-edge-litert')}",
        "cpu_latency_ms_median": round(median_ms, 3),
        "python": platform.python_version(),
        "date": datetime.date.today().isoformat(),
    }
    OUT_JSON.parent.mkdir(parents=True, exist_ok=True)
    with open(OUT_JSON, "w", encoding="utf-8", newline="\n") as f:
        json.dump(result, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print(f"Đã ghi: {OUT_JSON}")


if __name__ == "__main__":
    main()
