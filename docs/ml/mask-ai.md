# Đặc tả Mask AI — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp.

**Cảnh báo trung thực:** tôi không chọn model cụ thể ở đây. Giấy phép của model **và của dữ liệu huấn luyện** quyết định việc dùng thương mại; nhiều model nổi tiếng chỉ cho dùng phi thương mại hoặc được huấn luyện từ tập dữ liệu hạn chế. Danh sách ứng viên và giấy phép ở mục 4 là hiểu biết chung, **phải kiểm tra lại từ nguồn chính thức** trước khi chọn. Cập nhật theo CR-001 (DEC-032, chủ dự án đã duyệt 2026-11-08; BRD, SRS, Diagrams v0.10 đang chờ G5): hệ thống là công cụ nội bộ phục vụ nghiên cứu, không dùng mục đích thương mại và không đưa ra bên khác; giấy phép chỉ phi thương mại không còn tự động loại ứng viên, nhưng hạn chế phải được ghi vào bảng giấy phép (NFR-016), và rủi ro dùng kết quả trong công việc kinh doanh còn mở (RISK-010, chưa có tư vấn pháp lý).

## 1. Nhiệm vụ

| Mask | Mục đích | Ghi chú |
|---|---|---|
| `subject` | Tách chủ thể (người/vật chính) khỏi nền | Nền là phần bù của `subject` |
| `background` | Chỉnh nền độc lập | Lấy từ `subject` đảo ngược, có tinh chỉnh biên |
| `skin` | Chỉnh màu da | Giao của vùng người với phân loại da; loại bỏ tóc, môi, mắt, quần áo trùng màu |
| `brush` | Người dùng vẽ tay (GĐ1d6c3b) | Không cần model; nét vector trong Recipe (`layers[].mask.strokes`), mặt nạ dựng bằng `edp_core::mask_resolve`; cũng dùng để thêm hoặc bớt trên mặt nạ AI; **cọ thông minh** (GĐ1d6c3b2, `snap > 0`) cắt nét theo cạnh vật thể bằng khoảng cách trắc địa trên màu của chính ảnh, không dùng model (spike S-11) |

## 2. Yêu cầu chất lượng (Đề xuất, chờ xác nhận)

| Tiêu chí | Mục tiêu khởi điểm | Cách đo |
|---|---|---|
| Độ chính xác vùng | mIoU ≥ 0,90 cho `subject` trên tập đánh giá của dự án | So với mask gán nhãn tay |
| Độ chính xác biên | Biên không bị "răng cưa" hoặc viền sáng ở tóc/lông khi áp chỉnh sửa mạnh | Duyệt mắt trên bộ ảnh khó |
| Da | Không rò sang tóc/môi/quần áo cùng tông | Duyệt mắt + chỉ số trên tập gán nhãn |
| Độ trễ sinh mask | Đo ở GĐ0/GĐ3, công bố khi có số | Từ lúc yêu cầu đến khi có mask |

Ngưỡng là điểm xuất phát, phải điều chỉnh sau khi có tập đánh giá thật.

## 3. Pipeline

1. **Đầu vào:** proxy (khoảng 2MP), chuẩn hóa theo yêu cầu model.
2. **Suy luận:** `tract-onnx` (thuần Rust, CPU; ADR-012, GĐ2d). ONNX Runtime với CUDA là hướng khi cần GPU, chưa kiểm trên toolchain GNU của dự án.
3. **Hậu xử lý:** làm mịn xác suất thành mask [0,1], tinh chỉnh biên bằng guided filter dựa trên ảnh độ phân giải cao, feather theo `layers[].mask.feather`.
4. **Skin:** lấy `subject` người; trong vùng đó tính xác suất da từ model phân tích (hoặc luật màu trong Oklab ràng buộc bởi vùng mặt/cơ thể) và loại tóc/môi/mắt nếu model cung cấp lớp phân đoạn.
5. **Lưu:** PNG xám 8-bit độ phân giải proxy; khi export, nội suy lên độ phân giải đích và tinh chỉnh biên lần nữa.
6. **Gắn nhãn:** ghi `model_id` và phiên bản vào bản ghi mask (`docs/data/data-model.md`).

