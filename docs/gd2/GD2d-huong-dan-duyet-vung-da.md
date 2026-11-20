# GĐ2d — Hướng dẫn duyệt bằng mắt: vùng da và `skin_fraction` (tiêu chí 7)

Dành cho chủ dự án khi xem các bảng ghép ở `E:\Project\EDP\target\review\g2d`. GĐ2d tính **tỷ lệ diện tích ảnh là da** (`skin_fraction`) bằng model phân đoạn người MediaPipe (chạy trên máy này, không gửi ảnh ra ngoài) để luật bảo vệ da `protect-skin` của bốn chủ đề (`neutral-muse`, `elegant`, `dreamy-muse`, `warm-film`) hoạt động trở lại. Luật chỉ chạy khi `skin_fraction > 0,05` và chỉ kẹp độ bão hòa của dải cam xuống biên của luật.

**Controller (tôi) không mở ảnh; chỉ đọc số.** Bạn là người duy nhất xem bảng ghép. Ảnh bổ sung gọi bằng mã `x01` đến `x37`; bảng ánh xạ mã → tên tệp nằm ở `target\review\g2d\ext\mapping.csv` (cục bộ).

## 1. Bạn cần quyết gì

1. **Vùng da tô hồng có đúng không?** (ô thứ ba của mỗi bảng ghép) Có tô nhầm tóc, quần áo, vật màu cam, nền hay bỏ sót da không? Chỉ cần nhận xét chung: "đúng", "tô thừa ở ...", "bỏ sót ...".
2. **`skin_fraction` từng ảnh có hợp lý không?** (bảng ở mục 3) Ví dụ ảnh có người nhưng số rất nhỏ, hoặc ảnh không có người nhưng số lớn.
3. **Ngưỡng 0,05:** ở bộ ảnh bổ sung chỉ 5 trong 37 ảnh vượt ngưỡng và 12 ảnh nằm trong 0,02 đến 0,05. Bạn thấy ảnh nào trong nhóm 12 ảnh đó có người mà luật nên chạy? (Tôi **chưa chỉnh ngưỡng**; chỉ ghi nhận để bạn quyết định.)
4. Chốt kết quả: duyệt như hiện tại, hoặc nêu chỗ cần chỉnh.

## 2. Nên xem tệp nào

**Sáu ảnh cũ** (`target\review\g2d\skin\contact_<tên>.png`, `<tên>` là `nef`, `arw`, `cr2`, `cr3`, `r6`, `white`): mỗi tệp là lưới **3 cột × 1 hàng**, mỗi ô cạnh dài 640 px:

| Cột 1 | Cột 2 | Cột 3 |
|---|---|---|
| Chủ đề `neutral-muse` **không có** `skin_fraction` (như GĐ2c: luật `protect-skin` bị bỏ qua) | Chủ đề `neutral-muse` **có** `skin_fraction` | Ảnh cột 2 với **vùng da tô hồng** (40%) từ bản đồ phân đoạn |

**Cột 1 và cột 2 giống hệt nhau ở cả sáu ảnh.** Luật được áp (ở `nef`, `arw`, `cr3`) nhưng không đổi Recipe vì độ bão hòa cam của chủ đề (−6) đã nằm sẵn trong biên của luật. Đây là kết quả đúng, không phải lỗi: luật là lớp bảo vệ, chỉ có tác dụng khi chủ đề hay ảnh đẩy cam vượt biên. Điều cần duyệt là **ô thứ ba** (vùng da).

**Bộ ảnh bổ sung 37 RAW** (`target\review\g2d\ext\<mã>\contact_<mã>.png`, cùng bố cục 3 ô): tôi chọn danh sách ngắn **theo số**, không theo nội dung ảnh:

| Nhóm | Mã |
|---|---|
| Năm ảnh trên ngưỡng 0,05 | `x08`, `x07`, `x14`, `x35`, `x25` |
| Sát dưới ngưỡng (0,03 đến 0,05) | `x20`, `x26`, `x01` |
| Gần 0 | `x34`, `x30` |

Bạn xem thêm mã nào tùy ý. Bảng đầy đủ: `target\review\g2d\ext\summary.csv` (mã, định dạng, hãng và model máy, kích thước, `skin_fraction`, trạng thái `protect-skin`, EV, thời gian).

