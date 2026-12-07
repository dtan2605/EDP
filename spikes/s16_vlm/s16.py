"""Spike S-16 (mã ném đi): mô hình thị giác cục bộ qua llama-server (b12556, --mmproj) trên RTX 3050 4 GB.
Đo: chạy được không, thời gian mỗi ảnh, VRAM; mô tả có cấu trúc để chấm tay.

py -3 spikes/s16_vlm/s16.py --model A|B --cal target/review/g1d17/cal --codes nef,x04,... --out target/review/s16
Ảnh không rời máy: llama-server chạy trên 127.0.0.1.
"""
import argparse, base64, io, json, os, socket, subprocess, sys, time, urllib.request
from pathlib import Path
import numpy as np
from PIL import Image

LLAMA = r"E:\tools\llm\llama\llama-server.exe"
MODELS = {
    "A": (r"E:\tools\models\s16\Qwen3VL-4B-Instruct-Q4_K_M.gguf", r"E:\tools\models\s16\mmproj-Qwen3VL-4B-Instruct-Q8_0.gguf"),
    "B": (r"E:\tools\models\s16\Qwen3.5-4B-Q4_K_M.gguf", r"E:\tools\models\s16\mmproj-F16.gguf"),
}
# Rec.2020 tuyến tính -> sRGB tuyến tính
M = np.array([[1.6605, -0.5876, -0.0728], [-0.1246, 1.1329, -0.0083], [-0.0182, -0.1006, 1.1187]])
LUMA = np.array([0.2627, 0.6780, 0.0593])

SCHEMA = {
    "type": "object",
    "properties": {
        "scene": {"enum": ["indoor", "outdoor", "studio", "mixed"]},
        "time_of_day": {"enum": ["day", "golden_hour", "blue_hour", "night", "unknown"]},
        "main_light": {"enum": ["front", "back", "side_left", "side_right", "top", "flat_overcast", "mixed"]},
        "people": {"type": "integer", "minimum": 0, "maximum": 20},
        "subject": {"type": "string", "maxLength": 80},
        "background": {"type": "string", "maxLength": 80},
        "problems": {"type": "array", "maxItems": 5, "items": {"enum": [
            "subject_too_dark", "subject_too_bright", "background_too_bright", "background_too_dark",
            "color_cast_warm", "color_cast_cool", "color_cast_green", "color_cast_magenta",
            "low_contrast", "harsh_contrast", "noisy", "blurry", "none"]}},
        "mood": {"type": "string", "maxLength": 60},
    },
    "required": ["scene", "time_of_day", "main_light", "people", "subject", "background", "problems", "mood"],
}
PROMPT = ("You analyse photos for a photo-editing tool. Look at the image and describe only what is visible. "
          "main_light = where the strongest light comes from relative to the main subject (back = light behind the subject, toward the camera). "
          "problems = editing problems visible in THIS rendering. Answer with JSON only.")


def to_jpeg(cal: Path, code: str, long_edge=768) -> bytes:
    meta = json.loads((cal / f"{code}.json").read_text(encoding="utf-8"))
    img = np.fromfile(cal / f"{code}.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3).astype(np.float64)
    med = np.median(img @ LUMA)
    gain = min(0.18 / max(med, 1e-6), 4.0)  # gần chuẩn hóa GĐ2a (chỉ để xem)
    rgb = np.clip((img * gain) @ M.T, 0, 1)
    enc = np.where(rgb <= 0.0031308, 12.92 * rgb, 1.055 * np.power(rgb, 1 / 2.4) - 0.055)
    im = Image.fromarray((enc * 255 + 0.5).astype(np.uint8))
    im.thumbnail((long_edge, long_edge))
    buf = io.BytesIO()
    im.save(buf, "JPEG", quality=90)
    return buf.getvalue()


def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p


def vram():
    try:
        out = subprocess.run(["nvidia-smi", "--query-gpu=memory.used,memory.total", "--format=csv,noheader,nounits"], capture_output=True, text=True).stdout
        return out.strip()
    except Exception:
        return "?"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", required=True, choices=list(MODELS))
    ap.add_argument("--cal", required=True)
    ap.add_argument("--codes", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--ctx", type=int, default=4096)
    ap.add_argument("--ngl", default="99")
    args = ap.parse_args()
    out = Path(args.out); out.mkdir(parents=True, exist_ok=True)
    model, mmproj = MODELS[args.model]
    port = free_port()
    log = open(out / f"server_{args.model}.log", "w", encoding="utf-8")
    t0 = time.time()
    srv = subprocess.Popen([LLAMA, "-m", model, "--mmproj", mmproj, "--host", "127.0.0.1", "--port", str(port), "-ngl", args.ngl,
                            "-c", str(args.ctx), "--no-webui", "-np", "1"], stdout=log, stderr=subprocess.STDOUT)
    try:
        for _ in range(600):
            try:
                if urllib.request.urlopen(f"http://127.0.0.1:{port}/health", timeout=2).status == 200:
                    break
            except Exception:
                time.sleep(0.5)
        load_s = time.time() - t0
        print("load", round(load_s, 1), "s; vram", vram(), flush=True)
        rows = []
        for code in args.codes.split(","):
            jpg = to_jpeg(Path(args.cal), code)
            (out / f"{code}.jpg").write_bytes(jpg)
            body = {
                "messages": [{"role": "user", "content": [
                    {"type": "image_url", "image_url": {"url": "data:image/jpeg;base64," + base64.b64encode(jpg).decode()}},
                    {"type": "text", "text": PROMPT}]}],
                "temperature": 0, "seed": 1, "max_tokens": 400,
                "response_format": {"type": "json_schema", "json_schema": {"name": "photo", "schema": SCHEMA}},
                "chat_template_kwargs": {"enable_thinking": False},
            }
            t = time.time()
            req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", data=json.dumps(body).encode(), headers={"Content-Type": "application/json"})
            try:
                resp = json.loads(urllib.request.urlopen(req, timeout=600).read())
                content = resp["choices"][0]["message"]["content"]
                timings = resp.get("timings", {})
                parsed = json.loads(content)
                err = None
            except Exception as e:
                content, parsed, timings, err = None, None, {}, str(e)
            dt = time.time() - t
            row = {"code": code, "seconds": round(dt, 2), "prompt_ms": timings.get("prompt_ms"), "predicted_ms": timings.get("predicted_ms"),
                   "prompt_n": timings.get("prompt_n"), "vram": vram(), "result": parsed, "error": err}
            rows.append(row)
            print(code, round(dt, 1), "s", json.dumps(parsed, ensure_ascii=False) if parsed else err, flush=True)
        (out / f"result_{args.model}.json").write_text(json.dumps({"model": Path(model).name, "load_s": load_s, "rows": rows}, ensure_ascii=False, indent=1), encoding="utf-8")
    finally:
        srv.terminate()
        try:
            srv.wait(10)
        except Exception:
            srv.kill()


if __name__ == "__main__":
    sys.exit(main())
