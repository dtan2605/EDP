# Kiến trúc hệ thống và ADR — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp, chờ duyệt cùng spec `docs/superpowers/specs/2026-11-08-edp-auto-edit-design.md`

Tài liệu này chi tiết hóa mục 2–3 của spec. Các số đo (độ trễ, dung lượng, kích thước) ghi "Đề xuất" là giá trị khởi điểm để kiểm chứng ở GĐ0, chưa phải cam kết.

## 1. Bối cảnh hệ thống

```
 Người dùng (trình duyệt)
        │ HTTPS: REST + WebSocket
        ▼
 ┌─────────────── Server (một máy, có GPU) ───────────────┐
 │ edp-api (axum)                                          │
 │   ├─ Auth/session        ├─ Job queue (trong process)   │
 │   ├─ Storage (local/S3)  └─ Metadata (SQLite)           │
 │ Worker (cùng process, tách thread/subprocess)           │
 │   ├─ edp-raw      LibRaw → ảnh linear                   │
 │   ├─ edp-analyze  thống kê ảnh + chọn tham số Theme     │
 │   ├─ edp-mask     tract-onnx (CPU, ADR-012)             │
 │   ├─ edp-inpaint  LaMa + harmonic (CPU, ADR-013)        │
 │   ├─ edp-auto     CLI auto-edit trọn gói (GĐ2e)         │
 │   ├─ edp-engine   wgpu/WGSL (native, headless)          │
 │   └─ edp-export   encoder + DNG + XMP + .cube           │
 └─────────────────────────────────────────────────────────┘
        ▲
        │ tải edp-engine.wasm + shader (WebGPU) cùng bundle web
```

Hệ thống ngoài: không có tích hợp bên thứ ba bắt buộc ở MVP. Tùy chọn: S3 tương thích cho lưu trữ, OIDC cho đăng nhập (chưa quyết, xem Q trong SRS).

## 2. Cấu trúc workspace Rust (đề xuất)

