# GĐ1d11a — chế độ AI hiểu ngữ cảnh và hình ảnh, tự sinh hành động (thiết kế)

Ngày: 2026-11-25. Theo yêu cầu trực tiếp của chủ dự án (2026-11-25): "nhập prompt AI phải hiểu được ngữ cảnh, hình ảnh và đưa ra phương hướng xử lý cho hình ảnh, phải dựa vào AI sinh ra action tiếp theo chứ không phải là lưu một vài action cố định vào rồi so sánh lệnh nhập để lấy các action đó ra". Thực thi theo chỉ dẫn tự chủ 2026-11-20. Dẫn: FR-021, FR-022, FR-038, DEC-016, NFR-011 (cục bộ, không gửi ảnh ra ngoài), BR-008 (chỉ áp khi Apply), spec GĐ1d8a và GĐ1d10d.

## 1. Vấn đề hiện tại (số đo trong mã)

1. **Định tuyến từ khóa trước** (`web/src/editor/commands/hybrid.ts`, d10d): câu mà từ khóa "hiểu hết" thì **không gọi mô hình** và hành động lấy từ bộ từ khóa cố định (`lexicon.ts`); mô hình chỉ bù phần lạ. Hành động của mô hình còn bị "neo" lại bằng từ khóa (`groundFx`).
2. **Prompt v3 là từ điển cụm từ → thanh** (87 dòng, ~2,4k token), mô hình dịch câu lệnh thành thanh, không suy ra việc cần làm từ ảnh.
3. **Mô hình chỉ thấy 6 nhãn ảnh** (`Photo`: sáng, tương phản, cháy sáng có/không, bít tối có/không, bão hòa, ám màu), không biết có người hay không, da và nền sáng so với khung, mức độ lệch.

Hệ quả: lệnh mức mục tiêu hoặc vấn đề ("sửa ảnh này", "làm cho nổi", "ảnh tối quá", "nền gây xao nhãng", "làm da sáng lên") phụ thuộc vào việc có khớp cụm từ đã lưu, và không dùng thông tin ảnh.

## 2. Thiết kế

### 2.1 Báo cáo ảnh `PhotoReport` v1 (máy chủ, đo từ proxy)
Mô hình **không** thấy điểm ảnh (mô hình chữ Qwen3-4B; thêm mô hình thị giác nằm ngoài phạm vi, cần quyết định riêng vì giấy phép NFR-016, VRAM 4 GB). Thay vào đó, máy chủ đưa **báo cáo đo được từ chính ảnh** (cục bộ). Cấu trúc JSON (dùng chung giữa mã và bộ đo; `serde` đọc và ghi):

```
{ "brightness": "very_dark|dark|normal|bright|very_bright",
  "exposure_stops": số,              // log2(độ sáng trung bình tuyến tính / 0,18), đã tính phơi sáng hiện tại
  "contrast": "low|normal|high",
  "highlights_clipped_pct": số, "shadows_clipped_pct": số,
  "saturation": "muted|normal|vivid",
  "cast": "warm|neutral|cool", "cast_strength": "none|slight|strong",
  "people": null | { "frame_pct": số, "skin_vs_frame_stops": số, "background_vs_frame_stops": số } }
```
Ngưỡng nhãn là đề xuất của trợ lý (ví dụ `very_dark` < −2,5 stop, `dark` < −1, `bright` > +0,8, `very_bright` > +1,8; `cast_strength` theo mired của `edp-analyze`). `people` do mô hình mặt nạ da/người sẵn có (`edp-mask`) tính trên proxy, **đệm** theo ảnh (`images/<id>/cache/ai-people.json`), không đệm thì tính một lần; không có mô hình hoặc lỗi thì `people` là `null`. Báo cáo được trả trong phản hồi (`report`) và hiển thị ở giao diện.

