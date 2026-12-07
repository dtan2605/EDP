"""Chạy thật luồng tải RAW và ingest của `edp-api` qua HTTP (GĐ1d5b, tiêu chí 11). Chỉ in số, mã và kích thước: KHÔNG in tên hay đường dẫn tệp.

Dùng:
  EDP_E2E_ADMIN_PASSWORD=... EDP_E2E_DB=<đường dẫn edp.sqlite của máy chủ thử> EDP_E2E_DATA=<thư mục dữ liệu của máy chủ thử> \
    py -X utf8 tools/api/e2e_ingest.py http://127.0.0.1:18080 admin@example.com <tệp danh sách>
`tệp danh sách`: mỗi dòng một đường dẫn tệp RAW (script không in đường dẫn). Máy chủ thử phải đang chạy với quản trị `admin@example.com`.
Thoát 0 nếu mọi bước đạt. Biến EDP_E2E_LOG (tùy chọn): ghi thêm kết quả ra tệp UTF-8.
"""
import json
import os
import random
import sqlite3
import statistics
import struct
import sys
import time
import urllib.error
import urllib.request
from io import BytesIO
from pathlib import Path

from PIL import Image

import auth_client

BASE = sys.argv[1].rstrip("/")
ADMIN = sys.argv[2]
LIST = Path(sys.argv[3])
ADMIN_PW = os.environ["EDP_E2E_ADMIN_PASSWORD"]
DB = os.environ["EDP_E2E_DB"]
DATA = Path(os.environ["EDP_E2E_DATA"])
TEMP_PW = "mat-khau-tam-12345"
NEW_PW = "mat-khau-moi-67890"
BATCH = 2  # nhỏ để không nạp nhiều trăm MB vào bộ nhớ của máy thử

results = []
LOG = os.environ.get("EDP_E2E_LOG")


def out(s):
    print(s)
    if LOG:
        with open(LOG, "a", encoding="utf-8") as fh:
            fh.write(s + "\n")