| Crate | Trách nhiệm | Phụ thuộc chính |
|---|---|---|
| `edp-core` | Kiểu dữ liệu dùng chung: `Recipe`, `Theme`, `ImageBuf` (f16/f32), không I/O, không GPU; kiểu `OutputSpace` dùng chung (GĐ1d1b) | serde |
| `edp-engine` | `render(recipe, image) -> image` bằng wgpu. Biên dịch được cả native và `wasm32` | wgpu, edp-core |
| `edp-raw` | Decode RAW → linear, đọc metadata, ma trận màu | LibRaw (FFI, link động) |
| `edp-analyze` | Histogram, ước lượng phơi sáng/WB, nhận dạng đặc điểm cảnh, áp quy tắc thích ứng của Theme (GĐ2a đã cài: chuẩn hóa phơi sáng và chống cháy sáng, `docs/gd2/GD2a-results.md`; GĐ2c: ước lượng cân bằng trắng tự động `estimate_wb`, `docs/gd2/GD2c-results.md`; vùng khuôn mặt, mask chưa cài) | edp-core |
| `edp-theme` | Theme, quy tắc `when/then`, `auto_edit` sinh Recipe khởi đầu (GĐ2b, `docs/gd2/GD2b-results.md`); ghi `base.wb` tự động khi chủ đề đặt `normalize.wb: auto` (GĐ2c, `docs/gd2/GD2c-results.md`); CPU thuần, build được wasm32 nhưng chưa nằm trong `edp-wasm` | edp-core, edp-analyze |
| `edp-mask` | Chạy model ONNX bằng `tract-onnx` (GĐ2d đã cài: `skin_fraction` từ model MediaPipe `selfie_multiclass_256x256`, kiểm SHA-256 trước khi nạp, `docs/gd2/GD2d-results.md`, `models/MODEL.md`); chỉ native; hậu xử lý mask (feather, guided filter) chưa làm | edp-core, tract-onnx, sha2 |
| `edp-auto` | CLI auto-edit trọn gói (GĐ2e, `docs/gd2/GD2e-results.md`): nối `edp-raw` (giải mã trong tiến trình con có giới hạn), `edp-analyze`, `edp-theme`, `edp-mask`, `edp-engine` (render tile nguyên độ phân giải) và `edp-export` (một hoặc nhiều định dạng); mỗi ảnh ra ảnh xuất, bản xem trước, Recipe JSON và báo cáo; chỉ native, cần GPU NVIDIA qua Vulkan | edp-raw, edp-analyze, edp-theme, edp-mask, edp-engine, edp-export |
| `edp-export` | JPEG/PNG/WebP/TIFF16, Linear DNG, DNG gốc, XMP, .cube | mozjpeg, libwebp, tiff, dnglab (GĐ1d1 đã cài phần xuất chính xác sRGB bằng `png`, `tiff`, `jpeg-encoder`, `webp` (libwebp) và `moxcms` thay cho `mozjpeg`; phần còn lại chưa cài, `docs/gd1/GD1d1-results.md`; GĐ1d1b: kiểu `OutputSpace` dùng chung, thêm đích Display P3, AdobeRGB, ProPhoto, Rec.2020, `docs/gd1/GD1d1b-results.md`) |
| `edp-api` | HTTP/WebSocket, job, lưu trữ, auth (GĐ1d5a đã cài nền: tài khoản cục bộ, cookie phiên, khóa tạm, nhật ký, `/healthz`, `/readyz`, lệnh `create-admin`; lớp `store` (`store.rs`, `store_images.rs`) giữ mọi truy vấn SQLite; `docs/gd1/GD1d5a-results.md`; **GĐ1d5b đã cài thư viện ảnh và job ingest**: `POST` và `GET /v1/images`, xem, thử lại, xóa cứng kèm hủy giải mã, proxy `proxy.f16` và thumbnail WebP, hạn mức, hàng đợi job trong tiến trình (`queue.rs`, 2 worker mặc định, lấy job và đăng ký cờ hủy dưới cùng một khóa), `ingest.rs` giải mã bằng `edp_raw::decode_isolated_cancellable` rồi thu nhỏ bằng `edp-export`, thumbnail bằng `edp_engine::reference::render_with` (CPU, không GPU), `docs/gd1/GD1d5b-results.md`; **GĐ1d5c đã cài lõi auto-edit**: `GET /v1/themes` (5 chủ đề nhúng từ `edp_theme::builtin_themes()`), `POST /v1/images/{id}/auto-edit` trả 202 và tạo job `auto_edit` đi qua cùng hàng đợi, nhóm worker và sổ cờ hủy với `ingest` (`EDP_MAX_DECODE_JOBS` dùng chung), `autoedit.rs` giải mã lại RAW đủ độ phân giải rồi chạy `edp_theme::auto_edit_with_subject` với `edp_mask::SkinModel` dùng chung (nạp một lần lúc `serve`, thoát mã 2 nếu lỗi; mặt nạ không lưu), thumbnail tạo lại bằng `edp_engine::reference::render_with_masks` (CPU), Recipe lưu thành revision bất biến (`recipe_revision`, nhãn `auto`, `manual`, `restore:N`) với `GET`/`PUT /recipe`, `/recipe/history`, `/recipe/restore`, xung đột theo `base_revision` (409), kẹp về biên rồi kiểm schema (`recipes.rs`), `docs/gd1/GD1d5c-results.md`; **GĐ1d5d đã cài xuất file**: `POST|GET /v1/exports`, `GET /v1/exports/{id}` và `.../download` (cookie phiên, không URL ký), job `export` chạy `edp-auto render` trong tiến trình con có giới hạn (`edp_raw::run_supervised`), đóng gói ZIP, hạn 7 ngày, xóa gói khi xóa ảnh, `mask_ev` ở `recipe_revision` để mặt nạ khi xuất khớp từng byte với `edp-auto`, kiểm GPU ở `/readyz` (`gpu.rs`), `export.rs`, `exports.rs`, `store_exports.rs`, `docs/gd1/GD1d5d-results.md`; **GĐ1d6b đã cài xem trước phía máy chủ**: `preview.rs` (lõi: đọc proxy, render bằng `edp_engine::reference::render_with_masks`, JPEG 85; `base_recipe`, `theme_result`) và `previews.rs` (hai endpoint `GET .../preview` và `.../theme-preview/{theme_id}`, đệm `images/<id>/cache/`, semaphore `AppState.preview_sem` theo `EDP_MAX_PREVIEW_JOBS`), `docs/gd1/GD1d6b-results.md`, `docs/spikes/S-9-results.md`; **GĐ1d6c1 đã cài API mặt nạ cho Editor**: `GET /v1/images/{id}/masks` (`previews.rs::image_masks`; `preview.rs::encode_masks`) chạy mô hình mặt nạ trên proxy với `mask_ev` của revision, trả `EDPMASKS` (đầu 32 byte, hai mặt phẳng `skin` và `person` f16 256×256) hoặc 204 khi Recipe không có lớp; đệm `masks-ev<mask_ev>.bin`, dùng chung `EDP_MAX_PREVIEW_JOBS`; CSP thêm `'wasm-unsafe-eval'` ở `script-src` để biên dịch WASM, `docs/gd1/GD1d6c1-results.md`, `docs/spikes/S-10-results.md`; chưa có chủ đề cá nhân, auto-edit hàng loạt, Linear DNG, DNG kèm XMP, WebSocket, HTTPS); chỉ native, không vào `edp-wasm` | axum, tokio, sqlx, argon2, edp-raw, edp-export, edp-analyze, edp-engine |
| `edp-wasm` | Binding WASM của edp-engine cho trình duyệt. **GĐ1d6c1 đã cài đối tượng `Editor`** (`editor.rs`): `init` tạo thiết bị WebGPU một lần, `set_image` tải proxy f16 → f32 lên GPU kèm bản thu nửa (trung bình 2×2 tính trong WASM), `set_masks` nhận mặt nạ da và người (nền = 1 − người), `render(recipe_json, half, full_long_edge)` trả RGBA8 qua `render_region_with_masks` (đầy đủ Recipe kể cả lớp vùng, khớp CPU tham chiếu: lệch tối đa 1 bậc 8-bit ở S-10), `estimate_wb` (cùng `edp-analyze::estimate_wb` như native), `dispose`; chỉ `edp-analyze` thêm vào cây phụ thuộc, không kéo `tract`, `tokio` hay `axum` (kiểm bằng `cargo tree`) | wasm-bindgen, edp-engine, edp-analyze |
| `web/` | React + TypeScript + Vite. **GĐ1d6a đã cài** (`docs/gd1/GD1d6a-results.md`): đăng nhập, ép đổi mật khẩu tạm, Thư viện, thanh quy trình 4 bước, hai ngôn ngữ; build ra `web/dist`, `edp-api` phục vụ cùng nguồn gốc bằng `tower-http` (`web.rs`, `EDP_WEB_DIR`) kèm CSP; kiểm bằng Vitest và Playwright trên Chrome, Edge; **GĐ1d6b đã cài** bước ② chọn chủ đề (`ThemeScreen`, 5 thẻ xem trước trên ảnh), ③ xem kết quả (`ResultScreen`, Trước/Sau), ④ xuất (`ExportScreen`, 1 đến 100 ảnh), thanh quy trình có liên kết (`docs/gd1/GD1d6b-results.md`); **GĐ1d6c1 đã cài Editor cơ bản** (`src/editor/`: `EditorWorkspace`, `engine.tsx` nạp `edp-wasm` bằng `import()` động, `useRenderLoop`, `useAutosave`, `editorState` hoàn tác/làm lại, `ConflictDialog`; `ResultScreen` là Editor hoặc `ServerPreview` khi không có WebGPU; `npm run build:wasm` sinh `src/wasm/pkg` bằng `wasm-bindgen --target web` và phải có trước typecheck và test; `docs/gd1/GD1d6c1-results.md`); chưa có HSL, color grading, đường cong, LUT, chi tiết (d6c2), chỉnh vùng và cọ (d6c3), HTTPS (d6d) | react, react-router, vite (gói runtime: 11, MIT, ISC, OFL) |

