"""Local SAM3 text-to-mask worker for CR-012.

Protocol: one JSON request per line on stdin and one JSON response per line on
stdout. The image path is local; this worker does not send image data over a
network connection.
"""

from __future__ import annotations

import base64
import contextlib
import io
import json
import os
import sys
from pathlib import Path

import numpy as np
import torch
from PIL import Image
from sam3.model.sam3_image_processor import Sam3Processor
from sam3.model_builder import build_sam3_image_model


MODEL_PATH = Path(os.environ.get("EDP_SAM3_MODEL", r"E:\tools\sam3-checkpoints\sam3.pt"))
DEVICE = os.environ.get("EDP_SAM3_DEVICE", "cuda" if torch.cuda.is_available() else "cpu")
# CUDA mặc định dùng trọng số bf16: checkpoint fp32 là 3,45 GB, gần đầy 4 GiB
# VRAM của RTX 3050 Laptop nên fp32 hết bộ nhớ khi suy luận; bf16 còn 1,69 GiB
# và đỉnh 2,15 GiB (đo 2026-12-06). `EDP_SAM3_DTYPE=fp32` để quay lại đường cũ.
DTYPE = os.environ.get("EDP_SAM3_DTYPE", "bf16" if DEVICE.startswith("cuda") else "fp32").lower()
MODEL = None
PROCESSOR = None


def failure(message: str) -> dict[str, object]:
    return {"ok": False, "error": message}


# SAM3 hard-codes `device="cuda"` (or `torch.device("cuda")` when a GPU exists)
# for a few caches built in module constructors: the position-encoding cache,
# the box RPB coordinate cache, and the RoPE `freqs_cis` tensors. Those caches
# are plain attributes, so `MODEL.to("cpu")` never moves them. On a machine
# with CUDA, a CPU model then fails with
# "Expected all tensors to be on the same device, but found at least two
# devices, cuda:0 and cpu". While building the model for CPU, map CUDA device
# requests in tensor factories to CPU so every cache is created on CPU.
_FACTORIES = ("zeros", "ones", "empty", "full", "arange", "tensor", "linspace", "rand", "randn")


@contextlib.contextmanager
def cpu_only_factories():
    real = {name: getattr(torch, name) for name in _FACTORIES}

    def wrap(fn):
        def inner(*args, **kwargs):
            device = kwargs.get("device")
            if device is not None:
                try:
                    if torch.device(device).type == "cuda":
                        kwargs["device"] = "cpu"
                except (RuntimeError, TypeError):
                    pass
            return fn(*args, **kwargs)

        return inner

    try:
        for name, fn in real.items():
            setattr(torch, name, wrap(fn))
        yield
    finally:
        for name, fn in real.items():
            setattr(torch, name, fn)


def _load_checkpoint_mmap(model, checkpoint_path) -> None:
    """Nạp checkpoint qua mmap để giảm bộ nhớ ảo khi chạy CPU.

    `sam3.model_builder._load_checkpoint` đọc cả tệp 3,45 GB vào RAM rồi mới
    chép vào trọng số, nên đỉnh bộ nhớ khoảng 8 GB và trên máy 24 GB (còn ít
    bộ nhớ ảo) tiến trình chết với "DefaultCPUAllocator: not enough memory".
    mmap giữ phần dữ liệu tệp ngoài bộ nhớ ảo; `load_state_dict` chép thẳng
    vào trọng số của model.
    """

    ckpt = torch.load(str(checkpoint_path), map_location="cpu", weights_only=True, mmap=True)
    if "model" in ckpt and isinstance(ckpt["model"], dict):
        ckpt = ckpt["model"]
    image_ckpt = {
        k.replace("detector.", ""): v for k, v in ckpt.items() if "detector" in k
    }
    if model.inst_interactive_predictor is not None:
        image_ckpt.update(
            {
                k.replace("tracker.", "inst_interactive_predictor.model."): v
                for k, v in ckpt.items()
                if "tracker" in k
            }
        )
    missing, _ = model.load_state_dict(image_ckpt, strict=False)
    del image_ckpt, ckpt
    if missing:
        # stderr, không phải stdout: stdout là giao thức JSON của worker.
        print(f"loaded {checkpoint_path} with missing keys: {len(missing)}", file=sys.stderr)


