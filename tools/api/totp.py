"""TOTP (RFC 6238) bằng thư viện chuẩn, khớp tham số của `edp-api` (GĐ1d23, FR-047).

`edp-api` dùng `totp-rs` với SHA-1, 6 chữ số, bước 30 giây, cửa sổ ±1 bước (`mfa.rs`).
Module này chỉ để các script e2e tự tính mã từ secret base32; không dùng trong sản phẩm.

Dùng:
  py -X utf8 tools/api/totp.py <secret-base32> [giây-kể-từ-epoch]
"""
import base64
import hashlib
import hmac
import struct
import sys
import time

STEP_SECONDS = 30
DIGITS = 6


def decode_secret(secret_b32):
    """Base32 (không phân biệt hoa thường, chấp nhận thiếu đệm) -> bytes."""
    s = secret_b32.strip().replace(" ", "").upper()
    s += "=" * (-len(s) % 8)
    return base64.b32decode(s)


def step_at(when=None):
    """Bước thời gian (số nguyên) tại thời điểm `when` (mặc định bây giờ)."""
    return int((time.time() if when is None else when) // STEP_SECONDS)


def code_for_step(secret_b32, step):
    """Mã 6 chữ số cho một bước cụ thể."""
    msg = struct.pack(">Q", int(step))
    digest = hmac.new(decode_secret(secret_b32), msg, hashlib.sha1).digest()
    offset = digest[-1] & 0x0F
    binary = struct.unpack(">I", digest[offset : offset + 4])[0] & 0x7FFFFFFF
    return f"{binary % (10 ** DIGITS):0{DIGITS}d}"


def code_at(secret_b32, when=None):
    """Mã 6 chữ số tại thời điểm `when`."""
    return code_for_step(secret_b32, step_at(when))


def seconds_into_step(when=None):
    """Số giây đã trôi trong bước hiện tại (0..29)."""
    t = time.time() if when is None else when
    return t - (t // STEP_SECONDS) * STEP_SECONDS


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("dùng: totp.py <secret-base32> [giây-kể-từ-epoch]", file=sys.stderr)
        sys.exit(64)
    when = float(sys.argv[2]) if len(sys.argv) > 2 else None
    print(code_at(sys.argv[1], when))
