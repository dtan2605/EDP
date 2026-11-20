# GĐ1d6c3a — Chỉnh theo vùng trong Editor (bộ chọn phạm vi và lớp phủ): kế hoạch thực thi

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này (không tự đổi, không nới kỳ vọng), không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit (thư mục chưa là git repo). **Trả báo cáo trong tin nhắn trả về** (công cụ ghi tệp `.md` của subagent đã bị từ chối ở các lần trước).

**Mục tiêu:** Editor (bước ③) có bộ chọn phạm vi **Toàn ảnh | Da | Nền | Người**: chọn vùng thì chỉnh riêng Exposure, Warmth, Opacity của lớp vùng đó (tự tạo lớp ở lần chỉnh đầu, sửa được cả lớp `auto-skin` và `auto-background` của auto-edit), thấy lớp phủ vùng trên ảnh, mặt nạ tải theo yêu cầu, khóa vùng khi ảnh không có người.

**Kiến trúc:** `web/` (hàm thuần `regions.ts`; `ScopeBar`, `RegionPanel`, `RegionOverlay`; `useEditorSession` có `masks.load`; `EditorWorkspace` nối phạm vi) và một thay đổi nhỏ bên Rust: `GET /v1/images/{id}/masks?force=1` (`crates/edp-api/src/previews.rs`). Không đổi engine, WASM, Recipe schema hay `edp-auto`.

**Công nghệ:** React 19, TypeScript, Vite, Vitest, Playwright (Chrome và Edge đã cài), máy chủ `edp-api` thật, Rust (`edp-api`).

**Spec:** [docs/superpowers/specs/2026-11-19-edp-gd1d6c3a-region-scope-design.md](../specs/2026-11-19-edp-gd1d6c3a-region-scope-design.md) (đã duyệt 2026-11-19).

## Ràng buộc chung

- Tiếng Việt; tiền tố ID và tên trường giữ tiếng Anh. Không in, không chép tên tệp RAW vào báo cáo hay log; không mở ảnh.
- PowerShell 5.1: mỗi phiên chạy `. E:\tools\edp-env.ps1` và đặt `$env:npm_config_cache='E:\tools\npm-cache'`. Không dùng `Set-Content -Encoding utf8` hay `Out-File` cho `.py`, `.md`, `.csv` (chèn BOM).
- **Bộ nhớ ảo trống:** chạy được khi ≥ 3 GB (ghi số đo vào báo cáo trước mỗi task nặng); dưới 3 GB thì DỪNG, báo BLOCKED. **Không có `edp-api.exe` nào đang chạy** (nếu có, DỪNG và báo; không kill tiến trình của chủ dự án).
- `EDP_AUTO_CLI` và `EDP_RAW_CLI` là bản release ở `target\release`; mô hình ở `models\`; nếu thiếu, DỪNG và báo.
- `Copy-Item` giữ giờ sửa cũ nên cargo và vite có thể dùng cache cũ: sau khi chép phải đặt `LastWriteTime` về bây giờ (hàm `Copy-Manifest` dưới đây đã làm).
- Lệnh chạy lâu (cargo test, e2e khoảng 30 phút) chạy nền (`run_in_background`) và chờ thông báo; không poll ngắn. Khi build `edp-api` mà bộ nhớ ảo cạn, dùng `-j 1` hoặc `-j 2`.

## Hàm chép và kiểm băm

Bảng băm (SHA-256) **23 tệp** (21 trong `web/`, 2 trong `crates/edp-api/`) ở `docs/superpowers/plans/2026-11-19-edp-gd1d6c3a-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`); thư mục thử là `E:\tools\probe\gd1d6c3a`. Dán hai hàm này vào phiên:

```powershell
$PROBE = "E:\tools\probe\gd1d6c3a"
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-19-edp-gd1d6c3a-manifest.sha256"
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

## Cấu trúc tệp (23 tệp)

