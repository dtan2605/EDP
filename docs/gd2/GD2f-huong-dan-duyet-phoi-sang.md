# GĐ2f — Hướng dẫn duyệt bằng mắt: phơi sáng ảnh tương phản cao và ngược sáng (tiêu chí 7)

Dành cho chủ dự án. GĐ2f đưa **biến thể E** (bạn đã xem và khen trên chủ đề `neutral-muse`) vào hệ thống cho **cả 5 chủ đề**:
- **Chuẩn hóa phơi sáng:** nâng sáng tối đa **2 EV** (trước là 4) và cho phép tối đa **15%** điểm ảnh chạm trần (trước là 5%).
- **Ba luật tông** thêm vào mỗi chủ đề: nâng bóng +25 khi vùng tối quá sâu; hạ vùng sáng −25 khi vùng sáng sát cháy; hạ thêm −15 khi cháy hơn 2% điểm ảnh (`studio-pro` đã có sẵn luật −15 nên không thêm). `version` của 5 chủ đề lên 2.

**Controller (tôi) không mở ảnh; chỉ đọc số.** Bạn là người duy nhất xem ảnh. Ảnh gọi bằng mã `xNN` (ánh xạ ở `target\review\g2d\ext\mapping.csv`), hoặc `nef`, `arw`.

## 1. Bạn cần quyết gì

1. **Ảnh lỗi đã tốt hơn chưa?** `x13`, `x14` (trước còn tối), `x22`, `x30` (trước cháy sáng, `x30` mất vibe): cột MỚI có đúng ý bạn không, ở **cả 5 chủ đề** hay chỉ `neutral-muse`?
2. **Các ảnh sáng lên nhiều nhất có bị quá tay không?** `x28`, `x32`, `x07`, `x04`, `arw`: ở lần chạy thử, các ảnh này sáng hơn rất nhiều (độ sáng trung bình mới 0,35 đến 0,58; `x28` có vùng sáng gấp 4 lần mức trần). Bạn chưa xem các ảnh này.
3. **Ảnh đối chiếu không xấu đi** (`x01`, `x08`, `nef`) ở cả 5 chủ đề.
4. **Chủ đề nào cần chỉnh luật riêng?** Đặc biệt `elegant` (cố ý tối, tương phản cao, nay có thêm luật nâng bóng) và `studio-pro` (nền trắng): nêu chủ đề và ảnh có vấn đề.
5. Chốt kết quả: duyệt như hiện tại, hoặc nêu cách chỉnh.

## 2. Nên xem tệp nào

Thư mục `E:\Project\EDP\target\review\g2f\sheets`, **12 tệp** `<mã>_so_sanh.jpg`. Mỗi tệp có **5 hàng** (mỗi hàng một chủ đề: `studio-pro`, `dreamy-muse`, `neutral-muse`, `elegant`, `warm-film`); trong mỗi hàng, **trái là CŨ (GĐ2e)**, **phải là MỚI (GĐ2f)**, có nhãn.

| Nhóm | Mã |
|---|---|
| Ảnh lỗi bạn đã nêu | `x13`, `x14`, `x22`, `x30` |
| Ảnh đối chiếu (bạn đã xem ở GĐ2e) | `x01`, `x07`, `x08`, `nef` |
| Ảnh sáng lên nhiều nhất (bạn **chưa** xem) | `x28`, `x32`, `x04`, `arw` |

Ảnh đơn từng chủ đề, cũ và mới: `target\review\g2f\cmp\<mã>_<chủ đề>_cu.jpg` và `_moi.jpg` (cạnh dài 1000 px). Lần chạy 42 ảnh với `neutral-muse` (ảnh xuất đầy đủ, bản xem trước, báo cáo): `target\review\g2f\run42`.

## 3. Số đo của controller

**EV chuẩn hóa của `neutral-muse` (cũ → mới), 12 ảnh:**

