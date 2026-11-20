# GĐ1d6c1 — Giao diện: Editor cơ bản (xem trước realtime bằng WASM, thanh kéo Cơ bản, Tông, Màu) (thiết kế)

Ngày: 2026-11-16 · Trạng thái: **chờ chủ dự án duyệt**.

Lát thứ ba của (d6) giao diện web, và là lát đầu của d6c (Editor). (d6) gồm: d6a nền, đăng nhập, Thư viện (đã đóng, `docs/gd1/GD1d6a-results.md`); d6b chọn chủ đề, xem kết quả, xuất và tải (đã đóng, `GD1d6b-results.md`); **d6c1 Editor cơ bản (tài liệu này)**; d6c2 các thanh kéo còn lại (HSL, color grading, đường cong, LUT, chi tiết); d6c3 lớp vùng (sửa mặt nạ, cọ, `layerAdjust`); sau đó lệnh bằng câu chữ, chủ đề cá nhân; d6d HTTPS và đóng gói. (d4 DNG kèm XMP đã hoãn; chỉnh chi tiết auto-edit do chủ dự án nêu 2026-11-16, để sau.)

## 1. Mục tiêu và phạm vi

**Mục tiêu:** ở bước ③ người dùng **kéo thanh trượt và thấy ảnh đổi ngay** (xem trước realtime bằng WASM/WebGPU trên proxy, không gọi mạng khi kéo), chỉnh nhóm **Cơ bản, Tông, Màu**, Recipe tự lưu lên server, hoàn tác/làm lại, xem lịch sử, quay về kết quả auto, so sánh Trước/Sau. Xem trước khớp ảnh xuất (kể cả lớp da và nền của auto-edit).

**Trong phạm vi:**
- `edp-wasm`: đối tượng `Editor` giữ proxy và mặt nạ, `render` ra RGBA8 cho canvas, `estimate_wb` chạy trong trình duyệt (mục 4.2);
- API `GET /v1/images/{id}/masks` (mục 4.3);
- CSP thêm `'wasm-unsafe-eval'` (mục 4.4) và quy trình build WASM cho `web/`;
- Editor ở `/images/:id/result` (bước ③): canvas, bảng điều khiển ba nhóm (Exposure; White balance: As shot, Auto, Manual với Kelvin và Tint; Contrast, Highlights, Shadows, Whites, Blacks; Vibrance, Saturation), Undo/Redo, Reset to auto, Before/After, trạng thái lưu, lịch sử, danh sách lớp chỉ đọc;
- spike đo độ trễ trên Chrome và Edge của máy này (mục 7).

**Ngoài phạm vi:** HSL, color grading, đường cong, LUT, clarity, sharpen, khử nhiễu (d6c2); sửa hay vẽ vùng, cọ, `layerAdjust`, bật tắt lớp (d6c3); lệnh bằng câu chữ; chủ đề cá nhân và "Lưu thành chủ đề của tôi"; WebSocket dự phòng khi không có WebGPU (không có WebGPU thì chỉ xem ảnh của server, thanh kéo khóa); zoom, kéo ảnh, histogram; điện thoại và máy tính bảng; HTTPS (d6d); thay đổi schema Recipe, cơ sở dữ liệu, các endpoint cũ.

## 2. Căn cứ (tài liệu đã duyệt)

| Cần | Nguồn |
|---|---|
| Editor, thanh kéo, hành vi realtime, lưu, xung đột, lịch sử | `docs/ux/ui-ux.md` mục 2.3, 3, 5, 6 |
| Kiến trúc preview realtime bằng WASM, fallback | `docs/architecture/architecture.md` mục 4.3 |
| Khoảng giá trị và ngữ nghĩa các trường Recipe | `docs/specs/recipe-theme.md` mục 3 |
| API Recipe: `GET`/`PUT /recipe`, `/recipe/history`, `/recipe/restore`, kẹp biên, `base_revision`, 409 | spec d5c, `GD1d5c-results.md` |
| Proxy `GET /v1/images/{id}/proxy`, `mask_ev`, mặt nạ không lưu | spec d5b, d5d, d5c |
| Xem trước server, "Trước" (base), đệm | spec d6b, `GD1d6b-results.md`, `S-9-results.md` |
| `edp-wasm` (`render_rgb`), WebGPU trên Chrome và Edge, parity GPU và CPU | `crates/edp-wasm`, `GD1a-results.md` (tiêu chí 3, 4), `S-2` |
| Mặt nạ mềm da và người (softmax), lớp vùng | `GD2g-results.md`, `edp-mask`, `edp-core::layers` |
| `estimate_wb` (CPU thuần, build wasm32) | `GD2c-results.md`, `edp-analyze` |
| Hệ thiết kế, i18n, a11y, quy trình 4 bước | spec d6a, d6b |
| Chỉ tiêu hiệu năng hoãn đến khi có số đo | Q-009, DEC-018 |
| CSP chỉ mở chỉ thị cần thiết cho WASM | `docs/security/security-privacy.md` mục 3.4 |

