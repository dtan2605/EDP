# GĐ1d5c — Chủ đề, job auto-edit và Recipe có revision

Ngày: 2026-11-15. Trạng thái: **đã duyệt 2026-11-15** (thiết kế duyệt từng phần trong phiên brainstorm, rồi chủ dự án duyệt bản viết thành tài liệu này).

Lát thứ ba của (d5) lớp máy chủ (d5a nền, d5b tải RAW và ingest: `docs/gd1/GD1d5a-results.md`, `GD1d5b-results.md`). (d5) chia: d5a nền (xong), d5b ingest (xong), **d5c lõi auto-edit (tài liệu này)**, d5d xuất, tải có chữ ký, lô, kiểm GPU ở `/readyz`.

## 1. Mục tiêu và phạm vi

**Mục tiêu:** người dùng chọn một chủ đề cho ảnh đã `ready`; hệ thống tự chỉnh (chuẩn hóa phơi sáng và cân bằng trắng, áp chủ đề, lớp da và nền) bằng job nền và ghi thành một **revision Recipe**; người dùng xem, lưu bản chỉnh tay có kiểm soát xung đột, xem lịch sử và khôi phục revision cũ.

**Trong phạm vi:**
- danh sách 5 chủ đề có sẵn (FR-009);
- job `auto_edit` (FR-010): giải mã lại RAW, `edp_theme::auto_edit_with_subject` với mô hình mặt nạ, ghi revision, tạo lại thumbnail theo Recipe;
- Recipe có revision: xem, lưu có `base_revision` và 409, lịch sử, khôi phục (FR-016); kẹp giá trị về biên (FR-014 AC-02);
- cảnh báo khi áp lại chủ đề lên ảnh đã chỉnh tay (FR-012);
- dùng chung hàng đợi và nhóm worker của d5b cho `ingest` và `auto_edit`;
- cập nhật tài liệu kỹ thuật: `openapi.yaml`, `data-model.md`, `deployment.md`, `architecture.md`, `security-privacy.md`.

**Ngoài phạm vi (lát sau):** chủ đề cá nhân (UC-008, FR-023, FR-024) và quản trị chủ đề (UC-012, FR-025), cùng lát quản trị; xuất, tải có chữ ký, lô (d5d; kiểm GPU ở `/readyz` cũng ở d5d vì auto-edit chỉ dùng CPU); mask do người dùng vẽ và mask lưu (FR-019); lệnh câu chữ (UC-007); WebSocket xem trước; giao diện; `preview_url` của chủ đề (ảnh xem trước chủ đề, FR-009, vẫn là việc mở từ GĐ2b); HTTPS.

## 2. Căn cứ (tài liệu đã duyệt)

| ID | Nội dung dùng |
|---|---|
| FR-009, AC-FR-009-01 | 5 chủ đề có sẵn, tên hai ngôn ngữ (`themes/<id>/theme.json` là nguồn chính, GĐ2b) |
| FR-010, AC-FR-010-01, AC-FR-010-02 | auto-edit sinh revision Recipe ghi chủ đề và phiên bản đã dùng; giữ chi tiết vùng sáng theo luật của chủ đề |
| FR-012, AC-FR-012-01, AC-FR-012-02 | cảnh báo trước khi áp chủ đề lên ảnh đã chỉnh tay; giữ revision trước để hoàn tác |
| FR-013 | danh sách ảnh đã chỉnh kèm chủ đề đã dùng |
| FR-014, AC-FR-014-02 | giá trị vượt khoảng thì kẹp về biên |
| FR-016, AC-FR-016-01, AC-FR-016-02 | lưu revision, hoàn tác, xung đột thì hỏi thay vì ghi đè |
| DEC-022 | mỗi người chỉ thấy ảnh của mình |
| ADR-006 | Recipe JSON là nguồn sự thật duy nhất của mọi phép chỉnh |
| ADR-008, ADR-010 | hàng đợi trong tiến trình; một job cho mỗi ảnh |
| `docs/data/data-model.md` mục 2 | bảng `recipe_revision`, `job` |
| GĐ2b, GĐ2c, GĐ2d, GĐ2f, GĐ2g | `auto_edit_with_subject`, mô hình `models/selfie_multiclass_256x256.onnx` (SHA-256 ghim), chủ đề `version` 3 |

