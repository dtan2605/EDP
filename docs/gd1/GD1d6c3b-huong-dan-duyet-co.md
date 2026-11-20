# GĐ1d6c3b — Hướng dẫn duyệt cọ và tinh chỉnh mặt nạ bằng mắt (tiêu chí 16)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **vẽ có tự nhiên không, con trỏ và lớp phủ có dễ nhìn không, Feather và Expand có dễ hiểu không, bố cục có rối không, tốc độ vẽ có đủ mượt không** là việc cảm nhận, máy không chấm được. Các kiểm tra tự động (nét lưu đúng, mặt nạ khớp tham chiếu numpy, ảnh chỉ đổi trong vùng vẽ, Undo từng nét, khớp ảnh xem trước máy chủ, tải lại trang, xuất file, axe, Chrome và Edge) đã chạy riêng, xem `GD1d6c3b-results.md`.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử (đừng dùng mật khẩu thật). **Hãy dùng 2 ảnh RAW của bạn**: một ảnh **có người** (chân dung), một ảnh **không có người** (phong cảnh hoặc sản phẩm). Ảnh chỉ xử lý trên máy này, không gửi đi đâu. Editor cần Chrome hoặc Edge có WebGPU và **chuột** (cọ chưa dùng được bằng bàn phím hay cảm ứng).

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Trước hết dừng mọi `edp-api.exe` đang chạy** (Ctrl+C ở cửa sổ của nó), vì máy chủ cũ còn chạy sẽ chặn build. Giao diện đã được dựng sẵn ở `web\dist`.
2. Nạp môi trường và đặt biến (cửa sổ này sẽ chạy máy chủ):
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c3b\manual"
   $env:EDP_BIND = "127.0.0.1:18095"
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
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18095/`, đăng nhập. Chưa có HTTPS: chỉ mở bằng `127.0.0.1`.

## 2. Đi hết cọ và mặt nạ (làm lần lượt)

**Chuẩn bị.** Tải 2 ảnh RAW, mở từng ảnh, chọn chủ đề (ví dụ Neutral Muse), **Apply theme**, sang bước ③ (Editor).

**Vùng tự vẽ (ảnh có người).**
- Bấm **New area** (cạnh Whole photo, Skin, Background, Person). Có nút **Area 1** mới được chọn và **Paint** đã sáng không? Con trỏ chuyển thành **vòng tròn** đúng cỡ cọ không? Vòng tròn có dễ nhìn trên ảnh sáng và tối không (nét liền khi Add, nét đứt khi Erase)?
- **Vẽ** một vùng (ví dụ cái áo hoặc bầu trời): nhấn giữ chuột trái và kéo. Nét có **mượt, đi theo chuột** không? Có độ trễ hay lệch so với con trỏ không?
- Bấm **Paint** để tắt (hoặc phím `Esc`), rồi kéo **Exposure** của Area 1: **chỉ vùng bạn vừa vẽ** sáng lên, phần còn lại đứng yên? Lớp phủ **màu hổ phách** có thấy đúng vùng vẽ không, có che ảnh quá không? Bấm **Show region** để tắt rồi bật lớp phủ.
- Kéo **Warmth**: vùng ấm lên hay lạnh đi đúng ý không? Nhãn "Warmth" có dễ hiểu không?
- **Size** và **Hardness**: đổi cỡ cọ bằng thanh, rồi bằng phím `[` và `]` (cần Paint bật); vẽ một nét cứng (Hardness 100) và một nét mềm (Hardness 0): biên vùng khác nhau có thấy rõ không?
- **Add | Erase** (hoặc phím `X`): vẽ thêm rồi **xóa bớt** một chỗ: vùng bị bớt đúng chỗ không?
- **Undo**: mỗi **nét** có phải **một bước** hoàn tác không? **Redo** đưa nét về không? **Clear strokes** xóa hết nét (rồi Undo thì nét về lại)?
- **Đổi tên** vùng (ô "Area name", nhấn Enter): nút ở thanh phạm vi đổi theo không?
- **Remove this area**: vùng biến mất, Undo thì về lại?

**Dịch ảnh khi đang vẽ.** Bấm nút **100%** để phóng, bật Paint:
- **Giữ Space rồi kéo**: ảnh dịch đi, **không** vẽ nét nào?
- **Kéo bằng nút chuột giữa** (nhấn bánh xe): ảnh dịch?
- **Kéo chuột trái** (không giữ Space): vẽ nét, ảnh đứng yên?
- Lăn chuột vẫn phóng thu? Cách dịch ảnh này có tự nhiên không, bạn có quên phải giữ Space không?

**Feather, Expand, Invert (vẫn ở Area 1 hoặc Skin).**
- **Feather** kéo lên: biên vùng **mềm** dần (nhìn lớp phủ và ảnh)? Mềm quá hay vừa?
- **Expand** kéo sang dương: vùng **rộng ra**; sang âm: **hẹp lại**? Khoảng ±50 có phù hợp, có thanh nào bước nhảy quá thô hoặc quá mịn?
- **Invert**: vùng đảo (chỉnh chạy ra ngoài vùng vẽ)? Bấm lại thì về?
- Kéo Feather và Expand có **mượt** không (hai thanh này nặng hơn các thanh khác, chậm hơn một chút là đã biết)?

**Sửa mặt nạ AI (Skin).** Bấm **Skin** (lớp phủ hồng):
- Bật **Paint**, chọn **Erase**, tăng **Size**, quét qua phần **lem ra ngoài da** (tóc, nền): lớp phủ **bớt đi đúng chỗ** không, và khi kéo Exposure của Da, chỗ đã xóa không còn sáng lên?
- Chọn **Add** và vẽ thêm vào chỗ da bị **thiếu**: vùng tăng thêm đúng chỗ?
- Bạn có thấy cách này **sửa được mặt nạ AI sai** như bạn mong không?

**Ảnh không có người.** Mở ảnh phong cảnh sang Editor:
- **New area** và vẽ một vùng: có dùng được ngay, **không phải chờ** tìm vùng? Chỉnh Exposure cho vùng đó thì đổi đúng chỗ?
- Bấm **Skin**: chờ một lúc rồi lời nhắn "No person found..." và ba nút Skin, Background, Person bị mờ; **Area 1 vẫn dùng được**?

**Lưu và xuất.** Tải lại trang (F5): vùng, nét, tên **còn nguyên** và ảnh giống như trước? Bấm **Export** JPEG nguyên độ phân giải, mở tệp tải về cạnh Editor: vùng đã vẽ chỉnh có **giống** những gì thấy trong Editor không (viền, vị trí, độ mềm)?

**Cảm giác chung.** Cọ có **dễ hiểu**, bạn có **bối rối** ở chỗ nào (phạm vi đang ở Toàn ảnh hay vùng, Paint bật hay tắt, Add hay Erase)? Có cách thao tác nào bạn **mong có thêm** (ví dụ phím tắt, cỡ cọ mặc định, nhấn Ctrl để đổi Add/Erase, dùng bút vẽ)? Tốc độ có đủ mượt cho ảnh lớn của bạn không?

**Ngôn ngữ.** Bấm **VI**: "Vùng mới", "Vùng 1", "Vẽ", "Thêm", "Xóa bớt", "Cỡ cọ", "Độ cứng", "Làm mềm biên", "Mở rộng", "Đảo ngược", "Xóa các nét" có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử** (xóa cả ảnh RAW đã tải lên thư mục thử). **Bắt buộc dừng**, vì máy chủ còn chạy sẽ chặn build sau này:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c3b\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): vẽ có tự nhiên và mượt không, vùng phủ và con trỏ có dễ nhìn không, Feather và Expand có dễ hiểu không, sửa mặt nạ AI có đạt ý không, bố cục có rối không, chữ tiếng Việt nào chưa tự nhiên, cỡ cọ mặc định, phím tắt hay màu lớp phủ nào muốn đổi. Cuối cùng chọn một: **duyệt** (PASS), **duyệt có điều kiện** (nêu điều kiện, tôi khai báo vào giới hạn), hoặc **chưa đạt** (nêu cần sửa gì).

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 16 PASS, đóng GĐ1d6c3b |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn, đóng GĐ1d6c3b |
| Kéo Feather hoặc Expand giật | mở lại mục 8 của spec: bản tạm khi kéo dựng ở lưới 256 (cần quyết định riêng), như quy tắc bỏ chi tiết khi kéo |
| Vẽ chậm hoặc lệch con trỏ | đo thêm (số lần vẽ, thời gian dựng mặt nạ) rồi điều tra trước khi đóng |
| Ảnh xuất khác Editor nhiều | điều tra (so từng điểm ảnh với bản CPU tham chiếu) trước khi đóng |
| Chưa đạt, hoặc muốn đổi màu, chữ, bố cục, phím tắt, cỡ mặc định | chỉnh theo yêu cầu (thay đổi hệ thiết kế do chủ dự án quyết, không cần Change Request), chạy lại bộ kiểm tự động rồi mời bạn xem lại |
