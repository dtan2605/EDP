# GĐ1d9b — Vùng Tóc: kết quả

> **ĐÃ GỠ 2026-11-24 theo yêu cầu của chủ dự án ("bỏ phần tóc"), thực hiện ở GĐ1d10 Task 1.** Tài liệu giữ lại để lưu lịch sử; mã đã hoàn tác về trạng thái sau GĐ1d9a (`EDPMASKS` version 2).

Ngày: 2026-11-23 đến 2026-11-24. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 4 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-23-edp-gd1d9b-hair-region-design.md (việc tiếp theo sau khi chủ dự án duyệt vùng Quần áo 2026-11-23, theo chỉ dẫn tự chủ). Plan: docs/superpowers/plans/2026-11-23-edp-gd1d9b-hair-region.md. Số đo chất lượng nền: [S-13](../spikes/S-13-results.md) (lớp 1 IoU 0,81).

## Đã làm

- **Vùng Tóc (`hair`) = lớp 1 của model mặt nạ đang dùng**, cùng lần chạy và softmax với Da, Người, Quần áo; không thêm model.
- `edp-mask::soft_masks` thêm `hair`; `edp-core` `SubjectMasks.hair`, `MaskType::Hair` (JSON `hair`, khóa mặt nạ `"hair"`), schema; `edp-api` `EDPMASKS` **version 3** (bốn mặt phẳng `skin`, `person`, `clothes`, `hair`; khóa đệm `masks-v3-ev<mask_ev>`; version 2 bị từ chối); `edp-auto render` và `edp-wasm::Editor::set_masks(w, h, skin, person, clothes, hair)`; web: bộ chọn phạm vi 6 nút (Hair/Tóc, lớp phủ teal), bộ giải version 3, lệnh từ khóa ("tóc tối hơn", "make the hair darker").
- **Không** có lớp `auto-hair` khi áp chủ đề (Tóc chỉ có khi người dùng chọn Hair); chế độ AI (d8a) không đổi.

## Tiêu chí

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Rust | **PASS** | tôi chạy lại độc lập: `edp-core --lib` 55, `edp-mask --test mask` 9, `edp-api --test previews` 20, `edp-engine --lib reference::layers` 13, đều 0 hỏng; subagent báo thêm `edp-theme` 36, `edp-api --lib` 37, `ai_edit` 9, `generate` 16, `themes` 14, `edp-engine --lib` 133; `edp-auto` build và `edp-wasm` check `wasm32` thành công |
| 2 | Web | **PASS** | `tsc` sạch; Vitest **442** đạt (29 tệp; trước 436, thêm `d9b.test.tsx` 6 test); `vite build` thành công |
| 3 | e2e thật (Chrome và Edge, RAW thật có người) | **PASS** | bài `d9b` đạt cả hai trình duyệt; hồi quy d6c3a (4), d6c3b (4), d6c3c (2), d9a (2) đạt: lần chạy 1 gồm 10 bài đạt, 4 bài d6c3a/d9a hỏng do con số kỳ vọng cũ "5 nút" (nay 6; sửa rồi chạy lại 8/8 đạt) |
| 4 | Duyệt bằng mắt | **PENDING_OWNER** | [GD1d9b-huong-dan-duyet-toc.md](GD1d9b-huong-dan-duyet-toc.md) |

Số đo e2e Hair (ảnh thử, Exposure +1,5): vùng phủ **6,94%** ảnh, **1,97%** điểm ảnh đổi nằm ngoài vùng (ngưỡng 10% như d6c3a), độ sáng trong vùng +24,9 bậc; bài kiểm Undo trả ảnh giống từng điểm, lệnh "make the hair darker" giảm Exposure của lớp, tải lại giữ nguyên, axe 0 lỗi nghiêm trọng khi chọn Hair. (Quần áo cùng ảnh: 15% ảnh, 0,93% ngoài vùng.)

## Giới hạn

- IoU 0,81 (S-13, ảnh tổng hợp chân dung), chưa đo trên RAW thật; tóc mảnh, tóc bay trên nền phức tạp, mũ, khăn: mặt nạ 256×256 thô (cọ Add/Erase và Feather sửa được).
- Không có `auto-hair`; chưa có Tóc và Quần áo ở chế độ AI.
- Sau khi bỏ dấu "tóc" và "tốc" trùng `toc` trong lệnh từ khóa.
- Màu lớp phủ teal [20,190,170] là đề xuất của trợ lý, chưa đo tương phản riêng (công cụ `check_contrast.cjs` chỉ đo màu chữ và viền trong `tokens.css`).
- Chưa GPU parity riêng cho lớp `hair` và chưa so numpy cho mặt phẳng `hair`; `cargo test --workspace` không chạy cả bộ (chỉ bộ liên quan).
- Không HTTPS.

## Bài học

- Đổi số nút bộ chọn phạm vi thì quét `toHaveCount(` trong `web/e2e` (lần này d6c3a:188 và d9a:151; `d6b` đếm thẻ chủ đề nên không đổi).
- Subagent Haiku đã tự cập nhật các chuỗi "Skin, Background, Person, Clothes and Hair" và regex trong d6c3a/d6c3b khi đổi i18n.
