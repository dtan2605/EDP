# GĐ1d5d — Xuất file, tải về, xuất cả lô, kiểm GPU

Ngày: 2026-11-15. Trạng thái: **chờ chủ dự án duyệt** (thiết kế đã duyệt trong phiên brainstorm 2026-11-15; tài liệu này là bản viết thành văn).

Lát thứ tư và cuối của (d5) lớp máy chủ (d5a nền, d5b ingest, d5c auto-edit: `docs/gd1/GD1d5a-results.md`, `GD1d5b-results.md`, `GD1d5c-results.md`). Sau d5d còn: chủ đề cá nhân và quản trị chủ đề, lát quản trị, HTTPS và giao diện (d6).

## 1. Mục tiêu và phạm vi

**Mục tiêu:** người dùng chọn một hoặc nhiều ảnh đã có Recipe, chọn định dạng, không gian màu, kích thước, chất lượng; hệ thống render **bản Recipe đã lưu** ở độ phân giải đủ trên GPU bằng tiến trình con, ghi tệp có hạn 7 ngày, và người dùng tải về một tệp (một ảnh một tệp) hoặc một ZIP (nhiều ảnh, hoặc có `.cube`).

**Trong phạm vi:**
- chế độ `render` mới của `edp-auto`: nhận Recipe có sẵn (không phân tích, không áp chủ đề), tính lại mặt nạ từ mô hình khi Recipe có lớp vùng, render theo tile, xuất **một** định dạng, tùy chọn `.cube` và ảnh nền `.base.tif`, tùy chọn thu nhỏ theo cạnh dài; chế độ `probe` kiểm GPU (FR-026, FR-027, FR-030, FR-031);
- tiến trình con có giới hạn thời gian, bộ nhớ, hủy được cho `edp-api` (hàm dùng chung ở `edp-raw`);
- bảng `export`, `export_item`; job `export` qua cùng hàng đợi, thêm giới hạn `EDP_MAX_GPU_JOBS`; bước đóng gói ZIP; tác vụ dọn tệp quá 7 ngày (FR-031, BR-005);
- API: `POST /v1/exports`, `GET /v1/exports`, `GET /v1/exports/{id}`, `GET /v1/exports/{id}/download`;
- kiểm GPU ở `/readyz` (chuyển từ d5c) và lỗi 503 `GPU_UNAVAILABLE` khi xuất;
- xóa ảnh xóa luôn mọi gói xuất chứa ảnh đó, kể cả job đang chạy (FR-032);
- cập nhật `openapi.yaml`, `data-model.md`, `deployment.md`, `architecture.md`, `security-privacy.md`, `export-spec.md`.

**Ngoài phạm vi:** Linear DNG (FR-028, d3), DNG gốc kèm XMP và chế độ xấp xỉ (FR-029, d4): yêu cầu bị từ chối `EXPORT_FORMAT_UNSUPPORTED`; auto-edit hàng loạt `/v1/batches` (FR-011, FR-013: lát riêng); xuất một revision cũ (luôn xuất revision mới nhất tại lúc yêu cầu); chủ đề cá nhân; giao diện hộp thoại xuất (d6); URL ký (xem mục 3); WebSocket; HTTPS.

## 2. Căn cứ (tài liệu đã duyệt)

| ID | Nội dung dùng |
|---|---|
| FR-026, FR-027 | xuất JPEG, PNG, WebP (sRGB, Display P3, AdobeRGB) và TIFF 16-bit (mọi đích) kèm ICC; lỗi rõ khi kích thước vượt giới hạn định dạng |
| FR-030, BR-003 | GPS chỉ ở TIFF (và chỉ khi hợp lệ), xóa ở JPEG, PNG, WebP: do `edp-export` bảo đảm (GĐ1d1) |
| FR-031, AC-FR-031-01, AC-FR-031-02, BR-005 | cả lô thành một tệp nén; tệp xuất xóa sau 7 ngày; quá hạn thì báo hết hạn và cho xuất lại |
| FR-032 | xóa ảnh xóa mọi dữ liệu dẫn xuất, gồm tệp xuất |
| FR-016 | Recipe có revision; xuất dùng revision đã lưu |
| DEC-022 | mỗi người chỉ thấy ảnh và tệp xuất của mình |
| NFR-010, NFR-011 | cô lập tiến trình xử lý tệp không tin cậy; không gửi gì ra ngoài máy |
| ADR-003, ADR-008, ADR-009, ADR-010 | engine Rust dùng chung; hàng đợi trong tiến trình; chọn GPU NVIDIA qua Vulkan; một job một ảnh |
| `docs/specs/export-spec.md` mục 2, 7, 8 | tên tệp `<tên gốc>_edp.<đuôi>` (trùng thì thêm số thứ tự), báo cáo xuất, mã lỗi `EXPORT_OOM`, `EXPORT_TOO_LARGE`, `EXPORT_INVALID_COLORSPACE` |
| GĐ1d1, GĐ1d1b, GĐ1d2, GĐ2e, GĐ2g | `edp-export`, `OutputSpace`, `.cube`, `edp-auto`, lớp vùng và mặt nạ |
| GĐ1d5c | Recipe có revision, `AppState.skin`, hàng đợi và sổ cờ hủy |

