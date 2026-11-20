"""Tái tạo `models/selfie_multiclass_256x256.onnx` từ `.tflite` (spec GĐ2d mục 3.4). Chỉ để minh bạch nguồn gốc; sản phẩm KHÔNG chạy script này.

Cần một venv RIÊNG (không phải `spikes\\.venv`) có `tf2onnx` 1.17.0 và `tensorflow` 2.22.0rc0 (bản ứng viên; ghi ở `models/MODEL.md`).
Dùng: <python của venv riêng> -X utf8 tools/mask/convert_tflite_to_onnx.py <tệp .tflite> <tệp .onnx ra>
In SHA-256 và kích thước của kết quả. Băm có thể khác băm đã ghim (`edp_mask::MODEL_SHA256`) nếu phiên bản công cụ khác: tệp đã ghim là tệp đã kiểm chứng ở spike S-6;
script chỉ cho phép dựng lại và so sánh bằng số (chênh tối đa so với LiteRT), xem `docs/spikes/S-6-results.md`.
"""
import hashlib
import subprocess
import sys
from pathlib import Path

PINNED_SHA256 = "794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470"
TFLITE_SHA256 = "c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0"


def sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    got = sha256(src)
    if got != TFLITE_SHA256:
        sys.exit(f"băm của .tflite không khớp: {got} (kỳ vọng {TFLITE_SHA256})")
    subprocess.run([sys.executable, "-m", "tf2onnx.convert", "--tflite", str(src), "--output", str(dst)], check=True)
    out = sha256(dst)
    print(f"{dst}: {dst.stat().st_size} byte, SHA-256 {out}")
    print("khớp băm đã ghim" if out == PINNED_SHA256 else f"KHÁC băm đã ghim {PINNED_SHA256}: kiểm lại bằng số trước khi thay model (đổi model là đổi MODEL_SHA256 và phiên bản)")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(64)
    main()
