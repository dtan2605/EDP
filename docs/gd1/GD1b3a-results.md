# GĐ1b3a — Kết quả: hạ tầng nhiều lượt và halo, clarity, sharpen

Ngày: 2026-11-09. Spec: docs/superpowers/specs/2026-11-09-edp-gd1b3a-clarity-sharpen-design.md. Plan: docs/superpowers/plans/2026-11-09-edp-gd1b3a-clarity-sharpen.md.

Máy: Windows 11 (10.0.26200); GPU NVIDIA GeForce RTX 3050 Laptop (Vulkan và D3D12), WARP (Microsoft Basic Render Driver), Chrome 156 và Edge 157 (WebGPU, vendor nvidia, architecture ampere; theo `target/web-test/out/*.json`, Task 5). Chrome và Edge dùng cùng một GPU, nên không phải hai adapter độc lập.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `cargo test --workspace` và build wasm32 đạt | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (Task 7, Bước 1, profile debug): edp_core 17, edp_engine lib 95, b1_parity 4, b2_parity 5, b3_parity 4, golden 2, gpu_parity 3, edp_wasm 0; không lỗi. Build wasm32 release: Task 5 Bước 2a (`Finished release`); kích thước: Task 7 Bước 2. |
| 2 | Kiểm 0: 324 golden giữ giống từng byte | PASS | Task 3 Bước 5: 324/324 giống bản sao lưu của Task 2, 0 khác, 0 thiếu. Task 4 Bước 3: sinh 378 golden; 324 giống từng byte, 54 mới (9 ca × 6 ảnh). |
| 3 | Test tính chất đạt trên CPU và GPU, gồm tile có halo giống từng bit | PASS | CPU: `reference::detail::tests` 6 test; `reference::tests` 13 test (đếm bằng `cargo test -p edp-engine --lib -- --list`, Task 7); cả hai nằm trong 95 test lib (Task 7 Bước 1). GPU: `b3_parity` 4 test (Task 3 Bước 4 và Task 7 Bước 1), gồm tile 37×23, 101×16, 7×200 giống từng bit. Tile chỉ kiểm trên 3 backend native. |
| 4 | GPU khớp CPU f64 trên 5 backend trong dung sai | PASS | Native: `b1_parity` 63 ca mỗi backend, ΔE2000 tối đa 0.105503, lệch 8-bit tối đa 1 (Task 4 Bước 4); `b3_parity` 10 ca mỗi backend, ΔE2000 tối đa 0.111346, lệch 1 (Task 3 Bước 4). Trình duyệt: 388 ca mỗi trình duyệt, 0 lỗi, ΔE2000 tối đa 0.111346, lệch 1 (Task 5 Bước 3). Dung sai (ΔE2000 dưới 1; lệch tối đa 1 bậc) đạt. |
| 5 | Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số | PASS (có điều kiện) | Chủ dự án xem gói ảnh gọn trên ảnh `spikes/samples/DSC_0995.NEF` (cạnh dài 1600 px, tăng sáng +2 EV, `target/review/b3a/`) và chốt "ổn" (2026-11-10), không nêu tham số cần chỉnh nên các hằng số `CLARITY_*`, `SHARPEN_*` giữ giá trị đề xuất. Ngày 2026-11-10 chủ dự án cho thử thêm ảnh Sony ARW `spikes/samples/KIM09957 BANG LANG TIM.arw` (cạnh dài 1600 px, chuyển ra 937x1405, tăng sáng +0,5 EV, gói `target/review/b3a-kim-pack/`) và duyệt "quá ổn". Điều kiện khai báo: duyệt trên **hai ảnh** (một Nikon NEF, một Sony ARW); biên bản không ghi chủ dự án đã xem riêng từng ảnh trong gói. |
| 6 | Tài liệu này và GD1b3a.json | PASS | Tệp này và `docs/gd1/GD1b3a.json` (kiểm bằng `json.load`, Task 7 Bước 4). |

Tổng: 6/6 PASS (tiêu chí 5 có điều kiện đã khai báo). **GĐ1b3a đóng ngày 2026-11-10.**

## Kết quả đo

Lệnh nguồn ghi trong cột "Nguồn". Số golden và trình duyệt lấy từ profile release (Task 3, 4, 5).

