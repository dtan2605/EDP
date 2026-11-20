# GĐ1b3b — Kết quả: khử nhiễu (non-local means)

Ngày: 2026-11-12. Spec: docs/superpowers/specs/2026-11-10-edp-gd1b3b-denoise-design.md. Plan: docs/superpowers/plans/2026-11-10-edp-gd1b3b-denoise.md.

Máy: Windows 11 (10.0.26200); GPU NVIDIA GeForce RTX 3050 Laptop (Vulkan và D3D12), WARP (Microsoft Basic Render Driver), Chrome 157.0.8103.78 và Edge 157.0.4341.46 (WebGPU, vendor nvidia, architecture ampere; theo `target/web-test/out/*.json`, Task 4 Bước 11). Chrome và Edge dùng cùng một GPU, nên không phải hai adapter độc lập. Lưu ý: máy chạy GPU laptop ở khoảng 82 độ C, có tải khác đang chạy, nên số đo hiệu năng dao động giữa các lần đo (xem mục Hiệu năng).

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `cargo test --workspace` và build wasm32 đạt | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (Task 6 Bước 1, profile debug): edp_core 17, edp_engine lib 106, b1_parity 4, b2_parity 5, b3_parity 4, b3b_parity 4, gamut_parity 1, golden 3, gpu_parity 3, edp_wasm 0; không lỗi. Build wasm32 release: Task 4 Bước 11 (`Finished release profile`); kích thước: Task 6 Bước 2. |
| 2 | Kiểm 0: 378 golden giữ giống từng byte | PASS | Task 3 Bước 5 (`golden_cmp.py`): 386 golden mới, 378 giống từng byte với bản cũ, 8 khác hoặc thiếu (ca `dn_*` mới, 8 tệp). |
| 3 | Test tính chất đạt trên CPU và GPU, gồm tile có halo giống từng bit | PASS | CPU: `reference::denoise` (6 test) và `reference::mod` (3 test), nằm trong 106 test của edp_engine lib (Task 6 Bước 1; số đo ở Task 1 Bước 6). GPU: `b3b_parity` 4 test (Task 6 Bước 1 và Task 2 Bước 4), gồm tile 37×23, 101×16, 5×64 giống từng bit trên 3 backend native. Tile chỉ kiểm trên 3 backend native. |
| 4 | GPU khớp CPU f64 trên 5 backend trong dung sai | PASS | Native (Task 6 Bước 3, lệnh `b1_parity`, `b3_parity`, `b3b_parity`): ΔE2000 tối đa 0.105503 (b1), 0.111346 (b3), 0.093731 (b3b), lệch 8-bit tối đa 1 trên cả ba backend. Trình duyệt: 398 ca mỗi trình duyệt, 0 lỗi, so với tham chiếu CPU f64 ΔE2000 tối đa 0.111346, lệch 1 bậc (Task 4 Bước 11, `compare_browser`). Golden khử nhiễu 24 so sánh: ΔE2000 tối đa 0.118834, lệch 1 bậc (Task 6 Bước 3, lệnh `golden`; Task 3 Bước 6 ghi 0.083521 trước khi sửa gamut ở Task 4). Dung sai (ΔE2000 dưới 1; lệch tối đa 1 bậc) đạt. |
| 5 | Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số | PASS có điều kiện khai báo | Gói thử ngày 2026-11-12 (tham số khởi đầu): luma dùng được tối đa cột 4 (luma 70), cột 100 quá mạnh; chroma 100 vẫn ổn; cùng clarity và sharpen thì (luma 20, chroma 25) ổn. Hệ quả: `DN_H_LUMA_MAX` hạ từ 0,05 xuống 0,035 (chroma giữ 0,08). Sau đó chủ dự án **chốt** (2026-11-12, trả lời "chốt" khi được mời xem gói `target/review/b3b-nef-v2` và `b3b-arw-v2`); các tham số giữ giá trị hiện tại. Điều kiện: biên bản chỉ ghi "chốt", không ghi đã xem từng ảnh hay từng tệp của gói v2; chấm chi tiết chỉ có trên gói NEF thử; ảnh RAW là hai ảnh (`DSC_0995.NEF`, `KIM09957 BANG LANG TIM.arw`). Hướng dẫn chấm chroma: [GD1b3b-huong-dan-duyet-chroma.md](GD1b3b-huong-dan-duyet-chroma.md). |
| 6 | Tài liệu này và GD1b3b.json | PASS | Tệp này và `docs/gd1/GD1b3b.json` (kiểm bằng `json.load`, Task 6 Bước 4). |
| 7 | Lệch gamut mapping gần cusp xanh dương được sửa | PASS | Task 4 Bước 4 (hỏng trước: quét xanh dương ΔE2000 tối đa 4.98649, lệch 47 bậc, `gamut_parity`); Bước 7 (đạt sau, 3 backend native: ΔE2000 tối đa 0.022648 Vulkan, 0.022649 D3D12 và WARP, lệch 1 bậc); Bước 9 (golden đổi có kiểm soát, 304 tệp); Bước 11 (trình duyệt 398 ca, Chrome và Edge). Cả 5 backend đạt. |

