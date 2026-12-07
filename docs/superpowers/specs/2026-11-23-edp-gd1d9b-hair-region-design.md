# GĐ1d9b — Vùng "Tóc"

> **ĐÃ GỠ 2026-11-24 theo yêu cầu của chủ dự án ("bỏ phần tóc"), thực hiện ở GĐ1d10 Task 1.** Tài liệu giữ lại để lưu lịch sử; mã đã hoàn tác về trạng thái sau GĐ1d9a (`EDPMASKS` version 2).

Ngày 2026-11-23. Việc tiếp theo sau khi chủ dự án duyệt vùng Quần áo (GĐ1d9a, "phần duyệt mask quần áo ổn rồi", 2026-11-23) theo chỉ dẫn tự chủ; "Tóc" là việc còn mở đầu tiên của d9a. Nền: FR-018, FR-020, UC-006, GĐ1d9a, S-13.

## 1. Quyết định

| # | Quyết định | Lý do |
|---|---|---|
| H1 | Thêm vùng **Tóc** (`hair`) = xác suất mềm của **lớp 1** của model MediaPipe Multiclass, cùng lần chạy và softmax với Da, Người, Quần áo; không thêm model | model đã phân sẵn; S-13 đã đo lớp 1 |
| H2 | Chất lượng: S-13 cho IoU **0,81** (thấp hơn Quần áo 0,916); chấp nhận, ghi giới hạn; cọ Add/Erase, Feather sửa biên | đã đo, không đo lại |
| H3 | Vùng Tóc đi **đúng đường** của Quần áo: `MaskType::Hair` (JSON `hair`), khóa mặt nạ `"hair"`, bộ chọn phạm vi 6 nút, thanh vùng hiện có, tải lười, khóa khi không có người, lớp phủ, lệnh từ khóa | tái dùng d6c3, d9a |
| H4 | `EDPMASKS` lên **version 3**, 4 mặt phẳng `skin`, `person`, `clothes`, `hair`; khóa đệm `masks-v3-ev<mask_ev>`; bộ giải chỉ nhận version 3 | tránh đọc nhầm đệm cũ |
| H5 | **Không** thêm lớp `auto-hair` khi áp chủ đề (chủ dự án chỉ yêu cầu phân vùng thân ở mỗi lần áp chủ đề; Tóc chỉ có khi người dùng chọn). Ghi là câu hỏi cho chủ dự án | không bịa phạm vi |
| H6 | Lệnh từ khóa: `toc`, `mai toc`, `kieu toc`, `hair`, `hairstyle`. Chế độ AI (d8a) chưa có vùng này | giữ số đo d8a |
| H7 | Lưu ý: sau khi bỏ dấu, "tóc" và "tốc" cùng thành `toc`; chấp nhận vì lệnh nói về tốc độ không thuộc phạm vi | ghi giới hạn |

## 2. Thay đổi theo lớp

- **edp-mask:** `soft_masks` thêm `hair` = p(lớp 1); `SubjectMasks.hair`.
- **edp-core:** `MaskType::Hair`; `mask_key` `"hair"`; `needs_ai_mask`, `mask_resolve`; `recipe.schema.json` enum thêm `hair`.
- **edp-api:** `layer_masks` thêm `hair`; `encode_masks`/`decode_masks` version 3 (4 mặt phẳng); khóa đệm `masks-v3-ev<mask_ev>`; `openapi.yaml`.
- **edp-auto render**, **edp-wasm** `Editor::set_masks(w, h, skin, person, clothes, hair)`.
- **web:** `REGIONS` thêm `hair`; bộ chọn phạm vi (Whole, Skin, Background, Subject, Clothes, **Hair**); lớp phủ màu riêng; bộ giải version 3; i18n ("Hair", "Tóc"); lexicon, `CmdScope`, `CmdRegion`.

## 3. Tiêu chí nghiệm thu

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | Rust: `soft_masks` trên logit tổng hợp (ô lớp 1 → `hair` ≈ 1, `clothes` ≈ 0); `MaskType::Hair` JSON, `mask_key`, `needs_ai_mask`; schema; `encode`/`decode` version 3 khứ hồi, version 2 bị từ chối; `/masks` version 3; engine CPU tham chiếu chỉnh lớp `hair` đổi điểm ảnh đúng vùng | `cargo test` |
| 2 | Web: bộ giải version 3; 6 nút phạm vi; chọn Hair tạo lớp `hair` và Undo; khóa khi không có người; "tóc sáng hơn", "make the hair darker" → vùng Tóc; i18n EN = VI; `tsc` sạch; mọi test cũ đạt | `npm test` |
| 3 | e2e thật (Chrome, Edge, RAW có người): chọn Hair, lớp phủ hiện, chỉnh Exposure chỉ đổi điểm ảnh trong vùng (≤ 10% ngoài vùng), Undo; hồi quy d6c3a, d6c3b, d9a | Playwright |
| 4 | Chủ dự án duyệt bằng mắt (tóc có bắt đúng không; tóc mảnh, tóc sát nền) | `PENDING_OWNER` |

## 4. Giới hạn đã biết

IoU 0,81 trên ảnh tổng hợp chân dung, chưa RAW thật; tóc mảnh, lông, tóc bay trên nền phức tạp, mũ, khăn trùm: mặt nạ 256×256 thô (cọ sửa được); ảnh đã mở trước đó với Editor có `/masks` version 2 đệm sẽ tự tạo lại khi tải; không có `auto-hair`; chưa có vùng Tóc và Quần áo ở chế độ AI.
