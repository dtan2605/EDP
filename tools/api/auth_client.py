"""Đăng nhập quản trị cho các script e2e của `edp-api` (GĐ1d23, FR-047).

Quản trị bị ép bật MFA (TOTP) ở lần đăng nhập đầu trên loopback: helper tự gọi
`/v1/auth/mfa/enroll` + `/v1/auth/mfa/enroll/confirm`, lưu secret vào một tệp dùng chung
(`EDP_E2E_TOTP_FILE`, mặc định trong thư mục tạm) để các tiến trình e2e nối tiếp nhau dùng lại.
Lần đăng nhập sau tự tính mã TOTP; nếu mã rơi vào bước đã dùng (máy chủ chống dùng lại), helper
xin mã của bước kế tiếp (máy chủ nhận cửa sổ ±1 bước).

Chỉ dùng thư viện chuẩn; không in secret hay mã khôi phục ra màn hình.
"""
import hashlib
import json
import os
import tempfile
import time
import urllib.error
import urllib.request

import totp

STEP_SECONDS = totp.STEP_SECONDS


class LoginError(RuntimeError):
    """Không đăng nhập được (kèm mô tả ngắn, không chứa bí mật)."""


def call(base, method, path, body=None, cookie=None, csrf=True, timeout=30):
    """Gọi HTTP; trả `(status, headers, json, text)` như các script e2e hiện có."""
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(base.rstrip("/") + path, data=data, method=method)
    if data is not None:
        req.add_header("Content-Type", "application/json")
    if csrf and method not in ("GET", "HEAD", "OPTIONS"):
        req.add_header("X-EDP-Request", "1")
    if cookie:
        req.add_header("Cookie", f"edp_session={cookie}")
    try:
        r = urllib.request.urlopen(req, timeout=timeout)
        status, headers, raw = r.status, r.headers, r.read()
    except urllib.error.HTTPError as e:
        status, headers, raw = e.code, e.headers, e.read()
    try:
        js = json.loads(raw) if raw else None
    except ValueError:
        js = None
    return status, headers, js, raw.decode("utf-8", "replace")


def cookie_token(headers):
    """Giá trị `edp_session` trong `Set-Cookie` (None nếu không có)."""
    c = headers.get("Set-Cookie", "")
    return c.split(";")[0].split("=", 1)[1] if c.startswith("edp_session=") else None


def _state_path(base, email):
    path = os.environ.get("EDP_E2E_TOTP_FILE")
    if path:
        return path
    digest = hashlib.sha256(f"{base.rstrip('/')}|{email.strip().lower()}".encode()).hexdigest()[:16]
    return os.path.join(tempfile.gettempdir(), f"edp-e2e-{digest}.totp")


def _load(path):
    try:
        with open(path, encoding="utf-8") as fh:
            data = json.load(fh)
        return data if isinstance(data, dict) else {}
    except (OSError, ValueError):
        return {}


def _save(path, data):
    folder = os.path.dirname(os.path.abspath(path))
    os.makedirs(folder, exist_ok=True)
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as fh:
        json.dump(data, fh)
    os.replace(tmp, path)


def _code_after(secret, last_step):
    """Mã cho bước `max(bước hiện tại, last_step + 1)` (máy chủ nhận lệch ±1 bước).

    Nếu bước đó vượt cửa sổ ±1 của máy chủ (trường hợp bước trước đã dùng bước tương lai),
    chờ cho đồng hồ tới nơi thay vì gửi mã chắc chắn bị từ chối.
    """
    step = max(totp.step_at(), int(last_step) + 1)
    while step > totp.step_at() + 1:
        time.sleep(min(STEP_SECONDS, 5))
    return step, totp.code_for_step(secret, step)


def _fail(status, js, what):
    code = (js or {}).get("code", "")
    return LoginError(f"{what}: HTTP {status} {code}".strip())


def login_admin(base, email, password, timeout=30):
    """Đăng nhập quản trị (tự bật MFA lần đầu). Trả `(cookie, headers, body)` của phản hồi mở phiên."""
    status, headers, js, _ = call(base, "POST", "/v1/auth/login", {"email": email, "password": password}, timeout=timeout)
    if status == 200 and cookie_token(headers):
        return cookie_token(headers), headers, js
    if status == 429:
        raise LoginError(f"bị giới hạn tần suất (thử lại sau {headers.get('Retry-After', '?')} giây)")
    if not isinstance(js, dict):
        raise LoginError(f"đăng nhập quản trị: HTTP {status}")
    if js.get("mfa_setup_required"):
        return _enroll(base, js, email, timeout)
    if js.get("mfa_required"):
        return _verify(base, js, email, timeout)
    raise _fail(status, js, "đăng nhập quản trị")


def _enroll(base, js, email, timeout):
    ticket = js["ticket"]
    status, _, body, _ = call(base, "POST", "/v1/auth/mfa/enroll", {"ticket": ticket}, timeout=timeout)
    if status != 200 or not isinstance(body, dict) or not body.get("secret"):
        raise _fail(status, body, "bật MFA (enroll)")
    path = _state_path(base, email)
    secret = body["secret"]
    step, otp = _code_after(secret, 0)
    status, headers, body2, _ = call(base, "POST", "/v1/auth/mfa/enroll/confirm", {"ticket": ticket, "otp": otp}, timeout=timeout)
    if status != 200 or not cookie_token(headers):
        raise _fail(status, body2, "xác nhận MFA (enroll/confirm)")
    _save(path, {"secret": secret, "last_step": step, "recovery_codes": body.get("recovery_codes", [])})
    return cookie_token(headers), headers, body2


def _verify(base, js, email, timeout):
    path = _state_path(base, email)
    state = _load(path)
    secret = state.get("secret")
    if not secret:
        raise LoginError(f"tài khoản đang bật MFA nhưng không có secret trong {path}")
    last = int(state.get("last_step", 0))
    status, headers, body, _ = (0, None, None, None)
    for attempt in range(4):
        step, otp = _code_after(secret, last)
        status, headers, body, _ = call(base, "POST", "/v1/auth/mfa/verify", {"ticket": js["ticket"], "otp": otp}, timeout=timeout)
        if status == 200 and cookie_token(headers):
            state["last_step"] = step
            _save(path, state)
            return cookie_token(headers), headers, body
        code = (body or {}).get("code", "")
        if code == "MFA_LOCKED":
            raise LoginError("MFA bị khóa tạm sau nhiều lần nhập sai")
        if code != "MFA_INVALID" or attempt == 3:
            break
        # Mã bị từ chối: chờ sang bước kế tiếp rồi thử lại (không nâng `last` giả tạo).
        wait = STEP_SECONDS - totp.seconds_into_step() + 0.5
        time.sleep(min(wait, STEP_SECONDS))
    raise _fail(status, body, "xác minh MFA")


def recovery_codes(base, email):
    """Danh sách mã khôi phục đã lưu khi bật MFA (rỗng nếu chưa có)."""
    return list(_load(_state_path(base, email)).get("recovery_codes", []))
