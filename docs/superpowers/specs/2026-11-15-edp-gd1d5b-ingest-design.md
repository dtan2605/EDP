# GĐ1d5b — Tải RAW lên và job nhập ảnh (ingest)

Ngày: 2026-11-15. Trạng thái: **đã duyệt 2026-11-15** (thiết kế duyệt từng phần trong phiên brainstorm, rồi chủ dự án duyệt bản viết thành tài liệu này).

Lát thứ hai của (d5) lớp máy chủ (d5a nền: `docs/gd1/GD1d5a-results.md`). (d5) chia: d5a nền (xong), **d5b tải RAW và job nhập ảnh (tài liệu này)**, d5c chủ đề, auto-edit job, Recipe có version, d5d xuất, tải có chữ ký, lô.

## 1. Mục tiêu và phạm vi

**Mục tiêu:** người dùng đã đăng nhập tải một hoặc nhiều tệp RAW (FR-005); mỗi tệp trở thành một ảnh trong thư viện và được xử lý nền độc lập, ra trạng thái Ready kèm proxy và thumbnail (FR-006), hoặc Failed kèm mã lỗi (FR-007); xem, thử lại và xóa ảnh (FR-007, FR-032); mỗi người chỉ thấy ảnh của mình (DEC-022).

**Trong phạm vi:**
- bảng `image`, `job` (migration `0002`); hàng đợi job trong tiến trình (ADR-008) với worker `ingest`;
- API: `POST` và `GET /v1/images`, `GET` và `DELETE /v1/images/{id}`, `POST /v1/images/{id}/retry` (mới), `GET /v1/images/{id}/proxy`, `GET /v1/images/{id}/thumbnail` (mới), `GET /v1/jobs/{id}`;
- hạn mức dung lượng và giới hạn kích thước tệp;
- hủy được giải mã đang chạy: thêm vào `edp-raw` một hàm giải mã có thể hủy (mục 4.8);
- cập nhật tài liệu kỹ thuật: `openapi.yaml`, `data-model.md`, `deployment.md`, `architecture.md`, `security-privacy.md`.

**Ngoài phạm vi (lát sau):** chủ đề và auto-edit (d5c; kiểm GPU ở `/readyz` cũng chuyển sang d5c vì ingest chỉ dùng CPU); xuất, tải có chữ ký, lô (d5d); mask; WebSocket xem trước; giao diện; cache linear nguyên độ phân giải; cấu hình ổ lưu trữ (UC-013, FR-033, FR-034); xóa dữ liệu cả tài khoản (FR-037); HTTPS; loại trùng tệp.

## 2. Căn cứ (tài liệu đã duyệt)

| ID | Nội dung dùng |
|---|---|
| FR-005, AC-FR-005-01, AC-FR-005-02 | tải nhiều tệp, kiểm định dạng và kích thước từng tệp; tệp lỗi không ảnh hưởng tệp khác; mỗi tệp được xử lý độc lập |
| FR-006, AC-FR-006-01 | đọc RAW, tạo bản xem trước và ảnh thu nhỏ, chuyển Ready; xem trước đúng hướng, đúng tỷ lệ |
| FR-007, AC-FR-007-01, AC-FR-007-02 | Failed kèm mã lỗi dễ hiểu, nêu hãng và model nếu đọc được; thử lại đưa ảnh về hàng đợi |
| FR-008, DEC-007 | ưu tiên Canon, Nikon, Sony; `docs/specs/raw-support-matrix.md` |
| FR-032, AC-FR-032-01, AC-FR-032-02 | xóa ảnh xóa cứng mọi dữ liệu dẫn xuất; ảnh đang xử lý thì hủy job rồi xóa |
| DEC-020 | RAW gốc giữ đến khi người dùng tự xóa |
| DEC-022 | mỗi người chỉ thấy ảnh của mình |
| ASM-009 | hạn mức dung lượng mỗi người cấu hình được (giá trị mặc định do chủ dự án chốt ở phiên này) |
| DEC-029 | nhật ký có `upload` và `delete` (bảng `audit_log` đã có ở d5a) |
| ADR-004, NFR-010 | giải mã RAW trong tiến trình con có giới hạn |
| ADR-008, ADR-010 | hàng đợi trong tiến trình; job độc lập cho mỗi ảnh |
| `docs/security/security-privacy.md` mục 3.2 | kiểm kích thước trước khi nhận hết, kiểm magic number, tên tệp ngẫu nhiên, giải mã trong tiến trình con |
| `docs/data/data-model.md` mục 2, 3, 4 | lược đồ `image`, `job`; bố cục thư mục; định dạng proxy |

