# S-7: mặt nạ mềm từ MediaPipe Multiclass cho lớp da và lớp người

Ngày: 2026-11-14. Số liệu thô: `docs/spikes/S-7.json`. Mã spike (mã ném đi): `tools/mask/subject_probe.py`, dùng bước chuẩn bị ảnh của `tools/mask/skin_reference.py` (GĐ2d). Bằng chứng trung gian: `target\review\g2g\s7\s7_summary.json`, `target\review\g2g\s7\s7_images.csv`.

## Câu hỏi

Mặt nạ mềm từ model MediaPipe Multiclass có đủ tốt để dẫn lớp da và lớp nền (spec GĐ2g mục 3.8)?

## Kết luận ngắn

- **Kết quả: PASS, kèm giới hạn.** Mặt nạ mềm lấy qua softmax của logit; ngưỡng cứng và IoU trên 100 ảnh tổng hợp có nhãn ở mức chấp nhận được cho lớp người và lớp da.
- Không dùng trung bình mềm của mặt nạ người làm `person_fraction` (nền nhiễu khoảng 0,08). Dùng tỷ lệ ô có xác suất người ≥ 0,5.
- Chốt ngưỡng: `person_fraction` = tỷ lệ ô có xác suất người ≥ 0,5; `min_person_fraction` = 0,05; `SKIN_MIN_FRACTION` = 0,0025 (spec mục 9 R2 và R5).

## Số đo

Các số dưới đây là của controller, lấy từ `target\review\g2g\s7\s7_summary.json` (lệnh `tools/mask/subject_probe.py` đầy đủ, controller đã chạy; Task 1 không chạy lại vì mất khoảng 35 phút). Task 1 đã kiểm tra số trong `s7_summary.json` khớp với các số ở đây.

1. **Đầu ra là logit.** Tổng 6 lớp thô từ −3,60 đến 2,45. Sau softmax (f64), tổng của mỗi ô từ 0,9999999999999994 đến 1,0000000000000007. Mặt nạ mềm lấy qua softmax.
2. **100 ảnh tổng hợp có nhãn (FaceSynthetics, S-4):**
   - IoU ở ngưỡng 0,5, trung bình: **0,828** cho da (trung vị 0,863); **0,965** cho người (trung vị 0,984).
   - IoU mềm (tổng min ÷ tổng max), trung bình: 0,625 cho da; 0,829 cho người.
   - Tỷ lệ ô ở vùng chuyển (xác suất giữa 0,2 và 0,8), trung bình: 0,018 (da); 0,017 (người).
3. **42 ảnh RAW (42/42 chạy được)**, trung bình mềm của mặt nạ người tại các phân vị 0, 10%, 25%, 50%, 75%, 90%, 100%: 0,090; 0,139; 0,174; 0,294; 0,432; 0,447; 0,763. Nền nhiễu khoảng 0,08 nên không dùng trung bình mềm làm `person_fraction`.
   - Diện tích mặt nạ người (≥ 0,5) có trung vị 0,233, nhỏ nhất 0,007 (`cr2`). Có 2 ảnh dưới 0,05 (`cr2` 0,007, `x22` 0,033), 8 ảnh dưới 0,08, 11 ảnh dưới 0,10.
   - Diện tích da (≥ 0,5): 1 ảnh dưới 0,0025 (`cr2` 0,0015), 5 ảnh dưới 0,005, 14 ảnh dưới 0,01.
4. **Ảnh cụ thể** (EV chuẩn hóa; diện tích người ≥ 0,5; diện tích da ≥ 0,5):

   | Mã | EV | Người ≥ 0,5 | Da ≥ 0,5 |
   |---|---|---|---|
   | nef | +2,00 | 0,388 | 0,148 |
   | x07 | +1,39 | 0,405 | 0,074 |
   | x30 | +2,00 | 0,127 | 0,0025 |
   | x13 | −0,48 | 0,383 | 0,039 |
   | x28 | +1,01 | 0,095 | 0,0044 |
   | x32 | +1,29 | 0,350 | 0,051 |
   | x04 | +2,00 | 0,099 | 0,0090 |

   `x30`: model thấy người (12,7% diện tích) dù da chỉ 0,25%. Điều kiện dừng của spec (người dưới 0,02) không xảy ra.
5. **Chốt ngưỡng** (spec mục 9 R2 và R5): `person_fraction` là tỷ lệ ô có xác suất người ≥ 0,5; `min_person_fraction` 0,05; `SKIN_MIN_FRACTION` 0,0025.

## Giới hạn

- Nhãn chỉ có trên ảnh tổng hợp (100/100 là chân dung).
- 42 ảnh RAW không có nhãn.
- Chưa có ảnh không có người để đo âm tính.
- Chưa đo công bằng theo tông da.
- Chỉ CPU.
- Ảnh được gọi bằng mã `xNN` hoặc `nef`, `arw`, `cr2`, `cr3`, `r6`; không ghi tên tệp RAW.

## Việc còn mở

- Đánh giá trên ảnh RAW có nhãn người và da (chưa có).
- Ảnh không có người để đo âm tính.
- Đo công bằng theo tông da.
- Tiêu chí duyệt bằng mắt của lớp da và lớp nền thuộc Task 7 (GD2g-results).
