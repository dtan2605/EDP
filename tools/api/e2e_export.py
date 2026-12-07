"""Chạy thật luồng xuất file, tải về và xuất cả lô của `edp-api` qua HTTP (GĐ1d5d, tiêu chí 13). Chỉ in số, mã và kích thước: KHÔNG in tên hay đường dẫn tệp RAW.

Dùng:
  EDP_E2E_ADMIN_PASSWORD=... EDP_E2E_DATA=<thư mục dữ liệu của máy chủ thử> [EDP_E2E_LOG=<tệp UTF-8>] \
    py -X utf8 tools/api/e2e_export.py http://127.0.0.1:18082 admin@example.com <tệp danh sách>
`tệp danh sách`: mỗi dòng một đường dẫn RAW (tối đa 10 dòng đầu được dùng). Mỗi ảnh được auto-edit với một chủ đề (xoay vòng 5 chủ đề), rồi xuất:
một ảnh JPEG; cả lô JPEG; một lô TIFF 16-bit ProPhoto kèm .cube; một WebP thu nhỏ. Kết quả được kiểm bằng Pillow và tifffile (độc lập với mã Rust). Thoát 0 nếu mọi bước đạt.
"""
import json
import os
import random
import statistics
import sys
import time
import urllib.error
import urllib.request
import zipfile
from io import BytesIO
from pathlib import Path

import numpy as np
import tifffile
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
MAX_IMAGES = 10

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
        r = urllib.request.urlopen(req, timeout=900)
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
    js = None
    while time.time() < end:
        _, _, js, _ = call("GET", path, cookie=tok)
        if done(js):
            return js
        time.sleep(1)
    return js


def wait_export(eid, tok, timeout=1800):
    t = time.time()
    js = poll(f"/v1/exports/{eid}", tok, lambda j: j and j["status"] not in ("running", "packing"), timeout)
    return js, time.time() - t


def start_export(tok, ids, **extra):
    body = {"image_ids": ids, "format": "jpeg"}
    body.update(extra)
    return call("POST", "/v1/exports", body, tok)


# GĐ1d23: quản trị bị ép bật MFA; helper tự enroll/verify (secret ở EDP_E2E_TOTP_FILE).
try:
    adm, _, _ = auth_client.login_admin(BASE, ADMIN, ADMIN_PW)
    s = 200
except auth_client.LoginError as e:
    adm, s = None, str(e)
check("quản trị đăng nhập (qua MFA)", s == 200 and adm, s)
tok = new_user(adm)

# ----- GPU -----
s, _, rz, _ = call("GET", "/readyz")
check("readyz 200, GPU sẵn sàng (adapter NVIDIA)", s == 200 and rz["gpu"]["ok"] and "nvidia" in (rz["gpu"]["adapter"] or "").lower(), (s, rz))

# ----- tải lên, ingest, auto-edit -----
s, _, themes, _ = call("GET", "/v1/themes", cookie=tok)
theme_ids = [t["id"] for t in themes]
paths = [Path(l.strip()) for l in LIST.read_text(encoding="utf-8").splitlines() if l.strip()][:MAX_IMAGES]
t0 = time.time()
ids = []
for i in range(0, len(paths), BATCH):
    batch = [q.read_bytes() for q in paths[i : i + BATCH]]
    ctype, body = multipart(batch)
    s, _, js, _ = call("POST", "/v1/images", raw=body, cookie=tok, ctype=ctype)
    ids += [it["image"]["id"] for it in js["items"] if "image" in it]
    del batch, body
check(f"tải lên cả {len(paths)} tệp", len(ids) == len(paths), len(ids))
for iid in ids:
    for _ in range(3):
        js = poll(f"/v1/images/{iid}", tok, lambda j: j["status"] in ("ready", "failed"), 900)
        if js["status"] == "failed" and js["error"]["code"] == "RAW_DECODE_LIMIT":
            call("POST", f"/v1/images/{iid}/retry", {}, tok)
            continue
        break
infos = {i: call("GET", f"/v1/images/{i}", cookie=tok)[2] for i in ids}
check("mọi ảnh ready", all(v["status"] == "ready" for v in infos.values()), "")

# ảnh chưa có Recipe không xuất được; không tạo gói nào
s, _, js, _ = start_export(tok, [ids[0]])
check("ảnh chưa có Recipe: 409 NO_RECIPE, không tạo gói", s == 409 and js["code"] == "NO_RECIPE" and js["items"][0]["image_id"] == ids[0], (s, js))
check("chưa có gói nào", call("GET", "/v1/exports", cookie=tok)[2]["items"] == [], "")

jobs = {}
for n, iid in enumerate(ids):
    s, _, js, _ = call("POST", f"/v1/images/{iid}/auto-edit", {"theme_id": theme_ids[n % len(theme_ids)]}, tok)
    assert s == 202, (s, js)
    jobs[iid] = js["job_id"]