| Đối tượng | ΔE2000 tối đa | Lệch 8-bit tối đa | Số ca | Nguồn |
|---|---|---|---|---|
| nvidia_vulkan (b1, so với CPU f64) | 0.105503 | 1 | 63 | `b1_parity`, Task 4 Bước 4 |
| nvidia_dx12 (b1, so với CPU f64) | 0.105503 | 1 | 63 | `b1_parity`, Task 4 Bước 4 |
| warp (b1, so với CPU f64) | 0.105503 | 1 | 63 | `b1_parity`, Task 4 Bước 4 |
| nvidia_vulkan (b3, so với CPU f64) | 0.111346 | 1 | 10 | `b3_parity`, Task 3 Bước 4 |
| nvidia_dx12 (b3, so với CPU f64) | 0.111346 | 1 | 10 | `b3_parity`, Task 3 Bước 4 |
| warp (b3, so với CPU f64) | 0.111346 | 1 | 10 | `b3_parity`, Task 3 Bước 4 |
| chrome 156 (so với CPU f64) | 0.111346 | 1 | 388 | `compare_browser`, Task 5 Bước 3 |
| msedge 157 (so với CPU f64) | 0.111346 | 1 | 388 | `compare_browser`, Task 5 Bước 3 |
| chrome 156 (so với golden) | 0.123537 | 1 | 388 | `compare_browser`, Task 5 Bước 3 |
| msedge 157 (so với golden) | 0.123537 | 1 | 388 | `compare_browser`, Task 5 Bước 3 |
| Golden, 1134 so sánh (3 backend native × 378 ca) | 0.147242 | 1 | 1134 | `golden`, Task 4 Bước 3 |
| Lệch giữa backend và NVIDIA Vulkan (golden) | 0.147267 | 1 | — | `golden`, Task 4 Bước 3 |

Ghi chú: ca cho ΔE2000 tối đa ở b3 là `clarity_p100` (Task 3). Ca cho ΔE2000 tối đa ở b1 là `sharpen_a100_r0_5` / `chart24` (Task 4). Golden 972 so sánh của Task 3 (324 ca) được thay bằng 1134 của Task 4 (378 ca).

Tile có halo: `b3_parity` (Task 3 Bước 4) giống từng bit với render cả ảnh trên ba backend native; chưa có kết quả tile trên trình duyệt.

Kích thước wasm (Task 7 Bước 2, lệnh `ls -l`; hai tệp được build ở Task 5 Bước 2a, mốc thời gian 23:47 và 23:48 ngày 2026-11-09):

| Tệp | Byte | GĐ1b2 (`GD1b2-results.md`) | Chênh lệch |
|---|---|---|---|
| `target/wasm32-unknown-unknown/release/edp_wasm.wasm` (tệp build thô) | 1766286 | 1739647 | +26639 |
| `target/web-test/pkg/edp_wasm_bg.wasm` (sau wasm-bindgen, tệp phục vụ trình duyệt) | 553801 | 528278 | +25523 |

## Hiệu năng 24 MP (chỉ ghi nhận, không có ngưỡng đạt)

Lệnh: `cargo run --release -j 2 -q -p edp-engine --example bench_detail -- 3` (Task 6 Bước 3). Mỗi số là trung vị của 3 lần đo; ảnh 6000×4000. Thời gian gồm chờ GPU sau mỗi dispatch, không gồm tải lên và đọc về (điểm 10 của phần khai báo). Bộ nhớ trung gian là **ước lượng theo công thức** từ kích thước vùng, không phải VRAM đo từ driver.

| Backend | Recipe | Halo (px) | Cả ảnh: ms | Cả ảnh: MB ước lượng | Tile 2048: ms | Tile 2048: MB ước lượng |
|---|---|---|---|---|---|---|
| nvidia_vulkan | neutral | 0 | 15.0 | 91.6 | 5.5 | 16.0 |
| nvidia_vulkan | clarity_p100 | 90 | 145.3 | 640.9 | 105.0 | 132.6 |
| nvidia_vulkan | sharpen_a100_r1 | 3 | 45.1 | 640.9 | 16.6 | 112.7 |
| nvidia_vulkan | sharpen_a150_r3 | 9 | 50.5 | 640.9 | 21.9 | 114.0 |
| nvidia_vulkan | clarity_sharpen | 95 | 175.8 | 1190.2 | 183.3 | 248.4 |
| nvidia_dx12 | neutral | 0 | 14.1 | 91.6 | 5.1 | 16.0 |
| nvidia_dx12 | clarity_p100 | 90 | 512.0 | 640.9 | 114.7 | 132.6 |
| nvidia_dx12 | sharpen_a100_r1 | 3 | 455.7 | 640.9 | 21.8 | 112.7 |
| nvidia_dx12 | sharpen_a150_r3 | 9 | 453.0 | 640.9 | 26.6 | 114.0 |
| nvidia_dx12 | clarity_sharpen | 95 | 938.9 | 1190.2 | 195.0 | 248.4 |

