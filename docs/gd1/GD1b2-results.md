# GĐ1b2 — Kết quả: màu (saturation, vibrance, HSL, grading) và gamut mapping

Ngày: 2026-11-09. Spec: docs/superpowers/specs/2026-11-09-edp-gd1b2-color-gamut-design.md. Plan: docs/superpowers/plans/2026-11-09-edp-gd1b2-color-gamut.md.

Máy: Windows 11 (10.0.26200); GPU NVIDIA GeForce RTX 3050 Laptop (Vulkan và D3D12), WARP (Microsoft Basic Render Driver), Chrome 156 và Edge 157 (WebGPU, vendor nvidia, architecture ampere; theo `target/web-test/out/*.json`, Task 6). Chrome và Edge dùng cùng một GPU, nên không phải hai adapter độc lập.

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Phương án B đã xóa; kiểm 0 và 0b đạt và được ghi | PASS | Kiểm 0: Task 1 Bước 5, 190/190 golden giống từng byte bản cũ (0 khác, 0 thiếu). Xóa B: Task 1 Bước 2 (xóa `tone_diag.rs`, sửa 14 tệp); build và test không lỗi (Task 1 Bước 3, 4). Kiểm 0b: Task 4 Bước 5 (bảng `golden_delta`), đối chiếu từng tệp trong Task 8: 170 tệp đổi, 20 tệp giống, toàn bộ 20 tệp giống là ca `gray_ramp` (danh sách ở `E:\tools\tmp\b2_t8_cmp_t3_t4.txt`). |
| 2 | `cargo test --workspace` và build wasm32 đạt | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (Task 8, Bước 1): edp_core 15, edp_engine lib 80, b1_parity 4, b2_parity 5, golden 2, gpu_parity 3, edp_wasm 0; không lỗi. Build wasm32 release: Task 5 Bước 5 (`Finished release`); file có mặt ở Task 8 Bước 2. |
| 3 | Test tính chất đạt trên CPU và GPU | PASS | CPU: `reference::gamut::tests` (9 test, Task 2 Bước 3); `reference::coloradj::tests` (10 test, Task 8 Bước 1, nằm trong 80 test lib); GPU: `b2_parity` (5 test, gồm `b2_gpu_saturation_minus_100_gives_neutral_output`, `b2_gpu_grade_tints_shadows_toward_the_wheel_hue_and_not_highlights`, `b2_gpu_hsl_changes_only_the_selected_band`, `b2_gpu_gamut_mapping_keeps_hue_where_per_channel_clipping_does_not`), `b1_parity` (4 test). Tất cả đạt trong Task 8 Bước 1. |
| 4 | GPU khớp CPU f64 trên 5 backend; tile giống từng bit | PASS (tile chỉ trên native) | Native, `b1_parity` (Task 5 Bước 3): nvidia_vulkan, nvidia_dx12, warp, mỗi backend 54 ca, ΔE2000 tối đa 0.105429, lệch 8-bit tối đa 1. Trình duyệt, `compare_browser` (Task 6 Bước 3): chrome và msedge, 324 ca mỗi trình duyệt, 0 lỗi, ΔE2000 tối đa 0.105429, lệch 8-bit tối đa 1. Tile: `b1_tiled_render_is_bit_identical_to_whole_render_for_every_case` (b1_parity) và `tiled_render_is_bit_identical_to_whole_render` (gpu_parity) đạt trong Task 8 Bước 1, chỉ trên ba backend native. |
| 5 | Nguồn gamut mapping có URL, giấy phép ghi trong mã và tài liệu; hằng số đã đối chiếu độc lập | PASS | `GD1b2-gamut-notes.md` (URL, giấy phép MIT trong `reference/gamut.rs`, số đo Task 2 Bước 3). |
| 6 | Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số | PASS (có điều kiện) | Chủ dự án xem gói ảnh gọn trên ảnh `spikes/samples/DSC_0995.NEF`, nêu nhận xét (ghi ở mục "Lần chỉnh 1"), trợ lý chỉnh ba chỗ rồi dựng lại gói (`target/review/b2c-v3/`, tăng sáng +2 EV), chủ dự án chọn "Duyệt luôn thông số hiện tại". Điều kiện khai báo: duyệt trên **một ảnh** (DSC_0995.NEF) và biên bản không ghi chủ dự án đã xem lại từng ảnh của gói v3; dải bảo vệ da của vibrance suy ra từ phân bố hue của ảnh đó; grading và gamut mapping được chủ dự án nhận xét "ổn" ở gói đầu, giữ nguyên. |
| 7 | Tài liệu này và GD1b2.json | PASS | Tệp này và `docs/gd1/GD1b2.json` (kiểm bằng `json.load`, Task 8 Bước 5). |