| Ảnh | EV cũ → mới | Ghi chú |
|---|---|---|
| `x13` | −1,32 → −0,48 | nâng 0,84 EV; độ sáng trung bình 0,19 → 0,35 |
| `x14` | −1,34 → −0,71 | nâng 0,63 EV; 0,22 → 0,34 |
| `x22` | +3,14 → +2,00 | hạ (đạt giới hạn nâng 2 EV); chạm trần 2,8% → 1,2% |
| `x30` | +3,25 → +2,00 | hạ; chạm trần 4,4% → 2,4% |
| `x01` | +1,26 → +1,37 | gần như giữ |
| `x07` | −0,09 → +1,39 | sáng lên nhiều; độ sáng trung bình 0,49; 14,9% chạm trần |
| `x08` | −0,75 → −0,07 | 0,23 → 0,37 |
| `nef` | +2,17 → +2,00 | hạ nhẹ |
| `x28` | −1,09 → +1,01 | **sáng lên nhiều nhất** (+2,1 EV); độ sáng trung bình 0,58; vùng sáng tới 4,19 |
| `x32` | −0,29 → +1,29 | độ sáng trung bình 0,53; 14,9% chạm trần |
| `x04` | +0,77 → +2,00 | 11,3% chạm trần |
| `arw` | +0,91 → +2,00 | 9,9% chạm trần |

**Bộ 42 ảnh** (`edp-auto`, `neutral-muse`; số của lần chạy thử, lần chạy chính thức xác nhận lại): 25 ảnh đổi EV hơn 0,25; EV đổi trung bình +0,37; EV mới nằm trong [−0,71, +2,00]; 14 ảnh chạm giới hạn nâng 2 EV; ràng buộc EV: cũ `Highlights` 31 ảnh, `None` 11 ảnh; mới `None` 18, `MaxEv` 14, `Highlights` 10. 42/42 chạy được, kiểm độc lập 0 hỏng.

## 4. Những giới hạn cần biết khi xem

- **Chỉ `neutral-muse` đã được bạn xem với biến thể E**; bốn chủ đề còn lại chưa. Luật tông giống nhau ở cả 5 chủ đề nhưng mỗi chủ đề có tông nền và phong cách khác.
- **Cho 15% điểm ảnh chạm trần là rủi ro lớn nhất:** vùng sáng có thể cháy nhiều hơn ở ảnh bạn chưa xem; luật tông chỉ nén vùng sáng bằng `highlights` (tối đa −50) và `whites`.
- Ngưỡng và mức cộng của luật tông suy từ 4 ảnh lỗi (nguy cơ khớp quá mức); chưa kiểm trên ảnh nền trắng RAW thật.
- Ảnh cần nâng hơn +2 EV (như `x22`, `x30`) chỉ được nâng +2 nên tối hơn mức trung vị; bạn đã thấy tốt ở biến thể E.
- Không có đáp án đúng về thẩm mỹ; chỉ bạn xem ảnh.

## 5. Tiêu chí duyệt (đề xuất, spec GĐ2f mục 7 tiêu chí 7)

1. Ảnh lỗi đã tốt hơn rõ rệt (`x13`, `x14` bớt tối; `x22`, `x30` bớt cháy).
2. Ảnh đối chiếu và ảnh sáng lên nhiều nhất không bị cháy sáng hay tối nặng hơn bản cũ một cách rõ ràng.
3. Mỗi chủ đề không xấu đi rõ ràng; chủ đề nào cần chỉnh thì bạn nêu.

## 6. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt như hiện tại | ghi kết quả (PASS, có điều kiện khai báo nếu chỉ nhận xét chung), cập nhật tài liệu (`themes.md`, `recipe-theme.md`, `color-pipeline.md`), đóng GĐ2f |
| Một chủ đề xấu đi (ví dụ `elegant` bị nâng bóng) | chỉnh luật riêng của chủ đề đó (bỏ hoặc đổi mức luật, tăng `version`), chạy lại `exposure_compare`, sinh lại bảng cho bạn xem |
| Ảnh quá sáng ở nhóm 15% chạm trần (ví dụ `x28`) | điều tra theo `superpowers:systematic-debugging`: hạ `clip_limit` (ví dụ 10%) hoặc mạnh tay hơn với luật nén vùng sáng, rồi so lại trên 12 ảnh |
| Muốn tham số khác theo từng chủ đề | mở việc riêng (tham số chuẩn hóa theo từng chủ đề, spec D6) |

## 7. Kết quả duyệt

Đã duyệt ngày 2026-11-14: đóng GĐ2f có điều kiện, giữ biến thể E nguyên văn. Bốn ảnh còn vấn đề chuyển sang GĐ2g. Chi tiết và số đo ở `docs/gd2/GD2f-results.md`.
