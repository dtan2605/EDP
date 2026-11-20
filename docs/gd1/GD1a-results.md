# GĐ1a — Kết quả: nền engine và bộ golden image

Ngày: 2026-11-08. Máy: Windows 11 (10.0.26200); CPU AMD Ryzen 5 5600H (CLAUDE.md, mục môi trường; `docs/spikes/00-environment.md` không liệt kê CPU); GPU NVIDIA GeForce RTX 3050 Laptop 4 GB, driver 610.60, và AMD Radeon tích hợp (`docs/spikes/00-environment.md`). Rust 1.99.1 (host x86_64-pc-windows-gnu), wgpu 30.0.1 (lệnh `rustc --version`, `cargo --version`, `cargo run -p edp-engine --example gpu_info`, Task 1).
Spec: docs/superpowers/specs/2026-11-08-edp-gd1a-engine-foundation-design.md.
Plan: docs/superpowers/plans/2026-11-08-edp-gd1a-engine-foundation.md.

## Tiêu chí ra (spec mục 8)

| # | Tiêu chí | Kết quả | Bằng chứng (lệnh, số đo) |
|---|---|---|---|
| 1 | `cargo build`, `cargo test` thành công; build `wasm32` thành công | PASS | `cargo test --workspace -- --test-threads=1` (Bước 3 của Task 8): edp_core 11 đạt, edp_engine lib 37 đạt, golden 2 đạt, gpu_parity 3 đạt, edp_wasm 0 test, không lỗi. `cargo build --release` cho wasm32 của `edp-wasm` thành công, `edp_wasm.wasm` 1673118 byte (Task 7, Bước 3). `cargo build --workspace` thành công (Task 7, Bước 4). |
| 2 | ΔE2000 đúng dữ liệu công bố; hằng số Oklab và primaries có nguồn | PASS | Task 3: `delta_e2000_matches_sharma_published_test_data`, `oklab_matches_ottosson_published_samples`, `primaries_matrices_match_w3c_published_fractions` đều ok (9 test màu đạt). Nguồn ghi trong plan, mục hằng số (ITU-R BT.2020-2 Table 3; W3C CSS Color 4; Ottosson; Sharma, Wu, Dalal). Bước 3 của Task 8: engine lib 37 đạt. |
| 3 | GPU khớp tham chiếu CPU f64 trên 5 backend với mọi Recipe thử (gồm ca biên) | PASS | Lệnh `cargo test -p edp-engine --test gpu_parity -- --nocapture --test-threads=1` (Vòng sửa 1): cả 3 backend native đều ΔE2000 tối đa 0.099952, lệch 8-bit tối đa 1 so với tham chiếu CPU f64 (tham chiếu nhận ảnh vào đã qua f16). Lệnh `compare_browser` (Vòng sửa 1): Chrome 156 và Edge 157 đều ΔE2000 tối đa 0.099952, lệch 8-bit tối đa 1 so với tham chiếu CPU f64 (cũng nhận ảnh vào đã qua f16); 60 ca mỗi trình duyệt, 0 lỗi, exit 0. Mọi số nằm trong dung sai (ΔE2000 < 1, lệch 8-bit ≤ 1). Khi tham chiếu giữ ảnh vào f32 (chỉ ghi nhận, không thuộc điều kiện đạt): ΔE2000 tối đa 0.703840, lệch 8 bậc trên cả 3 backend native; ca đầu tiên đạt 8 bậc là `nvidia_vulkan / exp_plus5 / noise_hdr`. Mỗi backend 12 Recipe × 5 ảnh = 60 ca (theo mã). Recipe thử gồm đủ biên: exposure -5, 5; đường cong 2 và 32 điểm; LUT intensity 0, 50, 100 (`testutil::recipes`). |
| 4 | Giữa backend khớp nhau trong dung sai; tile so với nguyên ảnh giống từng bit trên 3 cỡ tile | PASS | `backends_agree_with_the_reference_backend_within_tolerance` (Task 6, Bước 5): lệch giữa backend và NVIDIA Vulkan ΔE2000 tối đa 0.091349, lệch 8-bit tối đa 1. `tiled_render_is_bit_identical_to_whole_render` (Task 5, Bước 7): đạt trên nvidia_vulkan, nvidia_dx12, warp với tile 16×16, 37×23, 100×7. Test này chỉ chạy trên một ảnh nhiễu 100×60 (`noise(100, 60, 0.0, 1.5, 21)`) với 12 Recipe; 16×16 và 37×23 không chia hết ảnh (100 và 60 đều không chia hết 16; 37 và 23 không chia hết 100×60). Trình duyệt không chạy test tile. |
| 5 | Có tài liệu này và GD1a.json với số đo; mọi ô kết quả là PASS, FAIL, BLOCKED hoặc PENDING_OWNER | PASS | Tệp này và `docs/gd1/GD1a.json`. |

