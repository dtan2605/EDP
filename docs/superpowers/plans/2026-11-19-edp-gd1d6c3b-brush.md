# GĐ1d6c3b — Cọ và tinh chỉnh mặt nạ: kế hoạch thực thi

> **Cho subagent thực thi:** làm đúng từng bước, dùng đúng giá trị trong tài liệu này (không tự đổi, không nới kỳ vọng), không sửa mã hay test. Hỏng thì DỪNG, ghi nguyên văn tên test và lỗi, báo BLOCKED. Không `git init`, không commit (thư mục chưa là git repo). **Trả báo cáo trong tin nhắn trả về** (công cụ ghi tệp `.md` của subagent đã bị từ chối ở các lần trước).

**Mục tiêu:** Editor có **cọ**: nút **New area** (vùng tự vẽ, nhiều vùng), mục **Mask** (Paint, Add/Erase, Size, Hardness, Feather, Expand, Invert, Clear strokes) cho cả vùng tự vẽ lẫn Da, Nền, Người; nét cọ là dữ liệu vector trong Recipe, mặt nạ cuối do mã Rust chung dựng (trình duyệt, xem trước máy chủ, xuất file).

**Kiến trúc:** `edp-core` (nét `Stroke`, kiểm biên và giới hạn, `mask_resolve` dựng mặt nạ cuối trên lưới 1024), `edp-wasm::Editor` (`set_source_size`, `layer_mask`, `mask_grid`, đệm theo lớp), `edp-api` (`preview::masks_for` dựng mặt nạ cuối, chỉ chạy mô hình khi có lớp AI), `edp-auto render` (như vậy), `web/` (`BrushLayer`, `MaskTools`, `ScopeBar` có vùng tự vẽ, `RegionPanel`, `RegionOverlay` dùng mặt nạ cuối, `ZoomStage` chế độ vẽ, `regions.ts`). Engine và shader **không đổi**; không có API, bảng hay tệp mặt nạ mới.

**Công nghệ:** Rust, React 19, TypeScript, Vite, Vitest, Playwright (Chrome và Edge), máy chủ `edp-api` thật.

**Spec:** [docs/superpowers/specs/2026-11-19-edp-gd1d6c3b-brush-design.md](../specs/2026-11-19-edp-gd1d6c3b-brush-design.md) (đã duyệt 2026-11-19).

## Ràng buộc chung

- Tiếng Việt; tiền tố ID và tên trường giữ tiếng Anh. Không in, không chép tên tệp RAW vào báo cáo hay log; không mở ảnh.
- PowerShell 5.1: mỗi phiên chạy `. E:\tools\edp-env.ps1` và đặt `$env:npm_config_cache='E:\tools\npm-cache'`. Không dùng `Set-Content -Encoding utf8` hay `Out-File` cho `.py`, `.md`, `.csv`, `.json` (chèn BOM).
- **Bộ nhớ ảo trống:** chạy được khi ≥ 3 GB (ghi số đo vào báo cáo trước mỗi task nặng); dưới 3 GB thì DỪNG, báo BLOCKED. **Không có `edp-api.exe` nào đang chạy** (nếu có, DỪNG và báo; không kill tiến trình của chủ dự án: nó chặn build `edp-api`).
- `EDP_AUTO_CLI` và `EDP_RAW_CLI` là bản release ở `target\release`; mô hình ở `models\`; nếu thiếu `edp-raw-cli.exe` thì DỪNG và báo.
- `Copy-Item` giữ giờ sửa cũ nên cargo và vite có thể dùng cache cũ: sau khi chép phải đặt `LastWriteTime` về bây giờ (hàm `Copy-Manifest` dưới đây đã làm).
- Lệnh chạy lâu (cargo test, `cargo test --workspace` khoảng 50 phút, e2e khoảng 50 phút) chạy nền (`run_in_background`) và chờ thông báo; không poll ngắn. Build `edp-api` dùng `-j 2` (hoặc `-j 1` khi bộ nhớ ảo cạn).
- **Test GPU chạy tuần tự** (`-- --test-threads=1`): nhiều test cùng tạo adapter song song thì có lúc không tìm thấy adapter khớp.

## Hàm chép và kiểm băm

Bảng băm (SHA-256) **37 tệp** (13 trong `crates/`, 1 trong `tools/`, 23 trong `web/`) ở `docs/superpowers/plans/2026-11-19-edp-gd1d6c3b-manifest.sha256` (mỗi dòng `<băm>  <đường dẫn tương đối>`, hai khoảng trắng); thư mục thử là `E:\tools\probe\gd1d6c3b`. Dán hai hàm này vào phiên:

```powershell
$PROBE = "E:\tools\probe\gd1d6c3b"
$MANIFEST = "E:\Project\EDP\docs\superpowers\plans\2026-11-19-edp-gd1d6c3b-manifest.sha256"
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