Quy tắc phụ thuộc: `edp-core` không phụ thuộc crate nào khác trong workspace. `edp-engine` chỉ phụ thuộc `edp-core`. Không crate nào ngoài `edp-engine` được chứa logic biến đổi màu.

## 3. Hợp đồng của engine

```
render(recipe: Recipe, image: ImageBuf, opts: RenderOpts) -> ImageBuf
```

- Thuần về mặt dữ liệu: cùng đầu vào cho cùng đầu ra (trong dung sai số thực được định nghĩa ở `docs/specs/color-pipeline.md` mục 8).
- `image` là linear, working space cố định (ADR-005).
- `opts` gồm vùng cần render (tile hoặc toàn ảnh), độ phân giải đích, không gian màu đầu ra.
- Mask đi kèm là đầu vào (`MaskSet`), không do engine tự sinh.

## 4. Luồng chính

### 4.1 Nhập ảnh và tự động edit

1. Client upload RAW → `edp-api` lưu file gốc, tạo bản ghi `image`, đưa job `ingest` vào hàng đợi.
2. Worker `ingest`: kiểm tra định dạng, decode bằng `edp-raw` trong subprocess giới hạn tài nguyên, ghi `linear` ra cache (f16), sinh proxy khoảng 2MP (Đề xuất) và thumbnail.
3. Client chọn Theme. Worker `analyze`: tính thống kê trên proxy, áp quy tắc Theme → `Recipe` v1, lưu.
4. Client nhận proxy + Recipe, preview bằng WASM (mục 4.3).

### 4.2 Chỉnh cục bộ

1. Client yêu cầu mask (da / nền / chủ thể). Worker `mask` chạy ONNX trên proxy, tinh chỉnh biên trên độ phân giải đích, lưu mask.
2. Client thêm lớp vào `Recipe.layers` có tham chiếu mask; slider của lớp sửa `layer.adjust`.
3. Mask chỉ được sinh lại khi người dùng yêu cầu rõ, tránh thay đổi âm thầm.

### 4.3 Preview realtime