def mask_png(mask: np.ndarray) -> str:
    from PIL import Image

    image = Image.fromarray((mask.astype(np.uint8) * 255), mode="L")
    buf = io.BytesIO()
    image.save(buf, format="PNG", optimize=True)
    return base64.b64encode(buf.getvalue()).decode("ascii")


# Cache dựng sẵn của thư viện là thuộc tính thường (không phải buffer hay
# parameter), nên `.to()` không chuyển; phải ép tay sang cùng thiết bị và dtype.
CACHE_ATTRS = ("cache", "compilable_cord_cache", "freqs_cis", "position_encoding_cache")


def cast_weights_bf16(model) -> tuple[int, int]:
    """Ép trọng số sang bf16 mà không đụng buffer phức.

    `model.to(torch.bfloat16)` ép cả buffer, làm `freqs_cis` (complex64, RoPE)
    mất phần ảo; khi đó RoPE hỏng và model không trả mask nào (đo được: 0 mask).
    """
    cast = 0
    kept = 0
    for parameter in model.parameters():
        if parameter.is_floating_point() and not parameter.is_complex():
            parameter.data = parameter.data.to(torch.bfloat16)
            cast += 1
    for module in model.modules():
        for name, buffer in list(module._buffers.items()):
            if buffer is None:
                continue
            if buffer.is_complex() or not buffer.is_floating_point():
                kept += 1
                continue
            module._buffers[name] = buffer.to(torch.bfloat16)
            cast += 1
    return cast, kept


def cast_caches(model, device, dtype) -> int:
    """Chuyển các cache dựng sẵn sang `device`, ép dtype cho tensor thực."""

    def cast(value):
        if isinstance(value, torch.Tensor):
            if value.is_complex() or not value.is_floating_point():
                return value.to(device=device)
            return value.to(device=device, dtype=dtype)
        if isinstance(value, dict):
            return {k: cast(v) for k, v in value.items()}
        if isinstance(value, (list, tuple)):
            return type(value)(cast(v) for v in value)
        return value

    touched = 0
    for module in model.modules():
        for name in CACHE_ATTRS:
            if hasattr(module, name):
                setattr(module, name, cast(getattr(module, name)))
                touched += 1
    return touched


def patch_ffn_dtype(model) -> int:
    """`decoder.py:76` chạy `forward_ffn` với `autocast(enabled=False)`, nên đầu
    vào phải đúng dtype của trọng số; LayerNorm dưới autocast trả fp32. Ép đầu
    vào về dtype của `linear1.weight` tại chỗ gọi (không sửa thư viện)."""
    patched = 0
    for module in model.modules():
        original = getattr(module, "forward_ffn", None)
        if original is None or not hasattr(module, "linear1"):
            continue
        dtype = module.linear1.weight.dtype

        def wrapped(tgt, *args, _original=original, _dtype=dtype, **kwargs):
            if isinstance(tgt, torch.Tensor) and tgt.is_floating_point() and tgt.dtype != _dtype:
                tgt = tgt.to(_dtype)
            return _original(tgt, *args, **kwargs)

        module.forward_ffn = wrapped
        patched += 1
    return patched


def build_cpu_model():
    """Dựng model trên CPU: cache về CPU, checkpoint nạp bằng mmap."""
    import sam3.model_builder as model_builder

    real_loader = model_builder._load_checkpoint
    model_builder._load_checkpoint = _load_checkpoint_mmap
    try:
        with cpu_only_factories():
            return build_sam3_image_model(
                checkpoint_path=str(MODEL_PATH),
                load_from_HF=False,
                device="cpu",
            )
    finally:
        model_builder._load_checkpoint = real_loader


