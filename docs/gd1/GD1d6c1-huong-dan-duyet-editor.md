# GĐ1d6c1 — Hướng dẫn duyệt Editor bằng mắt (tiêu chí 17)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **kéo thanh có mượt không, ảnh có khớp ảnh xuất không, chỗ nào lẫn lộn** là việc cảm nhận, máy không chấm được. Các kiểm tra tự động (khớp với ảnh máy chủ, tự lưu, xung đột, Chrome và Edge, mạng ra ngoài, CSP, axe, tương phản) đã chạy riêng, xem `GD1d6c1-results.md`.

**Đây là lần duyệt thứ hai (sau điều chỉnh theo nhận xét lần một: ảnh giật, ảnh quá to, cần zoom).** Giao diện đã được dựng lại (`web\dist`), nên **dừng máy chủ thử cũ nếu còn chạy và dựng lại theo mục 1**.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử (đừng dùng mật khẩu thật). **Hãy dùng 2 ảnh RAW của bạn**: một ảnh có người (để thấy lớp da và nền), một ảnh không. Ảnh chỉ xử lý trên máy này, không gửi đi đâu. Cần bộ nhớ ảo trống (đóng bớt Chrome nặng). **Editor cần Chrome hoặc Edge có WebGPU** (máy này có RTX 3050).

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Trước hết dừng mọi `edp-api.exe` đang chạy** (Ctrl+C ở cửa sổ của nó), vì máy chủ cũ còn chạy sẽ chặn build.
2. Nạp môi trường và đặt biến (cửa sổ này sẽ chạy máy chủ):
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c1\manual"
   $env:EDP_BIND = "127.0.0.1:18092"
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
   Nếu `target\debug\edp-api.exe` chưa có (đã dọn), build lại: `cargo build -j 1 -p edp-api --bin edp-api`.
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18092/`, đăng nhập.

Chưa có HTTPS: chỉ mở bằng `127.0.0.1` trên chính máy này.

## 2. Đi hết Editor (làm lần lượt)

**Chuẩn bị.** Tải 2 ảnh RAW, mở từng ảnh, chọn một chủ đề và **Apply theme** (như d6b, mỗi bước mất vài chục giây). Sang bước ③ bạn sẽ thấy **Editor** (không còn là ảnh đứng yên như d6b).

**Ảnh vừa khung.** Để trình duyệt ở **100%** (Ctrl+0 nếu bạn đã zoom trang): ảnh có **vừa vùng nhìn** không, hay vẫn tràn quá màn hình? Thử thu nhỏ hoặc phóng to cửa sổ trình duyệt: ảnh có co giãn theo không?

**Khởi động.** Lần đầu có thể thấy "Starting the editor…", "Loading the photo…", "Loading area masks…" rồi ảnh hiện. Mất bao lâu, chữ chờ có đủ rõ không?

**Kéo thanh (phần quan trọng nhất).** Mở nhóm **Basic** và kéo **Exposure**, rồi **Contrast**, **Saturation**:
- Ảnh có đổi **liên tục theo tay bạn**, mượt hơn trước chưa? (Lần một ảnh giật vì chỉ đổi khi bạn ngừng tay; nay phải chuyển động liên tục. Khi kéo ảnh vẽ ở độ phân giải thấp hơn và **hơi nhiễu** vì tạm bỏ khử nhiễu, clarity, sharpen; thả tay khoảng nửa giây thì mịn và nét lại: bạn có thấy khác biệt gây khó chịu không?)
- Thanh nào bạn thấy chưa hợp (khoảng quá rộng, bước quá thô)?
- Nhấp đúp vào thanh: về giá trị mặc định. Gõ số trực tiếp vào ô. Dùng phím mũi tên khi đang chọn thanh.

**Zoom ảnh.** Đưa chuột lên ảnh:
- **Lăn chuột** (hoặc **Ctrl+lăn**, hoặc chụm hai ngón trên touchpad): ảnh phóng to, thu nhỏ quanh con trỏ và **trang không bị phóng** (thanh kéo bên phải giữ nguyên cỡ). Có đúng ý bạn không?
- Khi đã phóng: **kéo chuột** để di chuyển ảnh; **nhấp đúp** chuyển giữa Fit và 100%.
- Nút ở góc ảnh: **−**, mức %, **+**, **Fit**, **100%**; phím **+**, **-**, **0** (vừa khung), **1** (100%).
- Giới hạn bạn nên biết: Editor làm việc trên bản 1800 px của ảnh nên **100% là 1:1 với bản này** (ảnh gốc lớn hơn, phóng hơn nữa chỉ phóng to, không thêm chi tiết). Phóng rồi kéo thanh: ảnh tạm hơi mờ đến khi thả.
- Thử **Before** (hoặc giữ `\`) khi đang phóng: ảnh Trước có khớp vị trí không?

**Cân bằng trắng.** Đổi **As shot → Manual → Auto**: ảnh có hợp lý không? Ảnh có đủ điểm trung tính thì Auto cho giá trị; không thì có dòng "Not enough neutral areas…" dễ hiểu không?

**Trước/Sau.** Bấm **Before**, rồi thử **giữ phím `\`** (nhả ra là về ảnh đã chỉnh). "Before" là ảnh chưa chọn chủ đề nhưng đã chỉnh sáng tự động. So sánh có dễ không?

**Hoàn tác.** Chỉnh vài thanh, bấm **Undo**, **Redo** (thử cả `Ctrl+Z`, `Ctrl+Shift+Z`). Bấm **Reset to auto**: ảnh về lúc vừa áp chủ đề?

**Lịch sử.** Bảng **History** liệt kê các lần lưu ("Theme applied", "Edited", "Restored from revision N"): có hiểu không? Thử **Restore** một bản cũ.

**Tự lưu.** Sau khi ngừng chỉnh khoảng 1 giây, chỉ báo đổi **Unsaved changes → Saving… → Saved**. **Tải lại trang (F5)**: chỉnh sửa còn nguyên? Chỉ báo có rõ ràng, có làm bạn lo "đã lưu chưa" không?

**Xung đột (tùy chọn).** Mở **cùng ảnh ở hai thẻ trình duyệt**. Ở thẻ 1 chỉnh Exposure và đợi "Saved". Ở thẻ 2 (chưa tải lại) chỉnh Contrast: sẽ hiện hộp thoại **"A newer version exists"** với **Keep mine** và **Use latest**. Chọn một: kết quả có đúng ý bạn? Câu chữ có dễ hiểu không?

**Khớp ảnh xuất (quan trọng).** Với ảnh có người, chỉnh vài thanh, đợi **Saved**, rồi **Export** (JPEG mặc định) và mở tệp tải về cạnh Editor: **màu, độ sáng, da và nền có giống** không? (Khác chút ít do nén JPEG và thu nhỏ là bình thường; khác rõ về sáng, tối hoặc màu da là lỗi.) Ở ảnh có lớp vùng, ô "Area layers" liệt kê tên lớp và ghi "Applied automatically. Editing areas comes later." Có hiểu không?

**Ngôn ngữ.** Bấm **VI**: Editor có đổi hết không? Câu tiếng Việt nào chưa tự nhiên? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

**Cảm giác chung.** Bố cục (ảnh bên trái, bảng thanh kéo bên phải) có hợp không, có chỗ nào **bối rối, không biết bấm gì, hoặc lẫn lộn**? Thiếu thanh nào bạn cần ngay (HSL, đường cong, chi tiết, lớp vùng đều thuộc lát sau d6c2 và d6c3)?

**Không có WebGPU (tùy chọn).** Không cần thử; nếu bạn có trình duyệt không hỗ trợ WebGPU (Firefox bản thường), mở cùng ảnh: sẽ thấy ảnh của máy chủ và thanh kéo bị khóa kèm thông báo.

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử** (xóa cả ảnh RAW đã tải lên thư mục thử). **Bắt buộc dừng**, vì máy chủ còn chạy sẽ chặn build sau này:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c1\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): kéo thanh mượt hay giật, thanh nào thiếu, độ khớp với ảnh xuất, chữ tiếng Việt nào chưa tự nhiên, màu hay bố cục nào muốn đổi. Cuối cùng chọn một: **duyệt** (PASS), **duyệt có điều kiện** (nêu điều kiện, tôi khai báo vào giới hạn), hoặc **chưa đạt** (nêu cần sửa gì).

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 17 PASS, đóng GĐ1d6c1 |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn, đóng GĐ1d6c1 |
| Kéo giật | mở lại quyết định ở spec mục 3 điểm 5: số đo ở `docs/spikes/S-10-results.md` (đầy đủ Recipe 900 px 57 ms; bỏ chi tiết khi kéo: 16 ms); đổi không cần đổi API |
| Ảnh Editor khác ảnh xuất | điều tra (so từng điểm ảnh với bản CPU tham chiếu) trước khi đóng |
| Chưa đạt, hoặc muốn đổi màu, chữ, bố cục | chỉnh theo yêu cầu (thay đổi hệ thiết kế do chủ dự án quyết, không cần Change Request), chạy lại bộ kiểm tự động rồi mời bạn xem lại |