**Mới (7):** `web/src/editor/regions.ts` (hàm thuần: `findRegionLayer`, `getRegionValue`, `setRegionValue`, `setRegionEnabled`, `removeRegionLayer`, `regionModified`, `regionOff`, `personFraction`, `regionPlane`), `web/src/editor/ScopeBar.tsx` (nhóm radio Toàn ảnh, Da, Nền, Người), `web/src/editor/RegionPanel.tsx` (Exposure, Warmth, Opacity, Bật/Tắt, Xóa), `web/src/editor/RegionOverlay.tsx` (lớp phủ vùng), `web/tests/regions.test.ts` (16 test thuần), `web/tests/d6c3a.test.tsx` (24 test giao diện và phiên), `web/e2e/d6c3a.spec.ts` (e2e thật, 2 test).

**Sửa (16):** `web/src/editor/EditorWorkspace.tsx` (phạm vi, lớp phủ, tự tải mặt nạ, bỏ danh sách lớp chỉ đọc; prop `masks` thay `masksFailed`), `web/src/editor/useEditorSession.ts` (`MasksApi`, `masks.load`, `epoch`), `web/src/editor/useRenderLoop.ts` (`maskEpoch`), `web/src/editor/recipeEdit.ts` và `Slider.tsx` (`SliderSpec`), `web/src/api/masks.ts` (`fetchMasks(id, force)`), `web/src/screens/ResultScreen.tsx`, `web/src/i18n/en.json` và `vi.json` (305 khóa: gỡ 3, thêm 18), `web/src/styles/components.css`, `web/tests/editorUi.test.tsx`, `d6c2a.test.tsx`, `beforeStall.test.tsx` (prop `masks`), `web/e2e/d6c1.spec.ts` (kiểm nút Skin thay vì danh sách lớp), `crates/edp-api/src/previews.rs` (tham số `force`), `crates/edp-api/tests/previews.rs` (2 test mới).

Số đo của controller (thư mục thử, đã chạy trước khi viết plan): `tsc` 0; `check:i18n` **305**; Vitest **210 passed, 16 tệp**; `cargo test -p edp-api --test previews masks`: **7 passed** (2 mới); `vite build`: JS **386483**, CSS **22530**, WASM **655383 (không đổi)**; Playwright (`-Grep "Vùng thật"`): Chrome 2 passed (3,2 phút và 49 s), Edge 2 passed (2,7 phút và 52 s).

## Task 1: chép, kiểm băm, kiểm tra tĩnh, Vitest, build

