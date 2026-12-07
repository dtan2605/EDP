"""Chạy thật luồng chủ đề, auto-edit và Recipe có revision của `edp-api` qua HTTP (GĐ1d5c, tiêu chí 11). Chỉ in số, mã và kích thước: KHÔNG in tên
hay đường dẫn tệp RAW.

Dùng:
  EDP_E2E_ADMIN_PASSWORD=... EDP_E2E_DB=<edp.sqlite của máy chủ thử> EDP_E2E_DATA=<thư mục dữ liệu của máy chủ thử> [EDP_E2E_LOG=<tệp UTF-8>] \
    py -X utf8 tools/api/e2e_autoedit.py http://127.0.0.1:18082 admin@example.com <tệp danh sách>
`tệp danh sách`: mỗi dòng một đường dẫn RAW. Mỗi ảnh được auto-edit với một chủ đề (xoay vòng 5 chủ đề). Recipe của mỗi ảnh được kiểm bằng JSON Schema
`docs/specs/recipe.schema.json` (độc lập với mã Rust). Thoát 0 nếu mọi bước đạt.
"""
import json
import os
import random
import statistics
import sys
import time
import urllib.error
import urllib.request
from io import BytesIO
from pathlib import Path

import jsonschema
from PIL import Image

import auth_client

BASE = sys.argv[1].rstrip("/")
ADMIN = sys.argv[2]
LIST = Path(sys.argv[3])
ADMIN_PW = os.environ["EDP_E2E_ADMIN_PASSWORD"]
DATA = Path(os.environ["EDP_E2E_DATA"])
LOG = os.environ.get("EDP_E2E_LOG")
TEMP_PW = "mat-khau-tam-12345"
NEW_PW = "mat-khau-moi-67890"
BATCH = 2
SCHEMA = json.loads((Path(__file__).resolve().parents[2] / "docs" / "specs" / "recipe.schema.json").read_text(encoding="utf-8"))

results = []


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
        status, headers, body_out = r.status, r.headers, r.read()
    except urllib.error.HTTPError as e:
        status, headers, body_out = e.code, e.headers, e.read()
    try:
        js = json.loads(body_out) if body_out and headers.get("Content-Type", "").startswith("application/json") else None
    except ValueError:
        js = None
    return status, headers, js, body_out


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


def new_user(adm):
    email = f"e2e{random.getrandbits(32):08x}@example.com"
    call("POST", "/v1/admin/users", {"email": email, "temp_password": TEMP_PW}, adm)
    _, h, _, _ = call("POST", "/v1/auth/login", {"email": email, "password": TEMP_PW})
    tok = token(h)
    call("POST", "/v1/auth/password", {"current": TEMP_PW, "new": NEW_PW}, tok)
    return tok


def poll(path, tok, done, timeout):
    end = time.time() + timeout
    while time.time() < end:
        _, _, js, _ = call("GET", path, cookie=tok)
        if done(js):
            return js
        time.sleep(1)
    return js


# GĐ1d23: quản trị bị ép bật MFA; helper tự enroll/verify (secret ở EDP_E2E_TOTP_FILE).
try:
    adm, _, _ = auth_client.login_admin(BASE, ADMIN, ADMIN_PW)
    s = 200
except auth_client.LoginError as e:
    adm, s = None, str(e)
check("quản trị đăng nhập (qua MFA)", s == 200 and adm, s)
tok = new_user(adm)

# ----- chủ đề -----
s, _, themes, _ = call("GET", "/v1/themes", cookie=tok)
check("GET /v1/themes: 5 chủ đề có tên en và vi", s == 200 and len(themes) == 5 and all(t["name"]["en"] and t["name"]["vi"] and isinstance(t["version"], int) for t in themes), (s, themes))
s401, _, _, _ = call("GET", "/v1/themes")
check("chưa đăng nhập: 401", s401 == 401, s401)
theme_ids = [t["id"] for t in themes]
theme_ver = {t["id"]: t["version"] for t in themes}

# ----- tải lên và ingest (thử lại khi RAW_DECODE_LIMIT, như người dùng) -----
paths = [Path(l.strip()) for l in LIST.read_text(encoding="utf-8").splitlines() if l.strip()]
t0 = time.time()
ids = []
for i in range(0, len(paths), BATCH):
    batch = [q.read_bytes() for q in paths[i : i + BATCH]]
    ctype, body = multipart(batch)
    s, _, js, _ = call("POST", "/v1/images", raw=body, cookie=tok, ctype=ctype)
    ids += [it["image"]["id"] for it in js["items"] if "image" in it]
    del batch, body
check(f"tải lên cả {len(paths)} tệp", len(ids) == len(paths), len(ids))
retries_ingest = 0
for iid in ids:
    for _ in range(3):
        js = poll(f"/v1/images/{iid}", tok, lambda j: j["status"] in ("ready", "failed"), 900)
        if js["status"] == "failed" and js["error"]["code"] == "RAW_DECODE_LIMIT":
            call("POST", f"/v1/images/{iid}/retry", {}, tok)
            retries_ingest += 1
            continue
        break