def check(name, cond, detail=""):
    results.append(bool(cond))
    out(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  [{detail}]"))


def call(method, path, body=None, cookie=None, raw=None, ctype=None):
    data = raw if raw is not None else (json.dumps(body).encode() if body is not None else None)
    req = urllib.request.Request(BASE + path, data=data, method=method)
    if data is not None:
        req.add_header("Content-Type", ctype or "application/json")
    if method not in ("GET", "HEAD", "OPTIONS"):
        req.add_header("X-EDP-Request", "1")
    if cookie:
        req.add_header("Cookie", f"edp_session={cookie}")
    try:
        r = urllib.request.urlopen(req, timeout=600)
        status, headers, out = r.status, r.headers, r.read()
    except urllib.error.HTTPError as e:
        status, headers, out = e.code, e.headers, e.read()
    try:
        js = json.loads(out) if out and headers.get("Content-Type", "").startswith("application/json") else None
    except ValueError:
        js = None
    return status, headers, js, out


def token(headers):
    c = headers.get("Set-Cookie", "")
    return c.split(";")[0].split("=", 1)[1] if c.startswith("edp_session=") else None


def multipart(files):
    boundary = "----edp" + "%012x" % random.getrandbits(48)
    parts = []
    for i, data in enumerate(files):
        parts.append(f'--{boundary}\r\nContent-Disposition: form-data; name="file"; filename="f{i}.raw"\r\nContent-Type: application/octet-stream\r\n\r\n'.encode())
        parts.append(data)
        parts.append(b"\r\n")
    parts.append(f"--{boundary}--\r\n".encode())
    return f"multipart/form-data; boundary={boundary}", b"".join(parts)


def upload(cookie, files):
    ctype, body = multipart(files)
    s, _, js, _ = call("POST", "/v1/images", raw=body, cookie=cookie, ctype=ctype)
    return s, js


# ----- tài khoản thử -----
# GĐ1d23: quản trị bị ép bật MFA; helper tự enroll/verify (secret ở EDP_E2E_TOTP_FILE).
try:
    adm, _, _ = auth_client.login_admin(BASE, ADMIN, ADMIN_PW)
    s = 200
except auth_client.LoginError as e:
    adm, s = None, str(e)
check("quản trị đăng nhập (qua MFA)", s == 200 and adm, s)
email = f"e2e{random.getrandbits(32):08x}@example.com"
s, _, _, _ = call("POST", "/v1/admin/users", {"email": email, "temp_password": TEMP_PW}, adm)
s2, h, _, _ = call("POST", "/v1/auth/login", {"email": email, "password": TEMP_PW})
tok = token(h)
s3, _, _, _ = call("POST", "/v1/auth/password", {"current": TEMP_PW, "new": NEW_PW}, tok)
check("tạo người dùng thử, đăng nhập, đổi mật khẩu tạm", s == 201 and s2 == 200 and s3 == 204, (s, s2, s3))

# ----- tải lên 10 ảnh -----
paths = [Path(l.strip()) for l in LIST.read_text(encoding="utf-8").splitlines() if l.strip()]
t0 = time.time()
items = []
for i in range(0, len(paths), BATCH):
    batch = [q.read_bytes() for q in paths[i : i + BATCH]]
    s, js = upload(tok, batch)
    check(f"tải lên lô {i // BATCH + 1} ({len(batch)} tệp): 202", s == 202 and js and len(js["items"]) == len(batch), s)
    items += js["items"]
    del batch
accepted = [it for it in items if "image" in it]
check(f"cả {len(paths)} tệp được nhận", len(accepted) == len(paths), [it.get("error", {}).get("code") for it in items if "error" in it])
for it in accepted:
    assert it["image"]["status"] in ("queued", "processing", "ready"), it["image"]["status"]

# ----- chờ xử lý, ghi thời gian -----
pending = {it["image"]["id"]: i for i, it in enumerate(accepted)}
ready_at = {}
deadline = time.time() + 1500
while pending and time.time() < deadline:
    for iid in list(pending):
        s, _, js, _ = call("GET", f"/v1/images/{iid}", cookie=tok)
        if js["status"] in ("ready", "failed"):
            ready_at[iid] = (js, time.time() - t0)
            del pending[iid]
    time.sleep(1)
check("mọi ảnh ra trạng thái cuối trước hạn 1500 giây", not pending, len(pending))
# người dùng gặp RAW_DECODE_LIMIT thì bấm thử lại (FR-007): tối đa 2 lần mỗi ảnh; ghi số lần cần thử lại
retried = 0
for iid, (js, _) in list(ready_at.items()):
    for _attempt in range(2):
        if not (js["status"] == "failed" and js["error"]["code"] == "RAW_DECODE_LIMIT"):
            break
        call("POST", f"/v1/images/{iid}/retry", {}, tok)
        retried += 1
        for _ in range(300):
            _, _, js, _ = call("GET", f"/v1/images/{iid}", cookie=tok)
            if js["status"] in ("ready", "failed"):
                break
            time.sleep(1)
        ready_at[iid] = (js, time.time() - t0)
out(f"  số lần phải thử lại vì RAW_DECODE_LIMIT: {retried}")
statuses = [v[0]["status"] for v in ready_at.values()]
check("mọi ảnh ready", statuses.count("ready") == len(accepted), [v[0].get("error") for v in ready_at.values() if v[0]["status"] != "ready"])
out(f"  thời gian từ lúc bắt đầu tải đến khi ready (giây): " + ", ".join(f"{t:.0f}" for _, t in sorted(ready_at.values(), key=lambda x: x[1])))

# ----- proxy và thumbnail -----
bad_proxy = bad_thumb = 0
first_detail = None
makes = set()
for iid, (js, _) in ready_at.items():
    if js["status"] != "ready":
        continue
    makes.add(js["make"])
    s, h, _, body = call("GET", f"/v1/images/{iid}/proxy", cookie=tok)
    ok = s == 200 and body[:8] == b"EDPPROXY"
    if ok:
        ver, w, hgt, ch, dt, ws = struct.unpack("<6I", body[8:32])
        ok = (ver, ch, dt, ws) == (1, 3, 1, 1) and len(body) == 32 + w * hgt * 3 * 2 and max(w, hgt) == min(1800, max(js["width"], js["height"])) and (w > hgt) == (js["width"] > js["height"])
    s2, h2, _, t = call("GET", f"/v1/images/{iid}/thumbnail", cookie=tok)
    detail = None
    try:
        im = Image.open(BytesIO(t))
        exif = dict(im.getexif())
        # EXIF tối thiểu của bộ mã hóa (ColorSpace...) được phép; cấm GPS (34853), hãng (271), model (272), số seri thân máy (42033), thời gian chụp
        personal = [k for k in exif if k in (34853, 271, 272, 42033, 306, 36867, 36868)]
        ok2 = s2 == 200 and im.format == "WEBP" and max(im.size) == 320 and (im.size[0] > im.size[1]) == (js["width"] > js["height"]) and not personal
        if not ok2:
            detail = {"status": s2, "format": im.format, "size": im.size, "image": (js["width"], js["height"]), "exif_tags": sorted(exif), "personal": personal}
    except Exception as e:
        ok2, detail = False, {"exception": type(e).__name__}
    if not ok2 and first_detail is None:
        first_detail = detail
    bad_proxy += not ok
    bad_thumb += not ok2
check("proxy (định dạng, kích thước, hướng) đúng cho mọi ảnh ready", bad_proxy == 0, bad_proxy)
check("thumbnail (WebP, cạnh dài 320 px, hướng, không có GPS, hãng, model, số seri, thời gian chụp) đúng cho mọi ảnh ready", bad_thumb == 0, (bad_thumb, first_detail))
out(f"  hãng máy gặp: {len(makes)} ({', '.join(sorted(makes))})")

# ----- số đo từ cơ sở dữ liệu máy chủ thử -----
con = sqlite3.connect(f"file:{DB}?mode=ro", uri=True)
rows = [json.loads(r[0]) for r in con.execute("select result_json from job where status='done' and result_json is not null")]
con.close()
if rows:
    el = [r["elapsed_ms"] for r in rows]
    dec = [r["decode_ms"] for r in rows]
    peak = [r["peak_memory_bytes"] / 2**20 for r in rows]
    out(f"  ingest ({len(rows)} job): tổng {min(el)}..{statistics.median(el):.0f}..{max(el)} ms (nhỏ nhất, trung vị, lớn nhất); giải mã {min(dec)}..{statistics.median(dec):.0f}..{max(dec)} ms; bộ nhớ đỉnh lớn nhất {max(peak):.0f} MiB")
check("mọi job ingest có số đo", len(rows) == statuses.count("ready"), len(rows))

# ----- ảnh lỗi và thử lại -----
with open(paths[0], "rb") as fh:
    cut = bytearray(fh.read(200000))
cut[:4] = b"II*\0"
s, js = upload(tok, [bytes(cut)])
bid = js["items"][0]["image"]["id"]
for _ in range(120):
    _, _, st, _ = call("GET", f"/v1/images/{bid}", cookie=tok)
    if st["status"] in ("ready", "failed"):
        break
    time.sleep(1)
check("tệp cụt: failed với RAW_UNSUPPORTED", st["status"] == "failed" and st["error"]["code"] == "RAW_UNSUPPORTED", st.get("error"))
s, _, rt, _ = call("POST", f"/v1/images/{bid}/retry", {}, tok)
check("thử lại: 202 và ảnh về queued", s == 202 and rt["status"] == "queued", (s, rt))
for _ in range(120):
    _, _, st, _ = call("GET", f"/v1/images/{bid}", cookie=tok)
    if st["status"] == "failed":
        break
    time.sleep(1)
check("thử lại tệp cụt: lại failed", st["status"] == "failed", st["status"])
good = next(iid for iid, (j, _) in ready_at.items() if j["status"] == "ready")
s, _, js, _ = call("POST", f"/v1/images/{good}/retry", {}, tok)
check("thử lại ảnh ready: 409 RETRY_NOT_ALLOWED", s == 409 and js["code"] == "RETRY_NOT_ALLOWED", (s, js))
s, _, js, _ = call("GET", "/v1/images?limit=100", cookie=tok)
check("danh sách có đủ ảnh", len(js["items"]) == len(accepted) + 1, len(js["items"]))

# ----- người khác không thấy -----
other = f"e2e{random.getrandbits(32):08x}@example.com"
call("POST", "/v1/admin/users", {"email": other, "temp_password": TEMP_PW}, adm)
_, h, _, _ = call("POST", "/v1/auth/login", {"email": other, "password": TEMP_PW})
otok = token(h)
call("POST", "/v1/auth/password", {"current": TEMP_PW, "new": NEW_PW}, otok)
s, _, _, _ = call("GET", f"/v1/images/{good}", cookie=otok)
s2, _, _, _ = call("GET", f"/v1/images/{good}/proxy", cookie=otok)
check("người dùng khác: 404 với ảnh của người này", s == 404 and s2 == 404, (s, s2))

# ----- xóa -----
all_ids = list(ready_at) + [bid]
codes = [call("DELETE", f"/v1/images/{iid}", cookie=tok)[0] for iid in all_ids]
check("xóa mọi ảnh: 204", all(c == 204 for c in codes), codes)
s, _, js, _ = call("GET", "/v1/images", cookie=tok)
check("danh sách rỗng sau khi xóa", s == 200 and js["items"] == [], js)
left = [p for p in (DATA / "users").rglob("*") if p.is_file()] if (DATA / "users").exists() else []
check("không còn tệp nào trong thư mục người dùng và tmp/", not left and not list((DATA / "tmp").glob("*")), len(left))

out(f"{sum(results)}/{len(results)} bước đạt")
sys.exit(0 if all(results) else 1)