Adapter ghi trong JSON: NVIDIA GeForce RTX 3050 Laptop GPU, cho cả hai backend.

## Phát hiện

1. Lỗi tiềm ẩn của (b2) trong `hue_deg_of`: `atan2(0, 0)` không xác định trong WGSL. D3D12 trả giá trị không hợp lệ, Vulkan trả 0. Giá trị này bị `clamp` cuối che ở lượt hợp nhất nhưng lan ra qua kết quả trung gian f32 và phép làm mờ. Số đo ΔE2000 87,97 và lệch 249 bậc 8-bit trên D3D12 ở ca `sharpen` cộng HSL trên bảng 24 màu (pixel đen thuần) do controller đo ở workspace thử `E:/tools/probe/gd1b3a` trước khi lập plan. **Không chạy lại trong thực thi**; mã gây lỗi không còn trong dự án. Bản sửa là dòng bảo vệ trong `crates/edp-engine/src/shader.rs` (dòng 253 đến 257; xác nhận bằng `grep` ở Task 7). Golden của (a), (b1), (b2) không đổi (Kiểm 0, Task 3 Bước 5).
2. Số test trong tiêu chí 3 của brief không khớp với đầu ra đo: brief ghi `detail` 7 và `reference tests` 5; `cargo test -p edp-engine --lib -- --list` (Task 7) cho `reference::detail::tests` 6 test và `reference::tests` 13 test. Báo cáo theo số đo; không sửa tiêu chí.
3. Bước 1 của Task 7 chạy theo đúng lệnh của plan, không có `--release`, nên các số test lấy từ profile debug. Số lượng test khớp kỳ vọng. Task 3 và Task 4 chạy cùng bộ test ở profile release và cho cùng số lượng.
4. Số trong Bước 1 không gồm ΔE2000 và lệch 8-bit; các số đó lấy từ Task 3 đến 5 (profile release, có `--nocapture`).
5. Hiệu năng DX12 trên đường cả ảnh một lần chậm hơn Vulkan nhiều với clarity và sharpen (ví dụ clarity_p100: 512,0 ms so với 145,3 ms; clarity_sharpen: 938,9 ms so với 175,8 ms). Đường tile gần nhau (ví dụ clarity_p100: 114,7 ms so với 105,0 ms; clarity_sharpen: 195,0 ms so với 183,3 ms). Chỉ ghi số, không suy diễn nguyên nhân.
6. Bộ nhớ trung gian ở chế độ cả ảnh là 640,9 MB (clarity hoặc sharpen đơn) và 1190,2 MB (clarity cộng sharpen); tile 2048 giảm còn 112,7 đến 132,6 MB và 248,4 MB. Đây là ước lượng theo công thức (điểm 9 của phần khai báo), chưa đo VRAM.
7. Trong wasm, trường `adapter` (từ `adapter_info`) có tên adapter rỗng; chuỗi bắt đầu bằng " | " (Task 5). Thông tin NVIDIA Ampere lấy từ `adapter_webgpu_info` (JS). Không sửa.
8. Ở `scale` (Task 2 Bước 3), ảnh thu nhỏ đúng cách có sai khác trung bình 0.001036 so với ảnh đầy đủ thu nhỏ; cách sai (không đúng `scale`) cho 0.004494.
9. Không gặp lỗi tạm `os error 1455` hay `STATUS_STACK_BUFFER_OVERRUN` ở bất kỳ task nào (Task 1 đến 7). Không lệnh nào phải chạy lại.
10. Golden đổi: sinh lại ở Task 4 (378 tệp) sau khi thêm 9 ca clarity và sharpen; 324 tệp cũ giữ từng byte.
11. Gói ảnh tổng hợp (Task 6 Bước 4) gồm 6 PNG và README tại `target/review/b3a-synthetic/`. Ảnh do `detail_image` sinh ra, không phải ảnh người. Ảnh 6 là vùng cắt góc, bốn ô từ trái sang: gốc mềm; clarity 100; sharpen 150; sharpen 150 với masking 60 (mô tả ở Task 6, chỉ là nhận xét của implementer, chưa phải duyệt của chủ dự án).

