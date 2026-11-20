# GĐ1d6c2a — Hướng dẫn duyệt HSL và Chi tiết bằng mắt (tiêu chí 15)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **chỉnh màu theo dải có tự nhiên không, kéo Chi tiết có thấy hiệu ứng và có mượt không, bảng điều khiển dài hơn có rối không** là việc cảm nhận, máy không chấm được. Các kiểm tra tự động (chọn dải bằng bàn phím, lưu đúng trường Recipe, độ khớp với ảnh máy chủ khi có chỉnh tay, ảnh không đổi cỡ khi kéo, axe, bố cục, Chrome và Edge) đã chạy riêng, xem `GD1d6c2a-results.md`.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử (đừng dùng mật khẩu thật). **Hãy dùng 2 ảnh RAW của bạn**: một ảnh có người (để thấy dải Cam và Đỏ tác động lên da), một ảnh phong cảnh có nhiều xanh lá và xanh dương. Ảnh chỉ xử lý trên máy này, không gửi đi đâu. Editor cần Chrome hoặc Edge có WebGPU.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Trước hết dừng mọi `edp-api.exe` đang chạy** (Ctrl+C ở cửa sổ của nó), vì máy chủ cũ còn chạy sẽ chặn build. Giao diện đã được dựng lại sẵn ở `web\dist`.
2. Nạp môi trường và đặt biến (cửa sổ này sẽ chạy máy chủ):
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c2a\manual"
   $env:EDP_BIND = "127.0.0.1:18093"
   $env:EDP_WEB_DIR = "E:\Project\EDP\web\dist"
   $env:EDP_RAW_CLI = "E:\Project\EDP\target\release\edp-raw-cli.exe"
   $env:EDP_AUTO_CLI = "E:\Project\EDP\target\release\edp-auto.exe"
   $env:EDP_MODEL_DIR = "E:\Project\EDP\models"
   $env:EDP_MAX_DECODE_JOBS = "1"
   ```
3. Tạo quản trị (gõ mật khẩu hai lần), rồi chạy máy chủ (để cửa sổ mở):
   ```powershell
   target\debug\edp-api.exe create-admin --email ban@example.com
   target\debug\edp-api.exe serve
   ```
   Nếu `target\debug\edp-api.exe` chưa có, build lại: `cargo build -j 1 -p edp-api --bin edp-api`.
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18093/`, đăng nhập. Chưa có HTTPS: chỉ mở bằng `127.0.0.1`.

## 2. Đi hết HSL và Chi tiết (làm lần lượt)

**Chuẩn bị.** Tải 2 ảnh RAW, mở từng ảnh, chọn chủ đề, **Apply theme**, sang bước ③ (Editor như d6c1).

**Nhóm thu gọn.** Bảng bên phải có 5 nhóm: Basic, Tone, Color (mở sẵn), **HSL** và **Detail** (đóng sẵn).
- Bấm tiêu đề để mở hay đóng; thử cả Enter hoặc Space khi tiêu đề đang được chọn bằng Tab.
- Tải lại trang (F5): các nhóm có còn mở hay đóng đúng như bạn để không?
- Có **chấm nhỏ** cạnh tên nhóm khi nhóm có giá trị khác mặc định không? Chấm có hữu ích khi nhóm đang đóng không, hay gây rối?
- Bảng dài hơn d6c1: cuộn có dễ không, bạn có bị "lạc" không?