## 3. Quyết định của chủ dự án trong phiên brainstorm (2026-11-16)

1. **Phạm vi lát đầu:** Editor cơ bản (xem trước realtime bằng WASM, nhóm Cơ bản, Tông, Màu, lưu Recipe, hoàn tác/làm lại, lịch sử, Trước/Sau); phần còn lại của Editor chia thành các lát sau (d6c2: thanh kéo còn lại; d6c3: lớp vùng).
2. **Lớp da và nền tự động:** thêm API mặt nạ để xem trước realtime **đúng như ảnh xuất** (không bỏ qua lớp).
3. **Bố cục và hành vi (phần A):** Editor ở `/images/:id/result`, bảng điều khiển bên phải; kéo thì render cục bộ không gọi mạng; thả thì chờ khoảng 1 giây rồi lưu (`PUT /recipe`, mỗi lần lưu là một revision `manual`); 409 hiện hộp "giữ bản của tôi / lấy bản mới nhất"; Undo, Redo, lịch sử và Restore; Reset to auto về revision `auto` gần nhất; Before/After bằng ảnh "Trước" của server; lớp da và nền hiện chỉ đọc; không có WebGPU thì khóa thanh kéo.
4. **Kỹ thuật (phần B):** `Editor` giữ ảnh trong WASM; API mặt nạ f16 256×256; thêm `'wasm-unsafe-eval'` vào CSP; **đo độ trễ trước** (không đặt ngưỡng; công bố số; hỏi chủ dự án nếu giật).
5. **Sau spike S-10 (2026-11-16, [docs/spikes/S-10-results.md](../../spikes/S-10-results.md)), chủ dự án chốt cách render khi kéo: đầy đủ Recipe ở 900 px khi đang kéo, đầy đủ Recipe ở 1800 px khi thả.** Số đo đưa ra khi chốt (Chrome 157 và Edge 157, WebGPU thật, 6 ảnh, trung vị): đầy đủ Recipe 1800 px 220 ms (khoảng 4,5 fps); đầy đủ Recipe 900 px 57 ms (khoảng 17 fps); bỏ phép chi tiết 1800 px 56 ms; bỏ phép chi tiết 900 px 16 ms (khoảng 60 fps); độ khớp với ảnh `preview` của server (cả lớp da và nền): lệch tối đa 1 bậc 8-bit, không điểm ảnh nào lệch hơn 1 bậc; `estimate_wb` giống hệt native.

## 4. Thiết kế

### 4.1 Màn hình và hành vi

**Bố cục** (`/images/:id/result`, bước ③ "Review & edit"): giữa là canvas ảnh (vừa khung, không zoom); phải là bảng điều khiển ba nhóm thu gọn được (Cơ bản, Tông, Màu); thanh trên gồm **Undo**, **Redo**, **Reset to auto**, **Before/After** (giữ hoặc bật), trạng thái lưu (`Saved`, `Saving…`, `Offline`, `Conflict`), liên kết **Change theme** và **Export**; **History** (danh sách revision) mở bằng nút. Màn d6b (ảnh JPEG của server) được dùng khi không có WebGPU hoặc khi WASM chưa sẵn sàng (làm ảnh tạm).

**Điều khiển** (khoảng giá trị theo `recipe-theme.md` mục 3; **bước nhảy là đề xuất của trợ lý**: Exposure 0,05 stop, các thanh ±100 bước 1, Kelvin bước 50, Tint bước 1):

| Nhóm | Điều khiển | Trường Recipe |
|---|---|---|
| Cơ bản | Exposure (−5…+5) | `base.exposure` |
| Cơ bản | White balance: As shot, Auto, Manual; Kelvin (2000…50000) và Tint (−150…+150) khi Auto hoặc Manual | `base.wb.{mode,kelvin,tint}` |
| Tông | Contrast, Highlights, Shadows, Whites, Blacks (−100…+100) | `tone.*` (không đụng `tone.curve`) |
| Màu | Vibrance, Saturation (−100…+100) | `color.vibrance`, `color.saturation` |

Mọi thanh: kéo; nhập số; phím mũi tên (±1 bước, Shift ±10 bước); nhấp đúp về giá trị mặc định (0, hoặc 0 của Recipe rỗng; Exposure về `0`); giá trị hiện cạnh thanh; mỗi thanh có `<label>` và `aria-valuetext`; thanh bị khóa khi chưa có ảnh xem trước.

