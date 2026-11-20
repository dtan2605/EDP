# GĐ1d5c — Kết quả: chủ đề, job auto-edit và Recipe có revision

Ngày: 2026-11-15. Spec: docs/superpowers/specs/2026-11-15-edp-gd1d5c-auto-edit-design.md (đã duyệt 2026-11-15). Plan: docs/superpowers/plans/2026-11-15-edp-gd1d5c-auto-edit.md (đã duyệt 2026-11-15).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB. Rust 1.99.1 `x86_64-pc-windows-gnu`. Lệnh chạy ngày 2026-11-15 với `CARGO_INCREMENTAL=0`, `-j 1` cho `edp-api`, `-- --test-threads=1`, chỉ dev profile (tract bản release đã hết bộ nhớ ở GĐ2d). Mã được controller viết và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d5c`, rồi subagent chép vào dự án (16 tệp mã và test giống từng byte, controller kiểm lại bằng SHA-256; 2 tệp công cụ ở `tools/api`). Ảnh dùng là RAW của chủ dự án; chỉ đọc số, không ghi tên tệp RAW.

Thư viện mới: không có gói bên thứ ba mới ngoài họ `tract` 0.23.10 (9 gói, MIT OR Apache-2.0) vào cây `edp-api` qua phụ thuộc đường dẫn `edp-mask`, thêm `edp-theme`.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `GET /v1/themes` trả đúng 5 chủ đề khớp `themes/<id>/theme.json`; cần đăng nhập | PASS | `themes_list_matches_the_builtin_themes_and_needs_a_session`; chạy thật `e2e_autoedit.py` |
| 2 | Recipe do job `auto_edit` ghi bằng đúng Recipe tính độc lập bằng `auto_edit_with_subject` (revision 1, nhãn `auto`, chủ đề và phiên bản đúng) | PASS | `auto_edit_recipe_equals_an_independent_computation_and_the_thumbnail_changes` (RAW thật, mô hình thật); chạy thật: kiểm tương đương độc lập đạt, Recipe hợp lệ theo `recipe.schema.json` (jsonschema) |
| 3 | FR-012: `manual` thì không `force` bị 409 `RECIPE_HAS_MANUAL_EDITS`; `force` thì áp và giữ revision cũ; `auto` thì áp lại không cảnh báo | PASS | `revisions_conflicts_fr012_restore_and_clamping`; chạy thật cùng các bước |
| 4 | Revision: `PUT` đúng `base_revision` tăng revision; sai thì 409 `REVISION_CONFLICT` kèm `current`; kẹp và báo `clamped`; sai cấu trúc 422; `restore` tạo revision mới; hai `PUT` đồng thời chỉ một thành công | PASS | `revisions_conflicts_fr012_restore_and_clamping`; chạy thật |
| 5 | Thumbnail sau auto-edit là WebP hợp lệ, cạnh dài 320, khác thumbnail ingest, không GPS, hãng, model | PASS | test trên; `e2e_autoedit.py` kiểm bằng Pillow cho 10 ảnh |
| 6 | Cô lập: chủ đề cần phiên; Recipe, lịch sử, auto-edit, restore, job của A là 404 với B | PASS | `other_users_see_404_for_recipes_history_restore_auto_edit_and_jobs`; chạy thật |
| 7 | Xóa ảnh đang `auto_edit`: giải mã bị hủy, không còn tiến trình `edp-raw-cli`, không còn `recipe_revision` hay tệp | PASS | `delete_cancels_a_running_auto_edit_and_removes_everything`; chạy thật |
| 8 | Một ảnh một job `auto_edit` chờ hoặc chạy (409); ingest và auto_edit cộng lại không vượt `EDP_MAX_DECODE_JOBS` | PASS | `one_auto_edit_per_image_and_request_checks`, `the_decode_job_cap_is_shared_by_ingest_and_auto_edit` |
| 9 | Khởi động lại giữa chừng: job `auto_edit` `running` về `queued` và chạy xong | PASS | `a_running_auto_edit_job_is_requeued_after_a_restart_and_finishes` |
| 10 | `serve` thoát mã 2 khi thiếu mô hình hoặc sai băm; `EDP_MODEL_DIR` được tôn trọng; tên cũ `EDP_MAX_INGEST_JOBS` không còn tác dụng | PASS | `serve_exits_2_without_the_model_or_with_a_wrong_hash_and_config_defaults`; chạy thật dùng `EDP_MODEL_DIR` |
| 11 | Chạy thật: máy chủ thật, 10 ảnh RAW, ingest rồi auto-edit với 5 chủ đề, thời gian và bộ nhớ đỉnh; hồi quy d5a và d5b | PASS, có điều kiện khai báo (điểm lệch 2, bộ nhớ) | `tools/api/run_e2e_ingest.ps1` (ba luồng): `e2e_ingest.py` **22/22**, `e2e_auth.py` **24/24**, `e2e_autoedit.py` **22/22**; 0 lần thử lại; xem "Kết quả đo" |
| 12 | `cargo test --workspace` đạt; wasm không đổi; cây `edp-wasm` không có `edp-api`, `sqlx`, `axum`, `tokio`, `hyper`, `multer`, `tract`; giấy phép | PASS | **406** test, 56 binary đều `ok`, 0 FAILED, 0 cảnh báo của crate dự án (controller đếm lại từ log: 406 passed, 0 failed, 0 ignored); `edp_wasm.wasm` **1827930** byte (không đổi); `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 0 dòng khớp; giấy phép: 363 gói trong cạnh thường và build của `edp-api`, 7 crate nội bộ `edp-*` (`UNLICENSED`), **0 gói bên thứ ba ngoài nhóm thoáng** (một gói ghi nhánh LGPL cũng có nhánh MIT: chọn MIT); `tract-*` 0.23.10 MIT OR Apache-2.0 |
| 13 | Tài liệu | PASS | `openapi.yaml` (auto-edit 202, `recipe`, `history`, `restore`, schema `Image`, `RecipeEnvelope`, `Job.result`, mã lỗi), `data-model.md`, `deployment.md` (`EDP_MAX_DECODE_JOBS`, `EDP_MODEL_DIR`), `architecture.md`, `security-privacy.md`, tài liệu này |

