# GĐ1d5b — Kết quả: tải RAW lên và job nhập ảnh (ingest)

Ngày: 2026-11-15. Spec: docs/superpowers/specs/2026-11-15-edp-gd1d5b-ingest-design.md (đã duyệt 2026-11-15). Plan: docs/superpowers/plans/2026-11-15-edp-gd1d5b-ingest.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`. Lệnh chạy ngày 2026-11-15 với `CARGO_INCREMENTAL=0`, `-j 1` cho `edp-api` và `-j 2` cho cả workspace, `-- --test-threads=1`. Mã được controller viết và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5b`, rồi subagent chép vào dự án (18 tệp mã giống từng byte, controller kiểm lại bằng SHA-256; 3 tệp công cụ ở `tools/api`). Ảnh dùng là RAW của chủ dự án (5 ảnh gốc và `x01` đến `x05`); chỉ đọc số, kích thước và tiêu đề tệp, không ghi tên tệp RAW.

Thư viện mới: `multer` 3.1.0 (qua tính năng `multipart` của `axum`, giấy phép MIT); các thư viện còn lại như d5a, thêm tính năng `fs` và `io-util` của `tokio`, phụ thuộc đường dẫn `edp-core`, `edp-raw`, `edp-export`, `edp-analyze`, `edp-engine` (chỉ hàm CPU `reference::render_with`) và `half`.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Tải nhiều RAW thật (nhiều hãng): ảnh `ready`, proxy và thumbnail đúng; tệp không phải RAW hoặc quá lớn bị từ chối riêng, các tệp khác vẫn nhận | PASS | `cargo test -p edp-api --test ingest`: `real_raws_become_ready_with_proxy_and_thumbnail` (hai mẫu, kể cả tên tệp Unicode giữ nguyên ở `filename`), `bad_files_are_rejected_individually_and_good_ones_still_go_through` (5 tệp: không phải RAW, quá lớn, cụt, tốt, rỗng; `UPLOAD_NOT_RAW`, `UPLOAD_TOO_LARGE`, `RAW_UNSUPPORTED`, ảnh tốt `ready`, `tmp/` rỗng); chạy thật 10 ảnh của 3 hãng (Canon, Nikon, Sony), cả 10 `ready` |
| 2 | Proxy đúng định dạng và khớp giải mã độc lập rồi thu nhỏ | PASS | `proxy_matches_an_independent_decode_and_resize`: sai số tương đối tối đa **4,878e-4** (đúng độ chính xác f16, 2⁻¹¹; 1800 × 1202 px); `crates/edp-api/src/proxy.rs` có 2 test (khứ hồi, kẹp 70000 thành 65504, NaN thành 0, tiêu đề sai bị từ chối) |
| 3 | Thumbnail WebP hợp lệ, cạnh dài 320 px, không GPS và EXIF cá nhân | PASS | test kiểm `RIFF`/`WEBP`; `tools/api/e2e_ingest.py` kiểm bằng Pillow cho mọi ảnh `ready`: định dạng WebP, cạnh dài 320, đúng hướng (ngang hoặc dọc), không có thẻ GPS (34853), hãng (271), model (272), số seri thân máy (42033), thời gian (306, 36867, 36868); EXIF tối thiểu của bộ mã hóa (ColorSpace) có mặt (điểm lệch 12) |
| 4 | RAW hỏng: `failed` với `RAW_UNSUPPORTED`; thử lại; thử lại ảnh không lỗi bị 409 | PASS | `bad_files_...`: tệp cụt qua lọc đầu tệp, hỏng ở giải mã, `RAW_UNSUPPORTED`, thông điệp không chứa đường dẫn; thử lại về `queued` rồi lại `failed`; thử lại ảnh `ready` trả 409 `RETRY_NOT_ALLOWED`; proxy của ảnh lỗi trả 409 `IMAGE_NOT_READY`; chạy thật có cùng các bước |
| 5 | Hạn mức: người dùng thường bị chặn, quản trị không, quota riêng, đồng thời, xóa trả dung lượng | PASS | `quota_is_enforced_for_users_but_not_admins_and_delete_returns_space`, `per_user_quota_overrides_the_default_and_only_admins_can_set_it` (người thường 403 ở `PUT .../quota`; quota riêng 1000 byte chặn dù mặc định 5 GiB; `null` về mặc định; âm: `QUOTA_INVALID`; người không có: 404), `concurrent_uploads_cannot_both_pass_the_quota` (đúng một tệp được nhận) |
| 6 | Cô lập: ảnh, proxy, thumbnail, job của A là 404 với B | PASS | `other_users_see_404_everywhere` (xem, proxy, thumbnail, job, xóa, thử lại, danh sách rỗng; người chưa đăng nhập 401); chạy thật: 404 với ảnh của người khác |
| 7 | Xóa sạch ở mọi trạng thái, kể cả đang xử lý (giải mã bị hủy) | PASS | `delete_removes_everything_in_every_state_including_processing`: ảnh `ready`, đang `processing` (hủy dưới 10 giây, không còn tiến trình `edp-raw-cli`, không còn tệp trong thư mục người dùng và `tmp/`), `queued` (job biến mất); nhật ký có `upload` và `delete`; `edp-raw`: 3 test hủy (`cancel_flag_kills_the_child_and_returns_cancelled` dưới 3 giây) |
| 8 | Khởi động lại giữa chừng: job `running` về `queued`, chạy xong, `tmp/` được dọn | PASS | `running_jobs_are_requeued_after_a_restart_and_finish` (`attempt` tăng lên 2, thư mục tạm dang dở bị dọn) |
| 9 | Không vượt `EDP_MAX_INGEST_JOBS`; job lỗi không dừng job khác | PASS | `at_most_max_ingest_jobs_run_at_once` (4 ảnh, đỉnh đúng 2 job `running`); `bad_files_...` (tệp cụt `failed` trong khi tệp tốt `ready`) |
| 10 | `edp-raw` có `decode_isolated_cancellable`; test hiện có vẫn đạt | PASS | `edp-raw --test cancel`: 3 passed; `cargo test --workspace`: 0 FAILED (gồm mọi test `edp-raw` và `edp-auto` cũ) |
| 11 | Chạy thật: máy chủ thật, 10 ảnh RAW nhiều model, proxy và thumbnail, thử lại, xóa; hồi quy luồng xác thực d5a | PASS, có điều kiện khai báo (điểm lệch 8) | `tools/api/run_e2e_ingest.ps1` (máy chủ thật, cổng 18082, cấu hình mặc định 2 job): `tools/api/e2e_ingest.py` **22/22 bước**, `tools/api/e2e_auth.py` **24/24**, 0 lần thử lại; mã thoát CLI `serve` 2 cho ba ca (thiếu `edp-raw-cli`, `EDP_MAX_INGEST_JOBS=0`, `EDP_MAX_UPLOAD_BYTES=abc`); log máy chủ 440 dòng: 0 dòng chứa mật khẩu, băm hay mã phiên, 0 dòng chứa đuôi RAW; không còn tiến trình `edp-raw-cli` |
| 12 | `cargo test --workspace` đạt; wasm không đổi; cây `edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio`, `hyper`, `multer`; giấy phép | PASS | **397** test, 55 binary đều `ok`, 0 FAILED, 0 cảnh báo của crate dự án; `edp_wasm.wasm` **1827930** byte (không đổi); `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 0 dòng khớp; giấy phép: 282 nút trong cây phụ thuộc thường của `edp-api`, 6 mục `UNLICENSED` là chính `edp-api` và 5 crate nội bộ (`edp-core`, `edp-raw`, `edp-export`, `edp-analyze`, `edp-engine`), **0 gói bên thứ ba ngoài nhóm** MIT, Apache, BSD, ISC, Unicode, Zlib, Unlicense, CC0, 0BSD, IJG (một gói ghi `MIT OR Apache-2.0 OR LGPL-2.1-or-later`: chọn MIT); `multer` 3.1.0 MIT |
| 13 | Tài liệu | PASS | `openapi.yaml` (tải nhiều tệp, `retry`, `thumbnail`, `quota`, schema `Image`, mã lỗi mới), `data-model.md` (bảng `image`, `job`, bố cục thư mục, định dạng proxy, hạn mức đã chốt), `deployment.md` (`EDP_MAX_UPLOAD_BYTES`, `EDP_USER_QUOTA_BYTES`, `EDP_MAX_INGEST_JOBS`, `EDP_RAW_CLI`), `architecture.md`, `security-privacy.md` mục 3.2, tài liệu này |

Dòng tổng: tiêu chí 1 đến 13 PASS; tiêu chí 11 có điều kiện khai báo. **GĐ1d5b đóng ngày 2026-11-15.**

## Kết quả đo

- Test mới: `edp-raw` 3 (hủy), `edp-api` lib 5 (`storage` 3, `proxy` 2), `edp-api` ingest 12. Tổng workspace 397 = 377 (GĐ1d5a) + 20.
- Chạy thật (cấu hình mặc định, bộ nhớ ảo trống ≥ 8 GB), 10 ảnh RAW của Canon, Nikon, Sony: tất cả `ready` trong 79 giây kể từ lúc bắt đầu tải; ingest mỗi ảnh **2801 đến 22110 ms** (trung vị 14482), trong đó giải mã 1825 đến 19433 ms (trung vị 12836); **bộ nhớ đỉnh lớn nhất 1375 MiB**. Hai lần chạy khác ở cùng điều kiện cho số tương tự (controller, thư mục thử: 72 giây, 2716 đến 21990 ms; 1 job: 124 giây, 2840 đến 20461 ms).
- Proxy khớp giải mã độc lập với sai số tương đối tối đa 4,878e-4.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS: RAW và cookie đi trần nếu mở `EDP_BIND` ra mạng | chủ dự án chốt (d5a) | chỉ chạy trong máy đến khi có HTTPS ở d6 |
| 2 | Tham số là đề xuất của trợ lý, chưa hiệu chuẩn: proxy cạnh dài 1800 px, thumbnail 320 px, 2 job ingest song song, tiêu đề proxy 32 byte, cắt nguyên nhân lỗi 120 ký tự; 600 giây và 12 GiB giải mã lấy từ `edp-auto` | spec mục 6 điểm 2 | |
| 3 | Không cache nguyên độ phân giải: auto-edit và xuất (d5c, d5d) giải mã lại từ RAW (thêm khoảng 13 giây mỗi lần) | quyết định 1 của chủ dự án | |
| 4 | Quản trị không giới hạn dung lượng; chỉ chặn khi ghi lỗi hết chỗ (`STORAGE_FULL`) | quyết định 3 của chủ dự án | ổ đĩa có thể đầy |
| 5 | Lọc đầu tệp chỉ nhận họ TIFF (CR2, NEF, ARW, DNG) và CR3; RAW họ khác bị từ chối ngay | spec mục 6 điểm 5 | |
| 6 | Chưa kiểm tải, chưa thử tệp trên 100 MB (mẫu lớn nhất 82,1 MB), chưa pentest | spec mục 6 điểm 6 | |
| 7 | Sandbox chỉ là Job Object của Windows (thời gian, bộ nhớ); không chặn mạng hay quyền ghi của tiến trình con | spec mục 6 điểm 7 | |
| 8 | **Máy thiếu bộ nhớ ảo thì giải mã song song thất bại.** Khi bộ nhớ ảo trống dưới khoảng 3 GB (có lúc 0,4 GB, do ứng dụng khác của chủ dự án chiếm; chủ dự án xác nhận có bật phần mềm khác gây tràn RAM): 2 trong 4 lần chạy 2 job song song có ảnh `failed` với `RAW_DECODE_LIMIT` (một lần 9/10 `ready`, một lần phải thử lại 3 ảnh mà vẫn còn 2 ảnh lỗi), một lần máy chủ thử chết vì `memory allocation of 1380856 bytes failed`, một lần script khách chết vì thiếu bộ nhớ. Khi bộ nhớ ảo trống từ 8 GB trở lên: 0 lỗi và 0 lần thử lại ở ba lần chạy (hai lần với 2 job: controller và subagent Task 2; một lần với 1 job) | số đo của controller, 2026-11-15; nguyên nhân (cạn bộ nhớ cam kết) là suy luận, chưa chứng minh trực tiếp | độ tin cậy trên máy này phụ thuộc bộ nhớ trống; chủ dự án chọn giữ mặc định 2 (2026-11-15), hạ xuống 1 bằng `EDP_MAX_INGEST_JOBS=1` khi cần; ảnh lỗi thử lại được (FR-007) |
| 9 | Bổ sung so với spec: `PUT /v1/admin/users/{id}/quota` để thực hiện "quản trị đổi riêng từng người" (quyết định 3); `GET /v1/admin/users` có thêm `quota_bytes`; không ghi nhật ký cho việc đặt hạn mức (bảng `audit_log` không có hành động này) | spec thiếu đường để đặt `quota_bytes` | |
| 10 | `POST /v1/images` luôn trả 202 kèm danh sách kết quả từng tệp (không có 413 cho cả yêu cầu như spec mục 4.10 nêu); lỗi cú pháp multipart trả 400 `UPLOAD_MALFORMED`, không có tệp nào trả 422 `UPLOAD_EMPTY` | thiết kế đơn giản hơn | |
| 11 | Thông điệp lỗi thumbnail kèm nguyên nhân ngắn của engine hoặc bộ mã hóa (không có đường dẫn) | phát hiện khi thử | |
| 12 | Thumbnail WebP chứa EXIF tối thiểu của bộ mã hóa (ColorSpace), không có GPS, hãng, model, số seri hay thời gian chụp | `edp-export` luôn nhúng EXIF tối thiểu | |
| 13 | `result_json` của job (thời gian, bộ nhớ đỉnh) không xuất ra API; chỉ nằm trong cơ sở dữ liệu | spec mục 4.10 | công cụ kiểm tra đọc cơ sở dữ liệu |
| 14 | Chưa có chức năng tạo lại proxy hay thumbnail riêng cho ảnh `ready`; thumbnail chưa theo chủ đề | spec mục 6 điểm 8, 9 | |
| 15 | `EDP_DATA_DIR` mặc định là `data` tương đối theo thư mục chạy: chạy `edp-api` khi chưa đặt biến tạo `data\` ở thư mục hiện tại (đã xảy ra một lần ở gốc dự án, cơ sở dữ liệu rỗng; chưa xóa) | thiết kế d5a | nên đặt đường dẫn tuyệt đối khi vận hành |
| 16 | Test `edp-api --test ingest` cần RAW thật (`EDP_RAW_SAMPLES`, chỉ tệp trong `manifest.csv`) và `EDP_RAW_CLI`; thiếu thì HỎNG; chạy khoảng 1 phút | thiết kế | |

## Phát hiện

- **`Recipe::default()` có `version` 0 (không hợp lệ):** `render_with` từ chối; Recipe rỗng hợp lệ phải dựng từ `Recipe::from_json("{}")` (đã thấy khi tạo thumbnail; lỗi gốc nhờ thông điệp lỗi kèm nguyên nhân).
- **Biên dịch `edp-api` ở `opt-level` 1 dễ hết bộ nhớ khi song song:** hai đơn vị (lib và lib test) cùng codegen gây `rustc-LLVM ERROR: out of memory` lúc bộ nhớ ảo cạn; `-j 1` giải quyết. Khi bộ nhớ ảo trống từ 9 GB, `-j 2` cũng build được.
- `decode_isolated` đã có vòng thăm dò 10 ms nên thêm khả năng hủy chỉ là một cờ nguyên tử và một biến thể lỗi; không `match` nào ngoài `edp-raw` bị ảnh hưởng.
- Log của `tracing` ghi ra stdout; PowerShell 5.1 ghi `*>` bằng UTF-16 (công cụ `tools/api/run_e2e_ingest.ps1` ghi log bằng UTF-8).
- Trình điều phối chạy thật phải đọc kết quả bằng Python vì đầu ra trực tiếp của công cụ có thể bị cắt.

## Việc còn mở sau GĐ1d5b

d5c (chủ đề, auto-edit job, Recipe có version; kiểm GPU ở `/readyz`), d5d (xuất, tải có chữ ký, lô); lát quản trị (UC-013, FR-033, FR-034, FR-037); HTTPS và giao diện (d6); cache nguyên độ phân giải nếu auto-edit quá chậm; sandbox mạnh hơn Job Object; kiểm tải và tệp trên 100 MB; hiệu chuẩn các tham số đề xuất; thử từ máy khác trong mạng; quyết định mặc định `EDP_MAX_INGEST_JOBS` theo bộ nhớ thực của máy chủ.