Tài liệu kỹ thuật là đề xuất của trợ lý (SRC-004), được cập nhật theo spec này; SRS không đổi, không cần CR.

## 3. Quyết định của chủ dự án trong phiên brainstorm (2026-11-15)

1. Ingest **chỉ giữ proxy, thumbnail và siêu dữ liệu**, không lưu bản linear nguyên độ phân giải: auto-edit và xuất (d5c, d5d) giải mã lại từ RAW (thêm khoảng 13 giây mỗi lần, số đo GĐ2e). Cache nguyên độ phân giải có thể thêm sau như tối ưu mà không đổi API.
2. Kích thước tối đa **một tệp: 200 MB** (`EDP_MAX_UPLOAD_BYTES`; tệp mẫu lớn nhất 82,1 MB).
3. Hạn mức dung lượng RAW gốc **5 GB mỗi người** (`EDP_USER_QUOTA_BYTES`, quản trị đổi riêng từng người được); **tài khoản quản trị (`is_admin`) không giới hạn**. Hệ thống không có tài khoản "root" riêng, spec hiểu là quản trị.
4. Cùng một tệp tải lên hai lần là **hai ảnh độc lập** (không loại trùng; SHA-256 chỉ để kiểm toàn vẹn).
5. Xóa ảnh là **xóa cứng**, không có thùng rác (FR-032).
6. Kiểm GPU ở `/readyz` chuyển sang d5c.

Quy ước đơn vị: "MB" và "GB" ở trên là nhị phân (200 MiB, 5 GiB), cùng cách đo của PowerShell trong tài liệu này.

## 4. Thiết kế

### 4.1 Phụ thuộc mới của `edp-api`

`edp-core`, `edp-raw`, `edp-export` (WebP, `resize_linear`), `edp-analyze` (`analyze`), `edp-engine` (chỉ hàm CPU tham chiếu `reference::render_with` cho thumbnail; không khởi tạo GPU ở d5b), `half` (đã ghim ở workspace, ghi proxy f16), và tính năng `multipart` của `axum`. Quy tắc kiến trúc giữ nguyên: logic biến đổi màu chỉ ở `edp-engine`; `edp-api` không tự viết công thức màu. Thư viện mới (multipart và phụ thuộc kèm theo) phải qua kiểm giấy phép NFR-016 như d5a.

### 4.2 Cấu hình (thêm vào `Config`)

| Biến | Mặc định | Ghi chú |
|---|---|---|
| `EDP_MAX_UPLOAD_BYTES` | 209715200 (200 MiB) | một tệp; chủ dự án chốt |
| `EDP_USER_QUOTA_BYTES` | 5368709120 (5 GiB) | mỗi người dùng thường; quản trị không giới hạn; `user.quota_bytes` riêng của người dùng nếu có thì ưu tiên (chỉ áp cho người không phải quản trị) |
| `EDP_MAX_INGEST_JOBS` | 2 | số job ingest chạy song song (**mới**; đề xuất của trợ lý: máy 6 lõi, bộ nhớ đỉnh giải mã đo được tối đa 1,34 GiB ở GĐ2e) |
| `EDP_RAW_CLI` | `edp-raw-cli.exe` cạnh tệp chạy `edp-api` | đường dẫn công cụ giải mã (**mới**) |
| `EDP_DECODE_TIMEOUT_SECONDS` | 600 | có sẵn ở `deployment.md`; mặc định theo `edp-auto` (GĐ2e) |
| `EDP_DECODE_MEM_LIMIT_BYTES` | 12884901888 (12 GiB) | có sẵn ở `deployment.md`; mặc định theo `edp-auto` (GĐ2e) |

