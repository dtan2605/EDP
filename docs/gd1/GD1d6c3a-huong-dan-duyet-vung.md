# GĐ1d6c3a — Hướng dẫn duyệt chỉnh theo vùng bằng mắt (tiêu chí 14)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **chọn vùng có đúng chỗ không, lớp phủ có dễ nhìn không, chỉnh riêng vùng có tự nhiên không, bố cục có rối không** là việc cảm nhận, máy không chấm được. Các kiểm tra tự động (đổi đúng trường lớp, ảnh chỉ đổi trong vùng, khớp ảnh máy chủ, Undo, khóa khi không có người, tải mặt nạ theo yêu cầu, axe, Chrome và Edge) đã chạy riêng, xem `GD1d6c3a-results.md`.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử (đừng dùng mật khẩu thật). **Hãy dùng 2 ảnh RAW của bạn**: một ảnh **có người** (chân dung, nên thấy rõ da và nền), một ảnh **không có người** (phong cảnh hoặc sản phẩm). Ảnh chỉ xử lý trên máy này, không gửi đi đâu. Editor cần Chrome hoặc Edge có WebGPU.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Trước hết dừng mọi `edp-api.exe` đang chạy** (Ctrl+C ở cửa sổ của nó), vì máy chủ cũ còn chạy sẽ chặn build. Giao diện đã được dựng sẵn ở `web\dist`.
2. Nạp môi trường và đặt biến (cửa sổ này sẽ chạy máy chủ):
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c3a\manual"
   $env:EDP_BIND = "127.0.0.1:18094"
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
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18094/`, đăng nhập. Chưa có HTTPS: chỉ mở bằng `127.0.0.1`.

## 2. Đi hết chỉnh theo vùng (làm lần lượt)

**Chuẩn bị.** Tải 2 ảnh RAW, mở từng ảnh, chọn chủ đề (ví dụ Neutral Muse), **Apply theme**, sang bước ③ (Editor).

**Ảnh có người: Da.**
- Đầu bảng bên phải có hàng nút **Whole photo | Skin | Background | Person**. Nút nào đã có chỉnh tự động có **chấm nhỏ**. Chấm có hữu ích không?
- Bấm **Skin**: bảng đổi thành Exposure, Warmth, Opacity, nút "Area on" và "Remove this area's edits". Ảnh có **lớp phủ màu hồng** trên da không? Phủ có **đúng chỗ da** không (mặt, tay, cổ)? Tóc, viền, quần áo có bị phủ nhầm không? Màu phủ có dễ nhìn, có che mất ảnh quá không?
- Bấm **Show region** để tắt rồi bật lớp phủ. Khi **đang kéo thanh** lớp phủ có mờ đi để thấy màu thật không?
- Kéo **Exposure** lên: chỉ da sáng lên, nền có đứng yên không? Có thấy **viền lem** quanh vùng da không (lem sang tóc, nền)? Kéo xuống thì sao? Có **tự nhiên** không?
- Kéo **Warmth**: da ấm lên hay lạnh đi đúng ý không? Thanh này khác thanh Kelvin của Toàn ảnh (nhãn có dễ hiểu không?).
- **Opacity**: giảm về 50% thì chỉnh vùng nhẹ đi, 0% thì hết tác dụng và có dòng nhắc. Nhấp đúp một thanh: về mặc định (Opacity về 100)?
- **Area on**: bấm tắt thì vùng ngừng tác dụng và có dòng nhắc; kéo lại một thanh thì tự bật lại?
- **Remove this area's edits**: xóa lớp, bấm **Undo** thì lớp về lại?

**Ảnh có người: Background và Person.**
- **Background**: lớp phủ màu xanh dương trên nền (phần ngoài người). Kéo Exposure xuống làm tối nền, giữ nguyên người: có đẹp không, có viền sáng quanh người không?
- **Person**: lớp phủ xanh lá trên cả người (da, tóc, áo). Ảnh chưa có lớp Người thì chỉnh lần đầu có tự tạo lớp và ảnh đổi đúng không?
- Chuyển qua lại **Whole photo**: các nhóm Basic, Tone, Color, HSL, Detail có còn nguyên trạng thái mở hay đóng bạn để không?

**Chỉnh rồi xuất.** Chỉnh vài vùng, bấm **Export** JPEG nguyên độ phân giải, mở tệp tải về cạnh Editor: vùng đã chỉnh có **giống đại khái** những gì thấy trong Editor không? (Lưu ý: ảnh xuất dùng mặt nạ tính lại ở máy chủ nên khớp Editor về mặt tính toán.)

**Undo và Lịch sử.** Chỉnh vài vùng, **Undo** vài lần, mở **History**, thử **Restore** một mục, rồi kéo thanh vùng khác: ảnh có luôn đổi theo không? (Lỗi cũ bạn báo ở GĐ1d6c2a; nếu còn, nhìn nút Before, thử F5 và báo tôi.)

**Ảnh không có người.**
- Mở ảnh phong cảnh sang Editor, bấm **Skin**. Trong lúc chờ có chữ **Finding the region…** (có thể vài chục giây ở lần đầu, lâu hơn bạn mong đợi không?). Rồi có lời nhắn **"No person found in this photo. Use Whole photo."**, ba nút vùng bị mờ và phạm vi về Toàn ảnh không?
- Lời nhắn có rõ không? Bạn mong có cách gì khác ở đây (đó là cọ, d6c3b)?

**Cảm giác chung.** Kéo các thanh vùng có **mượt** không, ảnh có **đứng yên về kích thước** không? Chỗ nào bạn **bối rối, không biết bấm gì, hoặc lẫn lộn** (ví dụ phạm vi đang ở Toàn ảnh hay vùng)? Có thanh nào bước nhảy quá thô hoặc quá mịn? Có **mong muốn thanh nào nữa cho vùng** (contrast, saturation, HSL…: đó là d6c3c)?

**Ngôn ngữ.** Bấm **VI**: các nút Toàn ảnh, Da, Nền, Người và nhãn "Độ ấm", "Độ che phủ", "Bật vùng", "Xóa chỉnh vùng này", "Hiện vùng" có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử** (xóa cả ảnh RAW đã tải lên thư mục thử). **Bắt buộc dừng**, vì máy chủ còn chạy sẽ chặn build sau này:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c3a\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): vùng có đúng chỗ không, lớp phủ có dễ nhìn không, chỉnh riêng vùng có tự nhiên không, bố cục có rối không, chữ tiếng Việt nào chưa tự nhiên, màu lớp phủ, bước thanh hay thứ tự nút nào muốn đổi. Cuối cùng chọn một: **duyệt** (PASS), **duyệt có điều kiện** (nêu điều kiện, tôi khai báo vào giới hạn), hoặc **chưa đạt** (nêu cần sửa gì).

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 14 PASS, đóng GĐ1d6c3a |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn, đóng GĐ1d6c3a |
| Mặt nạ sai, viền lem, thiếu vùng | đã dự kiến: cọ để thêm, bớt vùng là **d6c3b** (làm ngay sau); ghi vào giới hạn |
| Chờ tìm vùng quá lâu | đo lại ở bản release; nếu vẫn lâu thì xét tính mặt nạ sớm khi mở Editor hoặc lúc ingest (cần quyết định riêng) |
| Chưa đạt, hoặc muốn đổi màu lớp phủ, chữ, bố cục, bước thanh | chỉnh theo yêu cầu (thay đổi hệ thiết kế do chủ dự án quyết, không cần Change Request), chạy lại bộ kiểm tự động rồi mời bạn xem lại |
