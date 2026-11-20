# GĐ1d6c3c — Hướng dẫn duyệt chỉnh màu theo vùng bằng mắt (tiêu chí 7)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **chỉnh màu riêng cho da, nền, vùng tự vẽ có đúng ý không, thanh Saturation, Vibrance, HSL của vùng có dễ hiểu không, hiệu ứng ở mép vùng có tự nhiên không** là việc cảm nhận trên ảnh thật. Các kiểm tra tự động (GPU khớp CPU trên 3 backend, ảnh chỉ đổi trong vùng, Editor khớp xem trước máy chủ, Undo, tải lại, xuất file, Chrome và Edge) đã chạy riêng, xem `GD1d6c3c-results.md`.

Dùng **thư mục dữ liệu thử riêng**. **Dùng 1 đến 2 ảnh RAW của bạn**: nên có ảnh **có người** (da, nền) và có vật thể màu rõ (áo, hoa, bầu trời). Ảnh chỉ xử lý trên máy này. Editor cần Chrome hoặc Edge có WebGPU.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Dừng mọi `edp-api.exe` đang chạy** (Ctrl+C). Giao diện đã dựng sẵn ở `web\dist`.
2. Đặt môi trường:
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c3c\manual"
   $env:EDP_BIND = "127.0.0.1:18105"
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
   Nếu `target\debug\edp-api.exe` chưa có hoặc cũ: `cargo build -j 1 -p edp-api --bin edp-api`.
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18105/`, đăng nhập.

## 2. Đi hết chỉnh màu theo vùng (làm lần lượt)

**Chuẩn bị.** Tải ảnh RAW, chọn chủ đề, **Apply theme**, sang bước ③ (Editor).

**Vùng Da (ảnh có người).**
- Chọn **Skin** ở bộ chọn phạm vi (chờ tìm vùng lần đầu). Bảng vùng nay có **Exposure, Warmth, Saturation, Vibrance, nhóm HSL, Opacity**.
- Kéo **Saturation** xuống: **chỉ da** nhạt màu đi, phần nền không đổi? Kéo lên: da đậm hơn? Bật **Show region** để thấy vùng.
- **AC-FR-020-01 (giảm bão hòa dải cam chỉ ở da):** mở nhóm **HSL**, chọn ô **Orange**, kéo **Orange saturation** xuống −60: da bớt đỏ cam, trong khi nền (không phải da) **không đổi**?
- **Vibrance** của da: tăng nhẹ làm màu sống hơn mà da không bị "cháy" (vibrance bảo vệ vùng da)?
- **Hue** của dải cam: đổi nhẹ ±10: da ngả vàng hay hồng? Có tự nhiên không?
- **Luminance** của dải cam: làm da sáng hay tối hơn đúng ý?

**Vùng Nền.** Chọn **Background**: kéo **Saturation** và **Vibrance** của nền: nền đổi màu còn người giữ nguyên? Dải **Blue** (bầu trời) **Luminance** và **Saturation**: đổi đúng phần xanh dương của nền?

**Vùng tự vẽ.** Bấm **New area**, bôi vùng có màu rõ (ví dụ bông hoa, cái áo), tắt Paint rồi chỉnh **HSL**: chọn ô màu tương ứng, đổi **Hue** (đổi màu hoa), **Saturation**, **Luminance**: chỉ vùng vừa bôi đổi? Phần giáp ranh có tự nhiên (không viền cứng, không quầng) không? Thử **Feather** để mềm biên.

**Ở mép vùng.** Phóng to ở biên vùng Da (tóc, cổ áo): hiệu ứng màu **giảm dần đều** ở mép, có viền màu lạ không?

**Phối hợp.** Chỉnh cả **Exposure, Warmth, Saturation, HSL** trong cùng một vùng: kết quả có đúng cảm giác "chỉnh riêng vùng đó" không? Hai vùng cùng chỉnh màu (Da và Nền): có chồng chéo lạ không? Thứ tự áp (màu của vùng chạy **trước** Contrast, đường cong và Color grading toàn ảnh): có chỗ nào thấy lệch ý bạn?

**Chung.**
- **Undo/Redo** (mỗi lần thả thanh là một bước); **Before/After** (giữ `\`).
- **Tải lại trang (F5)**: các chỉnh màu của vùng còn nguyên? **Export** JPEG: tệp tải về giống Editor (màu vùng, mép)?
- Nhóm **HSL** của vùng: mở và đóng nhớ lại khi chuyển vùng? Bảng vùng có dài, rối hơn không? Màn hình nhỏ có tràn không?
- Dòng ghi chú cuối bảng vùng ("Per area you can adjust exposure, warmth, saturation, vibrance and HSL...") có rõ không? Contrast, Highlights, Shadows chưa chỉnh riêng được theo vùng: bạn **có cần** làm tiếp không?

**Ngôn ngữ.** Bấm **VI**: câu ghi chú cuối bảng vùng và nhãn "Orange saturation" (cam: độ bão hòa) có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử**:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c3c\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): chỉnh màu theo vùng có đúng ý không (da, nền, vùng tự vẽ), thanh nào thiếu hoặc khó hiểu, mép vùng có tự nhiên không, thứ tự áp có làm lệch không, có cần chỉnh Contrast, Highlights, Shadows riêng theo vùng không, chữ nào chưa tự nhiên. Cuối cùng chọn một: **duyệt**, **duyệt có điều kiện**, hoặc **chưa đạt**.

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 7 PASS, đóng GĐ1d6c3c |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn |
| Thứ tự áp làm lệch | chuyển phép màu của lớp sang giai đoạn màu (việc lớn hơn, có spec riêng) |
| Mép có quầng hay viền màu | đo thêm ở biên mặt nạ, xét làm mềm biên hoặc đổi cách nhân độ mạnh |
| Muốn Contrast, Highlights, Shadows, Tint theo vùng | mở GĐ1d6c3c2 (engine, shader, golden) |
| Muốn đổi chữ, bố cục | chỉnh theo yêu cầu, chạy lại bộ kiểm tự động, mời bạn xem lại |