Khởi động thất bại (mã 2) nếu `EDP_RAW_CLI` không tồn tại.

### 4.3 Dữ liệu (migration `0002`)

- `image`: các cột của `data-model.md` mục 2 (`id`, `user_id` xóa theo người dùng, `filename`, `sha256`, `size_bytes`, `make`, `model`, `width`, `height`, `status` thuộc `queued`, `processing`, `ready`, `failed`, `error_code`, `libraw_version`, `created_at`), **bỏ `deleted_at`** (xóa cứng) và **thêm** `stored_name TEXT NOT NULL` (tên tệp ngẫu nhiên trong thư mục `original/`) và `error_detail TEXT` (thông điệp ngắn không chứa đường dẫn). Chỉ mục `image_user(user_id, created_at DESC)`.
- `job`: như `data-model.md` mục 2 (`id`, `image_id` xóa theo ảnh, `kind` thuộc `ingest`, `auto_edit`, `mask`, `export`, `status` thuộc `queued`, `running`, `done`, `failed`, `attempt`, `error_code`, `payload_json`, `result_json`, `created_at`, `started_at`, `finished_at`); d5b chỉ tạo job `ingest`; chỉ mục `job_status(status, created_at)`.
- `result_json` của job `ingest` ghi `{elapsed_ms, peak_memory_bytes, decode_ms, proxy: {width, height}}` (số đo, không có đường dẫn).
- Quan hệ trạng thái: job `queued` ↔ ảnh `queued`; job `running` ↔ ảnh `processing`; job `done` ↔ ảnh `ready`; job `failed` ↔ ảnh `failed`.

`data-model.md` được cập nhật khớp.

### 4.4 Bố cục tệp

`<EDP_DATA_DIR>/users/<user_id>/images/<image_id>/original/<stored_name>` (RAW gốc, bất biến), `proxy.f16`, `thumb.webp` cùng thư mục `<image_id>`; thư mục tạm `<EDP_DATA_DIR>/tmp/` cho tệp đang nhận và đầu ra giải mã. `stored_name` là 128 bit ngẫu nhiên (hex) cộng đuôi lấy từ họ định dạng đã nhận ra (xem 4.5), không bao giờ lấy từ tên người dùng. Khi khởi động, thư mục `tmp/` được dọn sạch (mọi tệp trong đó là dang dở). Mọi đường dẫn dựng từ `user_id` và `image_id` do hệ thống sinh (UUID), không từ dữ liệu của người dùng.

### 4.5 Nhận tệp (`POST /v1/images`)

`multipart/form-data`, các phần tên `file` (một hoặc nhiều). Mỗi tệp được xử lý riêng và trả kết quả riêng:

1. **Truyền dòng** vào `tmp/`, vừa ghi vừa tính SHA-256 và đếm byte; **dừng ngay** khi vượt `EDP_MAX_UPLOAD_BYTES` (`UPLOAD_TOO_LARGE`) hoặc khi vượt phần hạn mức còn lại của người dùng thường (`QUOTA_EXCEEDED`), không đọc hết tệp rồi mới kiểm (tài liệu bảo mật mục 3.2 điểm 1).
2. **Kiểm đầu tệp** (không tin phần mở rộng): tệp phải bắt đầu bằng `II*\0` hoặc `MM\0*` (họ TIFF: CR2, NEF, ARW, DNG) hoặc có `ftypcrx ` ở byte 4 đến 12 (CR3). Khác thì `UPLOAD_NOT_RAW`. Đây là lọc nhanh để từ chối sớm; **giải mã thật ở job mới là phép thử cuối** (định dạng không giải mã được thì `RAW_UNSUPPORTED`).
3. **Cấp chỗ và ghi nhận trong một giao dịch SQLite** (chống hai tệp đồng thời cùng qua hạn mức): kiểm tổng `size_bytes` của người dùng cộng tệp mới không vượt hạn mức, chèn bản ghi `image` (`queued`) và `job` (`queued`); thất bại thì xóa tệp tạm. Rồi chuyển tệp tạm vào `original/<stored_name>`; lỗi ghi vì hết chỗ ổ đĩa thì `STORAGE_FULL`.
4. Ghi nhật ký `upload` (`target_id` là `image_id`) cho mỗi tệp được nhận.

