# GĐ2b — Áp Theme và sinh Recipe (lõi Theme: crate `edp-theme`): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-13 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-13: "duyệt").** Chủ dự án chọn phạm vi "Lõi Theme" và duyệt phần 1 (cấu trúc) và phần 2 (số liệu, ngưỡng, tiêu chí ra) khi brainstorm. Sau khi chạy thử mã ở thư mục thử, controller ghi các điều chỉnh nhỏ vào mục 3.4, 3.6, 3.7, 3.8 (đánh dấu "Điều chỉnh 2026-11-13"); plan: `docs/superpowers/plans/2026-11-13-edp-gd2b-theme-apply.md` |
| Thuộc | GĐ2 (tự động chỉnh); tiếp nối GĐ2a (chuẩn hóa phơi sáng, `docs/gd2/GD2a-results.md`) |
| Dựa trên | FR-009, FR-010 (một phần), UC-003 (`docs/srs/srs.md`); DEC-012 (5 chủ đề); `docs/specs/recipe-theme.md` mục 5; `docs/specs/themes.md`; `docs/specs/color-pipeline.md` mục 7; ADR-003 (engine Rust dùng chung máy chủ và trình duyệt) |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và phạm vi

Từ một ảnh đã giải mã và một chủ đề (Theme), hệ thống tự sinh **Recipe** khởi đầu: chuẩn hóa phơi sáng (GĐ2a), lấy `base_recipe` của chủ đề, rồi chạy các quy tắc thích ứng theo số liệu của ảnh. Đây là lõi của FR-010 ("chủ dự án muốn hệ thống chỉnh ảnh giúp luôn"; xuất sang Affinity hay Photoshop chỉ khi muốn tự chỉnh thêm).

**Trong phạm vi (T1 "Lõi Theme"):** kiểu Theme và đọc, kiểm hợp lệ; bộ quy tắc `when/then`; quy trình áp Theme; 5 chủ đề thành dữ liệu `theme.json`; ba số liệu ảnh mới ở `edp-analyze`; trường `theme` và kẹp giá trị trong Recipe; công cụ chạy chuỗi RAW → phân tích → chủ đề → render và bảng so sánh để chủ dự án duyệt bằng mắt.

**Ngoài phạm vi (ghi rõ để khỏi hiểu nhầm FR-010 đã đạt đủ):**
- cân bằng trắng tự động: `normalize.wb: "auto"` được coi là `as_shot` (đúng `color-pipeline.md` mục 7: "ước lượng kém thì quay về `as_shot`");
- số liệu `skin_fraction` (cần mô hình nhận diện da bằng Rust; chưa có) và `dominant_hue` (chưa chủ đề nào dùng): quy tắc dùng chúng nằm trong JSON nhưng được **bỏ qua và ghi lại**;
- chủ đề cá nhân (UC-008), xử lý hàng loạt và cảnh báo áp lại chủ đề (FR-011, FR-012: cần máy chủ và revision), ảnh xem trước của chủ đề (FR-009 "ảnh xem trước": thuộc UI), LUT trong chủ đề, vùng khuôn mặt cho chuẩn hóa phơi sáng.

Hệ quả: **FR-010 mới đạt một phần**; SRS vẫn đúng (phần còn lại nằm ở các sub-project sau), nên không cần Change Request.

## 2. Dữ kiện đã có (controller, 2026-11-13)