def load_model() -> Sam3Processor:
    global MODEL, PROCESSOR
    if PROCESSOR is None:
        if not MODEL_PATH.is_file():
            raise FileNotFoundError("SAM3_CHECKPOINT_NOT_FOUND")
        if DEVICE.startswith("cuda") and DTYPE == "bf16":
            # Checkpoint fp32 không vừa 4 GiB VRAM: dựng trên CPU rồi ép bf16
            # trước khi chuyển sang GPU (1,69 GiB trọng số, đỉnh 2,15 GiB).
            MODEL = build_cpu_model()
            cast_weights_bf16(MODEL)
            MODEL = MODEL.to(torch.device("cuda"))
            cast_caches(MODEL, torch.device("cuda"), torch.bfloat16)
            patch_ffn_dtype(MODEL)
        elif DEVICE.startswith("cuda"):
            MODEL = build_sam3_image_model(
                checkpoint_path=str(MODEL_PATH),
                load_from_HF=False,
                device=DEVICE,
            )
        else:
            # Dựng model CPU trong lúc mọi tensor factory trả về CPU, để các
            # cache cứng `cuda` của thư viện không nằm lại trên GPU. Nạp
            # checkpoint bằng mmap để không cần chép cả tệp 3,45 GB vào RAM.
            MODEL = build_cpu_model()
            MODEL = MODEL.to(torch.device("cpu")).float()
        PROCESSOR = Sam3Processor(MODEL, device=DEVICE)
    return PROCESSOR


def segment(request: dict[str, object]) -> dict[str, object]:
    image_path = Path(str(request.get("image_path", "")))
    prompt = str(request.get("prompt", "")).strip()
    if not image_path.is_file():
        return failure("IMAGE_NOT_FOUND")
    if not prompt:
        return failure("EMPTY_PROMPT")

    image = Image.open(image_path).convert("RGB")
    processor = load_model()
    with torch.inference_mode():
        if DEVICE.startswith("cuda"):
            with torch.autocast(device_type="cuda", dtype=torch.bfloat16):
                state = processor.set_image(image)
                output = processor.set_text_prompt(state=state, prompt=prompt)
        else:
            # SAM3 ép MLP của ViT sang bfloat16 trong `addmm_act`, nên trên CPU
            # vẫn cần autocast bf16 để trọng số được cast khớp; các bộ đệm
            # dựng sẵn đã nằm trên CPU nhờ `cpu_only_factories`.
            with torch.autocast(device_type="cpu", dtype=torch.bfloat16):
                state = processor.set_image(image)
                output = processor.set_text_prompt(state=state, prompt=prompt)
    masks = output.get("masks")
    boxes = output.get("boxes")
    scores = output.get("scores")
    if masks is None:
        return {"ok": True, "width": image.width, "height": image.height, "items": []}

    masks_np = masks.detach().float().cpu().numpy()
    boxes_np = boxes.detach().float().cpu().numpy() if boxes is not None else np.zeros((len(masks_np), 4))
    scores_np = scores.detach().float().cpu().numpy() if scores is not None else np.ones(len(masks_np))
    items = []
    for index, mask in enumerate(masks_np):
        if mask.ndim == 3:
            mask = mask[0]
        items.append(
            {
                "score": float(scores_np[index]),
                "box": [float(value) for value in boxes_np[index]],
                "mask_png_base64": mask_png(mask > 0.5),
            }
        )
    return {"ok": True, "width": image.width, "height": image.height, "items": items}


def main() -> None:
    for line in sys.stdin:
        try:
            response = segment(json.loads(line))
        except Exception as exc:  # worker boundary: API receives a structured error
            response = failure(f"WORKER_ERROR: {type(exc).__name__}: {exc}")
        print(json.dumps(response, separators=(",", ":")), flush=True)


if __name__ == "__main__":
    main()
