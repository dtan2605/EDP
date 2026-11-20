# GĐ1d2 — Kết quả: xuất `.cube` kèm ảnh nền

Ngày: 2026-11-15. Spec: docs/superpowers/specs/2026-11-15-edp-gd1d2-cube-export-design.md (đã duyệt 2026-11-15; mục 9 là các điều chỉnh sau kiểm chứng R1 đến R4). Plan: docs/superpowers/plans/2026-11-15-edp-gd1d2-cube-export.md.

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, GPU NVIDIA RTX 3050 Laptop (Vulkan). Rust 1.99.1 `x86_64-pc-windows-gnu`. Lệnh chạy ngày 2026-11-15 với `CARGO_INCREMENTAL=0`, `-j 2`, `-- --test-threads=1`, từ `E:\Project\EDP`. Mã được controller viết và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d2`, rồi subagent chép vào dự án (15 tệp giống từng byte, controller kiểm lại bằng SHA-256). Ảnh dùng là ảnh của chủ dự án (5 RAW cũ và 1 JPG nền trắng ở bộ đo; 5 RAW cũ và `x01` đến `x05` ở lần chạy `edp-auto`); chỉ đọc số, không ghi tên tệp RAW.

## Tiêu chí ra (spec mục 4, đã sửa ở mục 9)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | LUT của Recipe rỗng gần identity (ngoài vùng cạnh xanh dương, ΔE2000 tối đa < 0,25), size 17 và 33 | PASS (điều kiện: điểm lệch 2) | `cargo test -p edp-engine --test bake`: 5 passed (`empty_recipe_bakes_to_near_identity`) |
| 2 | Khứ hồi `.cube` ≤ 1e-9; `base_only` và `look_only` đúng nhóm trường | PASS | `bake` (`bake_changes_with_look_and_cube_text_roundtrips`, tất định bake hai lần giống từng bit); `cargo test -p edp-core`: 35 passed (33 cũ cộng 2 test mới) |
| 3 | Điểm không bị kẹp: ΔE2000 trung bình < 0,25 và p99 < 1; 6 ảnh × 5 chủ đề, LUT 33³ | PASS (điều kiện: điểm lệch 1) | `cube_check` 30 ca: trung bình lớn nhất **0,1642** (nhỏ nhất 0,0309), p95 lớn nhất 0,4218, p99 lớn nhất **0,6546**; tối đa lớn nhất 6,829 (23/30 ca có tối đa > 1, chỉ báo); tỷ lệ điểm ΔE > 1 lớn nhất 0,563% (chỉ báo) |
| 4 | Điểm bị kẹp: chỉ báo | ghi nhận | 28/30 ca có điểm bị kẹp; `clipped_fraction` từ 0 đến 0,9843; ΔE2000 trung bình ở điểm bị kẹp từ 0,262 đến 8,853; tối đa lớn nhất 15,35 |
| 5 | Kiểm độc lập Python (cùng tiêu chí 3); Python và Rust khớp tối đa < 0,05 | PASS | `tools/export/verify_cube.py`: `0 kiểm tra hỏng`; ΔE2000 tối đa giữa Python (tetrahedral) và Rust **0,00654** |
| 6 | `edp-auto --cube` trên 10 ảnh RAW: 10/10 ok, tất định, báo cáo đúng, lỗi tham số mã 64 | PASS | hai lần chạy, `summary.csv` 10/10 `ok` cả hai; `check_outputs.py`: 0 kiểm tra hỏng; 40 tệp (`.cube`, `.base.tif`, `.jpg`, `.recipe.json`) giống từng byte giữa hai lần; `--cube-size 17` không kèm `--cube` và `--cube --cube-size 1` đều thoát mã 64; test `session` 4 passed |
| 7 | Phép thử Affinity 3.3.3 (chủ dự án) | PASS, có điều kiện khai báo (điểm lệch 7) | chủ dự án nạp `.cube` vào lớp LUT cho 2 ca (`cr2`, `r6` của `neutral-muse`), merge lớp LUT vào ảnh và xuất TIFF 16-bit; Affinity không hỏi hồ sơ màu. `verify_cube.py --affinity`: Affinity so với Python **tetrahedral**, điểm không bị kẹp: `cr2` trung bình 0,0644, p99 0,1945 (tối đa 0,4431); `r6` trung bình 0,0681, p99 0,2849 (tối đa 0,6377). Affinity so với Python **tam tuyến**: trung bình 0,0012, tối đa 0,0045: Affinity nội suy tam tuyến. Affinity so với `ref.tif` (chỉ báo, điểm không bị kẹp): `cr2` trung bình 0,1039, `r6` 0,1286; điểm bị kẹp `r6` (22,7% ảnh): trung bình 3,60, p99 10,3 (giới hạn đã khai báo, điểm lệch 3) |
| 8 | `cargo test --workspace` đạt; ghi kích thước wasm | PASS | **356** test, 49 binary `ok`, 0 FAILED, 0 cảnh báo của crate dự án; `edp_wasm.wasm` **1827930** byte (GĐ2g: 1827984); `cargo tree -p edp-wasm --target wasm32-unknown-unknown`: 0 dòng `edp-mask` |
| 9 | Tài liệu | PASS | `GD1d2-results.md`, `GD1d2.json`, `GD1d2-huong-dan-thu-affinity.md`, `docs/specs/export-spec.md` mục 6.3 (đoạn cập nhật 2026-11-15) |

Dòng tổng: tiêu chí 1 đến 9 PASS; có điều kiện khai báo ở 1, 3 và 7. **GĐ1d2 đóng ngày 2026-11-15.**

## Kết quả đo

- Test mới: `edp-core` 2, `edp-engine` bake 5, `edp-auto`: `cli` +1, `cube` 3, `planned` +1, `session` +1. Tổng workspace 356 = 343 (GĐ2g) + 13, đúng kỳ vọng của plan.
- Test `session` (cần RAW và `edp-raw-cli`): 4 passed, 119,13 giây (lần đo của controller trong thư mục thử: 138,71 giây). Build release 40,5 giây (đã có bộ nhớ đệm).
- `cube_check` dùng LUT 33³, ảnh thu nhỏ cạnh dài 1280, định nghĩa "bị kẹp": kênh lớn nhất của ảnh nền ≥ 0,999 (đề xuất của trợ lý).
- LUT 65³ (9 ca thử của controller trong thư mục thử, ngoài 30 ca chính): trung bình khoảng 0,04 đến 0,07, p99 0,14 đến 0,27, tối đa 1,55 đến 3,80.

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Tiêu chí "ΔE2000 **tối đa** < 1" của `color-pipeline.md` mục 8 không đạt (23/30 ca, tối đa đến 6,829); chủ dự án đổi sang trung bình < 0,25 và p99 < 1 (30/30 ca đạt). Ngưỡng 0,25 là đề xuất của trợ lý | spec mục 9 R2 | tối đa và tỷ lệ ΔE > 1 (≤ 0,563%) chỉ báo |
| 2 | LUT của Recipe rỗng không gần identity ở cạnh xanh dương (ΔE2000 đến khoảng 5): hành vi gamut mapping của engine, không do bake | spec mục 9 R1 | tiêu chí 1 loại vùng đó; không sửa engine |
| 3 | Ảnh nền bị kẹp ở 1,0 và gam sRGB: phần look áp lên vùng bị kẹp không tái tạo pipeline đầy đủ (ΔE2000 trung bình ở điểm bị kẹp 0,26 đến 8,85; tỷ lệ điểm bị kẹp 0 đến 98,4%) | spec mục 5 rủi ro 1 | `clipped_fraction` trong báo cáo cho người dùng biết; không có ngưỡng |
| 4 | `.cube` không có clarity, sharpen, khử nhiễu và lớp vùng (da, nền) | spec mục 3.1 | báo trong `report.json` (`skipped`) |
| 5 | Bộ đo 6 ảnh (5 RAW và 1 JPG `white`) và 5 chủ đề; chưa có RAW nền trắng thật | spec mục 5 rủi ro 7 | không khái quát được |
| 6 | Chỉ LUT 33³ được kiểm chứng (và chờ phép thử Affinity); `--cube-size` cho phép 2 đến 65 nhưng chưa kiểm trong Affinity; LUT 65³ không hạ tối đa (1,55 đến 3,80, 9 ca) | spec mục 3.2, 9 R2 | |
| 7 | Phép thử Affinity (tiêu chí 7): chủ dự án chạy 2 ca (`cr2`, `r6`; chỉ chủ đề `neutral-muse`, LUT 33³); Affinity nạp `.cube`, không hỏi hồ sơ màu; ngưỡng đạt (trung bình < 0,25, p99 < 1) là đề xuất của trợ lý, biên bản chỉ ghi nhận "nạp được, merge lớp LUT" và không ghi nhận xét thẩm mỹ | spec mục 4 | không khái quát sang chủ đề khác, ảnh khác, size LUT khác |
| 8 | Chrome và Edge không chạy lại: `bake.rs` không đổi shader, chỉ thêm hàm gọi `Renderer`; wasm đổi 54 byte vì `edp-engine` đổi mã | | |
| 9 | Tất định kiểm trên 10 ảnh RAW (hai lần chạy giống từng byte cho `.cube` và `base.tif`) | | |

## Phát hiện

- **Nút lệch ở cạnh xanh dương.** Với Recipe rỗng, các nút sát cạnh xanh dương thuần (mặt r = 0, g nhỏ, b cao) lệch đến ΔE2000 khoảng 5. Đây là gamut mapping gần cusp xanh dương của engine (đã ghi ở GĐ1d1b, GĐ2b3b), không do bake; test loại vùng này (vùng đo được, không chứng minh vùng hẹp hơn là đủ).
- **Tối đa không đạt nhưng trung bình và p99 đạt.** Các điểm lệch lớn là màu ngoài gam đã bị đẩy vào biên gam sRGB ở ảnh nền (một kênh sát 0), nên LUT 3D không phân biệt được chúng với màu trong gam; chỉ ảnh hưởng ≤ 0,563% điểm ảnh.
- **LUT 65³ không hạ tối đa** (1,55 đến 3,80 ở 9 ca), tức nguyên nhân không phải độ phân giải lưới.
- **Ảnh sáng thì look áp lên ảnh nền kém hơn.** `clipped_fraction` từ 0 đến 0,9843 (ảnh `white` có tỷ lệ cao nhất; ở `neutral-muse`: `cr2` 0%, `cr3` 1,4%, `nef` 5,6%, `arw` 11,5%, `r6` 20,8%, `white` 91,1%). Người dùng được báo qua `clipped_fraction` trong `report.json`.
- **Lỗi đếm ở script tạm** `run10.py` (không nằm trong dự án) in "1 lỗi" dù `summary.csv` có 10/10 `ok` ở cả hai lần; lần chạy đầu hỏng vì lệnh nền thiếu PATH của MSYS2 (đã chạy lại đúng). Không ảnh hưởng mã dự án.

- **Affinity nội suy tam tuyến, không phải tetrahedral.** So với Python tam tuyến Affinity lệch tối đa 0,0045; so với tetrahedral lệch tối đa 0,6377. Nội suy tetrahedral của engine (`sample_tetra`) vì vậy chỉ là cách đo, không phải cách Affinity hiển thị; chênh giữa hai cách nằm trong ngưỡng đạt.
- **Ảnh bị kẹp ở Affinity** đúng như giới hạn 3: `r6` (22,7% điểm bị kẹp) ở điểm bị kẹp lệch trung bình 3,60 so với pipeline đầy đủ.
- Tên tệp Affinity xuất ra là `<ca>.base.affinity.tiff` (khác hướng dẫn); không ảnh hưởng phép đo.

## Việc còn mở sau GĐ1d2

- Linear DNG (d3) và DNG gốc kèm XMP (d4): cần spike riêng; nền máy chủ (d5); giao diện (d6).
- Sửa gamut mapping gần cusp xanh dương nếu muốn LUT sát identity (điểm lệch 2).
- Ảnh nền ở gam rộng (không kẹp ở sRGB) nếu muốn giảm vùng bị kẹp (điểm lệch 3).
- RAW nền trắng thật; thử thêm chủ đề, ảnh và size LUT khác trong Affinity; Photoshop (Color Lookup) chưa thử.