- `edp-analyze` (GĐ2a): `analyze(&ImageBuf, &NormalizeParams) -> Analysis`, có `exposure_ev`, `mean_luma`, `luma_p05`, `luma_p95`, `clipped_highlights` (luma tuyến tính Rec.2020 sau khi nhân `2^exposure_ev`). `NormalizeParams { mid_gray_luma: 0,18; max_abs_ev: 4; clip_limit: 0,05 }`. Chỉ phụ thuộc `edp-core`; build được wasm32.
- `edp-core::Recipe` (serde, `#[serde(default)]`) có `base`, `tone`, `color` (hsl 8 dải, grade), `detail` (clarity, sharpen, denoise), `lut`; **chưa có trường `theme`** (schema có: `recipe.schema.json` mục `theme {id, version}`); `Recipe::validate` kiểm khoảng giá trị nhưng chưa có thao tác kẹp.
- `docs/specs/recipe-theme.md` mục 5: định dạng Theme (`id`, `version`, `name {en, vi}`, `base_recipe`, `normalize {exposure, exposure_offset, wb, targets}`, `rules[] {id, when, then}`, `preview`), quy trình áp 5 bước, ngôn ngữ điều kiện (`when`: so sánh `{metric, op, value}` với `op` ∈ `>`, `>=`, `<`, `<=`, `==`, hoặc `all`/`any`; `then`: `set`, `add`, `scale`, `clamp` trên một đường dẫn Recipe).
- `docs/specs/themes.md`: 5 chủ đề (`studio-pro`, `dreamy-muse`, `neutral-muse`, `elegant`, `warm-film`) ở dạng JSON; mọi giá trị là **đề xuất của trợ lý, chưa thử trên ảnh thật** (SRC-004); `Warm Film` do trợ lý đề xuất.
- Số liệu bảng `recipe-theme.md` mục 5.3: bốn số liệu đã có (GĐ2a); `clipped_shadows`, `mean_saturation`, `mean_hue_warmth` chưa cài và **chưa có công thức**; `skin_fraction`, `dominant_hue` chưa cài.
- Engine (GĐ1) đã nhận mọi trường mà 5 chủ đề dùng (tone, đường cong, HSL, grade, clarity, sharpen, denoise); `Renderer`, `RenderOpts`, `export` PNG đã có (GĐ1d).
- Không có `jsonschema` trong `spikes\.venv`.

## 3. Thiết kế

### 3.1 Cấu trúc crate

Crate mới **`crates/edp-theme`** (CPU thuần, không GPU, không I/O, build được wasm32), phụ thuộc `edp-core`, `edp-analyze`, `serde`, `serde_json`. Không đưa vào `edp-wasm` ở GĐ2b (giao diện web chưa có); chỉ kiểm tra build `wasm32`. `edp-analyze` được mở rộng (3.4); `edp-core` thêm `ThemeRef` và kẹp giá trị (3.6). Thư mục dữ liệu `themes/<id>/theme.json` ở gốc dự án.

### 3.2 Mô hình Theme

`Theme { id, version, name {en, vi}, base_recipe: Recipe, normalize: Normalize, rules: Vec<Rule>, preview: Option<String> }`, đọc từ JSON bằng `serde` (`deny_unknown_fields`: trường lạ bị từ chối).

- `Normalize { exposure: "auto", exposure_offset: f64 (mặc định 0), wb: "auto" | "as_shot", targets { mid_gray_luma: f64 (mặc định 0,18) } }`. `exposure` chỉ nhận `"auto"` ở GĐ2b. `wb: "auto"` hoạt động như `as_shot` (3.5).
- `Rule { id, when: Cond, then: Action }`; `Cond` là một so sánh `{metric, op, value}` hoặc `{all: [...]}` hoặc `{any: [...]}` (lồng được); `Action` là đúng một trong `{set: {path, value}}`, `{add: {path, value}}`, `{scale: {path, factor}}`, `{clamp: {path, min, max}}`.
- `Metric`: `mean_luma`, `luma_p05`, `luma_p95`, `clipped_highlights`, `clipped_shadows`, `mean_saturation`, `mean_hue_warmth` (tính được), `skin_fraction`, `dominant_hue` (chưa có: đọc được, đánh giá thì bỏ qua quy tắc). Tên số liệu khác bị từ chối khi đọc.
- **Kiểm khi đọc** (lỗi trả về là chuỗi tiếng Việt có tên chủ đề và quy tắc): `id` không rỗng; `version` ≥ 1; `base_recipe` hợp lệ theo `Recipe::validate` và **không đặt** `base.exposure` ≠ 0 hay `base.wb` (chủ đề không ghi đè kết quả chuẩn hóa); mọi `path` trong quy tắc phải là một đường dẫn số của Recipe tồn tại (tập đường dẫn suy ra từ Recipe đầy đủ, gồm `lut.intensity`) và **không nằm dưới `base.`**; `clamp` có `min` ≤ `max`; mọi `id` quy tắc là duy nhất; `value`, `factor`, `min`, `max` là số hữu hạn.

