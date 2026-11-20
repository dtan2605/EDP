# GĐ1d6c3b2 — Hướng dẫn duyệt cọ thông minh và kéo chuột phải bằng mắt (tiêu chí 11)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **cọ thông minh có cắt đúng cạnh vật thể như bạn mong không, thanh Độ nhạy có dễ hiểu không, kéo chuột phải khi phóng to có tự nhiên không** là việc cảm nhận trên ảnh thật của bạn. Các kiểm tra tự động (thuật toán khớp tham chiếu numpy, GPU khớp CPU, Editor khớp xem trước máy chủ, nét lưu `snap`, Undo, xuất file, Chrome và Edge) đã chạy riêng, xem `GD1d6c3b2-results.md`. Số đo thuật toán trước đó là trên mặt tổng hợp (spike S-11), **chưa đo trên ảnh RAW thật của bạn**: đây là lần đầu bạn thử trên ảnh thật.

Dùng **thư mục dữ liệu thử riêng** và mật khẩu thử. **Hãy dùng 2 ảnh RAW của bạn** có vật thể tách khỏi nền bằng cạnh rõ (áo, sản phẩm, bầu trời với đường chân trời, người) và một ảnh có biên **khó** (màu vật thể gần màu nền, vật thể mờ). Ảnh chỉ xử lý trên máy này. Editor cần Chrome hoặc Edge có WebGPU và **chuột**.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Dừng mọi `edp-api.exe` đang chạy** (Ctrl+C), vì máy chủ cũ còn chạy sẽ chặn build. Giao diện đã dựng sẵn ở `web\dist`.
2. Nạp môi trường và đặt biến:
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c3b2\manual"
   $env:EDP_BIND = "127.0.0.1:18099"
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
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18099/`, đăng nhập.

## 2. Đi hết cọ thông minh (làm lần lượt)

**Chuẩn bị.** Tải ảnh RAW, chọn chủ đề, **Apply theme**, sang bước ③ (Editor). Bấm **New area**: **Paint** sáng, thấy nút **Smart** (đang bật) và thanh **Sensitivity** (50) trong mục Mask.

**Cắt theo biên vật thể.**
- Chọn vật thể có cạnh rõ. Giữ chuột trái và **bôi dọc sát mép vật thể**, để dấu cọ **tràn ra ngoài** mép một chút, rồi **thả chuột**. Lúc kéo thấy dấu cọ thường; **khi thả, phần tràn ra ngoài có tự cắt theo cạnh vật thể** không? Bật **Show region** (lớp phủ hổ phách) để thấy rõ.
- Thử **tắt Smart** (bấm nút Smart), bôi lại đúng đường cũ ở một vùng mới (**New area**): phần tràn có còn nguyên (cọ thường) để so không? Cắt thông minh có **đẹp hơn** hẳn không, hay chênh ít?
- **Sensitivity**: kéo 1, 50, 100 (mỗi lần bôi một vùng mới, cùng đường): 1 giữ nhiều (ít cắt), 100 cắt mạnh. Có thấy khác nhau rõ và **đúng chiều** không? Mức nào hợp ảnh của bạn? Có hay bị **cắt mất phần vật thể** (cắt oan) ở mức 100 không?
- Bôi ở vật thể có biên **khó** (màu gần nền, mờ): cắt có sai nhiều không? Có phải hạ độ nhạy xuống không?
- **Erase thông minh**: bôi đè lên vùng đã vẽ ở sát biên, ở chế độ Erase: chỉ phần vật thể bị bớt, phần bên kia biên giữ nguyên?
- **Tốc độ**: sau khi thả chuột, kết quả cắt hiện **gần như tức thì**? Có lần nào bị đứng hình?
- Kéo **Exposure** của vùng đó: ảnh chỉ đổi **đúng vùng đã cắt**?
- **Undo/Redo** (mỗi nét một bước), **tải lại trang (F5)**: vùng và nét còn nguyên và giống như trước? **Export** JPEG: vùng chỉnh có **giống** Editor không (viền, vị trí)?

**Kéo chuột phải để dịch ảnh.**
- Bấm **100%** để phóng. **Đè chuột phải và kéo**: ảnh dịch theo? Có hiện menu của trình duyệt khi nhả chuột không (không nên có)?
- Làm lại khi **Paint đang bật** (đang vẽ): chuột phải kéo vẫn dịch ảnh và **không** vẽ nét?
- Chuột phải nhấp một cái (không kéo) khi đã phóng: không vẽ, không đổi gì?
- Khi ảnh **Vừa khung** (nút Fit): chuột phải còn hiện menu của trình duyệt (bình thường)?
- Cách này **thuận tay** chưa? Có cần thêm cách khác (ví dụ giữ Space, nút giữa vẫn dùng được)? Dòng gợi ý dưới bộ chọn phạm vi ("Right-drag, or hold Space...") có dễ hiểu?

**Ngôn ngữ.** Bấm **VI**: "Thông minh", "Độ nhạy", câu giải thích khi rê chuột lên nút Thông minh ("Khi thả chuột, nét tự cắt theo cạnh của vật thể dưới nét cọ.") có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử**:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c3b2\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): cọ thông minh có cắt đúng như bạn mong không (ảnh nào tốt, ảnh nào kém), độ nhạy mặc định 50 có hợp không, Smart nên bật hay tắt mặc định, kéo chuột phải có thuận tay không, chữ nào chưa tự nhiên. Cuối cùng chọn một: **duyệt**, **duyệt có điều kiện**, hoặc **chưa đạt**. Nếu bạn muốn cọ **lan ra cả vật thể** từ một nét nhỏ (ngoài phạm vi lần này), nói rõ để tôi mở việc riêng (có thể kèm model phân đoạn).

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 11 PASS, đóng GĐ1d6c3b2 |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn |
| Cắt sai nhiều ở ảnh thật | đo thêm trên ảnh đó (đã có công cụ tham chiếu numpy), xét bù phơi sáng cho ảnh dẫn đường, đổi chi phí cạnh hoặc δ, hoặc thêm model phân đoạn |
| Chậm khi thả chuột | đo thời gian dựng nét trên WASM và tối ưu (đệm đã có theo nét) |
| Muốn đổi mặc định, chữ, phím, cách kéo | chỉnh theo yêu cầu, chạy lại bộ kiểm tự động, mời bạn xem lại |
