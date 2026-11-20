# GĐ1d6b — Giao diện: chọn chủ đề, xem kết quả, xuất và tải (thiết kế)

Ngày: 2026-11-16 · Trạng thái: **chờ chủ dự án duyệt**.

Lát thứ hai của (d6) giao diện web. (d6) chia: d6a nền giao diện, đăng nhập, Thư viện (đã đóng 2026-11-16, `docs/gd1/GD1d6a-results.md`); **d6b chọn chủ đề, auto-edit, xem kết quả, xuất và tải (tài liệu này)**; d6c Editor (xem trước bằng WASM, thanh kéo, Recipe, lịch sử); d6d HTTPS và đóng gói. (d4 DNG kèm XMP đã hoãn.)

## 1. Mục tiêu và phạm vi

**Mục tiêu:** người dùng đi hết quy trình 4 bước cho **một ảnh**: mở ảnh từ Thư viện, **xem trước cả 5 chủ đề trên chính ảnh của mình**, áp một chủ đề (auto-edit), **xem kết quả lớn có so sánh Trước/Sau**, rồi **xuất** (một ảnh hoặc nhiều ảnh đã chọn ở Thư viện) và tải về. Làm hết bằng giao diện, không cần gọi API tay.

**Trong phạm vi:**
- hai endpoint xem trước mới ở `edp-api` (mục 4.2): `GET /v1/images/{id}/preview` và `GET /v1/images/{id}/theme-preview/{theme_id}`, bộ nhớ đệm, một giới hạn song song cho phần render CPU;
- màn ② chọn chủ đề, ③ xem kết quả, ④ xuất (`/export`), nút mở ảnh và nút Xuất (N) ở Thư viện, thanh quy trình bật theo điều kiện;
- đo trước (spike) tốc độ và độ lệch của xem trước trên ảnh thật (mục 7).

**Ngoài phạm vi:** Editor, thanh kéo, sửa Recipe, lịch sử Recipe (d6c); WASM; auto-edit hàng loạt và API batch (FR-011, FR-013); chủ đề cá nhân (UC-008); quản trị tài khoản; chế độ xuất xấp xỉ, Linear DNG, DNG kèm XMP (API từ chối `EXPORT_FORMAT_UNSUPPORTED`); HTTPS (d6d); phóng to và kéo ảnh; điện thoại và máy tính bảng; thay đổi engine, shader, schema Recipe hay cơ sở dữ liệu.

## 2. Căn cứ (tài liệu đã duyệt)

| Cần | Nguồn |
|---|---|
| Luồng 4 bước, Thư viện, Chọn chủ đề, Hộp thoại xuất | `docs/ux/ui-ux.md` mục 1, 2.1, 2.2, 2.4, 6 |
| Xem trước chủ đề trên ảnh người dùng | FR-009 (SRS), `ui-ux.md` 2.2 |
| API chủ đề, auto-edit, Recipe, job | spec d5c (`2026-11-15-edp-gd1d5c-auto-edit-design.md`), `GD1d5c-results.md` |
| API xuất, tải, ZIP, `/readyz` có `gpu` | spec d5d (`2026-11-15-edp-gd1d5d-export-design.md`), `GD1d5d-results.md` |
| Hệ thiết kế, i18n, a11y, quy trình 4 bước, công cụ kiểm | spec d6a (`2026-11-15-edp-gd1d6a-web-library-design.md`), `GD1d6a-results.md` |
| Proxy, thumbnail, engine CPU tham chiếu | spec d5b, `crates/edp-api/src/{proxy,ingest,autoedit}.rs`, `edp-engine::reference` |
| Mức chênh xem trước và ảnh đầy đủ | `docs/gd2/GD2e-results.md` (0,75 đến 5,78 bậc 8-bit) |
| Chỉ tiêu hiệu năng hoãn đến khi có số đo | Q-009, DEC-018 |

## 3. Quyết định của chủ dự án trong phiên brainstorm (2026-11-16)