### 3.3 Ngữ nghĩa quy tắc

- Quy tắc chạy **theo thứ tự mảng**; điều kiện chỉ đọc **số liệu của ảnh** (không đọc giá trị Recipe đang sửa); `then` sửa Recipe hiện tại, nên quy tắc sau thấy giá trị mà quy tắc trước đã đổi.
- `set` gán, `add` cộng, `scale` nhân (`factor`), `clamp` kẹp vào [`min`, `max`]. Chưa kẹp theo khoảng của schema trong lúc chạy quy tắc; kẹp một lần ở cuối (3.5 bước 4).
- `==` so sánh f64 chính xác (số liệu ảnh là số thực; ít dùng).
- Đường dẫn trỏ tới trường vắng mặt (ví dụ `lut.intensity` khi Recipe không có `lut`): quy tắc **bỏ qua** và ghi lý do.
- Kết quả mỗi quy tắc ghi lại: `Applied`, `NotMatched`, hoặc `Skipped(lý do)` (số liệu chưa có, đường dẫn vắng mặt).

### 3.4 Số liệu ảnh mới (`edp-analyze`)

`Analysis` thêm ba trường (tính cùng lượt `analyze`; ảnh sau khi nhân `2^exposure_ev`, các kênh kẹp vào [0, 1] khi chuyển sang Oklab):

| Số liệu | Định nghĩa (**đề xuất**, chủ dự án duyệt cùng spec) |
|---|---|
| `clipped_shadows` | tỷ lệ pixel có `max(R, G, B)` tuyến tính Rec.2020 (sau nhân EV) **dưới 2⁻¹⁰** (khoảng 0,001; mã sRGB khoảng 3/255); toàn ảnh |
| `mean_saturation` | trung bình chroma Oklab `C = √(a² + b²)` |
| `mean_hue_warmth` | `Σ C·w(h) ÷ Σ C`, với `w(h) = 1` nếu `cos(h − 60°) > 0` (hue Oklab trong khoảng −30° đến 150°, tâm cam 60°), ngược lại 0; nếu `Σ C = 0` (ảnh xám) thì 0,5 |

`mean_saturation` và `mean_hue_warmth` lấy mẫu mỗi 4 pixel theo cả hai chiều (`x % 4 == 0 && y % 4 == 0`; cố định, không ngẫu nhiên); `clipped_shadows` đếm toàn ảnh. **Điều chỉnh 2026-11-13:** (a) thêm hàm công khai `image_metrics(img, ev) -> ImageMetrics` (ba số liệu tại một EV tùy ý; `analyze` gọi nó, nên `Analysis` và `image_metrics` luôn khớp) để test so với numpy tại EV cố định; (b) ảnh gần như không có màu: Oklab của xám có chroma khoảng 7e-5 (do hằng số làm tròn), nên nếu **trung bình chroma dưới 1e-3** thì `mean_hue_warmth` là 0,5 (thay cho điều kiện "Σ C = 0"). Hằng số chuyển Rec.2020 tuyến tính sang Oklab nằm ở `edp-analyze` (bản sao); test `oklab_matches_the_engine_reference` kiểm bản sao khớp với tham chiếu CPU của `edp-engine` đến 1e-12 (`edp-engine` là dev-dependency của `edp-analyze`, chỉ cho test; vòng phụ thuộc dev được cargo cho phép). Đã loại `dominant_hue` (chưa chủ đề nào dùng; thêm khi cần).

### 3.5 Quy trình áp Theme

`auto_edit(img: &ImageBuf, theme: &Theme) -> Result<ThemeResult, ThemeError>`:

