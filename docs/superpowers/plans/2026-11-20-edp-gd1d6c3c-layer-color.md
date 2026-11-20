# GĐ1d6c3c — Chỉnh màu theo vùng (Saturation, Vibrance, HSL): kế hoạch thực thi

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này (không tự đổi, không nới kỳ vọng), không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit. **Trả báo cáo trong tin nhắn trả về** (công cụ ghi tệp `.md` của subagent đã bị từ chối ở các lần trước).

**Mục tiêu:** lớp vùng hỗ trợ `saturation`, `vibrance` và `hsl` (8 dải × hue, sat, lum): engine (CPU tham chiếu và shader GPU), bảng vùng trong Editor (Saturation, Vibrance, nhóm HSL), đạt AC-FR-020-01.

**Kiến trúc:** `edp-core` (`unsupported()` không còn từ chối ba trường), `edp-engine` (`PreparedLayer` thêm `sat`, `vib`, `hsl`; `apply_layers` nhân độ mạnh với `w`; WGSL `apply_hsl_layer` và khối màu trong vòng lớp; uniform `layer_color` và `layer_hsl`), `web/` (`regions.ts`, `RegionPanel`, `RegionHsl`). **Không đổi** `edp-wasm`, `edp-api`, `edp-auto` (dùng chung engine), schema, API.

**Spec:** [docs/superpowers/specs/2026-11-20-edp-gd1d6c3c-layer-color-design.md](../specs/2026-11-20-edp-gd1d6c3c-layer-color-design.md) (duyệt theo chỉ dẫn tự chủ 2026-11-20).

## Ràng buộc chung

- Tiếng Việt; không in tên tệp RAW; PowerShell 5.1 (`. E:\tools\edp-env.ps1`, `$env:npm_config_cache='E:\tools\npm-cache'`); không dùng `Set-Content -Encoding utf8` hay `Out-File` cho `.py`, `.md`, `.csv`, `.json`; log PowerShell `*>` là UTF-16.
- **Bộ nhớ ảo trống ≥ 3 GB** (ghi số đo trước mỗi task nặng); **không có `edp-api.exe` đang chạy** (không kill tiến trình của chủ dự án).
- `Copy-Item` giữ giờ sửa cũ: đặt `LastWriteTime` về bây giờ (hàm `Copy-Manifest` đã làm).
- **Test GPU chạy tuần tự** (`-- --test-threads=1`); không chạy e2e song song với lệnh GPU khác; lệnh dài chạy nền, không poll ngắn. Build dùng `-j 2`.

## Hàm chép và kiểm băm

Bảng băm **18 tệp** (6 trong `crates/`, 0 trong `tools/`, 12 trong `web/`) ở `docs/superpowers/plans/2026-11-20-edp-gd1d6c3c-manifest.sha256`; thư mục thử `E:\tools\probe\gd1d6c3c`.

```powershell
$PROBE = "E:\tools\probe\gd1d6c3c"
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-20-edp-gd1d6c3c-manifest.sha256"
function Copy-Manifest([string]$Prefix) {
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    if (-not $l) { continue }
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $dst = Join-Path "E:\Project\EDP" $p
    New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
    Copy-Item (Join-Path $PROBE $p) $dst -Force
    (Get-Item $dst).LastWriteTime = Get-Date
  }
}
function Test-Manifest([string]$Prefix) {
  $ok = 0; $bad = 0
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    if (-not $l) { continue }
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $f = Join-Path "E:\Project\EDP" $p
    if ((Test-Path $f) -and ((Get-FileHash $f -Algorithm SHA256).Hash.ToLower() -eq $h)) { $ok++ } else { $bad++; "KHAC: $p" }
  }
  "khop $ok, khac $bad"
}
```

## Cấu trúc tệp (18 tệp)

**Mới (4):** `crates/edp-engine/tests/layer_color_parity.rs` (4 test GPU so CPU), `web/src/editor/RegionHsl.tsx`, `web/tests/regionColor.test.tsx` (9 test), `web/e2e/d6c3c.spec.ts` (e2e thật, 1 test).

**Sửa (14):** `crates/edp-core/src/layers.rs`; `crates/edp-engine/src/{shader.rs, render.rs}` và `reference/{layers.rs, mod.rs}`; `web/src/editor/{regions.ts, RegionPanel.tsx, HslPicker.tsx, useGroupState.ts, ControlsPanel.tsx, EditorWorkspace.tsx}`, `web/src/i18n/{en.json, vi.json}` (349 khóa, đổi câu ghi chú), `web/tests/d6c3a.test.tsx`.

Số đo của controller (thư mục thử, đã chạy trước khi viết plan): `cargo test -p edp-core`: lib **55 passed**, `brush_reference` **1**, `smart_reference` **1**; `cargo test -p edp-engine --lib reference::layers`: **10 passed** (5 cũ + 5 mới); `cargo test -p edp-engine --test layer_color_parity -- --test-threads=1`: **4 passed**; 3 backend `6 ca x 2 ảnh`, ΔE2000 tối đa **0,101654**, lệch 8-bit tối đa **1**; `cargo test -p edp-engine` toàn bộ (cần `EDP_HIGHLIGHT_F32` cho một test): 169 passed, 0 failed; `tsc` 0; i18n **349**; Vitest **312 passed, 22 tệp**; `vite build`: JS **416680**, CSS **25317**, WASM **715454** (d6c2b: 713296); Playwright `-Grep "u theo v"` (bài mới): Chrome và Edge **2 passed** (4,7 phút), dòng đo `skin local {"changed":71293,"outsideFractionOfChanged":0.0022}`, `background local {"changed":276326,"outsideFractionOfChanged":0}`, `area local {"changed":15724,"outsideFractionOfChanged":0.0001}`, `parity {"mean":0.778,"p95":2,"max":9}`.

