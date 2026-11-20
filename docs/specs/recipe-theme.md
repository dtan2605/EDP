# Đặc tả Recipe và Theme — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp. JSON Schema nằm ở [recipe.schema.json](recipe.schema.json). Khoảng giá trị và mặc định là **Đề xuất**, sẽ hiệu chỉnh khi có engine thật.

## 1. Mục đích

- **Recipe**: JSON mô tả toàn bộ phép chỉnh của một ảnh. Là nguồn sự thật duy nhất; engine, export, undo/redo đều đọc từ đây.
- **Theme**: mẫu Recipe cộng quy tắc thích ứng theo đặc điểm ảnh. Chạy một lần khi người dùng chọn chủ đề, sinh ra Recipe khởi đầu.
- Slider chỉ sửa trường Recipe. Theme không còn ảnh hưởng gì sau khi đã sinh Recipe (Recipe chỉ ghi `theme.id/version` để truy vết).

## 2. Thứ tự xử lý trong engine

Thứ tự này là một phần của đặc tả, vì đổi thứ tự thì kết quả khác.

| # | Giai đoạn | Trường Recipe | Không gian |
|---|---|---|---|
| 1 | Cân bằng trắng | `base.wb` | linear, trước mọi thứ |
| 2 | Phơi sáng | `base.exposure` | linear |
| 2a | Lớp vùng (GĐ2g: `exposure` và `temp`; GĐ1d6c3c: thêm `saturation`, `vibrance`, `hsl`) | `layers[]` theo thứ tự mảng | linear, sau cân bằng trắng và phơi sáng toàn cục, trước vùng tông |
| 2b | Giảm nhiễu | `detail.denoise` | linear, trước các phép tone |
| 3 | Tone vùng sáng/tối | `tone.highlights/shadows/whites/blacks` | linear → xử lý theo độ sáng |
| 4 | Contrast + đường cong | `tone.contrast`, `tone.curve` | perceptual (xem `color-pipeline.md` mục 5) |
| 4b | Clarity | `detail.clarity` | perceptual, tương phản cục bộ (cần halo khi render theo tile) |
| 5 | Màu | `color.vibrance`, `color.saturation`, `color.hsl` | perceptual |
| 6 | Color grading | `color.grade` | perceptual |
| 7 | LUT 3D | `lut` | display-referred (xem mục 6) |
| 8 | Lớp cục bộ (phần còn lại; GĐ2g làm `exposure` và `temp` ở giai đoạn 2a, GĐ1d6c3c thêm `saturation`, `vibrance`, `hsl` cũng ở giai đoạn 2a; `contrast`, `highlights`, `shadows`, `tint` chưa hỗ trợ) | `layers[]` theo thứ tự mảng | cùng không gian giai đoạn 3–5, trộn theo mask |
| 8b | Làm nét | `detail.sharpen` | áp ở độ phân giải đầu ra, sau khi resize (cần halo khi render theo tile) |
| 9 | Biến đổi đầu ra | (không thuộc Recipe) | sang không gian màu đích |

Lớp cục bộ áp **sau** các điều chỉnh toàn cục, trộn bằng `opacity × mask`. Mask luôn nằm ở độ phân giải tương ứng với ảnh đang render.

Cập nhật GĐ2g (spec `docs/superpowers/specs/2026-11-14-edp-gd2g-subject-layers-design.md` mục 3.3 và D2): từ GĐ2g, lớp vùng **exposure và temp** áp **ngay sau cân bằng trắng và phơi sáng toàn cục, trước vùng tông** (giai đoạn 2a), tuyến tính, tuần tự theo thứ tự mảng; lý do là phép tuyến tính sau LUT là sai. Trộn bằng `opacity × mặt nạ lấy mẫu song tuyến tính`. Chi tiết trong `docs/gd2/GD2g-results.md`.