Tài liệu kỹ thuật là đề xuất của trợ lý (SRC-004), được cập nhật theo spec này; SRS không đổi, không cần CR.

## 3. Quyết định của chủ dự án trong phiên brainstorm (2026-11-15)

1. Phạm vi d5c là **lõi auto-edit** (chủ đề cá nhân và quản trị chủ đề để lát sau).
2. Job auto-edit **giải mã lại ảnh đầy đủ** rồi phân tích (giữ đúng hành vi đã duyệt ở GĐ2f, GĐ2g), không phân tích trên proxy. Số đo của controller (6 ảnh × 5 chủ đề, ảnh đầy đủ so với proxy 1800 px qua f16): EV chuẩn hóa giống hệt (lệch tối đa 0,0000), tỷ lệ da và người lệch dưới 0,001, số lớp và cấu trúc Recipe giống nhau 30/30; khác ở ảnh `nef` tối, nhiễu: `luma_p05` 0,00983 (ảnh đủ) so với 0,01227 (proxy) nên luật `lift-deep-shadows` (ngưỡng `luma_p05 < 0,01`) bật ở ảnh đủ nhưng không bật ở proxy, cân bằng trắng lệch 167 K.
3. `POST .../auto-edit` trả **202 kèm job** (đổi từ 200 đồng bộ trong `openapi.yaml`).
4. Biến `EDP_MAX_INGEST_JOBS` **đổi tên thành `EDP_MAX_DECODE_JOBS`** (nhóm worker dùng chung cho `ingest` và `auto_edit`).
5. `edp-api serve` **thoát mã 2 nếu không nạp được mô hình mặt nạ**.
6. Kiểm GPU ở `/readyz` chuyển sang d5d.

## 4. Thiết kế

### 4.1 Phụ thuộc mới của `edp-api`

`edp-theme` (chủ đề và `auto_edit_with_subject`) và `edp-mask` (mô hình `tract-onnx`, chỉ native; `SkinModel` dùng chung được giữa các luồng, đã kiểm bằng biên dịch `Send + Sync`). Cả hai đã nằm trong workspace; `tract-onnx` kéo thêm nhiều gói vào cây phụ thuộc của `edp-api`: giấy phép phải kiểm lại (NFR-016). Build `edp-api` dùng `-j 1` khi bộ nhớ ảo cạn.

### 4.2 Cấu hình

| Biến | Mặc định | Ghi chú |
|---|---|---|
| `EDP_MAX_DECODE_JOBS` | 2 | **đổi tên từ `EDP_MAX_INGEST_JOBS`**; số job giải mã (`ingest` và `auto_edit` cộng lại) chạy song song; tên cũ không còn được đọc |
| `EDP_MODEL_DIR` | thư mục `models` cạnh tệp chạy `edp-api` | chứa `selfie_multiclass_256x256.onnx`; kiểm SHA-256 bằng `SkinModel::load`; `serve` thoát mã 2 nếu thiếu hoặc sai băm |

Các biến khác giữ nguyên (d5a, d5b).

### 4.3 Dữ liệu (migration `0003`)

`recipe_revision` theo `data-model.md` mục 2: `image_id` (xóa theo ảnh), `revision` (1, 2, 3, ...), `schema_version` (= `recipe.version`), `recipe_json`, `theme_id`, `theme_version`, `label`, `created_at`; khóa chính (`image_id`, `revision`). `label` thuộc: `auto` (do job auto-edit), `manual` (do `PUT`), `restore:<N>` (khôi phục từ revision N). `job.kind` đã có `auto_edit`; `payload_json` của job `auto_edit` là `{"theme_id", "theme_version"}`; `result_json` ghi `{revision, elapsed_ms, decode_ms, peak_memory_bytes, analysis, rules, clamped, notes, subject}` (số đo và báo cáo của `ThemeResult`, không có đường dẫn).

**Quy ước revision:** 0 nghĩa là chưa có Recipe. Revision mới nhất của một ảnh là số lớn nhất.

### 4.4 Chủ đề