1. `analyze(img, params)` với `params.mid_gray_luma = theme.normalize.targets.mid_gray_luma` (các tham số còn lại mặc định GĐ2a).
2. Recipe khởi đầu = `theme.base_recipe`; `base.exposure = analysis.exposure_ev + theme.normalize.exposure_offset`; `base.wb.mode` = `as_shot` (kể cả khi `normalize.wb` là `auto`, ghi chú trong kết quả).
3. Số liệu ảnh lấy từ `analysis` (đo **sau** chuẩn hóa EV, **chưa** cộng `exposure_offset`: offset là khẩu vị của chủ đề). Chạy quy tắc theo 3.3.
4. **Kẹp** mọi trường số về khoảng của schema (`Recipe::clamp_to_ranges`, ghi danh sách trường bị kẹp kèm giá trị trước và sau); ghi `recipe.theme = {id, version}` (AC-FR-010-01).
5. Trả `ThemeResult { recipe, analysis, rules: Vec<RuleOutcome>, clamped: Vec<ClampedField>, notes: Vec<String> }`. Hàm thuần, tất định: cùng ảnh và chủ đề cho cùng Recipe từng bit.

`edp_theme::builtin_themes() -> Result<Vec<Theme>, ThemeError>` đọc 5 `theme.json` (nhúng bằng `include_str!`, đường dẫn tương đối `../../themes/<id>/theme.json`).

### 3.6 Thay đổi ở `edp-core`

- `Recipe` thêm `theme: Option<ThemeRef>` (`ThemeRef { id: String, version: u32 }`, `#[serde(default, skip_serializing_if = "Option::is_none")]`): JSON của Recipe không có `theme` giữ nguyên từng byte; engine không đọc trường này.
- `Recipe::clamp_to_ranges(&mut self) -> Vec<ClampedField>`: kẹp theo đúng bảng khoảng của `Recipe::validate` (một nguồn); NaN được thay bằng mặc định của trường và tính là bị kẹp.
- **Điều chỉnh 2026-11-13:** `lut` và `tone.curve` vắng mặt thì **không xuất khóa** khi tuần tự hóa (`skip_serializing_if`), vì `recipe.schema.json` không nhận `null`; phát hiện khi kiểm Recipe sinh ra bằng JSON Schema. Recipe có `lut` hay `curve` giữ nguyên.

### 3.7 Dữ liệu chủ đề

`themes/studio-pro/theme.json`, `dreamy-muse`, `neutral-muse`, `elegant`, `warm-film`: **bản sao nguyên văn các khối JSON của `docs/specs/themes.md`** (đề xuất của trợ lý, SRC-004), trừ ngưỡng quy tắc nếu số đo trên 6 ảnh mẫu cho thấy ngưỡng không phân biệt được ảnh nào. **Điều chỉnh 2026-11-13 (số đo của controller, `theme_review`, ảnh sau chuẩn hóa):** `mean_luma` của 5 ảnh RAW là 0,143 đến 0,356 và của ảnh JPG nền trắng là 0,909, nên ngưỡng `mean_luma > 0,55` (Dreamy Muse) **giữ nguyên** (chỉ ảnh nền trắng vượt); `mean_saturation` của 6 ảnh là 0,0026 đến 0,0535 nên ngưỡng `< 0,08` (Studio Professional, `low-saturation-no-boost`) **luôn đúng** và vô nghĩa: đổi thành `< 0,02` (đúng cho `cr2`, `cr3`, `r6`, `white`; sai cho `arw` 0,0297 và `nef` 0,0535); `mean_hue_warmth > 0,6` (0,08 đến 0,84) và `clipped_highlights` giữ nguyên; `clipped_shadows > 0,05` chưa ảnh nào đạt (tối đa 0,0001), giữ nguyên. Từ GĐ2b các `theme.json` là **nguồn chính** của chủ đề; `themes.md` giữ phần lý do và thêm con trỏ tới tệp. Mọi tham số thẩm mỹ chỉnh sau khi chủ dự án xem (tăng `version` của chủ đề).

### 3.8 Công cụ duyệt (ví dụ trong `edp-engine`)

