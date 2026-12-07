"""Chạy thật luồng xác thực của `edp-api` qua HTTP (GĐ1d5a, tiêu chí 9). Chỉ dùng thư viện chuẩn của Python; chỉ in số và mã, không in mật khẩu.

Dùng:
  EDP_E2E_ADMIN_PASSWORD=... py -X utf8 tools/api/e2e_auth.py http://127.0.0.1:18080 admin@example.com
Máy chủ phải đang chạy với cơ sở dữ liệu có quản trị `admin@example.com` (tạo bằng ví dụ `e2e_admin`) và mật khẩu đó.
Thoát 0 nếu mọi bước đạt, 1 nếu có bước hỏng.
"""
import json
import os
import sys
import urllib.error
import urllib.request

import auth_client

BASE = sys.argv[1].rstrip("/")
ADMIN = sys.argv[2]
ADMIN_PW = os.environ["EDP_E2E_ADMIN_PASSWORD"]
TEMP_PW = "mat-khau-tam-12345"
NEW_PW = "mat-khau-moi-67890"
WRONG = "sai-mat-khau-lam-day"

results = []


def call(method, path, body=None, cookie=None, csrf=True):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(BASE + path, data=data, method=method)
    if data is not None:
        req.add_header("Content-Type", "application/json")
    if csrf and method not in ("GET", "HEAD", "OPTIONS"):
        req.add_header("X-EDP-Request", "1")
    if cookie:
        req.add_header("Cookie", f"edp_session={cookie}")
    try:
        r = urllib.request.urlopen(req, timeout=30)
        status, headers, raw = r.status, r.headers, r.read()
    except urllib.error.HTTPError as e:
        status, headers, raw = e.code, e.headers, e.read()
    try:
        js = json.loads(raw) if raw else None
    except ValueError:
        js = None
    return status, headers, js, raw.decode("utf-8", "replace")


def token(headers):
    c = headers.get("Set-Cookie", "")
    return c.split(";")[0].split("=", 1)[1] if c.startswith("edp_session=") else None


def check(name, cond, detail=""):
    results.append((name, bool(cond)))
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  [{detail}]"))


def login(email, pw):
    return call("POST", "/v1/auth/login", {"email": email, "password": pw})


s, _, _, _ = call("GET", "/healthz")
check("healthz 200", s == 200, s)
s, _, js, _ = call("GET", "/readyz")
check("readyz 200", s == 200, (s, js))
s, _, js, _ = call("GET", "/v1/auth/me")
check("me khi chưa đăng nhập: 401 AUTH_REQUIRED", s == 401 and js["code"] == "AUTH_REQUIRED", (s, js))
s, _, js, _ = call("POST", "/v1/auth/login", {"email": ADMIN, "password": ADMIN_PW}, csrf=False)
check("đăng nhập thiếu X-EDP-Request: 403 CSRF_HEADER_REQUIRED", s == 403 and js["code"] == "CSRF_HEADER_REQUIRED", (s, js))

s1, _, j1, _ = login(ADMIN, WRONG)
s2, _, j2, _ = login("khong-co@example.com", WRONG)
check("đăng nhập sai và email không tồn tại: cùng 401 AUTH_INVALID, cùng thông điệp", s1 == s2 == 401 and j1["code"] == j2["code"] == "AUTH_INVALID" and j1["message"] == j2["message"], (j1, j2))
check("lỗi có request_id", bool(j1.get("request_id")), j1)

s0, _, j0, _ = login(ADMIN, ADMIN_PW)
check("quản trị đăng nhập: MFA bắt buộc (enroll lần đầu hoặc verify)", s0 == 200 and bool(j0.get("mfa_setup_required") or j0.get("mfa_required")), (s0, j0))

# GĐ1d23: helper tự bật MFA lần đầu và tính TOTP; secret lưu trong tệp EDP_E2E_TOTP_FILE.
try:
    admin_tok, h, js = auth_client.login_admin(BASE, ADMIN, ADMIN_PW)
    s = 200
except auth_client.LoginError as e:
    admin_tok, h, js, s = None, None, None, str(e)
cookie_hdr = h.get("Set-Cookie", "") if h else ""
check("quản trị đăng nhập qua MFA: 200 và cookie HttpOnly, SameSite=Strict", s == 200 and admin_tok and "HttpOnly" in cookie_hdr and "SameSite=Strict" in cookie_hdr, (s, cookie_hdr[:20]))
check("quản trị là is_admin, không phải đổi mật khẩu, đã bật MFA", bool(js) and js["is_admin"] is True and js["must_change_password"] is False and js["mfa_enabled"] is True, js)