Cập nhật GĐ2g (docs/gd2/GD2g-results.md):
- `Recipe.layers` đã cài trong `edp-core` (kiểm khoảng, kẹp, tối đa 16 lớp, không xuất khi rỗng).
- Engine hỗ trợ `adjust.exposure`, `adjust.temp` và (từ GĐ1d6c3c) `adjust.saturation`, `adjust.vibrance`, `adjust.hsl` (8 dải × hue, sat, lum). **Màu theo vùng: mỗi phép màu nhân độ mạnh với trọng số lớp `w = opacity × mặt nạ`** (`apply_saturation(lab, w·s)`, `apply_vibrance(lab, w·v)`, `apply_hsl` với mọi giá trị dải nhân `w`), chuyển Oklab rồi ngược lại, theo thứ tự saturation, vibrance, HSL, ngay sau `temp` và `exposure` của lớp (nên chạy **trước** vùng tông, contrast, đường cong và phép màu toàn cục); `w = 0` không đổi gì, `w = 1` đúng bằng phép toàn cục. Thanh còn lại (`contrast`, `highlights`, `shadows`, `tint`) báo `LAYER_ADJUST_UNSUPPORTED`; `mask.invert` được hỗ trợ. **Từ GĐ1d6c3b** `mask.feather` và `mask.expand` cùng nét cọ `mask.strokes` do `edp_core::mask_resolve` dựng ở phía trước engine (mục dưới), nên `LAYER_MASK_OPTION_UNSUPPORTED` không còn phát sinh.
- Khóa mặt nạ: `skin`, `background`, `person` (cho `subject`), hoặc `ref`; **lớp có chỉnh sửa mặt nạ (GĐ1d6c3b) dùng khóa `layer:<id>`**. Thiếu mặt nạ báo `LAYER_MASK_MISSING: <id>`.
- `temp` ±100 = ±60 mired (0,6 mired mỗi đơn vị); dương là ấm.
- Mục `subject` của Theme: xem `docs/specs/themes.md` (đọc từ `themes/<id>/theme.json`).
- `ThemeResult.masks` và `ThemeResult.subject`: mặt nạ là dữ liệu của nơi gọi; engine không tự sinh mặt nạ.

## 3. Ngữ nghĩa trường

| Trường | Khoảng | Mặc định | Ý nghĩa |
|---|---|---|---|
| `base.exposure` | −5…+5 | 0 | Đơn vị stop; nhân linear `2^ev` |
| `base.wb.mode` | `as_shot` / `auto` / `manual` | `as_shot` | `auto` dùng ước lượng của `edp-analyze` |
| `base.wb.kelvin` | 2000…50000 | — | Khi `manual` hoặc `auto` (với `auto` là giá trị do `edp-analyze` ước lượng; người dùng kéo thanh vẫn sửa được) |
| `base.wb.tint` | −150…+150 | 0 | Xanh lá ↔ magenta |
| `tone.*` (contrast, highlights, shadows, whites, blacks) | −100…+100 | 0 | Slider chuẩn hóa; công thức nằm trong shader, ghi ở `color-pipeline.md` |
| `tone.curve.points` | 2–32 điểm (x,y)∈[0,1] | đường chéo | Nội suy monotone cubic |
| `color.vibrance`, `color.saturation` | −100…+100 | 0 | Vibrance bảo vệ màu đã bão hòa và vùng da |
| `color.hsl.<dải>.{hue,sat,lum}` | −100…+100 | 0 | 8 dải: đỏ, cam, vàng, lục, aqua, lam, tím, magenta |
| `color.grade.<vùng>` | hue 0…360, sat 0…100, lum −100…+100 | 0 | Bánh xe shadows/midtones/highlights |
| `color.grade.blending`, `balance` | 0…100, −100…+100 | 50, 0 | Độ chồng lấn và dịch ranh giới vùng |
| `lut.id`, `lut.intensity` | id, 0…100 | —, 100 | Trộn tuyến tính giữa ảnh trước và sau LUT |
| `detail.sharpen.amount/radius/masking` | 0…150 / 0,5…3 px / 0…100 | 0 / 1,0 / 0 | Làm nét; `masking` chỉ làm nét vùng có cạnh |
| `detail.clarity` | −100…+100 | 0 | Tương phản cục bộ vùng tông giữa |
| `detail.denoise.luma/chroma` | 0…100 | 0 | Giảm nhiễu độ sáng và màu |
| `layers[].mask.type` | `skin`/`background`/`subject`/`brush` | — | Nguồn mask: AI (da, nền, người) hoặc vùng tự vẽ `brush` (mặt nạ gốc rỗng) |
| `layers[].mask.ref` | id | — | **Không dùng** từ GĐ1d6c3b (nét cọ nằm trong Recipe, không có mask lưu ở máy chủ) |
| `layers[].mask.strokes[]` | tối đa 200 nét mỗi lớp, 20000 điểm mỗi Recipe | rỗng (không xuất) | Nét cọ theo thứ tự: `mode` `add`/`erase`, `radius` 5…2500 (phần mười nghìn cạnh dài ảnh), `hardness` 0…100 (mặc định 50), `snap` 0…100 (mặc định 0, không xuất khi 0; **cọ thông minh**, GĐ1d6c3b2: 1…100 là độ nhạy khi cắt nét theo biên vật thể), `pts` số nguyên 0…10000 xen kẽ x, y (phần mười nghìn mỗi chiều; chẵn, 2…2000 giá trị) |
| `layers[].mask.feather/expand/invert` | 0…100 / −50…+50 / bool | 0/0/false | Tinh chỉnh biên. **Định nghĩa từ GĐ1d6c3b:** toàn thang (Feather 100, Expand ±50) bằng 5% cạnh dài của lưới mặt nạ; Feather là làm mờ gần Gaussian (3 lượt box blur), Expand dương giãn nở và âm co xám bằng đĩa; `invert` do engine áp |
| `layers[].opacity` | 0…100 | 100 | |
| `layers[].adjust.*` | như trên (không có curve, grade, lut) | 0 | Tập con có chủ đích để tránh chồng chéo phức tạp |

