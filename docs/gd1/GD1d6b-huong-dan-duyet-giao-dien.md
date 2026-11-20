# GĐ1d6b — Hướng dẫn duyệt giao diện bằng mắt (tiêu chí 15)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **dễ dùng, quy trình rõ, màn hình có chủ đích** là việc cảm nhận, máy không chấm được. Các kiểm tra tự động (bàn phím, axe, tương phản, Chrome và Edge, mạng ra ngoài, CSP, xuất thật) đã chạy riêng, xem `GD1d6b-results.md`.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử (đừng dùng mật khẩu thật). **Hãy dùng vài ảnh RAW của bạn**, tốt nhất 2 đến 3 ảnh khác nhau (một ảnh có người, một ảnh không) để thấy chủ đề tác động thế nào. Ảnh chỉ xử lý trên máy này, không gửi đi đâu. Nhớ rằng **xem trước chậm** (xem phần dưới) và cần bộ nhớ ảo trống (đóng bớt Chrome nặng nếu có thể). **Xuất file cần GPU NVIDIA** của máy này.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. Nạp môi trường và đặt biến (cửa sổ này sẽ chạy máy chủ):
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6b\manual"
   $env:EDP_BIND = "127.0.0.1:18091"
   $env:EDP_WEB_DIR = "E:\Project\EDP\web\dist"
   $env:EDP_RAW_CLI = "E:\Project\EDP\target\release\edp-raw-cli.exe"
   $env:EDP_AUTO_CLI = "E:\Project\EDP\target\release\edp-auto.exe"
   $env:EDP_MODEL_DIR = "E:\Project\EDP\models"
   $env:EDP_MAX_DECODE_JOBS = "1"
   ```
2. Tạo quản trị (gõ mật khẩu hai lần):
   ```powershell
   target\debug\edp-api.exe create-admin --email ban@example.com
   ```
3. Chạy máy chủ (để cửa sổ mở):
   ```powershell
   target\debug\edp-api.exe serve
   ```
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18091/`, đăng nhập bằng tài khoản vừa tạo.

Chưa có HTTPS: chỉ mở bằng `127.0.0.1` trên chính máy này.

## 2. Đi hết quy trình (làm lần lượt)

**① Tải ảnh.** Tải 2 đến 3 ảnh RAW. Khi một ảnh `Ready`, thẻ ảnh có nút **Open**. Để ý: thanh quy trình ở trên cùng nói rõ ②③④ chưa mở vì sao ("Open a photo first").

**② Chọn chủ đề.** Bấm **Open** ở một ảnh.
- Có **5 thẻ chủ đề**, mỗi thẻ sẽ hiện ảnh của bạn theo chủ đề đó. **Chúng hiện dần, mỗi thẻ mất khoảng 9 giây** (cả năm khoảng nửa phút): bạn thấy chữ chờ "Rendering preview…" đã đủ rõ chưa, có sốt ruột không, có biết là nên đợi không?
- Bản xem trước chỉ **gần đúng** (câu giải thích ở trên đầu trang). Bạn có hiểu ý đó không?
- Chọn một thẻ (bằng chuột, rồi thử bằng phím cách), bấm **Apply theme**. Mất khoảng 10 đến 25 giây: thanh trạng thái có đủ rõ không? Xong thì tự sang bước ③.

**③ Xem kết quả.**
- Ảnh lớn lần đầu mất khoảng **nửa phút** (có ảnh nhỏ làm tạm kèm chữ chờ). Có chấp nhận được không?
- Thử nút **Before / After**: so sánh có dễ không? Ảnh "Before" là ảnh chưa chọn chủ đề nhưng đã chỉnh sáng tự động.
- Bấm **Change theme**, chọn chủ đề khác, áp: ảnh có đổi không, bạn có thấy sự khác nhau giữa các chủ đề không?
- Đọc phần "chủ đề, version, revision" bên phải: có hữu ích hay thừa không?

**④ Xuất.** Bấm **Export** (ở bước ③ hoặc trên thanh quy trình).
- Thử mặc định (JPEG, sRGB) rồi bấm **Export**, đợi, bấm **Download** và mở tệp tải về.
- Thử đổi định dạng sang **TIFF 16-bit**: ô không gian màu có đổi hợp lý không? Chọn **WebP**: ô chất lượng xuất hiện chưa? Nhập chất lượng sai (ví dụ 500): thông báo có dễ hiểu không?
- Bật **.cube kèm ảnh nền**: chú thích có dễ hiểu không?
- Về Thư viện, **chọn 2 ảnh** (một ảnh chưa áp chủ đề), bấm **Export (2)**: ảnh chưa có chủ đề có bị loại và nói rõ lý do không? Có đường tắt "Choose theme" không?

**Ngôn ngữ.** Bấm **VI**: các màn hình mới có đổi hết không? Câu tiếng Việt nào chưa tự nhiên? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

**Cảm giác chung.** Quy trình ①→④ có tự nhiên không, có chỗ nào bạn **bối rối, không biết bấm gì, hoặc lẫn lộn**? Màn nào quá đông chữ?

**Bàn phím (tùy chọn).** Bấm Tab ở màn chọn chủ đề và màn xuất: thứ tự có hợp lý không, vòng viền focus có thấy rõ không?

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử** (xóa cả ảnh RAW đã tải lên thư mục thử). **Bắt buộc dừng**, vì máy chủ còn chạy sẽ chặn build sau này:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6b\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): chỗ nào dễ dùng, chỗ nào khó hoặc lẫn lộn, **thời gian chờ xem trước (9 giây mỗi thẻ, nửa phút ảnh lớn) có chấp nhận được không**, chữ tiếng Việt nào chưa tự nhiên, màu nào muốn đổi. Cuối cùng chọn một: **duyệt** (PASS), **duyệt có điều kiện** (nêu điều kiện, tôi khai báo vào giới hạn), hoặc **chưa đạt** (nêu cần sửa gì).

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 15 PASS, đóng GĐ1d6b |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn, đóng GĐ1d6b |
| Chờ xem trước quá lâu | mở lại quyết định (spec mục 3 điểm 6): các phương án đã đo ở `docs/spikes/S-9-results.md` (bỏ khử nhiễu ở xem trước: 0,8 giây và 3,3 giây, gần ảnh cuối hơn; hoặc render GPU qua tiến trình con, chưa đo); đổi không cần đổi API |
| Chưa đạt, hoặc muốn đổi màu, chữ, bố cục | chỉnh theo yêu cầu (thay đổi hệ thiết kế do chủ dự án quyết, không cần Change Request), chạy lại bộ kiểm tự động rồi mời bạn xem lại |
