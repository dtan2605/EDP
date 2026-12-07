# CR-006 — Chỉnh hàng loạt xử lý riêng từng ảnh (theo chủ đề và câu yêu cầu), chủ đề thích ứng, AI hiểu ảnh

**Trạng thái: Approved theo yêu cầu trực tiếp của chủ dự án 2026-11-26** (nguyên văn bên dưới; chủ dự án dặn "thực hiện tuần tự các bước spec, plan và thực thi (tự duyệt), chỉ dừng khi có các vấn đề critical"). Baseline v0.12 cập nhật lên **v0.13**; **chủ dự án duyệt ở G5 ngày 2026-11-26 bằng câu "DUYỆT BRD+SRS v0.13" (DEC-041, SRC-023)** và chốt giới hạn lô khoảng 25 ảnh. Bản chụp: `srs-v0.13.md`, `brd-v0.13.md`, `diagrams-v0.13.md`.

Nguồn (SRC-022, nguyên văn): "sau khi thực hiện xong tiếp tục thực hiện giúp tôi lại quy trình điều chỉnh hàng loạt ảnh, trong đó cho phép nhập promt để chỉnh ảnh theo yêu cầu (phải thật sự là đọc ảnh sau đó phân tích tình trạng từng ảnh và xử lý trên từng ảnh để đưa ra được output đúng yêu cầu với mỗi bức ảnh chứ không phải là chỉ đọc 1 ảnh rồi đưa ra thông số sau đó áp cho toàn bộ), đồng thời hiện tại các theme có sẵn cũng là áp sẵn thông số, cập nhật giúp tôi là khi chọn thì phải dựa trên tình trạng ảnh, chất lượng hình ảnh đang đọc để chỉnh ảnh đầu ra theo đúng theme đó, chất lượng phải tốt. Đặc biệt là phần promt AI phải kĩ lưỡng đầu ra đúng theo yêu cầu chỉnh ảnh phải chất lượng chứ không phải là ăn theo từ khóa, phải là hiểu ngữ cảnh, hiểu hình ảnh, hiểu yêu cầu đâu vào và đưa đúng đầu ra".

## Thay đổi
1. **FR-041 (mới, Must) — Chỉnh hàng loạt xử lý riêng từng ảnh:** người dùng chọn nhiều ảnh trong Thư viện, chọn một chủ đề và/hoặc nhập một câu yêu cầu; hệ thống xử lý **từng ảnh độc lập**: phân tích tình trạng của chính ảnh đó (phơi sáng, tương phản, cân bằng trắng, cháy sáng/bít tối, bão hòa, da và nền nếu có người), áp chủ đề thích ứng (FR-010 mới) và hiểu câu yêu cầu với đặc điểm của ảnh đó (FR-043) để sinh Recipe riêng; không dùng thông số của một ảnh cho cả lô; lỗi của một ảnh không dừng ảnh khác (BR-010); hiển thị tiến độ tổng và từng ảnh. Thay vai trò của FR-011 (Rejected, CR-004).
2. **FR-042 (mới, Must) — Danh sách kết quả lô:** sau lô, hiển thị từng ảnh kết quả với chủ đề/câu đã dùng, phần "hệ thống đã hiểu và đã làm gì" của ảnh đó và dấu hiệu cần chú ý; mở ảnh để tinh chỉnh; chạy lại một ảnh; xuất cả lô. Thay vai trò của FR-013 (Rejected).
3. **FR-010 sửa (thêm AC):** chủ đề là **đích kết quả** chứ không phải bộ thông số cố định: AC-FR-010-03: Given hai ảnh khác tình trạng (ví dụ một ảnh tối, một ảnh sáng; một ảnh ám ấm, một ảnh ám lạnh) cùng một chủ đề, when Auto edit, then hai Recipe khác nhau và số đo của hai ảnh kết quả (độ sáng trung vị, tương phản, ấm lạnh, bão hòa) nằm trong khoảng đích của chủ đề.
4. **FR-043 (mới, Must) — Chỉnh theo câu yêu cầu dựa trên hiểu ảnh:** câu yêu cầu tự do (EN/VI) được hiểu cùng với **nội dung ảnh** (mô tả ảnh do mô hình thị giác cục bộ tạo, nếu spike S-16 đạt) và **số đo** của ảnh; mô hình đề xuất hành động; hệ thống render thử, đo lại và **kiểm kết quả có đạt yêu cầu** (ví dụ "da sáng hơn" thì độ sáng vùng da phải tăng), chưa đạt thì chỉnh thêm tối đa một vòng; hiển thị phần "đã hiểu" và lý do. Chạy cục bộ, không gửi ảnh ra ngoài (NFR-011).
5. **GOAL-007 (BRD, mới):** chỉnh hàng loạt theo chủ đề và câu yêu cầu, xử lý riêng từng ảnh, chất lượng đạt yêu cầu của từng ảnh.
6. **RISK-013 (BRD, mới):** thời gian và tài nguyên: mỗi ảnh cần giải mã (khoảng 13 s), mô hình thị giác và ngôn ngữ (chục giây), VRAM 4 GB dùng chung; chất lượng hiểu câu và ảnh của mô hình nhỏ có giới hạn.
7. **DEC-040:** chủ dự án yêu cầu CR-006 (thay một phần CR-004: đưa lại chỉnh hàng loạt nhưng xử lý riêng từng ảnh).

