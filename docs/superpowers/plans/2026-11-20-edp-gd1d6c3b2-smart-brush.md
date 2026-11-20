# GĐ1d6c3b2 — Cọ thông minh và kéo chuột phải để dịch ảnh: kế hoạch thực thi

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này (không tự đổi, không nới kỳ vọng), không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit (thư mục chưa là git repo). **Trả báo cáo trong tin nhắn trả về** (công cụ ghi tệp `.md` của subagent đã bị từ chối ở các lần trước).

**Mục tiêu:** (1) **Cọ thông minh**: nét cọ có trường `snap` (độ nhạy 1…100); khi thả chuột, nét tự cắt theo cạnh của vật thể dưới dấu cọ (khoảng cách trắc địa theo màu và cạnh của chính ảnh, không model); nút **Smart** và thanh **Sensitivity** trong mục Mask. (2) **Kéo chuột phải để dịch ảnh** khi đã phóng, ở mọi chế độ.

**Kiến trúc:** `edp-core::mask_resolve` thêm `Guide` (lưới 1024, đặc trưng `100·sqrt(tuyến tính)`) và thuật toán cắt nét; `resolve_layer_masks(recipe, base, guide, width, height)`; ba nơi gọi (`edp-wasm::Editor`, `edp-api::preview::masks_for`, `edp-auto render`) dựng `Guide` từ ảnh đang có (proxy hoặc ảnh nguyên độ phân giải). Web: `Stroke.snap`, `useBrushSettings` (smart, sensitivity), `BrushLayer` (nét cuối mang snap), `MaskTools`, `ZoomStage` (nút phải, chặn menu). Engine và shader **không đổi**.

**Spec:** [docs/superpowers/specs/2026-11-19-edp-gd1d6c3b2-smart-brush-design.md](../specs/2026-11-19-edp-gd1d6c3b2-smart-brush-design.md) (chủ dự án duyệt 2026-11-19); spike S-11: [docs/spikes/S-11-results.md](../../spikes/S-11-results.md). Plan này thực thi theo chỉ dẫn tự chủ của chủ dự án (2026-11-20): không chờ duyệt từng cổng.

## Ràng buộc chung

- Tiếng Việt; tiền tố ID và tên trường giữ tiếng Anh. Không in, không chép tên tệp RAW vào báo cáo hay log; không mở ảnh.
- PowerShell 5.1: mỗi phiên chạy `. E:\tools\edp-env.ps1` và đặt `$env:npm_config_cache='E:\tools\npm-cache'`. Không dùng `Set-Content -Encoding utf8` hay `Out-File` cho `.py`, `.md`, `.csv`, `.json` (chèn BOM).
- **Bộ nhớ ảo trống:** chạy được khi ≥ 3 GB (ghi số đo vào báo cáo trước mỗi task nặng); dưới 3 GB thì DỪNG, báo BLOCKED. **Không có `edp-api.exe` nào đang chạy** (nếu có, DỪNG và báo; không kill tiến trình của chủ dự án).
- `EDP_AUTO_CLI` và `EDP_RAW_CLI` là bản release ở `target\release`; mô hình ở `models\`; thiếu `edp-raw-cli.exe` thì DỪNG và báo.
- `Copy-Item` giữ giờ sửa cũ nên cargo và vite có thể dùng cache cũ: sau khi chép phải đặt `LastWriteTime` về bây giờ (hàm `Copy-Manifest` đã làm).
- Lệnh chạy lâu (`cargo test --workspace` khoảng 50 phút, e2e khoảng 40 phút) chạy nền (`run_in_background`) và chờ thông báo; không poll ngắn. Build `edp-api` dùng `-j 2` (hoặc `-j 1` khi bộ nhớ ảo cạn).
- **Test GPU chạy tuần tự** (`-- --test-threads=1`).
- Không xóa thư mục `data\` hay dữ liệu nào ngoài `target\review\g1d6a\e2e` do runner tự xóa.

## Hàm chép và kiểm băm

Bảng băm (SHA-256) **23 tệp** (11 trong `crates/`, 1 trong `tools/`, 11 trong `web/`) ở `docs/superpowers/plans/2026-11-20-edp-gd1d6c3b2-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`, hai khoảng trắng); thư mục thử là `E:\tools\probe\gd1d6c3b2`. Dán hai hàm:

```powershell
$PROBE = "E:\tools\probe\gd1d6c3b2"
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-20-edp-gd1d6c3b2-manifest.sha256"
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