Giới hạn: tối đa 16 lớp (Đề xuất, theo schema).

## 4. Quy tắc validate

1. Recipe phải qua JSON Schema. `additionalProperties: false` ở mọi cấp, trường lạ bị từ chối.
2. Trường vắng mặt = giá trị mặc định ở bảng mục 3 (cho phép Recipe thưa).
3. `tone.curve.points` phải tăng chặt theo x, có điểm đầu x=0 và cuối x=1, ngược lại từ chối.
4. (Đã thay ở GĐ1d6c3b) Mặt nạ vùng tự vẽ nằm ngay trong `layers[].mask.strokes`, không có `ref`. Vượt giới hạn nét hoặc điểm là lỗi `RECIPE_INVALID` (không kẹp âm thầm); `radius`, `hardness`, `snap` và giá trị điểm ngoài khoảng thì bị kẹp và báo `clamped`.
5. Server từ chối Recipe tham chiếu `lut.id` hoặc `mask.ref` không tồn tại (mã `RECIPE_INVALID_REF`).

## 5. Theme

### 5.1 Định dạng

```json
{
  "id": "film-warm",
  "version": 1,
  "name": { "vi": "Film ấm", "en": "Warm film" },
  "base_recipe": { "version": 1, "tone": { "contrast": 12 }, "color": { "vibrance": 8 }, "lut": { "id": "film-warm-33", "intensity": 70 } },
  "normalize": { "exposure": "auto", "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    {
      "id": "limit-warmth-if-already-warm",
      "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 },
      "then": { "scale": { "path": "lut.intensity", "factor": 0.6 } }
    },
    {
      "id": "protect-skin",
      "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 },
      "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -15, "max": 10 } }
    }
  ],
  "preview": "film-warm.jpg"
}
```

Ví dụ minh họa cấu trúc; giá trị là Đề xuất, không phải bộ Theme thực.

### 5.2 Quy trình áp Theme

1. **Chuẩn hóa**: `edp-analyze` tính phơi sáng và WB theo `normalize`, ghi vào `base`; sau đó cộng `normalize.exposure_offset` (EV, mặc định 0) vào `base.exposure`. Theme không nên đặt `base.exposure` trong `base_recipe`, vì sẽ ghi đè kết quả chuẩn hóa. Bộ chủ đề ban đầu: `docs/specs/themes.md`.
2. **Khởi tạo**: sao chép `base_recipe`, hợp nhất đè lên `base` đã chuẩn hóa.
3. **Quy tắc thích ứng**: duyệt `rules` theo thứ tự mảng; mỗi quy tắc đánh giá `when` trên số liệu ảnh; nếu đúng thì áp `then`.
4. **Kẹp giá trị**: kết quả luôn được kẹp về khoảng của schema.
5. Ghi `theme.id/version` vào Recipe.

