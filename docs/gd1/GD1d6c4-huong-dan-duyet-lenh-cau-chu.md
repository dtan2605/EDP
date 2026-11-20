# GĐ1d6c4 — Hướng dẫn duyệt lệnh câu chữ bằng mắt (tiêu chí 5)

Dành cho chủ dự án. Chỉ bạn làm được bước này: **bạn gõ những câu thật của bạn, hệ thống hiểu đúng bao nhiêu, đề xuất có hợp lý, mức thay đổi (bước cơ bản) có vừa, chữ tiếng Việt có tự nhiên** là việc cảm nhận. Các kiểm tra tự động (bộ diễn giải 69 câu mẫu EN và VI, Recipe không đổi trước khi áp, một bước Undo, không mạng, ảnh chỉ đổi trong vùng, Chrome và Edge) đã chạy riêng, xem `GD1d6c4-results.md`. Danh sách từ khóa hỗ trợ: `docs/specs/text-commands.md`.

Dùng **thư mục dữ liệu thử riêng**. **Dùng 1 ảnh RAW có người** (để thử Da, Nền) và nếu có thể 1 ảnh không có người. Ảnh chỉ xử lý trên máy này. Editor cần Chrome hoặc Edge có WebGPU.

## 1. Dựng máy chủ thử (PowerShell, từ `E:\Project\EDP`)

1. **Dừng mọi `edp-api.exe` đang chạy** (Ctrl+C). Giao diện đã dựng sẵn ở `web\dist`.
2. Đặt môi trường:
   ```powershell
   . E:\tools\edp-env.ps1
   $env:EDP_DATA_DIR = "E:\Project\EDP\target\review\g1d6c4\manual"
   $env:EDP_BIND = "127.0.0.1:18106"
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
4. Mở **Chrome** (rồi Edge nếu muốn) tại `http://127.0.0.1:18106/`, đăng nhập.

## 2. Thử lệnh câu chữ (làm lần lượt)

**Chuẩn bị.** Tải ảnh RAW, chọn chủ đề, **Apply theme**, sang bước ③ (Editor). Ở đầu bảng bên phải có ô **Command** (trên bộ chọn phạm vi).

**Các câu cơ bản (tiếng Việt).** Gõ lần lượt, bấm Enter, **đọc bảng đề xuất trước khi áp**:
- "da đỏ quá" → đề xuất **Skin: Red saturation** và **Skin: Orange saturation** giảm 25? **Ảnh và thanh chưa đổi** cho đến khi bạn bấm **Apply**? Bấm Apply: da bớt đỏ, **chỉ da** đổi (bật Show region ở Skin để xem), nền giữ nguyên?
- "nền sáng hơn", "nền tối hơn", "da ấm hơn", "nền lạnh hơn", "bớt bão hòa", "da nhạt quá", "tăng tương phản", "ấm hơn" (toàn ảnh): mỗi câu đề xuất có **đúng thanh, đúng chiều** không? Mức đổi (0,3 EV; 15; 20; 25; 15) có **vừa tay** không, hay quá ít, quá nhiều?
- **Mức độ:** "da sáng hơn một chút" (nhẹ), "da sáng hơn nhiều" (mạnh): giá trị đề xuất khác nhau hợp lý?
- **Nhiều ý:** "nền sáng hơn và ít bão hòa hơn", "da ấm hơn, nền lạnh hơn": hai dòng đề xuất, một nút Apply, **một bước Undo** (bấm Undo một lần là về trước lệnh)?
- **Không dấu:** "da do qua", "nen sang hon": vẫn hiểu?

**Tiếng Anh.** "skin looks too red", "make the background brighter and less saturated", "warmer", "cooler", "more contrast", "the skin is too yellow", "desaturate the background", "lift shadows": hiểu đúng?

**Sửa trước khi áp.** Trong bảng đề xuất: **bỏ chọn** một dòng rồi Apply (chỉ dòng còn lại đổi); **sửa số** ở ô giá trị mới rồi Apply (áp đúng số đã sửa); **Cancel** (hoặc Esc): không đổi gì.

**Lặp lại.** Gõ "da sáng hơn" ba lần (mỗi lần Apply): cộng dồn 0,3 EV mỗi lần, không vượt biên thanh?

**Câu lạ.** Gõ "làm ảnh đẹp hơn", "make it pop": hiện **câu mẫu** (bấm một câu mẫu điền vào ô), **không đổi gì**? Câu mẫu có hợp ý?

**Hiểu một phần.** "da đỏ quá và làm ảnh đẹp": đề xuất phần "da đỏ quá" và nêu "Chưa hiểu: làm ảnh đẹp"?

**Giới hạn.** "nền tăng tương phản": dòng bị khóa với lý do "Chưa chỉnh riêng theo vùng được; dùng Toàn ảnh"? Ảnh không có người: "da sáng hơn": dòng bị khóa, gợi ý vẽ vùng mới? Có dễ hiểu không?

**Chung.** Ô nhập và bảng đề xuất có **dễ thấy, dễ dùng**, có làm bảng bên phải rối? Tab tới ô, hộp chọn, ô số, nút Apply và Cancel bằng bàn phím được? **Tải lại trang (F5)**: các thay đổi đã áp còn nguyên? **Export**: tệp giống Editor?

**Ngôn ngữ.** Bấm **VI**: "Lệnh câu chữ", "Diễn giải", "Thay đổi đề xuất (chưa có gì đổi cho đến khi bạn áp dụng)", "Áp dụng", "Hủy", các lý do bị khóa có tự nhiên không? (Bản dịch do trợ lý viết, **cần bạn đọc**.)

**Danh sách từ bạn hay dùng.** Ghi lại những câu bạn gõ mà **không hiểu** (kể cả cách nói bạn muốn) để tôi thêm vào bộ từ khóa (`docs/specs/text-commands.md`).

5. **Dừng máy chủ (Ctrl+C) và xóa dữ liệu thử**:
   ```powershell
   Remove-Item -Recurse -Force E:\Project\EDP\target\review\g1d6c4\manual
   ```

## 3. Báo tôi

Gửi nhận xét **bằng lời của bạn** (tôi ghi nguyên văn): câu nào hiểu đúng, câu nào sai hoặc không hiểu, bước cơ bản có hợp không (nên tăng hay giảm), bảng đề xuất có dễ dùng không, chữ nào chưa tự nhiên, và **các câu bạn muốn hệ thống hiểu thêm**. Cuối cùng chọn một: **duyệt**, **duyệt có điều kiện**, hoặc **chưa đạt**.

## 4. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt | ghi tiêu chí 5 PASS, đóng GĐ1d6c4 |
| Duyệt có điều kiện | ghi PASS có điều kiện khai báo kèm nhận xét nguyên văn |
| Thiếu từ, câu không hiểu | thêm vào bộ từ khóa (dữ liệu trong `lexicon.ts`), thêm vào bảng test, chạy lại |
| Bước quá nhỏ hoặc quá lớn | đổi hằng số bước cơ bản, chạy lại bộ kiểm tự động |
| Muốn nói chuyện nhiều lượt ("thêm nữa", "bớt đi") | mở việc riêng (cần nhớ ngữ cảnh lệnh trước) |
| Muốn lệnh về xuất, chủ đề, lưu | mở việc riêng |