1. **Xem kết quả lớn:** thêm API xem trước ~1280 px render ở server (CPU) từ proxy theo Recipe hiện tại, có Trước/Sau. (Editor realtime vẫn là d6c.)
2. **Phạm vi áp chủ đề:** **một ảnh một lần.** Hàng loạt là lát riêng có API batch.
3. **Xuất:** đủ tùy chọn của API; cho **một ảnh (bước ④) hoặc nhiều ảnh đã chọn ở Thư viện** (ZIP).
4. **Chọn chủ đề:** xem trước **cả 5 chủ đề trên chính ảnh của người dùng** (server chạy auto-edit nhẹ trên proxy, không lưu).
5. Chấp nhận trước: xem trước chủ đề là xấp xỉ của kết quả thật (mục 6); tốc độ chưa biết nên **đo trước, báo chủ dự án rồi mới chốt** (mục 7).
6. **Sau spike đo (2026-11-16), chủ dự án chốt: giữ đầy đủ Recipe ở xem trước (kể cả khử nhiễu) và chấp nhận chậm** (không bỏ khử nhiễu, không render GPU). Số đo đưa ra khi chốt: render CPU đầy đủ 9,3 s ở 640 px và 37,4 s ở 1280 px (trung vị 30 ca, build dev); bỏ khử nhiễu còn 0,8 s và 3,3 s và gần ảnh cuối hơn (lệch 1,13 đến 1,17 so với 1,64 đến 1,69 bậc 8-bit, trên 3 ảnh), nhưng phương án đó không được chọn. Hệ quả cho thiết kế: mục 4.1 (trạng thái chờ dài) và mục 6 điểm 2.

## 4. Thiết kế

### 4.1 Màn hình và điều hướng

| Bước | Đường dẫn | Nội dung |
|---|---|---|
| ① Tải ảnh | `/library` | Như d6a. Thẻ ảnh `ready` có liên kết **Open** (mở `/images/:id/theme` nếu chưa có Recipe, `/images/:id/result` nếu đã có) và nhãn chủ đề đã áp; thanh hành động thêm **Export (N)** cho ảnh đã chọn. |
| ② Chọn chủ đề | `/images/:id/theme` | Lưới 5 thẻ chủ đề (tên theo ngôn ngữ giao diện, thứ tự cố định từ `GET /v1/themes`), mỗi thẻ là ảnh `theme-preview` ~640 px của chính ảnh đó (đang tải thì khung chờ có chữ "Preview…", lỗi thì thông điệp theo mã kèm Retry). Chọn một thẻ (nút radio, bàn phím được), bấm **Apply theme**: `POST /v1/images/{id}/auto-edit`, hiện tiến độ job (`GET /v1/jobs/{id}` mỗi 2 giây), xong thì sang ③. |
| ③ Xem kết quả | `/images/:id/result` | Ảnh `preview` ~1280 px; nút **Before/After** (chuyển giữa `preview?base=1` và `preview`; giữ phím cách hoặc bấm để so); chủ đề, version và revision hiện tại; nút **Change theme** (về ②) và **Export** (sang ④). Không có thanh kéo (d6c). |
| ④ Xuất | `/export?image=<id>[&image=<id>...]` | Một trang cho 1 đến 100 ảnh: danh sách ảnh sẽ xuất (kèm lý do với ảnh bị loại), tùy chọn (mục 4.4), bấm **Export** → theo dõi job (`GET /v1/exports/{id}` mỗi 2 giây) → nút **Download** (một tệp tải thẳng, nhiều ảnh hoặc có `.cube` thì `package.zip`), hạn tải ghi rõ (7 ngày). |

**Thời gian chờ dài (hệ quả của quyết định 6; spec mục 3):**
- **Bước ② (thẻ chủ đề):** mỗi thẻ gọi `theme-preview` độc lập; với `EDP_MAX_PREVIEW_JOBS = 2`, năm thẻ ra lần lượt theo từng đợt (khoảng 9 s mỗi lần render, tổng khoảng nửa phút với ảnh chưa đệm). Thẻ đang chờ hiện khung chờ kèm chữ "Rendering preview…" (không chỉ biểu tượng quay); thẻ nào xong trước hiện trước và chọn được ngay; chọn một thẻ và bấm **Apply theme** không phải đợi các thẻ còn lại. Rời trang thì **hủy** các yêu cầu còn chờ (`AbortController`; server bỏ qua việc đang chờ semaphore).
- **Bước ③ (ảnh lớn):** lần đầu có thể mất khoảng nửa phút; trong lúc chờ hiện **thumbnail 320 px của ảnh** (đã được render theo Recipe sau auto-edit ở d5c) phóng to làm ảnh tạm, kèm chữ "Rendering full preview…"; xong thì thay bằng ảnh `preview`. Lần sau lấy từ bộ nhớ đệm.
- **Trạng thái chờ có thể bị bỏ:** thông điệp "Still working…" sau 20 giây; lỗi hay hết thời gian của trình duyệt có nút **Retry**; không có hết thời gian riêng ở server (render CPU luôn kết thúc).

