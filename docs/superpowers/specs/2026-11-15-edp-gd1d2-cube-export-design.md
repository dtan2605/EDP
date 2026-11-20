# GĐ1d2 — Xuất `.cube` kèm ảnh nền (d2 của sub-project xuất file): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-15 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-15: "duyệt"); mục 9 là các điều chỉnh sau kiểm chứng trên mã thử (tiêu chí 3 đổi sang phân vị theo lựa chọn của chủ dự án 2026-11-15).** Khi brainstorm (2026-11-15) chủ dự án chọn: cách dùng "áp lên ảnh nền do EDP xuất"; duyệt phương án bake bằng engine GPU, phạm vi và bộ tiêu chí (gồm công cụ đo, định nghĩa "bị kẹp", kiểm độc lập bằng Python, phép thử Affinity) |
| Thuộc | GĐ1, sub-project (d2) của (d) (xuất file), roadmap ở spec GĐ1d1 mục 8.2; (d1), (d1b) đã đóng; GĐ2a đến GĐ2g đã đóng |
| Dựa trên | FR-029 (phần `.cube`), FR-027, FR-030, UC-009, BR-006 (`docs/srs/srs.md`); `docs/specs/export-spec.md` mục 6.3 và 7; `docs/specs/color-pipeline.md` mục 5, 6, 8; `docs/specs/recipe-theme.md` mục 6; `docs/spikes/S-3-results.md` (Affinity 3.3.3 áp `.cube` 33³ đúng: LUT identity ΔE2000 0,001, LUT warm 0,0014); DEC-008, DEC-030, NFR-016 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và phạm vi

Với mỗi ảnh, `edp-auto` xuất thêm một cặp tệp để chỉnh tiếp trong Affinity: **ảnh nền** (TIFF 16-bit sRGB, chỉ áp cân bằng trắng và phơi sáng) và **LUT 3D `.cube` 33³** là phần còn lại của pipeline (tông, màu, HSL, color grading, gamut mapping, LUT có sẵn) bake thành bảng. Trong Affinity: mở ảnh nền, thêm LUT layer với tệp `.cube`, được kết quả gần bản chỉnh đầy đủ (FR-029 phần `.cube`).

**Trong phạm vi:**
- `edp-core`: hai hàm tách Recipe thành phần "nền" và phần "look".
- `edp-engine`: hàm bake LUT bằng `Renderer`; công cụ đo `cube_check` (example).
- `edp-auto`: tùy chọn `--cube` xuất `<stem>.<chủ đề>.cube` và `<stem>.<chủ đề>.base.tif`; mục `cube` trong `report.json`.
- `tools/export/verify_cube.py`: kiểm độc lập (numpy, tifffile, scikit-image).
- Hướng dẫn thử Affinity (`docs/gd1/GD1d2-huong-dan-thu-affinity.md`), chủ dự án chạy.

**Ngoài phạm vi:**
- Linear DNG (d3), DNG gốc kèm XMP và báo cáo xuất đầy đủ theo `export-spec.md` mục 7 (d4); mục `cube` trong `report.json` chỉ là phiên bản gọn.
- Máy chủ, API, giao diện (d5, d6): `.cube` chỉ ra từ dòng lệnh.
- LUT 1D, DOMAIN khác 0 đến 1, nhiều LUT cho một ảnh.
- LUT của lớp vùng (`layers`) và chi tiết (clarity, sharpen, khử nhiễu): không đại diện được bằng LUT (xem mục 3.1).
- Chạy trong trình duyệt (WASM) và các định dạng xuất ảnh khác: không đổi.

Hệ quả: FR-029 mới đạt phần `.cube` (còn DNG gốc kèm XMP ở (d4)); SRS vẫn đúng, không cần Change Request.

## 2. Dữ kiện đã có (controller, 2026-11-15, đọc từ mã)