Phản hồi `202`: `{items: [{filename, image?, error?}]}`, mỗi phần tử ứng với một tệp theo thứ tự nhận; tệp lỗi mang `error` (`code`, `message`) và không có `image`; các tệp khác vẫn được nhận (AC-FR-005-02). Không giới hạn số tệp mỗi yêu cầu; kích thước tổng bị chặn gián tiếp bởi hạn mức và giới hạn từng tệp. `filename` hiển thị đã làm sạch (bỏ thành phần đường dẫn, ký tự điều khiển, tối đa 255 ký tự). Tải lên cần tiêu đề `X-EDP-Request: 1` như mọi yêu cầu thay đổi dữ liệu (d5a).

### 4.6 Job `ingest`

Worker lấy job `queued` cũ nhất, tối đa `EDP_MAX_INGEST_JOBS` job cùng lúc. Việc lấy job là một câu lệnh nguyên tử (`UPDATE ... WHERE status = 'queued'` đặt `running`, `started_at`, `attempt + 1`); ảnh sang `processing`. Các bước:

1. `decode_isolated` (mặc định `Rebuild(7)`, `DecodeOptions::default()`) với `Limits {timeout: EDP_DECODE_TIMEOUT_SECONDS, max_memory: EDP_DECODE_MEM_LIMIT_BYTES}`, ra thư mục tạm riêng của job trong `tmp/`; đọc `RawInfo` (hãng, model, kích thước sau khi xoay, phiên bản LibRaw). Ảnh đầu ra đã đúng hướng (`orientation_flip` đã áp một lần ở giải mã).
2. Đọc ảnh linear Rec.2020 f32, thu nhỏ bằng `resize_linear` (Lanczos3 trong không gian tuyến tính) xuống cạnh dài **1800 px** (khoảng 2 MP, `data-model.md` mục 4; không phóng to nếu ảnh nhỏ hơn) và ghi `proxy.f16` (4.7).
3. Thumbnail: thu nhỏ tiếp từ proxy xuống cạnh dài **320 px**; `edp-analyze::analyze` (tham số mặc định) trên proxy cho EV chuẩn hóa; render bằng `edp_engine::reference::render_with` với Recipe chỉ có `base.exposure` bằng EV đó, đích sRGB (CPU, cùng mã màu với engine); mã hóa WebP lossy bằng `edp-export` (không GPS, không EXIF cá nhân) và ghi `thumb.webp`. Thumbnail là xem nhanh chưa chỉnh chủ đề; sau auto-edit (d5c) sẽ được tạo lại.
4. Xóa thư mục tạm của job; cập nhật `image` (hãng, model, kích thước, `libraw_version`, `ready`) và job (`done`, `finished_at`, `result_json`).

Lỗi: `RawError::Unsupported` → ảnh `failed`, `error_code` `RAW_UNSUPPORTED`, `make` và `model` nếu đọc được, `error_detail` là thông điệp ngắn không chứa đường dẫn (AC-FR-007-01); `RawError::Limit` → `RAW_DECODE_LIMIT`; lỗi khác (đọc tệp, ghi) → `INGEST_IO`. Lỗi không làm dừng worker hay job khác.

### 4.7 Định dạng proxy (`proxy.f16`)