Tổng: 5/5 tiêu chí PASS.

## Backend đã chạy

| Backend | Adapter (theo lệnh đo) | ΔE2000 tối đa so với CPU f64 (ảnh vào f16) | Lệch 8-bit tối đa so với CPU f64 | ΔE2000 tối đa so với golden | Lệch 8-bit tối đa so với golden | Số ca | Ghi chú |
|---|---|---|---|---|---|---|---|
| NVIDIA Vulkan | NVIDIA GeForce RTX 3050 Laptop GPU (Vulkan) | 0.099952 | 1 | 0.091163 (chung 180 ca, 3 backend) | 1 (chung 180 ca) | 60 | Chuẩn so sánh của golden. Ảnh vào f32 (chỉ ghi nhận): ΔE2000 0.703840, lệch 8. |
| NVIDIA D3D12 | NVIDIA GeForce RTX 3050 Laptop GPU (Dx12) | 0.099952 | 1 | 0.091163 (chung) | 1 (chung) | 60 | Ảnh vào f32 (chỉ ghi nhận): ΔE2000 0.703840, lệch 8. |
| WARP | Microsoft Basic Render Driver (Dx12) | 0.099952 | 1 | 0.091163 (chung) | 1 (chung) | 60 | Ảnh vào f32 (chỉ ghi nhận): ΔE2000 0.703840, lệch 8. |
| Chrome 156 | BrowserWebGpu (vendor nvidia, architecture ampere) | 0.099952 (so trực tiếp với CPU f64, `compare_browser`) | 1 | 0.091163 | 1 | 60 | 0 lỗi, exit 0 |
| Edge 157 | BrowserWebGpu (vendor nvidia, architecture ampere) | 0.099952 (so trực tiếp với CPU f64, `compare_browser`) | 1 | 0.091163 | 1 | 60 | 0 lỗi, exit 0 |

Các số ở bảng này lấy từ đầu ra lệnh: dòng `backend <tên>: ...` của `gpu_parity` (chạy `--nocapture`, Vòng sửa 1); dòng `60 ca so sánh, ...` của `compare_browser` cho `chrome` và `msedge` (Vòng sửa 1); dòng `180 so sánh golden, ΔE2000 tối đa 0.091163, lệch 8-bit tối đa 1` của `every_backend_matches_stored_golden` (lệnh `cargo test -p edp-engine --test golden -- --nocapture --test-threads=1`, Vòng sửa 2). Các số "chung" ở cột golden là giá trị tổng hợp của 180 ca, test không tách theo backend.