- Client giữ proxy trong GPU memory, mỗi lần kéo slider gọi `render(recipe, proxy)` bằng `edp-wasm` qua WebGPU.
- Khi thả slider, client gửi Recipe lên server (PUT, có version để chống ghi đè). Server không render lại proxy, chỉ lưu.
- **GĐ1d6c1 (đã cài, `docs/gd1/GD1d6c1-results.md`):** trình duyệt tải `GET /v1/images/{id}/proxy` và `GET /v1/images/{id}/masks` một lần, tạo `Editor` (mục `edp-wasm`), rồi mỗi thay đổi render ở bản thu nửa (900 px) khi kéo và **đầy đủ Recipe** ở 1800 px sau khi thả hoặc dừng 150 ms (S-10, Chrome và Edge trên RTX 3050, trung vị: 57 ms và 220 ms đầy đủ; 16 ms và 56 ms khi bỏ chi tiết). **Điều chỉnh sau duyệt bằng mắt (spec mục 8):** khung tạm khi kéo bỏ `detail` (chỉ bản vẽ, không đổi Recipe lưu) và luôn được vẽ khi xong; mỗi lượt chỉ render yêu cầu mới nhất, bản đầy đủ đã cũ thì bỏ; xem ảnh có zoom bằng `transform` của CSS (`ZoomStage`, `zoom.ts`), không render lại. Lưu tự động sau 1 giây, một yêu cầu một lúc, `PUT /recipe` có `base_revision`, 409 mở hộp thoại chọn bản; mặt nạ lấy từ máy chủ để xem trước khớp xuất file kể cả lớp vùng.
- Fallback khi không có WebGPU: client mở WebSocket `/v1/images/{id}/preview/ws` (đổi từ `/preview` ở GĐ1d6b vì `GET /v1/images/{id}/preview` nay trả JPEG), gửi Recipe, nhận khung WebP của proxy do server render. Độ trễ cao hơn, chấp nhận được. Chưa cài: GĐ1d6c1 dự phòng bằng ảnh JPEG của máy chủ (`GET /preview`) và khóa thanh kéo.
- **Xem trước phía máy chủ qua HTTP (GĐ1d6b, đã cài):** `GET /v1/images/{id}/preview` (Recipe đã lưu, hoặc `base=1` làm ảnh "Trước") và `GET /v1/images/{id}/theme-preview/{theme_id}` (auto-edit của chủ đề trên proxy, không lưu) trả JPEG 85 sRGB do engine CPU tham chiếu render đầy đủ Recipe từ `proxy.f16` (`preview.rs`, `previews.rs`); chậm (khoảng 9 s ở 640 px, 37 s ở 1280 px, S-9), có đệm ở `images/<id>/cache/` và giới hạn song song `EDP_MAX_PREVIEW_JOBS`. Từ d6c1 dùng làm ảnh "Trước" của Editor, xem trước chủ đề và phương án dự phòng khi không có WebGPU.

### 4.4 Xuất file

1. Client gửi `POST /v1/exports` (1 đến 100 ảnh, định dạng, không gian màu, kích thước, chất lượng, `.cube`). Server kiểm tất cả rồi tạo một `export`, các `export_item` và một job `export` cho mỗi ảnh, **đóng băng revision Recipe mới nhất** (kèm `mask_ev`) vào `payload` của job (GĐ1d5d).
2. Worker lấy job (tối đa `EDP_MAX_GPU_JOBS` job `export` cùng lúc, và vẫn nằm trong `EDP_MAX_DECODE_JOBS`) và chạy **tiến trình con `edp-auto render`** (Job Object: hết giờ, giới hạn bộ nhớ, hủy; kill cả cây tiến trình): giải mã lại RAW, tính lại mặt nạ nếu Recipe có lớp vùng, render theo tile bằng `edp-engine` (GPU NVIDIA qua Vulkan), `edp-export` mã hóa một định dạng, tùy chọn `.cube` và ảnh nền. `edp-api` không phụ thuộc `wgpu`, GPU hỏng hay hết VRAM chỉ làm hỏng tiến trình con.
3. Mục cuối cùng của gói xong thì đúng một worker đóng gói: một tệp thì tải thẳng, còn lại `package.zip` kèm `export_report.json`. Người sở hữu tải bằng cookie phiên (không URL ký); gói hết hạn sau `EDP_EXPORT_TTL_SECONDS` (mặc định 7 ngày): tác vụ nền xóa tệp, đặt `expired`, tải trả 410 và cho xuất lại.
4. Kiểm GPU: `edp-api serve` chạy `edp-auto probe` lúc khởi động và mỗi 300 giây; thiếu GPU thì `/readyz` 503 và xuất 503 `GPU_UNAVAILABLE`, ingest và auto-edit vẫn chạy.

## 5. Mô hình đồng thời và job

- Hàng đợi trong process (kênh tokio + bảng `job` trong SQLite để sống sót khi restart). Một GPU nên số job GPU đồng thời mặc định là 1; decode RAW (CPU) chạy song song.
- Job có trạng thái `queued → running → done | failed`, có `attempt`, thời gian bắt đầu/kết thúc.
- Job `failed` giữ thông điệp lỗi có cấu trúc (mã lỗi, không lộ đường dẫn nội bộ).
- Không dùng broker ngoài (Redis, RabbitMQ) ở quy mô 1–20 user. Nâng cấp khi cần nhiều máy worker (xem ADR-008).

## 6. Xử lý ảnh lớn

- Decode cho 60–100MP: giữ ảnh linear f16 trên đĩa dạng tile, tải theo yêu cầu.
- Render full-res theo tile với lề chồng (halo) đủ cho các bộ lọc có hàng xóm (guided filter của mask, nếu có). Tile và ảnh nguyên phải cho kết quả giống nhau trong dung sai (kiểm tra trong test plan).
- Kích thước tile Đề xuất: 2048×2048 cộng halo; điều chỉnh theo VRAM đo được ở GĐ0.

## 7. Xử lý lỗi

| Tình huống | Hành vi |
|---|---|
| RAW không decode được / định dạng chưa hỗ trợ | Job `ingest` failed, mã `RAW_UNSUPPORTED`, UI nêu hãng/model nếu đọc được metadata |
| Decode treo hoặc vượt giới hạn | Subprocess bị kill theo timeout và giới hạn bộ nhớ, mã `RAW_DECODE_LIMIT` |
| Không có GPU / Vulkan lỗi | Engine tự chuyển backend CPU (WARP trên Windows theo ADR-009; lavapipe nếu chạy Linux), cảnh báo trong log và health check |
| Mất kết nối WebSocket | Client tự dựng lại, gửi lại Recipe hiện tại |
| Xung đột phiên bản Recipe | Server trả 409 kèm bản mới nhất; client hợp nhất hoặc báo người dùng |

