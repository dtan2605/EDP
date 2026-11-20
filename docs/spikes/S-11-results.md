# Spike S-11: cọ thông minh, thuật toán bắt biên vật thể từ nét bôi

Ngày: 2026-11-19. Trạng thái: **PENDING_OWNER** (số đo xong; chưa duyệt bằng mắt trên ảnh RAW vì chưa có công cụ để chủ dự án tự bôi). Mã ném đi: `spikes/s11_smart_brush/{probe.py, probe_snap.py, probe_snap_pr.py}`; số đo ở `target/review/s11/` (`s11_summary.json`, `s11_snap_summary.json`, `run.log`, `run_snap.log`).

## Câu hỏi

Chủ dự án (GĐ1d6c3b, 2026-11-19): "khi bôi vùng nào thì sẽ tự dò bắt mask theo vật thể ở đó"; chọn hướng **dò theo màu và cạnh, không model**, và muốn thêm thuật toán để chính xác và nhanh hơn. Thuật toán nào bắt biên tốt nhất từ một nét bôi?

## Cách đo

- Dữ liệu: 100 ảnh FaceSynthetics 512 × 512 có nhãn (S-4; R-UDA, nghiên cứu phi thương mại). Mục tiêu mỗi ảnh: da, người, và từng nhãn chiếm ≥ 3% diện tích (không kể nền): 514 ca (vòng 1), 514 ca (vòng 2).
- Nét bôi giả lập (bán kính R = 8 px, 1,6% cạnh dài), sinh bằng bộ số ngẫu nhiên cố định. Thuật toán chỉ thấy ảnh và nét bôi, không thấy nhãn.
- Tham số của mỗi cách dò lưới trên **50 ảnh đầu** (`tune`), kết quả báo trên **50 ảnh sau** (`eval`, không dò).
- Ứng viên: **A** lan theo màu (flood fill trong Lab, ngưỡng ΔE); **B/B3** khoảng cách trắc địa: chi phí cạnh = ΔLab + hằng, hạt giống tiền cảnh = nét bôi, hạt giống nền = ngoài vùng làm việc; **C** siêu điểm ảnh SLIC rồi lan theo màu; **D** GrabCut của OpenCV (mức trần để so). Thời gian là Python (scipy, OpenCV) trên khung nhỏ, chỉ để so tương đối, **không phải thời gian Rust**.

## Vòng 1: "lan ra cả vật thể" (nét nằm sâu trong vật thể, vùng làm việc = khung bao nét nới 6R; IoU đo trong cửa sổ)

Mốc: chỉ nét bôi, IoU 0,133 (eval).

| Cách | Tham số tốt nhất (tune) | IoU eval trung bình | trung vị | tỷ lệ ca IoU ≥ 0,8 | tỷ lệ ca IoU < 0,5 | ms (Python) |
|---|---|---|---|---|---|---|
| A lan theo màu | τ = 30 (mép lưới) | 0,688 | 0,680 | 0,284 | 0,167 | 0,9 |
| B trắc địa (ε = 0,5) | κ = 1,7 (mép lưới) | 0,572 | 0,575 | 0,000 | 0,156 | 9,1 |
| B2 trắc địa + màu hạt giống | κ = 1,7 (mép lưới) | 0,554 | 0,565 | 0,000 | 0,237 | 8,7 |
| C SLIC | τ = 20 | 0,692 | 0,702 | 0,296 | 0,148 | 20,4 |
| D GrabCut | – | 0,447 | 0,422 | 0,062 | 0,619 | 175,1 |

Kết luận vòng 1: chưa có cách nào đạt mức dùng được ("lan ra cả vật thể" từ một nét nhỏ): tốt nhất khoảng 0,69, chỉ 28 đến 30% ca đạt IoU ≥ 0,8. Tham số tốt nhất của A và B nằm ở mép lưới (lưới chưa đủ rộng); **chưa có mốc "tô cả cửa sổ"** nên 0,69 chưa chắc hơn một cách tô thô; vòng 1 **không dùng để chọn thuật toán**, chỉ cho thấy hướng này khó.

## Vòng 2: "cắt theo biên trong dấu cọ" (nét đặt sát biên vật thể, tràn ra ngoài; kết quả chỉ nằm trong dấu cọ F)

Tâm nét cách biên 0,3R đến 1,0R; dấu cọ F tràn ra ngoài ≥ 5% diện tích; hạt giống tiền cảnh = đường tâm nét (dày 3 px), hạt giống nền = mọi điểm ngoài F. B3: chi phí cạnh = ΔLab + 0,05; điểm thuộc vật thể nếu `d_fg ≤ d_bg + δ` (δ là "độ nhạy": δ nhỏ cắt mạnh).

Mốc: **cọ thường (kết quả = F) IoU 0,854** (eval); chỉ lõi 0,319.

| Cách | Tham số tốt nhất (tune) | IoU eval trung bình | trung vị | ≥ 0,8 | < 0,5 | ms (Python) |
|---|---|---|---|---|---|---|
| A lan theo màu | τ = 30 | 0,869 | 0,884 | 0,821 | 0,000 | 0,2 |
| **B3 trắc địa** | **δ = 16** | **0,879** | 0,897 | 0,879 | 0,000 | 1,1 |
| C SLIC | τ = 20 | 0,851 | 0,882 | 0,778 | 0,016 | 2,5 |
| D GrabCut | – | 0,624 | 0,631 | 0,027 | 0,132 | 6,2 |

Vì IoU gần mốc (phần tràn chỉ khoảng 14% dấu cọ), vòng 2b (50 ảnh sau, 257 ca, tràn trung bình 169 px mỗi ca) đo thẳng hai con số quan tâm:

| Cách | Phần tràn được cắt | Vật thể mất oan | IoU |
|---|---|---|---|
| cọ thường | 0,000 | 0,000 | 0,854 |
| A lan theo màu (τ = 30) | 0,248 | 0,025 | 0,869 |
| **B3 (δ = 8)** | **0,611** | **0,078** | 0,862 |
| **B3 (δ = 16)** | **0,390** | **0,029** | 0,879 |
| C SLIC (τ = 20) | 0,390 | 0,065 | 0,851 |

Ở mức mất oan khoảng 2,5 đến 3%: B3 cắt 39% phần tràn, A cắt 25%; B3 (δ = 8) cắt 61% với 7,8% mất oan. Hướng B3 cho **một thanh độ nhạy tự nhiên (δ)** đổi giữa "cắt nhiều" và "giữ nhiều".

## Vòng 3: đổi không gian màu sang `100 × sqrt(sRGB tuyến tính)` (dò lại δ cho B3)

Rust chỉ được dùng `+ − × /`, so sánh và `sqrt` (như `mask_resolve`, để WASM và native giống nhau) nên không dùng Lab. Cùng 514 ca, cùng nét bôi, đặc trưng = `100 × sqrt(sRGB tuyến tính)` từng kênh, khoảng cách Euclid (`probe_snap_sqrt.py`). Mốc cọ thường IoU 0,854 (eval).

| δ | tune: cắt / mất oan / IoU | eval: cắt / mất oan / IoU |
|---|---|---|
| 4 | 0,757 / 0,142 / 0,823 | 0,737 / 0,154 / 0,808 |
| 8 | 0,619 / 0,074 / 0,869 | 0,605 / 0,084 / 0,856 |
| 12 | 0,512 / 0,045 / 0,882 | 0,491 / 0,053 / 0,870 |
| 16 | 0,422 / 0,030 / 0,883 | 0,406 / 0,036 / 0,875 |
| 24 | 0,285 / 0,015 / 0,878 | 0,277 / 0,020 / 0,873 |
| 32 | 0,197 / 0,009 / 0,872 | 0,189 / 0,013 / 0,868 |
| 48 | 0,109 / 0,004 / 0,865 | 0,097 / 0,006 / 0,862 |

Kết quả gần như trùng Lab (δ = 16: Lab eval cắt 0,39, mất 0,029, IoU 0,879; sqrt eval cắt 0,406, mất 0,036, IoU 0,875), và δ đổi đều giữa "cắt ít, giữ nhiều" và "cắt nhiều, mất nhiều" nên dùng làm thanh độ nhạy được. IoU cao nhất khoảng δ 12 đến 24.

## Kết luận

1. **Chọn B3 (khoảng cách trắc địa theo cạnh, luật `d_fg ≤ d_bg + δ`) cho chế độ "cắt theo biên"**: tốt hơn A, C, D ở mọi mức mất oan đã đo, nhanh (khung nhỏ, quét hai lượt, tất định, cài được chỉ bằng `+ − × /` và so sánh), có thanh độ nhạy. GrabCut kém và chậm: loại.
2. **Hiệu quả vừa phải, không phải phép màu:** cắt được 39 đến 61% phần tràn (tùy độ nhạy) trên mặt tổng hợp; phần tràn còn lại và phần mất oan do màu vật thể và nền gần nhau.
3. **Chế độ "lan ra cả vật thể" từ một nét nhỏ chưa đạt** ở vòng 1 (IoU khoảng 0,69 trên cửa sổ); nếu muốn cần thêm nghiên cứu (hoặc model phân đoạn kiểu SAM, đã loại ở lựa chọn của chủ dự án nhưng có thể mở lại).

## Giới hạn (khai báo)

- Ảnh đo là **mặt tổng hợp** (100/100 là chân dung), nhãn là phân vùng khuôn mặt; biên tóc, da, quần áo có tương phản khác vật thể trong ảnh thật (sản phẩm, phong cảnh). **Chưa đo trên RAW thật** vì chưa có nhãn; cần chủ dự án duyệt bằng mắt trên công cụ đã cài.
- Nét bôi là giả lập (đường gấp khúc ngẫu nhiên, tâm cách biên 0,3R đến 1,0R); nét của người dùng thật có thể khác; chỉ R = 8 px ở 512 px; chưa thử bán kính khác.
- Tham số dò trên 50 ảnh, báo trên 50 ảnh sau; vẫn là 100 ảnh cùng một nguồn tổng hợp.
- Không gian màu là Lab của `skimage` (D65), không phải không gian sẽ dùng trong Rust (đề xuất: `sqrt` của tuyến tính, hoặc Oklab đã có trong dự án); chênh lệch chưa đo.
- Thời gian là Python trên khung nhỏ; thời gian Rust/WASM trên lưới 1024 chưa đo.
- δ = 16 và δ = 8 là giá trị dò lưới 1, 2, 4, 8, 16, 32 (không phải tối ưu hóa mịn).
- Vòng 1 và 2 tính khoảng cách trắc địa trên **cả khung cắt** (đường đi được phép ra ngoài dấu cọ); thiết kế Rust (spec GĐ1d6c3b2) giới hạn trong dấu cọ và vòng viền 1 ô nên nhanh hơn nhưng **khác một chút**: tiêu chí nghiệm thu của spec đo lại bằng chính bản cài đặt, không dùng số của spike.
- Chưa đo ảnh tối (RAW thiếu sáng) hay ảnh nhiễu cao; `100 × sqrt(tuyến tính)` không bù phơi sáng.