Không sinh lại mask khi người dùng không yêu cầu, để kết quả không đổi ngầm.

## 4. Ứng viên model và giấy phép (cần xác minh)

Bảng này liệt kê loại việc và hướng chọn, **không** xác nhận giấy phép.

| Việc | Họ model thường dùng | Điểm cần kiểm tra |
|---|---|---|
| Tách chủ thể/ảnh nền | Các model segmentation/matting phổ biến (ví dụ họ SAM, U²-Net, MODNet, RMBG) | Giấy phép mã nguồn, giấy phép trọng số, điều khoản thương mại; một số bản (ví dụ các bản RMBG) có hạn chế thương mại |
| Phân tích người/da/tóc | Các model human/face parsing | Dữ liệu huấn luyện (nhiều tập như CelebAMask-HQ, LIP có điều khoản nghiên cứu), trọng số kèm theo |
| Tinh chỉnh biên | Guided filter, matting nhỏ | Triển khai tự viết hoặc thư viện giấy phép tự do |

Quy trình chọn:
1. Lập danh sách rút gọn 2–3 ứng viên cho mỗi việc.
2. Với mỗi ứng viên, ghi: nguồn, giấy phép mã, giấy phép trọng số, nguồn dữ liệu huấn luyện và điều khoản, ngày kiểm tra.
3. Loại ứng viên có giấy phép cấm dùng nội bộ cho nghiên cứu phi thương mại, hoặc giấy phép không rõ (NFR-016 theo CR-001). Ứng viên chỉ phi thương mại không còn bị loại chỉ vì lý do đó; ghi hạn chế vào bảng giấy phép. Nếu chưa rõ, coi là không dùng được cho đến khi có xác nhận bằng văn bản hoặc tư vấn pháp lý. (Bản v0.9 loại cả ứng viên phi thương mại, kể cả khi dùng nội bộ trong doanh nghiệp.)
4. Đo chất lượng của các ứng viên còn lại trên tập đánh giá của dự án (mục 5).
5. Ghi quyết định vào ADR.

### Kết quả S-4 và hướng chọn hiện tại (2026-11-08, ghi chú, chưa phải ADR)

- Ứng viên cho mask người (da, tóc, nền): MediaPipe Multiclass Selfie Segmentation 256×256, giấy phép Apache 2.0 ghi trên model card Google (dữ liệu huấn luyện không được nêu), đạt ngưỡng sơ bộ trên 100 ảnh mặt tổng hợp (`docs/spikes/S-4-mediapipe-eval.md`). Lớp da = hợp `face-skin` và `body-skin`; nền = `background`; mask "chủ thể" cho người = phần không phải nền.
- Chưa bao phủ: chủ thể không phải người (ảnh sản phẩm). Hiện dùng cọ theo AC-FR-018-02; ứng viên khác (RMBG-2.0, SAM…) chưa đánh giá. Biên mask 256×256 cần tinh chỉnh (guided filter, mục 4 hàng 3) và chưa đo trên ảnh giống RAW thật.
- Quyết định ghi vào ADR (mục 4 bước 5) làm ở GĐ3, sau khi đo trên ảnh thật.

- GĐ2d (2026-11-14, `docs/gd2/GD2d-results.md`, `docs/spikes/S-6-results.md`): MediaPipe Multiclass chạy trong Rust (`edp-mask`, `.tflite` chuyển ONNX, `tract-onnx`) để tính `skin_fraction`; trên 100 ảnh mặt tổng hợp, tương quan tỷ lệ da với nhãn 0,7085 (tham chiếu numpy độc lập); luật màu Oklab bị loại (tương quan 0,05 đến 0,15). Chưa dùng làm mask vùng (FR-018, GĐ3); chưa đo trên RAW thật có nhãn; ADR cho model mask chốt ở GĐ3 vẫn còn.