## Cấu trúc tệp (37 tệp)

**Mới (13):** `crates/edp-core/src/mask_resolve.rs` (dựng mặt nạ cuối: nét, Expand, Feather, `resolve_layer_masks`), `crates/edp-core/tests/brush_reference.rs` và `crates/edp-core/tests/data/brush_reference.json` (so Rust với tham chiếu numpy), `crates/edp-engine/tests/brush_layers_parity.rs` (GPU so CPU với mặt nạ cuối), `tools/mask/brush_reference.py` (tham chiếu numpy độc lập, sinh tệp JSON), `web/src/editor/BrushLayer.tsx`, `MaskTools.tsx`, `useBrushSettings.ts`, `web/tests/brush.test.tsx` (30 test), `web/e2e/d6c3b.spec.ts` (e2e thật, 2 test).

**Sửa (24):** `crates/edp-core/src/layers.rs` (`Stroke`, `StrokeMode`, `LayerMask.strokes`, giới hạn, `has_mask_edits`, `mask_key` `layer:<id>`, `needs_ai_masks`) và `lib.rs`; `crates/edp-engine/src/reference/layers.rs` và `crates/edp-theme/src/apply.rs` (chỉ thêm `strokes: Vec::new()` vào literal `LayerMask`); `crates/edp-wasm/src/editor.rs`; `crates/edp-api/src/preview.rs`, `previews.rs` và `tests/previews.rs` (3 test mới); `crates/edp-auto/src/render.rs`; `web/src/editor/EditorWorkspace.tsx`, `RegionPanel.tsx`, `RegionOverlay.tsx`, `ScopeBar.tsx`, `ZoomStage.tsx`, `engine.tsx`, `regions.ts`, `useEditorSession.ts`, `web/src/screens/ResultScreen.tsx`, `web/src/i18n/en.json` và `vi.json` (324 khóa), `web/src/styles/components.css`, `web/tests/regions.test.ts`, `d6c3a.test.tsx`, `d6c2a.test.tsx`, `editorUi.test.tsx`, `beforeStall.test.tsx`, `web/e2e/d6c3a.spec.ts`.

Số đo của controller (thư mục thử, đã chạy trước khi viết plan): `cargo test -p edp-core` **47 passed** (lib) và `--test brush_reference` **1 passed** (lệch tối đa so với numpy 3,28e-6 trên 12 ca); `cargo test -p edp-engine --test brush_layers_parity` **5 passed** (3 backend: ΔE2000 tối đa 0,100781, lệch 8-bit tối đa 1; tile giống từng bit); `cargo test -p edp-api --test previews` **19 passed** (16 cũ và 3 mới); `tsc` 0; `check:i18n` **324**; Vitest **253 passed, 17 tệp**; `vite build`: JS **399560**, CSS **23503**, WASM **695085** (d6c3a: 655383, tăng có chủ đích vì thêm bộ dựng mặt nạ); Playwright (`-Grep "Cọ thật"`): Chrome 2 passed (2,9 phút và 32 s) và Edge 2 passed (3,3 phút và 40 s).

## Task 1: chép, kiểm băm