## Cấu trúc tệp (23 tệp)

**Mới (5):** `crates/edp-core/tests/smart_reference.rs` và `crates/edp-core/tests/data/smart_reference.json` (so Rust với tham chiếu numpy), `tools/mask/smart_reference.py` (tham chiếu độc lập), `web/tests/smart.test.ts` (3 test), `web/e2e/d6c3b2.spec.ts` (e2e thật, 1 test).

**Sửa (18):** `crates/edp-core/src/layers.rs` (`Stroke.snap`, kiểm hợp lệ, kẹp, `needs_guide`), `lib.rs` (xuất `Guide`, `needs_guide`), `mask_resolve.rs` (`StrokeCov`, `Guide`, thuật toán, 8 test mới); `crates/edp-core/tests/brush_reference.rs` (thêm `snap: 0.0`); `crates/edp-engine/tests/brush_layers_parity.rs` (ca `smart_stroke`, hàm `resolve`); `crates/edp-wasm/src/editor.rs` (`guide` lười); `crates/edp-api/src/preview.rs` và `tests/previews.rs` (1 test mới); `crates/edp-auto/src/render.rs`; `web/src/editor/{regions.ts, useBrushSettings.ts, BrushLayer.tsx, MaskTools.tsx, ZoomStage.tsx}`; `web/src/i18n/en.json` và `vi.json` (327 khóa); `web/tests/brush.test.tsx` (cập nhật 3, thêm 2) và `zoom.test.tsx` (thêm 1).

Số đo của controller (thư mục thử, đã chạy trước khi viết plan): `cargo test -p edp-core`: lib **55 passed**, `--test brush_reference` **1**, `--test smart_reference` **1** (lệch tối đa Rust so với numpy **1,7285347e-6** trên 11 ca); `cargo test -p edp-engine --test brush_layers_parity` **5 passed** (3 backend: ΔE2000 tối đa **0,100781**, lệch 8-bit tối đa **1**; 7 ca × 2 ảnh); `cargo test -p edp-api --test previews` **20 passed** (19 cũ và 1 mới); `tsc` 0; `check:i18n` **327**; Vitest **264 passed, 19 tệp**; `vite build`: JS **401011**, CSS **23503**, WASM **713296** (d6c3b: 695085); Playwright toàn bộ: **38 passed** (36 cũ và 2 mới; Chrome và Edge). Bài mới: độ phủ lớp phủ (cùng đường đi) cọ thường / snap 1 / 50 / 100 = `[31670.8, 31388.2, 29725.7, 26490.8]` (giảm dần), `parity` mean 0,709 p95 2 max 9, kéo chuột phải dịch đúng (−120, −80) px, `contextmenu` bị chặn `[true, true]`.

## Task 1: chép, kiểm băm

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 3 GB) và không có tiến trình `edp-api` (có thì DỪNG, báo). Nạp môi trường; dán hai hàm.
- [ ] **Bước 2:** `Copy-Manifest "crates/"`, `Copy-Manifest "tools/"`, `Copy-Manifest "web/"`; rồi `Test-Manifest "crates/"`, `Test-Manifest "tools/"`, `Test-Manifest "web/"`: kỳ vọng **`khop 11, khac 0`**, **`khop 1, khac 0`**, **`khop 11, khac 0`**.
- [ ] **Bước 3:** Tham chiếu numpy sinh lại giống tệp đã chép: `$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; spikes\.venv\Scripts\python.exe -X utf8 tools\mask\smart_reference.py target\review\g1d6c3b2\smart_reference_regen.json` (tạo thư mục `target\review\g1d6c3b2` nếu chưa có); in 11 dòng kết quả; rồi so SHA-256 của `target\review\g1d6c3b2\smart_reference_regen.json` với `crates\edp-core\tests\data\smart_reference.json`: kỳ vọng **giống nhau** (ghi cả hai băm).

## Task 2: Rust (từ gốc dự án, sau `. E:\tools\edp-env.ps1`; `$env:CARGO_INCREMENTAL='0'`)

