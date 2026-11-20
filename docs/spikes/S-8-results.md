# S-8: guided filter cho mép mặt nạ (GĐ2i)

Ngày 2026-11-15. Kết quả: **PENDING_OWNER → chủ dự án đã chọn (xem "Quyết định")**; không cài vào engine.

## Câu hỏi

Mặt nạ da và người của `edp-mask` là lưới 256 × 256, engine phóng song tuyến tính lên khi dùng (GĐ2g, `Mask::sample`). Guided filter (He và cộng sự, bản xám, dẫn đường bằng luma mã hóa của chính ảnh) có làm mép mặt nạ tốt hơn không?

## Cách đo

- Phần A (số đo): 100 ảnh tổng hợp FaceSynthetics 512 × 512 có nhãn đầy đủ độ phân giải (cùng bộ S-4, S-7). So sánh phóng song tuyến tính (hiện tại) với guided filter, lưới bán kính (2, 4, 8, 16) px × eps (1e-4, 1e-3, 1e-2, 1e-1). Chỉ số: IoU ở ngưỡng 0,5, độ chính xác trong dải biên (cách biên nhãn tối đa 4 px), sai số tuyệt đối trung bình.
- Phần B (xem bằng mắt): 5 ảnh RAW (`nef`, `x07`, `x30`, `x13`, `arw`), mỗi bảng 2 hàng (da, người) × 4 cột (ảnh | song tuyến tính | guided r8 eps 1e-3 | guided r16 eps 1e-2), ở `target\review\g2h\s8view`.
- Mã: `tools/mask/guided_probe.py`, `tools/mask/guided_view.py` (mã thăm dò, chỉ in số hoặc ghi tệp ảnh).

## Số đo (phần A)

| | IoU da | IoU người | Độ chính xác dải biên (da / người) |
|---|---|---|---|
| Song tuyến tính (hiện tại) | 0,8215 | 0,9668 | 0,704 / 0,856 |
| Tốt nhất theo IoU da: r2 eps 1e-4 | 0,8224 | 0,9666 | 0,707 / 0,854 |
| Tốt nhất theo IoU người: r4 eps 1e-1 | 0,8204 | 0,9671 | 0,699 / 0,857 |
| r8 eps 1e-3 (cột 3) | 0,8190 | 0,9654 | 0,697 / 0,843 |
| r16 eps 1e-2 (cột 4) | 0,8089 | 0,9633 | 0,672 / 0,828 |

Guided filter mất 0,0355 giây mỗi lần ở 512 × 512 (CPU, Python, scipy). Chênh IoU tốt nhất so với hiện tại là +0,0009 (da) và +0,0003 (người): không đáng kể. Bán kính 8 và 16 làm IoU thấp hơn hiện tại ở 71 đến 87 trên 100 ảnh.

**Giới hạn:** dữ liệu có nhãn chỉ phóng 2 lần (256 → 512), RAW thật phóng 4 đến 25 lần; lỗi mặt nạ chủ yếu là sai số của model chứ không phải do phóng lưới; không đo được trên RAW vì không có nhãn.

## Phần B (chủ dự án xem)

Nhận xét của chủ dự án: cột 2 (song tuyến tính, hiện tại) **vẽ theo viền khá tốt**; cột 3 (r8 eps 1e-3) muốn giữ để làm kiểu mép mềm dạng "glowing"; cột 4 (r16 eps 1e-2) **loại** vì nhòe vào phần bên trong mặt nạ da và làm mờ đường viền.

## Quyết định (chủ dự án, 2026-11-15)

- Không đổi mặt nạ tự động của GĐ2g (giữ song tuyến tính). **GĐ2i không cài đặt.**
- Cột 3 (guided filter r8, eps 1e-3, dẫn đường bằng luma mã hóa) ghi nhận là mức "mép mềm" được chọn, làm tùy chọn cho giao diện cọ và tinh chỉnh mặt nạ (FR-019, GĐ3). Cột 4 bị loại. Chưa có spec: cần brainstorm, spec và plan khi làm GĐ3.
- Số đo cho thấy cột 3 không cải thiện độ chính xác với nhãn (IoU da 0,8190, thấp hơn 0,8215): đây là lựa chọn thẩm mỹ, không phải sửa lỗi.