Tài liệu kỹ thuật là đề xuất của trợ lý (SRC-004), được cập nhật theo spec này; SRS không đổi, không cần CR.

## 3. Quyết định của chủ dự án trong phiên brainstorm (2026-11-15)

1. Phạm vi d5d: **xuất + tải + ZIP lô** (định dạng đã có: JPEG, PNG, WebP, TIFF 16-bit, `.cube`); auto-edit hàng loạt tách lát riêng.
2. **Render GPU bằng tiến trình con** (`edp-auto render`), không đặt wgpu trong `edp-api`.
3. **Tải bằng cookie phiên, không URL ký** (đổi so với `openapi.yaml`, `architecture.md` mục 4 và `security-privacy.md` T3 vốn ghi "URL ký"; bỏ `EDP_URL_SIGNING_KEY`).
4. Thiết kế được duyệt kèm bốn điểm: (a) ảnh chưa có Recipe (revision 0) bị từ chối `NO_RECIPE`; (b) thiếu GPU thì `/readyz` 503 và xuất 503 `GPU_UNAVAILABLE`, ingest và auto-edit vẫn chạy; (c) một job xuất chiếm một chỗ giải mã và một chỗ GPU (`EDP_MAX_GPU_JOBS` mặc định 1); (d) mặt nạ tính lại lúc xuất, độ lệch so với lúc auto-edit được đo và khai báo.

Hai điều trợ lý gộp lại khi viết spec (chủ dự án duyệt cùng bản này): chỉ một tài nguyên `POST /v1/exports` nhận 1 đến 100 ảnh (xuất một ảnh là lô một ảnh; bỏ `POST /v1/images/{id}/exports` và đường `export-batches` riêng); bỏ tham số chọn revision (luôn lấy revision mới nhất).

## 4. Thiết kế

### 4.1 `edp-auto render` và `edp-auto probe`

`edp-auto` hiện chỉ có đường theo chủ đề (`edp-auto <raw> --theme ...`). Thêm hai lệnh con, tách khỏi đường cũ để không đổi hành vi hiện có (356 test cũ và GĐ2e giữ nguyên):

```
edp-auto probe
edp-auto render <raw> --recipe <recipe.json> --out <thư mục> --format <một trong jpeg|png8|png16|tiff16|webp>
                [--space srgb|display-p3|adobergb|prophoto|rec2020] [--max-long-edge N]
                [--jpeg-quality N] [--webp-quality N] [--cube [--cube-size N]]
                [--models <thư mục>] [--raw-cli <đường dẫn>] [--highlight rebuild7] [--tile 2048]
                [--timeout-s N] [--max-memory-gb N] [--tmp <thư mục>]
```

- `probe`: khởi tạo `Renderer` với `AdapterSelector::nvidia_vulkan()`, in một dòng JSON `{"adapter":"<tên>","backend":"Vulkan"}`, thoát 0; lỗi thì in `{"error":"..."}` và thoát 2.
- `render`: giải mã `Rebuild(7)` trong tiến trình con (như `edp-auto` hiện nay); đọc `recipe.json` bằng `Recipe::from_json` (lỗi thì `EXPORT_RECIPE_INVALID`); **nếu `recipe.layers` không rỗng thì nạp mô hình và gọi `estimate_masks(image, recipe.base.exposure)`** (xem điểm khai báo 4) rồi `render_tiled_with_masks`; không thì `render_tiled_with`. Nếu có `--max-long-edge` nhỏ hơn cạnh dài của ảnh thì `resize_linear` trước và render với `RenderOpts.scale` đúng như bản xem trước (không phóng to). Xuất **một** định dạng bằng `edp_export::export` (ICC, EXIF và quy tắc GPS như GĐ1d1). Tên tệp **cố định**, không phụ thuộc tên ảnh (tránh ký tự lạ): `out.<đuôi>`, `out.cube`, `out.base.tif`, `report.json` (luôn ghi, cả khi lỗi).
- `report.json`: `status` (`ok` hoặc `failed`), `error` `{code, detail}`, `width`, `height` của đầu ra, `bytes`, `format`, `color_space`, `layers` (id các lớp), `masks_computed` (bool), `cube` (như GĐ1d2: `clipped_fraction`, nhóm đã bake và bị bỏ qua), `timings` (decode, mask, render, export), `peak_memory_bytes` của giải mã.
- Mã thoát: 0 đạt; 1 lỗi của ảnh (có `error` trong báo cáo); 2 lỗi môi trường (GPU, mô hình khi cần, `edp-raw-cli`); 64 tham số sai. Kiểm tổ hợp định dạng và không gian màu dùng lại `check_combo` hiện có (`EXPORT_INVALID_COLORSPACE`), thêm `EXPORT_TOO_LARGE` khi `export` trả mã đó và `EXPORT_OOM` khi render hết bộ nhớ GPU.
- Chỉ chạy được trên GPU NVIDIA qua Vulkan (ADR-009); không tự chọn GPU khác.