Đề xuất của trợ lý theo `data-model.md` mục 4 (header có `working_space_id` để phát hiện đổi working space): tiêu đề 32 byte little-endian gồm `magic` (8 byte, `EDPPROXY`), `version` (u32 = 1), `width` (u32), `height` (u32), `channels` (u32 = 3), `dtype` (u32 = 1 nghĩa là f16 IEEE nửa độ chính xác), `working_space_id` (u32 = 1 nghĩa là linear Rec.2020); sau đó dữ liệu RGB xen kẽ, theo hàng từ trên xuống, mỗi giá trị 2 byte (`half::f16`). Giá trị trên 1,0 được giữ (phục hồi vùng cháy có thể vượt 1,0) trong phạm vi biểu diễn f16; ngoài phạm vi thì kẹp ở giá trị hữu hạn lớn nhất của f16.

### 4.8 Hủy giải mã (thay đổi nhỏ ở `edp-raw`)

Thêm `decode_isolated_cancellable(cli, raw, out_dir, options, limits, cancel: &AtomicBool)`: cùng hành vi `decode_isolated` nhưng ở mỗi vòng thăm dò (10 ms), nếu `cancel` đã đặt thì kill tiến trình con và trả biến thể mới `RawError::Cancelled` (mã `RAW_CANCELLED`, không phải lỗi của người dùng). `decode_isolated` gọi hàm mới với cờ không bao giờ đặt, nên hành vi và test hiện có giữ nguyên. Biến thể mới của `RawError` phải được xử lý ở các nơi `match` đang có (`edp-auto`); `edp-auto` coi như lỗi không mong đợi (không xảy ra vì không hủy).

### 4.9 Thử lại, xóa, khởi động lại

- **Thử lại** (`POST /v1/images/{id}/retry`): chỉ ảnh `failed`; tạo job `ingest` mới (`queued`), ảnh về `queued`, xóa `error_code` và `error_detail` (AC-FR-007-02). Ảnh khác trạng thái trả 409 `RETRY_NOT_ALLOWED`.
- **Xóa** (`DELETE /v1/images/{id}`): đặt cờ hủy của job đang chạy của ảnh (nếu có) rồi chờ job dừng (tối đa vài giây nhờ vòng thăm dò 10 ms), hủy job `queued` của ảnh, xóa thư mục `<image_id>` (RAW gốc, proxy, thumbnail), rồi xóa bản ghi `image` (và `job` theo khóa ngoại) trong một giao dịch; ghi nhật ký `delete`. Không còn tệp hay bản ghi nào của ảnh (AC-FR-032-01, AC-FR-032-02). Trả 204; ảnh không có hoặc của người khác trả 404. Xóa ảnh làm giảm dung lượng đã dùng ngay.
- **Khởi động lại:** job `running` quay về `queued` (ảnh về `queued`), job `queued` được nhặt lại; thư mục `tmp/` được dọn. Mỗi lần job vào `running` tăng `attempt`.

### 4.10 API

Lỗi theo định dạng sẵn có `{code, message, request_id}`. Mọi đường dẫn dưới đây cần phiên hợp lệ và đã đổi mật khẩu tạm (`ActiveUser` của d5a); ảnh hay job của người khác trả **404** như không tồn tại (DEC-022).

| Endpoint | Kết quả chính |
|---|---|
| `POST /v1/images` | 202 `{items: [...]}` như 4.5 |
| `GET /v1/images?cursor=&limit=` | danh sách ảnh của người dùng, mới nhất trước, phân trang theo con trỏ (`limit` mặc định 50, tối đa 100 như OpenAPI có sẵn) |
| `GET /v1/images/{id}` | `Image` (`id`, `status`, `filename`, `make`, `model`, `width`, `height`, `size_bytes`, `created_at`, `error` nếu `failed`) |
| `POST /v1/images/{id}/retry` | 202 `Image`; 409 `RETRY_NOT_ALLOWED` |
| `DELETE /v1/images/{id}` | 204 |
| `GET /v1/images/{id}/proxy` | `application/octet-stream`, tệp `proxy.f16`; 409 `IMAGE_NOT_READY` nếu chưa `ready` |
| `GET /v1/images/{id}/thumbnail` | `image/webp`; 409 `IMAGE_NOT_READY` |
| `GET /v1/jobs/{id}` | `{id, image_id, kind, status, attempt, error_code, created_at, started_at, finished_at}`; chỉ job của ảnh của người dùng |