## 8. Khả năng quan sát

- `tracing` có cấu trúc, `request_id`/`job_id` xuyên suốt.
- Số liệu: thời gian decode, thời gian render/tile, độ dài hàng đợi, VRAM, lỗi theo mã.
- Health: `/healthz` (process), `/readyz` (DB, storage, GPU backend khả dụng).

## 9. Quyết định kiến trúc (ADR)

### ADR-001 — Web app + backend xử lý
- **Trạng thái:** Accepted (người dùng chọn ở brainstorming)
- **Bối cảnh:** cần decode RAW của nhiều hãng, file 60–100MP, dễ nâng cấp model.
- **Quyết định:** UI web, xử lý nặng trên server.
- **Hệ quả:** phải quản lý upload/lưu trữ RAW và vấn đề riêng tư (xem `docs/security/security-privacy.md`).

### ADR-002 — Engine edit dựa trên preset/LUT và phân tích ảnh
- **Trạng thái:** Accepted
- **Quyết định:** Theme = Recipe mẫu + quy tắc thích ứng; không dùng AI học style trong MVP.
- **Hệ quả:** kết quả lặp lại được, slider ánh xạ thẳng vào tham số; chất lượng thích ứng phụ thuộc chất lượng quy tắc và bộ Theme do con người thiết kế.

### ADR-003 — Engine Rust + wgpu/WGSL dùng chung cho server và trình duyệt
- **Trạng thái:** Accepted (người dùng chọn hướng C dù khuyến nghị ban đầu là hướng A)
- **Quyết định:** một bộ shader WGSL, chạy native (Vulkan/DX12/Metal) trên server và WebGPU trong trình duyệt.
- **Hệ quả:** bỏ được rủi ro lệch pipeline của hai bản cài đặt, đổi lại phải xử lý khác biệt số học giữa các GPU/driver (dung sai ở `color-pipeline.md` mục 8) và không có WebGPU ở một số trình duyệt (có fallback).
- **Kiểm chứng GĐ0 (S-2, 2026-11-08):** PASS. Cùng một shader WGSL chạy trên Chrome 156 và Edge 157 (WebGPU, adapter nvidia/ampere) khớp native wgpu NVIDIA Vulkan: sai khác 8-bit tối đa 0, ΔE2000 tối đa 2.5e-05; 5 adapter native (NVIDIA, AMD, Microsoft Basic Render Driver; Vulkan và D3D12) đều trong dung sai, lệch tối đa 1 bậc 8-bit, ΔE2000 tối đa 4.2e-05. Giới hạn: chỉ thử kernel đơn giản (nhân hệ số, kẹp, hàm truyền sRGB, float32), chưa có HSL, đường cong, LUT; chưa build Rust sang `wasm32` và chưa render theo tile. Chrome và Edge khớp được chứng minh trên cùng một GPU NVIDIA với bản native chuẩn; các GPU client khác chưa thử. Xem `docs/spikes/S-2-results.md`, `docs/spikes/S-2-native-results.md`.
- **Kiểm chứng GĐ1a (2026-11-08):** cùng shader WGSL chạy trên wgpu native NVIDIA Vulkan, NVIDIA D3D12 và WARP khớp tham chiếu CPU f64 với ΔE2000 tối đa 0.099952 và lệch 8-bit tối đa 1 riêng cho từng backend (ảnh vào qua f16); giữa backend ΔE2000 tối đa 0.091349, lệch 8-bit tối đa 1; WebGPU Chrome 156 và Edge 157 khớp tham chiếu CPU f64 với ΔE2000 tối đa 0.099952, lệch 8-bit tối đa 1, và khớp golden với ΔE2000 tối đa 0.091163, lệch 8-bit tối đa 1 (60 ca mỗi trình duyệt). Xem `docs/gd1/GD1a-results.md`.

### ADR-004 — Decode RAW bằng LibRaw, link động, chạy trong subprocess
- **Trạng thái:** Accepted (chủ dự án chọn LibRaw qua FFI, 2026-11-12)
- **Lý do:** LibRaw bao phủ hầu hết hãng cần thiết; giấy phép LGPL/CDDL cho phép link động; parser C/C++ là bề mặt tấn công nên cô lập tiến trình.
- **Hệ quả:** cần quy trình cập nhật LibRaw khi có máy mới; không dùng gói demosaic GPL3 (xem `color-pipeline.md` mục 3).
- **Kiểm chứng GĐ1c (2026-11-12):** crate edp-raw gọi LibRaw 0.22.3 (gói MSYS2, link động, lớp keo C++) giải mã 4 tệp thật; NEF, ARW, CR2 giống rawpy (LibRaw 0.22.2) từng bit, CR3 lệch 6 pixel trên 26183520 (chủ dự án chấp nhận); tiến trình con có timeout và giới hạn bộ nhớ (Job Object) trả RAW_DECODE_LIMIT, tệp không phải RAW trả RAW_UNSUPPORTED, tệp thiếu hoặc không đọc được trả lỗi đọc tệp (RawError::Io); giữ kẹp vùng cháy (phục hồi ở (c2)). Xem `docs/gd1/GD1c-results.md`.
- **Kiểm chứng GĐ1c2 (2026-11-12):** chế độ vùng cháy rebuild (LibRaw) cộng chia lại hệ số cho ảnh f32 vượt 1,0 (trần = hệ số cân bằng trắng lớn nhất ÷ nhỏ nhất); 20 băm (5 tệp × rebuild 3, 5, 7, 9) giống rawpy từng bit; engine so GPU với CPU trên dữ liệu thật vượt 1,0 trên 3 backend native (ΔE2000 tối đa 0,110848, lệch 8-bit tối đa 1); chủ dự án chọn n = 7. Xem `docs/gd1/GD1c2-results.md`.