for iid in ids:
    jid = jobs[iid]
    for _ in range(3):
        j = poll(f"/v1/jobs/{jid}", tok, lambda x: x["status"] in ("done", "failed"), 1200)
        if j["status"] == "failed" and j["error_code"] == "RAW_DECODE_LIMIT":
            _, _, r, _ = call("POST", f"/v1/images/{iid}/auto-edit", {"theme_id": theme_ids[ids.index(iid) % len(theme_ids)], "force": True}, tok)
            jid = r["job_id"]
            continue
        break
check("mọi job auto_edit done", all(call("GET", f"/v1/images/{i}", cookie=tok)[2]["revision"] >= 1 for i in ids), "")
out(f"  thời gian từ lúc tải đến khi xong auto-edit cả {len(ids)} ảnh (giây): {time.time() - t0:.0f}")

# ----- kiểm tham số -----
s, _, js, _ = start_export(tok, [ids[0]], color_space="prophoto")
check("JPEG ProPhoto: 422 EXPORT_INVALID_COLORSPACE", s == 422 and js["code"] == "EXPORT_INVALID_COLORSPACE", (s, js))
s, _, js, _ = start_export(tok, [ids[0]], format="linear_dng")
check("Linear DNG: 422 EXPORT_FORMAT_UNSUPPORTED", s == 422 and js["code"] == "EXPORT_FORMAT_UNSUPPORTED", (s, js))

job_stats = []  # (elapsed_ms, decode_ms, render_ms, peak MiB)


def icc_has(icc, word):
    """ICC v4 ghi mô tả bằng UTF-16BE: bỏ byte 0 rồi so không phân biệt hoa thường."""
    return word in icc.replace(bytes([0]), b"").lower()


def collect(start_js):
    for it in start_js["items"]:
        j = call("GET", f"/v1/jobs/{it['job_id']}", cookie=tok)[2]
        r = j.get("result") or {}
        if j["status"] == "done":
            job_stats.append((r["elapsed_ms"], r["decode_ms"], r["render_ms"], r["peak_memory_bytes"] / 2**20))


# ----- một ảnh JPEG sRGB -----
t = time.time()
s, _, st1, _ = start_export(tok, [ids[0]])
check("POST /v1/exports một ảnh: 202", s == 202 and len(st1["items"]) == 1, (s, st1))
ex1, secs = wait_export(st1["export_id"], tok)
check("xuất một ảnh: done, tệp duy nhất (không ZIP)", ex1["status"] == "done" and ex1["file_name"].endswith("_edp.jpg") and not ex1["file_name"].endswith(".zip"), ex1)
out(f"  xuất một ảnh JPEG nguyên độ phân giải: {secs:.0f} giây")
s, hd, _, body = call("GET", ex1["download_url"], cookie=tok)
im = Image.open(BytesIO(body))
exif = dict(im.getexif())
icc = im.info.get("icc_profile", b"")
check(
    "JPEG tải về: đúng kích thước ảnh, ICC sRGB, không GPS và số seri, tên _edp.jpg",
    s == 200 and im.format == "JPEG" and im.size == (infos[ids[0]]["width"], infos[ids[0]]["height"]) and icc_has(icc, b"srgb") and 34853 not in exif and 42033 not in exif and "_edp.jpg" in hd.get("Content-Disposition", ""),
    (s, im.format, im.size, len(icc)),
)
collect(st1)

# ----- cả lô JPEG -----
s, _, st2, _ = start_export(tok, ids)
ex2, secs = wait_export(st2["export_id"], tok)
check(f"lô {len(ids)} ảnh JPEG: done, tiến độ đủ", ex2["status"] == "done" and ex2["progress"] == {"done": len(ids), "failed": 0, "total": len(ids)}, ex2)
out(f"  xuất lô {len(ids)} ảnh JPEG nguyên độ phân giải: {secs:.0f} giây")
s, hd, _, zbody = call("GET", ex2["download_url"], cookie=tok)
zf = zipfile.ZipFile(BytesIO(zbody))
names = zf.namelist()
jpgs = [n for n in names if n.endswith(".jpg")]
sizes_ok = True
for n in jpgs:
    imz = Image.open(BytesIO(zf.read(n)))
    sizes_ok &= imz.format == "JPEG" and any(imz.size == (v["width"], v["height"]) for v in infos.values())
check(
    f"ZIP lô: {len(ids)} JPEG hợp lệ cộng export_report.json, tên không trùng (AC-FR-031-01)",
    s == 200 and hd["Content-Type"] == "application/zip" and len(jpgs) == len(ids) and len(set(n.lower() for n in names)) == len(names) and "export_report.json" in names and sizes_ok and zf.testzip() is None,
    (s, len(jpgs), sizes_ok),
)
rep = json.loads(zf.read("export_report.json"))
check("export_report.json: mọi ảnh done kèm revision", len(rep["items"]) == len(ids) and all(i["status"] == "done" and i["recipe_revision"] >= 1 for i in rep["items"]), rep)
collect(st2)
out(f"  kích thước ZIP lô JPEG: {len(zbody) / 2**20:.1f} MiB")