Cập nhật GĐ2g:
- Đầu ra model là **logit**; mặt nạ mềm qua softmax: da = p2 + p3, người = 1 − p0.
- `edp-mask::estimate_masks(ảnh, ev)` trả `SkinEstimate` và `SubjectMasks` (mặt nạ mềm cho da, nền và người).
- `person_fraction` là tỷ lệ ô có xác suất người ≥ 0,5 (diện tích), không dùng trung bình mềm vì nền nhiễu khoảng 0,08.
- Số đo S-7 (`docs/spikes/S-7-results.md`): IoU ở ngưỡng 0,5 trung bình 0,828 cho da và 0,965 cho người trên 100 ảnh tổng hợp có nhãn; `x30` có người 12,7% diện tích nhưng da 0,25%.
- Mặt nạ 256 × 256 thô, chưa làm mịn biên (guided filter là việc còn mở); mép có thể viền sáng hoặc tối (xem `docs/gd2/GD2g-results.md`, điểm lệch 3).

## 5. Tập đánh giá

- Do dự án tự xây: ảnh đại diện cho dùng thực tế (chân dung nhiều màu da, ảnh ngoài trời, ngược sáng, tóc/lông, nhóm người, ảnh không có người).
- Ảnh phải có sự đồng ý sử dụng làm dữ liệu đánh giá; không dùng ảnh khách hàng khi chưa được phép.
- Gán nhãn mask bằng tay cho đủ số ảnh để đo ổn định; số lượng cụ thể chốt khi lập kế hoạch GĐ3.
- Đo công bằng giữa các màu da: báo cáo kết quả tách theo nhóm màu da để phát hiện thiên lệch.

## 6. Bảo toàn và tính tái lập

- Model được ghim bằng băm (hash) và phiên bản; tải về qua kênh tin cậy; kiểm tra băm khi khởi động.
- Đổi model là thay đổi có phiên bản, mask cũ giữ nguyên `model_id`; người dùng chủ động sinh lại nếu muốn.

## 7. Giới hạn đã biết

- Không tách đúng ảnh trừu tượng, vật thể trong suốt, tóc rất mảnh trên nền phức tạp: cung cấp công cụ cọ.
- Không bảo đảm nhận diện đúng mọi màu da và điều kiện chiếu sáng: phải đo và công bố kết quả theo nhóm.
- Sinh mask trên CPU chậm hơn nhiều; đo và hiển thị thời gian chờ cho người dùng.

## Cọ và tinh chỉnh mặt nạ (GĐ1d6c3b)

GĐ1d9a (2026-11-23, `docs/gd1/GD1d9a-results.md`, spike `docs/spikes/S-13-results.md`): thêm vùng **Quần áo** = xác suất mềm **lớp 4** của cùng model (cùng lần chạy và softmax, không thêm model); IoU 0,916 trên 100 ảnh tổng hợp có nhãn (gộp lớp 5 còn 0,886; tóc lớp 1 là 0,81, chưa dùng); `EDPMASKS` version 2 có ba mặt phẳng `skin`, `person`, `clothes`; mỗi lần áp chủ đề (ảnh có người) Recipe có lớp `auto-clothes` trung tính. Chưa đo trên RAW thật.

GĐ1d9b (2026-11-23, `docs/gd1/GD1d9b-results.md`): thêm vùng **Tóc** = xác suất mềm **lớp 1** của cùng model (IoU 0,81 ở S-13, thấp hơn Quần áo); `EDPMASKS` **version 3** có bốn mặt phẳng `skin`, `person`, `clothes`, `hair`; **không** có lớp `auto-hair` khi áp chủ đề (chỉ có khi người dùng chọn Hair).

Spec `docs/superpowers/specs/2026-11-19-edp-gd1d6c3b-brush-design.md`. Mặt nạ AI 256×256 là mặt nạ gốc của lớp `skin`, `background`, `subject`; cọ (`add`, `erase`), Expand và Feather áp lên mặt nạ gốc đó (hoặc lên mặt nạ rỗng với vùng tự vẽ `brush`) ở lưới cố định cạnh dài 1024, rồi engine áp `invert` và `opacity`. Guided filter không cải thiện (S-8) nên sửa lỗi biên bằng cọ và Feather. Mô hình chỉ chạy khi có lớp bật thuộc loại AI; Recipe chỉ có vùng tự vẽ thì không chạy mô hình.
