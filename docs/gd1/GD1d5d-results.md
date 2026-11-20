# GĐ1d5d — Kết quả: xuất file, tải về, xuất cả lô và kiểm GPU

Ngày: 2026-11-15. Spec: docs/superpowers/specs/2026-11-15-edp-gd1d5d-export-design.md (đã duyệt 2026-11-15; mục 9 và 10 là điều chỉnh sau thăm dò). Plan: docs/superpowers/plans/2026-11-15-edp-gd1d5d-export.md (đã duyệt 2026-11-15).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop 4 GB. Rust 1.99.1 `x86_64-pc-windows-gnu`. Lệnh chạy ngày 2026-11-15 với `CARGO_INCREMENTAL=0`, `-j 1` cho `edp-api` và `-j 2` cho cả workspace, `-- --test-threads=1`; `edp-api` chỉ dev profile (tract), `edp-auto` và `edp-raw-cli` bản release. Mã được controller viết và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5d`, rồi subagent chép vào dự án (25 tệp mã và test và 2 tệp công cụ giống từng byte, controller kiểm lại bằng SHA-256). Ảnh dùng là RAW của chủ dự án; chỉ đọc số, kích thước và tiêu đề tệp, không ghi tên tệp RAW.

Thư viện mới của `edp-api`: `zip` 9.5.1 (MIT, `default-features = false`, chỉ nén kiểu `Stored`) và `tokio-stream` 0.1.19 (MIT; `ReceiverStream` để truyền tệp tải từng khúc 256 KiB).

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Xuất từ Recipe `auto` lưu giống từng byte với `edp-auto` (có lớp vùng) | PASS | `edp-auto render` với `--mask-ev` = EV chuẩn hóa: JPEG, TIFF 16-bit, `.cube`, ảnh nền giống từng byte (4/4 cặp băm ở Task 1 và ở bản thử, 2 ảnh); test `real_export_equals_edp_auto_for_the_saved_auto_recipe_and_follows_manual_edits` so qua API; không dùng `--mask-ev` thì khoảng 22% điểm ảnh khác (đo ở bản thử), nên cột `mask_ev` là cần thiết (điểm lệch 4) |
| 2 | Xuất từ Recipe `manual` đúng bản đã lưu | PASS | cùng test thật: chỉnh `tone.contrast` rồi xuất: `recipe_revision` của mục bằng revision vừa lưu, JPEG hợp lệ và nhỏ hơn bản nguyên khi thu nhỏ; `report.masks_computed` đúng |
| 3 | Định dạng, không gian màu, ICC, không GPS; tổ hợp sai bị từ chối | PASS | `requests_are_validated_and_gated` (16 ca sai: `EXPORT_INVALID`, `EXPORT_INVALID_COLORSPACE`, `EXPORT_FORMAT_UNSUPPORTED`); chạy thật `e2e_export.py`: JPEG sRGB đúng kích thước, ICC sRGB, không GPS và số seri; TIFF 16-bit ProPhoto `uint16` có ICC ProPhoto; WebP Display P3 không GPS (kiểm bằng Pillow và tifffile, độc lập với mã Rust) |
| 4 | `max_long_edge`, `quality`, `.cube` + ảnh nền | PASS | chạy thật: WebP cạnh dài 1200; `.cube` 33³ và ảnh nền `uint16`; `edp-auto render --max-long-edge 1600` ra đúng 1600; `.cube` và ảnh nền giống từng byte `edp-auto --cube` |
| 5 | Lô 10 ảnh JPEG → ZIP đúng tên; một ảnh không ZIP; có `.cube` thì ZIP | PASS | chạy thật: lô 10 ảnh JPEG cho ZIP 68,2 MiB có 10 JPEG hợp lệ và `export_report.json`, tên không trùng (AC-FR-031-01); một ảnh tải thẳng tệp `_edp.jpg`; `single_batch_zip_names_download_and_isolation` (tên trùng `_2`, ký tự cấm thành `_`, Unicode giữ nguyên, `filename*` UTF-8) |
| 6 | Lô có ảnh lỗi, mọi ảnh lỗi, từ chối cả yêu cầu, hết giờ | PASS | `partial_and_failed_exports_report_each_image_without_leaking_paths` (`partial`, `failed`, `EXPORT_RENDER`, `EXPORT_OOM`, đường dẫn bí mật của tiến trình con không lộ), `a_slow_render_times_out_with_a_code` (`EXPORT_TIMEOUT` sau 2 giây thay vì 60), `requests_are_validated_and_gated` (409 `IMAGE_NOT_READY` và `NO_RECIPE` kèm danh sách ảnh, không tạo gói nào) |
| 7 | Hết hạn: 410, dọn tệp, `expired`, cho xuất lại | PASS | `expired_exports_cannot_be_downloaded_and_the_sweep_removes_the_files` (TTL 3 giây: 410 khi quá hạn chưa dọn; dọn xóa thư mục; `GET` còn `config` và danh sách ảnh; dọn một lần; xuất lại được) |
| 8 | Cô lập; không URL ký | PASS | test và chạy thật: người khác 404 ở gói, tải về, xuất ảnh của người này; chưa đăng nhập 401; không có URL ký |
| 9 | Xóa ảnh có gói (kể cả đang chạy) | PASS | `deleting_an_image_removes_exports_containing_it_even_while_running`: gói chứa ảnh bị xóa mất cả gói, gói khác không đổi; gói đang chạy (job chờ 60 giây) bị hủy trong thời gian ngắn, không còn job `running`, `tmp/` rỗng; chạy thật: xóa mọi ảnh thì mọi gói 404 và không còn tệp nào |
| 10 | `EDP_MAX_GPU_JOBS` và `EDP_MAX_DECODE_JOBS`; export không chặn job khác | PASS | `at_most_max_gpu_jobs_export_at_the_same_time` (3 worker, 3 job export: đỉnh đúng 1 job `running`), `export_jobs_respect_the_gpu_cap_and_do_not_block_other_jobs` (ở mức SQL: export thứ hai bị bỏ qua khi hết chỗ GPU, job ingest đi trước; payload đóng băng `revision`, `mask_ev`, `recipe_json`) |
| 11 | Khởi động lại giữa chừng | PASS | `running_export_jobs_and_unpacked_exports_finish_after_a_restart` (job `running` về `queued`, `attempt` 2, gói hoàn tất), `an_export_whose_items_are_all_done_is_packed_after_a_restart` (gói đủ mục chưa đóng gói thì `recover` đóng gói) |
| 12 | GPU: `probe`, `serve` thiếu `EDP_AUTO_CLI` thoát 2, `/readyz` 503 khi thiếu GPU | PASS | `edp-auto probe` (mã 0, `NVIDIA GeForce RTX 3050 Laptop GPU`, Vulkan); `serve_exits_2_without_edp_auto_and_config_defaults`; `requests_are_validated_and_gated` (thiếu GPU: xuất 503 `GPU_UNAVAILABLE`, `/readyz` 503 có `gpu` trong `failed`, `/v1/images` vẫn 200; hồi phục thì 200); `the_gpu_probe_reports_...`; `real_gpu_probe_finds_the_nvidia_adapter`; chạy thật `readyz` 200 với `gpu.adapter` NVIDIA |
| 13 | Chạy thật: máy chủ thật, 10 ảnh RAW; hồi quy d5a, d5b, d5c | PASS | `tools/api/run_e2e_ingest.ps1` (cổng 18082, mặc định 2 job decode và 1 job GPU): ingest **22/22**, auth **24/24**, autoedit **22/22**, **export 23/23**, `RC 0`, 0 lần thử lại; log máy chủ 1395 dòng: 0 giá trị bí mật, 0 đuôi RAW; không còn tiến trình `edp-raw-cli` |
| 14 | `cargo test --workspace`; wasm không đổi; cây `edp-wasm`; giấy phép; `run_supervised` | PASS | **427** test, 58 binary đều `ok`, 0 FAILED, 0 ignored, 0 cảnh báo của crate dự án (controller đếm lại từ log); `edp_wasm.wasm` **1827930** byte (không đổi); `cargo tree -p edp-wasm`: 0 dòng khớp `edp-api`, `edp-auto`, `sqlx`, `axum`, `tokio`, `hyper`, `multer`, `tract`, `zip`; giấy phép: 362 gói bên thứ ba và 7 crate nội bộ (`UNLICENSED`) trong cây thường và build của `edp-api` (GĐ1d5c ghi "363 gói" gồm cả 7 crate nội bộ: nay 369 tổng, thêm 6 gói do `zip` và `tokio-stream`), **0 gói bên thứ ba ngoài nhóm thoáng**; `zip` 9.5.1 và `tokio-stream` 0.1.19 đều MIT; `edp-raw --test supervised` 5 passed, `--test cancel` 3 passed (hành vi `decode_isolated_cancellable` không đổi) |
| 15 | Tài liệu | PASS | `openapi.yaml` (`/v1/exports`, `/v1/exports/{id}`, `.../download`, `ExportRequest`, `Export`, `readyz`, mã lỗi), `data-model.md` (`mask_ev`, `export`, `export_item`, bố cục `exports/`), `deployment.md` (`EDP_AUTO_CLI`, `EDP_MAX_GPU_JOBS`, `EDP_EXPORT_TTL_SECONDS`, `EDP_EXPORT_TIMEOUT_SECONDS`, `EDP_EXPORT_MEM_LIMIT_BYTES`; bỏ `EDP_URL_SIGNING_KEY`), `architecture.md`, `security-privacy.md` (T3), `export-spec.md` mục 10, tài liệu này |

Dòng tổng: tiêu chí 1 đến 15 PASS. **GĐ1d5d đóng ngày 2026-11-15.**

## Kết quả đo

- Test mới: `edp-raw` supervised 5; `edp-api` lib thêm 2 (7), `export` 14 (12 giả lập và 2 thật). Tổng workspace **427** = 406 (GĐ1d5c) + 2 + 14 + 5; `edp-auto` 24 và `edp-api` api 21, ingest 12, autoedit 9 không đổi.
- Chạy thật (máy chủ thật trong dự án, cấu hình mặc định, 10 ảnh RAW Canon, Nikon, Sony; bộ nhớ ảo trống ≥ 6 GB): auto-edit cả 10 ảnh xong sau 164 giây; xuất một ảnh JPEG nguyên độ phân giải **18 giây**; lô 10 ảnh JPEG **270 giây** (ZIP 68,2 MiB); lô 2 ảnh TIFF 16-bit ProPhoto kèm `.cube` **50 giây**; 14 job xuất: tổng **11397 đến 42854 ms (trung vị 25140)**, giải mã 2135 đến 19304 ms, render 504 đến 17159 ms; **bộ nhớ đỉnh lớn nhất của tiến trình `edp-auto` 2823 MiB** (Vulkan chạy được dưới giới hạn Job Object 12 GiB). Lần chạy ở bản thử (controller): 17, 254 và 45 giây, trung vị 22768 ms, đỉnh 2824 MiB.
- Mặt nạ khi xuất: dùng `base.exposure` làm khoảng **22,4% và 22,6%** điểm ảnh khác `edp-auto` (hai ảnh, lệch tối đa 8,22 và 3,49 bậc 8-bit); dùng `mask_ev` thì giống từng byte.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS | chủ dự án chốt (d5a) | chỉ chạy trong máy đến khi có HTTPS ở d6 |
| 2 | Tải bằng cookie phiên, không URL ký; bỏ `EDP_URL_SIGNING_KEY`; `openapi.yaml`, `architecture.md`, `security-privacy.md` T3 đã đổi | quyết định 3 của chủ dự án | chỉ chủ gói đang đăng nhập tải được |
| 3 | Xóa một ảnh xóa cả gói chứa nó (kể cả các ảnh khác trong gói) | FR-032: ZIP có thể chứa ảnh đó | mất công xuất lại |
| 4 | Mặt nạ tính lại bằng `mask_ev` (EV chuẩn hóa của lần auto-edit gần nhất, lưu theo revision); Recipe `manual` không đổi `mask_ev`; Recipe chưa từng qua auto-edit dùng `base.exposure`; `restore` lấy `mask_ev` của revision được khôi phục | spec mục 9 điểm 1 | giống từng byte `edp-auto` cho Recipe `auto`; chưa đo cho Recipe chỉnh tay có đổi phơi sáng |
| 5 | Một job xuất chiếm một chỗ giải mã và một chỗ GPU; tham số đề xuất của trợ lý chưa hiệu chuẩn: tối đa 100 ảnh một gói, timeout 900 giây, bộ nhớ 12 GiB, thăm dò GPU mỗi 300 giây, tên ZIP `edp-export-<ngày>-<8 ký tự id>.zip` | spec mục 4.3, 6 | |
| 6 | Máy thiếu bộ nhớ ảo thì giải mã (cả khi xuất) có thể `RAW_DECODE_LIMIT`; khi bộ nhớ ảo cạn còn thấy lỗi SQLite `out of memory` ở test; xuất thêm khoảng 2,8 GiB đỉnh | điểm lệch 8 của d5b; đã thấy ở bản thử khi bộ nhớ trống dưới 4 GB | hạ `EDP_MAX_DECODE_JOBS` về 1; ở ≥ 5 GB trống 0 lỗi |
| 7 | VRAM 4 GB: ảnh rất lớn có thể `EXPORT_OOM`; `edp-auto` chưa tự giảm tile | spec mục 6 điểm 7 | báo lỗi, người dùng giảm kích thước |
| 8 | ZIP64 (tệp từ 4 GiB) chưa được thử; chỉ nén kiểu `Stored` | spec mục 9 điểm 5 | |
| 9 | Linear DNG, DNG kèm XMP, chế độ xấp xỉ (d3, d4) từ chối `EXPORT_FORMAT_UNSUPPORTED`; không chọn revision cũ; không có auto-edit hàng loạt (`/v1/batches`) | phạm vi | |
| 10 | Không kiểm tải, không pentest, không thử từ máy khác | | |
| 11 | Thiếu GPU: `/readyz` 503 và xuất 503 `GPU_UNAVAILABLE`, ingest và auto-edit vẫn chạy (GPU hỏng thật chưa thử, chỉ giả lập bằng thăm dò giả và `set_gpu`) | quyết định 4(b) của chủ dự án | |
| 12 | Test mới cần RAW thật, mô hình thật, `EDP_RAW_CLI`, `EDP_AUTO_CLI` (bản release) và GPU NVIDIA (nhóm `real_`); thiếu thì HỎNG; test `export` mất khoảng 80 giây | spec mục 6 điểm 11 | |
| 13 | `serve` thoát mã 2 nếu không thấy `EDP_AUTO_CLI` (kiểm sau khi nạp mô hình) | spec mục 9 điểm 4 | |
| 14 | `edp-api` vẫn chỉ dev profile (tract); bản release chỉ `edp-auto` và `edp-raw-cli` | | |
| 15 | Thumbnail vẫn chỉ đổi khi auto-edit (xuất không đổi thumbnail) | phạm vi | thuộc d6 |
| 16 | Dòng `[1/1] <tên>: ok` do `edp-auto` in trong log test thật có tên tệp RAW: chỉ nằm trong log cục bộ ở `target\review\g1d5d`, không vào tài liệu | | |

## Phát hiện

- **`child.kill()` không giết tiến trình cháu:** thử thật `run_supervised` thấy hủy hoặc hết giờ mất 29 giây vì tiến trình cháu giữ ống đọc; sửa bằng `TerminateJobObject` (Job Object chứa cả cây).
- **Không có báo cáo không có nghĩa là hết bộ nhớ:** bản đầu gán `EXPORT_OOM` cho mọi trường hợp tiến trình con chết không có `report.json`; nay chỉ gán khi mã thoát là `0xC0000409` hoặc `0xC0000017`, còn lại `EXPORT_FAILED`.
- **Mặt nạ phụ thuộc EV đưa vào mô hình:** `base.exposure` khác EV chuẩn hóa theo `exposure_offset` của chủ đề (0,2 ở `neutral-muse`), đủ để đổi 22% điểm ảnh; cần lưu EV chuẩn hóa theo revision (bit-exact, bind từ Rust vì SQLite đọc văn bản có thể lệch 1 ulp).
- **Thứ tự hàng đợi và danh sách phải ổn định ở độ phân giải giây:** thứ tự lấy job và `GET /v1/exports` có thể lẫn khi hai bản ghi cùng giây; danh sách nay sắp `created_at DESC, rowid DESC`. Các bản đầu của test giả lập chập chờn vì hàm nạp ảnh dùng `claim_job` lấy nhầm job của ảnh khác; đã sửa, 3 lần chạy liên tiếp 12/12.
- **Mô tả ICC v4 là UTF-16:** kiểm "ICC sRGB" bằng chuỗi ASCII sai; phải bỏ byte 0 rồi so không phân biệt hoa thường (hai FAIL đầu của trình điều phối là lỗi của script, không phải của mã xuất).
- **PowerShell 5.1 đọc số JSON nguyên thành `Decimal`:** `.ToString('R', ...)` lỗi; ép `[double]` (đã sửa trong plan).
- Subagent không tự nạp PATH MSYS2 khi chạy `edp-auto.exe` trực tiếp: thoát `-1073741515` (DLL LibRaw không thấy) cho đến khi nạp `. E:\tools\edp-env.ps1`.

## Việc còn mở sau GĐ1d5d

Chủ đề cá nhân và quản trị chủ đề (UC-008, UC-012, FR-023 đến FR-025); lát quản trị (UC-013, FR-033, FR-034, FR-037); auto-edit hàng loạt (`/v1/batches`, FR-011, FR-013); Linear DNG (d3, FR-028) và DNG kèm XMP (d4, FR-029, cần spike); HTTPS và giao diện (d6: hộp thoại xuất, tiến độ, thumbnail theo Recipe); ZIP64; thử GPU hỏng thật; đo Recipe chỉnh tay có đổi phơi sáng; kiểm tải và tệp trên 100 MB; thử từ máy khác; hiệu chuẩn các tham số đề xuất; dọn các thư mục thử ở `E:\tools\probe` (khoảng 72 GB) sau khi rà tham chiếu trong CLAUDE.md.
