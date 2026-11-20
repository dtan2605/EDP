# GĐ1d1b — Kết quả: xuất file ra các không gian màu khác sRGB

Ngày: 2026-11-13. Spec: docs/superpowers/specs/2026-11-13-edp-gd1d1b-export-colorspaces-design.md (đã duyệt 2026-11-13). Plan: docs/superpowers/plans/2026-11-13-edp-gd1d1b-export-colorspaces.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, GPU NVIDIA RTX 3050 Laptop (Vulkan và D3D12). Rust 1.99.1 `x86_64-pc-windows-gnu`. Các lệnh chạy ngày 2026-11-13 với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`, từ `E:\Project\EDP`. Cho test workspace: `EDP_RAW_SAMPLES=E:\Project\EDP\spikes\samples`, `EDP_HIGHLIGHT_F32=E:\Project\EDP\target\review\c2\rebuild9.f32`, `EDP_EXPOSURE_F32=E:\Project\EDP\target\review\e1`.

Phiên bản thư viện (ghim): `moxcms` 0.9.2 (ICC cho cả năm đích); các thư viện mã hóa (`png` 0.18.1, `tiff` 0.11.3, `jpeg-encoder` 0.7.1, `webp` 0.3.1) không đổi so với GĐ1d1.

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Test workspace (ba biến môi trường) và build wasm32 đạt; `cargo tree` của `edp-wasm` không có `edp-export`, `webp`, `tiff`, `moxcms`, `jpeg-encoder` | PASS | `cargo test --workspace -j 2 -- --test-threads=1` (log `scratchpad\sdd\gd1d1b\task-5-test_workspace.log`, dòng `EXIT=0`): mọi binary `test result: ok`, tổng **235** test (xem Kết quả đo). `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished`, EXIT=0 (log `task-5-wasm.log`). `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 110 dòng, 0 dòng khớp `edp-export\|webp\|tiff\|moxcms\|jpeg-encoder`. `edp_wasm.wasm` = **1783628** byte (tăng 8138 byte so với 1775490 của GĐ1d1; engine đổi mã nên được phép khác). |
| 2 | Hồi quy sRGB: mọi test và golden hiện có đạt, 0 failed | PASS | Task 2 Bước 7 (`task-2-report.md`): lib 118, b1_parity 4, b2_parity 5, b3_parity 4, b3b_parity 4, dest_parity 3, gamut_parity 1, golden 3, gpu_parity 3, highlight_parity 1, đều `ok`, 0 failed. Lần chạy workspace của Task 5 cho cùng số (xem bảng dưới). Đích sRGB giống từng byte với trước (test `srgb_output_option_is_bit_identical_to_the_default_render_on_gpu` và 3 test golden đạt). |
| 3 | Test hằng số (`reference/color.rs`, `OutputSpace`) đạt | PASS | Test trong `edp_core` (19, `ok`) và `edp_engine` lib (118, `ok`) của lần chạy workspace Task 5 (`task-5-test_workspace.log`). Lưu ý: báo cáo Task 1 Bước 7 không có trong tài liệu được giao cho Task 5, nên số kỳ vọng cụ thể của Task 1 chưa đối chiếu được (xem Lo ngại trong báo cáo Task 5). |
| 4 | GPU so CPU cho từng đích trên 3 backend native | PASS | Task 2 Bước 6 (`task-2-report.md`, `cargo test -p edp-engine --test dest_parity`): 3 test `ok`; 63 ca cho mỗi đích, mỗi backend (nvidia_vulkan, nvidia_dx12, warp). ΔE2000 tối đa và lệch 8-bit tối đa xem bảng "Kết quả đo" dưới đây. |
| 5 | `verify_colorspaces.py` đạt | PASS | Task 4 Bước 5 (`task-4-report.md`, `spikes\.venv\Scripts\python.exe -X utf8 tools\export\verify_colorspaces.py target\review\d1b\spaces`): `kết quả: 0 kiểm tra hỏng`, `PYEXIT=0`. Bảng tóm tắt và dòng `INFO` xem "Kết quả đo". |
| 6 | Test `edp-export` đạt | PASS | Task 3 Bước 4 (`task-3-report.md`, `cargo test -p edp-export -j 2 -- --test-threads=1`): `test result: ok. 38 passed; 0 failed`. Lần chạy workspace Task 5 cho cùng số 38. |
| 7 | Phép thử Affinity 3.3.3 (bảng màu S-3 ở đích khác sRGB) | PASS, có điều kiện khai báo (3 điểm) | Chủ dự án mở 5 TIFF 16-bit ở `target\review\d1b\chart` trong Affinity 3.3.3 rồi xuất lại (`spikes\out\d1b\affinity_export`); đo bằng `spikes\.venv\Scripts\python.exe -X utf8 tools\export\affinity_compare_spaces.py target\review\d1b\chart target\review\d1\chart_src\chart spikes\out\d1b\affinity_export`. Chi tiết và số đo ở mục "Phép thử Affinity 3.3.3". Chủ dự án chốt 2026-11-13. |
| 8 | Tài liệu (`color-pipeline.md`, `export-spec.md`, `architecture.md`) | PASS | Task 6 Bước 2 đến 4 (`docs/specs/color-pipeline.md`, `docs/specs/export-spec.md`, `docs/architecture/architecture.md`), cập nhật 2026-11-13. |

