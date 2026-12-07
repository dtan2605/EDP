"""GĐ1d17 Task 3 Step 2: giải mã bộ 42 RAW (5 trong manifest + 37 ảnh bổ sung x01..x37) một lần, thu về cạnh dài <= 1024 bằng
trung bình khối số nguyên (giống `edp_engine::reference::shrink_for_measure`), ghi `<mã>.f32` + `<mã>.json` (width, height).
Log chỉ in mã ảnh, không in tên tệp gốc.

py -3 tools/themes/prepare_calibration.py --raw-cli target/release/edp-raw-cli.exe --out target/review/g1d17/cal
"""
import argparse, csv, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
import numpy as np

MANIFEST_CODES = ["nef", "arw", "cr2", "cr3", "r6"]  # theo thứ tự dòng của manifest.csv


def shrink(img, long_edge=1024):
    h, w, _ = img.shape
    k = max(1, -(-max(w, h) // long_edge))
    if k == 1:
        return img.copy()
    hh, ww = h // k, w // k
    return img[: hh * k, : ww * k].reshape(hh, k, ww, k, 3).mean(axis=(1, 3), dtype=np.float64).astype(np.float32)


def items(args):
    with open(args.manifest, encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    for code, row in zip(MANIFEST_CODES, rows):
        yield code, Path(args.samples) / row["file"]
    with open(args.mapping, encoding="utf-8") as f:
        for row in csv.DictReader(f):
            yield row["code"], Path(args.samples) / row["relative_path"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--raw-cli", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--manifest", default="spikes/samples/manifest.csv")
    ap.add_argument("--mapping", default="target/review/g2d/ext/mapping.csv")
    ap.add_argument("--samples", default="spikes/samples")
    args = ap.parse_args()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    env["PATH"] = r"E:\msys64\mingw64\bin;" + env.get("PATH", "")
    for code, raw in items(args):
        if all((out / f"{code}{s}").exists() for s in (".f32", ".json", ".stride.f32", ".stride.json")):
            print(code, "đã có", flush=True)
            continue
        tmp = Path(tempfile.mkdtemp(prefix="g1d17_", dir=os.environ.get("TEMP")))
        try:
            r = subprocess.run([str(Path(args.raw_cli).resolve()), "decode", str(raw), "--out", str(tmp)], env=env, capture_output=True)
            if r.returncode != 0:
                print(code, "LỖI giải mã, mã thoát", r.returncode, flush=True)
                continue
            js = next(tmp.glob("*.json"))
            meta = json.loads(js.read_text(encoding="utf-8"))
            w, h = int(meta["width"]), int(meta["height"])
            data = np.fromfile(next(tmp.glob("*.f32")), dtype="<f4").reshape(h, w, 3)
            small = shrink(data)
            small.astype("<f4").tofile(out / f"{code}.f32")
            # bản lấy mẫu cách k điểm (không trung bình): noise_sigma trên bản này = noise_sigma trên ảnh đầy đủ (cùng lưới k)
            k = max(1, -(-max(w, h) // 1024))
            stride = np.ascontiguousarray(data[::k, ::k])
            stride.astype("<f4").tofile(out / f"{code}.stride.f32")
            (out / f"{code}.stride.json").write_text(json.dumps({"width": stride.shape[1], "height": stride.shape[0]}), encoding="utf-8")
            (out / f"{code}.json").write_text(json.dumps({"width": small.shape[1], "height": small.shape[0]}), encoding="utf-8")
            print(code, f"{w}x{h} -> {small.shape[1]}x{small.shape[0]}", flush=True)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