### 4.2 Giám sát tiến trình con (`edp-raw`)

`edp-raw::isolated` hiện có Job Object, thăm dò 10 ms, hủy và đo bộ nhớ đỉnh nhưng chỉ cho `edp-raw-cli decode`. Thêm hàm công khai **`run_supervised(cmd: Command, limits: &Limits, cancel: &AtomicBool) -> Result<Supervised, SupervisedError>`** (`Supervised { status, stderr, elapsed, peak_memory_bytes }`; lỗi: `Cancelled`, `Timeout`, `Io`), dùng lại `make_job` và `peak_memory`; **không sửa `decode_isolated_cancellable`** (giữ nguyên hành vi và test hiện có). `edp-api` dùng hàm này để chạy `edp-auto render` và `edp-auto probe`.

### 4.3 Cấu hình (`edp-api`)

| Biến | Mặc định | Ghi chú |
|---|---|---|
| `EDP_AUTO_CLI` | `edp-auto.exe` cạnh tệp chạy `edp-api` | `serve` thoát mã 2 nếu không thấy (như `EDP_RAW_CLI`) |
| `EDP_MAX_GPU_JOBS` | 1 | số job `export` chạy cùng lúc; mỗi job `export` còn chiếm một chỗ của `EDP_MAX_DECODE_JOBS` |
| `EDP_EXPORT_TTL_SECONDS` | 604800 (7 ngày, FR-031) | hạn tệp xuất |
| `EDP_EXPORT_TIMEOUT_SECONDS` | 900 | giới hạn thời gian một job xuất (đề xuất của trợ lý; đo ở bước thăm dò) |
| `EDP_EXPORT_MEM_LIMIT_BYTES` | 12884901888 (12 GiB) | giới hạn bộ nhớ cam kết của tiến trình xuất bằng Job Object (đề xuất; **nếu Job Object làm wgpu hoặc Vulkan hỏng thì đặt không giới hạn và ghi điểm lệch**) |

`EDP_URL_SIGNING_KEY` bị bỏ khỏi tài liệu (quyết định 3). `EDP_RAW_CLI`, `EDP_MODEL_DIR`, `EDP_DECODE_TIMEOUT_SECONDS` giữ nguyên.

### 4.4 Dữ liệu (migration `0004`)

```sql
CREATE TABLE export (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  status        TEXT NOT NULL CHECK (status IN ('running','packing','done','partial','failed','expired')),
  config_json   TEXT NOT NULL,      -- format, color_space, max_long_edge, quality, cube, cube_size (đã chuẩn hóa)
  file_name     TEXT,               -- tên tệp tải về (một tệp hoặc ZIP)
  size_bytes    INTEGER,
  expires_at    TEXT NOT NULL,
  created_at    TEXT NOT NULL,
  finished_at   TEXT
);
CREATE INDEX export_user ON export(user_id, created_at DESC);

CREATE TABLE export_item (
  export_id       TEXT NOT NULL REFERENCES export(id) ON DELETE CASCADE,
  image_id        TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  job_id          TEXT NOT NULL,
  recipe_revision INTEGER NOT NULL,
  status          TEXT NOT NULL CHECK (status IN ('queued','running','done','failed')),
  error_code      TEXT,
  error_detail    TEXT,
  files_json      TEXT,             -- [{name, size_bytes}] tên cuối cùng trong gói
  report_json     TEXT,
  PRIMARY KEY (export_id, image_id)
);
```

Ý nghĩa trạng thái `export`: `running` (còn mục chưa xong), `packing` (đang đóng gói), `done` (mọi mục `done`), `partial` (có mục `done` và có mục `failed`), `failed` (mọi mục `failed`, không có tệp), `expired` (đã xóa tệp, giữ dòng để báo hết hạn và cho xuất lại, AC-FR-031-02). Trạng thái `queued`/`running` của từng mục suy ra từ job; cột `status` của mục được cập nhật cùng giao dịch với job. Bảng `job` dùng nguyên (đã có `kind` `export`); `payload_json` của job: `{export_id}`.