## Phát hiện
1. Ảnh vào lưu f16 (ADR-005): khi tham chiếu CPU nhận ảnh vào đã qua f16 (`img.quantize_f16()`), GPU lệch tối đa ΔE2000 0.099952 và 1 bậc 8-bit (trên cả 3 backend native và cả 2 trình duyệt). Khi tham chiếu CPU giữ ảnh vào f32, GPU lệch tối đa ΔE2000 0.703840 và 8 bậc 8-bit trên cả 3 backend native (chỉ ghi nhận, không phải điều kiện đạt). Ca đầu tiên đạt lệch 8 bậc là `nvidia_vulkan / exp_plus5 / noise_hdr` (dòng `ca đầu tiên đạt lệch 8-bit lớn nhất so với tham chiếu ảnh vào f32` của `gpu_parity`; test in một dòng cho cả lần chạy, theo thứ tự backend, Recipe, ảnh). Phép đo chỉ cho thấy mức lệch thay đổi theo việc ảnh vào có qua f16 hay không; chưa tách riêng nguyên nhân. Cần theo dõi ở phần (b) với ảnh thật.
2. Cờ khả năng STORAGE_BINDING cho rgba16float: `gpu_info` báo `rgba16float_storage_write=true` trên cả 6 adapter (NVIDIA Vulkan, AMD Vulkan, NVIDIA Dx12, AMD Dx12, Microsoft Basic Render Driver, NVIDIA GL; Task 1). Cờ này là khả năng định dạng của wgpu (`allowed_usages` chứa STORAGE_BINDING), chưa phải ghi thử. Ghi thật (render ghi storage texture rgba16float và test đạt) chỉ đã chạy trên NVIDIA Vulkan, NVIDIA D3D12, WARP (test native) và Chrome 156, Edge 157 (WebGPU, adapter nvidia/ampere). AMD Vulkan, AMD Dx12 và NVIDIA GL chưa chạy render thật. Cờ rgba32float cũng báo `true` trên cả 6 adapter (chỉ là cờ, cùng điều kiện). Kết luận "không cần đường lùi rgba32float" chỉ áp dụng cho 5 backend đã chạy thật (3 native và 2 trình duyệt), không áp dụng cho ba backend còn lại.
3. WebGPU không đưa tên adapter qua wgpu (chuỗi rỗng); dùng `navigator.gpu` đọc vendor/architecture: Chrome 156 và Edge 157 đều báo `vendor` = nvidia, `architecture` = ampere; `device` và `description` rỗng (`target/web-test/out/chrome.json`, `msedge.json`, Task 7).
4. Trình duyệt chạy headless (Playwright, channel chrome và msedge, không đổi cờ), không có lỗi trình duyệt (Task 7).
5. Số đo nền: kích thước ảnh lớn đo là 6000×4000 = **24,0 MP** (nhãn trước đây ghi nhầm 26 MP; bản spec ghi 26 MP và 6000×4000 là kích thước dự kiến, hai điều này không khớp nhau). Số D3D12 không ổn định giữa các lần chạy: lần chạy 5 lần đo (`... bench -- 5`) cho compute neutral D3D12 82,23 ms (Vulkan 10,69 ms) và all_ops D3D12 15,54 ms (Vulkan 17,25 ms); lần chạy 11 lần đo (`... bench -- 11`, bảng dưới) cho neutral D3D12 14,47 ms (Vulkan 11,55 ms) và all_ops D3D12 18,01 ms (Vulkan 15,79 ms). Không dùng số 82,23 ms cho CR-GD0-02; chưa điều tra nguyên nhân dao động.
6. Golden: 60 tệp `.edpg` tổng 539928 byte; cộng `manifest.json` (1960 byte) là 541888 byte; `du` báo 692 KB do làm tròn cấp phát đĩa (Task 6). Kiểm chứng của controller (không phải lệnh của Task 8): controller so từng byte cả 61 tệp trong `tests/golden` với bản golden đã sinh trước đó ở `E:\tools\probe\gd1a` (theo sổ cái SDD, Task 6); tất cả giống từng byte, nên sinh lại golden trên cùng GPU và driver cho kết quả tất định.

## Số đo nền (chỉ ghi nhận; Q-009 và DEC-018 vẫn hoãn)

Lệnh: `cargo run --release -q -p edp-engine --example bench -- 11` (controller chạy lại sau review cuối; nhãn ảnh đã sửa thành 24MP). Mỗi số là trung vị của 11 lần đo, đơn vị ms. `upload_ms` gồm cả chuyển f32 sang f16 trên CPU; `readback_ms` gồm cả chuyển f16 sang f32 trên CPU (đây là chỗ đo, không phải lỗi). Bảng 5 lần đo của Task 8 được thay bằng bảng này; số cũ còn ở `docs/gd1/GD1a.json` mục `bench_run5`.