Chủ đề có sẵn nạp một lần lúc khởi động từ `edp_theme::builtin_themes()` (dữ liệu nhúng; `themes/<id>/theme.json` là nguồn chính) vào `AppState`. `GET /v1/themes` (cần phiên hợp lệ và đã đổi mật khẩu tạm) trả `[{id, version, name: {en, vi}}]` theo thứ tự cố định; chưa có `preview_url`. Chủ đề không tìm thấy: `404 THEME_NOT_FOUND`.

### 4.5 Job `auto_edit`

`POST /v1/images/{id}/auto-edit` nhận `{theme_id, force?}`. Kiểm theo thứ tự: ảnh của người dùng (404); ảnh `ready` (409 `IMAGE_NOT_READY`); chủ đề tồn tại (404 `THEME_NOT_FOUND`); không có job `auto_edit` đang `queued` hoặc `running` của ảnh (409 `AUTO_EDIT_IN_PROGRESS`); nếu revision mới nhất của ảnh có `label` khác `auto` và không `force` thì **409 `RECIPE_HAS_MANUAL_EDITS`** kèm `current_revision` (FR-012, AC-01). Rồi chèn job (kiểm và chèn trong một giao dịch `BEGIN IMMEDIATE`) và trả `202` với `{job_id, image_id, theme_id, theme_version}`. Ảnh vẫn `ready` suốt thời gian job.

Worker (cùng nhóm với `ingest`, lấy job `queued` cũ nhất của cả hai loại): giải mã bằng `decode_isolated_cancellable` (`Rebuild(7)`, giới hạn như ingest); đọc ảnh linear Rec.2020 f32; `edp_theme::auto_edit_with_subject(ảnh, chủ đề, |ảnh, ev| skin.estimate_masks(...))` như `edp-auto` (lớp `auto-skin`, `auto-background` theo mục `subject` của chủ đề); ghi **revision mới** (số kế tiếp, `label` `auto`, `theme_id` và `theme_version` của chủ đề) cùng báo cáo vào `result_json`, trong một giao dịch; tạo lại thumbnail 320 px bằng cách render Recipe trên CPU (`reference::render_with_masks`, ảnh thu nhỏ từ ảnh đầy đủ, mặt nạ của job) và ghi `thumb.webp` nguyên tử; xóa thư mục tạm. Lỗi giải mã dùng mã như ingest (`RAW_UNSUPPORTED`, `RAW_DECODE_LIMIT`); lỗi khác `AUTO_EDIT_FAILED`; ảnh vẫn `ready` và job `failed` kèm mã. Thumbnail không tạo lại được thì giữ thumbnail cũ và ghi vào `notes`; không làm hỏng job. Revision do job ghi là **lần ghi mới nhất ngay cả khi người dùng vừa lưu revision `manual` trong lúc job chạy**: bản chỉnh tay đó nằm trong lịch sử (kiểm FR-012 ở lúc yêu cầu, không ở lúc ghi).

Hủy khi xóa ảnh: dùng chung sổ cờ hủy theo `image_id` của d5b (một ảnh có tối đa một job giải mã đang chạy nên không va nhau). Khởi động lại: job `running` về `queued` như d5b (cho cả hai loại).

### 4.6 Recipe có revision

| Endpoint | Hành vi |
|---|---|
| `GET /v1/images/{id}/recipe[?revision=N]` | bản mới nhất, hoặc revision N (404 `REVISION_NOT_FOUND`); chưa có Recipe: `{revision: 0, recipe: <Recipe rỗng hợp lệ>}`; trả `{revision, recipe, label, theme, created_at}` |
| `PUT /v1/images/{id}/recipe` | `{base_revision, recipe}`; ảnh phải `ready`; giải mã `Recipe` bằng `serde` rồi `clamp_to_ranges` (trả `clamped`), rồi `validate` (sai: 422 `RECIPE_INVALID` kèm thông điệp); trong giao dịch `BEGIN IMMEDIATE`: nếu revision mới nhất khác `base_revision` thì **409 `REVISION_CONFLICT`** kèm `current` (revision và Recipe mới nhất; FR-016 AC-02), không thì ghi revision `base_revision + 1` với `label` `manual` và `theme` lấy theo Recipe gửi lên; trả 200 `{revision, recipe, clamped}` |
| `GET /v1/images/{id}/recipe/history` | `[{revision, label, theme_id, theme_version, created_at}]`, mới nhất trước |
| `POST /v1/images/{id}/recipe/restore` | `{revision, base_revision}`; tạo revision **mới** sao chép nội dung revision cũ (`label` `restore:<N>`), cùng kiểm xung đột; không xóa lịch sử (FR-016 AC-01, FR-012 AC-02) |