Tổng: 7/7 PASS (tiêu chí 6 có điều kiện đã khai báo). **GĐ1b2 đóng ngày 2026-11-09.** Chủ dự án duyệt thông số "hiện tại" (sau lần chỉnh 1) khi được hỏi rõ ý nghĩa của chữ "duyệt".

## Kết quả đo

Lệnh nguồn ghi trong cột "Nguồn".

| Đối tượng | ΔE2000 tối đa | Lệch 8-bit tối đa | Số ca | Nguồn |
|---|---|---|---|---|
| nvidia_vulkan (so với CPU f64) | 0.105429 | 1 | 54 | `b1_parity`, Task 5 Bước 3 |
| nvidia_dx12 (so với CPU f64) | 0.105429 | 1 | 54 | `b1_parity`, Task 5 Bước 3 |
| warp (so với CPU f64) | 0.105429 | 1 | 54 | `b1_parity`, Task 5 Bước 3 |
| chrome 156 (so với CPU f64) | 0.105429 | 1 | 324 | `compare_browser`, Task 6 Bước 3 |
| msedge 157 (so với CPU f64) | 0.105429 | 1 | 324 | `compare_browser`, Task 6 Bước 3 |
| chrome 156 (so với golden) | 0.123537 | 1 | 324 | `compare_browser`, Task 6 Bước 3 |
| msedge 157 (so với golden) | 0.123537 | 1 | 324 | `compare_browser`, Task 6 Bước 3 |
| Golden, 972 so sánh (3 backend native × 324 ca) | 0.147242 | 1 | 972 | `golden`, Task 5 Bước 5 |
| Lệch giữa backend và NVIDIA Vulkan | 0.147267 | 1 | — | `golden`, Task 5 Bước 5 |

Ghi chú: ba backend native cho cùng ΔE2000 tối đa 0.105429 ở `b1_parity`. Golden sinh từ NVIDIA Vulkan (chấp nhận ở GĐ1a). Số golden ở Task 5 (0.147242) khác số ở Task 4 (0.123537) vì golden đã sinh lại sau khi thêm phép màu.

Kích thước wasm (Task 8 Bước 2, lệnh `ls -l`):

| Tệp | Byte |
|---|---|
| `target/wasm32-unknown-unknown/release/edp_wasm.wasm` (tệp build thô) | 1739647 |
| `target/web-test/pkg/edp_wasm_bg.wasm` (sau wasm-bindgen, tệp phục vụ trình duyệt) | 528278 |

So với GĐ1b1 (`GD1b1-results.md`): 1703252 và 492710 byte. Tăng khoảng 36395 byte (tệp thô) và 35568 byte (tệp `pkg`).

## Tác động của gamut mapping lên golden cũ

Bảng Task 4 Bước 5 (golden trước Task 4 so với golden sau gamut mapping, trước phép màu):

```
ảnh             giống      đổi   chỉ mới     ΔE2000 max      ΔE2000 TB  8-bit max
chart24             0       38         0        47.5223         5.5885        253
gradient            0       38         0        41.2611         4.1481        253
gray_ramp          20       18         0        23.3796         1.1167        228
noise_hdr           0       38         0        56.8525        12.2427        255
noise_unit          0       38         0        55.2005         3.8422        254
sat_grid            0        0        38         0.0000         0.0000          0
```

Nhận xét: đây là hệ quả có chủ ý (spec mục 3.8): gamut mapping thay cắt từng kênh, nên mọi ca có pixel ngoài gam sRGB đổi. Số 170 tệp đổi khớp với 170 ca đổi ở bảng trên (38 + 18 + 38 + 38 + 38 = 170, 20 tệp giống). Tệp `sat_grid` là ảnh mới nên chỉ có phía mới.