**Bố cục tệp:** `data/users/<user>/exports/<export_id>/items/<image_id>/<tên cuối>` cho từng mục và `data/users/<user>/exports/<export_id>/package.zip` khi cần ZIP. Tên cuối là `<tên gốc>_edp.<đuôi>` (`.cube` và `.base.tif` dùng `<tên gốc>_edp.cube`, `<tên gốc>_edp.base.tif`); `<tên gốc>` lấy từ `image.filename` đã làm sạch (bỏ đuôi RAW); khi hai ảnh trong một gói trùng tên thì thêm `_2`, `_3` (export-spec mục 2). Thư mục tạm của tiến trình con: `data/tmp/<job_id>/` (bị `reset_tmp` dọn khi khởi động).

### 4.5 Job `export` và hàng đợi

- **Tạo:** một giao dịch ghi `export`, mọi `export_item` và job `export` của từng ảnh (đóng băng `recipe_revision` mới nhất tại lúc đó, và chép `recipe_json` vào `payload` của job: job không đọc lại cơ sở dữ liệu, nên sửa Recipe sau đó không làm đổi kết quả).
- **Lấy job:** `claim_job` nhận thêm `export` và điều kiện `kind <> 'export' OR (số job export đang running) < EDP_MAX_GPU_JOBS` ngay trong câu `UPDATE` nguyên tử đã có. Job không đạt điều kiện được bỏ qua chứ không chặn hàng đợi.
- **Sổ cờ hủy:** hiện khóa theo `image_id` (đủ vì mỗi ảnh một job đang chạy). Với d5d một ảnh có thể đồng thời có job `export` (có thể từ nhiều gói) và `auto_edit`, nên sổ đổi thành khóa theo `job_id` kèm `image_id`; xóa ảnh đặt cờ của mọi job thuộc ảnh đó.
- **Chạy (`export.rs`):** ghi `recipe.json` vào thư mục tạm; chạy `edp-auto render` qua `run_supervised` với giới hạn của mục 4.3; đọc `report.json`; thành công thì di chuyển `out.*` sang thư mục mục với tên cuối, đo kích thước, ghi `files_json` và `report_json`, mục `done`; lỗi thì mục `failed` kèm mã (bảng 4.8). Hủy (xóa ảnh) thì không ghi gì.
- **Đóng gói:** sau khi một mục xong, worker đó chạy `UPDATE export SET status = 'packing' WHERE id = ? AND status = 'running' AND NOT EXISTS (mục còn 'queued' hoặc 'running')`; chỉ worker có `rows_affected = 1` đóng gói (đúng một worker). Gói có đúng một tệp (một ảnh, không `.cube`) thì không tạo ZIP: `file_name` là tên tệp đó; còn lại thì tạo `package.zip` bằng crate `zip` (MIT; kiểm lại phiên bản và giấy phép lúc cài), ghi `file_name` = `edp-export-<YYYYMMDD>-<8 ký tự đầu của id>.zip`; trong ZIP có các tệp thành công và `export_report.json` (cấu hình, từng ảnh: trạng thái, mã lỗi, tệp, revision). Rồi đặt `done` hoặc `partial` hoặc `failed`, `finished_at`, `size_bytes`. ZIP ghi ra `tmp/` rồi đổi tên nguyên tử (như tải lên d5b).
- **Khởi động lại:** `requeue_running` (có sẵn) đưa job `running` về `queued`; thêm: gói `packing` về `running` rồi thử đóng gói lại. Thư mục tạm bị dọn.
- **Dọn hạn 7 ngày:** một tác vụ nền chạy khi khởi động rồi mỗi giờ, với gói `done`/`partial`/`failed` có `expires_at` đã qua: xóa thư mục `exports/<id>/`, đặt `expired`, xóa `export_item.files_json`. Dòng `export` giữ lại (nhỏ) để báo hết hạn.

### 4.6 API

Mọi đường cần phiên; thay đổi dữ liệu cần `X-EDP-Request: 1` (d5a); người khác thấy 404 (DEC-022).