Lớp vùng và mặt nạ: `PUT` chấp nhận Recipe qua `validate` (kể cả `layers` có tham chiếu mặt nạ `skin`, `background`); việc mặt nạ có tồn tại hay không được kiểm khi **xuất** (d5d), vì d5c không lưu mặt nạ (mặt nạ tự động tính lại từ RAW khi xuất). Kích thước thân yêu cầu theo mặc định của axum (2 MB).

### 4.7 Ảnh có thêm thông tin chủ đề

`Image` (mọi phản hồi) có thêm `revision` (số revision mới nhất, 0 nếu chưa có) và `theme` (`{id, version}` của revision mới nhất, `null` nếu không có), cho danh sách ảnh đã chỉnh (FR-013). `GET /v1/jobs/{id}` có thêm `result` (đối tượng, từ `result_json`; không có đường dẫn) cho mọi loại job.

### 4.8 API và mã lỗi

Lỗi theo định dạng sẵn có `{code, message, request_id}`; `REVISION_CONFLICT` và `RECIPE_HAS_MANUAL_EDITS` thêm trường `current` và `current_revision`. Mã mới: `THEME_NOT_FOUND` (404), `REVISION_NOT_FOUND` (404), `IMAGE_NOT_READY` (409, đã có), `AUTO_EDIT_IN_PROGRESS` (409), `RECIPE_HAS_MANUAL_EDITS` (409), `REVISION_CONFLICT` (409), `RECIPE_INVALID` (422), `AUTO_EDIT_FAILED`, `MODEL_UNAVAILABLE` (trong `error` của job; lúc chạy bình thường `serve` đã thoát nếu thiếu mô hình). Mọi endpoint lọc theo `user_id` của phiên; ảnh hay job của người khác trả 404 (DEC-022). `openapi.yaml` cập nhật: `auto-edit` trả 202, các endpoint Recipe, schema `RecipeEnvelope`, `Image`, `Job`.

### 4.9 Ghi log và bảo mật

Như d5b: không log tên tệp, đường dẫn hay nội dung Recipe; log chỉ `request_id`, `image_id`, `job_id`, mã và số đo.

## 5. Tiêu chí ra

| # | Tiêu chí | Kiểm bằng |
|---|---|---|
| 1 | `GET /v1/themes` trả đúng 5 chủ đề (id, version, tên en và vi) khớp `themes/<id>/theme.json`; cần đăng nhập | test |
| 2 | Recipe do job `auto_edit` ghi **bằng đúng** Recipe tính độc lập bằng `auto_edit_with_subject` trên cùng ảnh giải mã (so JSON từng trường) cho ít nhất hai chủ đề và hai ảnh; revision 1, `label` `auto`, `theme` đúng chủ đề và phiên bản (AC-FR-010-01) | test với RAW thật và mô hình thật |
| 3 | FR-012: revision mới nhất là `manual` thì không `force` bị 409 `RECIPE_HAS_MANUAL_EDITS`; `force` thì áp và mọi revision cũ còn nguyên; revision mới nhất là `auto` thì áp lại không bị cảnh báo | test |
| 4 | Revision: `PUT` đúng `base_revision` thì tăng revision; sai thì 409 `REVISION_CONFLICT` kèm bản mới nhất; giá trị ngoài biên bị kẹp và báo `clamped`; Recipe sai cấu trúc 422; `restore` tạo revision mới đúng nội dung; hai `PUT` đồng thời cùng `base_revision` chỉ một thành công | test |
| 5 | Thumbnail sau auto-edit là WebP hợp lệ, cạnh dài 320, khác thumbnail của ingest, không GPS hay hãng, model | test và kiểm Pillow |
| 6 | Cô lập: chủ đề cần phiên; Recipe, lịch sử, auto-edit, restore, job của A là 404 với B | test |
| 7 | Xóa ảnh đang `auto_edit` chạy: giải mã bị hủy, không còn tiến trình `edp-raw-cli`, không còn bản ghi `recipe_revision` hay tệp | test |
| 8 | Một ảnh chỉ một job `auto_edit` đang chờ hoặc chạy (409); ingest và auto_edit cộng lại không vượt `EDP_MAX_DECODE_JOBS` | test |
| 9 | Khởi động lại giữa chừng: job `auto_edit` `running` về `queued` và chạy xong | test |
| 10 | `serve` thoát mã 2 khi thiếu mô hình hoặc sai băm; `EDP_MODEL_DIR` được tôn trọng; tên cũ `EDP_MAX_INGEST_JOBS` không còn tác dụng | chạy thật và test |
| 11 | Chạy thật: máy chủ thật, 10 ảnh RAW: ingest rồi auto-edit với hai chủ đề, ghi thời gian và bộ nhớ đỉnh mỗi job; hồi quy d5a (24 bước) và d5b (22 bước) | script `tools/api/e2e_autoedit.py` và trình điều phối |
| 12 | `cargo test --workspace` đạt; wasm không đổi; cây `edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio`, `hyper`, `multer`, `tract`; giấy phép thư viện mới | lệnh |
| 13 | Tài liệu: `openapi.yaml`, `data-model.md`, `deployment.md`, `architecture.md`, `security-privacy.md`, `GD1d5c-results.md` | đọc lại |