Dòng tổng: tiêu chí 1 đến 8 PASS; tiêu chí 7 có điều kiện khai báo (xem mục "Phép thử Affinity 3.3.3").

## Kết quả đo

### Bước 1 (Task 5): test workspace

Lệnh: `cargo test --workspace -j 2 -- --test-threads=1` (ba biến môi trường đặt như trên). Log: `scratchpad\sdd\gd1d1b\task-5-test_workspace.log`, dòng cuối `EXIT=0`. Không có `FAILED` hay `panicked`.

| Binary | Số test | Kết quả |
|---|---|---|
| edp_analyze (lib) | 12 | ok |
| real_samples | 1 | ok |
| edp_core (lib) | 19 | ok |
| edp_engine (lib) | 118 | ok |
| b1_parity | 4 | ok |
| b2_parity | 5 | ok |
| b3_parity | 4 | ok |
| b3b_parity | 4 | ok |
| dest_parity | 3 | ok |
| gamut_parity | 1 | ok |
| golden | 3 | ok |
| gpu_parity | 3 | ok |
| highlight_parity | 1 | ok |
| edp_export (lib) | 38 | ok |
| edp_raw (lib) | 4 | ok |
| edp_raw_cli | 0 | ok |
| decode | 3 | ok |
| errors | 3 | ok |
| highlight | 3 | ok (239,9 s) |
| isolated | 6 | ok |
| edp_wasm (lib và tích hợp) | 0 | ok |

Tổng: **235** test (215 của GĐ1d1 sau sửa ICC cộng 2 của `edp-core`, 10 của `edp-engine` lib, 3 của `dest_parity`, 5 của `edp-export`), khớp kỳ vọng. Lần chạy này build luôn các examples (`export_demo`, `export_spaces`) mà không lỗi, nên lỗi E0063 ghi ở báo cáo Task 2 đã được giải quyết từ Task 4.

### Bước 2 (Task 5): wasm32

