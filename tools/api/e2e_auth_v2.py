"""Chạy thật luồng xác thực v2 của `edp-api` qua HTTP (GĐ1d23, CR-008, tiêu chí 2 và 5).

Bao: lời mời (không cấu hình SMTP), nhận lời mời, MFA TOTP + mã khôi phục, JWT cho client
ngoài (cấp, xoay vòng, phát hiện dùng lại, thu hồi), giới hạn tần suất lớp `auth` (429),
nhật ký có `request_id`/`result` và không lộ bí mật. Chỉ dùng thư viện chuẩn của Python.

Dùng:
  EDP_E2E_ADMIN_PASSWORD=... EDP_E2E_TOTP_FILE=<tệp secret quản trị> \
    py -X utf8 tools/api/e2e_auth_v2.py http://127.0.0.1:18080 admin@example.com
Biến EDP_E2E_LOG (tùy chọn): ghi thêm kết quả ra tệp UTF-8.
Máy chủ phải chạy trên loopback với `EDP_JWT_KEY` và `EDP_MFA_KEY` đã đặt (chạy thử:
`tools/api/run_e2e_ingest.ps1`). Thoát 0 nếu mọi bước đạt.

Ghi chú về giới hạn tần suất: lớp `auth` là 20 lần/phút/IP. Script tự chờ sang cửa sổ 60 giây
kế tiếp khi đã dùng gần hết hạn mức, và dành hẳn một cửa sổ riêng cho phép thử 429.
"""
import json
import os
import sys
import time
import urllib.error
import urllib.request

import auth_client
import totp

BASE = sys.argv[1].rstrip("/")
ADMIN = sys.argv[2]
ADMIN_PW = os.environ["EDP_E2E_ADMIN_PASSWORD"]
LOG = os.environ.get("EDP_E2E_LOG")

PW = "mat-khau-v2-123456"
WEAK = "ngan"
results = []

# Đếm các yêu cầu thuộc lớp `auth` (20/phút/IP) để không tự đẩy mình vào 429.
AUTH_USED = 0
AUTH_MARGIN = 16


def out(s):
    print(s)
    if LOG:
        with open(LOG, "a", encoding="utf-8") as fh:
            fh.write(s + "\n")