Mốc kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`.

## 6. Rủi ro và giới hạn khai báo trước

1. **Không HTTPS** (như d5a, d5b).
2. **Mỗi auto-edit khoảng 20 giây** (giải mã lại khoảng 13 giây, mô hình mặt nạ khoảng 5 giây theo GĐ2d, đỉnh khoảng 1,4 GiB); máy này hay thiếu bộ nhớ ảo nên `RAW_DECODE_LIMIT` có thể lặp lại (đã thấy ở d5b); ảnh vẫn `ready`, người dùng chạy lại.
3. **Thumbnail chỉ tạo lại khi auto-edit**: lưu Recipe chỉnh tay (`PUT`) và `restore` chưa đổi thumbnail (thuộc d6 hoặc d5d).
4. **Mặt nạ lớp vùng không lưu**: tính lại từ RAW khi xuất (d5d); mặt nạ cọ (FR-019) chưa có.
5. **Các tham số chủ đề và ngưỡng** (mức đích da, `background_ev`, luật tông) là đề xuất đã duyệt ở GĐ2f, GĐ2g trên ít ảnh, chưa chấm chi tiết từng chủ đề.
6. **Kẹp giá trị âm thầm:** `PUT` kẹp rồi lưu; phản hồi liệt kê `clamped` nhưng bản đã lưu khác bản gửi lên.
7. **Không có `preview_url` của chủ đề**; chủ đề cá nhân và quản trị chủ đề chưa có.
8. **Job `auto_edit` ghi revision mới nhất ngay cả khi người dùng vừa lưu `manual` trong lúc job chạy** (bản `manual` còn trong lịch sử, `restore` được).
9. **Kiểm thử cần RAW thật, mô hình thật và `EDP_RAW_CLI`**; test mới của `edp-api` dài hơn (mỗi lần auto-edit khoảng 20 giây).
10. **`tract-onnx` làm cây phụ thuộc và thời gian build của `edp-api` tăng nhiều**, nguy cơ `rustc-LLVM ERROR: out of memory` ở bản release (đã thấy ở GĐ2d): chỉ build dev trong d5c.
11. Ảnh có người: kiểm thử chỉ đọc số, không mở ảnh (CLAUDE.md quy tắc 9).

## 7. Cách làm

Theo quy trình dự án: plan viết từ mã đã chạy thử ở thư mục thử `E:\tools\probe\gd1d5c` (bản sao dự án sau GĐ1d5b), subagent Haiku 5.5 chép và kiểm, controller xác minh bằng chạy lại và chạy thật; không commit, không `git init`. Test mới cần `EDP_RAW_SAMPLES`, `EDP_RAW_CLI` và `EDP_MODEL_DIR` (hoặc mặc định `models` của dự án trong test); thiếu thì HỎNG.