`crates/edp-engine/examples/theme_review.rs <thư mục đích> <thư mục .f32> [--names ...] [--long-edge N]`: với mỗi ảnh (mặc định `nef,arw,cr2,cr3,r6,white` của `target\review\e1`): `auto_edit` cho từng chủ đề trên **ảnh đầy đủ** (**điều chỉnh 2026-11-13**: bản đầu định chạy trên ảnh thu nhỏ; chạy trên ảnh đầy đủ giống chuỗi chính thức hơn và chỉ tốn khoảng 0,2 s mỗi chủ đề), rồi `resize_linear` về cạnh dài 1280 (mặc định) và 640 (cho bảng ghép), render GPU (`RenderOpts.scale` = tỷ lệ thu nhỏ như `export_demo`, đích sRGB), cùng một ảnh "chỉ chuẩn hóa" (Recipe trung tính với EV của GĐ2a) làm mốc; xuất PNG 8-bit sRGB từng ảnh và **bảng ghép** `contact_<tên>.png` (lưới 3×2: mốc + 5 chủ đề, có nhãn tên trong tên tệp, không vẽ chữ), `<tên>_<chủ đề>.recipe.json`, và `report.json` (EV, số liệu, quy tắc nào chạy hay bị bỏ, trường bị kẹp). Chỉ chủ dự án xem ảnh (CLAUDE.md quy tắc 9).

### 3.9 Kiểm chứng

1. **Test đơn vị `edp-theme`:** đọc từng `theme.json` của 5 chủ đề; từ chối trường lạ, số liệu lạ, đường dẫn không tồn tại, `base.*`, `min` > `max`, `id` quy tắc trùng; từng phép `set/add/scale/clamp`; thứ tự quy tắc (quy tắc sau thấy giá trị trước đã đổi); `all`/`any`; `==`; quy tắc dùng `skin_fraction` bị bỏ qua và ghi lại; đường dẫn `lut.intensity` khi không có LUT; kẹp cuối và ghi danh sách; `theme` ghi vào Recipe; `auto_edit` tất định (hai lần cùng kết quả); `exposure_offset` cộng đúng; `wb: auto` ghi chú.
2. **Test `edp-core`:** `clamp_to_ranges` khớp `validate` (mọi Recipe sau kẹp đều qua `validate`); `theme` tròn vòng JSON; Recipe không `theme` giữ nguyên JSON.
3. **Số liệu mới khớp tính độc lập:** `tools/analyze/metrics_reference.py` (numpy; tự cài Oklab, mẫu mỗi 4 pixel) tính ba số liệu từ cùng `.f32`; Rust so với numpy trên 6 ảnh mẫu (dung sai ghi trong plan; tham chiếu số GĐ2a: chênh tối đa 0,0113 EV ở EV).
4. **Chuỗi trên ảnh thật:** `theme_review` 5 chủ đề × 6 ảnh = 30 Recipe; **mọi Recipe hợp lệ theo `recipe.schema.json`** (kiểm bằng Python `jsonschema` độc lập; xem câu hỏi 5.1) và theo `Recipe::validate`; mọi ca render được; tỷ lệ trường bị kẹp theo `recipe-theme.md` mục 5.4 (cảnh báo nếu kẹp quá 20% số ảnh mẫu); bảng luật kích hoạt và bỏ qua.
5. **wasm:** `edp-theme` build `wasm32-unknown-unknown`; `edp_wasm.wasm` có thể đổi kích thước vì `Recipe` đổi (ghi số mới).

## 4. Phạm vi

**Trong phạm vi:** mục 3; `GD2b-results.md`, `GD2b.json`; hướng dẫn duyệt (`docs/gd2/GD2b-huong-dan-duyet-theme.md`, controller viết); cập nhật `docs/specs/themes.md` (con trỏ và ngưỡng đã đổi), `docs/specs/recipe-theme.md` mục 5.3 (công thức ba số liệu mới, trạng thái từng số liệu), `docs/specs/color-pipeline.md` mục 7 (dòng WB), `docs/architecture/architecture.md` (crate `edp-theme`), `CLAUDE.md`.

**Ngoài phạm vi:** xem mục 1; không sửa BRD, SRS, Diagrams; không sửa engine (shader); không thêm vào `edp-wasm`.

## 5. Câu hỏi mở và quyết định