check("mọi ảnh ready", all(call("GET", f"/v1/images/{i}", cookie=tok)[2]["status"] == "ready" for i in ids), "")
out(f"  số lần thử lại ingest vì RAW_DECODE_LIMIT: {retries_ingest}")

# ----- auto-edit: mỗi ảnh một chủ đề -----
thumb_before = {i: call("GET", f"/v1/images/{i}/thumbnail", cookie=tok)[3] for i in ids}
job_of = {}
assign = {}
for n, iid in enumerate(ids):
    assign[iid] = theme_ids[n % len(theme_ids)]
    s, _, js, _ = call("POST", f"/v1/images/{iid}/auto-edit", {"theme_id": assign[iid]}, tok)
    assert s == 202, (s, js)
    job_of[iid] = js["job_id"]
check("POST auto-edit: 202 kèm job cho mọi ảnh", len(job_of) == len(ids), "")
# một ảnh chỉ một job: yêu cầu thứ hai lập tức bị 409 (job đầu còn chờ hoặc chạy)
s, _, js, _ = call("POST", f"/v1/images/{ids[0]}/auto-edit", {"theme_id": theme_ids[0]}, tok)
check("auto-edit thứ hai khi job đầu chưa xong: 409 AUTO_EDIT_IN_PROGRESS", s == 409 and js["code"] == "AUTO_EDIT_IN_PROGRESS", (s, js))

retries_auto = 0
jobs = {}
for iid in ids:
    jid = job_of[iid]
    for _ in range(3):
        j = poll(f"/v1/jobs/{jid}", tok, lambda x: x["status"] in ("done", "failed"), 1200)
        if j["status"] == "failed" and j["error_code"] == "RAW_DECODE_LIMIT":
            _, _, r, _ = call("POST", f"/v1/images/{iid}/auto-edit", {"theme_id": assign[iid], "force": True}, tok)
            jid = r["job_id"]
            retries_auto += 1
            continue
        break
    jobs[iid] = j
check("mọi job auto_edit done", all(j["status"] == "done" for j in jobs.values()), [(j["error_code"], (j.get("result") or {}).get("message")) for j in jobs.values() if j["status"] != "done"])
out(f"  số lần phải chạy lại auto-edit vì RAW_DECODE_LIMIT: {retries_auto}")
out(f"  thời gian từ lúc bắt đầu tải đến khi xong auto-edit cả {len(ids)} ảnh (giây): {time.time() - t0:.0f}")

# ----- kiểm Recipe, thumbnail, báo cáo -----
bad_schema = bad_meta = bad_thumb = 0
elapsed, decode, peak, applied_counts = [], [], [], []
for iid in ids:
    s, _, rec, _ = call("GET", f"/v1/images/{iid}/recipe", cookie=tok)
    ok_meta = s == 200 and rec["label"] == "auto" and rec["theme"] == {"id": assign[iid], "version": theme_ver[assign[iid]]} and rec["recipe"].get("theme") == rec["theme"]
    bad_meta += not ok_meta
    try:
        jsonschema.validate(rec["recipe"], SCHEMA)
    except jsonschema.ValidationError:
        bad_schema += 1
    j = jobs[iid]
    r = j.get("result") or {}
    ok_job = j["status"] == "done" and r.get("revision") == rec["revision"]
    bad_meta += not ok_job
    if r:
        elapsed.append(r["elapsed_ms"])
        decode.append(r["decode_ms"])
        peak.append(r["peak_memory_bytes"] / 2**20)
        applied_counts.append(sum(1 for x in r["rules"] if x["status"] == "applied"))
    s, _, t, tb = call("GET", f"/v1/images/{iid}/thumbnail", cookie=tok)
    try:
        im = Image.open(BytesIO(tb))
        info = call("GET", f"/v1/images/{iid}", cookie=tok)[2]
        ok_t = s == 200 and im.format == "WEBP" and max(im.size) == 320 and (im.size[0] > im.size[1]) == (info["width"] > info["height"]) and tb != thumb_before[iid] and r.get("thumbnail") == "regenerated"
        personal = [k for k in dict(im.getexif()) if k in (34853, 271, 272, 42033, 306, 36867, 36868)]
        ok_t = ok_t and not personal
    except Exception:
        ok_t = False
    bad_thumb += not ok_t
