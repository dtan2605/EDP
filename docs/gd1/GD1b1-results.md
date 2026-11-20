# GĐ1b1 — Kết quả: cân bằng trắng, vùng tông, contrast, đường cong

Ngày: 2026-11-09. Spec: docs/superpowers/specs/2026-11-08-edp-gd1b1-tone-wb-design.md. Plan: docs/superpowers/plans/2026-11-09-edp-gd1b1-tone-wb.md.

Máy: Windows 11 (10.0.26200); GPU NVIDIA GeForce RTX 3050 Laptop (Vulkan và D3D12), WARP (Microsoft Basic Render Driver), Chrome 156 và Edge 157 (WebGPU, vendor nvidia, architecture ampere; theo `target/web-test/out/*.json`, Task 6).

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | cargo test --workspace và build wasm32 đạt | PASS | `cargo test --workspace -- --test-threads=1` (Task 8, Bước 1, lần 3): edp_core 13 đạt; edp_engine lib 62 đạt; b1_parity 4 đạt; golden 2 đạt; gpu_parity 3 đạt; edp_wasm 0 test; thoát 0. Build wasm32 release (`cargo build -p edp-wasm --target wasm32-unknown-unknown --release`, Task 6, Bước 2): `Finished release`. Kích thước đo ở Task 8: xem bảng "Kết quả đo". Hai lần chạy trước bị lỗi tạm thời, xem mục Phát hiện 1. |
| 2 | Test tính chất đạt trên CPU và GPU | PASS | CPU: test trong `reference/wb.rs` (`kim_agrees_with_krystek_in_uv`, `kim_is_continuous_at_range_joins_and_clamps_outside`, `tint_moves_along_the_normal_by_the_stated_duv_and_upward_for_positive`, `directions_are_as_specified`, `kelvin_above_model_limit_equals_the_limit`); `reference/tone.rs` (`contrast_curve_properties_for_both_spaces`, `zones_keep_channel_ratios_so_gray_stays_gray_and_hue_is_kept`, `output_luminance_never_decreases_with_input_luminance_for_every_slider_combination`, `variant_a_keeps_oklab_a_and_b_and_changes_only_lightness`, `variant_b_keeps_neutral_gray_neutral`). Đều nằm trong 62 test lib (Task 8, Bước 1). GPU: `b1_gpu_white_balance_and_tone_directions` (b1_parity, Task 8, Bước 1). |
| 3 | GPU khớp CPU f64 trên 5 backend, cả A và B; tile giống từng bit | PASS | Native, `b1_gpu_matches_cpu_reference_for_every_case_on_every_backend` (Task 5, Bước 3): nvidia_vulkan, nvidia_dx12, warp, mỗi backend 45 ca (gồm cả phương án A và B): ΔE2000 tối đa 0.101815, lệch 8-bit tối đa 1. Trình duyệt, `compare_browser` (Task 6, Bước 3): chrome và msedge, 225 ca mỗi trình duyệt, 0 lỗi, ΔE2000 tối đa 0.101815, lệch 8-bit tối đa 1 so với tham chiếu CPU f64. Tile: `b1_tiled_render_is_bit_identical_to_whole_render_for_every_case` (Task 8, Bước 1, đạt) trên ba backend native. |
| 4 | Nguồn số liệu mới có URL và đã đối chiếu bằng test | PASS | Ba nguồn trong bảng "Nguồn số liệu mới" của plan (Kim và cộng sự, Planckian locus: https://en.wikipedia.org/wiki/Planckian_locus; CIE 1960 và Duv: https://en.wikipedia.org/wiki/CIE_1960_color_space, https://en.wikipedia.org/wiki/Correlated_color_temperature; Bradford: https://en.wikipedia.org/wiki/LMS_color_space). Đối chiếu bằng test: `kim_agrees_with_krystek_in_uv` (lệch uv tối đa 2.9e-4), `xy_uv_roundtrip`, `bradford_reproduces_w3c_d65_to_d50` (đều trong 62 test lib, đạt). |
| 5 | Chủ dự án duyệt bằng mắt, chọn A hoặc B, chốt tham số | PASS (có điều kiện, xem dưới) | Chủ dự án chọn phương án A (Oklab L) ngày 2026-11-09 theo đề xuất của trợ lý (dựa trên số đo `tone_diag` và yêu cầu giữ đúng màu ảnh sản phẩm), rồi xác nhận "xử lý theo hướng A và chốt, sang bước tiếp". Điều kiện khai báo: biên bản không ghi chủ dự án đã xem từng ảnh trong gói ảnh (`target/review/b1/`, `target/review/b1-preview/`), cũng không ghi tham số thẩm mỹ nào được chỉnh; các tham số giữ nguyên giá trị đề xuất và còn chỉnh được sau (tham số, không phải kiến trúc). |
| 6 | Tài liệu này và GD1b1.json | PASS | Tệp này và `docs/gd1/GD1b1.json`; JSON kiểm bằng `json.load` (Task 8, Bước 3). |

Tổng: 6/6 PASS (tiêu chí 5 có điều kiện đã khai báo). **GĐ1b1 đóng ngày 2026-11-09** sau quyết định của chủ dự án: chọn phương án A. Phương án B (`ToneSpace::PerChannelSrgb`) chưa bị xóa khỏi mã; ruling của controller: việc xóa B (shader, render, tham chiếu, ca thử, golden, wasm, review_pack, tone_diag) được làm như Task 1 của plan (b2), vì (b2) cũng sửa shader và phải sinh lại golden. Đến lúc đó B vẫn có trong mã nhưng không được dùng cho tính năng mới.

## Kết quả đo

Lệnh nguồn ghi trong cột "Nguồn".

| Đối tượng | ΔE2000 tối đa | Lệch 8-bit tối đa | Số ca | Nguồn |
|---|---|---|---|---|
| nvidia_vulkan (so với CPU f64) | 0.101815 | 1 | 45 | `b1_parity`, Task 5, Bước 3 |
| nvidia_dx12 (so với CPU f64) | 0.101815 | 1 | 45 | `b1_parity`, Task 5, Bước 3 |
| warp (so với CPU f64) | 0.101815 | 1 | 45 | `b1_parity`, Task 5, Bước 3 |
| chrome 156 (so với CPU f64) | 0.101815 | 1 | 225 | `compare_browser`, Task 6, Bước 3 |
| msedge 157 (so với CPU f64) | 0.101815 | 1 | 225 | `compare_browser`, Task 6, Bước 3 |
| chrome 156 (so với golden) | 0.104487 | 1 | 225 | `compare_browser`, Task 6, Bước 3 |
| msedge 157 (so với golden) | 0.104487 | 1 | 225 | `compare_browser`, Task 6, Bước 3 |
| Golden, 675 so sánh (3 backend native × 225 ca) | 0.106010 | 1 | 675 | `every_backend_matches_stored_golden`, Task 5, Bước 7 |
| Lệch giữa backend và NVIDIA Vulkan | 0.106008 | 1 | chưa ghi trong báo cáo Task 5 | `backends_agree_with_the_reference_backend_within_tolerance`, Task 5, Bước 7 |

Ghi chú: ba backend native cho cùng ΔE2000 tối đa 0.101815 ở `b1_parity`; số này trùng nhau trên cả ba, đúng như ghi nhận ở Task 5. Golden sinh từ NVIDIA Vulkan (chấp nhận ở GĐ1a).

Kích thước wasm (đo ở Task 8, Bước 1): `target/wasm32-unknown-unknown/release/edp_wasm.wasm` 1703252 byte (tệp build thô); `target/web-test/pkg/edp_wasm_bg.wasm` 492710 byte (sau wasm-bindgen, tệp phục vụ trình duyệt). Hai tệp khác loại, không so với GĐ1a (GĐ1a ghi 1673118 byte cho tệp thô ở thời điểm đó).

## Phát hiện
1. Lệnh `cargo test --workspace` gặp lỗi tạm thời `os error 1455` (paging file quá nhỏ) hai lần khi chạy trong Task 8 (`E:\tools\tmp\task8_test.log`, `E:\tools\tmp\task8_test2.log`); chạy lại đạt; nguyên nhân chưa xác định. Lần chạy thứ ba (lệnh gốc, không đổi cờ) thoát 0 với đủ số test ở tiêu chí 1. Không đổi paging file hay cấu hình hệ thống.
2. wasm: giới hạn 64 thiết bị WebGPU được quan sát ở workspace thử trước khi viết plan. KHÔNG đo lại trong lần thực thi này, không có số lần quan sát. Cách xử lý trong mã: wasm dùng lại một `Renderer` (thread_local trong `crates/edp-wasm/src/lib.rs`) thay vì tạo mới mỗi lần render.
3. Trình duyệt chạy headless (Playwright, channel chrome và msedge), không lỗi trình duyệt (Task 6). Vendor và architecture lấy được từ `navigator.gpu`; device và description rỗng (Task 6).
4. Tile: test tile chỉ chạy trên ba backend native (không trên trình duyệt) và trên một ảnh nhiễu 100×60 (`noise(100, 60, 0.0, 1.5, 21)`).

## Số đo giúp chọn A hoặc B (từ `tone_diag`)

Lệnh: `cargo run --release -q -p edp-engine --example tone_diag -- --raw target/review/b1/raw/selftest_sample.f32` (Task 7, Bước 3b). Bảng tổng hợp trên ảnh tổng hợp chart24:

| contrast | Phương án | Đổi chroma (TB) | Lệch hue (TB) | Lệch hue max | Ra ngoài gam |
|---|---|---|---|---|---|
| -50 | A | +0.0% | 0.00° | 0.00° | 0.00% |
| -50 | B | -0.9% | 1.15° | 4.49° | 0.00% |
| +50 | A | +0.0% | 0.00° | 0.00° | 12.50% |
| +50 | B | +0.6% | 1.08° | 4.10° | 0.00% |
| +100 | A | +0.0% | 0.00° | 0.00° | 12.50% |
| +100 | B | +1.1% | 2.06° | 7.54° | 0.00% |

Đọc bảng: A giữ hue và chroma theo cấu tạo nhưng một phần màu sáng bão hòa ra ngoài gam sRGB (bị cắt ở đầu ra); B không ra ngoài gam nhưng lệch hue. Chưa có số trên ảnh RAW thật trong lần thực thi này (khối RAW chỉ có mẫu thang xám tổng hợp, không có pixel đủ chroma).

## Khai báo giới hạn và điểm lệch (bài học review cuối của (a))
- Kelvin trên 25000 K bị kẹp ở 25000 K vì hàm Planckian chỉ hợp lệ đến 25000 K; chủ dự án đã chọn giữ kẹp (2026-11-09). Mất tối đa khoảng 1,2 ΔE2000 ở 50000 K nếu đường màu vật đen tiếp tục đổi (ước tính của trợ lý, nội suy theo mired tới giới hạn T->vô cùng của trang nguồn).
- Hệ số Kim suy ra từ chuỗi ký tự bị mất dấu mũ; được kiểm chéo với Krystek (lệch uv tối đa 2.9e-4), không phải đối chiếu với văn bản gốc.
- Ma trận Bradford: dấu âm xác định bằng phép thử với ma trận D65 sang D50 của W3C (tóm tắt do công cụ đọc, chưa đối chiếu văn bản gốc).
- Tham số thẩm mỹ (WB_TINT_DUV_AT_150, CONTRAST_RANGE, cửa sổ và biên độ bốn vùng tông) là đề xuất, chưa được mắt chủ dự án duyệt.
- Golden sinh từ NVIDIA Vulkan (chủ dự án chấp nhận ở GĐ1a). Bảng đường cong Fritsch-Carlson dùng chung giữa CPU và GPU (đã khai báo ở GĐ1a).
- Ảnh vào lưu f16 (ADR-005) và ảnh ra rgba16float: sàn độ chính xác; test dùng tham chiếu nhận ảnh vào qua f16 như GĐ1a.
- Tile chỉ kiểm trên một ảnh nhiễu 100x60 cho 45 ca, native; chưa có tile có halo.
- Gói ảnh RAW chưa tạo: chờ chủ dự án chọn tệp.

## Việc chờ chủ dự án
1. Chọn tệp RAW dùng cho gói ảnh (mặc định: không tệp nào).
2. (đã xong 2026-11-09) Chọn phương án: A. Tham số thẩm mỹ còn chỉnh được khi chủ dự án xem ảnh RAW thật.
3. (đã xong) Kelvin trên 25000 K: giữ kẹp.
