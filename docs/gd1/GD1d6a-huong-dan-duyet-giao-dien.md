# GĐ1d6a — Hướng dẫn duyệt giao diện bằng mắt (tiêu chí 14)

Dành cho chủ dự án. Chỉ bạn làm được bước này: kiểm tra có **dễ dùng, quy trình rõ, bố cục có chủ ý** hay không là việc cảm nhận, máy không chấm được. Toàn bộ kiểm tra tự động (bàn phím, axe, tương phản, Chrome và Edge, mạng ra ngoài, CSP) đã chạy riêng và nằm ở `GD1d6a-results.md`.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử (đừng dùng mật khẩu thật). **Dùng vài ảnh RAW của bạn nếu muốn** (ảnh chỉ xử lý trên máy này, không gửi đi đâu); nhớ rằng giải mã mỗi ảnh mất khoảng 3 đến 22 giây và cần bộ nhớ ảo trống (đóng bớt Chrome nặng nếu có thể).

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. Nạp môi trường và đặt biến (cửa sổ này sẽ chạy máy chủ):
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6a\manual"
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
4. Mở **Chrome** (rồi lặp lại các mục 2 và 3 trên **Edge** nếu muốn) tại `http://127.0.0.1:18091/`.

Chưa có HTTPS: chỉ mở bằng `127.0.0.1` trên chính máy này.

## 2. Việc cần làm và để ý

**Đăng nhập (màn đầu tiên)**
- Nhập sai mật khẩu một lần: thông báo có dễ hiểu không, ô mật khẩu có được xóa không.
- Đăng nhập đúng bằng tài khoản vừa tạo.

**Thư viện**
- Màn có trống không? Câu hướng dẫn "chưa có ảnh" có chỉ cho bạn việc cần làm kế tiếp không?
- Kéo-thả vài ảnh RAW vào vùng tải lên (hoặc bấm chọn tệp). Thêm một tệp không phải RAW (ví dụ `.txt`) cùng lúc. Xem: tiến độ từng tệp, tệp sai bị báo riêng và các tệp khác vẫn nhận, trạng thái từng ảnh (chữ và biểu tượng), thumbnail hiện khi xong.
- Chọn một vài ảnh, bấm **Delete**: hộp xác nhận có nói rõ hậu quả không, nút nào đang được chọn sẵn (phải là Hủy)? Thử cả hai lựa chọn.
- Tắt máy chủ (Ctrl+C) trong lúc đang ở Thư viện, đợi vài giây: có biểu ngữ báo mất kết nối không? Bật lại máy chủ: có tự hồi phục không?

**Thanh quy trình 4 bước (trên cùng)**
- Bạn có hiểu ngay mình đang ở bước nào và còn những bước nào sắp có không?
- Ba bước sau mờ và ghi "Coming soon": có gây hiểu nhầm là bấm được không?

**Ngôn ngữ**
- Bấm **VI** rồi **EN**: toàn bộ chữ có đổi? Câu tiếng Việt có tự nhiên không (bản dịch do trợ lý viết, **cần bạn đọc**)? Đăng xuất rồi đăng nhập lại: ngôn ngữ có còn nguyên?

**Cảm giác chung**
- Nền xám trung tính, một màu nhấn xanh: có dễ nhìn, có đủ tương phản, có ngả màu ảnh không?
- Chữ có đủ lớn, khoảng cách các nút có thoải mái không? Cửa sổ thu hẹp (kéo cho khoảng 1024 px) có còn dùng được không?
- Có chỗ nào bạn **bối rối**, **không biết bấm gì**, hoặc **lẫn lộn** giữa các việc không?

**Bàn phím (tùy chọn, 2 phút)**
- Bấm Tab liên tục: vòng viền khi chọn có thấy rõ không, thứ tự có hợp lý không? Mở hộp xác nhận xóa rồi bấm Esc.

5. Dừng máy chủ (Ctrl+C), rồi xóa dữ liệu thử (xóa cả ảnh RAW đã tải lên thư mục thử):
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6a\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi sẽ ghi nguyên văn): chỗ nào dễ dùng, chỗ nào khó hoặc lẫn lộn, chữ tiếng Việt nào chưa tự nhiên, màu nào muốn đổi. Cuối cùng chọn một: **duyệt** (PASS), **duyệt có điều kiện** (nêu điều kiện, tôi khai báo vào giới hạn), hoặc **chưa đạt** (nêu cần sửa gì).

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 14 PASS, đóng GĐ1d6a |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn, đóng GĐ1d6a |
| Chưa đạt, hoặc muốn đổi màu, chữ, bố cục | chỉnh theo yêu cầu (đây là thay đổi hệ thiết kế do chủ dự án quyết, không cần Change Request), chạy lại bộ kiểm tự động (tương phản, axe, e2e) rồi mời bạn xem lại |