Tổng: 7/7 PASS, tiêu chí 5 có điều kiện khai báo. **(b3b) đóng ngày 2026-11-12** (chủ dự án chốt).

## Kết quả đo

Các số ΔE2000 và lệch 8-bit của native lấy từ Task 6 Bước 3 (lệnh chạy lại ngày 2026-11-12). Số trình duyệt lấy từ Task 4 Bước 11 (lệnh `compare_browser`, không chạy lại ở Task 6). Số golden lấy từ Task 6 Bước 3 và Task 4 Bước 10.

| Đối tượng | ΔE2000 tối đa | Lệch 8-bit tối đa | Số ca | Nguồn |
|---|---|---|---|---|
| nvidia_vulkan (b1, so với CPU f64) | 0.105503 | 1 | 63 | `b1_parity`, Task 6 Bước 3 |
| nvidia_dx12 (b1, so với CPU f64) | 0.105503 | 1 | 63 | `b1_parity`, Task 6 Bước 3 |
| warp (b1, so với CPU f64) | 0.105503 | 1 | 63 | `b1_parity`, Task 6 Bước 3 |
| nvidia_vulkan (b3, so với CPU f64) | 0.111346 | 1 | 10 | `b3_parity`, Task 6 Bước 3 |
| nvidia_dx12 (b3, so với CPU f64) | 0.111346 | 1 | 10 | `b3_parity`, Task 6 Bước 3 |
| warp (b3, so với CPU f64) | 0.111346 | 1 | 10 | `b3_parity`, Task 6 Bước 3 |
| nvidia_vulkan (b3b khử nhiễu, so với CPU f64) | 0.093731 | 1 | 8 | `b3b_parity`, Task 6 Bước 3 |
| nvidia_dx12 (b3b khử nhiễu, so với CPU f64) | 0.093731 | 1 | 8 | `b3b_parity`, Task 6 Bước 3 |
| warp (b3b khử nhiễu, so với CPU f64) | 0.093731 | 1 | 8 | `b3b_parity`, Task 6 Bước 3 |
| nvidia_vulkan (quét rộng gamut, 14400 màu) | 0.059036 | 1 | 14400 | `gamut_parity`, Task 6 Bước 3 |
| nvidia_vulkan (quét xanh dương, 7200 màu) | 0.022648 | 1 | 7200 | `gamut_parity`, Task 6 Bước 3 |
| nvidia_dx12 (quét xanh dương, 7200 màu) | 0.022649 | 1 | 7200 | `gamut_parity`, Task 6 Bước 3 |
| warp (quét xanh dương, 7200 màu) | 0.022649 | 1 | 7200 | `gamut_parity`, Task 6 Bước 3 |
| chrome 157 (so với CPU f64) | 0.111346 | 1 | 398 | `compare_browser`, Task 4 Bước 11 |
| msedge 157 (so với CPU f64) | 0.111346 | 1 | 398 | `compare_browser`, Task 4 Bước 11 |
| chrome 157 (so với golden) | 0.101297 | 1 | 398 | `compare_browser`, Task 4 Bước 11 |
| msedge 157 (so với golden) | 0.101297 | 1 | 398 | `compare_browser`, Task 4 Bước 11 |
| Golden, 1134 so sánh (3 backend native × 378 ca) | 0.154387 | 1 | 1134 | `golden`, Task 6 Bước 3 |
| Golden khử nhiễu, 24 so sánh (3 backend native × 8 ca) | 0.118834 | 1 | 24 | `golden`, Task 6 Bước 3 |
| Lệch giữa backend và NVIDIA Vulkan (golden) | 0.154380 | 1 | — | `golden`, Task 6 Bước 3 |
| GPU so với tham chiếu (ảnh vào qua f16), 3 backend | 0.101051 | 1 | — | `gpu_parity`, Task 6 Bước 3 |

