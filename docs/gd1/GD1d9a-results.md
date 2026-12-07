# GĐ1d9a — Kết quả: vùng "Quần áo" và lớp tự động sau mỗi lần áp chủ đề

Ngày: 2026-11-20 đến 2026-11-23. **Trạng thái: thực thi xong, chủ dự án đã duyệt bằng mắt ngày 2026-11-23 (tiêu chí 5 PASS có điều kiện khai báo).** Spec: docs/superpowers/specs/2026-11-20-edp-gd1d9a-clothes-region-design.md (theo yêu cầu trực tiếp của chủ dự án 2026-11-20: "chưa thấy có mask của body tức là phần quần áo…" và "mỗi lần apply theme thì trong mask cũng phải có cả phân vùng body"). Plan: docs/superpowers/plans/2026-11-20-edp-gd1d9a-clothes-region.md. Spike nền: [S-13](../spikes/S-13-results.md).

Máy: Windows 11, RTX 3050 Laptop 4 GB; Chrome và Edge. Haiku 5.5 viết Task 1, 1b (Rust) và Task 2 (web); controller viết spec, plan, spike, bài e2e, đọc lại và chạy lại độc lập mọi bộ test.

## Việc đã làm

- **Vùng Quần áo (`clothes`) = lớp 4 của model mặt nạ đang dùng** (MediaPipe Multiclass: 0 nền, 1 tóc, 2 da thân, 3 da mặt, 4 quần áo, 5 khác), cùng lần chạy và cùng softmax với Da và Người; **không thêm model, không thêm lần suy luận**. Chỉ lớp 4 (gộp lớp 5 làm IoU giảm, S-13). **Tóc chưa làm.**
- **Đường đi:** `edp-mask::soft_masks` trả thêm `clothes`; `edp-core` thêm `SubjectMasks.clothes`, `MaskType::Clothes` (JSON `clothes`, khóa mặt nạ `"clothes"`), `needs_ai_mask`, `mask_resolve`, schema `recipe.schema.json`; `edp-api` `EDPMASKS` **version 2** (3 mặt phẳng `skin`, `person`, `clothes`; khóa đệm `masks-v2-ev<mask_ev>`), `layer_masks`; `edp-auto render`; `edp-wasm::Editor::set_masks(width, height, skin, person, clothes)`; web: bộ chọn phạm vi có nút **Clothes** (VI **Quần áo**), lớp phủ tím, bộ giải mặt nạ version 2, lệnh từ khóa ("áo", "quần áo", "clothes", "shirt", "outfit"…). Thanh vùng, cọ, Feather, Expand, Invert, tải lười, khóa khi không có người: dùng lại d6c3.
- **Lớp tự động mỗi lần áp chủ đề (C7):** khi ảnh có người (`person_fraction ≥ min_person_fraction`), `edp_theme` luôn thêm lớp `auto-clothes` (kiểu `clothes`, `adjust` trung tính) cùng `auto-skin` và `auto-background`; áp cho cả 5 chủ đề có sẵn và chủ đề cá nhân; báo cáo `subject` có `clothes_layer`. Lớp trung tính nên **ảnh render giống từng bit** so với trước. **Chủ đề chưa có mức chỉnh riêng cho quần áo** (không tự bịa tham số).

