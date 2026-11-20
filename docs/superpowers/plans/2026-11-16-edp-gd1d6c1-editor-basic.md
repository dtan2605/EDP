# GĐ1d6c1 — Giao diện: Editor cơ bản (xem trước realtime bằng WASM, thanh kéo Cơ bản, Tông, Màu): kế hoạch triển khai

> **Cho nhân viên thực thi (subagent):** dùng skill `superpowers:subagent-driven-development` (khuyến nghị) hoặc `superpowers:executing-plans`. Các bước dùng ô `- [ ]`. **Mã đã được controller viết, chạy và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d6c1`**; việc của bạn là chép đúng tệp, kiểm băm, chạy lệnh và báo số thật. Không tự viết hay sửa mã.

**Mục tiêu:** ở bước ③ người dùng kéo thanh trượt và thấy ảnh đổi ngay (WASM/WebGPU trong trình duyệt, proxy 1800 px), chỉnh nhóm Cơ bản, Tông, Màu và cân bằng trắng, Recipe tự lưu, Undo/Redo, lịch sử và Restore, Reset to auto, Before/After; xem trước khớp ảnh xuất (kể cả lớp da và nền); không có WebGPU thì xem ảnh của máy chủ như d6b.

**Kiến trúc:** `edp-wasm` thêm đối tượng `Editor` (giữ proxy và bản thu nửa trên GPU, mặt nạ, `render` ra RGBA8, `estimate_wb`); `edp-api` thêm `GET /v1/images/{id}/masks` (mặt nạ f16 256×256 da và người) và CSP `'wasm-unsafe-eval'`; `web/` thêm mô-đun `src/editor/` (chỉnh Recipe, máy trạng thái, vòng render kéo 900 px / thả 1800 px, tự lưu, WASM qua `engine.tsx`), màn `/images/:id/result` thành Editor (kèm `ServerPreview` dự phòng). Không đổi cơ sở dữ liệu, migration, schema Recipe, `edp-engine`, shader, `package-lock.json`.

**Công nghệ:** như d6b; **không thêm gói Rust hay npm nào**. Build WASM: `cargo` (target `wasm32-unknown-unknown`) và `wasm-bindgen` 0.2.130 (đã có ở `E:\tools\cargo\bin`) qua `npm run build:wasm`.

**Spec:** `docs/superpowers/specs/2026-11-16-edp-gd1d6c1-editor-basic-design.md` (đã duyệt 2026-11-16; mục 3 điểm 5 là quyết định sau spike S-10). Đọc toàn bộ. Spike: `docs/spikes/S-10-results.md`.

## Ràng buộc chung (áp cho mọi task)

- Tài liệu và trao đổi bằng **tiếng Việt**; tiền tố ID, tên trường, giá trị status giữ tiếng Anh.
- **Không `git init`, không commit** (CLAUDE.md quy tắc 6). Bỏ qua mọi bước "commit" trong skill.
- **Ghi tệp bằng công cụ Write (hoặc Edit)** hoặc `Copy-Item`; không dùng `Set-Content`, `Out-File`, `>` của PowerShell 5.1 để tạo `.rs`, `.ts`, `.tsx`, `.json`, `.css`, `.mjs`, `.ps1`, `.md` (chèn BOM; CLAUDE.md quy tắc 8).
- **Sau mỗi `Copy-Item` phải đặt `LastWriteTime` của tệp đích về thời điểm hiện tại** (cargo và vite có thể dùng cache cũ). Hàm chép ở mục "Hàm chép và kiểm băm" đã làm việc này.
- Mỗi phiên PowerShell trước khi chạy `cargo`, `wasm-bindgen` hoặc `npm`: khối môi trường ở mục "Khối môi trường". **Lệnh chạy nền (`run_in_background`) không tự nạp môi trường: đặt khối môi trường ngay trong lệnh đó.** Dùng `-j 1` cho `edp-api`.
- **Bộ nhớ (quan trọng):** máy này có lúc thiếu bộ nhớ ảo vì ứng dụng khác của chủ dự án. Trước mỗi bước build hoặc test nặng chạy `"{0:N1} GB" -f ((Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB)`. **Dưới 4 GB: dừng và báo controller** (không tự hạ tiêu chuẩn, không tự đóng ứng dụng của chủ dự án).
- **Tiến trình `edp-api.exe` đang chạy giữ tệp và chặn build/test của `edp-api`:** trước các bước cargo kiểm `Get-Process edp-api`; nếu có tiến trình, hoặc cargo báo `failed to remove file ...edp-api.exe: Access is denied`, **dừng và báo controller**; không tự dừng tiến trình.
- **Build lâu**: chạy lệnh nền và đợi thông báo hoàn tất; không chạy lại khi chưa thấy nó kết thúc. **Không chạy hai lệnh cargo cùng lúc.**
- **Không mở, không xem, không gửi ảnh ra ngoài máy.** Ảnh mẫu có thể chứa người; chỉ chạy script và đọc số. **Tên tệp RAW (kể cả trong đầu ra của test, log Playwright, thông điệp lỗi) không được ghi vào báo cáo hay tài liệu.** Playwright ghi ảnh chụp màn hình khi test hỏng (**có chứa ảnh của chủ dự án**): **không mở ảnh đó**; chỉ đọc `error-context.md` và log.
- Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; **mọi số ghi vào tài liệu phải lấy từ lệnh bạn đã chạy trong task** hoặc từ giá trị plan ghi rõ là "của controller".
- **Không sửa** `docs/brd`, `docs/srs`, `docs/diagrams`, `CLAUDE.md`, `docs/superpowers/specs/*`, và mọi tệp ngoài danh sách của task đang làm. `Cargo.lock` do cargo tự cập nhật (**không chép** `Cargo.lock`). **`web/src/wasm/pkg/` là sản phẩm sinh ra** bởi `npm run build:wasm`: không chép từ thư mục thử, không có trong bảng băm.
- **Không xóa đệ quy thư mục nào ngoài `web\dist`, `web\test-results`, `web\src\wasm\pkg` của dự án** (thư mục sinh ra bởi lệnh trong plan) và thư mục bạn tự tạo cho task.
- Gặp tình huống plan không nói đến, hoặc kết quả lệnh khác "Kỳ vọng": **dừng và báo controller** (BLOCKED hoặc NEEDS_CONTEXT); không tự đổi mã, không nới dung sai, không bỏ test.
- Báo cáo từng task ghi vào tệp báo cáo controller đưa, nêu lệnh đã chạy và kết quả thật.
- Log PowerShell 5.1 ghi bằng `*>` là UTF-16; đọc tệp kết quả của trình điều phối bằng Python `encoding="utf-8-sig"` (đặt `PYTHONIOENCODING=utf-8` khi in). `Get-Content` tệp UTF-8 phải có `-Encoding UTF8`.

## Khối môi trường (chạy đầu mỗi phiên PowerShell, từ `E:\Project\EDP`)

```powershell
. E:\tools\edp-env.ps1
$env:TEMP="E:\tools\tmp"; $env:TMP="E:\tools\tmp"; $env:CARGO_INCREMENTAL="0"
$env:npm_config_cache="E:\tools\npm-cache"
$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"
$env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"
$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"
$env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"
$env:EDP_SUBJECT_REF="E:\Project\EDP\target\review\g2g\subject_reference.json"
$env:EDP_RAW_CLI="E:\Project\EDP\target\release\edp-raw-cli.exe"
$env:EDP_AUTO_CLI="E:\Project\EDP\target\release\edp-auto.exe"
$env:EDP_E2E_MAPPING="E:\Project\EDP\target\review\g2d\ext\mapping.csv"
$env:EDP_MODEL_DIR="E:\Project\EDP\models"
Set-Location E:\Project\EDP
$PROBE = "E:\tools\probe\gd1d6c1"
```

`EDP_AUTO_CLI` và `EDP_RAW_CLI` là bản release đã build ở GĐ1d5d (`target\release`); nếu thiếu, **dừng và báo controller**. `wasm-bindgen` nằm trong `E:\tools\cargo\bin` (có sau `. E:\tools\edp-env.ps1`).

## Hàm chép và kiểm băm

Bảng băm đầy đủ (SHA-256) của **40 tệp** ở `docs/superpowers/plans/2026-11-16-edp-gd1d6c1-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`; 9 tệp `crates/`, 1 tệp `tools/`, 30 tệp `web/`). Dán hai hàm này vào phiên:

```powershell
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-16-edp-gd1d6c1-manifest.sha256"
function Copy-Manifest([string]$Prefix) {   # chép các tệp trong bảng có đường dẫn bắt đầu bằng $Prefix từ $PROBE sang dự án, đặt LastWriteTime
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $dst = Join-Path "E:\Project\EDP" $p
    New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
    Copy-Item (Join-Path $PROBE $p) $dst -Force
    (Get-Item $dst).LastWriteTime = Get-Date
  }
}
function Test-Manifest([string]$Prefix) {   # in số tệp khớp và số tệp khác của các dòng có đường dẫn bắt đầu bằng $Prefix
  $ok = 0; $bad = 0
  foreach ($l in Get-Content -Encoding UTF8 $MANIFEST) {
    $h, $p = $l -split '  ', 2
    if (-not $p.StartsWith($Prefix)) { continue }
    $f = Join-Path "E:\Project\EDP" $p
    if ((Test-Path $f) -and ((Get-FileHash $f -Algorithm SHA256).Hash.ToLower() -eq $h)) { $ok++ } else { $bad++; "KHAC: $p" }
  }
  "khop $ok, khac $bad"
}
```

## Khai báo giới hạn và điểm lệch (đã biết trước khi thực thi; Task 3 và kết quả chép vào)

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Kéo: đầy đủ Recipe ở 900 px (khoảng 57 ms, 17 fps); thả: đầy đủ Recipe ở 1800 px (khoảng 220 ms). Số đo S-10 trên máy này, Playwright headless, GPU không xác nhận tên | chủ dự án chọn sau spike (2026-11-16) | máy yếu hơn có thể chậm hơn; vẽ thẳng lên canvas WebGPU (đổi engine) là hướng nếu cần mượt hơn |
| 2 | WebGPU chỉ ở Chrome và Edge bản mới; không có WebGPU thì chỉ ảnh của máy chủ (WebSocket dự phòng chưa làm) | spec mục 1 | |
| 3 | Cân bằng trắng: ước lượng trên proxy; Manual từ As shot bắt đầu từ nghiệm ước lượng, không có thì 5500 K, tint 0; Auto báo "không đủ vùng trung tính" khi nằm vùng chết hay thiếu điểm | spec 4.1; ASM-010 (không có đáp án đúng) | |
| 4 | Mặt nạ f16 256×256 (lệch < 0,1% so với f32 lúc xuất); Restore một revision `auto` cũ có `mask_ev` khác thì mặt nạ đang nạp (theo revision mới nhất lúc mở) chưa tính lại | spec 4.3; chưa xử lý | lệch nhỏ ở lớp da và nền cho đến khi tải lại trang |
| 5 | Mỗi lần lưu là một revision `manual` (kể cả Undo, Redo, Restore); chưa gộp hay dọn lịch sử | spec mục 6 điểm 5 | lịch sử có thể dài (tối đa 100 bước hoàn tác trong phiên) |
| 6 | Bước nhảy thanh kéo, debounce 1 giây, nghỉ 150 ms trước khi render đầy đủ, thử lại sau 5 giây khi ngoại tuyến, phím `\` cho Before/After, giá trị 5500 K là đề xuất của trợ lý | quy tắc 1 | chưa hiệu chuẩn |
| 7 | Độ khớp trong e2e đo với JPEG 85 của máy chủ: từng điểm ảnh lệch trung bình 4,42 bậc (đa số là nén JPEG: S-10 cho thấy JPEG q85 một mình lệch trung bình tới 3,2 bậc trên ảnh này); **gộp khối 4×4 lệch trung bình 0,70, p95 2, tối đa 9** (số của controller). **Độ khớp chính xác (tối đa 1 bậc, 12 phép đo, kể cả lớp vùng) chỉ đo ở S-10 với bản tham chiếu CPU không nén** | không có tham chiếu không nén qua API | e2e không chứng minh khớp tới 1 bậc |
| 8 | Chưa thử: trình đọc màn hình thật, nhiều tab ngoài trường hợp 409, tải nặng, GPU nào được trình duyệt chọn, trình duyệt khác; WebGPU "headless" của Playwright | ngoài phạm vi | |
| 9 | Kích thước `edp_wasm.wasm` thay đổi (thêm `Editor` và `edp-analyze`): số mới công bố | spec mục 6 điểm 7 | trước: 1827930 byte; của controller: 1876784 byte |
| 10 | Không HTTPS; màu và bản dịch tiếng Việt cho chuỗi mới là đề xuất của trợ lý | như d6a, d6b | |

## Cấu trúc tệp

**Rust (9 tệp):** `crates/edp-api/src/{preview,previews,routes,web}.rs` (thêm `encode_masks`, `decode_masks`, handler `image_masks`, route `/masks`, CSP `'wasm-unsafe-eval'`), `crates/edp-api/tests/{previews,web}.rs` (thêm 5 test mặt nạ; test CSP), `crates/edp-wasm/{Cargo.toml,src/lib.rs,src/editor.rs}` (`Editor`; phụ thuộc `edp-analyze`).

**Công cụ (1 tệp):** `tools/web/run_e2e_web.ps1` (thêm tham số `-Grep`).

**Web (30 tệp):** mới: `src/api/{masks,recipe}.ts`, `src/components/ServerPreview.tsx`, `src/editor/` (14 tệp: `ConflictDialog.tsx`, `ControlsPanel.tsx`, `editorState.ts`, `EditorWorkspace.tsx`, `engine.tsx`, `f16.ts`, `FallbackHistory.tsx`, `HistoryPanel.tsx`, `recipeEdit.ts`, `Slider.tsx`, `useAutosave.ts`, `useEditorSession.ts`, `useRenderLoop.ts`, `wb.ts`), `scripts/build-wasm.mjs`, `tests/{editorPure.test.ts,editorUi.test.tsx}`, `e2e/d6c1.spec.ts`; sửa: `package.json` (script `build:wasm`, `build` gọi nó trước), `src/api/http.ts` (`ApiError.body`), `src/screens/ResultScreen.tsx` (Editor hoặc dự phòng), `src/i18n/{en,vi}.json`, `src/styles/components.css`, `e2e/d6b.spec.ts` (bước ③ là Editor), `src/components/ThemeCard.tsx` và `tests/app.test.tsx` (sửa race: trạng thái ảnh suy ra từ khóa, tiêu đề trang chờ bằng `waitFor`; Vitest 25 lần liên tiếp đạt 129).

**Mã ném đi (controller tự chép, không phải việc của subagent):** `spikes/s10_editor/`.

---

### Task 1: Rust (`edp-api` mặt nạ và CSP; `edp-wasm` Editor)

**Giao diện:** Produces: `edp_api::preview::{encode_masks, decode_masks, MASKS_MAGIC, MASKS_HEADER_BYTES}`; `GET /v1/images/{id}/masks` (200 nhị phân `EDPMASKS` f16 hai mặt nạ `skin`, `person` 256×256, khóa đệm `masks-ev<mask_ev:.6>`, `ETag`; **204** khi Recipe không có lớp; 409 `IMAGE_NOT_READY` và `NO_RECIPE`; 404; 401; 503 `MODEL_UNAVAILABLE`); CSP `script-src 'self' 'wasm-unsafe-eval'` (không `'unsafe-eval'`, không `'unsafe-inline'`); `edp_wasm::Editor` (`new`, `init`, `set_image`, `set_masks`, `render(recipe_json, half, full_long_edge)`, `image_sizes`, `estimate_wb`, `dispose`).

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB) và không có tiến trình `edp-api`. Chạy `Copy-Manifest "crates/"` rồi `Test-Manifest "crates/"`. Kỳ vọng: **`khop 9, khac 0`**. Ghi băm vào báo cáo.
- [ ] **Bước 2: Test mới** (nền; lần đầu biên dịch lại `edp-api` khoảng 3 đến 20 phút): `cargo test -j 1 -p edp-api --test previews --test web -- --test-threads=1`. Kỳ vọng: **`previews` `14 passed`** (9 của d6b và 5 mới: `masks_are_f16_soft_masks_cached_by_mask_ev`, `masks_need_layers_a_recipe_the_model_and_the_owner`, `masks_without_the_model_are_503_but_plain_recipes_still_204`, `masks_share_the_preview_semaphore`, `masks_binary_round_trips_and_clamps`) và **`web` `6 passed`** (kiểm CSP mới); không `warning` của crate dự án (đọc cả stderr: dùng `2>&1`).
- [ ] **Bước 3: Hồi quy `edp-api`** (nền): `cargo test -j 1 -p edp-api --lib --test api -- --test-threads=1`. Kỳ vọng: lib **`7 passed`**, `api` **`21 passed`**.
- [ ] **Bước 4: Build wasm** (nền): `cargo build -j 1 -p edp-wasm --target wasm32-unknown-unknown --release 2>&1`. Kỳ vọng: `Finished`, không `warning` của crate dự án. Ghi kích thước `target\wasm32-unknown-unknown\release\edp_wasm.wasm` (**của controller: 1876784 byte**; trước d6c1: 1827930). `cargo build -p edp-wasm` (native) vẫn thành công (crate rỗng trên native).
- [ ] **Bước 5: Báo cáo** (băm, lệnh, số test mỗi binary, tên 14 test của `previews`, warning, kích thước wasm, bộ nhớ ảo trống trước từng bước).

### Task 2: giao diện web (build WASM, kiểm kiểu, Vitest, build, giấy phép, tương phản)

**Giao diện:** Consumes: Task 1 (cần `edp_wasm.wasm` build được). Produces: `web/src/wasm/pkg/` (sinh), `web/dist`, 129 test Vitest.

- [ ] **Bước 1:** Chạy `Copy-Manifest "tools/"`, `Copy-Manifest "web/"`, rồi `Test-Manifest "tools/"` và `Test-Manifest "web/"`. Kỳ vọng: `tools/` **`khop 1, khac 0`**, `web/` **`khop 30, khac 0`**. Ghi băm. (`web\node_modules` đã có từ d6a; nếu thiếu thì `Set-Location web; npm ci`.)
- [ ] **Bước 2: Sinh cầu nối WASM** (nền; từ `web`): `npm run build:wasm`. Kỳ vọng: thoát 0, in `build:wasm xong`, có `web\src\wasm\pkg\{edp_wasm.js, edp_wasm.d.ts, edp_wasm_bg.wasm, edp_wasm_bg.wasm.d.ts}`. Ghi kích thước từng tệp (của controller: `edp_wasm_bg.wasm` khoảng 655 KB, `edp_wasm.js` khoảng 59 KB). **Phải làm bước này trước typecheck và Vitest** (chúng nhập `src/wasm/pkg`).
- [ ] **Bước 3: Kiểm kiểu, i18n, Vitest** (từ `web`): `npm run typecheck`, `npm run check:i18n`, `npm test`. Kỳ vọng: typecheck không lỗi; `check:i18n` cùng tập khóa (thoát 0; của controller: **257 khóa**; d6b 199); **Vitest `129 passed`** (**11 tệp test**; d6b 82: thêm `editorPure.test.ts` và `editorUi.test.tsx`). **Chạy Vitest 3 lần liên tiếp**: cả 3 lần `129 passed`; nếu có lần hỏng, ghi lần nào, test nào và dừng báo controller.
- [ ] **Bước 4: Build** (nền): `npm run build` (gồm `build:wasm`, `tsc`, `vite build`). Kỳ vọng: thoát 0, có `web/dist/index.html`, `web/dist/assets/*.js`, `*.css`, `*.woff2` và **một tệp `*.wasm`** trong `web/dist/assets`. Ghi kích thước từng loại (d6b: JS 332540 byte, CSS 16662 byte, phông 218512 byte).
- [ ] **Bước 5: Giấy phép và tương phản** (từ gốc dự án): `node tools\web\check_licenses.cjs` rồi `node tools\web\check_contrast.cjs`. Kỳ vọng: cả hai thoát 0; **runtime 11 gói**, 4 gói dev MPL-2.0 như d6a; tương phản "tat ca cap dat" (không đổi màu).
- [ ] **Bước 6: Báo cáo** (băm, kích thước `pkg`, kết quả từng lệnh, 3 lần Vitest, kích thước build gồm `.wasm`, giấy phép, tương phản, cảnh báo).

### Task 3: chạy thật trên máy chủ thật (Chrome và Edge)

**Giao diện:** Consumes: Task 1, 2. Produces: số đo tiêu chí 2, 4 đến 14.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 4 GB; **dưới 3 GB dừng và báo controller**). Không có tiến trình `edp-api` nào đang chạy; nếu có, dừng và báo controller.
- [ ] **Bước 2: Chạy trình điều phối** (nền, khoảng 15 đến 30 phút; khối môi trường trong lệnh): `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 2`. Nó dựng web (gồm WASM), `edp-api`, mở máy chủ thật ở cổng 18090 (`EDP_MAX_DECODE_JOBS=1`), chạy Playwright trên **Chrome và Edge** (13 test mỗi trình duyệt: 7 của d6a, 3 của d6b, 3 của d6c1), rồi dừng máy chủ. Kết quả ở `target\review\g1d6a\e2e\` (`steps.txt`, `playwright.log`, `report.json`, `server.out`; **thư mục này dùng chung tên với d6a, bị xóa và tạo lại**). Đọc `steps.txt` bằng Python `encoding="utf-8-sig"`. Kỳ vọng: `steps.txt` có `server up: True`, `playwright exit 0`, `server stopped: True`, `edp-raw-cli running: 0`, `RC 0`; `playwright.log` cuối: **`26 passed`**.
- [ ] **Bước 3: Chi tiết:** đọc `report.json` bằng Python và ghi bảng: mỗi test (13) × trình duyệt (2): `passed`/`failed`, thời gian (dùng tên test rút gọn, không tên tệp). Test d6c1: (1) Editor thật: dựng xong (WASM, proxy, mặt nạ), canvas 1800 px; độ khớp với ảnh `preview` của máy chủ; kéo bằng bàn phím không gọi mạng và vẽ bản thu nửa rồi bản đầy đủ; tự lưu revision `manual`; Undo, Redo (nút và phím); Lịch sử; Reset to auto; cân bằng trắng Manual; Before bằng giữ phím; xuất sau khi chỉnh; axe và cuộn ngang ở 4 độ rộng; (2) xung đột phiên bản (Use latest và Keep mine, Esc không đóng hộp thoại); (3) không có WebGPU (giả `navigator.gpu` vắng): thanh kéo khóa, ảnh của máy chủ, lịch sử. Mỗi test chạy qua fixture `guard`: **0 yêu cầu mạng ra nguồn gốc khác, 0 vi phạm CSP (kể cả khi biên dịch WASM), 0 lỗi JavaScript**.
- [ ] **Bước 4: Số đo độ khớp:** trong `playwright.log` tìm các dòng bắt đầu `d6c1 parity` (mỗi trình duyệt một dòng, JSON `{"pixel":{...},"blocks4":{...}}`); ghi nguyên văn **hai dòng đó** (không chứa tên tệp). Kỳ vọng (của controller, cả hai trình duyệt): `pixel` mean 4,418, p95 13, max 63; **`blocks4` mean 0,704, p95 2, max 9**. Test hỏng nếu `blocks4.mean` ≥ 4 hoặc `blocks4.max` ≥ 40.
- [ ] **Bước 5: Kiểm log máy chủ** (`server.out`): đếm dòng chứa `mat-khau`, `argon2`, `edp_session=` ở dạng **giá trị** (kỳ vọng **0**) và dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (kỳ vọng **0**), `RAW_DECODE_LIMIT` (kỳ vọng 0); đếm `status=` của các yêu cầu có `/masks` (kỳ vọng: toàn `200`; của controller: 6 dòng) và của `theme-preview` hoặc `/preview` (toàn `200`). **Không chép dòng log nào chứa tên tệp.**
- [ ] **Bước 6: Báo cáo** (lệnh, mã thoát, `26 passed`, bảng 26 dòng, hai dòng `d6c1 parity`, số dòng log, bộ nhớ ảo trống trước bước; không tên tệp RAW).

### Task 4: hồi quy toàn workspace, wasm, API bốn luồng

**Giao diện:** Consumes: Task 1 đến 3. Produces: số đo tiêu chí 15.

- [ ] **Bước 1: Bốn luồng API cũ** (nền, khoảng 8 đến 14 phút; kiểm bộ nhớ ảo ≥ 4 GB; khối môi trường trong lệnh): `powershell -NoProfile -File tools\api\run_e2e_ingest.ps1` (mặc định). Kỳ vọng: `steps.txt` ở `target\review\g1d5b\e2e\` có `ingest e2e exit 0`, `auth e2e exit 0`, `autoedit e2e exit 0`, `export e2e exit 0`, `RC 0` (số của d6b: 22/22, 24/24, 22/22, 23/23; đọc dòng cuối từng tệp kết quả bằng Python `utf-8-sig`).
- [ ] **Bước 2: Toàn workspace** (nền; khoảng 60 phút; **nạp đủ khối môi trường trong chính lệnh nền**): `cargo test --workspace -j 2 -- --test-threads=1 2>&1 | Out-File -Encoding utf8 target\review\g1d6c1\workspace_test.log` (tạo thư mục trước). Nếu biên dịch `edp-api` báo `rustc-LLVM ERROR: out of memory`: chạy `cargo test -j 1 -p edp-api --no-run` trước rồi chạy lại. Kỳ vọng: mọi binary `ok`, 0 `FAILED`; ghi **tổng số test** (cộng các dòng `test result: ok. N passed`): kỳ vọng **447** = 442 của GĐ1d6b + 5 (`edp-api --test previews`); ghi số thật và lý do nếu khác. Ghi số warning của crate dự án (đếm dòng bắt đầu `warning:` trong log có stderr; kỳ vọng 0). Đọc log bằng Python sau khi kiểm BOM (UTF-8 BOM hoặc UTF-16).
- [ ] **Bước 3: wasm:** `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2` rồi ghi kích thước `.wasm` (của controller: 1876784 byte; **thay đổi có chủ đích** so với d6b: 1827930) và `cargo tree -p edp-wasm --target wasm32-unknown-unknown | Select-String "edp-api|edp-auto|sqlx|axum|tokio|hyper|tower|multer|tract|zip"`: kỳ vọng **không có dòng nào** (`edp-analyze` được phép có mặt).
- [ ] **Bước 4: giấy phép Rust:** không thêm gói: số gói bên thứ ba bằng d6b (**368**, 0 ngoài nhóm thoáng) bằng cách chạy lại script tóm tắt giấy phép (`target\review\g1d6a\lic.py` hoặc `target\review\g1d6b\lic.py` cùng `meta.json` từ `cargo metadata --format-version 1 --locked`); nếu thiếu script thì viết lại bằng công cụ Write (đếm gói không phải thành viên workspace và liệt kê gói không chứa `MIT`, `Apache`, `BSD`, `ISC`, `Unicode`, `Zlib`, `Unlicense`, `CC0`, `0BSD`, `IJG`).
- [ ] **Bước 5: Kiểm baseline không đổi** (băm `docs/brd/brd.md`, `docs/srs/srs.md`, `docs/diagrams/diagrams.md` so với `*-v0.10.md`: phải giống) và **báo cáo.**

### Task 5 (controller): tài liệu

Controller cập nhật `docs/api/openapi.yaml` (`/masks`), `docs/ux/ui-ux.md` (2.3, 3, 5), `docs/architecture/architecture.md` (4.3, `edp-wasm`, `edp-api`, `web/`), `docs/security/security-privacy.md` (CSP `'wasm-unsafe-eval'`), `docs/ops/deployment.md` (build WASM bằng `npm run build:wasm`, thứ tự phải có `pkg/` trước typecheck và test), `docs/data/data-model.md` (đệm mặt nạ), rồi viết `docs/gd1/GD1d6c1-results.md` và `GD1d6c1.json` (mẫu `GD1d6b-results.md`, `GD1d6b.json`) và `docs/gd1/GD1d6c1-huong-dan-duyet-editor.md` (tiêu chí 17).

### Task 6 (controller): đóng

Chủ dự án duyệt bằng mắt (tiêu chí 17); controller ghi nhận xét nguyên văn và kết quả (PASS, PASS có điều kiện khai báo hoặc FAIL); cập nhật `CLAUDE.md` (hàng bảng spec d6c1, đoạn trạng thái) và memory; nêu việc còn mở (d6c2 thanh kéo còn lại, d6c3 lớp vùng, lệnh câu chữ, chủ đề cá nhân, d6d HTTPS, chỉnh chi tiết auto-edit, WebSocket dự phòng, cảnh báo kích thước ZIP).

---

## Tự rà soát (controller, đã làm)

- **Phủ spec mục 5:** 1 → Task 1; 2 → Task 1 (`web`), Task 3 (`guard`); 3 → S-10 (`S-10-results.md`) và Task 3 (độ trễ trong e2e không đo riêng); 4 → S-10 và Task 3 bước 4; 5 → Task 2 (Vitest) và Task 3; 6 → Vitest (`editorPure`, `editorUi`) và e2e; 7, 8 → Vitest và e2e (xung đột); 9 → Vitest và e2e (Undo, Redo, Lịch sử, Reset); 10 → e2e (Before, lớp vùng); 11 → Vitest và e2e (không WebGPU); 12 → `check:i18n`; 13 → Task 3 (axe, bàn phím); 14 → Task 3 (Chrome, Edge, bố cục); 15 → Task 4; 16 → Task 5; 17 → Task 6.
- **Số lượng tệp (đã đếm):** bảng băm 40 dòng = 9 (`crates/`) + 1 (`tools/`) + 30 (`web/`).
- **Số test dự kiến:** Rust `previews` 14 (+5), `web` 6; workspace 447; Vitest 129 (11 tệp); Playwright 26 (13 × 2).
- **Khác spec:** `Editor.render` nhận `half: bool` và `full_long_edge: u32` (spec 4.2 đã sửa theo quyết định 5); độ khớp trong e2e đo theo khối 4×4 vì JPEG của máy chủ (spec tiêu chí 4 chỉ nói "công bố số"); `ApiError` mang `body` để đọc `current` của 409; `ResultScreen` giữ tên tệp nhưng là Editor (và dự phòng).