## 3. Số đo của controller

**Sáu ảnh cũ** (`target\review\g2d\skin\report.json`; EV chuẩn hóa; `protect-skin` ở `neutral-muse`):

| Ảnh | `skin_fraction` | `protect-skin` | `orange.sat` không có và có `skin_fraction` |
|---|---|---|---|
| `nef` | 0,1491 | áp | −6,0 và −6,0 |
| `arw` | 0,0673 | áp | −6,0 và −6,0 |
| `cr2` | 0,0017 | không khớp | −6,0 và −6,0 |
| `cr3` | 0,1746 | áp | −6,0 và −6,0 |
| `r6` | 0,0437 | không khớp | −6,0 và −6,0 |
| `white` (ảnh sản phẩm nền trắng) | 0,0000 | không khớp | −6,0 và −6,0 |

**100 ảnh mặt tổng hợp có nhãn:** `skin_fraction` của chương trình khớp bản numpy độc lập (chênh 0); tương quan với tỷ lệ da theo nhãn **0,7085**, sai số tuyệt đối trung bình 0,0186, lệch +0,0176 (ảnh tổng hợp, cả 100 ảnh đều là chân dung).

**Bộ ảnh bổ sung (37 RAW, không có nhãn):** 37/37 chạy được; `skin_fraction` nhỏ nhất 0,0008, trung vị 0,0155, lớn nhất 0,2064; 20 ảnh dưới 0,02, 12 ảnh từ 0,02 đến 0,05, 5 ảnh trên 0,05 (đã chạy chính thức ở Task 5, trùng từng số với lần chạy thử của controller).

## 4. Những giới hạn cần biết khi xem

- **Không có đáp án đúng cho ảnh RAW** (không nhãn da): "đúng" ở đây là model chạy giống bản Python độc lập, tương quan tốt trên ảnh tổng hợp, và mắt bạn thấy vùng tô hợp lý.
- **Ngưỡng 0,05 chưa hiệu chỉnh trên ảnh thật.** Ảnh toàn thân hoặc người nhỏ trong khung có `skin_fraction` thấp nên luật không chạy.
- **Model có thể nhầm** (S-4): râu, kính, mũ coi là da hoặc tóc; vật màu cam lớn coi là da. Giấy phép: model card ghi Apache 2.0, không nêu dữ liệu huấn luyện; chưa đo công bằng theo tông da (`models\MODEL.md`).
- **Luật hiện không đổi Recipe** trên 6 ảnh cũ. Tác dụng thật chỉ xuất hiện khi chủ đề hoặc người dùng đẩy cam vượt biên.
- Chỉ CPU: khoảng 13 giây giải mã và 5 giây suy luận mỗi ảnh 40 đến 60 MP (chưa tối ưu).
- Nguồn gốc và giấy phép của 37 ảnh bổ sung chưa rõ (nhiều tệp ghi "stock suu tam"); bạn đã xác nhận dùng nội bộ (spec D7).

## 5. Tiêu chí duyệt (đề xuất, spec GĐ2d mục 7 tiêu chí 7)

1. Vùng da tô không sai nặng (không tô cả nền hay quần áo thành da).
2. `skin_fraction` không có ca vô lý rõ ràng (ảnh không người mà số lớn; ảnh nhiều da mà số gần 0).
3. Luật `protect-skin` không làm xấu ảnh (hiện không đổi Recipe).

## 6. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt như hiện tại | ghi kết quả (PASS, có điều kiện khai báo nếu nhận xét chung hoặc ít ảnh), cập nhật tài liệu (ADR-012, `architecture.md`, `mask-ai.md`, `themes.md`, `recipe-theme.md`), đóng GĐ2d |
| Muốn chỉnh ngưỡng (ví dụ hạ 0,05 xuống 0,03) | ghi vào spec, đổi `value` trong `theme.json` của bốn chủ đề (tăng `version` chủ đề), chạy lại `skin_review` và `theme_review`, sinh lại bảng cho bạn xem |
| Vùng da sai nặng | điều tra theo `superpowers:systematic-debugging` (cách chuẩn bị ảnh, model, ánh xạ lớp) rồi mới chỉnh |
| Cần thêm ảnh | bạn thêm vào `spikes\samples`; tôi chạy lại `tools\mask\skin_extended.py` |