**Thanh quy trình** (một nơi duy nhất để điều hướng giữa các bước): ① luôn bấm được; khi đang ở ngữ cảnh một ảnh `ready`: ② bấm được; ③ bấm được khi ảnh có Recipe (`revision ≥ 1`); ④ bấm được khi ảnh có Recipe. Bước chưa đủ điều kiện vẫn mờ, `aria-disabled`, ghi lý do ("Apply a theme first"). Bước hiện tại có `aria-current="step"`.

**Tình huống xử lý (thông điệp theo mã, như d6a):**
- `409 RECIPE_HAS_MANUAL_EDITS`: hộp xác nhận "Photo has manual edits. Replace them with the theme?" (nút mặc định Cancel), đồng ý thì gửi lại với `force: true`. (Ở d6b chưa có công cụ sửa tay nên ít gặp; vẫn phải đúng.)
- `409 AUTO_EDIT_IN_PROGRESS`: không cho áp tiếp, hiện tiến độ job hiện có.
- `409 IMAGE_NOT_READY`, `404`: quay về Thư viện kèm thông báo.
- `503 MODEL_UNAVAILABLE` hoặc `EXPORT` khi GPU không dùng được (503): thông điệp rõ, ảnh và chủ đề vẫn dùng được.
- Job auto-edit hoặc export lỗi: hiện mã lỗi dễ hiểu, nút thử lại (export: tạo yêu cầu mới).
- Mất phiên (401) hoặc mất kết nối: cơ chế d6a (về Đăng nhập rồi quay lại đúng đường dẫn; biểu ngữ offline).

### 4.2 API mới ở `edp-api`

**Render đầy đủ Recipe, kể cả khử nhiễu** (quyết định 6 ở mục 3): đúng chức năng của `edp_engine::reference::render_with_masks`, không bỏ bước nào. Thời gian đo ở spike: khoảng 9 s ở 640 px và 37 s ở 1280 px mỗi lần render (chưa đệm).

Cả hai: chỉ `GET`, cần phiên (cookie) và đã đổi mật khẩu tạm; chỉ ảnh của chính người dùng (404 nếu không phải); ảnh phải `ready` (409 `IMAGE_NOT_READY`); phản hồi `image/jpeg`, `Cache-Control: private, max-age=0, must-revalidate` kèm `ETag` theo khóa đệm; dùng được trực tiếp trong `<img src>` (CSP `img-src 'self'` đã đủ).

| Endpoint | Việc làm | Mã lỗi |
|---|---|---|
| `GET /v1/images/{id}/preview?size=1280[&base=1]` | Đọc `proxy.f16` (1800 px, linear Rec.2020), thu nhỏ về cạnh dài `size`, render theo **Recipe đã lưu của revision mới nhất** bằng `edp_engine::reference::render_with_masks` (có mặt nạ lớp vùng, tính từ mô hình trên proxy với `mask_ev` của revision, đúng như xuất file ở d5d, để vùng da và nền khớp ảnh xuất), mã hóa JPEG 85 sRGB. `base=1`: render **Recipe rỗng với phơi sáng chuẩn hóa tự động** (như thumbnail lúc nhập ảnh, `ingest.rs`; không chủ đề, không lớp) làm ảnh "Trước". | `409 NO_RECIPE` (chưa auto-edit và không có `base=1`); `422` nếu `size` ngoài [`64`, `1800`] (đề xuất: mặc định 1280) |
| `GET /v1/images/{id}/theme-preview/{theme_id}?size=640` | Đọc proxy, chạy `edp_theme::auto_edit_with_subject` của chủ đề trên proxy (phân tích, luật, mặt nạ da và nền), render theo Recipe sinh ra, mã hóa JPEG 85. **Không ghi cơ sở dữ liệu, không tạo revision, không đổi thumbnail.** | `404 THEME_NOT_FOUND`; `503 MODEL_UNAVAILABLE`; `422` nếu `size` ngoài [`64`, `1800`] (mặc định 640) |

**Bộ nhớ đệm.** JPEG lưu ở `data/users/<user>/images/<image>/cache/`; khóa tệp: `preview-r<revision>-<size>[-base].jpg` và `theme-<theme_id>-v<version>-<size>.jpg`. Đổi revision hay version chủ đề thì khóa đổi (tự mất hiệu lực); xóa ảnh thì xóa cả thư mục (đã có); ghi nguyên tử (tệp tạm rồi đổi tên, như `write_atomic`). Thư mục `cache/` **không tính hạn mức** (dữ liệu dẫn xuất tạo lại được; ghi vào giới hạn).