## Đánh giá tác động
- **Scope:** thêm lại hàng loạt (khác cách cũ), thêm AI hiểu ảnh; FR-011, FR-013 giữ `Rejected` (không tái sử dụng ID).
- **Architecture:** job lô gồm các job từng ảnh (đã có hàng đợi `auto_edit`); đổi câu yêu cầu thành Recipe **ở máy chủ** (hiện ở trình duyệt) để chạy không cần mở Editor; mô hình thị giác cục bộ (spike S-16: giấy phép NFR-016, VRAM, tốc độ); chủ đề có mục đích kết quả trong `theme.json` (phiên bản mới).
- **Security/Privacy:** không đổi nguyên tắc: mọi mô hình chạy cục bộ.
- **Testing:** bộ ảnh nhiều tình trạng (tối/sáng/ám màu/ngược sáng/có người/không người) đo khoảng đích theo chủ đề; bộ câu yêu cầu có đáp án kiểm bằng số đo trên ảnh kết quả (không chỉ đúng chiều thanh kéo); e2e lô.
- **Cost/Timeline:** nhiều lát (spike S-16, chủ đề thích ứng, AI máy chủ + vòng kiểm, lô + giao diện); thời gian lô tỷ lệ số ảnh (ước tính 30–60 s mỗi ảnh khi có mô hình, chưa đo).
- **Rủi ro còn lại:** mô hình thị giác 4 GB có thể không đủ tốt hoặc không có giấy phép phù hợp (khi đó FR-043 dùng số đo + mặt nạ thay mô tả ảnh, khai báo giới hạn); mô hình ngôn ngữ 4B hiểu sai câu lạ.

## Câu hỏi cho chủ dự án (không chặn thực thi)
1. (P0) Câu duyệt G5 cho v0.13: **đã duyệt 2026-11-26 ("DUYỆT BRD+SRS v0.13", DEC-041)**.
2. (P1) Giới hạn số ảnh mỗi lô: **chủ dự án trả lời 2026-11-26: tối đa khoảng 25 ảnh (DEC-041)**; thời gian khoảng 30–60 giây mỗi ảnh chưa được xác nhận riêng (số này chưa đo).
3. (P1) Nếu spike S-16 tìm được mô hình thị giác chạy được nhưng giấy phép có hạn chế "chỉ nghiên cứu, phi thương mại": có chấp nhận (dự án là nội bộ nghiên cứu, CR-001) không.