s, _, js, _ = call("POST", "/v1/admin/users", {"email": "an@example.com", "temp_password": TEMP_PW}, admin_tok)
check("quản trị tạo người dùng: 201", s == 201 and js["must_change_password"] is True, (s, js))
s, _, js, _ = call("POST", "/v1/admin/users", {"email": "AN@example.com", "temp_password": TEMP_PW}, admin_tok)
check("email trùng: 409 EMAIL_EXISTS", s == 409 and js["code"] == "EMAIL_EXISTS", (s, js))

s, h, js, _ = login("an@example.com", TEMP_PW)
user_tok = token(h)
check("người dùng đăng nhập bằng mật khẩu tạm: must_change_password", s == 200 and js["must_change_password"] is True, (s, js))
s, _, js, _ = call("GET", "/v1/admin/users", cookie=user_tok)
check("mật khẩu tạm: bị chặn 403 PASSWORD_CHANGE_REQUIRED", s == 403 and js["code"] == "PASSWORD_CHANGE_REQUIRED", (s, js))
s, _, js, _ = call("POST", "/v1/auth/password", {"current": TEMP_PW, "new": "ngan"}, user_tok)
check("mật khẩu mới quá ngắn: 422 PASSWORD_TOO_WEAK", s == 422 and js["code"] == "PASSWORD_TOO_WEAK", (s, js))
s, _, _, _ = call("POST", "/v1/auth/password", {"current": TEMP_PW, "new": NEW_PW}, user_tok)
check("đổi mật khẩu: 204", s == 204, s)
s, _, js, _ = call("GET", "/v1/admin/users", cookie=user_tok)
check("người thường vào /v1/admin: 403 FORBIDDEN", s == 403 and js["code"] == "FORBIDDEN", (s, js))

s, _, js, _ = call("GET", "/v1/admin/users", cookie=admin_tok)
uid = next((u["id"] for u in js["items"] if u["email"] == "an@example.com"), None) if s == 200 else None
check("quản trị liệt kê người dùng, không có băm mật khẩu", s == 200 and uid and "password_hash" not in json.dumps(js) and "argon2" not in json.dumps(js), s)
s, _, _, _ = call("POST", f"/v1/admin/users/{uid}/lock", {}, admin_tok)
check("quản trị khóa người dùng: 204", s == 204, s)
s, _, _, _ = call("GET", "/v1/auth/me", cookie=user_tok)
check("phiên của người bị khóa bị thu hồi: 401", s == 401, s)
s, _, js, _ = login("an@example.com", NEW_PW)
check("người bị khóa không đăng nhập được: 401 AUTH_INVALID", s == 401 and js["code"] == "AUTH_INVALID", (s, js))
s, _, _, _ = call("POST", f"/v1/admin/users/{uid}/unlock", {}, admin_tok)
s2, _, _, _ = login("an@example.com", NEW_PW)
check("mở khóa rồi đăng nhập lại được", s == 204 and s2 == 200, (s, s2))

s, _, js, _ = call("POST", "/v1/admin/users", {"email": "khoa@example.com", "temp_password": TEMP_PW}, admin_tok)
codes = [login("khoa@example.com", WRONG)[0] for _ in range(5)]
s_right, _, _, _ = login("khoa@example.com", TEMP_PW)
check("5 lần sai rồi đúng mật khẩu: vẫn 401 (khóa tạm)", codes == [401] * 5 and s_right == 401, (codes, s_right))

s, _, js, _ = call("GET", "/v1/admin/audit?limit=1000", cookie=admin_tok)
acts = {i["action"] for i in js["items"]} if s == 200 else set()
need = {"login", "login_failed", "account_create", "password_change", "account_lock", "account_unlock", "mfa_enroll"}
blob = json.dumps(js)
recovery = auth_client.recovery_codes(BASE, ADMIN)
check(
    "nhật ký có đủ hành động, không có mật khẩu, băm hay mã khôi phục",
    s == 200 and need <= acts and not any(p in blob for p in (ADMIN_PW, TEMP_PW, NEW_PW, WRONG, "argon2", *recovery)),
    (acts, need - acts),
)

s, h, _, _ = call("POST", "/v1/auth/logout", {}, admin_tok)
check("đăng xuất: 204 và xóa cookie", s == 204 and "Max-Age=0" in h.get("Set-Cookie", ""), s)
s, _, _, _ = call("GET", "/v1/auth/me", cookie=admin_tok)
check("sau đăng xuất: 401", s == 401, s)

bad = [n for n, ok in results if not ok]
print(f"{len(results) - len(bad)}/{len(results)} bước đạt")
sys.exit(1 if bad else 0)