**HSL.** Mở nhóm **HSL**.
- Hàng 8 ô màu: bấm một ô (hoặc dùng mũi tên trái phải): chọn dải nào có rõ không (tên dải hiện bằng chữ bên dưới)? Màu ô có dễ nhận ra không?
- Ảnh có người: chọn **Orange**, kéo **saturation** lên và xuống: da đổi thế nào? Chọn **Red** hoặc **Yellow**: có khác không? Kéo **hue** nhẹ: màu có xê dịch tự nhiên không, hay bị "bẩn"?
- Ảnh phong cảnh: chọn **Green** rồi **Blue**, kéo saturation và luminance: bầu trời và cây có đổi đúng dải không?
- Ô màu của dải đã chỉnh có **dấu chấm** không? Nhấp đúp một thanh: về 0?
- **Undo / Redo** có áp dụng cho chỉnh HSL không? **Before** (hoặc giữ `\`) có cho thấy ảnh gốc không?

**Chi tiết.** Mở nhóm **Detail**.
- **Clarity**: kéo lên xuống: ảnh có "rõ khối" hơn không? Thấy hiệu ứng **ngay khi đang kéo** chứ?
- **Sharpen**: Amount, Radius, Masking: kéo Amount lên cao rồi kéo Radius: có thấy khác biệt khi đang kéo không? Nhấp đúp **Radius**: về 1,0?
- **Noise reduction**: Luminance và Color: kéo lên cao: ảnh có mịn hơn, có thấy thay đổi khi đang kéo không? Khử nhiễu **chậm hơn** các thanh khác (khoảng 50 ms mỗi khung): bạn có thấy khó chịu không?
- Bấm zoom **100%** để xem kỹ hạt: hiệu ứng rõ hơn không?
- Có ghi chú nhỏ "xem trước chỉ gần đúng ở kích thước đầy đủ": bạn có hiểu ý không? So thử: chỉnh mạnh clarity và khử nhiễu, **Export** JPEG nguyên độ phân giải, mở tệp tải về cạnh Editor: hạt, độ rõ có **giống đại khái** không, hay khác nhiều?

**Cảm giác chung.** Kéo các thanh **HSL và Chi tiết có mượt** không, ảnh có **đứng yên về kích thước** không? Chỗ nào bạn **bối rối, không biết bấm gì, hoặc lẫn lộn**? Có thanh nào bước nhảy quá thô hoặc quá mịn?

**Lỗi bạn đã báo: Undo với Lịch sử rồi kéo thanh không đổi ảnh (đã sửa theo nguyên nhân khả dĩ nhất, cần bạn thử lại đúng thao tác cũ).**
- Chỉnh vài thanh, bấm **Undo** vài lần, mở **History**, thử **Restore** một mục, rồi kéo các thanh khác nhau: ảnh có luôn đổi theo không?
- Bấm **Before** (nút sáng lên, ảnh gốc hiện kèm nhãn "Showing the original photo"), rồi **kéo một thanh bất kỳ**: nút Before có tự tắt và ảnh đã chỉnh hiện lại không?
- Giữ phím `\` để xem ảnh gốc: nhả ra thì về ảnh đã chỉnh; thử đổi sang cửa sổ khác khi đang giữ `\` rồi quay lại: ảnh gốc có bị kẹt không?
- **Nếu lỗi vẫn xảy ra:** nhìn nút **Before** có đang sáng không; thử **F5** (tải lại trang) xem có hết không; có thấy dòng cảnh báo vàng "The preview is taking too long to draw" không; mở console (F12) tìm dòng `[editor] lần render chạy quá ...`. Báo cho tôi những điều này, đó là bằng chứng để điều tra tiếp.

**Ngôn ngữ.** Bấm **VI**: các nhóm mới đổi hết không? Tên dải màu (Đỏ, Cam, Vàng, Xanh lá, Xanh ngọc, Xanh dương, Tím, Magenta) và nhãn "Cường độ", "Bán kính", "Chỉ làm nét cạnh", "Giảm nhiễu" có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử** (xóa cả ảnh RAW đã tải lên thư mục thử). **Bắt buộc dừng**, vì máy chủ còn chạy sẽ chặn build sau này:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c2a\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): HSL chỉnh có tự nhiên không, Chi tiết có thấy hiệu ứng và có mượt không, bảng điều khiển có rối không, chữ tiếng Việt nào chưa tự nhiên, màu ô, bước thanh hay thứ tự nhóm nào muốn đổi. Cuối cùng chọn một: **duyệt** (PASS), **duyệt có điều kiện** (nêu điều kiện, tôi khai báo vào giới hạn), hoặc **chưa đạt** (nêu cần sửa gì).

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 15 PASS, đóng GĐ1d6c2a |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn, đóng GĐ1d6c2a |
| Kéo khử nhiễu giật | mở lại quy tắc ở spec mục 4.4: có thể bỏ khử nhiễu khi kéo (chỉ thấy khi thả), như các thanh khác; đổi không cần đổi API |
| Ảnh Editor khác ảnh xuất nhiều | điều tra (so từng điểm ảnh với bản CPU tham chiếu) trước khi đóng |
| Chưa đạt, hoặc muốn đổi màu ô, chữ, bố cục, bước thanh | chỉnh theo yêu cầu (thay đổi hệ thiết kế do chủ dự án quyết, không cần Change Request), chạy lại bộ kiểm tự động rồi mời bạn xem lại |