Số đo tính chất (tham số hiện tại, ảnh tổng hợp; lấy từ Task 1 Bước 6, lệnh `cargo test -p edp-core -p edp-engine --lib --release -- --nocapture`):

| Đo | Trước | Sau |
|---|---|---|
| RMS sai L vs ảnh sạch (vùng phẳng) | 0.01157 | luma 0,25: 0.00382; luma 0,5: 0.00135; luma 1,0: 0.00119 (đơn điệu) |
| Bậc cạnh L sau khử nhiễu | gốc 0,3 | 0.3014 |
| RMS a, b (chroma 0,5 / chroma 1,0) | a 0.01720, b 0.01737 | a 0.00164, b 0.00190 (ở chroma 1,0 cùng ca) |
| a sát cạnh màu cùng độ sáng (gốc ±0,08) | 0.08 | chroma 50: 0.0742 / −0.0744; chroma 100: 0.0340 / −0.0338 |

Kích thước wasm (Task 6 Bước 2, lệnh `ls -l`, tệp trên đĩa lúc đo, build release ở Task 4 Bước 11, không build lại ở Task 6):

| Tệp | Byte | GĐ1b3a | Chênh lệch |
|---|---|---|---|
| `target/wasm32-unknown-unknown/release/edp_wasm.wasm` (tệp build thô) | 1775490 | 1766286 | +9204 |
| `target/web-test/pkg/edp_wasm_bg.wasm` (sau wasm-bindgen, tệp phục vụ trình duyệt) | 562477 | 553801 | +8676 |

Golden (Task 3 Bước 5, Task 4 Bước 9): 386 tệp, 378 giống từng byte, 8 mới (`dn_*`). Sau sửa gamut (Task 4 Bước 9, `golden_delta`): 82 giống, 304 đổi, 0 mới; ΔE2000 tối đa 0.1192 (ca `noise_hdr`), lệch 8-bit tối đa 1.

## Hiệu năng 24 MP (chỉ ghi nhận, không có ngưỡng đạt)

Ảnh 6000×4000. Thời gian gồm chờ GPU sau mỗi dispatch, không gồm tải lên và đọc về. Bộ nhớ trung gian là **ước lượng theo công thức** từ kích thước vùng, không phải VRAM đo từ driver; wgpu không cho đọc VRAM đã dùng.

Lệnh `bench_denoise` (Task 5 Bước 3, `runs = 2`, số ghi là trung vị, `tiles_2048`):

| Backend | Recipe | Halo (px) | ms | MB trung gian (ước lượng) |
|---|---|---|---|---|
| nvidia_vulkan | neutral | 0 | 200.5 | 0,0 |
| nvidia_vulkan | denoise luma 100 | 7 | 11475.1 | 128,9 |
| nvidia_vulkan | denoise chroma 100 | 7 | 11579.1 | 128,9 |
| nvidia_vulkan | denoise 50/50 | 7 | 10116.8 | 128,9 |
| nvidia_vulkan | clarity + sharpen + denoise | 100 | 12148.9 | 400,8 |
| nvidia_dx12 | neutral | 0 | 252.9 | 0,0 |
| nvidia_dx12 | denoise luma 100 | 7 | 1590.8 | 128,9 |
| nvidia_dx12 | denoise chroma 100 | 7 | 1518.6 | 128,9 |
| nvidia_dx12 | denoise 50/50 | 7 | 1339.6 | 128,9 |
| nvidia_dx12 | clarity + sharpen + denoise | 100 | 1828.0 | 400,8 |

Lệnh `bench` (Task 4 Bước 1 và 12, neutral 24 MP, `compute_ms`, trước và sau sửa gamut) và dao động giữa các lần đo trên cùng máy (controller đo thêm):

| Backend | Trước sửa gamut (Task 4 Bước 1) | Sau sửa gamut (Task 4 Bước 12, hai lần) | Khoảng controller đo |
|---|---|---|---|
| nvidia_vulkan | 14.13 | 248.20; 237.97 | 206 đến 257 |
| nvidia_dx12 | 21.71 | 155.82; 155.34 | 143 đến 155 |