def check(name, cond, detail=""):
    results.append(bool(cond))
    out(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  [{detail}]"))


def call(method, path, body=None, cookie=None, bearer=None, csrf=True, timeout=30):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(BASE + path, data=data, method=method)
    if data is not None:
        req.add_header("Content-Type", "application/json")
    if csrf and method not in ("GET", "HEAD", "OPTIONS"):
        req.add_header("X-EDP-Request", "1")
    if cookie:
        req.add_header("Cookie", f"edp_session={cookie}")
    if bearer:
        req.add_header("Authorization", f"Bearer {bearer}")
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


def new_window():
    """Chờ sang cửa sổ 60 giây kế tiếp (máy chủ và script cùng đồng hồ máy)."""
    wait = 60 - (time.time() % 60) + 1.0
    out(f"... chờ {wait:.0f} giây sang cửa sổ giới hạn tần suất mới")
    time.sleep(wait)


def auth(method, path, body=None, cookie=None):
    """Yêu cầu thuộc lớp `auth`; tự chờ cửa sổ mới khi gần hết hạn mức."""
    global AUTH_USED
    if AUTH_USED >= AUTH_MARGIN:
        new_window()
        AUTH_USED = 0
    AUTH_USED += 1
    return call(method, path, body, cookie)


def cookie_token(headers):
    return auth_client.cookie_token(headers)


def code_after(secret, last):
    """Mã cho bước `max(bước hiện tại, last + 1)`; máy chủ nhận lệch ±1 bước."""
    step = max(totp.step_at(), int(last) + 1)
    while step > totp.step_at() + 1:
        time.sleep(min(totp.STEP_SECONDS, 5))
    return step, totp.code_for_step(secret, step)


# ----- mở đầu: môi trường -----
s, _, _, _ = call("GET", "/healthz")
check("healthz 200", s == 200, s)
s, _, js, _ = call("GET", "/readyz")
check("readyz 200", s == 200, (s, js))

# ----- quản trị đăng nhập qua MFA (cửa sổ sạch) -----
new_window()
try:
    adm, _, _ = auth_client.login_admin(BASE, ADMIN, ADMIN_PW)
    s = 200
except auth_client.LoginError as e:
    adm, s = None, str(e)
AUTH_USED = 2  # login + mfa/verify (dư một chút nếu helper thử lại)
check("quản trị đăng nhập qua MFA: 200 + cookie", s == 200 and bool(adm), s)
if not adm:
    out(f"{sum(results)}/{len(results)} bước đạt")
    sys.exit(1)

# ----- lời mời -----
INV1 = f"invite-a-{int(time.time())}@example.com"
s, h, js, _ = auth("POST", "/v1/admin/invites", {"email": INV1}, cookie=adm)
inv1_id = js.get("id") if isinstance(js, dict) else None
invite_req_id = h.get("x-request-id")
link1 = js.get("link", "") if isinstance(js, dict) else ""
token1 = link1.rsplit("#", 1)[-1] if "#" in link1 else ""
smtp_configured = bool(os.environ.get("EDP_SMTP_URL"))
check(
    "phát lời mời: 201, liên kết dạng /register#<mã 43 ký tự>, không lộ mã trong URL phía máy chủ",
    s == 201
    and inv1_id
    and "/register#" in link1
    and len(token1) == 43
    and js.get("email") == INV1
    and bool(js.get("expires_at"))
    and (js.get("email_sent") is True if smtp_configured else js.get("email_sent") is False),
    (s, js),
)

s, _, js, _ = call("GET", "/v1/admin/invites", cookie=adm)
row = next((i for i in js.get("items", []) if i.get("id") == inv1_id), None) if s == 200 else None
check(
    "danh sách lời mời: có lời mời vừa phát, trạng thái pending",
    s == 200 and row is not None and row.get("status") == "pending" and row.get("email") == INV1,
    (s, row),
)

s, _, js, _ = auth("POST", "/v1/admin/invites", {"email": ADMIN}, cookie=adm)
check("lời mời cho email đã có tài khoản: 409 EMAIL_EXISTS", s == 409 and js.get("code") == "EMAIL_EXISTS", (s, js))

s, _, js, _ = auth("POST", "/v1/auth/register", {"token": token1, "password": WEAK})
check("nhận lời mời với mật khẩu yếu: 422 PASSWORD_TOO_WEAK", s == 422 and js.get("code") == "PASSWORD_TOO_WEAK", (s, js))

s, h, js, _ = auth("POST", "/v1/auth/register", {"token": token1, "password": PW})
user = cookie_token(h)
uid = js.get("id") if isinstance(js, dict) else None
check(
    "nhận lời mời: 200, mở phiên, đúng email, chưa bật MFA",
    s == 200 and bool(user) and js.get("email") == INV1 and js.get("mfa_enabled") is False and js.get("is_admin") is False,
    (s, js),
)
s, _, js, _ = call("GET", "/v1/admin/invites", cookie=user)
check("người thường vào danh sách lời mời: 403 FORBIDDEN", s == 403 and js.get("code") == "FORBIDDEN", (s, js))

s, _, js, _ = auth("POST", "/v1/auth/register", {"token": token1, "password": PW})
check("dùng lại lời mời: 422 INVITE_INVALID", s == 422 and js.get("code") == "INVITE_INVALID", (s, js))

INV2 = f"invite-b-{int(time.time())}@example.com"
s, _, js, _ = auth("POST", "/v1/admin/invites", {"email": INV2}, cookie=adm)
inv2_id = js.get("id") if isinstance(js, dict) else None
link2 = js.get("link", "") if isinstance(js, dict) else ""
token2 = link2.rsplit("#", 1)[-1] if "#" in link2 else ""
check("phát lời mời thứ hai: 201", s == 201 and inv2_id, (s, js))
s, _, _, _ = call("DELETE", f"/v1/admin/invites/{inv2_id}", cookie=adm)
check("thu hồi lời mời: 204", s == 204, s)
s, _, js, _ = auth("POST", "/v1/auth/register", {"token": token2, "password": PW})
check("nhận lời mời đã thu hồi: 422 INVITE_INVALID", s == 422 and js.get("code") == "INVITE_INVALID", (s, js))
s, _, _, _ = call("DELETE", f"/v1/admin/invites/{inv2_id}", cookie=adm)
check("thu hồi lời mời lần hai: 404", s == 404, s)

# ----- JWT cho client ngoài (làm trước khi bật MFA cho người dùng) -----
s, _, js, _ = auth("POST", "/v1/auth/token", {"email": INV1, "password": PW})
pair1 = js if isinstance(js, dict) else {}
check(
    "cấp JWT: 200, Bearer, access và refresh còn hạn",
    s == 200
    and pair1.get("token_type") == "Bearer"
    and pair1.get("access_token")
    and pair1.get("refresh_token")
    and pair1.get("expires_in", 0) > 0
    and pair1.get("refresh_expires_in", 0) > pair1.get("expires_in", 0),
    (s, js),
)
s, _, js, _ = call("GET", "/v1/auth/me", bearer=pair1.get("access_token"))
check("gọi /v1/auth/me bằng Bearer: 200 đúng người dùng", s == 200 and js.get("email") == INV1, (s, js))
s, _, js, _ = call("GET", "/v1/auth/me", bearer="khong-phai-jwt")
check("Bearer rác: 401 TOKEN_INVALID", s == 401 and js.get("code") == "TOKEN_INVALID", (s, js))

s, _, js, _ = auth("POST", "/v1/auth/token/refresh", {"refresh_token": pair1.get("refresh_token")})
pair2 = js if isinstance(js, dict) else {}
check("xoay vòng refresh: 200, cặp mới", s == 200 and pair2.get("access_token") and pair2.get("refresh_token") and pair2.get("refresh_token") != pair1.get("refresh_token"), (s, js))

s, _, js, _ = auth("POST", "/v1/auth/token/refresh", {"refresh_token": pair1.get("refresh_token")})
check("dùng lại refresh cũ: 401 TOKEN_REUSED", s == 401 and js.get("code") == "TOKEN_REUSED", (s, js))
s, _, js, _ = call("GET", "/v1/auth/me", bearer=pair2.get("access_token"))
check("dùng lại refresh thu hồi cả họ: access mới bị 401", s == 401, (s, js))

s, _, js, _ = auth("POST", "/v1/auth/token", {"email": INV1, "password": PW})
pair3 = js if isinstance(js, dict) else {}
check("cấp lại JWT sau khi họ bị thu hồi: 200", s == 200 and pair3.get("access_token"), (s, js))
s, _, _, _ = auth("POST", "/v1/auth/token/revoke", {"refresh_token": pair3.get("refresh_token")})
check("thu hồi refresh: 204", s == 204, s)
s, _, js, _ = call("GET", "/v1/auth/me", bearer=pair3.get("access_token"))
check("thu hồi refresh làm access cũ 401", s == 401, (s, js))
s, _, _, _ = auth("POST", "/v1/auth/token/revoke", {"refresh_token": "khong-ton-tai"})
check("thu hồi refresh không tồn tại: vẫn 204", s == 204, s)

# ----- MFA cho người dùng thường (tự bật bằng phiên) -----
s, _, js, _ = auth("POST", "/v1/auth/mfa/enroll", {}, cookie=user)
secret = js.get("secret") if isinstance(js, dict) else None
codes = js.get("recovery_codes", []) if isinstance(js, dict) else []
check(
    "bật MFA bằng phiên: 200, secret, otpauth, 10 mã khôi phục duy nhất",
    s == 200
    and bool(secret)
    and str(js.get("otpauth_url", "")).startswith("otpauth://totp/")
    and len(codes) == 10
    and len(set(codes)) == 10
    and all(len(c) == 11 and c[5] == "-" for c in codes),
    (s, js),
)
# Tính mã ngay trước khi gửi: `auth()` có thể chờ sang cửa sổ giới hạn tần suất mới.
if AUTH_USED >= AUTH_MARGIN:
    new_window()
    AUTH_USED = 0
step, otp = code_after(secret, 0)
s, h, js, _ = auth("POST", "/v1/auth/mfa/enroll/confirm", {"otp": otp}, cookie=user)
check("xác nhận MFA: 200, mở phiên, mfa_enabled", s == 200 and bool(cookie_token(h)) and js.get("mfa_enabled") is True, (s, js))
last_step = step

s, _, js, _ = auth("POST", "/v1/auth/mfa/enroll/confirm", {"otp": otp}, cookie=user)
check("xác nhận MFA lần hai khi đã bật: 401 MFA_INVALID", s == 401 and js.get("code") == "MFA_INVALID", (s, js))

s, h, js, _ = auth("POST", "/v1/auth/login", {"email": INV1, "password": PW})
ticket = js.get("ticket") if isinstance(js, dict) else None
check(
    "đăng nhập khi đã bật MFA: 200 mfa_required + vé, KHÔNG đặt cookie",
    s == 200 and js.get("mfa_required") is True and bool(ticket) and js.get("expires_in", 0) > 0 and not cookie_token(h),
    (s, js),
)
step, otp = code_after(secret, last_step)
s, h, js, _ = auth("POST", "/v1/auth/mfa/verify", {"ticket": ticket, "otp": otp})
check("xác minh TOTP: 200, mở phiên", s == 200 and bool(cookie_token(h)) and js.get("email") == INV1, (s, js))
last_step = step

s, _, js, _ = auth("POST", "/v1/auth/mfa/verify", {"ticket": ticket, "otp": otp})
check("dùng lại vé MFA: 401 MFA_TICKET_INVALID", s == 401 and js.get("code") == "MFA_TICKET_INVALID", (s, js))

s, _, js, _ = auth("POST", "/v1/auth/login", {"email": INV1, "password": PW})
ticket2 = js.get("ticket") if isinstance(js, dict) else None
s, h, js, _ = auth("POST", "/v1/auth/mfa/verify", {"ticket": ticket2, "otp": codes[0]})
check("mã khôi phục: 200, mở phiên", s == 200 and bool(cookie_token(h)), (s, js))

s, _, js, _ = auth("POST", "/v1/auth/login", {"email": INV1, "password": PW})
ticket3 = js.get("ticket") if isinstance(js, dict) else None
s, _, js, _ = auth("POST", "/v1/auth/mfa/verify", {"ticket": ticket3, "otp": codes[0]})
check("dùng lại mã khôi phục: 401 MFA_INVALID", s == 401 and js.get("code") == "MFA_INVALID", (s, js))

# ----- quản trị đặt lại MFA -----
s, _, js, _ = call("GET", "/v1/admin/users", cookie=adm)
target = next((u for u in js.get("items", []) if u.get("id") == uid), None) if s == 200 else None
check("quản trị thấy người dùng có mfa_enabled", s == 200 and target is not None and target.get("mfa_enabled") is True, (s, target))
s, _, _, _ = call("POST", f"/v1/admin/users/{uid}/mfa-reset", {}, cookie=adm)
check("quản trị đặt lại MFA người khác: 204", s == 204, s)
s, _, js, _ = auth("POST", "/v1/auth/login", {"email": INV1, "password": PW})
check("sau khi đặt lại MFA: đăng nhập trực tiếp 200, mfa_enabled false", s == 200 and js.get("mfa_enabled") is False and not js.get("mfa_required"), (s, js))

s, _, js, _ = call("GET", "/v1/auth/me", cookie=adm)
admin_id = js.get("id") if isinstance(js, dict) else None
s, _, js, _ = call("POST", f"/v1/admin/users/{admin_id}/mfa-reset", {}, cookie=adm)
check("quản trị tự đặt lại MFA của mình: 409 CANNOT_RESET_SELF_MFA", s == 409 and js.get("code") == "CANNOT_RESET_SELF_MFA", (s, js))

# ----- nhật ký -----
s, _, js, _ = call("GET", "/v1/admin/audit?limit=1000", cookie=adm)
items = js.get("items", []) if s == 200 else []
acts = {i.get("action") for i in items}
need = {
    "login",
    "invite_create",
    "invite_accept",
    "invite_revoke",
    "mfa_enroll_start",
    "mfa_enroll",
    "mfa_verify_failed",
    "mfa_reset",
    "token_issue",
    "token_refresh",
    "token_revoke",
}
row = next((i for i in items if i.get("action") == "invite_create" and i.get("target_id") == inv1_id), None)
check("nhật ký có đủ hành động auth v2", s == 200 and need <= acts, (sorted(acts), sorted(need - acts)))
check(
    "nhật ký gắn request_id và result",
    row is not None and row.get("request_id") == invite_req_id and row.get("result") == "ok",
    (row, invite_req_id),
)

# ----- giới hạn tần suất lớp auth: cửa sổ riêng -----
new_window()
codes_status = []
last = None
for i in range(21):
    s, h, js, _ = call("POST", "/v1/auth/login", {"email": f"khong-{i}-{int(time.time())}@example.com", "password": "sai-mat-khau-du-dai"})
    codes_status.append(s)
    last = (s, h, js)
retry = last[1].get("Retry-After") if last else None
check("lớp auth: 20 lần đầu 401, lần thứ 21 trả 429", codes_status[:20] == [401] * 20 and codes_status[20] == 429, codes_status[-3:])
check(
    "429 có mã RATE_LIMITED và Retry-After trong 1..60 giây",
    last is not None and last[2] is not None and last[2].get("code") == "RATE_LIMITED" and retry is not None and 1 <= int(retry) <= 60,
    (last[0], retry, last[2]),
)

# ----- không lộ bí mật trong nhật ký (đọc lại sau khi có rate_limited) -----
s, _, js, _ = call("GET", "/v1/admin/audit?limit=1000", cookie=adm)
acts2 = {i.get("action") for i in js.get("items", [])} if s == 200 else set()
check("nhật ký có rate_limited sau khi bị chặn", s == 200 and "rate_limited" in acts2, (s, sorted(acts2)))
blob = json.dumps(js)
secrets = [ADMIN_PW, PW, WEAK, secret, *codes, token1, token2, pair1.get("access_token"), pair1.get("refresh_token"), pair2.get("access_token"), pair2.get("refresh_token"), pair3.get("access_token"), pair3.get("refresh_token")]
leaked = [x for x in secrets if x and x in blob]
has_ip = "127.0.0.1" in blob
fields = all({"request_id", "result", "action", "created_at"} <= set(i) for i in js.get("items", [])) if s == 200 else False
check(
    "nhật ký không có mật khẩu, secret TOTP, mã khôi phục, mã lời mời hay token; không có IP",
    s == 200 and not leaked and not has_ip and fields,
    (s, len(leaked), has_ip, fields),
)

bad = [i for i, ok in enumerate(results) if not ok]
out(f"{len(results) - len(bad)}/{len(results)} bước đạt")
sys.exit(1 if bad else 0)
