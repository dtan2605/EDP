# GĐ1d6c2b — Hướng dẫn duyệt Color grading và Đường cong bằng mắt (tiêu chí 8)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **đĩa màu có dễ dùng không, hiệu ứng màu vùng tối, vùng trung, vùng sáng có đúng ý không, đường cong kéo điểm có thuận tay không, màu tô đĩa có giống màu thực tế ảnh nhận không** là việc cảm nhận. Các kiểm tra tự động (giá trị lưu đúng, `evalCurve` khớp Rust, Editor khớp xem trước máy chủ, Undo, tải lại trang, xuất file, axe, Chrome và Edge) đã chạy riêng, xem `GD1d6c2b-results.md`.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử. **Dùng 1 đến 2 ảnh RAW của bạn** (nên có cả vùng tối rõ và vùng sáng rõ, ví dụ ảnh ngược sáng hoặc có da người). Ảnh chỉ xử lý trên máy này. Editor cần Chrome hoặc Edge có WebGPU.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Dừng mọi `edp-api.exe` đang chạy** (Ctrl+C). Giao diện đã dựng sẵn ở `web\dist`.
2. Đặt môi trường:
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c2b\manual"
   $env:EDP_BIND = "127.0.0.1:18100"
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
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18100/`, đăng nhập.

## 2. Đi hết Color grading và đường cong (làm lần lượt)

**Chuẩn bị.** Tải ảnh RAW, chọn chủ đề, **Apply theme**, sang bước ③ (Editor). Mở bảng bên phải: thấy nhóm **Color grading** (đóng sẵn, giữa HSL và Detail) và, trong nhóm **Tone**, khối **Curve** ở dưới các thanh.

**Color grading.**
- Bấm **Color grading** để mở. Có ba thẻ **Shadows, Midtones, Highlights**, mỗi thẻ có **đĩa màu**, ba thanh (hue, saturation, luminance) và nút **Reset**; dưới cùng là **Blending**, **Balance** và **Reset color grading**.
- **Kéo chuột trên đĩa Shadows**: hướng của chấm là màu (sắc độ), khoảng cách từ tâm là độ đậm (bão hòa). Vùng **tối** của ảnh có **ngả theo màu bạn chọn** không? Chấm và màu đĩa có **giống màu bạn thấy trên ảnh** không (màu đĩa chỉ là minh họa gần đúng)?
- Thử **Highlights** (ví dụ vàng ấm) và **Midtones**: hiệu ứng nằm đúng vùng sáng và vùng trung không? **Blending** (hòa trộn giữa ba vùng) và **Balance** (đẩy ranh giới về phía tối hay sáng) có dễ hiểu không, đổi có thấy khác không?
- **Luminance** của từng bánh: làm sáng hay tối vùng đó, đúng ý không?
- **Nhấp đúp lên đĩa**: về tâm (không màu)? **Reset** của một bánh chỉ đặt bánh đó về 0? **Reset color grading** đặt cả nhóm về mặc định?
- Có cần **kéo đĩa mượt** không (xem lúc kéo ảnh có theo tay, có giật không)? Có thanh nào bạn **thấy thiếu hoặc thừa**?
- Nhập số vào ô cạnh thanh (ví dụ Shadows: hue 220): đĩa dịch theo?

**Đường cong.**
- Khung vuông có đường chéo mờ. **Nhấn vào chỗ trống** của khung: thêm một điểm tại đó; ảnh đổi ngay? **Kéo điểm lên**: vùng tương ứng sáng hơn; **kéo xuống**: tối hơn?
- Tạo **đường cong chữ S** (kéo điểm bóng xuống, điểm sáng lên): ảnh có tương phản hơn đúng ý không? Có cảm giác đường vẽ và ảnh **khớp nhau** không?
- Hai điểm **đầu và cuối**: chỉ kéo lên xuống được (không dịch ngang)? Điểm giữa không đi qua được điểm hàng xóm?
- **Nhấp đúp một điểm giữa** hoặc chọn rồi bấm **Delete point** (hoặc phím Delete): xóa điểm? Điểm đầu và cuối không xóa được?
- **Dùng bàn phím:** Tab đến một điểm, **mũi tên** dời 0,01, **Shift + mũi tên** dời 0,05. Ô **Input** và **Output** nhập chính xác một điểm.
- Thêm nhiều điểm (đến 32): đến điểm thứ 32 có báo giới hạn không?
- **Reset curve**: về đường chéo, ảnh về như lúc chưa có đường cong?
- Có ảnh hưởng gì khi dùng đường cong cùng lúc với **Contrast, Highlights, Shadows** của nhóm Tone (hai thứ chồng nhau có dễ hiểu không)?

**Chung.**
- **Undo/Redo**: mỗi lần **thả** đĩa hoặc điểm là một bước? Tự lưu đúng (xem dòng "Saved")?
- **Before/After** (giữ `\`): thấy khác biệt do grading và đường cong?
- **Tải lại trang (F5)**: grading và đường cong **còn nguyên**, ảnh giống như trước? **Export** JPEG: tệp tải về giống Editor?
- **Chủ đề có sẵn grading** (Neutral Muse đã có hue 220 và 50 nhẹ): Editor hiện đúng giá trị đó khi mở nhóm, chưa chỉnh thì không bị đổi?
- Bố cục bảng bên phải có **rối** hơn không (Tone giờ dài hơn)? Màn hình nhỏ có tràn không?

**Ngôn ngữ.** Bấm **VI**: "Phối màu", "Vùng tối", "Vùng trung", "Vùng sáng", "Độ hòa trộn", "Cân bằng", "Đường cong", "Vào", "Ra", "Điểm đường cong 2 trên 3" có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử**:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c2b\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): đĩa màu có dễ dùng và đúng ý không, màu đĩa có đủ giống thật không, đường cong có thuận tay không, có thanh hay điểm nào thiếu, thừa, chữ nào chưa tự nhiên. Cuối cùng chọn một: **duyệt**, **duyệt có điều kiện**, hoặc **chưa đạt**.

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 8 PASS, đóng GĐ1d6c2b |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn |
| Kéo đĩa hoặc điểm giật | đo thêm số lần vẽ khi kéo rồi tối ưu (ví dụ bản tạm nhẹ hơn) |
| Màu đĩa không giống ảnh | đổi cách tô đĩa (độ sáng, độ rực) hoặc bù gam |
| Muốn đường cong từng kênh RGB, đĩa lớn hơn, thêm preset | mở việc riêng (có spec và plan) |
| Muốn đổi chữ, bố cục, bước phím | chỉnh theo yêu cầu, chạy lại bộ kiểm tự động, mời bạn xem lại |