### ADR-005 — Working space linear Rec.2020, lưu f16, tính toán f32 khi cần
- **Trạng thái:** Proposed (cần xác nhận ở GĐ0 bằng thử nghiệm độ chính xác f16)
- **Lý do:** gam rộng, đầu ra trực tiếp từ LibRaw, không có primaries ảo như ProPhoto, an toàn trên GPU.
- **Hệ quả:** xuất TIFF/ICC cần chuyển sang ProPhoto/AdobeRGB/sRGB theo lựa chọn.
- **Kiểm chứng GĐ0 (S-5, 2026-11-08):** PASS. Gradient thử +3 EV và +6 EV: sai khác 8-bit tối đa giữa f32 và f16 là 1 bậc (ngưỡng 1 bậc), chưa áp dither. Giới hạn: đây là mô phỏng float16 bằng numpy trên CPU, không chứng minh số học float16 trong shader trên GPU; ảnh dải chưa được mắt người kiểm tra. Xem `docs/spikes/S-5-results.md`.
- **Kiểm chứng GĐ1a (2026-11-08):** gpu_info báo cờ STORAGE_BINDING cho rgba16float trên cả 6 adapter (cờ khả năng, chưa phải ghi thử); ghi thật đã chạy trên NVIDIA Vulkan, NVIDIA D3D12, WARP, Chrome 156 và Edge 157; AMD Vulkan, AMD Dx12 và NVIDIA GL chưa chạy render thật. Chưa cần đường lùi rgba32float trên 5 backend đã chạy thật. Ảnh vào lưu f16 so với tham chiếu CPU giữ ảnh vào f32: ΔE2000 tối đa 0.703840, lệch 8-bit tối đa 8 (chỉ ghi nhận; ca đầu tiên đạt 8 bậc là nvidia_vulkan / exp_plus5 / noise_hdr, ảnh nhiễu HDR -0,05 đến 3,0 theo tham số trong tests/gpu_parity.rs). Khi tham chiếu cũng nhận ảnh vào qua f16: ΔE2000 tối đa 0.099952, lệch 1 bậc. Chỉ đo bằng ảnh tổng hợp, chưa có ảnh RAW thật. Xem `docs/gd1/GD1a-results.md`.
- **Kiểm chứng GĐ1b1 (2026-11-09):** Oklab L và hai phương án so cạnh (A, B) đã chạy trên 5 backend: ba backend native, 45 ca mỗi backend, ΔE2000 tối đa 0.101815, lệch 8-bit tối đa 1; Chrome và Edge, 225 ca mỗi trình duyệt, cùng ΔE2000 tối đa 0.101815, lệch 1 bậc. Chủ dự án chọn phương án A (Oklab L) cho contrast và đường cong, chốt 2026-11-09 (điều kiện khai báo ở kết quả); GĐ1b1 đóng. Xem `docs/gd1/GD1b1-results.md`.
- **Kiểm chứng GĐ1b2 (2026-11-09):** saturation, vibrance, HSL, grading và gamut mapping Ottosson (MIT) đã chạy trên 5 backend: ba backend native, 54 ca mỗi backend, ΔE2000 tối đa 0.105429, lệch 8-bit tối đa 1; Chrome và Edge, 324 ca mỗi trình duyệt, cùng ΔE2000 tối đa 0.105429, lệch 1 bậc. Phương án B đã xóa khỏi mã. Chủ dự án duyệt thông số sau lần chỉnh 1 trên một ảnh (2026-11-09); GĐ1b2 đóng. Xem `docs/gd1/GD1b2-results.md`.

