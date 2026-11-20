# GĐ1d6c2b — Color grading và Đường cong trong Editor: kế hoạch thực thi

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này (không tự đổi, không nới kỳ vọng), không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit. **Trả báo cáo trong tin nhắn trả về** (công cụ ghi tệp `.md` của subagent đã bị từ chối ở các lần trước).

**Mục tiêu:** Editor có nhóm **Color grading** (3 bánh xe Shadows, Midtones, Highlights: đĩa chọn màu + thanh Hue, Saturation, Luminance + Reset; thanh Blending, Balance; Reset color grading) và **trình sửa đường cong** (thêm, kéo, xóa điểm; phím; Input, Output; Reset curve) trong nhóm Tone.

**Kiến trúc:** chỉ `web/`: `curve.ts` (cài lại Fritsch-Carlson khớp `eval_curve` của Rust), `gradeDisc.ts` (hình học đĩa, màu Oklab), `recipeEdit.ts` (điều khiển `grade-*`, `gradeBlending`, `gradeBalance`, `setControls`, `resetWheel`, `resetGrading`), `GradingGroup.tsx`, `CurveEditor.tsx`, `ControlsPanel.tsx`, `EditorWorkspace.tsx` (`onEditMany`, `onCurve`), `useGroupState.ts` (nhóm `grade`). **Không đổi Rust, shader, API, schema**: WASM giữ nguyên 713296 byte.

**Spec:** [docs/superpowers/specs/2026-11-20-edp-gd1d6c2b-grading-curve-design.md](../specs/2026-11-20-edp-gd1d6c2b-grading-curve-design.md) (duyệt theo chỉ dẫn tự chủ của chủ dự án 2026-11-20).

## Ràng buộc chung

- Tiếng Việt; không in tên tệp RAW; PowerShell 5.1 (`. E:\tools\edp-env.ps1`, `$env:npm_config_cache='E:\tools\npm-cache'`); không dùng `Set-Content -Encoding utf8` hay `Out-File` cho `.py`, `.md`, `.csv`, `.json`.
- **Bộ nhớ ảo trống ≥ 3 GB** (ghi số đo trước mỗi task nặng), dưới 3 GB thì DỪNG. **Không có `edp-api.exe` đang chạy** (có thì DỪNG, báo; không kill tiến trình của chủ dự án).
- `EDP_RAW_CLI` và `EDP_AUTO_CLI` là bản release ở `target\release` (đã dựng ở d6c3b2); mô hình ở `models\`.
- `Copy-Item` giữ giờ sửa cũ: sau khi chép đặt `LastWriteTime` về bây giờ (hàm `Copy-Manifest` đã làm).
- e2e chạy nền (`run_in_background`), khoảng 40 phút; không chạy song song với lệnh GPU khác; không poll ngắn.

## Hàm chép và kiểm băm

Bảng băm **16 tệp** (0 trong `crates/`, 0 trong `tools/`, 16 trong `web/`) ở `docs/superpowers/plans/2026-11-20-edp-gd1d6c2b-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`, hai khoảng trắng); thư mục thử `E:\tools\probe\gd1d6c2b`.

```powershell
$PROBE = "E:\tools\probe\gd1d6c2b"
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-20-edp-gd1d6c2b-manifest.sha256"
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

## Cấu trúc tệp (16 tệp)

**Mới (8):** `web/src/editor/{curve.ts, gradeDisc.ts, GradingGroup.tsx, CurveEditor.tsx}`, `web/tests/{grading.test.ts, grading.test.tsx}`, `web/tests/data/curve_reference.json` (giá trị do chương trình Rust `curve.rs` in ra), `web/e2e/d6c2b.spec.ts`.

**Sửa (8):** `web/src/editor/{recipeEdit.ts, ControlsPanel.tsx, EditorWorkspace.tsx, useGroupState.ts}`, `web/src/i18n/{en.json, vi.json}` (349 khóa), `web/src/styles/components.css`, `web/tests/d6c2a.test.tsx` (kỳ vọng sáu nhóm).