- [ ] **Bước 1:** Kiểm bộ nhớ ảo trống (≥ 3 GB) và không có tiến trình `edp-api`. Nạp môi trường (`. E:\tools\edp-env.ps1`; `$env:npm_config_cache='E:\tools\npm-cache'`); dán hai hàm trên.
- [ ] **Bước 2:** `Copy-Manifest "crates/"`, `Copy-Manifest "tools/"`, `Copy-Manifest "web/"`, rồi `Test-Manifest "crates/"` (kỳ vọng **`khop 13, khac 0`**), `Test-Manifest "tools/"` (**`khop 1, khac 0`**), `Test-Manifest "web/"` (**`khop 23, khac 0`**). Ghi băm 37 tệp.

## Task 2: kiểm tra tĩnh, Vitest, build

**Giao diện:** Consumes: Task 1. Produces: số đo tiêu chí 8, 9, 10 (phần Vitest), 12 (phần axe sẽ ở Task 4) của spec.

- [ ] **Bước 1:** Trong `web`: `npm run build:wasm` (thoát 0; sinh `web/src/wasm/pkg`, ghi kích thước `edp_wasm_bg.wasm`, kỳ vọng **695085 byte**); `npx tsc --noEmit` (thoát 0); `npm run check:i18n` (kỳ vọng **`324 khóa`**); `npx vitest run` **3 lần liên tiếp**: kỳ vọng cả ba **`Tests  253 passed (253)`** và **`Test Files  17 passed (17)`**.
- [ ] **Bước 2:** `npm run build` (thoát 0; ghi kích thước JS, CSS, WASM trong `web\dist\assets`; kỳ vọng WASM **695085 byte**, JS khoảng 399560, CSS khoảng 23503); `node ..\tools\web\check_licenses.cjs` (thoát 0, runtime 11 gói, 0 ngoài nhóm thoáng; không thêm gói nào); `node ..\tools\web\check_contrast.cjs` (thoát 0, mọi cặp đạt).

## Task 3: test Rust

**Giao diện:** Consumes: Task 1. Produces: số đo tiêu chí 1 đến 7 và 15 của spec.