check("Recipe của mọi ảnh: revision, nhãn auto, chủ đề và phiên bản đúng, khớp báo cáo của job", bad_meta == 0, bad_meta)
check("Recipe của mọi ảnh hợp lệ theo docs/specs/recipe.schema.json (kiểm độc lập)", bad_schema == 0, bad_schema)
check("thumbnail tạo lại: WebP 320 px, đúng hướng, khác bản ingest, không GPS, hãng, model, thời gian", bad_thumb == 0, bad_thumb)
if elapsed:
    out(f"  auto-edit ({len(elapsed)} job): tổng {min(elapsed)}..{statistics.median(elapsed):.0f}..{max(elapsed)} ms (nhỏ nhất, trung vị, lớn nhất); giải mã {min(decode)}..{statistics.median(decode):.0f}..{max(decode)} ms; bộ nhớ đỉnh lớn nhất {max(peak):.0f} MiB; luật đã áp mỗi ảnh {min(applied_counts)}..{max(applied_counts)}")
used = {assign[i] for i in ids}
out(f"  số chủ đề đã dùng: {len(used)}")
check("đã dùng đủ 5 chủ đề", len(used) == 5, used)
s, _, lst, _ = call("GET", "/v1/images?limit=100", cookie=tok)
check("danh sách ảnh có revision 1 và chủ đề", all(x["revision"] == 1 and x["theme"]["id"] == assign[x["id"]] for x in lst["items"]), "")

# ----- revision, xung đột, FR-012, khôi phục (trên ảnh đầu) -----
iid = ids[0]
rec = call("GET", f"/v1/images/{iid}/recipe", cookie=tok)[2]
r1 = rec["recipe"]
over = json.loads(json.dumps(r1))
over["tone"]["contrast"] = 999
s, _, p, _ = call("PUT", f"/v1/images/{iid}/recipe", {"base_revision": 1, "recipe": over}, tok)
check("PUT đúng base_revision: 200, revision 2, giá trị bị kẹp và báo", s == 200 and p["revision"] == 2 and p["recipe"]["tone"]["contrast"] == 100 and any(c["path"] == "tone.contrast" for c in p["clamped"]), (s, p))
s, _, p, _ = call("PUT", f"/v1/images/{iid}/recipe", {"base_revision": 1, "recipe": r1}, tok)
check("PUT base_revision cũ: 409 REVISION_CONFLICT kèm bản mới nhất", s == 409 and p["code"] == "REVISION_CONFLICT" and p["current"]["revision"] == 2, (s, p))
s, _, p, _ = call("POST", f"/v1/images/{iid}/auto-edit", {"theme_id": theme_ids[1]}, tok)
check("auto-edit lên ảnh đã chỉnh tay: 409 RECIPE_HAS_MANUAL_EDITS", s == 409 and p["code"] == "RECIPE_HAS_MANUAL_EDITS" and p["current_revision"] == 2, (s, p))
s, _, p, _ = call("POST", f"/v1/images/{iid}/auto-edit", {"theme_id": theme_ids[1], "force": True}, tok)
j = poll(f"/v1/jobs/{p['job_id']}", tok, lambda x: x["status"] in ("done", "failed"), 1200) if s == 202 else None
check("force: áp được, revision 3 nhãn auto", s == 202 and j and j["status"] == "done" and j["result"]["revision"] == 3, (s, j and j["status"]))
s, _, hist, _ = call("GET", f"/v1/images/{iid}/recipe/history", cookie=tok)
check("lịch sử đủ 3 revision, mới nhất trước, nhãn auto, manual, auto", s == 200 and [x["label"] for x in hist] == ["auto", "manual", "auto"], hist)
s, _, rs, _ = call("POST", f"/v1/images/{iid}/recipe/restore", {"revision": 2, "base_revision": 3}, tok)
now = call("GET", f"/v1/images/{iid}/recipe", cookie=tok)[2]
rev2 = call("GET", f"/v1/images/{iid}/recipe?revision=2", cookie=tok)[2]
check("khôi phục revision 2: revision 4 nhãn restore:2, nội dung bằng revision 2", s == 200 and now["revision"] == 4 and now["label"] == "restore:2" and now["recipe"] == rev2["recipe"], (s, now["revision"], now["label"]))

# ----- cô lập -----
other = new_user(adm)
s1, _, _, _ = call("GET", f"/v1/images/{iid}/recipe", cookie=other)
s2, _, _, _ = call("POST", f"/v1/images/{iid}/auto-edit", {"theme_id": theme_ids[0]}, other)
s3, _, _, _ = call("GET", f"/v1/jobs/{job_of[iid]}", cookie=other)
check("người dùng khác: 404 ở Recipe, auto-edit và job của người này", (s1, s2, s3) == (404, 404, 404), (s1, s2, s3))

# ----- xóa -----
codes = [call("DELETE", f"/v1/images/{i}", cookie=tok)[0] for i in ids]
check("xóa mọi ảnh: 204", all(c == 204 for c in codes), codes)
left = [p for p in (DATA / "users").rglob("*") if p.is_file()] if (DATA / "users").exists() else []
check("không còn tệp nào trong thư mục người dùng và tmp/", not left and not list((DATA / "tmp").glob("*")), len(left))

out(f"{sum(results)}/{len(results)} bước đạt")
sys.exit(0 if all(results) else 1)
