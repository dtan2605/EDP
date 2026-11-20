# GĐ1d6c2a — Editor thêm HSL và Chi tiết: kế hoạch thực thi

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này (không tự đổi, không nới kỳ vọng), không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit (thư mục chưa là git repo).

**Mục tiêu:** Editor (bước ③) có thêm nhóm **HSL** (8 ô màu, chọn dải rồi chỉnh 3 thanh) và **Detail** (clarity, sharpen, khử nhiễu), nhóm thu gọn nhớ trạng thái, kéo thanh Detail giữ đúng phần đang kéo.

**Kiến trúc:** chỉ `web/` (không đổi Rust, API, Recipe schema hay hợp đồng WASM). Mô hình chỉnh Recipe mở rộng ở `recipeEdit.ts`; bảng điều khiển năm nhóm ở `ControlsPanel.tsx` với `HslPicker.tsx` và `useGroupState.ts`; quy tắc kéo ở `useRenderLoop.ts` (`withoutDetail(json, keep)`) và `EditorWorkspace.tsx`.

**Công nghệ:** React 19, TypeScript, Vite, Vitest, Playwright (Chrome và Edge đã cài), máy chủ `edp-api` thật.

**Spec:** [docs/superpowers/specs/2026-11-17-edp-gd1d6c2a-detail-hsl-design.md](../specs/2026-11-17-edp-gd1d6c2a-detail-hsl-design.md) (đã duyệt 2026-11-17).

## Ràng buộc chung