- **Kiểm chứng GĐ1b3a (2026-11-09):** hạ tầng nhiều lượt f32 với halo, clarity và sharpen đã chạy trên 5 backend: ba backend native, 63 ca b1 và 10 ca b3 mỗi backend, ΔE2000 tối đa 0.111346 (b3), lệch 8-bit tối đa 1; Chrome và Edge, 388 ca mỗi trình duyệt, ΔE2000 tối đa 0.111346, lệch 1 bậc. Tile có halo giống từng bit trên 3 backend native. Chủ dự án duyệt bằng mắt trên một ảnh (2026-11-10); GĐ1b3a đóng. Xem `docs/gd1/GD1b3a-results.md`.
- **Kiểm chứng GĐ1b3b (2026-11-12):** khử nhiễu non-local means (luma và chroma) trong chuỗi nhiều lượt f32 với halo đã chạy trên 5 backend: ba backend native, 63 ca b1, 10 ca b3, 8 ca khử nhiễu mỗi backend, ΔE2000 tối đa 0.111346 (b3), lệch 8-bit tối đa 1; Chrome và Edge, 398 ca mỗi trình duyệt, ΔE2000 tối đa 0.111346, lệch 1 bậc. Tile có halo giống từng bit trên 3 backend native. Giao điểm gamut mapping của shader đổi sang quét 256 bước rồi chia đôi 20 lần, sửa lệch tới 47 bậc gần cusp xanh dương (quét hỏng trước sửa ΔE2000 4.986492, sau sửa 0.022648). Chủ dự án chốt duyệt bằng mắt (2026-11-12, `DN_H_LUMA_MAX` 0,035); GĐ1b3b đóng. Xem `docs/gd1/GD1b3b-results.md`.

### ADR-006 — Recipe JSON là nguồn sự thật duy nhất của mọi phép chỉnh
- **Trạng thái:** Accepted (spec mục 4)
- **Hệ quả:** undo/redo, preset, lịch sử, export đều dựa trên Recipe; Recipe phải có version và đường migrate (`docs/specs/recipe-theme.md` mục 7).

### ADR-007 — Hai chế độ xuất RAW: chính xác (bake) và chỉnh sửa tiếp (xấp xỉ)
- **Trạng thái:** Accepted
- **Hệ quả:** UI gắn nhãn rõ; XMP không bao giờ được quảng bá là khớp tuyệt đối (`docs/specs/export-spec.md`).

### ADR-008 — Hạ tầng tối giản: SQLite, hàng đợi trong process, lưu file local
- **Trạng thái:** Proposed
- **Lý do:** quy mô 1–20 user.
- **Hệ quả:** một điểm lỗi duy nhất và không scale ngang. Ngưỡng nâng cấp: khi cần nhiều worker GPU hoặc nhiều server, chuyển Postgres + hàng đợi ngoài + S3. Việc này không đổi hợp đồng engine.

### ADR-009 — Chạy native trên Windows với GPU NVIDIA 4GB, không đóng gói GPU vào Docker
- **Trạng thái:** Accepted về hướng (DEC-015: máy hiện có là máy chủ); cách chạy cụ thể chờ kiểm chứng ở spike S-2
- **Bối cảnh:** máy hiện có chạy Windows, RTX 3050 Laptop 4GB cùng GPU tích hợp AMD (SRC-005). Docker trên Windows chạy container Linux qua WSL2, việc cho wgpu dùng Vulkan trong đó chưa chắc ổn.
- **Quyết định:** chạy `edp-api` và worker như tiến trình Windows native, backend wgpu là DirectX 12 hoặc Vulkan, ép chọn GPU NVIDIA và ghi tên thiết bị vào log. Đóng gói Docker chỉ cho phần không cần GPU nếu muốn.
- **Hệ quả:** quy trình triển khai khác tài liệu `docs/ops/deployment.md` mục 2 và 3 (xem mục 3A); VRAM 4GB nên bắt buộc render theo tile và không chạy mask AI cùng lúc với render; nếu sau này chuyển sang máy chủ Linux, chỉ đổi cách đóng gói, không đổi engine.
- **Kiểm chứng GĐ0 (S-2a, 2026-11-08):** adapter dùng làm chuẩn so sánh là NVIDIA GeForce RTX 3050 Laptop GPU qua Vulkan. Cả hai backend NVIDIA chạy được và giống hệt nhau (ΔE2000 0, 8-bit 0); kernel 26 MP × 3 kênh float32 (gồm ghi/đọc lại buffer 312 MB, suy ra từ 26 MP × 3 kênh × 4 byte) trung vị 357.44 ms trên Vulkan và 493.76 ms trên D3D12. Lưu ý NVIDIA D3D12 báo shader-f16 "không" còn Vulkan báo "có", nên thử nghiệm hoặc triển khai dùng f16 trên GPU phải ghim Vulkan. Thăm dò ngoài plan (không phải spike, 2026-11-08; xem `docs/spikes/00-amd-vulkan-oom-probe.md`): khi cấp phát buffer 312 MB chỉ AMD Radeon qua Vulkan báo "Not enough memory left", AMD qua D3D12 và cả hai backend NVIDIA chạy được; đây không phải phép đo dung lượng tối đa, và S-2a chạy parity với buffer nhỏ hơn nên AMD Vulkan vẫn chạy được ở đó. Giới hạn: chỉ thử kernel đơn giản; chưa thử tile. Trạng thái ADR giữ nguyên, việc chọn backend cuối cùng do chủ dự án quyết. Xem `docs/spikes/S-2-native-results.md`.

