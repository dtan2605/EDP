# GĐ1d11b — thiết kế lại bố cục Editor: kết quả

Ngày: 2026-11-25. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).** Spec: [2026-11-25-edp-gd1d11b-editor-ux-redesign-design.md](../superpowers/specs/2026-11-25-edp-gd1d11b-editor-ux-redesign-design.md); plan: [2026-11-25-edp-gd1d11b-editor-ux-redesign.md](../superpowers/plans/2026-11-25-edp-gd1d11b-editor-ux-redesign.md); hướng dẫn duyệt: [GD1d11-huong-dan-duyet-ai-va-giao-dien.md](GD1d11-huong-dan-duyet-ai-va-giao-dien.md). Yêu cầu của chủ dự án (2026-11-25): giao diện sắp xếp công cụ "nhỏ và bừa, khó hiểu"; dùng skill ui-ux-pro-max và tham khảo giao diện trên internet để thiết kế theo tâm lý và hành vi người dùng, tối ưu, dễ hiểu, đơn giản.

## Chẩn đoán trước khi sửa (đọc từ mã và ảnh chụp)

Khung ảnh nhỏ (vỏ trang, thanh quy trình, thanh công cụ chiếm chỗ; bảng bên phải 320 px), một cột dài trộn công tắc chế độ, lệnh, vùng, 7 nhóm thanh, lịch sử; công cụ mạnh (AI, chủ đề) nằm trong cột nhỏ, thanh nâng cao cùng cấp với thanh cơ bản. Tài liệu tham khảo công khai: hiển thị dần ([NN/g](https://www.nngroup.com/articles/progressive-disclosure/)), mẫu Develop của [Lightroom](https://helpx.adobe.com/lightroom-classic/desktop/process-and-develop-photos/develop-module-tools.html), kết quả `search.py` của skill (Minimalism/Swiss cho công cụ chuyên nghiệp, nền tối, Inter). Không có nghiên cứu người dùng thật.

## Đã làm (chỉ `web/`; không đổi Rust, API, Recipe, engine)

- **Editor toàn màn hình**: vỏ trang gọn (header 48 px, thanh công cụ một hàng 40 px); khung ảnh lớn; bảng phải 360 px (≥ 1280 px). Trang không cuộn.
- **5 thẻ theo việc muốn làm** (`InspectorTabs`: tablist, mũi tên, Home/End, `Alt+1..5`, nhớ thẻ cuối): **Ask AI** (dòng chủ đề + Change theme + "+ Theme", ô nhập, chip gợi ý, đề xuất kèm lý do), **Adjust** (thanh cơ bản; nâng cao dưới "More"; "Quick command" từ khóa thu gọn), **Regions** (thẻ lớn có biểu tượng), **Effects** (lưới 20 mẫu nhóm Light và Look), **History**. Bỏ công tắc chế độ (AI là mặc định; từ khóa thành dự phòng và "Quick command").
- Ô nhập AI nổi dưới ảnh chỉ hiện khi đang ở thẻ khác Ask AI (một hàng, không chip); chip gợi ý ở thẻ Ask AI; chip "Editing: <vùng>" trên ảnh; nút Before/Undo/Redo/Reset/Export trên thanh trên.
- Bản dịch EN và VI cùng lúc (khoảng 25 khóa mới).

## Số đo và kiểm chứng

- Ảnh chụp bằng Playwright thật (Chrome): **không cuộn ngang hay dọc** ở 1920, 1440, 1280, 1024 px; khung ảnh chiếm **71% / 63% / 58% / 54%** khung nhìn (bản đầu: 59% ở 1440; 0,53 ở 1280; 0,46 ở 1024). Ảnh: `target\review\g1d11\shots\after3-*.png`. Mục tiêu "≥ 60% ở 1440" đạt; mục tiêu mềm "≥ 56% ở 1024" chưa đạt (54%).
- Vitest **672** đạt (40 tệp), `tsc` sạch, `vite build` sạch; JS 543887 byte; i18n đối xứng EN/VI.
- **e2e Playwright thật (Chrome và Edge, RAW thật, `-RawCount 3`): lần chạy đầy đủ 84 bài (1,5 giờ): 76 đạt, 8 hỏng**; cả 8 là test lỗi thời do bố cục hoặc chuỗi hiển thị đổi, không phải lỗi chức năng: (a) `d6c1` chỉnh thanh Exposure/Temperature khi đang ở thẻ khác Adjust; (b) `d6b` tìm `.facts` (dòng chủ đề đã chuyển vào thẻ Ask AI); (c) `d10d` regex `red|orange` khớp chữ "reduce" trong lời chẩn đoán của mô hình, và chờ 10 giây cho câu nay qua mô hình. Đã sửa các test (chỉ cách điều hướng/định vị và hai điều kiện lỗi thời, không đổi khẳng định số đo) rồi chạy lại: 8/8 đạt. Tổng hiệu quả: 84/84 đạt qua các lượt chạy; **không phải một lượt chạy liền mạch sau sửa cuối**.
- Axe: các bài axe sẵn có (thẻ hiệu ứng, kết quả) đạt; chưa chạy axe riêng cho cả 5 thẻ.

## Giới hạn và việc mở

- Không có nghiên cứu người dùng; màu, cỡ chữ, tên thẻ, thứ tự thẻ, chip gợi ý, kích thước là **đề xuất của trợ lý**. Chip gợi ý là danh sách cố định (một quy tắc theo phơi sáng), chưa dùng báo cáo ảnh.
- Nút "+ Add effect" giữ lại ở đầu thẻ Effects (cho test) dù lưới đã hiện sẵn; có thể bỏ.
- Chưa chạy `check_contrast.cjs` cho bố cục mới (màu không đổi), chưa thử cảm ứng, Firefox, trình đọc màn hình thật; dưới 1024 px bảng thành khối dưới ảnh và trang cuộn.
- Thanh quy trình ① đến ④ vẫn ở header (hai hàng header + thanh công cụ), chưa gộp thành một thanh.
- Màn Thư viện và chọn chủ đề giữ nguyên.
