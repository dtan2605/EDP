# GĐ1d1b — Xuất file: các không gian màu khác sRGB (Display P3, AdobeRGB, ProPhoto, Rec.2020): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-13 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-13: "hoàn thành d1b trước"; plan: `docs/superpowers/plans/2026-11-13-edp-gd1d1b-export-colorspaces.md` (chủ dự án duyệt 2026-11-13); (d1b) đã thực thi và đóng 2026-11-13: xem `docs/gd1/GD1d1b-results.md`).** Chủ dự án chọn làm (d1b) và phương án A (tham số hóa engine theo đích) ngày 2026-11-13, kèm định hướng sản phẩm ở mục 1 |
| Thuộc | GĐ1, sub-project (d1b) của (d) (xuất file); (d1) đã đóng 2026-11-12 (`docs/gd1/GD1d1-results.md`) |
| Dựa trên | FR-026, FR-027, UC-009 (`docs/srs/srs.md`); `docs/specs/export-spec.md` mục 2 và 4; `docs/specs/color-pipeline.md` mục 1, 6, 8; `docs/superpowers/specs/2026-11-09-edp-gd1b2-color-gamut-design.md` mục 3.8 (gamut mapping Ottosson, đích sRGB); `docs/superpowers/specs/2026-11-12-edp-gd1d1-export-exact-design.md` mục 8.1; `docs/architecture/architecture.md` (ADR-005); DEC-008, DEC-030, NFR-016 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và định hướng sản phẩm

**Định hướng của chủ dự án (2026-11-13):** hệ thống **tự chỉnh ảnh cho chủ dự án** là việc chính. Xuất sang Affinity hoặc Photoshop là **đường phụ**: khi ảnh đã chỉnh khá ổn hoặc chưa ưng ý và chủ dự án muốn tự chỉnh thêm thì mới xuất ra để dùng ở đó. Hệ quả cho (d1b): (1) đầu ra cuối (JPEG, WebP, PNG-8) giữ sRGB hoặc Display P3 làm lựa chọn thường dùng; (2) các không gian rộng (AdobeRGB, ProPhoto, Rec.2020) chủ yếu phục vụ **bàn giao 16-bit để chỉnh tiếp** (TIFF 16-bit, PNG-16), nơi gam rộng giữ được màu mà sRGB cắt mất; (3) không chọn "không gian màu mặc định cho Affinity" ở đây (mục 5).

**Mục tiêu kỹ thuật:** cho engine render ra thêm bốn đích (Display P3, AdobeRGB, ProPhoto, Rec.2020) bên cạnh sRGB: ma trận đích, hàm mã hóa và gamut mapping theo gam đích; `edp-export` nhúng đúng ICC của đích và áp các hạn chế định dạng (FR-026, FR-027). Đích `Srgb` giữ kết quả **giống từng bit** như hiện nay.

## 2. Dữ kiện đã có (controller, 2026-11-12 và 2026-11-13)

**Engine hiện tại.** `crates/edp-engine/src/reference/color.rs` đã có `rgb_to_xyz_from_primaries(primaries, white_xy)` (Y trắng bằng 1), `D65_XY = [0,3127; 0,3290]`, `rec2020_to_srgb()`, `srgb_encode` và `srgb_decode` mở rộng cho giá trị âm. Shader (`shader.rs`) có `M_2020_SRGB`, `M_SRGB_2020`, `gamut_map` (quét `GAMUT_SCAN_STEPS` = 256 bước rồi chia đôi `GAMUT_BISECT_STEPS` = 20 lần trên đường chiếu của Ottosson, vị từ "trong gam sRGB") và biến đổi đầu ra (ma trận sang sRGB, `srgb_encode`, kẹp [0, 1]). Gamut mapping chạy **trước LUT**; bước LUT làm việc trong miền sRGB đã mã hóa [0, 1]. Hình học Oklab của gamut mapping không phụ thuộc đích; chỉ ma trận, vị từ gam và hàm mã hóa là của sRGB.

**Profile ICC của `moxcms` 0.9.2** (đọc mã nguồn `defaults.rs`, `profile.rs`, `cicp.rs`, 2026-11-12 và 2026-11-13): colorants tính từ primaries và điểm trắng rồi thích ứng sang PCS D50 (`adapt_to_d50_d`); điểm trắng D65 và D50 lấy theo nhiệt độ màu tương quan 6504 K và 5003 K trên quỹ đạo ánh sáng ban ngày (không phải hai cặp xy làm tròn 0,3127; 0,3290 và 0,3457; 0,3585: chênh lệch nhỏ, kiểm bằng phép thử ở mục 3.7). Bảng đích:

| Đích | Primaries (xy: R; G; B) trong `moxcms` | Điểm trắng | Hàm truyền tải trong profile `moxcms` (ICC: mã hóa sang tuyến tính) |
|---|---|---|---|
| sRGB | 0,64; 0,33 / 0,30; 0,60 / 0,15; 0,06 (BT.709) | D65 | sRGB tham số (đã có) |
| Display P3 | 0,680; 0,320 / 0,265; 0,690 / 0,150; 0,060 (`SMPTE_432`) | D65 | sRGB tham số |
| AdobeRGB | 0,64; 0,33 / 0,21; 0,71 / 0,15; 0,06 | D65 | gamma thuần 2,19921875 |
| ProPhoto | 0,734699; 0,265301 / 0,159597; 0,840403 / 0,036598; 0,000105 | **D50** | gamma thuần 1,8 (không có đoạn tuyến tính của ROMM RGB) |
| Rec.2020 | 0,708; 0,292 / 0,170; 0,797 / 0,131; 0,046 (`BT_2020`) | D65 | Rec.709 tham số: mũ 0,45; hệ số 1,09929682680944; ngưỡng 0,018053968510807; độ dốc 4,5 |

**Đối chiếu với nguồn chính thức** (W3C, "CSS Color Module Level 4", https://www.w3.org/TR/css-color-4/, mục 10.2 đến 10.8 và mục 19 "Sample code for color conversions"; đọc ngày 2026-11-13 qua một agent đọc trang, chỉ lấy số từ phần văn bản gốc): (1) **primaries và điểm trắng khớp `moxcms`** ở cả năm đích (D65 = 0,3127; 0,3290 và D50 = 0,3457; 0,3585 ở mục 2 "Color Terminology" của trang); (2) hàm truyền tải **khớp** ở sRGB, Display P3 (cùng hàm sRGB) và AdobeRGB (số mũ 563/256 = 2,19921875, không có đoạn tuyến tính); (3) hàm truyền tải **khác** `moxcms` ở hai đích: **ProPhoto**: W3C có đoạn tuyến tính (giải mã `c/16` khi |c| ≤ 16/512, ngược lại `|c|^1,8`; mã hóa `16c` khi |c| < 1/512), `moxcms` gamma thuần 1,8; **Rec.2020**: W3C dùng gamma 2,4 (EOTF theo ITU-R BT.1886 với b = 0, a = 1) và **không** có hằng số 1,09929682680944 và 0,018053968510807, `moxcms` dùng hàm Rec.709 tham số (xem mục 5 điểm 2 và 3). Trang W3C cũng có các ma trận RGB tuyến tính sang XYZ (sRGB, Display P3, AdobeRGB, Rec.2020 ở D65; ProPhoto ở D50) dạng phân số chính xác và hai ma trận Bradford D65 sang D50 và D50 sang D65 (số thập phân 16 chữ số): dùng làm **nguồn đối chiếu độc lập** cho ma trận của engine (mục 3.7 điểm 1). Lưu ý trang tự mâu thuẫn về thứ tự hàng và cột của ma trận (ghi "column-major" ở mục 19 nhưng "row-major" ở phần Changes); ma trận sRGB (hàng đầu 0,4124; 0,3576; 0,1805) cho thấy cách đọc là theo hàng. Đặc tả Adobe RGB (1998) và ROMM RGB / ISO 22028-2 chưa được đọc trực tiếp (ngoài W3C). Ba đích D65 chỉ cần ma trận trực tiếp giữa các tập primaries cùng điểm trắng (thích ứng sang D50 rồi quay lại triệt tiêu nhau); ProPhoto cần thích ứng sắc độ Bradford từ D65 sang D50.

**`edp-export` (d1).** `ColorSpace` chỉ có `Srgb` (`#[non_exhaustive]`); `srgb_icc()` ghi đè ngày tạo cố định (2026-11-12 00:00:00) vì `moxcms` ghi ngày giờ hiện tại; Profile ID của profile sRGB bằng 0. `ExportError::code()` chưa trả `EXPORT_INVALID_COLORSPACE` (mã dành cho (d1b)). EXIF ghi `ColorSpace` (0xA001) bằng 1 ở mọi tệp.

## 3. Thiết kế

### 3.1 Kiểu `OutputSpace` dùng chung

Thêm vào `edp-core` (cả engine và export đều phụ thuộc `edp-core`): `pub enum OutputSpace { Srgb, DisplayP3, AdobeRgb, ProPhoto, Rec2020 }` với `Clone, Copy, Debug, Default (Srgb), PartialEq, Eq, Hash`, `name()` và `supports_8bit()` (đúng cho `Srgb`, `DisplayP3`, `AdobeRgb`). `edp_export::ColorSpace` trở thành tên khác của `OutputSpace` (`pub use edp_core::OutputSpace as ColorSpace`), nên `ColorSpace::Srgb` ở mã (d1) vẫn biên dịch. `RenderOpts` của engine thêm trường `output: OutputSpace` (mặc định `Srgb`).

### 3.2 Hằng số đích: một nguồn duy nhất

`reference/color.rs` thêm, bằng f64: tập primaries và điểm trắng của từng đích (bảng mục 2, dùng xy chuẩn của nguồn chính thức), `rec2020_to_dest(space)` và `dest_to_rec2020(space)` (ma trận 3×3 từ XYZ, ProPhoto thêm Bradford D65 sang D50), `dest_encode(space, v)` và `dest_decode(space, v)` (hàm mở rộng đối xứng cho giá trị âm như `srgb_decode`): sRGB và Display P3 dùng hàm sRGB hiện có; AdobeRGB `v^(1/2,19921875)`; ProPhoto `v^(1/1,8)`; Rec.2020 hàm Rec.709 theo hằng số mục 2. WGSL và tham chiếu CPU cùng sinh hằng số từ các hàm này (như `shader.rs` đang làm với `M_2020_SRGB`). **Đích `Srgb` sinh đúng văn bản shader hiện có** (không dùng đường tổng quát), nên pipeline sRGB giống từng bit.

### 3.3 Gamut mapping theo đích

Chỉ thay vị từ gam và các ma trận: pixel Rec.2020 tuyến tính được đổi sang RGB tuyến tính của đích; nếu mọi kênh trong [−`GAMUT_EPS_IN`, 1 + `GAMUT_EPS_IN`] thì trả nguyên giá trị (như hiện nay); nếu không, dùng đúng thuật toán Ottosson thích nghi hiện có (cùng `GAMUT_ALPHA`, quét và chia đôi), với vị từ "trong gam đích" và phép Oklab-sang-RGB nhân thêm ma trận Rec.2020 sang đích. Hình học Oklab dùng lại hằng số đã có (Rec.2020 sang LMS). Với Rec.2020 (gam trùng không gian làm việc), vị từ chỉ bắt các giá trị âm hoặc trên 1.

**Vị trí trong pipeline.** Khi Recipe **không có LUT**: gamut mapping theo đích rồi biến đổi đầu ra theo đích. Khi **có LUT**: LUT chạy trong miền sRGB mã hóa [0, 1] (`recipe-theme.md` mục 6), nên nhánh LUT vẫn gamut-map về sRGB trước LUT như hiện nay, rồi biến đổi đầu ra sang đích (sRGB nằm trọn trong mọi đích còn lại). Đây là giới hạn đã biết: Recipe có LUT trên đích rộng mất phần màu ngoài gam sRGB (các chủ đề v1 không dùng LUT, `themes.md` mục 1 điểm 2).

### 3.4 Engine

`RenderOpts.output` đi vào chữ ký phép toán của pipeline (`OpSig`) và khóa bộ nhớ đệm pipeline; mỗi đích có shader riêng sinh từ cùng bộ hằng số. Các đường tham chiếu CPU f64 (`reference::render_with`, đường tile, `render_region_with`) đọc cùng trường. Ảnh ra vẫn là `ImageBuf` f32 mã hóa theo đích, trong [0, 1]. Thêm `dest_encoded_to_lab(space, rgb)` để đo ΔE2000 giữa hai ảnh cùng đích (dùng ma trận đích, điểm trắng D65 như `srgb_encoded_to_lab`; ProPhoto qua thích ứng về D65).

### 3.5 `edp-export`

- ICC theo đích: `moxcms::ColorProfile::new_srgb()`, `new_display_p3()`, `new_adobe_rgb()`, `new_pro_photo_rgb()`, `new_bt2020()`, mã hóa rồi ghi đè ngày tạo cố định như `srgb_icc()` (kiểm Profile ID bằng 0 cho từng profile; nếu khác 0 thì giữ nguyên và ghi nhận ngày cố định làm hỏng chữ ký, kiểm trong plan).
- **Hạn chế định dạng** (export-spec mục 2): PNG-8, JPEG và WebP chỉ nhận `Srgb`, `DisplayP3`, `AdobeRgb`; `DisplayP3`, `AdobeRgb`, `ProPhoto`, `Rec2020` nhận TIFF 16-bit và PNG-16 ở mọi đích. Vi phạm trả `ExportError::InvalidColorSpace` (biến thể mới) với mã `EXPORT_INVALID_COLORSPACE`. `check_size` giữ nguyên; thêm `check_color_space(&Format, OutputSpace)`.
- EXIF `ColorSpace` (0xA001): 1 cho `Srgb`; **0xFFFF (không hiệu chuẩn)** cho bốn đích còn lại (đặc tả EXIF; profile ICC mang thông tin màu thật).
- Dither 8-bit, lượng tử hóa, thu nhỏ, quy tắc GPS: không đổi.
- Hàm `export` nhận ảnh **đã mã hóa theo đích** mà người gọi render bằng cùng `OutputSpace`; không tự đổi màu (nguyên tắc mục 1 của `color-pipeline.md`).

### 3.6 Ví dụ

`export_demo` (engine) nhận thêm `--space srgb|p3|adobe|prophoto|rec2020` (mặc định sRGB) và truyền `RenderOpts.output` cùng `ColorSpace` đúng; bỏ định dạng 8-bit khi đích không hỗ trợ và ghi rõ.

### 3.7 Kiểm chứng

1. **Hằng số (test đơn vị CPU, `reference/color.rs`):** ma trận RGB tuyến tính sang XYZ của từng đích (suy ra từ primaries và điểm trắng) khớp **ma trận chính thức của W3C** (mục 19) đến dung sai ghi trong plan (D65: dạng phân số chính xác; ProPhoto: ma trận D50) và ma trận Bradford D65 sang D50 dùng cho ProPhoto khớp ma trận W3C; nghịch đảo, trắng của đích bằng (1, 1, 1), trắng Rec.2020 sang trắng đích; hàm mã hóa và giải mã là nghịch đảo nhau trên [0, 1] và đối xứng ngoài khoảng; các điểm biết trước (ví dụ AdobeRGB: mã hóa 0,5 tuyến tính là `0,5^(1/2,19921875)`).
2. **Hồi quy sRGB:** toàn bộ test và golden hiện có (215 test của workspace sau (d1), 386 tệp golden) đạt **nguyên vẹn**; `Srgb` giống từng bit.
3. **GPU so CPU cho từng đích:** trên ba backend native (NVIDIA Vulkan, NVIDIA DX12, WARP), với bảng bão hòa (`sat_grid`), bảng 24 màu, dốc xám, quét gam rộng và vài Recipe (trung tính; contrast và saturation mạnh; HSL; có LUT): ΔE2000 tối đa nhỏ hơn 1 và lệch 8-bit tối đa 1 (`color-pipeline.md` mục 8, như (b2)). Chrome và Edge: chạy lại bộ so sánh đã có nếu dùng lại được; nếu không, khai báo chưa chạy (3 backend native là bắt buộc).
4. **Kiểm màu độc lập qua profile nhúng (không dùng mã Rust):** `tools/export/verify_colorspaces.py` đọc tệp TIFF 16-bit hoặc PNG-16 do ví dụ sinh ra, **tự phân tích profile ICC** (kiểu ma trận và TRC: thẻ `rXYZ`, `gXYZ`, `bXYZ`, `rTRC`, `gTRC`, `bTRC`, hỗ trợ kiểu `curv` và `para`) bằng numpy, đổi từng pixel sang XYZ D50, rồi so với giá trị kỳ vọng suy ra từ ảnh nguồn (RGB tuyến tính Rec.2020 qua XYZ D65 và Bradford sang D50) bằng ΔE2000. Bộ đọc ICC này được **đối chiếu với lcms2** (Pillow `ImageCms`) trên cùng mẫu 8-bit để chứng tỏ nó đúng trước khi tin vào kết quả. Ảnh nguồn dùng Recipe trung tính (mọi trường mặc định, không LUT) nên kỳ vọng bằng chính màu nguồn khi màu nằm trong gam đích.
5. **Gamut:** ảnh thử gồm các ô (a) bảng 24 màu sRGB, (b) màu bão hòa tại primaries của P3, AdobeRGB, ProPhoto (ngoài gam sRGB nhưng trong gam đích), (c) màu ngoài cả gam P3 (primaries Rec.2020). Với ô (a) và (b) **hẳn trong gam đích** (mọi kênh tuyến tính của đích trong [0,002; 0,998]): ΔE2000 tối đa nhỏ hơn 1 so với kỳ vọng ở điểm 4 và **không bị kẹp về sRGB**; ô nằm đúng trên biên gam chỉ ghi nhận (INFO), vì đã đo thấy màu sRGB nằm sát biên (ví dụ xanh dương thuần) nhạy với độ chính xác f16 của ảnh vào và với gamut mapping gần cusp xanh dương có từ (b2) và (b3b), không do (d1b) (ΔE2000 5,0446 ở 3 ô đích sRGB, dưới 0,04 ở các đích rộng); ví dụ đặt màu sRGB lùi vào trong biên 0,03; với ô (c) ngoài gam đích: kết quả nằm trong gam đích và giữ hue (số đo ghi nhận).
6. **Test `edp-export`:** ICC từng đích là profile `mntr`/`RGB `/`XYZ ` hợp lệ, ngày cố định, byte giống nhau ở mọi lần gọi; ma trận colorants trong profile của `moxcms` khớp ma trận engine đến dung sai ghi trong plan (đối chiếu hai nguồn); EXIF `ColorSpace` đúng; hạn chế 8-bit và mã `EXPORT_INVALID_COLORSPACE`; mọi định dạng cho phép của từng đích mở lại được (Pillow, tifffile, OpenCV như (d1)).
7. **Phép thử Affinity 3.3.3** (chủ dự án; bảng 24 màu nằm trong gam sRGB): TIFF 16-bit của bảng màu ở **năm** không gian màu, mỗi tệp nhúng profile riêng; chủ dự án mở từng tệp và xuất lại thành TIFF 16-bit sRGB. Nếu Affinity **bỏ qua ICC** thì màu của AdobeRGB, ProPhoto, Rec.2020 lệch rõ khỏi nguồn; nếu hiểu ICC thì ΔE2000 so với nguồn gần 0. Kết quả trả lời câu hỏi còn mở của (d1) (hiểu ICC v4 hay bỏ qua). `PENDING_OWNER`.

## 4. Phạm vi

**Trong phạm vi:** mục 3 (`OutputSpace`, hằng số đích, gamut mapping theo đích, engine WGSL và tham chiếu CPU, `edp-export`, `export_demo`), script `tools/export/verify_colorspaces.py`, ví dụ sinh bộ tệp đa không gian màu (`crates/edp-engine/examples/export_spaces.rs`, vì cần engine; `edp-export` không phụ thuộc engine), kết quả (`docs/gd1/GD1d1b-results.md`, `GD1d1b.json`), cập nhật `docs/specs/color-pipeline.md` mục 6, `docs/specs/export-spec.md`, `docs/architecture/architecture.md`, `CLAUDE.md`.

**Ngoài phạm vi:** chọn không gian màu mặc định cho Affinity hoặc Photoshop (mục 5); gamut compression làm mịn trước biên (chỉ clipping của Ottosson như (b2)); LUT ở gam rộng; `.cube`, DNG, XMP, nén ZIP, hạn 7 ngày, API, UI ((d2) đến (d6)); thuật toán gamut mapping khác; không đổi Recipe, Theme, `edp-analyze`, `edp-raw`. Không sửa BRD, SRS, Diagrams (cài đặt FR-026 và FR-027 đã duyệt).

## 5. Câu hỏi mở và quyết định hoãn

1. **Không gian màu mặc định cho bàn giao.** Chỉ chủ dự án chọn được theo cách làm việc (Affinity hay Photoshop, 8-bit hay 16-bit). (d1b) bắt buộc truyền không gian màu rõ ràng và không đặt mặc định; quyết định ở (d6) (UI) sau phép thử Affinity.
2. **ProPhoto dùng gamma thuần 1,8 của `moxcms`** (profile nhúng khớp với hàm mã hóa của engine) thay vì đoạn tuyến tính của ROMM RGB mà W3C ghi; khác biệt chỉ ở vùng tối nhất (dưới khoảng 0,002 tuyến tính, tức mã hóa dưới 1/512). Đề xuất giữ theo `moxcms` (phần mềm đọc tệp áp chính profile nhúng nên tệp vẫn đúng màu); chủ dự án có thể đổi (khi đó phải dùng profile ICC có đoạn tuyến tính, tự dựng hoặc từ nguồn khác có giấy phép phù hợp).
3. **Rec.2020 dùng hàm Rec.709 tham số** như profile `moxcms` thay vì gamma 2,4 mà W3C ghi (EOTF của BT.1886). Hai hàm khác nhau rõ ở vùng tối và giữa; tệp vẫn đúng màu vì profile nhúng nói đúng hàm đã dùng. Đề xuất giữ theo `moxcms`; chủ dự án có thể đổi (cần profile ICC gamma 2,4).

## 6. Rủi ro và giới hạn

1. **Điểm trắng của `moxcms`** (6504 K, 5003 K trên quỹ đạo ánh sáng ban ngày) khác cặp xy chuẩn; engine dùng xy chuẩn của nguồn chính thức. Chênh lệch nhỏ; phép thử mục 3.7 điểm 4 đo ΔE2000 thật giữa tệp và kỳ vọng (ngưỡng dưới 1).
2. **Độ chính xác f16 của ảnh ra** (GĐ1a): gamma 1,8 của ProPhoto cho nhiều mức ở vùng tối hơn gamma 2,4; sàn f16 (khoảng 11 bit ở vùng sáng) vẫn áp dụng; ghi nhận số đo.
3. **Gamut mapping Ottosson cho gam rộng** chưa được kiểm ngoài sRGB trong dự án này; phép thử mục 3.7 điểm 5 kiểm giữ hue và nằm trong gam đích; thuật toán chọn L0 thích nghi (alpha 0,05) giữ nguyên, chưa chỉnh theo thẩm mỹ cho gam rộng.
4. **LUT ở gam rộng** chỉ giữ gam sRGB (mục 3.3).
5. **Phép thử Affinity** dùng bảng màu trong gam sRGB: đủ để phân biệt Affinity hiểu hay bỏ qua ICC, nhưng không kiểm cách Affinity xử lý màu ngoài gam sRGB; kiểm bằng mắt ảnh ProPhoto thật nếu chủ dự án muốn (ngoài tiêu chí).
6. **Bộ đọc ICC bằng numpy** chỉ hỗ trợ profile kiểu ma trận và TRC (đúng với năm profile của `moxcms` ở đây: kiểm bằng cách đọc thẻ trong test); không phải bộ đọc ICC đa năng.
7. **wasm:** engine đổi mã nên kích thước `edp_wasm.wasm` có thể đổi (ghi nhận số mới); `edp-export` vẫn ngoài đồ thị wasm.
8. Chỉ ảnh tổng hợp và ảnh mẫu của dự án; ảnh thật chỉ chủ dự án xem.

## 7. Tiêu chí ra

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; số đo lấy từ lệnh đã chạy.

1. `cargo test --workspace` (ba biến môi trường hiện hành) và build `wasm32` của `edp-wasm` đạt; ghi kích thước wasm mới.
2. Hồi quy sRGB: mọi test và golden hiện có đạt nguyên vẹn; `Srgb` giống từng bit.
3. Test hằng số mục 3.7 điểm 1 đạt.
4. GPU so CPU cho từng đích trên ba backend native đạt dung sai mục 3.7 điểm 3.
5. `verify_colorspaces.py` đạt: bộ đọc ICC khớp lcms2 và ΔE2000 tối đa nhỏ hơn 1 ở ô trong gam đích (mục 3.7 điểm 4 và 5); ô ngoài gam đích nằm trong gam và giữ hue (ghi số).
6. Test `edp-export` mục 3.7 điểm 6 đạt, gồm `EXPORT_INVALID_COLORSPACE`.
7. **Chủ dự án chạy phép thử Affinity** (mục 3.7 điểm 7) và quyết định kết quả; trước đó `PENDING_OWNER`.
8. `docs/gd1/GD1d1b-results.md` và `GD1d1b.json` ghi mọi số đo và khai báo; cập nhật tài liệu mục 4; không sửa BRD, SRS, Diagrams.

## 8. Việc để sau

- Không gian màu mặc định và hộp thoại xuất ((d6), nền máy chủ trước).
- Gamut compression làm mịn; chỉnh alpha cho gam rộng.
- LUT ở gam rộng.
- Phần còn lại của (d): `.cube` ((d2)), Linear DNG ((d3)), DNG và XMP ((d4)), lớp máy chủ ((d5)), UI ((d6)).
- Đưa việc "áp Theme và sinh Recipe" (FR-010 đầy đủ, việc chính của hệ thống) lên trước các phần xuất còn lại, theo định hướng mục 1.
