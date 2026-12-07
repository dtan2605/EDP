# GĐ1d7c — Dò chủ đề có sẵn trước khi tạo mới, nút "+ Theme" ở Editor

Ngày 2026-11-20. Duyệt theo chỉ dẫn tự chủ (chủ dự án yêu cầu trực tiếp ba việc dưới đây). Nền: FR-023, FR-024, FR-038, UC-008, DEC-016, NFR-011; d7a (kho chủ đề cá nhân), d7b (tạo từ mô tả).

## 1. Yêu cầu của chủ dự án (nguyên văn 2026-11-20)

> gd1d7a bị lỗi The theme describer is not available on the server khi tôi nhập nắng chiều vàng ấm, ngoài ra cái tôi muốn là khi nhập như này hệ thống sẽ dò nếu có trùng với theme nào trong hệ thống thì dùng nếu không phải tạo một theme hoàn toàn mới với yêu cầu như tôi nhập, ngoài ra có nút + theme cho phép người dùng tự kéo thả thanh để thêm theme mới khi đang chỉnh ảnh nhé

## 2. Ba việc

| # | Việc | Quyết định |
|---|---|---|
| M1 | Lỗi "not available on the server" | **Nguyên nhân (đã xác định):** máy chủ thử theo hướng dẫn d7a không đặt `EDP_LLAMA_SERVER` và `EDP_LLM_MODEL` (chỉ hướng dẫn d7b có), nên `POST /v1/themes/generate` trả 503 `LLM_UNAVAILABLE` theo thiết kế tùy chọn (d7b L15). Sửa: (a) `tools/api/start_review_server.ps1` đặt đủ biến, dùng cho mọi lần duyệt; (b) thông báo lỗi nói rõ nguyên nhân và rằng chủ đề có sẵn vẫn dùng được; (c) M2 làm cho câu như "nắng chiều vàng ấm" không cần mô hình |
| M2 | Dò trước, tạo sau | `POST /v1/themes/match` (tất định, không mô hình, tức thì). Giao diện: bấm Generate thì **dò trước**; khớp thì hiện "khớp chủ đề «X»" với **Dùng chủ đề này** (chọn sẵn thẻ, chưa áp) và **Tạo chủ đề mới** (đi tiếp sang sinh bằng mô hình); không khớp thì sinh như d7b |
| M3 | Nút "+ Theme" | Nút ở thanh công cụ Editor (trước đây "Save as my theme", cùng hộp thoại, cùng hành vi d7a: lưu tone, màu, chi tiết đang kéo thành chủ đề cá nhân mới hoặc cập nhật chủ đề đang áp). Đổi nhãn thành "+ Theme" (VI "+ Chủ đề") kèm gợi ý; **không đổi hành vi lưu** |

## 3. Thuật toán dò (M2)

- Chuẩn hóa: chữ thường, bỏ dấu tiếng Việt (`intent::fold`), tách từ theo ký tự không chữ-số, bỏ từ đệm (danh sách ngắn EN và VI: "a", "the", "and", "with", "look", "style", "tông", "màu", "ảnh", …; không đưa `toi` và `do` vì trùng "tối" và "đỏ" sau khi bỏ dấu).
- Mỗi chủ đề có **tập từ**: từ của tên (EN và VI) và từ khóa. Chủ đề có sẵn: từ khóa ở `themes/theme-keywords.json` (đề xuất của trợ lý, chưa duyệt; sửa tệp là đủ, không đổi kết quả chỉnh ảnh). Chủ đề cá nhân: chỉ tên.
- **Khớp** khi tập từ của chủ đề giải thích **≥ 3/4** số từ có nghĩa của câu (nên câu có thêm ý lạ như "đen trắng, tương phản cao" không bị gán nhầm vào "Warm Film" chỉ vì có chữ "warm").
- Chọn theo thứ tự: số từ được giải thích, khớp đúng tên, chủ đề của người dùng thắng chủ đề có sẵn. **Hai ứng viên ngang nhau (cùng nhóm) thì không khớp** (không đoán).
- Câu chỉ có từ đệm: không khớp. Câu tiêm lệnh: dò vô hại (không đổi gì), sinh vẫn có lớp chặn của d7b.

## 4. API

`POST /v1/themes/match` `{description}` → `200 {match: null | {id, version, name{en,vi}, kind, covered, total}}`; 401 chưa đăng nhập; 422 `DESCRIPTION_INVALID` (cùng luật 1 đến 300 ký tự với `generate`). Không ghi nhật ký câu mô tả. Chủ đề cá nhân chỉ của chính người gọi.

## 5. Tiêu chí nghiệm thu

1. Test đơn vị `theme_match` (câu của chủ dự án "nắng chiều vàng ấm" khớp `warm-film` có dấu và không dấu; khớp theo tên; câu riêng, câu lẫn hai chiều, hai chủ đề ngang nhau, chỉ từ đệm đều không khớp; chủ đề cá nhân ưu tiên khi ngang; mọi chủ đề có sẵn đều có từ khóa) và test tích hợp (`/v1/themes/match` chạy khi chưa cấu hình mô hình; cô lập theo người dùng; 401; 422).
2. Vitest: khớp thì không gọi `generate`; "Use this theme" gọi `onUseExisting` và xóa ô; "Create a new theme instead" mới gọi `generate`; thông báo VI và lỗi `LLM_UNAVAILABLE` mới.
3. Hồi quy: `cargo test` của `edp-api` (lib, `themes`, `generate`), Vitest cả bộ, i18n EN = VI, e2e d7a (nút "+ Theme") và d7b chạy với RAW thật.
4. Chủ dự án duyệt bằng mắt: câu thật của họ khớp hợp lý hay khớp nhầm; nút "+ Theme" có dễ thấy.

## 6. Giới hạn đã biết

Từ khóa và ngưỡng 3/4 là đề xuất của trợ lý, chưa thử với câu thật của chủ dự án ngoài câu ví dụ; khớp từ vựng, không hiểu nghĩa (phủ định như "không ấm" thường không khớp vì chữ "không" không nằm trong tập từ, nhưng đó là hệ quả phụ, không phải xử lý phủ định); chủ đề cá nhân chỉ khớp theo tên; "+ Theme" không lưu phơi sáng, cân bằng trắng, vùng, LUT (quy tắc R3 của d7a).