1. **`jsonschema` (MIT)** đã cài vào `spikes\.venv` (bản 4.26.0, ngày 2026-11-13, theo duyệt spec này) để kiểm Recipe sinh ra bằng JSON Schema độc lập; không cài gì ngoài venv trên ổ E.
2. Công thức ba số liệu mới và ngưỡng `2⁻¹⁰`, hue ấm 60° là **đề xuất**; chủ dự án duyệt cùng spec và có thể chỉnh sau lần xem đầu.
3. Ngưỡng `mean_luma` của Dreamy Muse chọn theo số đo trên 6 ảnh (3.7); các ngưỡng khác giữ như `themes.md`.
4. Ảnh duyệt: 5 ảnh RAW và 1 ảnh JPG nền trắng đã có (đều của chủ dự án); `themes.md` mục 4 nêu cỡ duyệt chuẩn khoảng 20 ảnh mỗi chủ đề: **chưa đạt** ở GĐ2b (khai báo giới hạn); chủ dự án có thể thêm ảnh bất kỳ lúc nào (chạy lại công cụ).

## 6. Rủi ro và giới hạn

1. **Công thức `mean_hue_warmth` và `clipped_shadows` chưa có tiền lệ trong dự án**; ngưỡng viết sẵn trong `themes.md` (0,6; 0,05; 0,08) chưa kiểm trên ảnh. Có thể chủ đề chạy sai luật (luôn hoặc không bao giờ kích hoạt): báo cáo nêu số liệu và luật kích hoạt để chỉnh.
2. **Bỏ qua `skin_fraction`:** bốn chủ đề (Dreamy Muse, Neutral Muse, Elegant, Warm Film) mất lớp bảo vệ da; chân dung có thể bị giảm bão hòa cam quá tay. Đến khi có nhận diện da (hoặc khi chủ dự án xem ảnh thấy vấn đề), đây là khoảng trống đã khai báo.
3. **Cân bằng trắng tự động chưa có:** ảnh lệch màu nặng vẫn lệch sau khi áp chủ đề (`as_shot`).
4. **Số liệu đo trên ảnh đầy đủ** ở công cụ duyệt (đã điều chỉnh, mục 3.8); chuỗi chính thức (máy chủ) dùng ảnh đầy đủ hay bản xem trước sẽ quyết ở sub-project sau.
5. **Thứ tự quy tắc có ý nghĩa** (quy tắc sau thấy giá trị trước): tác giả chủ đề phải để ý; kiểm tra bằng test.
6. **wasm** đổi kích thước do `Recipe` đổi (ghi số mới); `edp-theme` ngoài `edp-wasm`.
7. **Tham số thẩm mỹ** là đề xuất chưa thử trên ảnh thật (`themes.md` đầu trang); tiêu chí 4 của mục 7 dự kiến cần ít nhất một lần chỉnh (tăng `version` chủ đề).
8. Chỉ ảnh mẫu của dự án; ảnh có người chỉ chủ dự án xem.

## 7. Tiêu chí ra

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; số đo lấy từ lệnh đã chạy.

1. Test đơn vị mục 3.9 điểm 1 và 2 đạt (`edp-theme`, `edp-core`, `edp-analyze`); `cargo test --workspace` (ba biến môi trường) đạt; `edp-theme` build `wasm32`; ghi kích thước wasm mới.
2. Ba số liệu mới khớp tính độc lập bằng numpy (mục 3.9 điểm 3).
3. Chuỗi 5 chủ đề × 6 ảnh: 30 Recipe hợp lệ theo schema và `validate`, render được, báo cáo tỷ lệ kẹp và bảng luật (mục 3.9 điểm 4).
4. **Chủ dự án duyệt bằng mắt** theo `themes.md` mục 4 (da không khó chịu, sản phẩm Studio Professional không đổi hue, không cháy hay đen bệt); trước đó `PENDING_OWNER`; dự kiến có một lần chỉnh tham số.
5. Tài liệu mục 4 cập nhật; `GD2b-results.md` và `GD2b.json` ghi mọi số đo và khai báo (gồm FR-010 mới đạt một phần); BRD, SRS, Diagrams không đổi.

## 8. Việc để sau

Cân bằng trắng tự động; nhận diện da và `skin_fraction` (ảnh hưởng luật bảo vệ da, vùng khuôn mặt cho chuẩn hóa phơi sáng); chủ đề cá nhân (UC-008); xử lý hàng loạt, cảnh báo áp lại và revision (cần máy chủ); ảnh xem trước chủ đề; LUT trong chủ đề; duyệt trên bộ ảnh lớn hơn (khoảng 20 ảnh mỗi chủ đề).