## Tiêu chí nghiệm thu (spec mục 3)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Rust | **PASS** | tôi chạy lại độc lập (build riêng `target\d7c-test`): `edp-core --lib` 55, `edp-theme --lib` 36, `edp-mask --test mask` 9, `edp-engine --lib` 132, `edp-api` lib 37, `ai_edit` 9, `generate` 16, `previews` 20, `themes` 14, 0 hỏng. Có test: `soft_masks` trên logit tổng hợp, `MaskType::Clothes` khứ hồi JSON, `mask_key`, `needs_ai_mask`, `encode`/`decode` version 2 (version 1 và count 2 bị từ chối), `/masks` version 2 và khóa đệm mới, engine CPU tham chiếu với mặt nạ khóa `clothes`, **render có và không có lớp trung tính giống từng bit**, chủ đề có người → có `auto-clothes`, dưới ngưỡng và chủ đề không có `subject` → không, chủ đề cá nhân → có. `cargo build -p edp-auto` và `cargo check -p edp-wasm --target wasm32-unknown-unknown` đạt |
| 2 | Web | **PASS** | Vitest **436** (28 tệp; trước 429, thêm `d9a.test.tsx` 7 test; sửa fixture mặt nạ version 2, thứ tự radio 5 vùng và chuỗi "không có người" theo vùng mới, không nới khẳng định hành vi nào), `tsc` sạch, `vite build` thành công, i18n EN = VI; WASM dựng lại (`npm run build:wasm`) có chữ ký `set_masks` 5 tham số |
| 3 | e2e thật | **PASS** | Playwright thật (Chrome và Edge, RAW thật, mô hình thật) 18 test (mỗi trình duyệt 9: `d9a`, `d6c3a` ×2, `d6c3b` ×2, `d6c3c`, `d6c4`, `d7a`, `d8a`): lần chạy đầu **16 đạt, 2 hỏng** (cả hai là `d6c3a` có người: bài cũ xóa ba lớp rồi đòi Recipe rỗng, nay còn `auto-clothes`; đã thêm Clothes vào danh sách xóa và đổi "4 nút" thành 5) rồi chạy lại riêng `d6c3a` **4/4 đạt** (6,2 phút). **`d9a.spec.ts`:** `neutral-muse` tạo `auto-clothes` trung tính, bộ chọn phạm vi 5 nút, chọn Clothes hiện lớp phủ, chỉnh Exposure +1,5 chỉ đổi trong vùng (**vùng phủ 15% ảnh, 104986 mẫu đổi, chỉ 0,93% ngoài vùng**, ngưỡng 10%; độ sáng trong vùng +28,7 bậc), Undo trả ảnh về từng bit (băm), lệnh "make the shirt brighter" tạo đề xuất Clothes và Apply tăng Exposure của lớp, tải lại giữ nguyên, axe 0 serious/critical; **cả 5 chủ đề** (`neutral-muse`, `studio-pro`, `dreamy-muse`, `elegant`, `warm-film`) tạo `auto-clothes` (ví dụ `studio-pro`, `dreamy-muse`: `auto-skin,auto-clothes`; `elegant`, `warm-film`: `auto-skin,auto-background,auto-clothes`); 0 yêu cầu mạng ra ngoài, 0 vi phạm CSP, 0 lỗi JS |
| 4 | S-13 | **PASS** | lớp 4 IoU **0,9161** trên 100 ảnh có nhãn (ngưỡng ≥ 0,85); lớp 4 + 5: 0,8863; tóc 0,8105 |
| 5 | Duyệt bằng mắt | **PASS có điều kiện khai báo** (chủ dự án 2026-11-23, nguyên văn "phần duyệt mask quần áo ổn rồi"; biên bản không ghi từng mục, chưa thử trên nhiều ảnh) | [GD1d9a-huong-dan-duyet-quan-ao.md](GD1d9a-huong-dan-duyet-quan-ao.md) |

## Sự cố trong lúc kiểm

- **Máy chủ e2e va vào máy chủ thử của chủ dự án:** cổng 18113 mà tôi đã đưa trong hướng dẫn d8a đang có `edp-api` của chủ dự án chạy, nên máy chủ e2e không mở được cổng và bài e2e gọi vào máy chủ của chủ dự án (kiểm sức khỏe trả 200). Đăng nhập quản trị thử (`admin@example.com`) bị từ chối 401 nên **không có dữ liệu nào ghi vào máy chủ của chủ dự án**; có thể có các dòng đăng nhập thất bại trong nhật ký của máy chủ đó. Chạy lại ở cổng riêng (18120, 18121). Bài học: script e2e cần kiểm cổng trống trước khi chạy; hướng dẫn duyệt không nên dùng cổng mà e2e dùng.
- **`edp-auto` bản release phải dựng lại** (`cargo build --release -p edp-auto`) trước e2e: bản cũ không biết lớp `clothes` nên xuất file lỗi (như bài học d6c3c).

## Giới hạn (khai báo)

- **Số đo S-13 trên ảnh tổng hợp chân dung** (ngực trở lên, nhãn FaceSynthetics, id nhãn clothing là 15 theo danh sách nhãn của bộ dữ liệu chứ không kiểm lại bằng nguồn trong phiên); chưa đo trên RAW thật, toàn thân, nhiều người, áo trùng màu da; mặt nạ 256×256 thô (cọ sửa được).
- **Lớp `auto-clothes` trung tính:** không đổi ảnh; chủ đề chưa có tham số quần áo; ảnh cận mặt không thấy quần áo vẫn có lớp gần rỗng.
- **Chưa làm:** Tóc; vùng Quần áo ở chế độ AI (đổi prompt làm mất bộ đo d8a đã đóng băng); GPU parity riêng cho lớp `clothes` (engine xử lý mặt nạ theo khóa chung, kiểm bằng CPU tham chiếu); so Rust với numpy độc lập cho mặt phẳng `clothes` (chỉ unit test và S-13); `cargo test --workspace` cả bộ (chỉ các bộ liên quan); chủ đề cá nhân chỉ kiểm bằng test đơn vị, chưa e2e.
- Màu lớp phủ (tím), bản dịch "Quần áo", từ khóa lệnh là đề xuất của trợ lý; không HTTPS.

## Điểm cần nhớ

Máy chủ thử của chủ dự án cần dừng, build lại `edp-api` và `edp-auto` release rồi chạy lại để có vùng này; **ảnh đã áp chủ đề trước đây không tự có `auto-clothes`** (cần áp lại chủ đề, hoặc chọn Clothes để tạo lớp). Mặt nạ đệm cũ (`masks-ev*.bin`, version 1) không còn dùng, tệp cũ nằm lại trong `images/<id>/cache/` cho đến khi dọn. Dọn sau duyệt: `target\review\g1d9a`, `target\review\g1d8a`, `target\review\g1d7c`, `target\d7c-test`. **Việc còn mở:** Tóc; mức chỉnh mặc định của quần áo theo chủ đề; vùng Quần áo ở chế độ AI; đo trên RAW thật.
