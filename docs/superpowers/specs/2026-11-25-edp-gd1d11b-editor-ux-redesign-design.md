# GĐ1d11b — thiết kế lại bố cục Editor theo hành vi người dùng (thiết kế)

Ngày: 2026-11-25. Theo yêu cầu trực tiếp của chủ dự án (2026-11-25): "cải thiện lại giao diện sắp xếp các công cụ hợp lý, hiện tại khá nhỏ và bừa khiến tôi khó hiểu; dùng skill ui-ux-pro-max và tham khảo các giao diện trên internet; thiết kế theo tâm lý khách hàng và hành vi sử dụng sao cho tối ưu, dễ hiểu, đơn giản, dễ làm nhất". Dẫn: UIR trong SRS, [docs/ux/ui-ux.md](../../ux/ui-ux.md), spec d6a mục 4 (nền tối xám trung tính, một màu nhấn), DEC-009 (EN và VI). Không đổi Rust, API, Recipe schema, engine.

## 1. Chẩn đoán giao diện hiện tại (đọc từ mã; ảnh chụp đối chiếu ở `target\review\g1d11\shots\before-*.png`)

1. **Khung ảnh nhỏ, bị bao quanh bởi vỏ trang**: cột nội dung tối đa 1400 px (`components.css:103`), phía trên có đầu trang, thanh quy trình 4 bước, thanh công cụ rồi mới tới ảnh; khung ảnh cao `calc(100vh − 240px)` nên trên màn 1080p ảnh chỉ chiếm phần giữa, bảng bên phải rộng 320 px.
2. **Một cột dài trộn mọi thứ** (`EditorWorkspace.tsx`, `<aside class="editor-panel">`): công tắc chế độ, tên chủ đề, ô Command hoặc bảng AI, bộ chọn vùng, rồi các nhóm thanh (Basic, Tone, Color, Color grading, HSL, Detail, Effects) và Lịch sử, tất cả trong cột cuộn 320 px. Người dùng phải nhớ vị trí, không biết "việc gì làm ở đâu".
3. **Phân cấp ngược**: cách mạnh nhất để có kết quả (AI/lệnh, chủ đề) nằm trong cột nhỏ, các thanh chuyên sâu (đường cong, HSL, grading) cùng cấp với thanh cơ bản; chữ phụ 14 px, nhiều mục không có nhãn trạng thái.
4. **Hai khái niệm "vùng" lẫn vào bảng thanh**: chọn phạm vi (Toàn ảnh, Da, Nền...) làm bảng đổi hẳn nội dung mà không báo rõ "đang sửa vùng nào".

## 2. Nguyên tắc (từ skill và tài liệu công khai)