### 5.3 Ngôn ngữ điều kiện (cố ý tối thiểu)

- `when`: một so sánh `{metric, op, value}` với `op` ∈ `>`, `>=`, `<`, `<=`, `==`. Cho phép `all`/`any` chứa danh sách so sánh. Không có vòng lặp hay biến tự do.
- `then`: một trong `set` (gán đường dẫn), `add`, `scale`, `clamp` trên đường dẫn Recipe.
- Số liệu (`metric`) có tên cố định do `edp-analyze` cung cấp:

| Metric | Ý nghĩa |
|---|---|
| `mean_luma`, `luma_p05`, `luma_p95` | Phân bố độ sáng (0–1) |
| `clipped_highlights`, `clipped_shadows` | Tỷ lệ pixel cháy/đen |
| `mean_hue_warmth` | Mức ngả ấm của ảnh (0–1) |
| `mean_saturation` | Độ bão hòa trung bình |
| `skin_fraction` | Tỷ lệ diện tích da ước lượng (GĐ2d: model phân đoạn qua `edp-mask`; vắng khi nơi gọi không cung cấp, khi đó quy tắc dùng nó bị bỏ qua) |
| `dominant_hue` | Màu chủ đạo (độ) |

Cập nhật GĐ2a (`docs/gd2/GD2a-results.md`): `mean_luma`, `luma_p05`, `luma_p95` và `clipped_highlights` do `edp-analyze` tính theo **luma tuyến tính Rec.2020** (Y = 0,2627 R + 0,6780 G + 0,0593 B) trên ảnh **sau** chuẩn hóa phơi sáng; `clipped_highlights` là tỷ lệ pixel có `max(R,G,B) > 1,0` sau chuẩn hóa. Các ngưỡng trong `docs/specs/themes.md` (ví dụ `mean_luma > 0,55`) được viết khi chưa có số đo và phải chỉnh lại theo luma tuyến tính khi áp Theme. Các metric còn lại trong bảng chưa cài.

Cập nhật GĐ2b (docs/gd2/GD2b-results.md):
- `clipped_shadows`: tỷ lệ pixel có `max(R,G,B)` tuyến tính sau nhân `2^EV` dưới 2^-10 (toàn ảnh).
- `mean_saturation`: trung bình chroma Oklab, mẫu mỗi 4 pixel theo cả hai chiều (pixel có `x % 4 == 0` và `y % 4 == 0`).
- `mean_hue_warmth`: tỷ lệ chroma có trọng số ở nửa mặt phẳng hue ấm quanh 60° (0 đến 1); 0,5 nếu trung bình chroma dưới 1e-3 (ảnh gần như không có màu).
- Trạng thái: `clipped_shadows`, `mean_saturation`, `mean_hue_warmth` đã cài trong `edp-analyze` (`image_metrics`), khớp numpy. `skin_fraction` và `dominant_hue` đọc được nhưng **chưa tính**: quy tắc dùng chúng bị bỏ qua và ghi lại (`themes.md`, GĐ2b); bốn chủ đề mất lớp bảo vệ da đến khi có mask da.
- Crate `edp-theme` (CPU thuần, build được wasm32; phụ thuộc `edp-core`, `edp-analyze`; chưa có trong `edp-wasm`): `auto_edit` (chuẩn hóa, khởi tạo từ `base_recipe`, áp `rules`, kẹp, ghi `theme.id/version`), `apply_theme`, `builtin_themes`. Năm chủ đề là dữ liệu `themes/<id>/theme.json`.
- Điều chỉnh: Recipe không còn xuất khóa `lut` và `tone.curve` khi vắng mặt (trước đây xuất `null`, không hợp lệ theo schema); thêm `Recipe::clamp_to_ranges` để kẹp giá trị về khoảng của schema.