Mã lỗi mới: `UPLOAD_TOO_LARGE` (từng tệp, 413 nếu cả yêu cầu bị từ chối; trong `items` nằm ở phần tử), `UPLOAD_NOT_RAW`, `QUOTA_EXCEEDED`, `STORAGE_FULL`, `IMAGE_NOT_READY` (409), `RETRY_NOT_ALLOWED` (409), `RAW_UNSUPPORTED`, `RAW_DECODE_LIMIT`, `INGEST_IO`. `openapi.yaml` được cập nhật: `POST /v1/images` trả danh sách kết quả từng tệp, thêm `retry` và `thumbnail`, schema `Image` có thêm trường, `GET /v1/jobs/{id}`.

### 4.11 Ghi log và bảo mật

Không log tên tệp gốc, nội dung, đường dẫn tệp hay thông tin người dùng ngoài `request_id`, `image_id` và `job_id`. Tiến trình con giải mã không có quyền ghi ngoài thư mục tạm của job theo Job Object hiện có của `edp-raw` (giới hạn bộ nhớ và thời gian); sandbox hệ điều hành mạnh hơn và chặn mạng là việc ngoài phạm vi (chỉ Job Object của Windows). Tên tệp trong hệ thống tệp do hệ thống sinh nên không có path traversal từ tên tệp tải lên.

## 5. Tiêu chí ra

| # | Tiêu chí | Kiểm bằng |
|---|---|---|
| 1 | Tải nhiều RAW thật (nhiều hãng): mỗi tệp thành một ảnh, lên `ready`, proxy và thumbnail đúng kích thước và hướng; tệp không phải RAW hoặc quá lớn bị từ chối riêng và các tệp khác vẫn nhận | test tích hợp với RAW trong `spikes/samples` |
| 2 | Proxy đúng định dạng 4.7 và khớp giải mã của `edp-auto` sau khi thu nhỏ (cùng bộ thu nhỏ, sai khác chỉ do làm tròn f16) | test đọc `proxy.f16` rồi so với `edp-raw` cộng `resize_linear`; sai số tối đa ghi lại |
| 3 | Thumbnail là WebP hợp lệ, cạnh dài 320 px (hoặc nhỏ hơn nếu ảnh nhỏ), không có GPS hay EXIF cá nhân | test và kiểm độc lập bằng Python (Pillow) |
| 4 | RAW hỏng hoặc định dạng chưa hỗ trợ: ảnh `failed` với `RAW_UNSUPPORTED`, nêu hãng và model nếu đọc được; thử lại về `queued`; thử lại ảnh không `failed` bị 409 | test (tệp hỏng tạo từ RAW mẫu bằng cách cắt hay làm sai đầu tệp) |
| 5 | Hạn mức: người dùng thường vượt 5 GiB bị `QUOTA_EXCEEDED` riêng tệp; quản trị không bị giới hạn; `user.quota_bytes` riêng được tôn trọng; hai tải lên đồng thời không cùng vượt hạn mức; xóa ảnh trả lại dung lượng | test (hạn mức nhỏ lấy từ cấu hình để không cần tệp lớn) |
| 6 | Cô lập: ảnh, proxy, thumbnail và job của người dùng A là 404 với người dùng B ở mọi endpoint | test |
| 7 | Xóa: ảnh `ready`, `failed`, `queued` và đang `processing` đều xóa sạch (thư mục và bản ghi); ảnh đang xử lý thì giải mã bị hủy | test (kiểm cả sự biến mất của tiến trình `edp-raw-cli`) |
| 8 | Khởi động lại giữa chừng: job `running` quay về `queued` và chạy xong; `tmp/` được dọn | test |
| 9 | Hai job ingest chạy song song không vượt `EDP_MAX_INGEST_JOBS`; một job lỗi không dừng job khác | test |
| 10 | `edp-raw` thêm `decode_isolated_cancellable`; mọi test hiện có của `edp-raw` và `edp-auto` vẫn đạt | `cargo test --workspace` |
| 11 | Chạy thật: máy chủ thật, script HTTP tải 10 ảnh RAW nhiều model (không in tên tệp), đợi `ready`, tải proxy và thumbnail, thử lại, xóa; ghi thời gian mỗi ảnh và bộ nhớ đỉnh từ `result_json` | script `tools/api/e2e_ingest.py`, controller chạy |
| 12 | `cargo test --workspace` đạt; wasm không đổi; `cargo tree -p edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio`, `hyper`; giấy phép thư viện mới | lệnh |
| 13 | Tài liệu: `openapi.yaml`, `data-model.md`, `deployment.md`, `architecture.md`, `security-privacy.md`, `GD1d5b-results.md` | đọc lại |