**White balance.** Recipe `as_shot` không lưu Kelvin, nên giá trị khởi đầu của Manual lấy từ `estimate_wb(proxy, ev)` chạy trong trình duyệt (mục 4.2): chọn Manual từ As shot thì đặt Kelvin và Tint bằng ước lượng đó (`raw_kelvin`, `raw_tint`) để ảnh khởi đầu gần như không đổi; chọn Auto thì đặt `mode: auto` với Kelvin và Tint của ước lượng đã qua giới hạn thận trọng (như `apply_theme`, GĐ2c); kéo thanh Kelvin hoặc Tint ở As shot hoặc Auto tự chuyển sang Manual. Không đủ điểm trung tính để ước lượng thì Auto báo "Not enough neutral areas" và Manual bắt đầu từ 5500 K, tint 0 (giá trị đặt cố định, ghi rõ trong giao diện).

**Lưu và hoàn tác.**
- **Kéo:** chỉ đổi Recipe trong bộ nhớ và render lại cục bộ **ở 900 px, đầy đủ Recipe** (một lần render một lúc, mỗi khung hình chỉ render Recipe mới nhất, bỏ qua các lần kéo trung gian bị lỗi thời); **khi thả (hoặc sau khoảng 150 ms không có thay đổi mới) render lại đầy đủ Recipe ở 1800 px** và thay ảnh trên canvas; một thay đổi mới đến trong lúc render 1800 px thì lần render đó bị bỏ kết quả và quay về chế độ kéo.
- **Thả (hoặc nhập số, phím):** một "bước" hoàn tác; sau khoảng 1 giây không có thay đổi mới thì `PUT /v1/images/{id}/recipe` với Recipe hiện tại và `base_revision` đã biết; **tối đa một yêu cầu lưu đang chạy**, thay đổi mới trong lúc lưu được gộp vào lần lưu kế; thành công thì cập nhật `base_revision` và danh sách lịch sử, `clamped` (nếu có) hiện thành thông báo và Recipe được thay bằng bản đã kẹp.
- **409 `REVISION_CONFLICT`** (revision mới hơn do tab khác hoặc auto-edit): hộp "Keep mine / Use latest": *Keep mine* gửi lại với `base_revision` mới (phần `current`); *Use latest* nạp Recipe `current` và bỏ thay đổi cục bộ chưa lưu.
- **Mất kết nối:** trạng thái `Offline` (biểu ngữ như d6a), thay đổi vẫn nằm trong bộ nhớ và tự lưu khi có lại; rời trang khi còn thay đổi chưa lưu thì cảnh báo của trình duyệt.
- **Undo/Redo** (nút, Ctrl/Cmd+Z, Shift+Ctrl/Cmd+Z; không bắt phím khi đang gõ trong ô nhập): trong phiên đang mở, mỗi bước là một trạng thái Recipe; hoàn tác hay làm lại áp Recipe đó và kích hoạt lưu như một thay đổi bình thường (**mỗi lần lưu là một revision mới, không xóa lịch sử**).
- **History:** danh sách revision từ `GET /recipe/history` (nhãn `auto`, `manual`, `restore:N`, thời gian, chủ đề); **Restore** gọi `POST /recipe/restore` (tạo revision mới), nạp lại Recipe.
- **Reset to auto:** khôi phục revision `auto` gần nhất (qua `Restore`); nếu không có revision `auto` thì nút bị khóa.
- **Đổi chủ đề** vẫn ở bước ② (d6b); áp lại chủ đề lên ảnh đã có chỉnh tay hỏi xác nhận như cũ (409 `RECIPE_HAS_MANUAL_EDITS`).