Cập nhật GĐ2c (docs/gd2/GD2c-results.md):
- `Analysis.wb` kiểu `WbEstimate` gồm `applied`, `clamped`, `reason` (`Applied`, `TooFewNeutrals`, `WithinDeadZone`, `SolveFailed`), `kelvin`, `tint`, `raw_kelvin`, `raw_tint`, `cast_mired`, `neutral_count`, `neutral_fraction`.
- Quy tắc `when/then` chưa đọc số liệu cân bằng trắng.
- `apply_theme` ghi `base.wb = {mode: auto, kelvin, tint}` khi `normalize.wb` là `auto` và `applied`; ngược lại giữ `as_shot` kèm ghi chú lý do.
- Engine coi `auto` như `manual` theo `kelvin` và `tint` đã lưu.

Cập nhật GĐ2d (docs/gd2/GD2d-results.md):
- `Analysis.skin_fraction: Option<f64>`, do `edp-mask` tính và nơi gọi điền qua `auto_edit_with_skin` (`analyze` và `auto_edit` luôn để `None`).
- Số liệu vắng xét theo từng ảnh (quy tắc dùng số liệu vắng bị bỏ qua và ghi lại như GĐ2b).
- `dominant_hue` vẫn chưa có.
- EV truyền cho hàm tính là EV chuẩn hóa (chưa cộng `exposure_offset`).
- Luật `protect-skin` chạy khi `skin_fraction > 0,05`.

Cập nhật GĐ2f (docs/gd2/GD2f-results.md):
- Mặc định `NormalizeParams` đổi thành `max_abs_ev` 2,0 và `clip_limit` 0,15 (trước đó 4,0 và 0,05).
- Các số liệu `mean_luma`, `luma_p05`, `luma_p95`, `clipped_highlights` vẫn tính sau chuẩn hóa phơi sáng, nên ngưỡng luật tông là theo luma sau chuẩn hóa.
- Năm chủ đề `version` 2 với ba luật tông (`docs/specs/themes.md`).

Lý do giữ DSL nhỏ: Theme là dữ liệu do con người viết và đánh giá được bằng mắt; không cần Turing-complete. Thêm metric mới là thay đổi ở `edp-analyze`, ghi vào bảng trên.

### 5.4 Thêm Theme mới

1. Tạo thư mục Theme gồm `theme.json`, file LUT `.cube` (nếu có) và ảnh preview.
2. Chạy bộ kiểm tra: schema Theme hợp lệ, Recipe sinh ra hợp lệ trên bộ ảnh mẫu, không có giá trị bị kẹp bất thường (cảnh báo nếu kẹp quá 20% số ảnh mẫu).
3. Duyệt bằng mắt trên bộ ảnh mẫu đa dạng (da sáng/tối, ngoài trời, trong nhà, ngược sáng). Người duyệt Theme: xem câu hỏi mở trong SRS.

### 5.5 Chủ đề cá nhân (DEC-024, UC-008)

- Mọi người dùng lưu được Recipe hiện tại thành chủ đề cá nhân bằng thao tác "Lưu thành chủ đề của tôi".
- Chủ đề cá nhân chỉ gồm `base_recipe` lấy từ phần **toàn cục** của Recipe (`tone`, `color`, `detail`, và `lut` nếu dùng LUT có sẵn). Không chứa `layers`, vì mặt nạ gắn với từng ảnh cụ thể. Không chứa `base.exposure` và `base.wb` của ảnh, vì đó là kết quả chuẩn hóa riêng cho ảnh đó.
- Người dùng không viết `rules`; hệ thống gán `normalize` mặc định (`exposure: auto`, `wb: auto`, `exposure_offset: 0`) và không có quy tắc thích ứng. Nếu người dùng cần quy tắc thích ứng, nhờ quản trị tạo chủ đề có sẵn.
- Chủ đề cá nhân chỉ chủ sở hữu thấy và dùng (BR-007). Việc tải LUT tự do lên chưa nằm trong phạm vi (ASM-012); chủ đề cá nhân chỉ tham chiếu LUT có sẵn.
- Chủ đề cá nhân qua cùng JSON Schema Theme và Recipe như chủ đề có sẵn.

## 6. Quy ước LUT

- Định dạng `.cube` 3D, kích thước đề xuất 33³, miền [0,1].
- LUT nhận đầu vào **display-referred, mã hóa sRGB** (sau giai đoạn 1–6), trả về cùng không gian. Đây là quy ước phổ biến của LUT tone màu để dùng được cả trong Photoshop/Affinity (xem `export-spec.md`).
- Nội suy: tetrahedral trong shader.
- Intensity trộn tuyến tính trong không gian đó.