| Backend | Adapter | Ảnh | Recipe | upload_ms | compute_ms | readback_ms | total_ms |
|---|---|---|---|---|---|---|---|
| nvidia_vulkan | NVIDIA GeForce RTX 3050 Laptop GPU | 24MP (6000x4000) | neutral | 313.00 | 11.55 | 338.05 | 662.60 |
| nvidia_vulkan | NVIDIA GeForce RTX 3050 Laptop GPU | 24MP (6000x4000) | all_ops | 316.60 | 15.79 | 343.48 | 675.87 |
| nvidia_vulkan | NVIDIA GeForce RTX 3050 Laptop GPU | 2MP proxy (1600x1250) | neutral | 22.39 | 0.60 | 25.37 | 48.36 |
| nvidia_vulkan | NVIDIA GeForce RTX 3050 Laptop GPU | 2MP proxy (1600x1250) | all_ops | 22.82 | 1.30 | 24.78 | 48.89 |
| nvidia_dx12 | NVIDIA GeForce RTX 3050 Laptop GPU | 24MP (6000x4000) | neutral | 306.86 | 14.47 | 339.50 | 660.82 |
| nvidia_dx12 | NVIDIA GeForce RTX 3050 Laptop GPU | 24MP (6000x4000) | all_ops | 300.25 | 18.01 | 332.75 | 651.02 |
| nvidia_dx12 | NVIDIA GeForce RTX 3050 Laptop GPU | 2MP proxy (1600x1250) | neutral | 23.63 | 1.19 | 23.45 | 48.28 |
| nvidia_dx12 | NVIDIA GeForce RTX 3050 Laptop GPU | 2MP proxy (1600x1250) | all_ops | 22.95 | 1.70 | 22.43 | 47.07 |

Ghi chú: đo bằng `Instant` quanh từng bước, không gồm thời gian khởi tạo `Renderer` và biên dịch pipeline (đã làm một lần khởi động trước khi đo). Chưa điều tra nguyên nhân dao động của số D3D12 giữa các lần chạy.

## Lệch so với spec và giới hạn của bằng chứng (khai báo sau review cuối)