## Khai báo giới hạn và điểm lệch

Mười điểm "Chỗ cố ý ngoài spec" của plan:

1. Mọi lượt trung gian chạy trên cùng một vùng mở rộng (halo = bán kính clarity + bán kính sharpen), spec mục 3.7 viết vùng thu hẹp dần theo từng lượt. Kết quả vẫn chính xác vì mỗi pixel lõi chỉ đọc ô nằm trong vùng hợp lệ (kiểm bằng test tile giống từng bit). Đánh đổi: tính thừa một ít ở rìa vùng mở rộng.
2. Sửa lỗi tiềm ẩn của (b2) trong `shader.rs`: `hue_deg_of(0, 0)` trả 0 (xem Phát hiện 1). Kèm test song song GPU; golden của (a), (b1), (b2) không đổi từng byte.
3. Pixel đầu ra của lượt `Post` tính lại L từ `C` thay vì đọc mặt phẳng L đã ghi ở lượt `Mid`. Cùng một hàm, cùng đầu vào nên cùng giá trị từng bit; bớt một binding.
4. Tham chiếu CPU của render một vùng là phần cắt của render cả ảnh. Phép có hàng xóm chỉ được định nghĩa trên cả ảnh; test CPU tile là định nghĩa.
5. `cases()` thêm 9 ca clarity, sharpen (bỏ `sharpen_scale_half` vì golden render dùng `scale = 1`); golden 324 → 378 tệp (63 ca × 6 ảnh). `sharpen_scale_half` chỉ có ở test song song và trình duyệt.
6. Hai trình duyệt chạy thêm 10 ca trên ảnh `detail640` (640×400), chỉ so với tham chiếu CPU (không có golden); tổng 388 ca. Ảnh golden nhỏ (≤ 128 px) làm nhân Gaussian của clarity chỉ vài tap.
7. `render_pixel` (một pixel) `assert!` không có clarity và sharpen, vì các phép đó cần hàng xóm. Dùng `render_image_impl` hoặc `render_with`.
8. Gói ảnh duyệt là các vùng cắt 400×300 từ ảnh render ở độ phân giải đầy đủ của nguồn (khuyến nghị cạnh dài 1600 px), không thu nhỏ cả ảnh, vì clarity và sharpen theo pixel của ảnh đầu ra.
9. Số đo bộ nhớ trung gian trong `bench_detail` là ước lượng theo công thức từ kích thước vùng, không phải VRAM đo từ driver.
10. Thời gian đo trong `bench_detail` gồm cả chờ GPU sau mỗi dispatch (`wait_idle`), không gồm tải lên và đọc về. Chỉ ghi nhận (DEC-018), không có ngưỡng đạt.

Giới hạn bổ sung:

- Gaussian có thể cho quầng sáng quanh cạnh mạnh; chưa có bộ lọc giữ biên.
- Sharpen sau gamut mapping có thể đẩy màu ra ngoài gam và bị cắt cuối.
- Mới kiểm trên ảnh tổng hợp, chưa trên ảnh RAW thật.
- `scale` giả định thu nhỏ đồng đều.
- Tile có halo chỉ kiểm trên 3 backend native; chưa kiểm trên trình duyệt.
- Tham số thẩm mỹ `CLARITY_*` và `SHARPEN_*` trong `params.rs` được chủ dự án chốt "ổn" trên hai ảnh (`DSC_0995.NEF` +2 EV, `KIM09957 BANG LANG TIM.arw` +0,5 EV); chưa kiểm trên ảnh nhiễu ISO cao.
- Số đo máy (ΔE2000, tile) chỉ trên ảnh tổng hợp; ảnh RAW thật chỉ được duyệt bằng mắt.

## Việc chờ chủ dự án

Không còn việc chờ của (b3a). Việc mở của dự án (không thuộc (b3a)): kiểm clarity và sharpen trên ảnh khác (đặc biệt ảnh nhiễu ISO cao, vì sharpen làm lộ nhiễu); khử nhiễu ((b3b), spec và plan riêng); chuẩn hóa phơi sáng tự động (GĐ2, `edp-analyze`); tư vấn pháp lý RISK-006 và RISK-010; file thử D750 và 450D.