Ghi chú:
- Chênh lệch Vulkan và D3D12 khi khử nhiễu (`bench_denoise`, cặp cùng recipe): khoảng 6,6 đến 7,6 lần (ví dụ luma 100: 11475,1 / 1590,8 = 7,2). Số này thấp hơn ước lượng "khoảng 10 lần" trong brief; controller ghi nhận "khoảng 6 đến 10 lần".
- Vulkan chậm hơn D3D12 trên cùng GPU; nguyên nhân chưa điều tra (DEC-018, chỉ ghi nhận).
- Số neutral 24 MP của D3D12 trong `bench_denoise` (252,9 ms) cao hơn các lần đo khác (143 đến 155 ms). Dao động này nằm trong phạm vi máy đang có tải; chưa kết luận gì thêm.
- Số đo chưa đủ để đặt chỉ tiêu (Q-009, DEC-018).

## Phát hiện

1. **Lệch gamut mapping gần cusp xanh dương (có sẵn từ (b2)), đã sửa ở Task 4.** Dải hue 263,5° đến 266,5° với màu ngoài gam: GPU (giao điểm bằng một bước Halley) lệch CPU tới 46,5 bậc 8-bit trên lưới 7200 màu, 219 màu lệch từ 2 bậc (số của controller, workspace thử). Implementer đo ở Task 4 Bước 4 trên quét xanh dương: ΔE2000 tối đa 4.98649, lệch 47 bậc, hỏng trước sửa. Sau sửa (quét 256 bước rồi chia đôi 20 lần, cùng định nghĩa với `clip_bisect`): ΔE2000 tối đa 0.022648, lệch 1 bậc. Quét thô 14400 màu (hue bước 0,5°) của (b2) chỉ lệch tối đa 0,13 bậc nên b2 PASS đã không thấy lỗi này. Golden đổi: 304 trên 386 tệp, ΔE2000 tối đa 0.1192, lệch 8-bit tối đa 1 so với golden trước. Chi phí tính tăng ở pixel ngoài gam: Vulkan 24 MP neutral từ 14,13 lên khoảng 240 ms; D3D12 từ 21,71 lên khoảng 155 ms (mục Hiệu năng). Ghi chú: `clip_halley` và `CUSP_STEPS` còn ở `reference/gamut.rs` chỉ để chẩn đoán.
2. **Chroma 100 trộn một phần qua cạnh màu cực mạnh.** Đo ở test "cạnh màu cùng độ sáng": ở chroma 50, a sát cạnh còn 0,0742 và −0,0744 so với gốc ±0,08; ở chroma 100 còn ±0,034. Đây là hệ quả của `DN_H_CHROMA_MAX = 0,08` (khoảng 6σ_a) chứ không phải lỗi mã; test kiểm ở chroma 50 (khai báo số 3, mục bên dưới).
3. **Số đo hiệu năng dao động lớn giữa các lần đo** (xem mục Hiệu năng). Số trong bảng là số đo, không phải chỉ tiêu. Vulkan chậm hơn D3D12 khoảng 6 đến 8 lần ở khử nhiễu (`bench_denoise`).
4. **Chưa có ảnh RAW thật.** Mọi số ở trên đo trên ảnh tổng hợp. Gói duyệt `review_denoise` cần ảnh RAW chưa thu nhỏ; đã làm ở ngày 2026-11-12 với tham số khởi đầu, xem mục Việc chờ.

## Khai báo giới hạn và điểm lệch