1. **Điều kiện của tiêu chí 3.** PASS dựa vào tham chiếu CPU nhận ảnh vào đã qua f16 (`img.quantize_f16()`), cách hiểu đã nêu trong tóm tắt plan mà chủ dự án duyệt (2026-11-08, "duyệt thực hiện"). Với tham chiếu giữ ảnh vào f32, GPU lệch 8 bậc (ΔE2000 0.703840), vượt dung sai 1 bậc. Ca đo được: `nvidia_vulkan / exp_plus5 / noise_hdr`. Nguyên nhân chưa được tách bằng phép đo.
2. **Golden sinh từ GPU, không phải từ tham chiếu CPU.** Spec mục 5 nói golden là kết quả tham chiếu 16-bit; plan và `make_golden.rs` sinh golden từ NVIDIA GeForce RTX 3050 qua Vulkan (xem `tests/golden/manifest.json`). Các test golden (`every_backend_matches_stored_golden`, `backends_agree_...`, và phần "so với golden" của trình duyệt) là GPU so với GPU của một máy và một driver. Tiêu chí 3 không dựa vào chúng mà dựa vào phép so trực tiếp với tham chiếu CPU f64. **Chủ dự án chấp nhận cách này (2026-11-08, "chấp nhận cách hiện tại")**: không sinh lại golden từ tham chiếu CPU; golden vẫn từ NVIDIA Vulkan. Hệ quả cần nhớ: đổi GPU hoặc cập nhật driver có thể buộc sinh lại golden bằng `make_golden`.
3. **Tham chiếu CPU không hoàn toàn độc lập với đường GPU.** Module `reference` nằm trong thư viện (không phải mã test) và `Renderer::dispatch` gọi `reference::prepare`, nên GPU và CPU dùng chung bảng đường cong Fritsch–Carlson (f64), ánh xạ `intensity/100` và bước `validate()`. Test so GPU với CPU không phát hiện được lỗi trong nội suy monotone cubic hay ánh xạ intensity (phần "tự so với chính mình"). Chỉ có test tính chất trong `curve.rs` (đi qua điểm điều khiển, đơn điệu, hằng ngoài khoảng) kiểm phần đó. `quantize_f16` (tham chiếu) và `to_rgba_f16_bits` (tải lên GPU) cùng dùng crate `half`. Phần viết riêng cho GPU: phơi sáng, Oklab, ma trận, sRGB, tetrahedral (WGSL); hằng số ma trận trong WGSL được sinh từ `reference::color`.
4. **Sàn độ chính xác của ảnh ra.** Ảnh ra là texture `rgba16float` ở dạng sRGB mã hóa (độ phân giải khoảng 2^-11 ở vùng 0,5 đến 1), và golden "16-bit" chỉ mang độ chính xác f16. Cả 5 backend, kể cả WARP chạy trên CPU, cho cùng ΔE2000 tối đa 0.099952. Theo suy luận của reviewer (chưa kiểm bằng đo), số này nhiều khả năng bị chi phối bởi lượng tử f16 chung, nên test không phân biệt được sai khác giữa các backend nhỏ hơn mức đó. Rủi ro cho xuất TIFF 16-bit và Linear DNG ở phần (d): có thể cần ảnh ra f32.
5. **Tile.** Test tile chạy trên một ảnh nhiễu 100×60 (giá trị 0 đến 1,5, không âm), chỉ native. Với phép theo từng pixel, kết quả giống từng bit gần như được bảo đảm theo cấu tạo (cùng shader, cùng texture, chỉ khác `region`), nên test chủ yếu kiểm logic offset và ghép; không phải bằng chứng cho tile có halo ở phần (b).
6. **LUT thử.** Test GPU dùng `warm_lut(33)` và `twist_lut(17)` sinh bằng công thức trong `testutil.rs`, không dùng tệp `tests/fixtures/warm_33.cube` của S-3. Hai tệp `.cube` chỉ được đọc và kiểm một điểm trong `parses_the_s3_spike_cube_fixtures`; `identity_33.cube` không dùng trong test GPU.
7. **Nhận dạng adapter của trình duyệt là suy ra.** Vendor và architecture lấy từ một lần `navigator.gpu.requestAdapter()` riêng ở JS (`tools/browser-test/index.html`), còn wasm gọi `request_adapter` mặc định riêng; hai lần cùng mặc định nên hợp lý là cùng adapter, nhưng chưa chứng minh trực tiếp.
8. **Bản build wasm.** Bằng chứng tiêu chí 1 ở trên là bản `--release`; reviewer cuối đã chạy đúng lệnh spec (`cargo build --target wasm32-unknown-unknown -p edp-wasm`, bản dev) và thành công. Reviewer cuối không chạy lại trình duyệt; số Chrome và Edge do controller tự chạy lại ở Task 7.
9. **Nguồn BT.2020.** Bảng 3 của ITU-R BT.2020-2 đọc từ tệp PDF của ITU đã tải về máy; trang mục lục https://www.itu.int/rec/R-REC-BT.2020 nay có trong chú thích của `color.rs`. Ma trận primaries còn được đối chiếu với phân số công bố của W3C CSS Color 4 bằng test.
10. **Chưa điều tra:** độ lệch khoảng 1e-4 khi đổi trắng Rec.2020 sang Oklab (`rec2020_white_is_oklab_white`, dung sai 5e-4).

## Điểm tạm thời (chuyển cho phần (b))
- P1: đường cong áp lên L của Oklab chỉ để thử hạ tầng; chưa phải quyết định công thức tone.
- P2: cắt từng kênh về [0,1] trước khi tra LUT; thuật toán gamut mapping chưa chốt.

## Chưa kiểm chứng
- Ảnh thật (chỉ ảnh tổng hợp ở (a)); công thức WB, tone, HSL, grading; halo cho phép lân cận; ảnh lớn hơn 24 MP và 100 MP; tải đồng thời nhiều job; Photoshop.
- Tile trên ảnh lớn (test tile chỉ dùng một ảnh 100×60), và tile trên trình duyệt (test tile chỉ chạy trên backend native).
- Ghi thật storage texture rgba16float trên AMD Vulkan, AMD Dx12 và NVIDIA GL (chỉ có cờ khả năng).
- Hiệu năng trình duyệt: chưa đo.
- Ảnh ra f32 cho TIFF 16-bit và Linear DNG (phần (d)); tile có halo (phần (b)); độc lập kiểm bảng đường cong và ánh xạ intensity bằng giá trị công bố.
- Nguyên nhân độ lệch 1e-4 của trắng Oklab; nguyên nhân dao động số đo D3D12.