- [ ] **Bước 1:** `cargo test -j 2 -p edp-core`: kỳ vọng `55 passed` (lib), `1 passed` (brush_reference), `1 passed` (smart_reference), 0 failed. Chạy riêng `cargo test -j 2 -p edp-core --test smart_reference -- --nocapture` và ghi dòng "lệch tối đa Rust so với numpy" (kỳ vọng cùng cỡ 1,7e-6, tối đa cho phép 2e-4).
- [ ] **Bước 2:** `cargo test -j 2 -p edp-engine --test brush_layers_parity -- --test-threads=1 --nocapture`: kỳ vọng `5 passed`; ghi 3 dòng `backend ...` (kỳ vọng "7 ca x 2 ảnh", ΔE2000 tối đa ≤ 0,11, lệch 8-bit tối đa 1).
- [ ] **Bước 3:** `cargo test -j 2 -p edp-api --test previews`: kỳ vọng `20 passed`.
- [ ] **Bước 4:** `cargo build -j 2 --release -p edp-auto`: thoát 0 (bản release khớp mã cho e2e).

## Task 3: web (trong `web`)

- [ ] **Bước 1:** `npm run build:wasm` (thoát 0, WASM khoảng **713296**); `npx tsc --noEmit` (thoát 0); `npm run check:i18n` (**`327 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  264 passed (264)`** và **`Test Files  19 passed (19)`**.
- [ ] **Bước 2:** `npm run build` (thoát 0; JS khoảng **401011**, CSS **23503**, WASM **713296**); `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (thoát 0).

## Task 4: `cargo test --workspace` (nền, khoảng 50 phút)

- [ ] **Bước 1:** Kiểm lại bộ nhớ ảo (≥ 3 GB), không có `edp-api`. Đặt biến (đường dẫn tuyệt đối): `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_RAW_CLI=E:\Project\EDP\target\release\edp-raw-cli.exe`, `EDP_AUTO_CLI=E:\Project\EDP\target\release\edp-auto.exe`, `EDP_MODEL_DIR=E:\Project\EDP\models`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`, `EDP_SKIN_REF=E:\Project\EDP\target\review\e2\skin`, `EDP_SUBJECT_REF=E:\Project\EDP\target\review\g2g\subject_reference.json`, `CARGO_INCREMENTAL=0`. Chạy nền: `cargo test -j 2 --workspace -- --test-threads=1` ghi log UTF-8 (dùng `*>` rồi đọc bằng `-Encoding Unicode`, hoặc `cmd /c` với `>`).
- [ ] **Bước 2:** Kỳ vọng mọi dòng `test result:` là `ok`, **0 failed**. Báo tổng số `passed` cộng dồn (d6c3b: 470; dự kiến khoảng 480) và tên test hỏng nếu có (KHÔNG chạy lại để làm đẹp).

## Task 5: e2e thật trên Chrome và Edge (toàn bộ)

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án, sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 3 -Port 18098` (khoảng 40 phút).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`38 passed`**. Ghi **nguyên văn** các dòng `d6c3b2 ` (coverage, latency, local, parity, pan, contextmenu), `d6c3b parity`, `d6c3b local`. Kỳ vọng: `d6c3b2 coverage` giảm dần ở 4 số (cọ thường ≥ snap 1 ≥ snap 50 ≥ snap 100), `parity` mean ≤ 1 và p95 ≤ 3, `pan` dx −120 dy −80 (±3), `contextmenu` toàn `true`. Nếu có test hỏng: **ghi nguyên văn tên test, trình duyệt và lỗi, KHÔNG chạy lại**, báo BLOCKED.
- [ ] **Bước 3:** Trước khi chạy bất kỳ lệnh e2e nào khác, sao chép `steps.txt`, `playwright.log`, `server.out` từ `target\review\g1d6a\e2e` sang `target\review\g1d6c3b2\`. Đếm trong `server.out`: `mat-khau`, `argon2`, `edp_session=` (kỳ vọng 0); đuôi RAW (0); `RAW_DECODE_LIMIT` (0); mã 5xx (0); trạng thái các yêu cầu `/masks` và `/preview` (chỉ 200 và 304). Không chép dòng log chứa tên tệp.

## Task 6: báo cáo

Báo trong tin nhắn: trạng thái từng task, lệnh và mã thoát, so với kỳ vọng, các dòng đo nguyên văn, số đếm log, bộ nhớ ảo trống trước từng task, kích thước dist, kết quả băm 23 tệp.