Bảng Task 5 Bước 4 (golden sau Task 4 so với golden sau phép màu): 22 tệp golden cũ lệch một đơn vị f16, ΔE2000 tối đa 0.0839, lệch 8-bit tối đa 0:

```
ảnh             giống      đổi   chỉ mới     ΔE2000 max      ΔE2000 TB  8-bit max
chart24            38        0        16         0.0000         0.0000          0
gradient           31        7        16         0.0337         0.0000          0
gray_ramp          38        0        16         0.0000         0.0000          0
noise_hdr          32        6        16         0.0625         0.0000          0
noise_unit         31        7        16         0.0839         0.0000          0
sat_grid           36        2        16         0.0624         0.0002          0
```

Nguyên nhân (theo ghi chú Task 5 và điểm 8 của plan): mã shader đổi làm trình biên dịch GPU xếp lại làm tròn; không phải thay đổi ngữ nghĩa. Golden sinh lại ở Task 5 là 324 tệp; bản sao lưu nằm ở `E:\tools\tmp\golden_t3` (Task 4) và `E:\tools\tmp\golden_t4` (Task 5).

## Phát hiện

1. Mã gamut clipping của tác giả chia cho max(eps, C), nên với pixel gần xám bị cháy sáng cho kết quả vô nghĩa. Số đo cụ thể (t = 1e30, đầu ra cỡ 1e89 với rgb = (-0.2, -0.2, -0.2)) do controller đo ở workspace thử `E:\tools\probe\gd1b2` trước khi lập plan (ví dụ chẩn đoán đã xóa) và **không được chạy lại trong Task 1 đến 8**; mã của tác giả không còn trong dự án (đã thay bằng hướng đơn vị). Dự án dùng hướng đơn vị.
2. Số đo của Task 2 xác nhận bước Halley cho cusp đạt 2.489040e-5 trên 875 pixel so với chia đôi. Số 6.2e-3 cho 1 bước do controller đo ở workspace thử (đặt `CUSP_STEPS = 1`), chưa chạy lại trong thực thi.
3. Task 1 Bước 6: `b1_parity` ghi 0.101231 (ca `wb_tint_p150` / `noise_hdr`), khác số của (b1) (0.101815). Lý do: bộ ca đã đổi (xóa 7 ca phương án B và ca trùng), không phải thay đổi hành vi. Số đo nền sau cùng là 0.105429 (Task 5).
4. Task 1 Bước 6: số ΔE2000 của `gpu_parity` không được ghi lại trong lần chạy đó (bộ lọc `grep` không khớp dòng in ra); test đạt.
5. Lần chạy `cargo test --workspace` của Task 8 (Bước 1) đạt ở lần đầu, không gặp lỗi tạm `os error 1455`. Lệnh Bước 1 không có `--release` nên chạy ở profile debug; số ΔE2000 và lệch 8-bit lấy từ Task 5 và Task 6 (chạy release).
6. Trong Task 5, golden cũ lệch một đơn vị f16 (xem bảng ở trên) do trình biên dịch GPU; không có tệp cũ nào lệch ΔE2000 trên 0.2.
7. Cả hai trình duyệt đều chạy trên cùng NVIDIA Ampere qua WebGPU. Chưa có bằng chứng trên adapter khác (ví dụ AMD tích hợp).

## Khai báo giới hạn và điểm lệch

Mười điểm "Chỗ cố ý ngoài spec" của plan:

1. Hướng (a, b) của gamut mapping luôn là vector đơn vị (hướng (1, 0) nếu chroma bằng 0); mã gốc của tác giả chia cho max(eps, C). Lý do đã đo (theo plan): với pixel gần xám bị cháy sáng, mã gốc cho kết quả vô nghĩa. Sửa so với tác giả; test màu cực trị.
2. Cusp dùng 2 bước Halley (`CUSP_STEPS = 2`); tác giả dùng 1 và cho phép 2 đến 3. 1 bước cho sai khác tới 6.2e-3 (đo ở workspace thử, chưa chạy lại trong thực thi); 2 bước: 2.489040e-5 (Task 2). Chi phí shader thêm một vòng lặp nhỏ.
3. Pixel có mọi kênh sRGB tuyến tính trong [-1e-6, 1 + 1e-6] được coi là trong gam và giữ nguyên (spec ghi "bit-exact"). Tránh nhánh khác nhau giữa CPU và GPU; bit-exact chỉ trong dung sai 1e-6.
4. Tham chiếu chia đôi quét 512 mẫu rồi chia đôi 80 lần. Quét 4096 mẫu làm bộ test CPU quá chậm. Không đổi kết quả đo.
5. Ma trận Oklab của tác giả cho sRGB lệch ma trận suy ra từ M1 của dự án tối đa 3.021683e-4 (Task 2 Bước 3). Gamut mapping dùng ma trận của tác giả để tự nhất quán.
6. Thêm ảnh thử `sat_grid` (216 màu bão hòa và HDR) vào bộ golden; bỏ ca `curve_s_A` trùng hệt `curve_s`; bỏ hậu tố `_A`. Số tệp golden: 225 (45 ca × 5 ảnh) → 190 (38 × 5, Task 1) → 228 (38 × 6, Task 4) → 324 (54 × 6, Task 5).
7. Gamut mapping làm đổi golden của mọi ca có ít nhất một ảnh thử với pixel ngoài gam sRGB. ΔE2000 giữa golden cũ và mới tới 56.8525 ở `noise_hdr` (Task 4 Bước 5). Bản cũ giữ ở `E:\tools\tmp\golden_t3`.
8. Sau Task 5, 22 tệp golden cũ lệch tối đa một đơn vị f16 (ΔE2000 tối đa 0.0839, 8-bit 0). Mã shader đổi làm trình biên dịch GPU xếp lại làm tròn; không phải thay đổi ngữ nghĩa.
9. `review_pack` được viết lại cho gói (b2); `tone_diag` bị xóa cùng phương án B. Gói (b1) cũ vẫn ở `target/review/b1`.
10. Tham chiếu CPU `clip_bisect` dùng chung công thức `L0` với tác giả. Chỉ công thức đơn giản dùng chung; phần dễ chép sai (đa thức, Halley, cusp) được kiểm độc lập.

Giới hạn bổ sung:

- Chỉ đích sRGB cho gamut mapping. Đích khác chưa được kiểm.
- Tham chiếu và mã tác giả dùng chung công thức `L0`; lỗi ở công thức này không được kiểm chéo.
- Tile chỉ kiểm trên ảnh nhiễu 100×60 native (test trong `b1_parity` và `gpu_parity`); chưa kiểm tile trên trình duyệt và chưa có tile có halo.
- Mã Ottosson đọc qua công cụ web và được dựng lại (xem `GD1b2-gamut-notes.md`).
- Tham số thẩm mỹ (`VIB_*`, `HSL_*`, `GRADE_*`, `COLOR_GATE_C`) là đề xuất; chưa được mắt chủ dự án duyệt.
- Tâm hue da 55 độ là giả định.
- Quy ước hue của bánh grading là hue OkLCh.
- Chưa có số trên ảnh RAW thật; gói ảnh RAW chưa tạo.

## Lần chỉnh 1 (2026-11-09, theo nhận xét của chủ dự án trên `DSC_0995.NEF`)

Nhận xét của chủ dự án (tóm tắt): vibrance −100 ổn; saturation và vibrance +100 làm da cam, vàng, xanh; HSL hue hàng blue làm mặt bàn thành xanh ngọc (−100) và tím (+100); HSL sat hàng red, purple, magenta ở −100 làm da xám, hàng blue ở −100 làm bàn đen; HSL lum hàng red −100 làm cả ảnh tối đen và nhiễu, +100 và hàng magenta làm nhiễu nặng, mất đổ bóng; grading và gamut mapping ổn.

Số đo trên chính ảnh đó (ví dụ chẩn đoán, chỉ in thống kê): ảnh rất tối (độ sáng L trung vị 0,225, tương đương xám khoảng 26/255, vì cầu nối RAW không tự làm sáng) và rất ít màu (chroma trung vị 0,018; 57,8% pixel có chroma ≤ 0,02); pixel có màu tập trung ở hue 0 đến 30 độ (12135 pixel, da và vùng ấm) và 240 đến 360 độ (bàn, bóng tối). Phát hiện:

1. Da trong ảnh nằm ở hue 0 đến 30 độ, **ngoài dải bảo vệ 55 ± 25 độ** của vibrance: ở vibrance +100 chroma vùng này tăng ×2 (đo +99,9%), không được bảo vệ.
2. `lum` của HSL **cộng độ sáng tuyệt đối** (±0,15): trên ảnh có L trung vị 0,225 đo được ΔL trung bình −0,119 ở hue 0 đến 30 độ khi red lum −100 (L 0,2 rơi xuống khoảng 0,08, gần đen) và +0,119 khi +100 (nâng cả vùng tối lên, làm phẳng đổ bóng và lộ nhiễu).
3. Hàng blue của HSL hue không đổi độ sáng pixel nào (ΔL ≈ 0); chưa giải thích được việc "da tối đi" mà chủ dự án thấy ở hàng này (có thể do tương phản với màu bàn đổi); đã hỏi lại chủ dự án.
4. Da nằm trong cả dải red, magenta, orange nên HSL sat −100 ở red, purple, magenta làm da xám một phần (đo: red sat −100 làm chroma hue 0 đến 30 độ giảm 79,6%): đúng theo thiết kế, không sửa bằng hằng số.

Thay đổi (cả bản tham chiếu CPU và shader; không phải hành vi của (b2) đã kiểm chứng trong plan nên mã trong dự án nay **khác** các giai đoạn `t1` đến `t7` ở `E:/tools/probe/gd1b2-stages` ở đúng các điểm sau):

| Hằng số hoặc công thức | Trước | Sau |
|---|---|---|
| `VIB_SKIN_HUE`, `VIB_SKIN_HALF`, `VIB_SKIN_PROTECT` | 55°, 25°, 0,5 | 35°, 45°, 0,8 (bảo vệ hue từ −10 đến 80 độ) |
| saturation phía dương | chroma ×(1 + s), +100 là ×2 | ×(1 + `SAT_POS_GAIN`·s) với `SAT_POS_GAIN` = 0,5, +100 là ×1,5; phía âm không đổi |
| HSL lum | L + 0,15·lum (`HSL_LUM_RANGE`) | L·(1 + 0,35·lum) (`HSL_LUM_GAIN`) |

Kiểm chứng sau chỉnh: `cargo test --workspace --release`: core 15, lib 80, b1_parity 4 (54 ca, ΔE2000 0.105429, 1 bậc), b2_parity 5, golden 2 (972 so sánh, ΔE2000 0.147242, 1 bậc), gpu_parity 3. Golden sinh lại (324 tệp; bản trước ở `E:/tools/tmp/golden_t5`); 8 ca màu đổi (ΔE2000 giữa golden trước và sau tới 16,3, đúng ca dùng saturation, vibrance, HSL lum), `gray_ramp` 3 tệp đổi tối đa ΔE2000 0,108 và 1 bậc 8-bit. Trình duyệt chạy lại sau chỉnh (2026-11-09): Chrome 156 và Edge 157, 324 ca, 0 lỗi, so với golden ΔE2000 tối đa 0.123537 và so với tham chiếu CPU f64 0.105429, lệch 8-bit tối đa 1 (lệnh `compare_browser`).

Gói ảnh mới: `target/review/b2c-v2/` (cùng 6 ảnh, **ảnh nguồn tăng sáng +3 EV** để xem trên ảnh đủ sáng).

## Việc chờ chủ dự án

Không còn việc chờ của (b2). Việc mở của dự án (không thuộc (b2)): kiểm tham số trên ảnh khác (đặc biệt tông da khác); bước chuẩn hóa phơi sáng tự động (cầu nối RAW không tự làm sáng, ảnh `DSC_0995.NEF` phải tăng +2 EV để xem); tư vấn pháp lý RISK-006 và RISK-010; file thử D750 và 450D.

Tài liệu thông số: [GD1b2-thong-so-de-hieu.md](GD1b2-thong-so-de-hieu.md) và [GD1b2-thong-so-ky-thuat.md](GD1b2-thong-so-ky-thuat.md) (bảng số tính lại sau lần chỉnh 1 bằng `examples/param_guide.rs`).