**Before/After.** Dùng ảnh "Trước" của server (`GET /preview?base=1`, đã có ở d6b, có đệm): giữ phím (mặc định `\`) hoặc bấm nút để hiện, thả để về ảnh đang chỉnh; ảnh "Trước" nạp khi bấm lần đầu.

**Lớp vùng.** Recipe có `layers` (thường `auto-skin`, `auto-background`) thì hiện danh sách chỉ đọc kèm chú thích "Applied automatically; editing areas comes later"; xem trước realtime áp lớp đúng như ảnh xuất (mục 4.3).

**Không có WebGPU (hoặc `requestAdapter` thất bại):** thanh kéo, Undo, Redo bị khóa kèm thông báo "Live preview needs Chrome or Edge with WebGPU"; hiện ảnh JPEG của server như d6b (Trước/Sau, Change theme, Export vẫn dùng được); History và Restore vẫn dùng được.

### 4.2 `edp-wasm`: phiên Editor

Thêm vào `edp-wasm` (chỉ wasm32; `edp-engine` không đổi trừ phần nêu dưới) một đối tượng `#[wasm_bindgen] Editor`:

| Hàm | Việc làm |
|---|---|
| `Editor::new()` (async `init`) | tạo `Renderer` WebGPU một lần (dùng lại như `take_renderer` hiện nay, tránh `E_OUTOFMEMORY` do tạo thiết bị nhiều lần) |
| `set_image(width, height, rgb: Float32Array)` | nạp proxy (linear Rec.2020, f32) vào bộ nhớ WASM và upload lên GPU **một lần**, kèm một bản **thu nửa** (trung bình vùng 2×2 trong không gian tuyến tính, tính trong WASM) cũng upload một lần, cho chế độ kéo |
| `set_masks(width, height, skin: Float32Array, person: Float32Array)` | nạp mặt nạ mềm; dựng `LayerMasks` (`skin`, `person`, `background` = 1 − `person`) giống `edp-auto render` |
| `render(recipe_json, half: bool, full_long_edge) -> Uint8Array` (async) | render theo Recipe trên ảnh đã upload (`render_region_with_masks`; `half` chọn bản thu nửa), `scale` = cạnh dài ảnh dùng / `full_long_edge` (cạnh dài ảnh gốc, lấy từ `ImageItem`; chỉ sharpen dùng), trả RGBA8 sRGB (alpha 255) để vẽ bằng `putImageData`; các lần gọi tuần tự |
| `estimate_wb(ev) -> JSON` | gọi `edp_analyze::estimate_wb` trên ảnh đang giữ (kết quả: `applied`, `kelvin`, `tint`, `raw_kelvin`, `raw_tint`, `reason`) |
| `dispose()` | giải phóng ảnh, mặt nạ và texture |

`edp-wasm` thêm phụ thuộc `edp-analyze` (CPU thuần, đã build được wasm32 từ GĐ2a). `render_rgb` hiện có **giữ nguyên** (dùng cho các test trình duyệt cũ). `Editor` giữ `GpuImage` do `Renderer::upload` trả về (đã `pub`) và gọi `render_region_with_masks` (đã `pub`, `render.rs`) cho mỗi lần render, nên **không cần đổi `edp-engine`** và không đổi shader; golden test hiện có không bị ảnh hưởng. Spike (mục 7) kiểm xem cách này có đủ nhanh không.

**Độ phân giải khi kéo:** theo quyết định 5 (mục 3), kéo dùng bản thu nửa (900 px khi proxy 1800 px) đầy đủ Recipe, thả dùng proxy đầy đủ; bản thu nửa tính bằng trung bình vùng 2×2 trong WASM (spike S-10 dùng Lanczos của native; sai khác giữa hai cách thu nhỏ chỉ ảnh hưởng ảnh trong lúc kéo, không ảnh hưởng ảnh khi thả).

### 4.3 API mặt nạ ở `edp-api`

`GET /v1/images/{id}/masks` (cần phiên, chỉ ảnh của chính người dùng, ảnh `ready`; 404, 409 `IMAGE_NOT_READY`, 409 `NO_RECIPE`, 503 `MODEL_UNAVAILABLE`):
- Tính mặt nạ mềm **da** và **người** bằng `SkinModel::estimate_masks(proxy, mask_ev)` với `mask_ev` của revision mới nhất (`rev.mask_ev`, không có thì `recipe.base.exposure`): đúng như xuất file (d5d) và xem trước (d6b), nên vùng da và nền khớp ảnh xuất.
- Chỉ cần khi Recipe có lớp: Recipe không có lớp thì trả `204` (không có nội dung); client không gọi khi không cần.
- Phản hồi nhị phân `application/octet-stream`: tiêu đề 32 byte little-endian (magic `EDPMASKS`, version u32 = 1, width u32, height u32, số mặt nạ u32 = 2, dtype u32 = 1 (f16)) rồi hai mặt nạ f16 hàng trước (thứ tự: `skin`, `person`). Khoảng 262 KB (256 × 256 × 2 × 2 byte).
- Đệm ở `images/<id>/cache/masks-ev<mask_ev làm tròn 6 chữ số>.bin` (khóa theo `mask_ev`, không theo revision vì mặt nạ chỉ phụ thuộc ảnh và `mask_ev`), ghi nguyên tử; đi qua cùng semaphore `EDP_MAX_PREVIEW_JOBS` (đo 0,39 s trên proxy ở S-9). `ETag` và `If-None-Match` như d6b.
- **Độ chính xác:** mặt nạ lưu f16 (khi xuất là f32): lệch nhỏ hơn 0,1% giá trị mặt nạ, ghi vào giới hạn.

### 4.4 Build WASM và CSP

- **Build:** thêm script `npm run build:wasm` (từ `web/`): `cargo build -p edp-wasm --target wasm32-unknown-unknown --release` rồi `wasm-bindgen --target web --out-dir web/src/wasm/pkg` (công cụ `wasm-bindgen-cli` đã có ở `E:\tools\cargo\bin`, version khớp `wasm-bindgen = "=0.2.130"`); `npm run build` gọi `build:wasm` trước `vite build`; Vite tải `.wasm` bằng `new URL(..., import.meta.url)` (tệp băm trong `dist/assets`, `Content-Type: application/wasm` do `tower-http`). Thư mục `pkg/` là sản phẩm sinh ra, không đưa vào bảng băm của plan (kiểm bằng kích thước và test); **cần `E:\tools\edp-env.ps1` khi build**.
- **CSP:** `script-src 'self'` **thêm `'wasm-unsafe-eval'`** (cần để trình duyệt biên dịch WebAssembly); mọi chỉ thị khác giữ nguyên, **không** `unsafe-eval` và **không** `unsafe-inline`. Cập nhật hằng `CSP` ở `crates/edp-api/src/web.rs` và test `web.rs`; `security-privacy.md` mục 3.4.
- **Phông, script:** vẫn tự phục vụ; không CDN.

### 4.5 Lớp web

- `web/src/editor/` gồm: **`recipeEdit.ts`** (thuần: đọc và ghi các trường của nhóm Cơ bản, Tông, Màu theo đường dẫn; khoảng, bước, mặc định; kẹp biên như server), **`editorState.ts`** (máy trạng thái thuần: Recipe hiện tại, ngăn xếp hoàn tác và làm lại, `base_revision`, trạng thái lưu, xung đột, gộp thay đổi), **`useEditorSession.ts`** (nạp proxy, giải f16, mặt nạ, khởi tạo `Editor`, vòng render hết lỗi thời: mỗi khung hình chỉ render Recipe mới nhất, bỏ qua trung gian), **`useAutosave.ts`** (debounce 1 giây, một yêu cầu một lúc, 409, offline), **`wb.ts`** (chọn giá trị khởi đầu của White balance từ `estimate_wb`), **`f16.ts`** (f16 → f32).
- Màn `ResultScreen` đổi thành `EditorScreen` (cùng đường dẫn `/images/:id/result`); thành phần `Slider` có nhãn, ô nhập số, nhấp đúp, mũi tên; `HistoryPanel`, `ConflictDialog`.
- Lớp API: `api/masks.ts` (nhị phân), `api/recipe.ts` (`getRecipe`, `putRecipe`, `getHistory`, `restoreRevision`).
- Mọi chuỗi ở `en.json` và `vi.json` (cùng tập khóa; `npm run check:i18n`).

### 4.6 Khả năng tiếp cận và ngôn ngữ

Như d6a, d6b: thao tác trọn vẹn bằng bàn phím (thanh kéo là `input type="range"` hoặc `role="slider"` đầy đủ `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, `aria-valuetext`; ô số đi kèm); trạng thái lưu qua vùng `aria-live`; phím tắt không tranh phím của ô nhập; canvas có `role="img"` và nhãn mô tả; axe 0 `serious` hoặc `critical`; tương phản kiểm lại nếu thêm màu; không thêm gói npm chạy thật (kiểm giấy phép).

### 4.7 Kiểm thử

- **Rust (`edp-api`, không cần GPU):** `GET /masks` (đúng tiêu đề và kích thước, giá trị trong [0,1], đệm theo `mask_ev` và không tính lại, người khác 404, 401, ảnh chưa xong 409, chưa có Recipe 409, Recipe không lớp 204, thiếu mô hình 503, `ETag` và 304, semaphore); test `web.rs` cho CSP mới.
- **Vitest:** `recipeEdit` (khoảng, bước, mặc định, kẹp, nhấp đúp), `editorState` (hoàn tác, làm lại, gộp, lưu một yêu cầu một lúc, 409 giữ bản của tôi và lấy bản mới nhất, offline rồi tự lưu), `wb` (chọn Manual từ As shot, Auto, không đủ điểm), `f16`, `useAutosave` (đồng hồ giả), hộp thoại xung đột, History và Restore, trạng thái không có WebGPU (giả `navigator.gpu` vắng).
- **WASM trong trình duyệt (Playwright, Chrome và Edge, GPU thật):** khởi tạo `Editor` với proxy thật; so sánh `render` của trình duyệt với ảnh `preview` JPEG của server cho cùng Recipe và cùng kích thước (độ lệch 8-bit trung bình, p95, tối đa; có và không lớp) và `estimate_wb` của trình duyệt với giá trị native trên cùng proxy (script Rust hoặc số tham chiếu từ `edp-analyze`); **công bố số, ngưỡng so theo tiêu chí parity GPU và CPU của GĐ1a** (`GD1a-results.md` tiêu chí 3; không đạt thì ghi số và hỏi chủ dự án).
- **Playwright thật (Chrome, Edge, RAW thật, máy chủ thật):** đi hết ①→④ như d6b, rồi ở bước ③: kéo Exposure (canvas đổi, không có yêu cầu mạng trong lúc kéo), Recipe tự lưu (revision tăng, `label` `manual`), Undo, Redo, History, Restore, Reset to auto, Before/After, đổi Contrast và White balance Manual, lớp da và nền hiện chỉ đọc và render khớp server; giả mất kết nối rồi tự lưu; giả 409 từ tab thứ hai; giả không có WebGPU (xóa `navigator.gpu` bằng `addInitScript`) → thanh kéo khóa, vẫn xem ảnh của server; xuất sau khi chỉnh thì tệp tải về khớp ảnh trong Editor ở mức cho phép; axe; bàn phím (Tab tới thanh kéo, mũi tên, Ctrl+Z); bố cục 768, 1024, 1280, 1440 px; fixture `guard` (không mạng ra ngoài, không vi phạm CSP, không lỗi JavaScript).
- **Hồi quy:** `cargo test --workspace`, **kích thước wasm đổi (có `Editor` và `edp-analyze`: ghi số mới)**, bốn luồng API cũ, e2e d6a và d6b, giấy phép.

## 5. Tiêu chí ra

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | `GET /v1/images/{id}/masks` đúng hợp đồng 4.3 | test Rust |
| 2 | CSP chỉ thêm `'wasm-unsafe-eval'`; không vi phạm CSP khi tải WASM ở Chrome và Edge | test Rust, Playwright (`guard`) |
| 3 | **Số đo độ trễ** (spike, mục 7): thời gian nạp WASM, giải f16, `set_image`, `render` (proxy đầy đủ và giảm độ phân giải, có và không phép chi tiết), vẽ canvas, trên Chrome và Edge; công bố số; chủ dự án quyết nếu giật | script đo, ghi vào kết quả |
| 4 | Độ khớp: render trình duyệt với `preview` JPEG của server (có và không lớp) và `estimate_wb` với native; công bố số theo ngưỡng của GĐ1a | Playwright, script |
| 5 | Thanh kéo nhóm Cơ bản, Tông, Màu: khoảng, bước, mặc định, nhấp đúp, nhập số, mũi tên, kẹp; kéo đổi ảnh ngay không gọi mạng | Vitest, Playwright |
| 6 | White balance: As shot, Auto, Manual theo 4.1; khởi đầu từ `estimate_wb` | Vitest, Playwright |
| 7 | Lưu: debounce 1 s, một yêu cầu một lúc, `base_revision`, `clamped`, mỗi lần lưu một revision `manual` | Vitest, Playwright |
| 8 | 409 (giữ bản của tôi, lấy bản mới nhất); mất kết nối rồi tự lưu | Vitest, Playwright |
| 9 | Undo, Redo (nút và phím), History, Restore, Reset to auto (không xóa lịch sử) | Vitest, Playwright |
| 10 | Before/After; lớp da và nền hiện chỉ đọc và áp đúng như ảnh xuất | Playwright |
| 11 | Không có WebGPU: khóa thanh kéo, vẫn xem ảnh của server | Vitest, Playwright |
| 12 | i18n: hai tệp cùng khóa, không chữ viết cứng | `check:i18n`, Vitest |
| 13 | A11y: axe 0 serious/critical ở Editor; bàn phím trọn luồng (thanh kéo, Undo, Redo); tương phản | Playwright, `check_contrast.cjs` |
| 14 | Chrome và Edge; không thanh cuộn ngang ở 768, 1024, 1280, 1440 px; không mạng ra ngoài | Playwright |
| 15 | Hồi quy: workspace đạt, **kích thước wasm mới công bố**, bốn luồng API cũ, e2e d6a và d6b, giấy phép (Rust và npm) chỉ nhóm thoáng | lệnh |
| 16 | Tài liệu: `ui-ux.md` (2.3, 3, 5), `architecture.md` 4.3, `security-privacy.md` 3.4 (CSP), `deployment.md` (build WASM), `openapi.yaml` (`/masks`), `GD1d6c1-results.md`, hướng dẫn duyệt bằng mắt | đọc lại |
| 17 | Duyệt bằng mắt của chủ dự án (ghi nhận xét nguyên văn; PASS, PASS có điều kiện khai báo hoặc FAIL) | chủ dự án chạy theo hướng dẫn |

## 6. Rủi ro và giới hạn khai báo trước

1. **Độ trễ realtime (đã đo ở S-10, chủ dự án đã chốt cách xử lý):** đầy đủ Recipe ở 1800 px mất 220 ms (khoảng 4,5 fps) nên giật; do đó kéo ở 900 px (57 ms, khoảng 17 fps), thả ở 1800 px. Phần lớn chi phí là khử nhiễu (bỏ phép chi tiết: 56 ms ở 1800 px). Mỗi lần render đọc kết quả về CPU (readback) và đổi sang RGBA8 (thêm khoảng 14 ms): nếu sau này cần mượt hơn thì xét vẽ thẳng lên canvas WebGPU (cần đổi engine, ngoài phạm vi, hỏi chủ dự án). Số đo trên máy này, headless, GPU không xác nhận tên (adapter chỉ báo `BrowserWebGpu`); máy yếu hơn có thể chậm hơn.
2. **WebGPU chỉ có ở Chrome và Edge bản mới** (NFR-014): trình duyệt khác chỉ xem ảnh của server; WebSocket dự phòng không làm ở lát này.
3. **Ước lượng cân bằng trắng trên proxy** (1800 px) khác ước lượng trên ảnh đầy đủ lúc auto-edit (nhỏ, S-9: phân tích trên proxy lệch ít); Auto trong Editor có thể khác giá trị đã lưu lúc áp chủ đề một chút. Manual bắt đầu từ ước lượng chứ không phải Kelvin thật của ánh sáng cảnh (không có đáp án đúng, ASM-010).
4. **Mặt nạ f16 256×256** thô (chưa làm mịn mép; S-8): vùng da và nền ở xem trước giống ảnh xuất (cùng mặt nạ, khác độ chính xác số < 0,1%).
5. **Mỗi lần lưu là một revision** (kể cả Undo, Redo): lịch sử có thể dài; chưa gộp hay dọn revision.
6. **Bước nhảy của thanh kéo, 1 giây debounce, phím tắt Before/After, kích thước ảnh xem trước, giá trị Manual 5500 K khi không ước lượng được là đề xuất của trợ lý**; chưa hiệu chuẩn.
7. **Kích thước `edp-wasm.wasm` tăng** (thêm `Editor` và `edp-analyze`); số mới được công bố.
8. **Đồng thời nhiều tab/người:** chỉ có kiểm `base_revision` (409); không có khóa hay hợp nhất.
9. Không HTTPS (d6d): chỉ chạy qua `127.0.0.1`. Màu và bản dịch tiếng Việt cho chuỗi mới là đề xuất của trợ lý; chưa trình đọc màn hình thật.
10. Máy hay thiếu bộ nhớ ảo: giữ `EDP_MAX_DECODE_JOBS=1` khi chạy e2e; build `edp-wasm` và test trình duyệt cần GPU và Chrome, Edge đã cài.

## 7. Cách làm

1. Duyệt spec này.
2. **Spike đo độ trễ (đã làm 2026-11-16, S-10; số ở mục 3 điểm 5 và `docs/spikes/S-10-results.md`; mã ném đi ở `spikes/s10_editor/`; `Editor` trong `edp-wasm` là mã sản phẩm dự kiến).** Kế hoạch ban đầu: viết `Editor` trong `edp-wasm` (hoặc bản tối thiểu `set_image` và `render`), build bằng `wasm-bindgen --target web`, chạy trong Chrome và Edge (Playwright, GPU thật) với proxy thật của 3 đến 6 ảnh (5 gốc và ảnh bổ sung, mã `xNN`, không ghi tên tệp RAW): đo nạp WASM, giải f16, `set_image`, `render` (proxy đầy đủ, giảm một nửa, có và không phép chi tiết), vẽ canvas, p50 và p95 của 30 lần; đo độ khớp với `preview` của server; **báo chủ dự án các số này trước khi viết plan**; chủ dự án chốt hoặc đổi thiết kế (tiêu chí 3, 4).
3. Controller viết và chạy mã Rust và web ở thư mục thử, kiểm chứng; viết plan từ mã đã chạy; chủ dự án duyệt plan.
4. Subagent Haiku 5.5 chép tệp, kiểm băm, chạy lệnh theo plan; controller kiểm chứng độc lập; đóng bằng tài liệu và duyệt bằng mắt.

## 8. Điều chỉnh sau duyệt bằng mắt (2026-11-16)

Chủ dự án thử Editor và nhận xét nguyên văn: "thanh kéo mượt nhưng khi áp dụng lên ảnh preview thì cảm giác khá giật, ngoài ra hiện tại khi tôi để trang web 100% thì ảnh preview đang khá to, chỉnh sửa lại giúp tôi, ngoài ra cho phép zoom ảnh chỉ zoom ảnh chứ không zoom trang". Ba thay đổi, chỉ ở `web/` (không đổi Rust, API, Recipe hay hợp đồng WASM); chủ dự án chọn phương án ở mục 8.1 (2026-11-16).

1. **8.1 Mượt khi kéo (thay một phần quyết định mục 3 điểm 5).** Chẩn đoán (hai nguyên nhân): **(a) lỗi vòng render, nguyên nhân chính:** sau mỗi lần render xong, nếu đã có yêu cầu mới hơn thì kết quả bị bỏ không vẽ (`useRenderLoop`); kéo liên tục thì sự kiện đến nhanh hơn thời gian render nên gần như khung nào cũng bị bỏ và **ảnh chỉ đổi khi người dùng ngừng tay** (đo bằng e2e: 0 lần vẽ trong 0,74 giây kéo liên tục ở 60 Hz, dù thanh kéo vẫn mượt); **(b) chi phí render:** đầy đủ Recipe ở 900 px khoảng 57 ms (17 hình/giây, S-10), mỗi khung còn đặt lại kích thước canvas (xóa và cấp lại bộ nhớ). **Sửa (a):** bản tạm khi kéo **luôn được vẽ khi xong** dù đã có yêu cầu mới hơn (vẫn chỉ render yêu cầu mới nhất khi bắt đầu một lượt); chỉ bản đầy đủ đã cũ thì bỏ để ảnh không nháy về bản lỗi thời. **Chủ dự án chọn "bỏ chi tiết lúc kéo":** khung xem tạm khi kéo dùng Recipe **không có `detail`** (khử nhiễu, clarity, sharpen: S-10 đo khoảng 16 ms ở 900 px); thả hoặc dừng `IDLE_FULL_MS` (150 ms) thì render đầy đủ ở 1800 px như cũ nên **ảnh cuối và Recipe đã lưu không đổi** (chỉ bản vẽ tạm bỏ `detail`, `withoutDetail` ở `useRenderLoop.ts`). Hệ quả: ảnh hơi nhiễu lúc kéo rồi mịn lại khi thả. Canvas chỉ đặt lại kích thước khi kích thước đổi.
2. **8.2 Ảnh vừa khung.** Khung ảnh có chiều cao `clamp(320px, 100vh - 240px, 1000px)`; ảnh co vừa khung (không cắt, căn giữa), không cao quá màn hình ở 100% trình duyệt. Bảng thanh kéo bên phải có chiều cao tối đa bằng khung ảnh (cùng công thức) nên **trang không cuộn dọc** ở trạng thái bình thường (đo ở 1440×900: 900 trên 900 px).
3. **8.3 Zoom riêng ảnh (`ZoomStage`, `zoom.ts`).** Lăn chuột hoặc chụm ngón (touchpad gửi sự kiện lăn kèm Ctrl) trên ảnh thì phóng thu ảnh quanh con trỏ và `preventDefault` (trình nghe `wheel` không thụ động) nên **không phóng cả trang**; kéo chuột để di chuyển khi đã phóng; nhấp đúp chuyển Vừa khung và 100%; thanh nhỏ ở góc khung có **−, mức %, +, Fit, 100%**; phím `+`, `-`, `0` (vừa khung), `1` (100%), bỏ qua khi gõ chữ, kèm Ctrl, Cmd, Alt hoặc có hộp thoại mở (Ctrl+`+` và Ctrl+`-` vẫn là phóng trang của trình duyệt khi không đứng trên ảnh). Phóng thu bằng `transform` của CSS: không render lại, canvas và ảnh "Trước" cùng một khung nên khớp khi zoom. `scale` là điểm màn hình trên một điểm proxy (100% = 1:1 so với proxy 1800 px), tối đa 400%, tối thiểu là mức vừa khung. **Giới hạn khai báo:** Editor chạy trên proxy 1800 px nên phóng hơn 100% chỉ là phóng to bản proxy, không có thêm chi tiết của ảnh gốc; khi đang phóng và kéo thanh, khung tạm 900 px bị phóng to nên mờ hơn cho tới khi thả (render theo vùng nhìn thấy cần đổi engine, ngoài phạm vi). Chưa có: chụm ngón trên màn hình cảm ứng, phím mũi tên để di chuyển.
4. **Tiêu chí thêm vào mục 5:** 18 (ảnh vừa khung ở 1440×900 và 1280×720: khung và canvas không vượt đáy khung nhìn), 19 (zoom: sự kiện lăn và Ctrl+lăn bị `preventDefault`, trang không phóng, nút, phím, kéo, nhấp đúp), 20 (độ mượt khi kéo: số lần vẽ bản tạm trong 1 giây kéo ở 60 Hz, số đo công bố); kiểm bằng Vitest (`zoom.test.tsx`, `editorUi.test.tsx`) và Playwright (`d6c1.spec.ts`, Chrome và Edge). Tiêu chí 17 (duyệt bằng mắt) chạy lại sau điều chỉnh.
5. **8.4 Ảnh nhảy cỡ khi kéo (chủ dự án báo sau khi thử bản điều chỉnh, 2026-11-17: "khi kéo các thanh thì ảnh preview bị nhảy kích thước liên tục thay đổi kích thước gây khó chịu").** Đo trên Chrome có thanh cuộn thật (Playwright mặc định ẩn thanh cuộn; thăm dò tạm `zz_layout_probe`, mã ném đi): trong lúc một lần render đang chạy, canvas hiện đúng kích thước bitmap (900×599) thay vì co theo khung (1006×670), rồi nhảy lại khi render xong. **Nguyên nhân:** `Editor.image_sizes()` (WASM) trả mảng **rỗng** khi một lần render đang chạy (ảnh đang được động cơ mượn qua `await`), `EditorWorkspace` đọc nó mỗi lần dựng lại nên `ZoomStage` mất kích thước ảnh và bỏ kiểu của khung phóng thu. **Sửa:** `EditorWorkspace` giữ kích thước hợp lệ gần nhất (`sizesRef`), không dùng giá trị rỗng. Thêm tiêu chí 21.
6. **Tiêu chí 21 (thêm vào mục 5):** kích thước ảnh trên màn hình không đổi (quá 1 px) trong lúc kéo thanh; kiểm bằng Vitest (động cơ giả trả `imageSizes()` rỗng khi đang render: khung giữ kích thước; hỏng khi bỏ bản sửa) và Playwright (`sizeSpreadPx` của `d6c1 drag`, Chrome và Edge).