Mốc kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`.

## 6. Rủi ro và giới hạn khai báo trước

1. **Không HTTPS** (như d5a): RAW tải lên đi trần trên mạng nếu mở ra ngoài localhost.
2. **Giới hạn và tham số là đề xuất chưa hiệu chuẩn:** 1800 px, 320 px, 2 job song song, mặc định 600 giây và 12 GiB giải mã (lấy từ `edp-auto`), định dạng proxy 32 byte.
3. **Auto-edit chậm hơn** vì không có cache nguyên độ phân giải: mỗi lần giải mã lại thêm khoảng 13 giây (số đo GĐ2e); cache để lát sau nếu cần.
4. **Quản trị không giới hạn dung lượng** có thể làm đầy ổ đĩa; chỉ chặn khi ghi lỗi hết chỗ (`STORAGE_FULL`). Ổ E hiện còn khoảng 77 GB (thư mục `target` của các lần build chiếm nhiều).
5. **Lọc đầu tệp chỉ nhận họ TIFF và CR3**; RAW họ khác (ví dụ RAF, ORF) bị từ chối ngay dù LibRaw có thể đọc được; thêm khi có yêu cầu và tệp mẫu (DEC-007 chỉ ưu tiên Canon, Nikon, Sony).
6. **Không kiểm tải** (nhiều người tải đồng thời), không kiểm tệp thật lớn trên 100 MB (tệp mẫu lớn nhất 82,1 MB), không pentest.
7. **Sandbox yếu:** chỉ Job Object của Windows (thời gian, bộ nhớ); không chặn mạng hay quyền ghi của tiến trình con ở mức hệ điều hành (ADR-004 nêu sandbox mạnh hơn là hướng tốt hơn).
8. **Mất proxy là mất nhanh:** proxy và thumbnail tạo lại được bằng thử lại ingest, nhưng không có chức năng "tạo lại" riêng cho ảnh `ready` ở d5b.
9. **Thumbnail chưa theo chủ đề:** chỉ phơi sáng tự động trên ảnh chưa chỉnh; sẽ đổi sau auto-edit ở d5c.
10. Ảnh có người: kiểm thử chỉ đọc số và kích thước, không mở ảnh (CLAUDE.md quy tắc 9); proxy và thumbnail sinh ra trong thư mục dữ liệu thử, không gửi ra ngoài.

## 7. Cách làm

Theo quy trình dự án: plan viết từ mã đã chạy thử ở thư mục thử `E:\tools\probe\gd1d5b` (bản sao của dự án không kèm `target`, vì ingest cần `edp-raw`, `edp-export`, `edp-analyze`, `edp-engine`), subagent Haiku 5.5 chép và kiểm, controller xác minh bằng chạy lại và chạy thật; không commit, không `git init`. Các test mới của `edp-api` cần `EDP_RAW_SAMPLES`, `EDP_RAW_CLI` và `E:\msys64\mingw64\bin` trong PATH (đã có sau `. E:\tools\edp-env.ps1`); thiếu thì test HỎNG, không bỏ qua im lặng. `cargo test --workspace` đã dùng các biến này sẵn.