### ADR-010 — Xử lý hàng loạt là một job `auto_edit` cho mỗi ảnh, gom thành `batch` (**Superseded**: chủ dự án bỏ xử lý hàng loạt, CR-004, DEC-037, 2026-11-25)
- **Trạng thái:** Proposed
- **Bối cảnh:** người dùng cần chọn nhiều ảnh, áp một chủ đề, rồi xem danh sách ảnh đã chỉnh để chọn ảnh tinh chỉnh (DEC-010).
- **Quyết định:** mỗi ảnh một job độc lập trong hàng đợi hiện có; `batch` chỉ là nhóm và nơi suy ra trạng thái tổng; lỗi một ảnh không dừng cả lô.
- **Hệ quả:** tận dụng hàng đợi và subprocess decode sẵn có; lô lớn sẽ chạy tuần tự trên một GPU nên thời gian tổng tỷ lệ với số ảnh (đo ở GĐ1).

### ADR-011 — Cơ chế hiểu lệnh bằng câu chữ
- **Trạng thái:** Accepted cho MVP (DEC-016): phương án (a)
- **Phương án:** (a) bộ từ khóa/quy tắc tự viết chạy cục bộ, ít linh hoạt nhưng không cần mạng (**đã chọn**); (b) gửi chỉ phần chữ (không gửi ảnh) tới dịch vụ mô hình ngôn ngữ, linh hoạt hơn nhưng có chi phí, cần mạng và gửi nội dung câu ra ngoài (để ngỏ về sau, cùng hợp đồng đầu ra).
- **Thiết kế `edp-intent` (sơ bộ, chốt ở Phase 3):** chuẩn hóa câu (bỏ dấu tiếng Việt để khớp, chữ thường), tách theo vùng (skin/da, background/nền, subject/chủ thể, hoặc toàn ảnh), thuộc tính (đỏ/red, sáng/bright, bão hòa/saturated, ấm/warm…) và mức độ (hơi/slightly, nhiều/much). Mỗi khớp trả về một thay đổi có bước cố định nhỏ trên Recipe; không khớp trả về gợi ý câu mẫu.
- **Ràng buộc đã biết:** ảnh không được gửi ra ngoài; kết quả luôn là danh sách thay đổi Recipe để người dùng xác nhận (`ui-ux.md` mục 4.1); thêm thành phần mới `edp-intent`, không chạm hợp đồng engine.

### ADR-012 — Chạy model mask bằng tract-onnx
- **Trạng thái:** Accepted (chủ dự án chọn 2026-11-14, spec GĐ2d)
- **Bối cảnh:** model MediaPipe chỉ có dạng `.tflite`; `tract-tflite` 0.23.10 không có toán tử `TRANSPOSE_CONV` (spike S-6: BLOCKED); `ort` (ONNX Runtime) có bản dựng sẵn nhắm MSVC trong khi dự án dùng `x86_64-pc-windows-gnu` và chưa được kiểm.
- **Quyết định:** chuyển `.tflite` sang ONNX một lần (`tf2onnx`, công cụ ngoài sản phẩm) và chạy bằng `tract-onnx` (thuần Rust, CPU) trong crate `edp-mask` chỉ native; tệp model ở `models/`, ghim SHA-256 trong mã và kiểm khi nạp.
- **Hệ quả:** không cần DLL ngoài; độ trễ CPU khoảng 0,27 giây mỗi lần suy luận 256 × 256 (S-6); GPU và trình duyệt chưa có (khi cần GPU xét lại `ort` và kiểm toolchain GNU); công cụ tái tạo dùng TensorFlow 2.22.0rc0 (bản ứng viên); `edp-analyze` và `edp-theme` vẫn CPU thuần, build được wasm32 (số liệu do nơi gọi cung cấp qua `auto_edit_with_skin`).

### ADR-013 — Xóa vật thể: LaMa float32 qua tract-onnx, nội suy điều hòa cho vùng phẳng
- **Trạng thái:** Accepted (chủ dự án duyệt CR-005 và chọn giữ `tract` 2026-11-25, DEC-038; spike S-15)
- **Bối cảnh:** FR-040 cần bù nền cho vật thể nhỏ, kể cả ở tóc, tay, mặt. S-15: LaMa tốt nhất ở chỗ có cấu trúc, MI-GAN để lại vệt; bản LaMa của OpenCV lượng tử hóa theo khối nên tract không chạy; bản float32 `Carve/LaMa-ONNX` (Apache-2.0) chạy được và khớp onnxruntime ≤ 1 bậc 8-bit; onnxruntime nhanh hơn khoảng 3 lần nhưng cần DLL và toolchain MSVC (lý do của ADR-012).
- **Quyết định:** crate `edp-inpaint` chỉ native: `lama` (LaMa float32 qua `tract-onnx`, ghim SHA-256, tệp ở thư mục mô hình, không vào git) cho vùng có cấu trúc; `smooth` (nội suy điều hòa tự cài, không OpenCV) cho vùng phẳng; phương pháp chọn khi tạo thao tác và lưu trong Recipe; xóa áp lên ảnh nguồn tuyến tính trước mọi chỉnh sửa nên engine, WGSL và `edp-wasm` không đổi; Editor nhận proxy đã xóa từ máy chủ.
- **Hệ quả:** khoảng 9–10 s mỗi thao tác `lama` trên CPU (chạy lại khi xuất nguyên độ phân giải); tệp mô hình 208 MB phải cài riêng; điều khoản dữ liệu huấn luyện chưa rõ (RISK-012); nếu cần nhanh hơn thì xét lại onnxruntime hoặc GPU (đổi ADR).