Dòng tổng: tiêu chí 1 đến 13 PASS; tiêu chí 11 có điều kiện khai báo. **GĐ1d5c đóng ngày 2026-11-15.**

## Kết quả đo

- Test mới: `edp-api` autoedit 9 (8 async và 1 kiểm `serve` thoát mã 2); tổng `edp-api` 47 (lib 5, api 21, autoedit 9, ingest 12). Tổng workspace **406** = 397 (GĐ1d5b) + 9. Baseline BRD, SRS, Diagrams giống SHA-256 với bản `*-v0.10.md`.
- Chạy thật (controller, thư mục thử, cấu hình mặc định 2 job, bộ nhớ ảo trống ≥ 4 GB): 10 ảnh RAW (Canon, Nikon, Sony), mỗi ảnh ingest rồi auto-edit với 5 chủ đề: auto-edit mỗi job **5893 đến 24339 ms** (trung vị 17505), giải mã lại 1877 đến 18496 ms (trung vị 12046), **bộ nhớ đỉnh lớn nhất 1375 MiB**, tổng 152 giây. Subagent (Task 2, trên dự án thật): 6287 đến 24492 ms (trung vị 17119), giải mã 1797 đến 18582 (trung vị 11937), 155 giây, log máy chủ 726 dòng; ingest 2882 đến 21731 ms (trung vị 14710).
- Kiểm tương đương Recipe độc lập (controller): đạt.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Không HTTPS | chủ dự án chốt (d5a) | chỉ chạy trong máy đến khi có HTTPS ở d6 |
| 2 | Mỗi auto-edit khoảng 6 đến 24 giây (giải mã lại cộng mô hình mặt nạ; trung vị 17,5 giây), bộ nhớ đỉnh 1375 MiB; máy thiếu bộ nhớ ảo thì `RAW_DECODE_LIMIT` có thể lặp lại (điểm lệch 8 của d5b); **không đo lại ở bộ nhớ ảo thấp trong GĐ1d5c** | quyết định 2 của chủ dự án (giải mã lại ảnh đủ) | người dùng chạy lại |
| 3 | Thumbnail chỉ tạo lại khi auto-edit; `PUT` Recipe và `restore` chưa đổi thumbnail | spec mục 6 điểm 3 | thuộc d6 |
| 4 | Mặt nạ lớp vùng không lưu: tính lại từ RAW khi xuất (d5d) | spec mục 6 điểm 4 | |
| 5 | Tham số chủ đề (mức đích da, `background_ev`, luật tông) là đề xuất đã duyệt ở GĐ2f, GĐ2g trên ít ảnh | spec mục 6 điểm 5 | |
| 6 | `PUT` kẹp giá trị ngoài biên âm thầm (báo trong `clamped`); bản lưu khác bản gửi | spec mục 6 điểm 6, FR-014 | |
| 7 | Chưa có `preview_url` của chủ đề, chủ đề cá nhân, quản trị chủ đề | spec mục 1 | lát sau (UC-008, UC-012, FR-023 đến FR-025) |
| 8 | Job `auto_edit` ghi revision mới nhất ngay cả khi người dùng vừa lưu `manual` trong lúc job chạy (bản `manual` còn trong lịch sử) | spec mục 6 điểm 8 | |
| 9 | `POST .../auto-edit` trả 503 `MODEL_UNAVAILABLE` ngay lúc yêu cầu nếu `AppState.skin` rỗng (chỉ khi dùng thư viện không qua `main`) | thiết kế | `serve` luôn có mô hình hoặc thoát mã 2 |
| 10 | `GET /v1/jobs/{id}` nay có `result` cho mọi loại job (đảo điểm lệch 13 của d5b) | spec mục 4.7 | |
| 11 | `PUT` chấp nhận `recipe.theme` do người gọi gửi mà không kiểm chủ đề có tồn tại | không có lợi ích kiểm | chỉ để truy vết |
| 12 | Bản release của `edp-api` chưa build (tract hết bộ nhớ ở GĐ2d): chỉ dev profile. **`edp-api` phụ thuộc `edp-mask` ở cạnh thường nên `tract-onnx` nằm trong bản build native thường** (ý định của spec, không ảnh hưởng wasm; giấy phép thoáng) | spec mục 6 điểm 10 | |
| 13 | Test mới cần RAW thật, mô hình thật và `EDP_RAW_CLI`; thiếu thì HỎNG; `autoedit` chạy khoảng 2 phút (115 giây trong lần chạy cả workspace) | spec mục 6 điểm 9 | |
| 14 | `EDP_MAX_INGEST_JOBS` bị đổi tên thành `EDP_MAX_DECODE_JOBS` (tên cũ không còn tác dụng; nơi vận hành đang đặt tên cũ sẽ lặng lẽ quay về mặc định 2) | quyết định 4 của chủ dự án | |
| 15 | Task 3 không kiểm lại băm 16 tệp mã của Task 1 (controller đã kiểm ở Task 1) | | |