| Đường | Hành vi |
|---|---|
| `POST /v1/exports` | Thân: `{image_ids: [1..100, không trùng], format, color_space?, max_long_edge?, quality?, cube?, cube_size?}`. `format` ∈ `jpeg`, `png8`, `png16`, `webp`, `tiff16`; `color_space` ∈ `srgb` (mặc định), `display_p3`, `adobe_rgb`, `prophoto`, `rec2020`; `max_long_edge` ≥ 64; `quality` 1 đến 100 chỉ cho `jpeg` (mặc định 92) và `webp` (mặc định 90); `cube_size` 2 đến 65 (mặc định 33). Kiểm **toàn bộ trước khi tạo gì** (tất cả hoặc không): ảnh không tồn tại hoặc của người khác → 404; thiếu GPU → 503 `GPU_UNAVAILABLE`; định dạng chưa hỗ trợ (`linear_dng`, `dng_xmp_cube`, `mode` ≠ `exact`) → 422 `EXPORT_FORMAT_UNSUPPORTED`; tổ hợp sai (PNG-8, JPEG, WebP với ProPhoto hoặc Rec.2020) → 422 `EXPORT_INVALID_COLORSPACE`; tham số khác sai → 422 `EXPORT_INVALID`; ảnh chưa `ready` → 409 `IMAGE_NOT_READY`, ảnh chưa có Recipe → 409 `NO_RECIPE`, cả hai kèm `items: [{image_id, code}]` liệt kê hết ảnh vướng. Thành công: 202 `{export_id, status, items: [{image_id, job_id}]}`. |
| `GET /v1/exports` | Danh sách gói của người gọi, mới nhất trước (`?limit`, mặc định 50): `{id, status, created_at, expires_at, image_count, ...}`. |
| `GET /v1/exports/{id}` | `{id, status, config, created_at, expires_at, file_name?, size_bytes?, progress: {done, failed, total}, items: [{image_id, filename, recipe_revision, status, error?, files?, report?}], download_url?}`; `download_url` chỉ khi `done` hoặc `partial`. Gói `expired` trả 200 với `status: "expired"`, `config` và danh sách `image_id` để giao diện xuất lại. |
| `GET /v1/exports/{id}/download` | Truyền tệp (một tệp hoặc `package.zip`) với `Content-Disposition: attachment` (tên đã làm sạch, `filename*` UTF-8), `Content-Length`, kiểu nội dung theo đuôi. Gói chưa xong → 409 `EXPORT_NOT_READY`; `failed` → 409 `EXPORT_FAILED`; `expired` hoặc quá `expires_at` → **410** `EXPORT_EXPIRED` (không tải, cho xuất lại). Không có URL ký, không có liên kết dùng chung: chỉ người sở hữu đang đăng nhập tải được. |
| `GET /v1/jobs/{id}` | có sẵn (d5c); job `export` có `result` `{export_id, image_id, elapsed_ms, decode_ms, render_ms, peak_memory_bytes, ...}`. |
| `GET /readyz` | thêm `gpu` (kết quả thăm dò đã lưu); thiếu GPU → 503 (xem 4.7). |

Xóa ảnh (`DELETE /v1/images/{id}`, d5b) thêm: với mọi gói `export` có mục thuộc ảnh đó (kể cả đang chạy): đặt cờ hủy cho **mọi job của gói**, xóa job của gói, xóa thư mục `exports/<id>/` và dòng `export` (khóa ngoại xóa dây chuyền các mục). Lý do: ZIP có thể chứa ảnh bị xóa (FR-032); hệ quả là xóa một ảnh làm mất cả gói chứa nó (khai báo, điểm 5).

### 4.7 Kiểm GPU

Khi `serve` khởi động (sau khi nạp mô hình, trước khi nghe cổng) chạy `edp-auto probe` qua `run_supervised` (timeout 30 giây); lưu kết quả trong `AppState` (`gpu: {ok, adapter, checked_at, detail}`); thăm dò lại mỗi 300 giây bằng tác vụ nền (GPU hồi phục thì tự khỏe lại). Thất bại **không** làm `serve` thoát: ingest và auto-edit vẫn chạy; `/readyz` trả 503 với `gpu: {ok:false, detail}` và `POST /v1/exports` trả 503 `GPU_UNAVAILABLE`. Job `export` đã nằm trong hàng đợi khi GPU hỏng sẽ lỗi `GPU_UNAVAILABLE` (tiến trình con thoát 2).

### 4.8 Bảng lỗi của mục xuất

| Nguồn | Mã trong mục (`error_code`) |
|---|---|
| `report.json` `error.code` | giữ nguyên: `EXPORT_TOO_LARGE`, `EXPORT_OOM`, `EXPORT_INVALID_COLORSPACE`, `EXPORT_RECIPE_INVALID`, `RAW_UNSUPPORTED`, `RAW_DECODE_LIMIT` |
| thoát mã 2 | `GPU_UNAVAILABLE` (GPU) hoặc `MODEL_UNAVAILABLE` (mô hình) theo `report.json` |
| quá thời gian hoặc bộ nhớ | `EXPORT_TIMEOUT` hoặc `EXPORT_OOM` |
| lỗi ghi tệp, hết chỗ | `STORAGE_FULL` hoặc `EXPORT_IO` |
| khác | `EXPORT_FAILED` |

Thông điệp ngắn, không chứa đường dẫn hay tên tệp RAW (như d5b).