Số đo của controller (thư mục thử, đã chạy trước khi viết plan): `tsc` 0; `check:i18n` **349 khóa**; Vitest **303 passed, 21 tệp** (264 cũ + 21 thuần + 18 giao diện; `evalCurve` khớp `eval_curve` của Rust, lệch ≤ 1e-9 ở cả 7 bộ điểm); `vite build`: JS **414072**, CSS **25317**, WASM **713296**; Playwright `-Grep "ng cong th"`: Chrome và Edge **2 passed** (2,4 phút mỗi trình duyệt). Dòng đo: `disc drag {"draws":6,"sizeSpreadPx":0}` (Chrome; Edge `"draws":8`), `grade {"hue":270,"lum":0,"sat":60}`, `base {"luma":81.689,"darkBlueMinusRed":11.821} graded {"luma":81.449,"darkBlueMinusRed":24.313}`, `curve noCurve {"luma":82.734,...} up {"luma":149.201,...}`, `curve drag {"draws":5,"sizeSpreadPx":0}`, `parity {"mean":0.691,"p95":2,"max":9}`.

## Task 1: chép, kiểm băm

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Nạp môi trường; dán hai hàm.
- [ ] **Bước 2:** `Copy-Manifest "web/"`; rồi `Test-Manifest "web/"`: kỳ vọng **`khop 16, khac 0`**.

## Task 2: web (trong `web`)

- [ ] **Bước 1:** `npm run build:wasm` (thoát 0, WASM **713296**); `npx tsc --noEmit` (0); `npm run check:i18n` (**`349 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  303 passed (303)`** và **`Test Files  21 passed (21)`**.
- [ ] **Bước 2:** `npm run build` (thoát 0; JS khoảng **414072**, CSS **25317**, WASM **713296**); `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (thoát 0).

## Task 3: e2e thật trên Chrome và Edge (toàn bộ)

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB), không có `edp-api`. Từ gốc dự án, sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 3 -Port 18102` (khoảng 40 phút).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`40 passed`** (20 mỗi trình duyệt: 38 cũ + 2 mới). Ghi **nguyên văn** các dòng `d6c2b ` (disc drag, grade, base, curve, parity) và `d6c3b2 coverage`, `d6c3b2 parity`. Kỳ vọng: `d6c2b parity` mean ≤ 1 và p95 ≤ 3; `d6c2b grade` hue 270 (±3), sat 60 (±3); `graded.darkBlueMinusRed` > `base.darkBlueMinusRed` + 2; `up.luma` > `noCurve.luma` + 3; `sizeSpreadPx` 0. Test hỏng: **ghi nguyên văn tên, trình duyệt và lỗi, KHÔNG chạy lại**, báo BLOCKED.
- [ ] **Bước 3:** Trước khi chạy bất kỳ lệnh e2e nào khác, sao chép `steps.txt`, `playwright.log`, `server.out` từ `target\review\g1d6a\e2e` sang `target\review\g1d6c2b\` (tạo thư mục nếu chưa có). Đếm trong `server.out` (bỏ mã ANSI): `mat-khau`, `argon2`, `edp_session=` (0); đuôi RAW (0); `RAW_DECODE_LIMIT` (0); mã 5xx (0); trạng thái `/masks` và `/preview` (chỉ 200 và 304). Không chép dòng log chứa tên tệp.

## Task 4: báo cáo

Báo trong tin nhắn: trạng thái từng task, lệnh và mã thoát, so với kỳ vọng, các dòng đo nguyên văn, số đếm log, bộ nhớ ảo trống trước từng task, kích thước dist, kết quả băm 16 tệp. (Rust không đổi so với GĐ1d6c3b2, nên không chạy lại `cargo test --workspace`.)