### 2.2 Prompt và schema v4 (mô hình là bộ lập kế hoạch)
- Vai trò: người chỉnh ảnh có kinh nghiệm: đọc báo cáo → hiểu ý người dùng (chính xác, vấn đề, mục tiêu, tâm trạng/phong cách, hoặc mơ hồ) → chọn **ít bước nhất** đạt ý. Nguyên tắc phán đoán thay cho danh sách cụm từ (bản dịch cụm từ chỉ còn là gợi ý ngôn ngữ ngắn).
- Quy tắc cố định trong prompt: chiều và biên độ suy từ báo cáo (ví dụ ảnh tối âm 1 đến 2 stop thì tăng phơi sáng mức vừa); lệnh có chiều tường minh thì theo lệnh dù báo cáo gợi ý khác; lệnh mơ hồ chỉ sửa 1 đến 3 vấn đề lớn nhất, ảnh đã ổn thì tối đa 2 bước nhẹ; vùng da, nền, chủ thể chỉ khi `people` có; câu hỏi, việc ngoài khả năng (thêm vật, cắt, sửa mặt, đổi bầu trời) và thử đổi quy tắc thì không sửa, ghi `unsupported`.
- Đầu ra thêm `reason` (≤ 60 ký tự) cho mỗi sửa và hiệu ứng, và `analysis` là **chẩn đoán** (≤ 140 ký tự): vấn đề của ảnh và điều người dùng muốn. Giữ `direction`, `amount`, `effects` như v3; v1 đến v3 đóng băng; `EDP_AI_EDIT_PROMPT_VERSION` mặc định 4.
- Mô hình vẫn không đặt số: mã đổi `direction` và `amount` thành mức −3…+3 (như d8a).

### 2.3 Giao diện (web): mô hình trước
- Chế độ AI **luôn gọi mô hình** (`AI_MODE = 'model'`): bỏ định tuyến từ khóa trước và bỏ neo hành động bằng từ khóa (`groundFx`). Bộ từ khóa chỉ còn (a) ô Command của chế độ thủ công, (b) **dự phòng** khi mô hình không dùng được (503, 504): hiện đề xuất từ khóa kèm thông báo rõ "AI không sẵn sàng, dùng bộ từ khóa".
- Giữ chặn cục bộ cho câu hỏi và yêu cầu ngoài khả năng và chặn tiêm lệnh (an toàn, không sinh hành động), nhưng **không** thay mô hình ở việc chọn hành động.
- Bảng đề xuất hiện `reason` từng bước và dòng "AI thấy": tóm tắt `report` (ví dụ "tối 1,8 stop · da tối hơn khung"). Vẫn chỉ áp khi bấm Apply, một bước Undo.

## 3. Đo chất lượng (bộ đo ngữ cảnh)
- `crates/edp-api/tests/data/ai_ctx_eval_dev.json` (14 ca) và `ai_ctx_eval_blind.json` (36 ca, **người viết mã không được đọc**; do trợ lý viết trước khi cài đặt, băm SHA-256 đầu `53ae923d05310e39`). Ca gồm báo cáo ảnh, thanh hiện tại, lệnh; kỳ vọng theo chiều thanh, vùng, hiệu ứng, `any` (một trong), `forbid`, `neutral`, `max_items`. Nhóm: mục tiêu, vấn đề, vùng, tâm trạng, hiệu ứng, tối thiểu, tiếng Việt có và không dấu, tường minh ngược báo cáo, trung bình (câu hỏi, ngoài khả năng, tiêm lệnh).
- Chạy mô hình thật qua `llm::run_chat` (test `ai_ctx_real.rs`), một lần cho cấu hình đóng băng trên bộ mù; so v3 (prompt cũ, cùng báo cáo trong chỗ nhãn có thể ánh xạ) và v4.
- Mục tiêu: v4 ≥ 80% trên bộ mù, mỗi nhóm ≥ 70%, nhóm trung bình 100% (không sửa gì), và **không thấp hơn v3**; báo cáo mọi ca sai.

## 4. Ngoài phạm vi
Mô hình thị giác (đọc điểm ảnh), vòng lặp tự kiểm bằng số đo sau khi áp, nhiều lượt hội thoại, CR-003 đám mây, đổi Recipe schema.

## 5. Rủi ro và giới hạn đã biết
Mô hình 4B có thể sai ở câu lạ; báo cáo ảnh đo bằng thống kê nên không biết nội dung (ví dụ bầu trời, thức ăn); ngưỡng nhãn là đề xuất; `people` tốn thêm một lần suy luận mặt nạ cho ảnh chưa đệm (CPU, vài giây ở bản release); thời gian chờ mỗi câu qua mô hình vẫn 7 đến 11 giây (d10d), nay mọi câu đều qua mô hình nên chậm hơn đường từ khóa cũ (66 ms).
