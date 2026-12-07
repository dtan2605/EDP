# Spike S-15 — Xóa vật thể và bù nền (inpainting cục bộ): kết quả

Ngày: 2026-11-25. Liên quan: CR-005 (đề xuất, [CR-004-005](../srs/CR-004-005-bo-hang-loat-va-xoa-vat-the.md)). Mã ném đi: `spikes/s15_inpaint/s15.py`, `crates/edp-mask/examples/s15_tract_probe.rs` (xóa sau spike). Ảnh thử: ảnh JPEG của chủ dự án (5568×3712, chứa người; chạy hoàn toàn trên máy, không gửi ra ngoài), lưu tạm ở `target\review\s15\` (không đưa vào kho). Mô hình tải về `E:\tools\models\s15\` (ngoài kho).

## Câu hỏi
1. Cách nào xóa được vật thể nhỏ mà ngoài vùng không đổi, và ở chỗ khó (tóc, tay, mặt) không lỗi?
2. Giấy phép có cho dùng nội bộ nghiên cứu (NFR-016) không?
3. Runtime của dự án (`tract-onnx`, ADR-012) có chạy được không, nhanh cỡ nào?

## Phương pháp
Mỗi điểm thử che một đốm tròn bán kính r (35 px cỡ con ruồi, và 60 px) ở chỗ **còn nguyên** của ảnh (có đáp án), vá trên vùng cắt 512×512 quanh đốm, dán lại **chỉ trong vùng che** (mép mềm 3 px), đo sai lệch tuyệt đối trung bình (MAE, bậc 8-bit) và PSNR trong vùng so với ảnh gốc, và xem bằng mắt. Điểm: mép tóc trên nền cỏ (`hair_L`), sợi tóc (`hair_R`), ngón tay (`finger_L`), mép ngón tay sát tóc (`finger_R`), cánh mũi (`cheek`), môi (`lip`), mi mắt (`eye`), mép hình con bướm trên dải sash (`sash_S`), mặt đường (`ground`); và **con ruồi thật** trên chân váy (4258, 3391), không có đáp án, chỉ xem bằng mắt.
Phương pháp: OpenCV Telea và Navier–Stokes (không mô hình), **MI-GAN** (ONNX pipeline v2, 512, u8), **LaMa** (bản ONNX của OpenCV `inpainting_lama_2025jan.onnx`, 512×512 f32), và LaMa có chỉnh tông mép (vá rộng thêm 6 px, đo lệch trên vành biết đáp án, nội suy điều hòa vào trong).

## Giấy phép (nguồn chính thức, đọc 2026-11-25)
- MI-GAN: mã **MIT** ([LICENSE](https://raw.githubusercontent.com/Picsart-AI-Research/MI-GAN/main/LICENSE)), trọng số **MIT** ([LICENSE-WEIGHTS](https://raw.githubusercontent.com/Picsart-AI-Research/MI-GAN/main/LICENSE-WEIGHTS)).
- LaMa gốc (Samsung Research): mã **Apache-2.0** ([LICENSE](https://raw.githubusercontent.com/advimman/lama/main/LICENSE)); README **không nêu** điều khoản trọng số. Bản ONNX dùng ở đây do OpenCV đóng gói: "All files in this directory are licensed under Apache License" ([README](https://huggingface.co/opencv/inpainting_lama/resolve/main/README.md), [LICENSE](https://huggingface.co/opencv/inpainting_lama/resolve/main/LICENSE)).
- Dữ liệu huấn luyện (Places2, FFHQ, CelebA-HQ): các repo **không nêu** điều khoản. Dự án là công cụ nội bộ nghiên cứu (CR-001, DEC-032); chưa có tư vấn pháp lý (RISK-010).
- SHA-256: `inpainting_lama_2025jan.onnx` 7df918ac3921d3daf0aae1d219776cf0dc4e4935f035af81841b40adcf74fdf2 (92 591 623 byte); `migan_pipeline_v2.onnx` 6f1f3530a1a2324b19752018ce756088b07973cda8d7d890034ace5c8a48c40b (28 079 181 byte).

## Kết quả (onnxruntime 1.24.4 CPU trong Python cho mô hình; chỉ để so chất lượng)
MAE trong vùng (thấp hơn là tốt hơn), r = 35 / r = 60:

| điểm | Telea | NS | MI-GAN | **LaMa** |
|---|---|---|---|---|
| hair_L | 3,35 / 13,74 | 2,12 / 11,05 | 2,95 / 9,76 | 2,28 / **5,79** |
| hair_R (sợi tóc) | 45,03 / 50,74 | 47,58 / 47,99 | 26,95 / 35,76 | **21,37 / 19,63** |
| finger_L | 27,34 / 37,43 | 26,27 / 43,36 | 11,16 / 14,18 | **5,56** / 15,94 |
| finger_R (ngón sát tóc) | 15,23 / 49,00 | 20,48 / 53,92 | 12,41 / 22,20 | **7,43 / 16,39** |
| cheek | 7,24 / **5,94** | 6,53 / 7,22 | 6,46 / 9,13 | 7,21 / 12,35 |
| lip | 26,63 / 32,47 | 20,27 / 31,74 | 17,13 / 17,94 | **13,58** / 19,20 |
| eye | 39,28 / 24,98 | 36,96 / 22,54 | 32,30 / 28,31 | **27,65** / 23,68 |
| sash_S | 36,73 / 50,14 | 40,06 / 54,50 | 38,93 / 44,54 | 43,59 / **39,61** |
| ground | 1,88 / 2,66 | 1,89 / 2,10 | 1,86 / 2,15 | 2,19 / 2,27 |

- **Ngoài vùng che: không đổi một bậc nào** ở mọi phương pháp (`outside_max` 0), do chỉ dán trong vùng.
- Bằng mắt (`target\review\s15\S15_sheet_run2.jpg`): **LaMa dựng lại sợi tóc, mép ngón tay sát tóc, môi và hàng mi trông tự nhiên** (khác bản gốc nhưng hợp lý); **MI-GAN** để lại vệt, đường nứt, lệch màu ở tóc, môi, mắt; Telea và NS cho đốm nhòe ở chỗ có cấu trúc. Mép hình in (con bướm trên sash) không phương pháp nào dựng đúng.
- **Con ruồi trên váy trắng:** cả bốn đều xóa được; Telea và NS **liền mạch**; MI-GAN và LaMa để lại **vòng tròn hơi lệch tông** thấy được khi phóng to; LaMa có chỉnh tông mép bớt vòng tròn gần hết nhưng ở chỗ khó lại kém LaMa thuần (MAE tăng 0,1 đến 8,4 vì phải vá rộng hơn).
- **Chọn tự động theo độ phẳng:** độ lệch chuẩn luma ở vành 3–15 px ngoài vùng < 6 bậc thì dùng Telea, ngược lại LaMa thuần: MAE trung bình 18 ca 15,94 (LaMa thuần 15,87, Telea 26,10); con ruồi (độ lệch 0,1) đi Telea nên liền mạch. Ngưỡng 6 là đề xuất của trợ lý, rút từ 19 ca trên một ảnh.
- Thời gian (onnxruntime CPU, vùng 512×512): Telea 12–33 ms, MI-GAN khoảng 1,1–1,5 s, LaMa khoảng 3,2–3,9 s.

## Runtime trong Rust (`tract-onnx` 0.23.10, ví dụ `s15_tract_probe` bản release, đã xóa sau khi đo)
- **LaMa của OpenCV (`inpainting_lama_2025jan.onnx`): KHÔNG chạy** — tệp là bản lượng tử hóa theo khối; tract báo `DequantizeLinear: blocked quantization is not supported`.
- **MI-GAN: KHÔNG chạy** — lỗi `Reshape` hình dạng động (đã loại vì chất lượng).
- **LaMa float32 (`Carve/LaMa-ONNX`, `lama_fp32.onnx`, Apache-2.0 theo [model card](https://huggingface.co/Carve/LaMa-ONNX/resolve/main/README.md), xuất từ big-lama gốc, 512×512 cố định, opset 17): CHẠY ĐƯỢC.** Nạp và tối ưu 8,7 s; mỗi lần vá vùng 512×512 trên CPU **10,0 s và 15,7 s** (hai lần chạy); onnxruntime cùng tệp khoảng 2,7–3,3 s. SHA-256 `1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6` (208 044 816 byte).
- Chất lượng `lama_fp32` (onnxruntime) **bằng hoặc tốt hơn** bản OpenCV ở gần như mọi điểm (ví dụ môi r60 13,49 so với 19,01; ngón tay r60 13,79 so với 15,61).

## tract so với onnxruntime trên ảnh thật (2026-11-25, `spikes/s15_inpaint/s15_parity.py` + ví dụ Rust tạm `s15_tract_parity`, đã xóa)
Cùng `lama_fp32.onnx`, cùng vùng cắt 512×512 và mặt nạ (bán kính 41 px) ở 5 điểm của ảnh chủ dự án: lệch tuyệt đối lớn nhất (thang 0..255) hair_R 0,0016, finger_R 0,0006, lip 0,0007, eye 0,0049, fly 0,00009; sau làm tròn 8-bit: **lệch tối đa 1 bậc, ở ≤ 0,013% điểm ảnh trong lỗ** (fly: 0). Thời gian tract mỗi vùng: 9,8–11,6 s. Kết luận: chất lượng đo bằng onnxruntime ở trên áp dụng cho tract.

## Nội suy điều hòa thay Telea (2026-11-25)
OpenCV không có trong dự án nên thay Telea bằng nội suy điều hòa (Laplace) tự cài: MAE ground 1,70 / 1,92 (Telea 1,88 / 2,66), cheek r35 4,36 (Telea 7,24), fly bằng mắt **sạch hơn Telea** (ảnh `target/review/s15/run5/fly_r38.jpg`); ở chỗ có cấu trúc cả hai đều kém (dành cho LaMa).

## Trạng thái spike
**PASS có điều kiện** (khai báo): LaMa float32 + Telea chọn theo độ phẳng cho chất lượng tốt ở tóc, tay, môi, mi mắt và liền mạch ở nền phẳng; chạy được trong runtime của dự án. Điều kiện: chậm trên CPU (10–16 s mỗi lần xóa bằng tract, so với khoảng 3 s bằng onnxruntime); một ảnh; dữ liệu huấn luyện chưa rõ điều khoản; chủ dự án chưa duyệt bằng mắt (`PENDING_OWNER`).

## Kết luận và đề xuất (chờ chủ dự án)
- **Đề xuất:** LaMa (bản ONNX của OpenCV, Apache-2.0) cho vùng có cấu trúc, Telea cho vùng phẳng, chọn tự động theo độ phẳng của vành; luôn dán chỉ trong vùng tô (ngoài vùng không đổi); vật thể lớn hay phần mặt bị che lớn không bảo đảm.
- **Loại:** MI-GAN (vệt và lệch màu ở chỗ khó).
- **Giới hạn:** một ảnh; vùng tròn nhân tạo (vật thể thật có hình dạng bất kỳ); "đáp án" là ảnh gốc nên chấm điểm thấp khi mô hình dựng khác nhưng hợp lý (mắt, môi); chưa thử vật thể dài (dây điện) hay lớn.