- `edp_engine::reference::lut::Lut3D { size, data }` (R chạy nhanh nhất, chỉ số `((b·size + g)·size + r)·3`) đã có `identity(size)`, `parse_cube`, `to_cube_text(title)` (10 chữ số thập phân; `TITLE`, `LUT_3D_SIZE`, `DOMAIN_MIN 0.0 0.0 0.0`, `DOMAIN_MAX 1.0 1.0 1.0`, như quy ước đã kiểm chứng ở S-3) và `sample_tetra`. **Không cần viết bộ ghi `.cube` mới.**
- `Renderer::render_with(recipe, lut, image, RenderOpts { scale, output })` trả ảnh sRGB mã hóa f32 trong [0, 1] khi `output = Srgb`; đầu vào là Rec.2020 tuyến tính. `edp_engine::reference::color` có `srgb_decode`, `srgb_to_rec2020`, `delta_e2000_srgb`.
- `Recipe` (`edp-core`) gồm `base {exposure, wb}`, `tone`, `color`, `detail {clarity, sharpen, denoise}`, `lut`, `theme`, `layers`. `WbMode::AsShot` là phép không đổi; `Auto` hoạt động như `Manual` theo giá trị đã lưu (GĐ2c).
- `edp-auto` hiện gọi `render_tiled_with_masks(..., None, ...)` nên `recipe.lut` chưa được dùng ở đường tự động (các chủ đề chưa có LUT). Tên tệp đầu ra: `output_path(out, stem, theme, suffix)` = `<out>/<stem>.<chủ đề>.<hậu tố>`.
- `edp-export::export` với `Format::tiff16()` đã xuất TIFF 16-bit nhúng ICC sRGB (GPS chỉ khi hợp lệ, FR-030); S-3 và GĐ1d1 xác nhận Affinity đọc TIFF 16-bit sRGB giống từng pixel (ΔE2000 0,0000).
- Số đo cũ: sàn độ chính xác f16 của engine ΔE2000 tối đa khoảng 0,10 so với tham chiếu CPU (GĐ1a đến GĐ2g).

## 3. Thiết kế

### 3.1 Tách Recipe: phần nền và phần look

Thêm vào `edp-core` (`Recipe`):

- `Recipe::base_only(&self) -> Recipe`: giữ `version` và `base` (exposure, wb); mọi trường khác về mặc định (`tone`, `color`, `detail`, `lut = None`, `theme = None`, `layers` rỗng).
- `Recipe::look_only(&self) -> Recipe`: `base` về mặc định (exposure 0, WB `as_shot`), `detail` về mặc định, `layers` rỗng; giữ `tone`, `color`, `lut`.

**Lý do chọn ranh giới này:** LUT là hàm của một điểm ảnh nên chỉ đại diện được các giai đoạn theo điểm: tông (vùng tông, contrast, đường cong), màu (saturation, vibrance, HSL, grading), LUT có sẵn và gamut mapping. Không đại diện được: clarity, sharpen, khử nhiễu (phụ thuộc lân cận) và `layers` (phụ thuộc vị trí). Cân bằng trắng và phơi sáng nằm ở ảnh nền vì chúng khác nhau theo từng ảnh và đứng đầu pipeline; nhờ đó LUT dùng được cho ảnh nền của chính ảnh đó.

**Tham chiếu để đo** ("pipeline đầy đủ, chỉ phần toàn cục"): `Recipe` gốc với `detail` về mặc định và `layers` rỗng, render nguyên ảnh.

### 3.2 Bake LUT (phương án A, engine GPU)

Trong `edp-engine` (`bake.rs`):

```rust
pub async fn bake_lut(renderer: &mut Renderer, look: &Recipe, lut: Option<&Lut3D>, size: usize) -> Result<Lut3D, String>
```

- `size` trong `2..=65`; mặc định của chương trình 33 (`export-spec.md` mục 6.3, đã kiểm chứng ở S-3); chỉ 33 được kiểm chứng trong Affinity.
- Dựng ảnh lưới `size²` × `size` điểm: điểm `(x, y)` với `x = b·size + r`, `y = g` có giá trị sRGB mã hóa `(r, g, b)/(size − 1)`, giải mã sRGB rồi sang Rec.2020 tuyến tính.
- Render bằng `render_with(look, lut, lưới, RenderOpts { scale: 1.0, output: Srgb })` (một lần, không tile), đọc ra rồi xếp thành `Lut3D` (clamp về [0, 1]).
- Không đưa lưới qua bước nào khác: `look` đã bỏ `detail` nên không có giai đoạn lân cận.

Lý do chọn A thay vì bake bằng tham chiếu CPU f64: dùng đúng đường GPU đang xuất ảnh, không có hai bản logic; chênh GPU và CPU đã đo nhỏ (ΔE2000 tối đa 0,15 ở 4 đích màu của (d1b)).

### 3.3 Ảnh nền

`edp-auto` render `recipe.base_only()` nguyên độ phân giải bằng `render_tiled_with`, `output: Srgb`, rồi `export` thành TIFF 16-bit (nén mặc định của `Format::tiff16()`) với `ExportMeta` như các định dạng khác. Ảnh nền luôn là sRGB, bất kể `--space` đã chọn cho đầu ra chính (LUT chỉ định nghĩa trên sRGB mã hóa, `recipe-theme.md` mục 6; `color-pipeline.md` mục 6).

### 3.4 `edp-auto`