## 5. Tiêu chí ra

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | `edp-auto render` từ Recipe `auto` lưu bằng `edp-auto` (cùng ảnh, cùng chủ đề) cho đầu ra **giống từng byte** với đầu ra của đường chủ đề cho JPEG và TIFF 16-bit, ít nhất 2 ảnh và 2 chủ đề, gồm ảnh có lớp vùng; nếu mặt nạ tính lại (EV `recipe.base.exposure`) khác thì đo và khai báo độ lệch (ΔE2000, số bậc 8-bit) thay vì tuyên bố giống | chạy thật trên GPU, so byte |
| 2 | Export từ Recipe `manual` (đã sửa tay) đúng bản đã lưu: kết quả đổi theo thay đổi và khớp bản render độc lập bằng `edp-engine` ở cùng tham số | test |
| 3 | Mọi định dạng và đích hợp lệ cho ra tệp đúng: JPEG, PNG-8, WebP (sRGB, Display P3, AdobeRGB), TIFF 16-bit và PNG-16 (5 đích); ICC đúng tên; không GPS ở JPEG, PNG, WebP; không số seri; tổ hợp sai bị từ chối `EXPORT_INVALID_COLORSPACE` trước khi tạo job | `tools/export/verify_*.py` dùng lại và test |
| 4 | `max_long_edge` thu nhỏ đúng (cạnh dài bằng giá trị, không phóng to), `quality` có tác dụng, `cube` cho `.cube` + `.base.tif` giống `edp-auto --cube` | test |
| 5 | Lô 10 ảnh JPEG → một ZIP có 10 ảnh đúng tên `<tên>_edp.jpg` (tên trùng thành `_2`) và `export_report.json` (AC-FR-031-01); một ảnh một tệp không có ZIP; có `.cube` thì ZIP | test + chạy thật |
| 6 | Lô có ảnh lỗi: ảnh còn lại xuất được, gói `partial`, `export_report.json` liệt kê lỗi; mọi ảnh lỗi thì `failed`, không có tệp tải; yêu cầu có ảnh chưa `ready` hoặc chưa có Recipe bị từ chối hết, không tạo job nào | test |
| 7 | Hết hạn: quá `expires_at` thì tải trả 410, tác vụ dọn xóa tệp và đặt `expired`, `GET` còn `config` để xuất lại (AC-FR-031-02); `EDP_EXPORT_TTL_SECONDS` ngắn dùng trong test | test |
| 8 | Cô lập: gói, mục, job, tệp tải của A là 404 với B; chưa đăng nhập 401; tải không cần và không nhận URL ký | test |
| 9 | Xóa ảnh có gói chứa nó (kể cả đang chạy): job bị hủy (không còn `edp-auto` hay `edp-raw-cli`), thư mục gói và dòng `export` biến mất, gói của ảnh khác không đổi | test |
| 10 | Giới hạn: số job `export` chạy cùng lúc không vượt `EDP_MAX_GPU_JOBS`, tổng giải mã không vượt `EDP_MAX_DECODE_JOBS`; job export không chặn ingest và auto_edit đang chờ | test |
| 11 | Khởi động lại giữa chừng: job `export` `running` và gói `packing` hoàn tất sau khởi động | test |
| 12 | GPU: `edp-auto probe` đạt; `serve` thiếu `EDP_AUTO_CLI` thoát mã 2; giả lập GPU hỏng (thăm dò thất bại) thì `/readyz` 503, `POST /v1/exports` 503 `GPU_UNAVAILABLE`, ingest và auto-edit chạy | test (thăm dò giả) + chạy thật |
| 13 | Chạy thật: máy chủ thật, 10 ảnh RAW (nhiều hãng): auto-edit rồi xuất lô JPEG sRGB, một lô TIFF 16-bit ProPhoto kèm `.cube`, một ảnh nguyên độ phân giải; ghi thời gian và bộ nhớ đỉnh mỗi job; hồi quy d5a (24 bước), d5b (22), d5c (22) | script `tools/api/e2e_export.py` trong trình điều phối |
| 14 | `cargo test --workspace` đạt; wasm không đổi (không thêm `edp-auto` hay `zip` vào cây `edp-wasm`); giấy phép `zip` và gói mới; `run_supervised` có test, `decode_isolated_cancellable` không đổi | lệnh |
| 15 | Tài liệu: `openapi.yaml`, `data-model.md`, `deployment.md`, `architecture.md`, `security-privacy.md`, `export-spec.md`, `GD1d5d-results.md` | đọc lại |

## 6. Rủi ro và giới hạn khai báo trước