**Giới hạn song song.** Render xem trước chạy trong `spawn_blocking` và đi qua một semaphore `EDP_MAX_PREVIEW_JOBS` (mặc định 2, đề xuất của trợ lý) để một loạt yêu cầu từ trình duyệt (5 thẻ chủ đề) không làm đói các job giải mã. Yêu cầu chờ được hủy khi trình duyệt ngắt.

Không đổi: bảng cơ sở dữ liệu, migration, schema Recipe, hàng đợi job, các endpoint cũ.

### 4.3 Dữ liệu và lớp API ở `web/`

Thêm `web/src/api/{themes,recipes,exports}.ts` (kiểu và hàm gọi, dùng chung `http.ts`: lỗi chuẩn `{code,message,request_id}`, tiêu đề `X-EDP-Request`), hook `useThemes`, `useJob(jobId)` (thăm dò 2 giây, dừng khi `done`/`failed`/`cancelled`, tạm dừng khi thẻ ẩn), `useExport(id)`, và hàm trả URL ảnh `previewUrl(id, size, base?, revision)` (revision đi vào chuỗi truy vấn để trình duyệt tự đổi ảnh khi revision đổi). Mọi chuỗi chữ ở `en.json` và `vi.json` (cùng tập khóa; `npm run check:i18n`).

### 4.4 Tùy chọn trang xuất (khớp API d5d)

- **Định dạng:** `jpeg`, `png8`, `png16`, `webp`, `tiff16`. Mặc định **`jpeg`, `srgb`** (giống mặc định của `edp-auto`; **đề xuất của trợ lý**, chủ dự án đổi được; DEC-008 ưu tiên Affinity: gợi ý trong chú thích dưới ô định dạng rằng `tiff16` và `png16` giữ độ chính xác).
- **Không gian màu:** `srgb`, `display_p3`, `adobe_rgb`, `prophoto`, `rec2020`. Quy tắc (theo API d5d, d1b): `jpeg`, `png8`, `webp` chỉ `srgb`, `display_p3`, `adobe_rgb` (các lựa chọn khác bị vô hiệu hóa kèm giải thích, không để máy chủ từ chối `EXPORT_INVALID_COLORSPACE`); `png16` và `tiff16` mọi đích.
- **Chất lượng:** chỉ `jpeg` (1 đến 100, mặc định 92) và `webp` (mặc định 90); ẩn với định dạng khác.
- **Cạnh dài tối đa** (`max_long_edge`, ≥ 64, bỏ trống = nguyên độ phân giải).
- **`.cube` kèm ảnh nền** (tùy chọn; `cube_size` 2 đến 65, mặc định 33): bật thì kết quả là ZIP có `.cube` và `.base.tif`; chú thích: `.cube` không có clarity, sharpen, khử nhiễu và lớp vùng (GĐ1d2).
- **Ảnh chưa có Recipe** (`revision` 0): loại khỏi danh sách với lý do "Apply a theme first" (không gửi API, vì `NO_RECIPE` từ chối cả yêu cầu).
- **Chế độ "Chỉnh sửa tiếp (xấp xỉ)", Linear DNG, DNG kèm XMP:** không hiện (API chưa có); một dòng chú thích "coming later" cho chế độ xấp xỉ, không làm nút giả.

### 4.5 Khả năng tiếp cận và ngôn ngữ

Như d6a: mọi thao tác bằng bàn phím (thẻ chủ đề là nhóm nút radio; Trước/Sau bằng nút bật tắt có `aria-pressed`; ảnh có `alt` mô tả: tên tệp và chủ đề); trạng thái job báo qua vùng `aria-live`; axe 0 serious/critical ở mọi màn hình mới; tương phản kiểm lại bằng `check_contrast.cjs` nếu thêm biến màu; ảnh đang tải có khung chờ và chữ (không chỉ biểu tượng quay). Không thêm gói npm chạy thật (ước tính; nếu cần thì liệt kê giấy phép).

### 4.6 Kiểm thử