- [ ] **Bước 1:** Kiểm bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án, chạy nền lần lượt (mỗi lệnh ghi log ra tệp trong `target\review\g1d6c3b\`): `cargo test -j 2 -p edp-core` (kỳ vọng lib **`47 passed`** và `brush_reference` **`1 passed`**; ghi dòng `lệch tối đa Rust so với numpy` bằng `-- --nocapture` ở lệnh `cargo test -j 2 -p edp-core --test brush_reference -- --nocapture`, kỳ vọng khoảng 3,3e-6); `cargo test -j 2 -p edp-engine --test brush_layers_parity -- --test-threads=1 --nocapture` (kỳ vọng **`5 passed`**; ghi 3 dòng `backend ...: 6 ca x 2 ảnh, ΔE2000 tối đa ..., lệch 8-bit tối đa ...`, kỳ vọng ΔE2000 tối đa khoảng 0,1006 đến 0,1008 và lệch 8-bit tối đa 1); `cargo test -j 2 -p edp-api --test previews` (kỳ vọng **`19 passed`**, gồm `a_brush_only_recipe_previews_without_the_model_but_an_ai_layer_still_needs_it`, `strokes_feather_and_expand_change_the_server_preview`, `put_accepts_valid_strokes_clamps_ranges_and_rejects_structure_errors`).
- [ ] **Bước 2: Toàn workspace** (kiểm test cũ vẫn đạt vì `edp-core` đổi). Đặt `$env:CARGO_INCREMENTAL="0"`, `$env:EDP_RAW_SAMPLES="E:\Project\EDP\spikes\samples"`, `$env:EDP_HIGHLIGHT_F32="E:\Project\EDP\target\review\c2\rebuild9.f32"`, `$env:EDP_EXPOSURE_F32="E:\Project\EDP\target\review\e1"`, `$env:EDP_SKIN_REF="E:\Project\EDP\target\review\e2\skin"`, `$env:EDP_SUBJECT_REF="E:\Project\EDP\target\review\g2g\subject_reference.json"`, `$env:EDP_RAW_CLI="E:\Project\EDP\target\release\edp-raw-cli.exe"`, `$env:EDP_AUTO_CLI="E:\Project\EDP\target\release\edp-auto.exe"` (cần bản `edp-auto` release mới: trước đó chạy `cargo build -j 2 --release -p edp-auto`, kỳ vọng thoát 0). Chạy nền `cargo test --workspace -j 2 -- --test-threads=1` (khoảng 50 phút). Kỳ vọng **0 failed** ở mọi dòng `test result`. Ghi tổng số test đạt (cộng các dòng `test result`; dự kiến khoảng 470 = 449 của GĐ1d6c3a và 21 mới: 12 ở `edp-core` lib, 1 `brush_reference`, 5 engine, 3 `edp-api`; sai khác nhỏ không phải lỗi nếu 0 failed, nhưng phải ghi con số thật).

## Task 4: e2e thật trên Chrome và Edge

**Giao diện:** Consumes: Task 1, 2 và `edp-auto` release mới của Task 3. Produces: số đo tiêu chí 10 đến 14 của spec.

- [ ] **Bước 1:** Kiểm lại bộ nhớ ảo (≥ 3 GB) và không có `edp-api`. Từ gốc dự án, sau `. E:\tools\edp-env.ps1` và `$env:npm_config_cache='E:\tools\npm-cache'`: chạy nền `powershell -NoProfile -File tools\web\run_e2e_web.ps1 -RawCount 3` (khoảng 50 phút, 1 job giải mã; kết quả ở `target\review\g1d6a\e2e\`). **Cần 3 RAW:** tệp thứ nhất có người, tệp thứ ba không có người.
- [ ] **Bước 2:** Kỳ vọng `steps.txt` có `playwright exit 0` và `RC 0`; `playwright.log` cuối **`36 passed`** (18 mỗi trình duyệt: d6a 7, d6b 3, d6c1 3, d6c2a 1, d6c3a 2, d6c3b 2). Ghi **nguyên văn** các dòng bắt đầu `d6c3b ` (mỗi trình duyệt: `d6c3b stroke`, `d6c3b local`, `d6c3b parity`, `d6c3b drag feather`, `d6c3b drag expand`, `d6c3b local-noperson`) và các dòng `d6c3a `, `d6c2a parity`, `d6c1 parity` như trước. Kỳ vọng của controller (cả Chrome và Edge): `d6c3b stroke` `sizeSpreadPx` **0**, `draws` khoảng 85; **`d6c3b local` `{"changed":29868,"outsideFractionOfChanged":0.0019,"insideMeanDelta":37.993,"insideFraction":0.0455}`** (test hỏng nếu `outsideFractionOfChanged` ≥ 0,1); **`d6c3b parity` mean 0,709, p95 2, max 9** (test hỏng nếu mean ≥ 4 hoặc max ≥ 40); `d6c3b drag feather` `sizeSpreadPx` 0, `medianGapMs` khoảng 47 đến 49; `d6c3b drag expand` `sizeSpreadPx` 0, `medianGapMs` khoảng 74 đến 81; `d6c3b local-noperson` `{"changed":32057,"outsideFractionOfChanged":0,"insideMeanDelta":67.729,"insideFraction":0.0479}`. Không chép tên tệp RAW.
- [ ] **Bước 3: Kiểm log máy chủ** (`server.out`): đếm dòng chứa `mat-khau`, `argon2`, `edp_session=` ở dạng **giá trị** (kỳ vọng **0**); dòng chứa `.nef`, `.arw`, `.cr2`, `.cr3` không phân biệt hoa thường (**0**); `RAW_DECODE_LIMIT` (**0**); mã `5xx` (**0**); `status=` của các yêu cầu `/masks`, `/preview`, `theme-preview` (chỉ `200` và `304`). **Không chép dòng log nào chứa tên tệp.**
- [ ] **Bước 4: Báo cáo.** Trả về trong tin nhắn: trạng thái (DONE hoặc BLOCKED), lệnh và mã thoát từng bước, kết quả so với kỳ vọng, các dòng `d6c3b ` nguyên văn, tổng test workspace, số đếm log máy chủ, bộ nhớ ảo trống trước từng task, kích thước dist, băm 37 tệp. Controller kiểm độc lập sau khi báo xong.

## Task 5 (controller): tài liệu

Cập nhật `docs/ux/ui-ux.md` (mục 4: cọ, vùng tự vẽ, Feather, Expand, Invert đã cài), `docs/data/data-model.md` (bảng `mask` không dùng), `docs/ml/mask-ai.md` (cọ), `docs/specs/recipe-theme.md` và `recipe.schema.json` (đã cập nhật), `docs/api/openapi.yaml` (POST `/masks` không dùng; đã cập nhật); viết `docs/gd1/GD1d6c3b-results.md`, `GD1d6c3b.json` và `docs/gd1/GD1d6c3b-huong-dan-duyet-co.md` (tiêu chí 16 của spec).

## Task 6 (chủ dự án): duyệt bằng mắt

Chủ dự án duyệt theo hướng dẫn (tiêu chí 16); controller ghi nhận xét nguyên văn và kết quả (PASS, PASS có điều kiện khai báo hoặc FAIL); cập nhật `CLAUDE.md` (hàng bảng spec d6c3b và đoạn trạng thái) và memory; nêu việc còn mở (d6c3c các thanh khác cho lớp, d6c2b Color grading và Đường cong, LUT hoãn, lệnh câu chữ, chủ đề cá nhân, d6d HTTPS, dọn revision cũ, chỉnh chi tiết auto-edit, WebSocket dự phòng, cảnh báo kích thước ZIP, d4 hoãn).

## Khai báo giới hạn đã biết trước khi thực thi

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Tốc độ: vẽ một nét 85 lần vẽ trong khoảng 2,2 đến 2,8 s (khoảng 20 đến 24 ms mỗi khung); kéo Feather khoảng 48 ms và Expand khoảng 74 đến 81 ms mỗi khung (Expand dựng lại cả lớp ở lưới 1024 mỗi lần đổi); chưa có ngưỡng đặt sẵn | số đo e2e, spec mục 8 | chủ dự án cảm nhận khi duyệt; nếu chậm thì xét bản tạm lưới 256 khi kéo (cần quyết định riêng) |
| 2 | Mặt nạ AI 256×256 thô (S-7); lưới mặt nạ cuối 1024 nội suy song tuyến tính nên biên cọ ở ảnh xuất nguyên độ phân giải mềm hơn một chút | spec mục 8 | |
| 3 | Công thức Expand và Feather (5% cạnh dài ở toàn thang, đĩa, ba lượt box blur), giới hạn nét (200, 1000, 20000), mặc định Size 3% và Hardness 50, lọc điểm cách `radius / 4`, phím `[` `]` `X` `Esc`, màu hổ phách của vùng tự vẽ, nhãn tiếng Việt là đề xuất của trợ lý | quy tắc 1 | chủ dự án đổi được |
| 4 | Recipe phình theo số nét (đến khoảng 120 KB) và mỗi lần lưu là một revision chứa cả Recipe; chưa dọn revision cũ | spec mục 8 | |
| 5 | Chưa so từng byte mặt nạ giữa WASM và native (không có `wasm-bindgen-test`); kiểm gián tiếp: ảnh Editor so ảnh xem trước máy chủ (native) trung bình 0,709, và xuất JPEG thành công | spec mục 8 | |
| 6 | Cọ cần chuột (chưa bàn phím, cảm ứng, bút áp lực, trình đọc màn hình); chưa Firefox; không HTTPS; e2e chỉ một ảnh có người và một ảnh không có người; so sánh ảnh xuất với Editor chỉ kiểm tải được JPEG (chưa so điểm ảnh) | ngoài phạm vi | |
| 7 | `check_licenses.cjs` không chạy được ở thư mục thử (junction `node_modules`), chỉ chạy được trong dự án (Task 2 Bước 2); không thêm gói npm hay Rust nào | thư mục thử | |
