# S-13 — Mặt nạ Quần áo và Tóc của MediaPipe Multiclass (2026-11-20)

**Kết quả: PASS cho Quần áo (lớp 4); Tóc đo ghi nhận, chưa dùng.** Spike ném đi (mã ở scratchpad của phiên, tóm tắt số ở đây; dữ liệu `target\review\g1d8a\clothes_probe.json`).

Câu hỏi: lớp quần áo (lớp 4) và tóc (lớp 1) của model đang dùng có đủ tốt làm mặt nạ vùng không? Yêu cầu của chủ dự án 2026-11-20: thêm mặt nạ thân và quần áo không phải da.

Phương pháp: 100 ảnh tổng hợp có nhãn FaceSynthetics (bộ dùng ở S-4 và S-7, `spikes/samples/masks_eval/facesynthetics_100_raw`), ảnh sRGB 512 thu về 256×256 bằng trung bình diện tích (BOX), mã hóa `2v − 1`, chạy `models/selfie_multiclass_256x256.onnx` bằng onnxruntime CPU, softmax theo ô, ngưỡng 0,5, so với nhãn thu về 256×256 gần nhất; bỏ pixel nhãn 255. Nhãn theo danh sách FaceSynthetics (nhất quán với id S-4 đã dùng: 13 HAIR, 12 NECK): **15 quần áo** (giả định về id này lấy từ danh sách nhãn của bộ dữ liệu, không kiểm lại bằng nguồn trong phiên này), 13 tóc, 14 râu, 16 kính, 17 mũ, 18 khẩu trang.

| Dự đoán | Nhãn | IoU trung bình | Số ảnh |
|---|---|---|---|
| lớp 4 | quần áo | **0,9161** | 100 (cả 100 ảnh có quần áo ≥ 1% diện tích) |
| lớp 4 + lớp 5 | quần áo | 0,8863 | 100 |
| lớp 1 | tóc | 0,8105 | 98 (2 ảnh cả hai rỗng) |
| lớp 1 + 4 + 5 | tóc, râu, quần áo, kính, mũ, khẩu trang | 0,8828 | 100 |

Quyết định: dùng **lớp 4 một mình** cho vùng Quần áo (IoU cao hơn khi gộp lớp 5). So sánh: Da 0,83 và Người 0,97 (S-7). Tóc 0,81 thấp nhất, để việc sau.

Giới hạn: 100/100 là chân dung tổng hợp (ngực trở lên), chưa có RAW thật có nhãn; chưa đo toàn thân, nhiều người, đồ trùng màu da; không đo theo tông da hay loại trang phục.