- **Rust** (`edp-api`, không cần GPU): test cho `preview` và `theme-preview` (kích thước đúng, JPEG hợp lệ, đệm trúng lần hai và không render lại, khóa đổi khi revision đổi, người khác 404, chưa đăng nhập 401, ảnh chưa `ready` 409, `NO_RECIPE`, `base=1`, `size` sai 422, chủ đề không có 404, **không tạo revision hay đổi `thumb.webp`**, xóa ảnh xóa `cache/`, semaphore giới hạn song song).
- **Vitest:** `useJob`, `useExport`, quy tắc tùy chọn xuất (định dạng ↔ không gian màu ↔ chất lượng), điều kiện bật thanh quy trình, xử lý 409 `RECIPE_HAS_MANUAL_EDITS` và `AUTO_EDIT_IN_PROGRESS`, danh sách ảnh bị loại khỏi xuất.
- **Playwright** (Chrome và Edge, máy chủ thật, RAW thật, GPU): đi hết ①→④ cho một ảnh (xem trước 5 chủ đề, áp, Trước/Sau, xuất JPEG, tải, kiểm tệp tải về là JPEG hợp lệ); xuất 2 ảnh đã chọn ở Thư viện thành ZIP; áp lại chủ đề khác cho cùng ảnh (revision tăng); ảnh chưa có Recipe bị loại khỏi xuất; `.cube` ra ZIP; bàn phím trọn luồng áp chủ đề và xuất; axe; bố cục 768, 1024, 1280, 1440 px; fixture `guard` (không mạng ra ngoài, không vi phạm CSP, không lỗi JavaScript) như d6a.
- **Hồi quy:** `cargo test --workspace`, wasm không đổi, bốn luồng API cũ (`run_e2e_ingest.ps1`), e2e d6a, giấy phép.

## 5. Tiêu chí ra

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | `GET /v1/images/{id}/preview` đúng hợp đồng 4.2 (JPEG, kích thước, đệm, `base=1`, lỗi, cách ly người dùng) | test Rust |
| 2 | `GET .../theme-preview/{theme_id}` đúng hợp đồng 4.2 và **không lưu gì** (số revision, thumbnail không đổi) | test Rust |
| 3 | **Số đo tốc độ** (spike, mục 7): thời gian của từng loại xem trước (640 và 1280 px, mỗi chủ đề, có và không mặt nạ) trên ≥ 6 ảnh thật; công bố số; chủ dự án quyết nếu quá chậm | script đo, ghi vào kết quả |
| 4 | **Số đo độ lệch** của xem trước so với ảnh đầy đủ thu nhỏ (trung bình bậc 8-bit, như GĐ2e) cho `preview` (Recipe đã lưu) và `theme-preview` (so với auto-edit thật cùng chủ đề) | script đo, công bố số (không đặt ngưỡng đạt/hỏng khi chưa có chỉ tiêu) |
| 5 | Bước ②: 5 thẻ có xem trước trên ảnh người dùng, chọn và áp, tiến độ job, sang ③ | Playwright, Vitest |
| 6 | Xử lý 409 (`RECIPE_HAS_MANUAL_EDITS` có xác nhận và `force`, `AUTO_EDIT_IN_PROGRESS`), lỗi job | Vitest, test Rust cho phần máy chủ đã có |
| 7 | Bước ③: ảnh lớn, Trước/Sau, chủ đề, version, revision; đổi chủ đề tăng revision | Playwright |
| 8 | Bước ④: tùy chọn đúng quy tắc 4.4; xuất một ảnh và nhiều ảnh (ZIP) bằng giao diện, tải về, kiểm tệp tải về; `.cube` kèm ảnh nền; ảnh chưa có Recipe bị loại kèm lý do | Vitest, Playwright |
| 9 | Thanh quy trình bật theo điều kiện 4.1; Thư viện có Open, nhãn chủ đề, Export (N) | Vitest, Playwright |
| 10 | i18n: `en.json` và `vi.json` cùng khóa, không chữ viết cứng | `check:i18n`, Vitest |
| 11 | A11y: axe 0 serious/critical ở mọi màn hình mới; bàn phím trọn luồng áp chủ đề và xuất; tương phản | Playwright, `check_contrast.cjs` |
| 12 | Chrome và Edge; không thanh cuộn ngang ở 768, 1024, 1280, 1440 px; không yêu cầu mạng ra ngoài, không vi phạm CSP | Playwright |
| 13 | Hồi quy: workspace đạt, wasm không đổi, bốn luồng API cũ, e2e d6a vẫn đạt; giấy phép (Rust và npm) chỉ nhóm thoáng | lệnh |
| 14 | Tài liệu: `ui-ux.md`, `deployment.md` (`EDP_MAX_PREVIEW_JOBS`), `architecture.md`, `security-privacy.md` (đệm xem trước), `openapi.yaml` (hai endpoint), `GD1d6b-results.md`, hướng dẫn duyệt bằng mắt | đọc lại |
| 15 | Duyệt bằng mắt của chủ dự án (ghi nhận xét nguyên văn; PASS, PASS có điều kiện khai báo hoặc FAIL) | chủ dự án chạy theo hướng dẫn |