- Tiếng Việt; tiền tố ID và tên trường giữ tiếng Anh. Không in, không chép tên tệp RAW vào báo cáo hay log; không mở ảnh.
- PowerShell 5.1: mỗi phiên chạy `. E:\tools\edp-env.ps1` và đặt `$env:npm_config_cache='E:\tools\npm-cache'`. Không dùng `Set-Content -Encoding utf8` hay `Out-File` cho `.py`, `.md`, `.csv` (chèn BOM).
- **Bộ nhớ ảo trống:** chạy được khi ≥ 3 GB (ghi số đo vào báo cáo trước mỗi task nặng); dưới 3 GB thì DỪNG, báo BLOCKED. **Không có `edp-api.exe` nào đang chạy** (nếu có, DỪNG và báo; không kill tiến trình của chủ dự án).
- `EDP_AUTO_CLI` và `EDP_RAW_CLI` là bản release ở `target\release`; mô hình ở `models\`; nếu thiếu, DỪNG và báo.
- `Copy-Item` giữ giờ sửa cũ nên cargo và vite có thể dùng cache cũ: sau khi chép phải đặt `LastWriteTime` về bây giờ (hàm `Copy-Manifest` dưới đây đã làm).
- Lệnh chạy lâu (e2e khoảng 17 phút) chạy nền (`run_in_background`) và chờ thông báo; không poll ngắn.

## Hàm chép và kiểm băm

Bảng băm (SHA-256) **12 tệp** `web/` ở `docs/superpowers/plans/2026-11-17-edp-gd1d6c2a-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`); thư mục thử là `E:\tools\probe\gd1d6c2a`. Dán hai hàm này vào phiên:

```powershell
$PROBE = "E:\tools\probe\gd1d6c2a"
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-17-edp-gd1d6c2a-manifest.sha256"
function Copy-Manifest([string]$Prefix) {   # chép các tệp trong bảng có đường dẫn bắt đầu bằng $Prefix từ $PROBE sang dự án, đặt LastWriteTime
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
function Test-Manifest([string]$Prefix) {   # in số tệp khớp và số tệp khác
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

## Cấu trúc tệp (12 tệp, chỉ `web/`)

**Mới (4):** `web/src/editor/HslPicker.tsx` (hàng 8 ô màu radio và 3 thanh của dải đang chọn), `web/src/editor/useGroupState.ts` (trạng thái mở hay đóng nhóm, `localStorage` khóa `edp.editor.groups`), `web/tests/d6c2a.test.tsx` (13 test giao diện), `web/e2e/d6c2a.spec.ts` (e2e thật, 1 test).

**Sửa (8):** `web/src/editor/recipeEdit.ts` (6 điều khiển Chi tiết, 24 điều khiển HSL, `detailPart`, `groupModified`, `hslBandModified`), `web/src/editor/useRenderLoop.ts` (`withoutDetail(json, keep)` và `keepDetail`), `web/src/editor/EditorWorkspace.tsx` (`dragPart`), `web/src/editor/ControlsPanel.tsx` (năm nhóm), `web/src/i18n/en.json` và `vi.json` (288 khóa, thêm 24), `web/src/styles/components.css`, `web/tests/editorPure.test.ts` (31 test: 24 cũ sửa một test và thêm 7).

Số đo của controller (thư mục thử, đã chạy trước khi viết plan): `tsc` 0; `check:i18n` **288**; Vitest **164 passed, 13 tệp, 8 lần liên tiếp đều đạt**; Playwright Chrome và Edge (`-Grep "HSL và Chi tiết thật"`) đều 1 passed (2,3 và 2,2 phút); không đổi Rust nên wasm và `crates/` không đổi.

## Task 1: chép, kiểm băm, kiểm tra tĩnh, Vitest, build

**Giao diện:** Produces: tệp trong dự án khớp bảng băm; build `web\dist` có HSL và Chi tiết.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 3 GB) và không có tiến trình `edp-api`. Nạp môi trường (`. E:\tools\edp-env.ps1`; `$env:npm_config_cache='E:\tools\npm-cache'`); dán hai hàm trên.
- [ ] **Bước 2:** `Copy-Manifest "web/"`, rồi `Test-Manifest "web/"`. Kỳ vọng **`khop 12, khac 0`**. Ghi băm 12 tệp. Kiểm `crates/` và `tools/` không đổi bằng bảng băm của d6c1: `$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-16-edp-gd1d6c1-manifest.sha256"` rồi `Test-Manifest "crates/"` (**`khop 9, khac 0`**) và `Test-Manifest "tools/"` (**`khop 1, khac 0`**); sau đó đặt lại `$MANIFEST` về bảng của d6c2a.
- [ ] **Bước 3:** Trong `web`: `npx tsc -b` (thoát 0); `npm run check:i18n` (kỳ vọng **`288 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  164 passed (164)`** và **`Test Files  13 passed (13)`**.
- [ ] **Bước 4:** `npm run build` (thoát 0; ghi kích thước JS, CSS, WASM trong `web\dist\assets`; kỳ vọng WASM **655383 byte, không đổi**); `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (thoát 0, mọi cặp đạt).

## Task 2: e2e thật trên Chrome và Edge

**Giao diện:** Consumes: Task 1. Produces: số đo tiêu chí 6, 8, 9, 11, 12 của spec.

- [ ] **Bước 1:** Kiểm lại bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án (`E:\Project\EDP`), sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 2` (khoảng 17 phút, 1 job giải mã; kết quả ở `target\review\g1d6a\e2e\`).
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`28 passed`** (14 mỗi trình duyệt: d6a 7, d6b 3, d6c1 3, d6c2a 1). Ghi **nguyên văn** các dòng bắt đầu `d6c2a ` (mỗi trình duyệt bốn dòng: `d6c2a drag hsl`, `d6c2a drag clarity`, `d6c2a drag denoise`, `d6c2a parity`) và các dòng `d6c1 parity`, `d6c1 drag` như trước. Kỳ vọng của controller (Chrome): `d6c2a drag hsl` `sizeSpreadPx` 0, `draws` khoảng 10; `d6c2a drag clarity` `sizeSpreadPx` 0, `draws` khoảng 9; `d6c2a drag denoise` `sizeSpreadPx` 0, `draws` khoảng 20 (chạy 1,05 s); **`d6c2a parity` `blocks4` mean 0,708, p95 2, max 8** (test hỏng nếu `blocks4.mean` ≥ 4 hoặc `blocks4.max` ≥ 40); `d6c1 parity` `blocks4` mean 0,704, p95 2, max 9. Edge (đã chạy ở thư mục thử): `d6c2a drag hsl` `draws` 11, `clarity` 8, `denoise` 20, `sizeSpreadPx` 0 cả ba, `d6c2a parity` giống hệt Chrome. Không chép tên tệp RAW.
- [ ] **Bước 3: Kiểm log máy chủ** (`server.out`): đếm dòng chứa `mat-khau`, `argon2`, `edp_session=` ở dạng **giá trị** (kỳ vọng **0**); dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (**0**); `RAW_DECODE_LIMIT` (**0**); `status=` của các yêu cầu `/masks` và `/preview` hay `theme-preview` (toàn `200`). **Không chép dòng log nào chứa tên tệp.**
- [ ] **Bước 4: Báo cáo** ghi vào `target\review\g1d6c2a\report.md` (lệnh, mã thoát, các số trên, bộ nhớ ảo trống trước từng task, kích thước dist, băm 12 tệp). Trả về: trạng thái (DONE hoặc BLOCKED), kết quả từng bước, các dòng `d6c2a ` nguyên văn, số đếm log máy chủ, đường dẫn báo cáo.

Không chạy `cargo test --workspace` (không đổi Rust; kết quả gần nhất ở d6c1: 447 passed, wasm 1876784 byte). Controller kiểm độc lập sau khi Haiku báo xong.

## Task 3 (controller): tài liệu

Cập nhật `docs/ux/ui-ux.md` (mục 2.3 mô tả HSL và Chi tiết đã cài; mục 3 **thêm hàng Chi tiết** vào bảng điều khiển), viết `docs/gd1/GD1d6c2a-results.md`, `GD1d6c2a.json` và `docs/gd1/GD1d6c2a-huong-dan-duyet-hsl-chi-tiet.md` (tiêu chí 15 của spec).

## Task 4 (chủ dự án): duyệt bằng mắt

Chủ dự án duyệt theo hướng dẫn (tiêu chí 15); controller ghi nhận xét nguyên văn và kết quả (PASS, PASS có điều kiện khai báo hoặc FAIL); cập nhật `CLAUDE.md` (hàng bảng spec d6c2a và đoạn trạng thái) và memory; nêu việc còn mở (d6c2b Color grading và Đường cong, LUT hoãn, d6c3 vùng và cọ, lệnh câu chữ, chủ đề cá nhân, d6d HTTPS, chỉnh chi tiết auto-edit, WebSocket dự phòng, cảnh báo kích thước ZIP, d4 hoãn).

## Khai báo giới hạn đã biết trước khi thực thi

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Xem trước clarity và khử nhiễu là xấp xỉ so với ảnh xuất nguyên độ phân giải (engine chỉ co sharpen theo `scale`) | spec mục 4.6 | giao diện có ghi chú ở nhóm Detail |
| 2 | Kéo thanh khử nhiễu chậm hơn các thanh khác (khoảng 50 ms mỗi khung trong e2e); kéo thanh ngoài Chi tiết vẫn bỏ toàn bộ `detail` khi kéo | spec mục 4.4, S-10 | chủ dự án cảm nhận khi duyệt |
| 3 | Màu 8 ô HSL (minh họa), bước thanh (Radius 0,1; còn lại 1), thứ tự và mở sẵn các nhóm, bản dịch tiếng Việt mới là đề xuất của trợ lý | quy tắc 1 | chủ dự án đổi được |
| 4 | Độ khớp trong e2e đo gộp khối 4×4 với JPEG 85 của máy chủ (nén JPEG làm lệch từng điểm ảnh); độ khớp chính xác (tối đa 1 bậc) chỉ đo ở S-10 với bản không nén và chưa với giá trị HSL, Chi tiết bất kỳ | như d6c1 | |
| 5 | Mỗi lần lưu là một revision (kéo nhiều thanh HSL sinh nhiều revision) | như d6c1 | |
| 6 | Chưa thử: trình đọc màn hình thật, Firefox, cảm ứng; không HTTPS | ngoài phạm vi | |