**Giao diện:** Produces: tệp trong dự án khớp bảng băm; build `web\dist` có bộ chọn phạm vi.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 3 GB) và không có tiến trình `edp-api`. Nạp môi trường (`. E:\tools\edp-env.ps1`; `$env:npm_config_cache='E:\tools\npm-cache'`); dán hai hàm trên.
- [ ] **Bước 2:** `Copy-Manifest "web/"` và `Copy-Manifest "crates/"`, rồi `Test-Manifest "web/"` (kỳ vọng **`khop 21, khac 0`**) và `Test-Manifest "crates/"` (kỳ vọng **`khop 2, khac 0`**). Ghi băm 23 tệp.
- [ ] **Bước 3:** Trong `web`: `npx tsc --noEmit` (thoát 0); `npm run check:i18n` (kỳ vọng **`305 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  210 passed (210)`** và **`Test Files  16 passed (16)`**.
- [ ] **Bước 4:** `npm run build` (thoát 0; ghi kích thước JS, CSS, WASM trong `web\dist\assets`; kỳ vọng WASM **655383 byte, không đổi**, JS khoảng 386483, CSS khoảng 22530); `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng); `node ..\tools\web\check_contrast.cjs` (thoát 0, mọi cặp đạt).

## Task 2: test Rust của edp-api

**Giao diện:** Consumes: Task 1 (tệp `crates/` đã chép). Produces: số đo tiêu chí 7 của spec.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án, chạy nền `cargo test -j 2 -p edp-api --test previews` (có thể mất 10 phút để biên dịch; chạy ngoài thư mục thử nên cargo dùng `target\` của dự án).
- [ ] **Bước 2:** Kỳ vọng **`test result: ok. 16 passed; 0 failed`**, trong đó có `masks_force_computes_for_a_recipe_without_layers` và `masks_force_still_needs_the_owner_a_recipe_a_ready_image_and_the_model`. Ghi nguyên văn dòng `test result` và hai tên test đó.

## Task 3: e2e thật trên Chrome và Edge

**Giao diện:** Consumes: Task 1 và Task 2. Produces: số đo tiêu chí 8 đến 12 của spec.

- [ ] **Bước 1:** Kiểm lại bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án, sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 3` (khoảng 30 phút, 1 job giải mã; kết quả ở `target\review\g1d6a\e2e\`). **Cần 3 RAW:** tệp thứ nhất có người, tệp thứ ba không có người; test dùng đúng hai tệp này.
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`32 passed`** (16 mỗi trình duyệt: d6a 7, d6b 3, d6c1 3, d6c2a 1, d6c3a 2). Ghi **nguyên văn** các dòng bắt đầu `d6c3a ` (mỗi trình duyệt: `d6c3a drag region`, `d6c3a local`, `d6c3a parity`, `d6c3a no-person detect ms`) và các dòng `d6c2a parity`, `d6c1 parity` như trước. Kỳ vọng của controller (cả Chrome và Edge): `d6c3a drag region` `sizeSpreadPx` **0**, `draws` khoảng 7 đến 9; `d6c3a local` `changed` 108946, `outsideFractionOfChanged` **0,0661** (test hỏng nếu ≥ 0,1), `insideMeanDelta` khoảng 49; **`d6c3a parity` mean 0,725, p95 2, max 10** (test hỏng nếu mean ≥ 4 hoặc max ≥ 40); `d6c3a no-person detect ms` khoảng 24000 (phụ thuộc máy; chỉ ghi nhận, không có ngưỡng). Không chép tên tệp RAW.
- [ ] **Bước 3: Kiểm log máy chủ** (`server.out`): đếm dòng chứa `mat-khau`, `argon2`, `edp_session=` ở dạng **giá trị** (kỳ vọng **0**); dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (**0**); `RAW_DECODE_LIMIT` (**0**); `status=` của các yêu cầu `/masks` và `/preview` hay `theme-preview` (chỉ `200` và `304`). **Không chép dòng log nào chứa tên tệp.**
- [ ] **Bước 4: Báo cáo.** Trả về trong tin nhắn: trạng thái (DONE hoặc BLOCKED), lệnh và mã thoát, kết quả từng bước, các dòng `d6c3a ` nguyên văn, số đếm log máy chủ, bộ nhớ ảo trống trước từng task, kích thước dist, băm 23 tệp.

Không chạy `cargo test --workspace` (chỉ đổi `previews.rs` và test của nó, không đổi crate nào khác; kết quả gần nhất ở d6c1: 447 passed, wasm 1876784 byte). Controller kiểm độc lập sau khi Haiku báo xong.

## Task 4 (controller): tài liệu

Cập nhật `docs/ux/ui-ux.md` (mục 4 mô tả bộ chọn phạm vi đã cài; mục 3 nêu d6c3a), viết `docs/gd1/GD1d6c3a-results.md`, `GD1d6c3a.json` và `docs/gd1/GD1d6c3a-huong-dan-duyet-vung.md` (tiêu chí 14 của spec); `docs/api/openapi.yaml` đã cập nhật tham số `force`; `docs/architecture` và `docs/security` nếu có nội dung bị lệch.

## Task 5 (chủ dự án): duyệt bằng mắt

Chủ dự án duyệt theo hướng dẫn (tiêu chí 14); controller ghi nhận xét nguyên văn và kết quả (PASS, PASS có điều kiện khai báo hoặc FAIL); cập nhật `CLAUDE.md` (hàng bảng spec d6c3a và đoạn trạng thái) và memory; nêu việc còn mở (**d6c3b cọ**, d6c3c các thanh khác cho lớp, d6c2b Color grading và Đường cong, LUT hoãn, lệnh câu chữ, chủ đề cá nhân, d6d HTTPS, chỉnh chi tiết auto-edit, WebSocket dự phòng, cảnh báo kích thước ZIP, d4 hoãn).

## Quyết định ngưỡng chốt khi viết plan

Spec mục 5 tiêu chí 8 để ngỏ ngưỡng "điểm ảnh đổi nằm ngoài vùng". Số đo thật ở thư mục thử: **6,61%** (điểm ảnh đổi hơn 3 bậc 8-bit mà mặt nạ dưới 0,05, mẫu mỗi 2 điểm; độ lệch trung bình ngoài vùng 1,07 bậc; trong vùng +49 bậc khi tăng 1,5 EV), nhiều hơn 5% đã đề xuất: nguyên nhân là điểm ảnh sáng ở sát viền mặt nạ, nơi trọng số thấp nhưng +1,5 EV vẫn đổi hơn 3 bậc. **Ngưỡng chốt: 10%** (đề xuất của trợ lý, rộng hơn số đo 1,5 lần; cho một ảnh và một lượng chỉnh), ghi vào giới hạn.

## Khai báo giới hạn đã biết trước khi thực thi

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Lần đầu chọn vùng ở ảnh chưa có mặt nạ mất khoảng 24 giây (ảnh không có người, bản `debug` của máy chủ, mô hình CPU, một job); spec dự đoán "vài giây" nay sửa theo số đo | số đo e2e | chủ dự án cảm nhận khi duyệt; bản release và cache sau đó nhanh hơn, chưa đo |
| 2 | Ngưỡng 10% điểm ảnh đổi ngoài vùng (số đo 6,61%) là đề xuất của trợ lý; đo trên một ảnh có người, một lượng chỉnh (+1,5 EV) | mục trên | |
| 3 | Mặt nạ 256×256 thô (S-7: IoU 0,83 da, 0,97 người); viền có thể lem; làm mịn guided filter không cải thiện (S-8); cọ để sửa là d6c3b | spec mục 6 | chủ dự án thấy khi duyệt |
| 4 | Chỉ Exposure, Warmth (thanh `temp` của lớp, ±100 = ±60 mired, khác thanh Kelvin toàn ảnh) và Opacity; các thanh khác cho lớp là d6c3c | engine chỉ hỗ trợ hai thanh | bảng vùng có ghi chú |
| 5 | Màu lớp phủ (Da hồng, Nền xanh dương, Người xanh lá), độ đậm tối đa 0,45, nhãn tiếng Việt (Độ ấm, Độ che phủ, Bật vùng), `id` lớp mới `region-<loại>`, bước thanh (Exposure 0,05, còn lại 1) | đề xuất của trợ lý | chủ dự án đổi được |
| 6 | Mỗi lần lưu là một revision; mặt nạ tính ở `mask_ev` của revision tự động, đổi mạnh phơi sáng toàn cục sau đó không tính lại mặt nạ | như d6c1, GĐ2g | |
| 7 | Thanh kéo làm tròn theo bước (Exposure 0,05) nên hiển thị 0,7 trong khi lớp `auto-skin` lưu 0,7098; Recipe giữ giá trị đầy đủ đến khi người dùng chỉnh | thiết kế thanh kéo | |
| 8 | Chưa thử: trình đọc màn hình thật, cảm ứng, Firefox; không HTTPS; e2e chỉ một ảnh có người và một ảnh không có người; chưa kiểm ảnh có người nhỏ (gần 5%) bằng ảnh thật (chỉ Vitest) | ngoài phạm vi | |
