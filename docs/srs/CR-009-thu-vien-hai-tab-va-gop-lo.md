# CR-009 — Thư viện hai tab (Chỉnh ảnh / Tất cả ảnh) và gộp ảnh theo lô

**Trạng thái: Approved theo yêu cầu trực tiếp của chủ dự án 2026-12-04** (nguyên văn bên dưới; chủ dự án đang dặn "tự duyệt" từ 2026-11-20). Baseline v0.15 cập nhật lên **v0.16 nháp**; câu duyệt G5 ("DUYỆT BRD+SRS v0.16") chưa có (đưa vào Q-033, không chặn thực thi).

Nguồn (SRC-027, nguyên văn): "thêm thanh tab trên cùng với 2 tab — tab 'chỉnh ảnh' giữ quy trình 4 bước nhưng chỉ hiện 5 ảnh đang chỉnh gần nhất; tab thứ hai liệt kê tất cả ảnh, chia 'đang chỉnh' và 'chưa chỉnh'". Trả lời năm câu hỏi làm rõ cùng ngày: (1) tab "Chỉnh ảnh" gồm dải tải lên, 5 mục đang chỉnh gần nhất và liên kết sang tab thứ hai; (2) "ở tab 2 thì với tất cả các ảnh hiển thị thì với các batch chỉ hiện một ảnh đại diện và đánh số ảnh trong batch đó chứ không hiển thị từng ảnh ra, ngoài ra khi ở trong giao diện chỉnh chi tiết 1 ảnh trong batch thì cho phép trở lại giao diện batch đó để chọn ảnh khác trong batch nữa"; (3) gộp lô ở cả hai tab; (4) thanh tab chỉ hiện ở hai trang danh sách; (5) "đang chỉnh" theo Recipe, lô theo ảnh thành viên; sau khi tải ảnh mới, tab "Chỉnh ảnh" hiện dòng báo kèm liên kết sang tab "Tất cả ảnh".

## Thay đổi

1. **FR-045 (sửa, Must) — Thư viện hai tab và gộp ảnh theo lô:** Thư viện có thanh tab hai mục. Tab **Chỉnh ảnh** là bàn làm việc: dải tải RAW, tối đa 5 mục "đang chỉnh" gần nhất (mới chỉnh trước), liên kết sang tab thứ hai, và dòng báo khi có ảnh mới xử lý xong. Tab **Tất cả ảnh** chia hai nhóm **Đang chỉnh** (ảnh đã có Recipe, tức `revision ≥ 1`) và **Chưa chỉnh**, mỗi nhóm xếp mới nhất trước. Ở cả hai tab, các ảnh thuộc cùng một lô xử lý (FR-041) hiện **một thẻ đại diện kèm số ảnh của lô** thay vì từng ảnh; lô nằm ở nhóm "Đang chỉnh" khi có ít nhất một ảnh thành viên đã có Recipe. Bấm thẻ lô mở danh sách ảnh của lô (FR-042); bấm thẻ ảnh lẻ mở ảnh để chỉnh tiếp. Thanh tab chỉ hiện ở hai trang danh sách, không hiện trong Editor, màn chọn chủ đề, màn kết quả hay màn xuất.
2. **FR-042 (sửa nhẹ, Must) — Danh sách kết quả lô:** thêm khả năng **quay lại danh sách ảnh của lô** từ màn chi tiết một ảnh thuộc lô (Editor hoặc màn kết quả), để chọn ảnh khác trong cùng lô.
3. **DEC-048:** chủ dự án yêu cầu CR-009 và trả lời năm câu hỏi làm rõ (SRC-027).
4. **Danh sách chức năng:** dòng "Thư viện tiếp tục chỉnh sửa" cập nhật thành hai tab và gộp lô.

## Đánh giá tác động

- **Scope:** chỉ giao diện Thư viện và cách đọc danh sách ảnh; không thêm năng lực xử lý ảnh mới. Không đổi cách lưu Recipe, không đổi Editor, không đổi định dạng xuất.
- **Architecture:** để gộp lô đúng khi danh sách còn phân trang, máy chủ phải trả **mục danh sách đã gộp** (một mục là ảnh lẻ hoặc một lô có ảnh đại diện và tổng số ảnh) thay vì chỉ trả từng ảnh; đề xuất thêm một endpoint đọc chỉ-đọc `GET /v1/library` với hai nhóm và con trỏ riêng (chi tiết ở spec GĐ1d24). `GET /v1/images` giữ nguyên cho các nơi khác đang dùng (chọn nhiều ảnh để xuất, lô).
- **Security/Privacy:** không đổi; mọi truy vấn vẫn lọc theo người dùng đang đăng nhập (DEC-022), không lộ ảnh hay lô của người khác.
- **Testing:** test máy chủ cho gộp lô, thứ tự, con trỏ và lọc theo người dùng; Vitest cho thành phần tab và thẻ lô; Playwright thật cho hai tab, đếm ảnh trong lô, quay lại lô từ Editor; axe cho thanh tab.
- **Cost/Timeline:** một lát GĐ1d24 (máy chủ đọc + giao diện + tài liệu), không phụ thuộc mô hình hay GPU.
- **Rủi ro còn lại:** ảnh trong lô được chỉnh tay sau đó vẫn nằm dưới thẻ lô (theo lựa chọn của chủ dự án); ảnh thuộc nhiều lô thì tính theo lô mới nhất; lô rỗng sau khi xóa hết ảnh không hiện; chọn ảnh đại diện là đề xuất của trợ lý.

## Câu hỏi cho chủ dự án (không chặn thực thi)

1. (P0) Q-033: câu duyệt G5 cho v0.16 — "DUYỆT BRD+SRS v0.16".
2. (P2) Thẻ lô có cần hiện trạng thái lô (đang chạy, xong, có ảnh lỗi) và số ảnh lỗi không? Đề xuất: có, một dòng nhỏ.