## Phát hiện

- `Recipe::from_json` từ chối giá trị ngoài biên nên `PUT` phải giải mã bằng serde rồi `clamp_to_ranges` rồi `validate` (để báo `clamped` thay vì 422).
- Nhận ra khi chạy thật: trình điều phối cũ báo "exit 0" khi không có tệp kết quả; đã viết lại `tools/api/run_e2e_ingest.ps1` (trả 97 nếu thiếu tệp kết quả, chỉ `RC 0` khi cả ba luồng thoát 0).
- Mặt nạ da và người dùng softmax trên logit của mô hình (GĐ2g); việc dùng lại hàm của `edp-auto` cho cùng Recipe giữa CLI và API được kiểm bằng so JSON độc lập.

## Việc còn mở sau GĐ1d5c

d5d (xuất, tải có chữ ký, lô; kiểm GPU ở `/readyz`); chủ đề cá nhân và quản trị chủ đề (UC-008, UC-012, FR-023 đến FR-025); lát quản trị (UC-013, FR-033, FR-034, FR-037); HTTPS và giao diện (d6); thumbnail theo `PUT` và `restore`; cache nguyên độ phân giải nếu auto-edit quá chậm; hiệu chuẩn tham số đề xuất; thử từ máy khác; đo lại ở bộ nhớ ảo thấp; thư mục `data\` rỗng còn sót ở gốc dự án (có thể xóa).