## 6. Rủi ro và giới hạn khai báo trước

1. **Xem trước chủ đề là xấp xỉ.** Phân tích và luật chạy trên proxy 1800 px nên EV và luật có thể khác nhẹ so với auto-edit thật (giải mã đủ độ phân giải); `sharpen`, `clarity`, khử nhiễu không co theo `scale` nên ảnh nhỏ khác ảnh đầy đủ về độ sắc. Giao diện ghi "Preview"; kết quả thật hiện ở ③ sau khi áp. Số đo công bố ở tiêu chí 4.
2. **Tốc độ chậm (đã đo ở spike, chủ dự án chấp nhận):** render CPU đầy đủ Recipe 9,3 s ở 640 px và 37,4 s ở 1280 px (trung vị, 30 ca = 6 ảnh × 5 chủ đề, build dev opt-level 1 như máy chủ đang chạy); khoảng 92% là khử nhiễu non-local means. Năm thẻ chủ đề xếp tuần tự khoảng 48 s mỗi ảnh (khoảng nửa phút khi `EDP_MAX_PREVIEW_JOBS = 2`), ảnh lớn 37 s lần đầu. Đã loại các phương án nhanh hơn theo quyết định 6: bỏ khử nhiễu (0,8 s và 3,3 s, gần ảnh cuối hơn) và render GPU qua tiến trình con. Có thể đổi sau mà không đổi API (chỉ đổi cách render bên trong).
3. **Tải CPU của máy chủ:** `EDP_MAX_PREVIEW_JOBS` giới hạn song song (mặc định 2, đề xuất); vẫn có thể làm chậm giải mã khi nhiều người dùng cùng lúc (nhóm 10 người, chưa kiểm tải).
4. **Đệm không tính hạn mức**; có thể làm đầy ổ nếu nhiều ảnh nhiều chủ đề (mỗi ảnh tối đa 5 chủ đề × JPEG 640 px và vài ảnh lớn); xóa ảnh xóa đệm; chưa có dọn đệm theo tuổi.
5. **Ảnh lớn 1280 px, không phóng to**, không kiểm tra màu sát (sRGB, JPEG 85); xem chi tiết và so màu chính xác là việc của d6c.
6. **Mặc định xuất `jpeg` `srgb` là đề xuất của trợ lý** (DEC-008 ưu tiên Affinity: `tiff16`).
7. Xuất cần GPU NVIDIA (503 nếu thiếu): xem trước, chọn chủ đề và auto-edit không cần GPU.
8. Không HTTPS (d6d), như d6a: chỉ chạy qua `127.0.0.1`.
9. Màu, bản dịch tiếng Việt cho chuỗi mới là đề xuất của trợ lý (như d6a); chưa kiểm trình đọc màn hình thật.
10. Máy hay thiếu bộ nhớ ảo (điểm lệch 8 của d5b): giữ `EDP_MAX_DECODE_JOBS=1` khi chạy e2e.

## 7. Cách làm

1. Duyệt spec này.
2. **Spike đo (đã làm 2026-11-16, thư mục thử `E:\tools\probe\gd1d6b`):** lõi `preview.rs` (đọc proxy, `render`, `jpeg`, `theme_result`, `masks_for`) và ba chương trình đo (`preview_bench`, `render_ablation`, `preview_accuracy`) chạy trên 6 ảnh thật (5 gốc và một ảnh bổ sung, không ghi tên tệp); số đo ở mục 3 điểm 6 và mục 6 điểm 2; chủ dự án đã chốt (quyết định 6). Số đo đầy đủ ghi vào `GD1d6b-results.md` (tiêu chí 3 và 4). `preview.rs` là mã sản phẩm dự kiến; ba chương trình đo là mã ném đi.
3. Controller viết và chạy mã web và Rust ở thư mục thử, kiểm chứng; viết plan từ mã đã chạy; chủ dự án duyệt plan.
4. Subagent Haiku 5.5 chép tệp, kiểm băm, chạy lệnh theo plan; controller kiểm chứng độc lập; đóng bằng tài liệu và duyệt bằng mắt.