- Skill `ui-ux-pro-max` (đã chạy `search.py`; kết quả hệ thống thiết kế đề xuất kiểu Minimalism/Swiss cho công cụ chuyên nghiệp, nền tối, Inter, mật độ vừa; mục "Avoid": trang trí thừa). Ưu tiên của skill: (1) khả năng truy cập (tương phản 4,5:1, bàn phím, vòng tiêu điểm), (2) chạm và tương tác (đích ≥ 44 px ở màn cảm ứng, phản hồi), (4) nhất quán, (5) bố cục, (9) điều hướng dự đoán được.
- **Hiển thị dần (progressive disclosure)** ([NN/g](https://www.nngroup.com/articles/progressive-disclosure/), [IxDF](https://ixdf.org/literature/topics/progressive-disclosure)): ban đầu chỉ cho thấy vài lựa chọn quan trọng nhất, công cụ nâng cao ẩn sau một bước; Adobe khuyên chỉnh nhỏ, nhẹ tay cho người mới ([Adobe Express](https://www.adobe.com/express/learn/blog/photo-editing-for-beginners)).
- **Mẫu của Lightroom** ([Develop module](https://helpx.adobe.com/lightroom-classic/desktop/process-and-develop-photos/develop-module-tools.html)): ảnh ở giữa, bảng chỉnh bên phải chia nhóm có tiêu đề thu gọn được; bảng Basic (cân bằng trắng, tông, màu) luôn ở đầu; phiên bản di động xếp công cụ thành các thẻ ngang. Từ các app chỉnh ảnh phổ thông (Photoshop Express, Canva, Luminar): **công cụ tự động/AI ở vị trí nổi nhất**, chỉnh tay là bước sau.
- Tâm lý người dùng: không ai nghĩ "tôi cần thanh Highlights"; họ nghĩ "ảnh tối quá", "muốn đẹp hơn", "sửa riêng khuôn mặt", "thêm hiệu ứng". Bố cục phải trả lời câu hỏi **"tôi muốn làm gì?"** trước, rồi mới đến "thanh nào".

## 3. Thiết kế

### 3.1 Khung toàn màn hình khi sửa ảnh
Bước ③ (Editor) chiếm **cả khung nhìn** (không còn đầu trang và thanh quy trình chiếm chỗ; thanh quy trình thu thành một dải mảnh hoặc nút "Về thư viện / bước trước"). Ba vùng:
```
┌ thanh trên: ← Library · tên ảnh · [Before|After] · Undo Redo · lưu "Saved r12" · [Export] ┐
├─────────────────────────────────────────────────────────────┬──────────────────────────────┤
│                                                             │ ┌ thẻ: Ask AI │ Adjust │ Regions │ Effects │ History ┐
│                   ẢNH (lớn, nền tối)                        │ │  nội dung của thẻ đang chọn (cuộn riêng)             │
│                                                             │ │                                                       │
│   [− 100% + Fit]  (thanh phóng nổi, góc dưới trái)          │ │                                                       │
│   ┌ Ask AI: "What do you want to change?"  [→] ┐ chip gợi ý │ └───────────────────────────────────────────────────────┘
└─────────────────────────────────────────────────────────────┴──────────────────────────────┘
```
- Bảng phải rộng **380 px** (≥ 1280 px), 340 px ở 1024; dưới 1024 px bảng thành ngăn kéo dưới ảnh với cùng các thẻ.
- Chữ nội dung 15–16 px, nhãn thanh 14 px đậm vừa, giá trị số 14 px; hàng thanh cao ≥ 40 px, nút ≥ 40 px (44 px ở màn cảm ứng); vòng tiêu điểm rõ.

### 3.2 Năm thẻ (trả lời "tôi muốn làm gì?")
1. **Ask AI** (mặc định khi mở): ô nhập lớn (cũng nổi ở dưới ảnh), chế độ chuyển Chỉnh tay ↔ AI vẫn có nhưng là hai thẻ rõ ràng; dưới ô là **gợi ý một chạm** ("Brighten", "Warmer", "Make skin glow", "Blur background", "Cinematic"...) hiện theo báo cáo ảnh (sai lệch lớn thì gợi ý tương ứng); đề xuất hiện thành danh sách việc sẽ làm kèm lý do, nút Apply (một bước Undo). Chủ đề hiện tại hiện thành một dòng "Theme: X · Change" ở đầu thẻ.
2. **Adjust**: nhóm **Essentials** luôn mở (Exposure, Contrast, Highlights, Shadows, Temp, Vibrance, Saturation); các nhóm nâng cao đóng sẵn và có tiêu đề "More": Tone curve, Color mixer (HSL), Color grading, Detail (clarity, sharpen, noise). Nhớ trạng thái mở/đóng (đã có `useGroupState`); chấm "có thay đổi" ở nhóm đóng; nút Reset nhóm.
3. **Regions**: bộ chọn vùng (Whole, Skin, Background, Person, Clothes, + New area) là **thẻ chọn lớn có biểu tượng**, vùng đang sửa có nhãn nổi trên ảnh ("Editing: Skin"); bảng thanh của vùng, cọ (Smart, Sensitivity, Feather, Expand, Invert) nằm dưới.
4. **Effects**: lưới mẫu (10 + 10 mẫu) theo nhóm "Light" và "Look" với ảnh nhỏ minh họa bằng biểu tượng; chọn một mẫu thì thẻ hiệu ứng (đĩa màu, thanh) hiện ngay bên dưới.
5. **History**: lịch sử revision và khôi phục (đã có).
Lệnh câu chữ (từ khóa) của chế độ thủ công đi vào thẻ **Adjust** (ô "Quick command" ở đầu) và chỉ là dự phòng; ô Ask AI ở thẻ 1 là cách chính.

### 3.3 Hành vi
- **Mở Editor**: thẻ Ask AI, ảnh đã vừa khung; không có việc nào ép buộc.
- **Phím tắt** có sẵn giữ nguyên (`\` Before, `+ - 0 1`, Ctrl+Z); thêm `1`–`5` chuyển thẻ? (không thêm, tránh xung đột với zoom `1`); dùng `Alt+1..5`.
- **Trạng thái rõ ràng**: một dải trạng thái nhỏ trên ảnh nói "Editing: Whole photo / Skin" và "Saved · revision N"; Before/After là nút bật trên thanh trên (hiện đang là phím và nút khó thấy).
- Gợi ý khi chưa chỉnh gì: thẻ Adjust có dòng "Start with Essentials. Everything else is under More."
- Không động đến: Recipe, engine, API; mọi bản dịch EN và VI thêm khóa mới (`editor.tab.*`, `editor.quick.*`).

### 3.4 Phi chức năng và tiêu chí kiểm
Chuẩn: axe 0 lỗi nghiêm trọng ở các thẻ; điều hướng bàn phím (thẻ dạng `tablist` với mũi tên, `Alt+1..5`); tương phản ≥ 4,5:1 (đã có công cụ `tools/web/check_contrast.cjs`); không cuộn ngang ở 1024, 1280, 1440, 1920 px; khung ảnh chiếm ≥ 60% diện tích khung nhìn ở 1440×900 (đo bằng e2e); mọi e2e chức năng cũ vẫn đạt (chỉ sửa cách tới điều khiển, không sửa khẳng định); Vitest cho logic thẻ và gợi ý; ảnh chụp trước/sau lưu `target\review\g1d11\shots`.

## 4. Ngoài phạm vi
Cảm ứng chuyên sâu (kéo ngăn kéo, cử chỉ hai ngón), tùy biến bố cục (kéo thả bảng), giao diện sáng, các màn Thư viện và Chủ đề (chỉ cần thanh quy trình hoạt động bình thường), đổi biểu tượng thương hiệu.

## 5. Rủi ro
Đổi bố cục làm hỏng e2e (nhiều bài truy cập điều khiển trực tiếp): chấp nhận sửa cách điều hướng trong test, không sửa khẳng định; màu, cỡ chữ, bước bố cục là **đề xuất của trợ lý**, chưa thử với người dùng thật; chưa có nghiên cứu người dùng ngoài tài liệu công khai.