- Tùy chọn mới `--cube` (không đối số) và `--cube-size <N>` (mặc định 33, hợp lệ `2..=65`). `--cube-size` mà không có `--cube` là lỗi tham số (mã thoát 64).
- Khi có `--cube`, mỗi ảnh ghi thêm `<stem>.<chủ đề>.cube` (tiêu đề `TITLE "EDP <chủ đề> v<version>"`) và `<stem>.<chủ đề>.base.tif`. Cả hai nằm trong `planned_outputs` (để bỏ qua khi đã có và tôn trọng `--overwrite`).
- `report.json` có mục `cube`: `size`, `file`, `base_file`, `clipped_fraction` (tỷ lệ điểm ảnh của ảnh nền có kênh lớn nhất ≥ 0,999), và ba danh sách: `in_base` (`base.exposure`, `base.wb`), `baked` (nhóm `tone`, `color`, `lut` thực sự khác mặc định trong Recipe), `skipped` (`detail` nếu khác mặc định, `layers` nếu có, kèm lý do ngắn). `summary.csv` có thêm cột `cube` (`ok` hoặc rỗng).
- Lỗi ở bước `.cube` làm ảnh đó `Failed` với mã `AUTO_CUBE`; không ảnh hưởng ảnh khác trong lô.

### 3.5 Công cụ đo `cube_check` (example của `edp-engine`)

`cargo run --release -p edp-engine --example cube_check -- <thư mục .f32> <thư mục ra> <mã1,mã2,...> [--themes id1,id2,...] [--size 33]`

Với mỗi ảnh và mỗi chủ đề (mặc định 5 chủ đề, `auto_edit` không dùng model da): dựng `Recipe`; `B = render(recipe.base_only())`; `L = bake_lut(recipe.look_only())`; `A = L.sample_tetra(B)` từng điểm; `R = render(tham chiếu ở 3.1)`; `ΔE2000_srgb(A, R)` từng điểm. Chia điểm theo ảnh nền: **bị kẹp** khi kênh lớn nhất của `B` ≥ 0,999; còn lại **không bị kẹp**. In (và ghi JSON): số điểm, ΔE2000 trung bình, p95, p99, tối đa của từng nhóm, tỷ lệ điểm bị kẹp. Ghi `<mã>.<chủ đề>.{cube,base.tif,ref.tif,lutapplied.tif}` (TIFF 16-bit sRGB; `lutapplied.tif` = A, để kiểm độc lập) và `results.json` (mỗi nhóm có thêm `fraction_over_1`: tỷ lệ điểm có ΔE2000 > 1).

**Giới hạn của định nghĩa "bị kẹp":** chỉ bắt vùng sáng chạm trần; điểm bị gamut mapping đẩy lên biên gam sRGB nhưng kênh lớn nhất < 0,999 vẫn tính là "không bị kẹp" và phải đạt tiêu chí. Đây là đề xuất của trợ lý, không có trong tài liệu; nếu số đo cho thấy nhóm khác cũng lệch lớn, ghi lại và hỏi chủ dự án.

### 3.6 Kiểm độc lập `tools/export/verify_cube.py`

Đọc `<mã>.<chủ đề>.cube`, `base.tif`, `ref.tif` do `cube_check` ghi. Áp LUT bằng numpy theo **hai** cách nội suy (tam tuyến và tetrahedral, độc lập với mã Rust), so với `ref.tif` bằng ΔE2000 của scikit-image (`rgb2lab` rồi `deltaE_ciede2000`), chia nhóm bị kẹp theo ảnh nền như 3.5, và so tetrahedral Python với kết quả Rust. Cũng dùng được cho tệp xuất ra từ Affinity (phép thử mục 4, tiêu chí 7).