Chép từ "Chỗ cố ý ngoài spec hoặc đã quyết khi lập plan" (plan GĐ1b3b). Điểm 2 đã được sửa ở Task 4 (đã thực hiện); các điểm khác giữ nguyên.

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Ca khử nhiễu không nằm trong `cases()`; có `denoise_cases()` (8 ca) trên ảnh `denoise_golden_image()` (`denoise64`), golden riêng 8 tệp (golden 378 → 386) | `cases()` chạy cả ảnh HDR ngoài gam, nơi GPU và CPU lệch gần cusp xanh dương (điểm 2, việc có sẵn từ (b2)) | trình duyệt chạy thêm 8 ca (tổng 398 ca, gồm 2 ca quét gamut) |
| 2 | **Đã sửa ở Task 4** (theo yêu cầu chủ dự án 2026-11-10): GPU và tham chiếu CPU lệch nhau ở dải hue 263,5° đến 266,5° với màu ngoài gam, tối đa 46,5 bậc (lưới 7200 màu); quét thô (b2) chỉ lệch 0,13 bậc | bước Halley đơn cho `t > 1` ở vùng này; `clip_bisect` cho giao điểm đầu tiên trên đường chiếu | shader tìm giao điểm bằng quét 256 bước rồi chia đôi 20 lần; golden sinh lại (304 trên 386 tệp đổi); chi phí tính tăng ở pixel ngoài gam; b2 PASS trước đó dựa trên quét thô |
| 3 | Test "cạnh màu cùng độ sáng" kiểm ở chroma 50 (không phải mức mạnh nhất như spec mục 4 test 6): a sát cạnh còn 0,0742 và −0,0744; ở chroma 100 còn ±0,034 | h của chroma 100 là `DN_H_CHROMA_MAX = 0,08` (khoảng 6σ_a), đủ lớn để trộn một phần qua cạnh cực mạnh (Δa = 0,16) | ghi nhận; chủ dự án chỉnh `DN_H_CHROMA_MAX` theo mắt |
| 4 | Số đo 24 MP: Vulkan chậm hơn D3D12 trên cùng GPU | chưa điều tra (nghi biên dịch vòng lặp và mảng `pp` của shader khác nhau giữa hai đường); chỉ ghi nhận (DEC-018) | trình duyệt (WebGPU qua D3D12 trên Windows) thuộc đường nhanh; xử lý máy chủ cần quyết định backend |
| 5 | Số đo bộ nhớ trung gian trong `bench_denoise` là **ước lượng theo công thức**, không phải VRAM đo từ driver; thời gian gồm chờ GPU sau mỗi dispatch, không gồm tải lên và đọc về | wgpu không cho đọc VRAM đã dùng | ghi rõ khi báo cáo |
| 6 | Gói `review_denoise` cần ảnh RAW chưa thu nhỏ để thấy nhiễu thật; plan chỉ chạy trên ảnh tổng hợp `denoise_image(1600, 1066)` | nhiễu mất khi thu nhỏ trung bình khối; plan không chạy `raw_to_f32.py` trên RAW thật | gói trên RAW thật đã làm ở ngày 2026-11-12 (xem Việc chờ) |
| 7 | Khi chỉ một trong luma và chroma khác 0, kênh còn lại giữ nguyên từng bit trong Lab nhưng ảnh vẫn qua đổi RGB → Lab → RGB (f32) | để một đường mã | kết quả không giống từng bit với không khử nhiễu; chỉ trường hợp cả hai bằng 0 giống từng bit |
| 8 | `DN_H_LUMA_MAX = 0,035` (spec mục 3.3 ban đầu 0,05) | chủ dự án duyệt gói ảnh NEF ngày 2026-11-12: luma dùng được tối đa cột 4 (luma 70 ứng với 0,05), cột 100 quá mạnh; chọn hạ để thanh 100 bằng mức cột 4 (0,05 × 0,7); chroma giữ `DN_H_CHROMA_MAX = 0,08` | golden khử nhiễu và số đo đã sinh lại và đo lại với giá trị này; gói `b3b-nef-v2`, `b3b-arw-v2` tạo với 0,035 |
| 9 | Test tính chất trên nhiễu đều ±biên độ (không Gaussian) với hạt giống cố định; ngưỡng (giảm ít nhất một nửa độ lệch chuẩn, bậc cạnh còn ít nhất 90% hoặc 0,27 trên 0,3) là của kiểm chứng, không phải chỉ tiêu chất lượng | spec mục 4 để ngưỡng "đặt trước trong plan" | khi kiểm chứng giảm 5 đến 10 lần |

Giới hạn của spec mục 3.5: khử nhiễu chạy trên ảnh đã demosaic của rawpy, không phải nhiễu thô cảm biến; chroma một lượt có thể chưa hết vệt màu to; mới kiểm trên ảnh tổng hợp và một phần ảnh RAW (ngày 2026-11-12, chưa có duyệt cuối).

## Việc còn mở sau khi đóng

Không còn việc chờ chủ dự án trong (b3b). Ghi nhận để xét sau: Vulkan chậm hơn D3D12 ở khử nhiễu (chưa điều tra); kiểm trên nhiễu thô cảm biến khi có bộ giải mã RAW trong Rust; chroma một lượt chưa xử lý vệt màu to.

Phần duyệt gói thử (2026-11-12, tham số khởi đầu DN_H_LUMA_MAX 0,05): luma dùng được tối đa cột 4 (luma 70), cột 100 quá mạnh; chroma 100 vẫn ổn; (luma 50, chroma 50) ổn, (100, 100) quá mạnh; zoom chọn cột 4; cùng clarity và sharpen thì (luma 20, chroma 25) ổn.