## Task 1: chép, kiểm băm

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB), không có `edp-api`. Nạp môi trường; dán hai hàm.
- [ ] **Bước 2:** `Copy-Manifest "crates/"`, `Copy-Manifest "web/"`; rồi `Test-Manifest "crates/"` và `Test-Manifest "web/"`: kỳ vọng **`khop 6, khac 0`** và **`khop 12, khac 0`**.

## Task 2: Rust (từ gốc dự án; `$env:CARGO_INCREMENTAL='0'`)

- [ ] **Bước 1:** `cargo test -j 2 -p edp-core`: kỳ vọng `55 passed` (lib), `1 passed`, `1 passed`, 0 failed.
- [ ] **Bước 2:** `cargo test -j 2 -p edp-engine --lib reference::layers`: kỳ vọng `10 passed`.
- [ ] **Bước 3:** `cargo test -j 2 -p edp-engine --test layer_color_parity -- --test-threads=1 --nocapture`: kỳ vọng `4 passed`; ghi 3 dòng `backend ...` (kỳ vọng "6 ca x 2 ảnh", ΔE2000 tối đa ≤ 0,11, lệch 8-bit tối đa 1).
- [ ] **Bước 4:** `cargo test -j 2 -p edp-engine --test brush_layers_parity -- --test-threads=1`: `5 passed`. `cargo test -j 2 -p edp-api --test previews`: `20 passed`.
- [ ] **Bước 5:** `cargo build -j 2 --release -p edp-auto` (thoát 0; bắt buộc có bản release khớp mã cho e2e: bản cũ báo `LAYER_ADJUST_UNSUPPORTED`).

## Task 3: web (trong `web`)

- [ ] **Bước 1:** `npm run build:wasm` (thoát 0, WASM khoảng **715454**); `npx tsc --noEmit` (0); `npm run check:i18n` (**`349 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  312 passed (312)`** và **`Test Files  22 passed (22)`**.
- [ ] **Bước 2:** `npm run build` (thoát 0; JS khoảng **416680**, CSS **25317**, WASM **715454**); `node ..\tools\web\check_licenses.cjs` (0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (0).

## Task 4: `cargo test --workspace` (nền, khoảng 25 đến 50 phút)

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB), không có `edp-api`. Đặt biến (đường dẫn tuyệt đối): `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_RAW_CLI=E:\Project\EDP\target\release\edp-raw-cli.exe`, `EDP_AUTO_CLI=E:\Project\EDP\target\release\edp-auto.exe`, `EDP_MODEL_DIR=E:\Project\EDP\models`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`, `EDP_SKIN_REF=E:\Project\EDP\target\review\e2\skin`, `EDP_SUBJECT_REF=E:\Project\EDP\target\review\g2g\subject_reference.json`, `CARGO_INCREMENTAL=0`. Chạy nền `cargo test -j 2 --workspace -- --test-threads=1`, ghi log vào `target\review\g1d6c3c\workspace_test.log`.
- [ ] **Bước 2:** Kỳ vọng mọi dòng `test result:` là `ok`, **0 failed**. Báo tổng `passed` cộng dồn (d6c3b2: 480; dự kiến khoảng 489) và tên test hỏng nếu có (KHÔNG chạy lại).

## Task 5: e2e thật trên Chrome và Edge (toàn bộ)

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB), không có `edp-api`. Sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 3 -Port 18104` (khoảng 40 phút).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`42 passed`** (21 mỗi trình duyệt). Ghi **nguyên văn** các dòng `d6c3c ` (skin adjust, skin local, background local, area adjust, area local, parity), `d6c2b parity`, `d6c3b2 parity`. Kỳ vọng: `d6c3c parity` mean ≤ 1 và p95 ≤ 3; `skin local` và `area local` có `outsideFractionOfChanged` < 0,1. Test hỏng: ghi nguyên văn, KHÔNG chạy lại, báo BLOCKED.
- [ ] **Bước 3:** Trước mọi lệnh e2e khác, sao chép `steps.txt`, `playwright.log`, `server.out` từ `target\review\g1d6a\e2e` sang `target\review\g1d6c3c\`. Đếm trong `server.out` (bỏ mã ANSI): `mat-khau`, `argon2`, `edp_session=` (0); đuôi RAW (0); `RAW_DECODE_LIMIT` (0); mã 5xx (0); trạng thái `/masks` và `/preview` (chỉ 200 và 304). Không chép dòng log chứa tên tệp.

## Task 6: báo cáo

Báo trong tin nhắn: trạng thái từng task, lệnh và mã thoát, so với kỳ vọng, các dòng đo nguyên văn, số đếm log, bộ nhớ ảo trống trước từng task, kích thước dist, kết quả băm 18 tệp.