## 4. Tiêu chí chấp nhận

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | Bake bằng `Recipe` rỗng cho LUT gần identity: ΔE2000 tối đa < 0,25 (đề xuất: gấp đôi sàn f16 0,10; **ngưỡng là đề xuất của trợ lý**) ở mọi nút **ngoài vùng cạnh xanh dương** (mục 9, R1), trên `size` 17 và 33 | test engine |
| 2 | `to_cube_text` rồi `parse_cube` khớp: sai khác tối đa ≤ 1e-9; `base_only` và `look_only` giữ đúng nhóm trường (test đơn vị); LUT hợp lệ với `Lut3D::parse_cube` | test đơn vị |
| 3 | **Điểm không bị kẹp (đổi ở mục 9, R2):** giữa LUT áp lên ảnh nền và tham chiếu toàn cục, ΔE2000 **trung bình < 0,25 và p99 < 1**, trên 6 ảnh (`nef`, `arw`, `cr2`, `cr3`, `r6`, `white`) × 5 chủ đề, LUT 33³; ΔE2000 tối đa và tỷ lệ điểm có ΔE > 1 chỉ báo, không có ngưỡng (ngưỡng "tối đa < 1" của `color-pipeline.md` mục 8 **không đạt**, xem R2) | `cube_check` |
| 4 | **Điểm bị kẹp:** chỉ báo tỷ lệ và ΔE2000 trung bình, p95, tối đa; không đặt ngưỡng | `cube_check` |
| 5 | Kiểm độc lập: theo tetrahedral Python, cùng tiêu chí 3 (trung bình < 0,25 và p99 < 1 ở điểm không bị kẹp); Python tetrahedral và Rust khớp ΔE2000 tối đa < 0,05 (đề xuất, do TIFF 16-bit lượng tử hóa); báo thêm kết quả tam tuyến | `verify_cube.py` |
| 6 | `edp-auto --cube` chạy trên 10 ảnh RAW (5 ảnh `nef`, `arw`, `cr2`, `cr3`, `r6` và 5 ảnh `x01` đến `x05`): 10/10 `ok`; hai lần chạy giống từng byte (`.cube` và `base.tif`); `report.json` có mục `cube` đúng (`baked`, `skipped`, `clipped_fraction`); `--cube-size` sai hoặc không kèm `--cube` báo mã thoát 64 | chạy thật + `tools/auto/check_outputs.py` mở rộng |
| 7 | **Phép thử Affinity 3.3.3 (chủ dự án chạy, theo hướng dẫn):** mở `base.tif`, thêm LUT layer `.cube`, xuất TIFF 16-bit sRGB; ΔE2000 trung bình < 0,25 và p99 < 1 ở điểm không bị kẹp so với **Python áp cùng `.cube` lên cùng `base.tif`** (chứng minh Affinity áp đúng bảng và nội suy tương đương); ΔE2000 so với `ref.tif` chỉ báo | `verify_cube.py` |
| 8 | `cargo test --workspace` đạt (số test cũ 343 cộng test mới); wasm không có tiêu chí (ghi kích thước: `edp-engine` đi vào wasm) | chạy thật |
| 9 | Tài liệu: `GD1d2-results.md`, `GD1d2.json`, `GD1d2-huong-dan-thu-affinity.md`; cập nhật `export-spec.md` mục 6.3, CLAUDE.md, memory | rà tài liệu |

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`. Tiêu chí 7 là `PENDING_OWNER` cho đến khi chủ dự án chạy. **Nếu tiêu chí 3 không đạt:** ghi số đo, không nới ngưỡng tự ý; phương án xử lý quyết cùng chủ dự án (đã xảy ra, xem mục 9 R2).

## 5. Rủi ro và giới hạn

1. **Ảnh nền bị kẹp ở 1,0 và gam sRGB**, trong khi pipeline đầy đủ thấy giá trị vượt 1,0 (vùng cháy phục hồi, ảnh tăng sáng); luật hạ vùng sáng (`tame-bright-areas`, `tame-clipping`, `highlights`, `whites`) kéo vùng đó xuống được trong pipeline đầy đủ nhưng LUT áp lên vùng đã kẹp thì không. Nhóm "bị kẹp" của tiêu chí 4 đo đúng điều này; kết luận là giới hạn đã biết, không phải lỗi.
2. **Hai bản "đầy đủ" khác nhau:** bản chính `edp-auto` có `detail` và `layers`; `.cube` không có. Người dùng áp `.cube` lên ảnh nền sẽ không có clarity, sharpen, khử nhiễu và lớp da, nền. Báo trong `report.json` (`skipped`).
3. **Nội suy của Affinity:** chưa biết Affinity dùng tam tuyến hay tetrahedral; tiêu chí 7 đo trực tiếp. S-3 chỉ thử LUT warm (gần tuyến tính theo từng kênh) nên chưa phân biệt được.
4. **LUT 33³** có thể không đủ mịn cho đường cong tông gắt hoặc grading mạnh; mức đủ mịn được đo ở tiêu chí 3 (kích thước 65³ là phương án nếu cần, chỉ 33³ được kiểm chứng trong Affinity).
5. **Lượng tử hóa:** ảnh nền 16-bit và LUT 10 chữ số thập phân; sai số này nhỏ hơn sàn f16 và được tiêu chí 5 đo.
6. Mọi con số ngưỡng ở mục 4 (0,25 cho trung bình và cho nút identity; p99 < 1 cho tiêu chí 3, 5, 7) là đề xuất của trợ lý; chỉ "< 1" của `color-pipeline.md` mục 8 có nguồn trong tài liệu và đã không đạt ở dạng "tối đa" (mục 9, R2).
7. Chưa có RAW nền trắng thật (`white` là JPG): bộ 6 ảnh vẫn là bộ nhỏ, kết quả không khái quát được cho mọi chủ đề và mọi ảnh.

## 9. Điều chỉnh sau kiểm chứng trên mã thử (controller, 2026-11-15)

Mã thử ở `E:\tools\probe\gd1d2` (mã ném đi; mã chính thức do plan đưa vào dự án). Số đo lấy từ lệnh đã chạy: `cargo test -p edp-engine --test bake`, `cube_check` (6 ảnh × 5 chủ đề, 30 ca, LUT 33³, cạnh dài 1280 px), `edp-auto --cube` trên một ảnh RAW.

- **R1 (tiêu chí 1): LUT của Recipe rỗng KHÔNG gần identity ở cạnh xanh dương.** Với `size` 17 có 14 trong 4913 nút lệch trên ΔE2000 0,25, với `size` 33 có khoảng 50 nút; tất cả nằm ở mặt `r = 0` gần cạnh xanh dương thuần (g tối đa 4/32, b từ khoảng 5/16), lệch đến ΔE2000 khoảng 5 (ví dụ nút (0, 0, 1) ra (0; 0,19; 0,90)). Nguyên nhân: gamut mapping gần cusp xanh dương của engine, đã ghi ở GĐ1d1b và GĐ1b3b là nhạy ở ô sát biên gam sRGB; không do bake (`render` Recipe rỗng cho cùng kết quả). Tiêu chí 1 đổi thành: mọi nút ngoài vùng đó dưới 0,25 (test `empty_recipe_bakes_to_near_identity`); vùng đó chỉ ghi nhận. Không sửa engine trong sub-project này.
- **R2 (tiêu chí 3): "tối đa < 1" không đạt; chủ dự án chọn phân vị (2026-11-15).** Điểm không bị kẹp, 30 ca: ΔE2000 trung bình 0,0309 đến 0,1642 (lớn nhất 0,1642), p95 tối đa 0,4218, p99 tối đa 0,6546; nhưng **tối đa vượt 1 ở 23 trong 30 ca** (đến 6,829). Tỷ lệ điểm có ΔE > 1 tối đa 0,563% (một ca, `nef` với `dreamy-muse`: 5750 điểm), thường dưới 0,005%. Chẩn đoán (mã ném đi): ở 5 ca xem kỹ, 100% điểm có ΔE > 1 có một kênh ảnh nền ≤ 0,02, tức màu vốn ngoài gam sRGB bị gamut mapping đẩy lên biên ở ảnh nền; coi cả biên dưới (kênh nhỏ nhất ≤ 0,02) là "bị kẹp" vẫn còn 8 ca có tối đa > 1. LUT 65³ (9 ca: `nef`, `arw`, `r6` × `elegant`, `warm-film`, `neutral-muse`) hạ trung bình xuống khoảng 0,04 đến 0,07 và p99 còn 0,14 đến 0,27 nhưng tối đa vẫn 1,55 đến 3,80, nên lỗi không phải do nội suy mà do ảnh nền đã đẩy màu ngoài gam lên biên trước khi áp phần look. Tiêu chí 3, 5, 7 đổi thành trung bình < 0,25 và p99 < 1 (30 ca đều đạt ở tiêu chí 3); tối đa và tỷ lệ ΔE > 1 chỉ báo. Ngưỡng 0,25 là đề xuất của trợ lý (số đo lớn nhất 0,1642).
- **R3 (cài đặt, không đổi hành vi):** `Cli.cube` và `Job.cube` là `Option<usize>` (kích thước LUT; `None` là không xuất); thêm `crates/edp-auto/src/cube.rs` (nhóm tham số bake, bỏ qua, đếm điểm bị kẹp, `CubeInfo`); `ReportInput.cube`, `SummaryRow.cube` và cột `cube` trong `summary.csv`; mã lỗi `AUTO_CUBE`; ảnh nền render bằng `render_tiled_with` (không lớp, không mặt nạ). `lutapplied.tif` được thêm để Python so trực tiếp với kết quả của Rust.
- **R4 (môi trường):** build release của `edp-engine` (có `edp-mask` và `tract` ở dev-dependency) trong thư mục thử bị hết bộ nhớ ở `tract-nnef`; build release chạy bằng thư mục `target` của dự án (cache `tract` có sẵn). Hệ quả: `target\release\edp-auto.exe` hiện được build từ mã thử, giống mã chính thức sau khi plan thực thi.