1. **Không HTTPS** (d5a): tệp xuất đi trần nếu mở `EDP_BIND` ra mạng.
2. **Thời gian xuất:** mỗi job gồm giải mã lại (khoảng 13 giây), tính mặt nạ (khoảng 5 giây, CPU, nếu có lớp vùng), khởi động GPU và render nguyên độ phân giải (khoảng 19 giây tile 2048 trên 51 MP; GĐ2e) rồi nén: dự kiến 35 đến 60 giây mỗi ảnh; một GPU một job nên lô 10 ảnh khoảng 6 đến 10 phút. Giá trị là ước tính từ GĐ2e, đo thật ở tiêu chí 13.
3. **Mặt nạ tính lại** bằng `recipe.base.exposure` thay vì EV chuẩn hóa lúc auto-edit (khác nhau theo `exposure_offset` của chủ đề và theo chỉnh tay phơi sáng); lớp vùng lưu trong Recipe nhưng mặt nạ không lưu (quyết định d5c). Độ lệch được đo ở tiêu chí 1 và khai báo.
4. **Cấu hình đề xuất của trợ lý, chưa hiệu chuẩn:** hạn 100 ảnh một gói, timeout 900 giây, bộ nhớ 12 GiB, thăm dò GPU 300 giây, tên gói ZIP.
5. **Xóa một ảnh xóa cả gói chứa nó** (kể cả các ảnh khác trong gói): bảo đảm FR-032 đơn giản nhưng gây mất công xuất lại.
6. **Giới hạn bộ nhớ ảo của máy này** (d5b điểm lệch 8): xuất cũng giải mã 1,4 GiB và còn render GPU; một job xuất cộng một ingest hoặc auto-edit đồng thời có thể gặp `RAW_DECODE_LIMIT`; hạ `EDP_MAX_DECODE_JOBS` về 1.
7. **GPU và VRAM:** RTX 3050 4 GB, tile 2048 đã chạy 51 MP ở GĐ2e; ảnh lớn hơn hoặc đích 16-bit lớn có thể `EXPORT_OOM`; spec `export-spec.md` mục 8 hứa tự giảm tile, hiện `edp-auto` chưa tự giảm: **không làm ở d5d**, báo `EXPORT_OOM`.
8. **Job Object và wgpu:** chưa biết giới hạn bộ nhớ cam kết có làm Vulkan hỏng; thử ở bước thăm dò, không thì bỏ giới hạn (xem 4.3).
9. **Không kiểm tải**, không pentest, tệp xuất lớn (TIFF 16-bit 51 MP không nén khoảng 300 MB; ZIP nhiều ảnh có thể trên 4 GiB cần ZIP64: kiểm ở thăm dò).
10. Linear DNG và DNG XMP chưa có (từ chối 422); không có chế độ xấp xỉ; không chọn revision cũ.
11. Test mới cần RAW thật, mô hình thật, `EDP_RAW_CLI`, `EDP_AUTO_CLI` (bản release của `edp-auto`) và GPU NVIDIA; thiếu thì HỎNG; thời gian chạy dự kiến vài phút.
12. Build `edp-auto` là bản release (wgpu); `edp-api` vẫn chỉ dev profile (tract).

## 7. Cách làm

Như d5b, d5c: controller viết và kiểm chứng mã ở thư mục thử `E:\tools\probe\gd1d5d` (bản sao dự án, `target` tách riêng), gồm các phép thăm dò (Job Object với wgpu, ZIP64, đo thời gian và so byte với đường chủ đề); rồi viết plan từ mã đã kiểm chứng; subagent Haiku 5.5 chép đúng tệp, kiểm giống từng byte và chạy lệnh; controller kiểm lại độc lập; đóng bằng tài liệu, CLAUDE.md và memory. Cổng duyệt: spec (tài liệu này) → plan → kết quả.

## 9. Điều chỉnh sau thăm dò (controller, 2026-11-15, trước khi viết plan; chủ dự án duyệt cùng plan)

Mã đã viết và chạy ở `E:\tools\probe\gd1d5d`. Phát hiện làm đổi spec (các mục trên giữ nguyên làm lịch sử quyết định; mục này thắng khi mâu thuẫn):