- `cargo build -p edp-wasm --target wasm32-unknown-unknown --release -j 2`: `Finished`, EXIT=0.
- `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 110 dòng, 0 dòng khớp `edp-export|webp|tiff|moxcms|jpeg-encoder`.
- `edp_wasm.wasm` = **1783628** byte (GĐ1d1: 1775490; chênh do engine đổi mã, được phép).

### Task 2 Bước 6: GPU so CPU theo đích (`dest_parity`, 63 ca mỗi đích và backend)

| Đích | ΔE2000 tối đa (3 backend) | Lệch 8-bit tối đa | Ca có ΔE2000 tối đa |
|---|---|---|---|
| display-p3 | 0,128820 | 1 | vib_m100 / gradient |
| adobe-rgb | 0,126873 | 1 | hsl_orange_sat_m100 / noise_unit |
| prophoto | 0,152605 | 1 | sat_m100 / noise_unit |
| rec2020 | 0,145520 (vulkan, warp); 0,136962 (dx12) | 1 | — (dx12: exp_plus5 / gradient) |

ΔE2000 tối đa chung cho 4 đích: **0,152605**; lệch 8-bit tối đa: **1**. Nguồn: `task-2-report.md`, mục "Lệnh đã chạy và kết quả", mục 2. Số này do Task 2 đo; lần chạy workspace Task 5 cho `dest_parity` 3 `ok` nhưng không in lại số ΔE.

### Bước 4 (Task 4): `verify_colorspaces.py` (`target\review\d1b\spaces`, nguồn 64×64, 64 ô)

Lấy từ `task-4-report.md`, Bước 5. Kết quả: **0 kiểm tra hỏng**.

| Đích | Ô hẳn trong gam (ΔE2000 tối đa, trung bình) | Ô ngoài gam được đưa vào gam (giữ hue) | Ô trên biên gam (INFO, ΔE2000 tối đa) |
|---|---|---|---|
| sRGB | 20 (0,0560; 0,0269) | 41 | 3 (**5,0446**; trung bình 1,6952) |
| Display P3 | 21 (0,0797; 0,0277) | 39 (+2 ô ngoài sRGB nhưng trong gam P3 được giữ) | 4 (0,0200; trung bình 0,0114) |
| AdobeRGB | 20 (0,0722; 0,0224) | 40 (+1 ô được giữ) | 4 (0,0185; trung bình 0,0136) |
| ProPhoto | 56 (0,0700; 0,0283) | 4 (+37 ô được giữ) | 4 (0,0234; trung bình 0,0195) |
| Rec.2020 | 25 (0,0878; 0,0241) | 4 (+37 ô được giữ) | 35 (0,0332; trung bình 0,0131) |

Bộ đọc ICC numpy khớp lcms2 (Pillow `ImageCms`) với lệch tối đa **1 mức 8-bit** cho cả năm profile. TIFF 16-bit và PNG-16 cùng đích giống từng bit, và nhúng cùng một profile (sRGB 616 byte; P3 600 byte; AdobeRGB 536 byte; ProPhoto 532 byte; Rec.2020 572 byte).

Dòng `INFO` của sRGB: 3 ô trên biên gam sRGB có ΔE2000 tối đa 5,0446 (xem điểm 2 của bảng khai báo).

### Task 4 Bước 5 và Bước 8: ví dụ và kích thước tệp

Bộ tổng hợp (`export_spaces`, `target\review\d1b\spaces`), 13 tệp (Task 4 Bước 5):

| Tệp | Byte |
|---|---|
| srgb_tiff16.tif | 25470 |
| srgb_png16.png | 1149 |
| srgb_png8.png | 3856 |
| display-p3_tiff16.tif | 25454 |
| display-p3_png16.png | 1138 |
| display-p3_png8.png | 3829 |
| adobe-rgb_tiff16.tif | 25390 |
| adobe-rgb_png16.png | 1144 |
| adobe-rgb_png8.png | 3884 |
| prophoto_tiff16.tif | 25386 |
| prophoto_png16.png | 1126 |
| rec2020_tiff16.tif | 25426 |
| rec2020_png16.png | 1057 |

Bảng màu S-3 (`export_spaces ... --source-srgb target\review\d1\chart_src\chart`, `target\review\d1b\chart`), 13 tệp (Task 4 Bước 6): TIFF 16-bit khoảng 1,44 MB mỗi đích; PNG-16 khoảng 2,9 KB; PNG-8 khoảng 169 đến 176 KB (chi tiết ở `task-4-report.md`).

`export_demo --space` (Task 4 Bước 8, ảnh NEF, cạnh dài 512):
- `--space p3`: đủ 5 tệp (`out.tif` 1048585 byte, `out8.png` 326592, `out16.png` 789523, `out.jpg` 67171, `out.webp` 33006). `icc_desc.py`: 4 tệp (`out.jpg`, `out8.png`, `out16.png`, `out.webp`) nhúng `600 byte, Display P3`.
- `--space prophoto`: 2 tệp (`out.tif` 1048517 byte, `out16.png` 784389 byte); 3 tệp 8-bit bị bỏ qua đúng quy định. `icc_desc.py`: 2 tệp nhúng `532 byte, ProPhoto RGB`.

Ảnh RAW chỉ xuất để kiểm định dạng và profile; chưa xem bằng mắt (khai báo 7).

## Phép thử Affinity 3.3.3 (tiêu chí 7)

Ngày: 2026-11-13. Chủ dự án mở 5 TIFF 16-bit của bảng màu S-3 (`target\review\d1b\chart\*_tiff16.tif`) trong Affinity 3.3.3 và xuất lại thành "TIFF 16-bit RGB" vào `spikes\out\d1b\affinity_export\*.tiff` (nén Deflate, 16-bit, 600×400). Affinity không hỏi gì về hồ sơ màu khi mở.

Lệnh đo: `spikes\.venv\Scripts\python.exe -X utf8 tools\export\affinity_compare_spaces.py target\review\d1b\chart target\review\d1\chart_src\chart spikes\out\d1b\affinity_export` (hướng dẫn: [GD1d1b-huong-dan-thu-affinity.md](GD1d1b-huong-dan-thu-affinity.md)).

| Đích | Affinity so với bảng màu gốc, giá trị thô (ΔE2000 tối đa) | Đọc theo profile nhúng của Affinity rồi đổi sang sRGB: ΔE2000 tối đa / trung bình | Profile nhúng trong tệp Affinity xuất |
|---|---|---|---|
| sRGB | 0,0323 | 0,0401 / 0,0187 | sRGB IEC61966-2.1 (596 byte) |
| Display P3 | 4,2101 | 0,0424 / 0,0225 | Display P3 (492 byte) |
| AdobeRGB | 6,9593 | 0,0441 / 0,0211 | Adobe RGB 1998 (536 byte) |
| ProPhoto | 13,5619 | 0,0877 / 0,0310 | ProPhoto RGB (532 byte) |
| Rec.2020 | 9,0658 | 0,0686 / 0,0200 | Rec.2020 (572 byte) |

- Cột "giá trị thô" bằng đúng số khi bỏ qua ICC, nên chỉ cho thấy Affinity **không đổi giá trị pixel** (Affinity giữ nguyên giá trị và gắn lại profile, không đổi sang sRGB khi xuất), không phải lỗi màu.
- Pixel từ 1 trở lên: 0 ở cả năm đích.
- Affinity ghi đúng tên profile cho từng tệp và đổi kích thước profile (tệp thử: sRGB 616, Display P3 600, ProPhoto 532 byte): nhận ra profile và gắn profile của riêng nó.
- Đường cong ProPhoto và Rec.2020 của profile Affinity khớp lựa chọn theo `moxcms` trong ΔE2000 0,09.

**Hệ quả:** Affinity 3.3.3 hiểu và bảo toàn profile ICC của cả năm đích (kể cả ICC v4.3 do `moxcms` tạo; sRGB v4 được nhận thành sRGB IEC61966-2.1). Dữ kiện này bác bỏ phương án "Affinity bỏ qua ICC" cho các đích đã thử, nên không cần ép sRGB vì lý do đó. Đích xuất mặc định cho Affinity vẫn quyết ở (d6).

**Điều kiện khai báo của PASS (quyết định chủ dự án 2026-11-13):**
1. Affinity không hỏi và không chuyển đổi khi xuất, nên phép thử chỉ chứng minh Affinity nhận ra và giữ đúng profile; **chưa thử việc chuyển sang sRGB bằng chính Affinity**.
2. Chỉ thử trên bảng màu trong gam sRGB; **chưa thử màu ngoài gam sRGB**.
3. Tệp xuất của Affinity là TIFF nén Deflate: đọc được bằng OpenCV và tifffile. Việc Affinity **mở** TIFF nén LZW/Deflate đã thử ở (d1).

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Đường cong truyền của ProPhoto (gamma thuần 1,8) và Rec.2020 (hàm Rec.709 α = 1,09929682680944, β = 0,018053968510807) theo **profile ICC của `moxcms`**; W3C CSS Color 4 dùng ProPhoto có đoạn tuyến tính ở đáy (16/512) và Rec.2020 gamma 2,4 | file xuất mang đúng profile nhúng; phần mềm đọc ICC sẽ giải mã theo profile | không (nhất quán giữa engine và profile); ma trận primaries và điểm trắng đã đối chiếu độc lập với W3C |
| 2 | Ô màu nằm đúng trên biên gam sRGB (ví dụ xanh dương thuần (0, 0, 0,5)) nhạy: ảnh vào qua f16 đẩy ra ngoài gam một chút rồi gamut mapping (Ottosson, từ (b2) và (b3b)) gần cusp xanh dương dịch màu (ΔE2000 5,0446 ở 3 ô đích sRGB); **đã có từ trước (d1b), không phải hồi quy**; ở các đích rộng ô tương ứng nằm sâu trong gam nên sai lệch dưới 0,04 | spec mục 6 | `verify_colorspaces.py` chia ô "hẳn trong gam" (bắt buộc ΔE2000 < 1) và ô "trên biên" (INFO) |
| 3 | Recipe có LUT chạy trong miền sRGB mã hóa nên chỉ giữ gam sRGB ở mọi đích | spec mục 3.3 | mất màu ngoài gam sRGB khi có LUT |
| 4 | Sàn độ chính xác f16 của ảnh ra (GĐ1a) vẫn áp dụng cho mọi đích | spec mục 6 | không hơn mức đó |
| 5 | Chrome và Edge không chạy lại cho 4 đích mới (chỉ 3 backend native); đích sRGB giống từng byte nên kết quả (b3b) giữ nguyên | spec mục 3.7 điểm 3 | khai báo chưa chạy |
| 6 | Đích mặc định khi xuất cho Affinity (sRGB hay rộng hơn) **chưa quyết**, hoãn đến (d6) và kết quả phép thử Affinity | spec mục 5 | không |
| 7 | `export_demo --space` chỉ chạy thử trên một ảnh (NEF) ở P3 và ProPhoto, chưa kiểm bằng mắt | spec mục 3.6 | nhỏ |
| 8 | Bộ đọc ICC numpy chỉ hỗ trợ profile kiểu ma trận và TRC (`curv`, `para`) | spec mục 6 | đúng với 5 profile của `moxcms` |
| 9 | Ảnh thử gồm ảnh tổng hợp (lưới 64 ô) và bảng màu S-3; ảnh RAW thật chỉ cho `export_demo`, chỉ chủ dự án xem | spec mục 6 | không |
| 10 | Tiêu chí 7 (Affinity): Affinity không hỏi và không chuyển đổi khi xuất, nên phép thử chỉ chứng minh Affinity nhận ra và giữ đúng profile; **chưa thử chuyển sang sRGB bằng Affinity** | mục "Phép thử Affinity 3.3.3" | chưa biết Affinity chuyển đổi đúng đến đâu |
| 11 | Tiêu chí 7 (Affinity): chỉ thử trên bảng màu trong gam sRGB; **chưa thử màu ngoài gam sRGB** | mục "Phép thử Affinity 3.3.3" | chưa biết hành vi với màu ngoài gam sRGB |
| 12 | Tiêu chí 7 (Affinity): tệp xuất của Affinity là TIFF nén Deflate, đọc được bằng OpenCV và tifffile; việc Affinity mở TIFF nén LZW/Deflate đã thử ở (d1) | mục "Phép thử Affinity 3.3.3" | không |

## Phát hiện

1. Bộ đọc ICC numpy khớp lcms2 (Pillow `ImageCms`) trong 1 mức 8-bit cho cả 5 profile (`verify_colorspaces.py`, Task 4 Bước 5).
2. Ô trên biên gam sRGB nhạy (điểm 2 của bảng khai báo): ΔE2000 tối đa 5,0446 ở 3 ô đích sRGB; các đích rộng không vượt 0,04 ở ô tương ứng.
3. Mọi TIFF 16-bit và PNG-16 cùng đích giống từng bit và nhúng cùng một ICC (`verify_colorspaces.py`: mọi dòng `giống từng bit` là PASS).
4. Lần chạy workspace Task 5 không có test nào hỏng, và `cargo test --workspace` build được các examples mà không lỗi.

## Việc chờ chủ dự án

- Đã xong: phép thử Affinity 3.3.3 (tiêu chí 7, có điều kiện khai báo; xem mục "Phép thử Affinity 3.3.3").
- Quyết định đích mặc định khi xuất cho Affinity (hoãn đến (d6)).
- Việc chưa làm (ngoài GĐ1d1b): thử chuyển sang sRGB bằng chính Affinity; thử màu ngoài gam sRGB trong Affinity.