# ----- TIFF 16-bit ProPhoto kèm .cube -----
two = ids[:2]
s, _, st3, _ = start_export(tok, two, format="tiff16", color_space="prophoto", cube=True)
ex3, secs = wait_export(st3["export_id"], tok)
out(f"  xuất lô 2 ảnh TIFF 16-bit ProPhoto kèm .cube nguyên độ phân giải: {secs:.0f} giây")
s, hd, _, zbody = call("GET", ex3["download_url"], cookie=tok)
zf = zipfile.ZipFile(BytesIO(zbody))
names = zf.namelist()
tifs = [n for n in names if n.endswith("_edp.tif")]
cubes = [n for n in names if n.endswith(".cube")]
bases = [n for n in names if n.endswith(".base.tif")]
tif_ok = True
for n in tifs:
    with tifffile.TiffFile(BytesIO(zf.read(n))) as tf:
        page = tf.pages[0]
        arr = page.asarray()
        icc = page.tags.get(34675)
        tif_ok &= arr.dtype == np.uint16 and arr.ndim == 3 and arr.shape[2] == 3 and any(arr.shape[:2] == (v["height"], v["width"]) for v in infos.values()) and icc is not None and icc_has(bytes(icc.value), b"prophoto")
cube_ok = all(zf.read(n).decode().lstrip().startswith("TITLE") and "LUT_3D_SIZE 33" in zf.read(n).decode() for n in cubes)
base_ok = True
for n in bases:
    with tifffile.TiffFile(BytesIO(zf.read(n))) as tf:
        base_ok &= tf.pages[0].asarray().dtype == np.uint16
check(
    "TIFF 16-bit ProPhoto kèm .cube: mỗi ảnh có tif uint16 có ICC ProPhoto, .cube 33³ và ảnh nền uint16",
    ex3["status"] == "done" and len(tifs) == 2 and len(cubes) == 2 and len(bases) == 2 and tif_ok and cube_ok and base_ok,
    (ex3["status"], len(tifs), len(cubes), len(bases), tif_ok, cube_ok, base_ok),
)
collect(st3)

# ----- WebP thu nhỏ -----
s, _, st4, _ = start_export(tok, [ids[-1]], format="webp", color_space="display_p3", max_long_edge=1200, quality=80)
ex4, _ = wait_export(st4["export_id"], tok)
s, hd, _, wbody = call("GET", ex4["download_url"], cookie=tok)
imw = Image.open(BytesIO(wbody))
check("WebP Display P3 thu nhỏ: cạnh dài 1200, hợp lệ, không GPS", s == 200 and imw.format == "WEBP" and max(imw.size) == 1200 and 34853 not in dict(imw.getexif()), (s, imw.format, imw.size))
collect(st4)

# ----- danh sách và cô lập -----
lst = call("GET", "/v1/exports", cookie=tok)[2]["items"]
check("danh sách gói: 4 gói, mới nhất trước", len(lst) == 4 and lst[0]["id"] == st4["export_id"] and lst[-1]["id"] == st1["export_id"], [x["id"] for x in lst])
other = new_user(adm)
codes = [call("GET", f"/v1/exports/{ex1['id']}", cookie=other)[0], call("GET", f"/v1/exports/{ex1['id']}/download", cookie=other)[0], call("POST", "/v1/exports", {"image_ids": [ids[0]], "format": "jpeg"}, other)[0]]
check("người dùng khác: 404 ở gói, tải về và xuất ảnh của người này", codes == [404, 404, 404], codes)
check("chưa đăng nhập: 401 ở danh sách và tải về", call("GET", "/v1/exports")[0] == 401 and call("GET", ex1["download_url"])[0] == 401, "")

if job_stats:
    el, de, re_, pk = zip(*job_stats)
    out(f"  job export ({len(job_stats)}): tổng {min(el)}..{statistics.median(el):.0f}..{max(el)} ms (nhỏ nhất, trung vị, lớn nhất); giải mã {min(de)}..{statistics.median(de):.0f}..{max(de)} ms; render {min(re_)}..{statistics.median(re_):.0f}..{max(re_)} ms; bộ nhớ đỉnh lớn nhất của tiến trình xuất {max(pk):.0f} MiB")

# ----- xóa -----
codes = [call("DELETE", f"/v1/images/{i}", cookie=tok)[0] for i in ids]
check("xóa mọi ảnh: 204", all(c == 204 for c in codes), codes)
check("gói chứa ảnh đã xóa biến mất (404)", all(call("GET", f"/v1/exports/{e}", cookie=tok)[0] == 404 for e in (st1["export_id"], st2["export_id"], st3["export_id"], st4["export_id"])), "")
left = [p for p in (DATA / "users").rglob("*") if p.is_file()] if (DATA / "users").exists() else []
check("không còn tệp nào trong thư mục người dùng và tmp/", not left and not list((DATA / "tmp").glob("*")), len(left))

out(f"{sum(results)}/{len(results)} bước đạt")
sys.exit(0 if all(results) else 1)