## 7. Phiên bản hóa và migrate

- `version` là số nguyên trong Recipe. Server lưu mọi Recipe kèm version schema khi ghi.
- Khi nâng schema (v2…), thêm hàm `migrate_vN_to_vN+1` thuần, có test với Recipe mẫu từng version. Đọc Recipe cũ luôn migrate lên bản mới nhất trước khi render.
- Không bao giờ sửa ngữ nghĩa trường đang dùng mà không tăng version.
- Theme có `version` riêng; Recipe đã sinh không đổi khi Theme cập nhật.

## 8. Quan hệ với các tài liệu khác

- Công thức shader và không gian màu: `docs/specs/color-pipeline.md`.
- Bảng ánh xạ sang XMP: `docs/specs/export-spec.md`.
- Lưu trữ Recipe, lịch sử và mask: `docs/data/data-model.md`.
- Giao diện slider: `docs/ux/ui-ux.md`.

## 3b. Mặt nạ cuối của lớp vùng (GĐ1d6c3b)

Spec `docs/superpowers/specs/2026-11-19-edp-gd1d6c3b-brush-design.md` mục 4. `edp_core::mask_resolve::resolve_layer_masks(recipe, base, width, height)` dựng, cho mỗi lớp **bật** có chỉnh sửa mặt nạ (`type: brush`, hoặc có `strokes`, hoặc `expand` ≠ 0, hoặc `feather` ≠ 0), một mặt nạ ở khóa `layer:<id>` trên **lưới cố định cạnh dài 1024** theo tỷ lệ ảnh gốc (`width × height`): (1) mặt nạ gốc lấy mẫu song tuyến tính từ mặt nạ AI, hoặc 0 cho `brush`; (2) từng nét theo thứ tự (`add`: `max(m, a)`; `erase`: `m × (1 − a)`; độ phủ `a` theo khoảng cách đến đường gấp khúc, giảm mịn từ `R − w` đến `R` với `w = max(R × (1 − hardness), 1)` ô); (3) Expand; (4) Feather. `invert` và `opacity` do engine áp. Chỉ dùng `+ − × /`, so sánh và `sqrt` nên WASM và native cho cùng kết quả. Dùng chung ở `edp-wasm::Editor`, `edp-api` (xem trước) và `edp-auto render` (xuất file). Mô hình mặt nạ AI chỉ cần khi có lớp bật thuộc loại AI.

**Cọ thông minh (GĐ1d6c3b2).** Spec `docs/superpowers/specs/2026-11-19-edp-gd1d6c3b2-smart-brush-design.md`, spike S-11. `resolve_layer_masks(recipe, base, guide, width, height)` có thêm tham số `guide: Option<&Guide>`; nét có `snap > 0` cần `Guide`, thiếu hoặc sai kích thước lưới thì lỗi `LAYER_GUIDE_MISSING: <id>`. `Guide` là lưới 1024 của mặt nạ cuối, mỗi ô 3 đặc trưng `100 × sqrt(clamp(v, 0, 1))` với `v` là kênh tuyến tính trung bình theo diện tích của ảnh nguồn (proxy ở Editor và xem trước, ảnh nguyên độ phân giải ở xuất file). Một nét thông minh: dấu cọ `F = {độ phủ > 0}`; hạt giống tiền cảnh = ô cách đường gấp khúc ≤ `max(0,2·R, 1,5)` ô, hạt giống nền = vòng viền 1 ô ngoài `F`; khoảng cách trắc địa nhiều nguồn (Dijkstra, 4 láng giềng, chi phí cạnh `‖Δ đặc trưng‖ + 0,05`, trong miền `F` cộng vòng viền) `d_fg` và `d_bg`; ô thuộc vật thể nếu `d_fg ≤ d_bg + δ` với `δ = 4 + 44·(1 − t)²`, `t = (snap − 1)/99`; làm mịn `[1 2 1]/4` hai chiều; độ phủ cuối = độ phủ × mặt nạ vật thể (`add`: max, `erase`: nhân `1 − độ phủ`). `snap = 0` giữ phép cũ từng bit. Bộ đệm theo băm nét trong `Guide`.