1. **`mask_ev` (đổi mục 4.1, 4.4, 6 điểm 3, tiêu chí 1).** Đo thật: tính lại mặt nạ bằng `recipe.base.exposure` làm **22,4% và 22,6% điểm ảnh khác** đầu ra của `edp-auto` (hai ảnh, `neutral-muse`; lệch tối đa 8,22 và 3,49 bậc 8-bit; trung bình 4,9/65535) vì `base.exposure` = EV chuẩn hóa + `exposure_offset` của chủ đề (0,2 ở `neutral-muse`). Cách sửa: `edp-auto render` nhận **`--mask-ev <X>`** (EV chuẩn hóa dùng cho mô hình mặt nạ; mặc định vẫn `base.exposure`); migration `0004` thêm cột **`recipe_revision.mask_ev REAL`**: job `auto_edit` ghi `analysis.exposure_ev` (bind từ Rust để giữ đúng từng bit của f64), revision `manual` kế thừa từ revision mới nhất, `restore` lấy của revision được khôi phục (không có thì kế thừa); `payload` của job `export` mang `mask_ev` và `export.rs` truyền `--mask-ev`. Kết quả đo: **JPEG, TIFF 16-bit, `.cube` và ảnh nền giống từng byte** với đầu ra của `edp-auto` (đường chủ đề) khi dùng `--mask-ev`; test API `real_export_equals_edp_auto_...` đạt. Giới hạn còn lại: Recipe chỉnh tay không đổi `mask_ev` (mặt nạ vẫn từ EV chuẩn hóa của lần auto-edit gần nhất), Recipe chưa từng qua auto-edit (chỉ `manual` từ revision 0) dùng `base.exposure`.
2. **`run_supervised` kill cả cây tiến trình (mục 4.2).** Thử thật cho thấy `child.kill()` chỉ giết tiến trình cha, tiến trình cháu (ở đây `ping`, trong dùng thật là `edp-raw-cli` do `edp-auto render` sinh) vẫn chạy và giữ ống đọc 29 giây: thêm **`TerminateJobObject`** trước khi chờ; 5 test `run_supervised` đạt, hủy mất dưới 1 giây.
3. **Giới hạn bộ nhớ Job Object với wgpu (mục 6 điểm 8): chạy được.** `EDP_EXPORT_MEM_LIMIT_BYTES` = 12 GiB không làm Vulkan hỏng; bộ nhớ đỉnh của tiến trình xuất đo được **2824 MiB** lớn nhất (14 job). Ánh xạ lỗi: không có `report.json` và mã thoát `0xC0000409` hoặc `0xC0000017` (Rust bỏ khi cấp phát thất bại, hết bộ nhớ) → `EXPORT_OOM`; không có báo cáo và mã khác → `EXPORT_FAILED` (bản đầu của spec gán `EXPORT_OOM` cho mọi trường hợp không báo cáo: sai, đã bỏ).
4. **Thứ tự kiểm khi `serve` khởi động (mục 4.3).** Kiểm `EDP_AUTO_CLI` đứng **sau** nạp mô hình (để test d5c "thiếu mô hình thoát mã 2" giữ nguyên) và trước khi mở cơ sở dữ liệu.
5. **Phụ thuộc mới của `edp-api`:** `zip` =9.5.1 (MIT, `default-features = false`, chỉ nén kiểu `Stored`, `large_file` khi tệp từ 4 GiB) và `tokio-stream` =0.1.19 (đã có trong `Cargo.lock`; `ReceiverStream` để truyền tệp tải từng khúc 256 KiB). ZIP64 cho tệp từ 4 GiB **chưa được thử** (không có tệp lớn thế): vẫn là giới hạn khai báo.
6. **Thứ tự danh sách `GET /v1/exports`:** `created_at DESC, rowid DESC` (hai gói tạo cùng giây vẫn đúng thứ tự); số thứ tự trùng tên `_2`, `_3` so không phân biệt hoa thường.
7. **Hiệu năng đo thật** (máy chủ thật, 10 ảnh RAW Canon, Nikon, Sony, `EDP_MAX_DECODE_JOBS` 2, `EDP_MAX_GPU_JOBS` 1): một ảnh JPEG nguyên độ phân giải **17 giây**; lô 10 ảnh JPEG **254 giây** (ZIP 68,2 MiB); lô 2 ảnh TIFF 16-bit ProPhoto kèm `.cube` **45 giây**; mỗi job xuất 10,4 đến 40,4 giây (trung vị 22,8), giải mã 1,9 đến 18,7 giây, render 0,5 đến 15,8 giây. Gần với ước tính ở mục 6 điểm 2 (một ảnh 35 đến 60 giây là ước tính cao; thực tế 17 đến 40 giây).

## 10. Thay đổi so với mục 4.6 đã duyệt (ghi để plan khớp mã)

- Tất cả các đường trong mục 4.6 giữ nguyên; thêm mã `EXPORT_NOT_READY` (409, tải khi gói chưa xong), `EXPORT_FAILED` (409, tải khi mọi ảnh lỗi), `EXPORT_EXPIRED` (410); mã lỗi của mục thêm `EXPORT_MASK`, `EXPORT_RENDER`, `EXPORT_CUBE`, `EXPORT_RECIPE_INVALID`.
- Tệp "một ảnh một tệp" tải thẳng (`Content-Type` theo đuôi); mọi trường hợp khác là `package.zip` có `export_report.json`.
- `readyz` trả thêm `gpu: {ok, adapter, detail}` ở cả 200 và 503.
