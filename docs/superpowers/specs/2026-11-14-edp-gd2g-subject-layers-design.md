# GĐ2g — Lớp vùng trong engine và chỉnh tự động theo da, nền: thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-14 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-14: "duyệt"), gồm D3 (bỏ `saturation`).** Thiết kế tổng thể đã được chủ dự án duyệt khi brainstorm (2026-11-14: chọn "Lớp vùng trong engine, tự động cho da và nền", "Tự tính theo độ sáng da thật", "Tối nhẹ nền khi có người, mức theo chủ đề", "Duyệt, viết spec"). Spec này thu hẹp một điểm so với thiết kế đã duyệt (mục 5, D3: bỏ `saturation`). |
| Thuộc | GĐ2 (tự động chỉnh) và nền của GĐ3 (chỉnh vùng): cài đúng phần lõi của lớp vùng trong Recipe và engine |
| Dựa trên | UC-006, FR-018, FR-019, FR-020 (`docs/srs/srs.md`, đã duyệt, không đổi); FR-010; `docs/specs/recipe-theme.md` mục 2 và 3 (`layers[]`); `docs/specs/recipe.schema.json` (`layer`, `layerAdjust`); `docs/ml/mask-ai.md`; `docs/gd2/GD2f-results.md` (mục Việc còn mở: bốn ảnh `nef`, `x04`, `x07`, `x30`); `docs/gd2/GD2d-results.md` (model da); `docs/gd2/GD2c-results.md` (cân bằng trắng tự động) |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và phạm vi

**Vấn đề.** Ở GĐ2f chủ dự án chốt biến thể E nhưng nêu bốn ảnh còn vấn đề mà tham số toàn ảnh không sửa được (số đo `ev_sweep`, `docs/gd2/GD2f-results.md`):
- `nef`: da vẫn đen, ảnh tối (EV bị cắt ở +2, độ sáng trung bình 0,128);
- `x07`: muốn da trắng hơn, nền giữ tông vàng nắng (cân bằng trắng tự động đã áp lệch 43,8 mired, 5060 K, nên nền mất tông nắng);
- `x30`: muốn người sáng hơn, nền tối đi (model chỉ thấy 0,3% là da, `skin_fraction` 0,003);
- `x04` (nén vùng sáng mềm) **không** thuộc GĐ2g.

**Mục tiêu.** Cài lớp vùng (`layers[]`) cho Recipe và engine, rồi cho auto-edit tự thêm hai lớp khi ảnh có người: lớp **da** (nâng hoặc hạ để độ sáng da đạt mức đích do chủ đề đặt, tùy chọn sửa nhiệt độ màu riêng cho da) và lớp **nền** (hạ nhẹ). Đây cũng là móng của GĐ3 (chỉnh vùng bằng tay, FR-019, FR-020).

**Trong phạm vi**
1. `edp-core`: `Recipe.layers[]` đọc, ghi, kẹp, kiểm theo schema; kiểu `Mask`.
2. `edp-engine`: lớp vùng trong compute pass hợp nhất (mặt nạ là texture nhỏ, lấy mẫu song tuyến tính tự viết trong WGSL), tham chiếu CPU f64, tile, halo, đích màu; chỉ `adjust.exposure` và `adjust.temp`.
3. `edp-mask`: xuất mặt nạ mềm (xác suất) cho **da** và **người** (mọi lớp trừ nền); mặt nạ **nền** = 1 − người.
4. `edp-analyze`: số liệu `skin_luma` và `person_fraction` (CPU thuần, có thể build wasm32).
5. `edp-theme`: mục `subject` trong `theme.json` (dữ liệu, không thêm vào DSL `when/then`), hàm `auto_edit_with_subject`; 5 chủ đề nhận giá trị đề xuất; `version` lên 3.
6. `edp-auto`: truyền mặt nạ vào render (ảnh đầy đủ và bản xem trước).
7. Spike S-7: đo `person_fraction` và chất lượng mặt nạ mềm trên 42 ảnh, riêng `x30`, **trước** khi chốt ngưỡng.
8. Công cụ duyệt cũ và mới, tài liệu, CLAUDE.md.

**Ngoài phạm vi (việc để sau, mục 8):** giao diện cọ và tinh chỉnh biên (FR-019); các thanh khác của `layerAdjust` (`contrast`, `highlights`, `shadows`, `tint`, `vibrance`, `saturation`, `hsl`); mặt nạ chủ thể không phải người; guided filter làm mịn mép; nén vùng sáng mềm cho `x04`; sinh mặt nạ trong trình duyệt (engine nhận mặt nạ nên wasm dùng được, nhưng `edp-mask` chỉ native); lưu mặt nạ ở máy chủ (`mask.ref`, `RECIPE_INVALID_REF`: cần nền máy chủ).

## 2. Dữ kiện đã có (controller, 2026-11-14)

- `docs/specs/recipe-theme.md` mục 2: lớp cục bộ áp **sau** các điều chỉnh toàn cục, trộn bằng `opacity × mask`; mask nằm ở độ phân giải của ảnh đang render; tối đa 16 lớp; `layers[].adjust` là tập con có chủ đích.
- Schema `layer`: `id`, `name`, `enabled`, `opacity` 0..100, `mask {type: skin|background|subject|brush, ref, feather 0..100, expand −50..50, invert}`, `adjust` (`layerAdjust`: `exposure` −5..5, `contrast`, `highlights`, `shadows`, `temp`, `tint`, `vibrance`, `saturation` ±100, `hsl`). `edp-core::Recipe` hiện **bỏ qua** `layers` (`crates/edp-core/src/recipe.rs` đầu tệp).
- `edp-mask`: `INPUT_SIZE` 256, `CLASSES` 6, `SKIN_CLASSES` = [2, 3] (MediaPipe Multiclass: 0 nền, 1 tóc, 2 da thân, 3 da mặt, 4 quần áo, 5 khác); `estimate` hiện chỉ giữ lớp argmax (`class_map`); tensor đầu ra `[1, 256, 256, 6]` (`crates/edp-mask/src/lib.rs`). **Chưa kiểm** đầu ra là xác suất (tổng 1) hay logit: việc của spike S-7.
- Engine: một compute pass hợp nhất mỗi tile; thứ tự pixel: cân bằng trắng (`P.wb0`), phơi sáng (`exp2(P.exposure)`), vùng tông, contrast và đường cong, clarity, phép màu, gamut mapping, LUT; khi có khử nhiễu hoặc clarity thì chia lượt (bước "pre" lặp cân bằng trắng và phơi sáng). Shader sinh theo `OpSig`.
- Số đo của ba ảnh trong lần chạy 42 ảnh `neutral-muse` (`target\review\g2f\run42`): `x07` EV +1,39, `skin_fraction` 0,074, cân bằng trắng áp (5060 K, tint −8,1, cast 43,8 mired); `x30` EV +2,00, `skin_fraction` 0,003, cân bằng trắng áp (5500 K, tint −23,5); `x04` EV +2,00, `skin_fraction` 0,009.
- `WbEstimate.cast_mired = 1e6/kelvin − 1e6/6500`: dương là nguồn ấm (ảnh ám cam), nên sửa là làm lạnh; kẹp ±60 mired (GĐ2c).
- Mặc định `DecodeOptions` = `Rebuild(7)`; `edp-auto` chỉ NVIDIA Vulkan; ảnh gọi bằng mã `xNN` (CLAUDE.md quy tắc 9, spec GĐ2d D7).

## 3. Thiết kế

### 3.1 Mặt nạ mềm (`edp-mask`)

- Thêm `SubjectMasks { skin: Mask, person: Mask }` (kiểu `Mask` ở `edp-core`, mục 3.2) và `SkinModel::estimate_masks(img, ev) -> Result<(SkinEstimate, SubjectMasks), MaskError>`. `estimate` giữ nguyên hành vi và kết quả (test GĐ2d không đổi).
- `skin[i]` = p(lớp 2) + p(lớp 3); `person[i]` = 1 − p(lớp 0), với p là xác suất của ô i (nếu đầu ra là logit thì áp softmax tất định theo từng ô; quyết định theo kết quả S-7). Kẹp vào [0, 1].
- Mặt nạ giữ độ phân giải 256 × 256 (không phóng lên ở bước này); phóng lên khi render nhờ lấy mẫu song tuyến tính (mục 3.3), nên mép tự mềm. Đây là thay thế hợp lý cho guided filter ở GĐ2g; chất lượng mép do chủ dự án duyệt.
- `skin_fraction` (số liệu cũ, ngưỡng 0,05 của luật `protect-skin`) **không đổi**.

### 3.2 Kiểu `Mask` và `Recipe.layers` (`edp-core`)

- `Mask { width: u32, height: u32, data: Vec<f32> }`, giá trị [0, 1], hàng trước; `Mask::new` kiểm kích thước và giá trị hữu hạn.
- `Recipe.layers: Vec<Layer>` (mặc định rỗng; **không xuất `layers` khi rỗng** để Recipe cũ giữ nguyên JSON). `Layer { id, name?, enabled (mặc định true), opacity (0..100, mặc định 100), mask: LayerMask { type: MaskType {Skin, Background, Subject, Brush}, reference: Option<String> (JSON `ref`), feather, expand, invert }, adjust: LayerAdjust }`.
- `LayerAdjust` đủ trường như schema (để đọc và ghi lại không mất dữ liệu), nhưng **engine chỉ hỗ trợ `exposure` và `temp`**: `Recipe::validate` (hoặc hàm kiểm của engine khi chuẩn bị render) trả lỗi `LAYER_ADJUST_UNSUPPORTED: <trường>` nếu lớp bật (`enabled`) có trường khác 0. `feather`, `expand` ≠ 0 và `invert` ≠ false cũng báo `LAYER_MASK_OPTION_UNSUPPORTED` ở GĐ2g (FR-019 thuộc GĐ3); `invert` thì **hỗ trợ** vì rẻ (1 − m).
- Giới hạn: tối đa 16 lớp; `clamp_to_ranges` kẹp `opacity`, `exposure`, `temp` theo schema và báo qua `ClampedField` như các trường khác.
- Khóa mặt nạ lúc render: lớp `Skin` dùng mặt nạ tên `skin`, lớp `Background` dùng `background`, lớp `Subject` dùng `person`; lớp `Brush` hoặc có `ref` dùng mặt nạ có tên đúng `ref` (cho GĐ3). Thiếu mặt nạ cho một lớp bật: lỗi `LAYER_MASK_MISSING: <id>` (không im lặng bỏ qua). Mặt nạ do nơi gọi truyền vào (`LayerMasks`, mục 3.3); engine không tự sinh.

### 3.3 Engine (`edp-engine`)

- API mới, **không đổi API cũ**: `render_with_masks`, `render_tiled_with_masks` (và bản tham chiếu CPU) nhận thêm `&LayerMasks` (`HashMap<String, Mask>`); các hàm cũ gọi bản mới với mặt nạ rỗng. Recipe không có lớp bật thì **đầu ra giống từng bit** như trước (tiêu chí 2).
- **Vị trí trong pipeline (quyết định D2):** lớp áp ngay sau cân bằng trắng toàn cục và phơi sáng, **trước** vùng tông, contrast, màu, gamut mapping và LUT (tức là "chỉnh phơi sáng và nhiệt độ theo vùng" nằm ở đầu chuỗi, như chỉnh phơi sáng cục bộ của các phần mềm chỉnh ảnh). Vì sao: `exposure` và `temp` là phép tuyến tính; đặt sau LUT (display-referred) là sai; đặt ở đầu thì các bước tông phía sau (nén `highlights`, `whites`, contrast) tự xử lý vùng da vừa sáng lên. Điều này đổi câu "áp sau các điều chỉnh toàn cục" của `recipe-theme.md` mục 2: sửa tài liệu đó ở task tài liệu (đó là tài liệu đề xuất của trợ lý, SRC-004, không phải baseline).
- Với mỗi pixel: `w_i = opacity_i/100 × enabled_i × m_i(x, y)`, trong đó `m_i` là lấy mẫu song tuyến tính của mặt nạ lớp i tại tọa độ **toàn ảnh** `u = (x + 0,5)/W`, `v = (y + 0,5)/H` (W, H của ảnh đang render, đã resize nếu có `scale`; tâm texel theo quy ước thường: `fx = u·mw − 0,5`, kẹp biên). Bốn texel đọc bằng `textureLoad` rồi lerp bằng f32 trong WGSL, **không** dùng bộ lấy mẫu phần cứng (để tham chiếu CPU tái tạo được đến sai số làm tròn f32). `exposure`: `rgb *= exp2(Σ w_i·ev_i)`. `temp`: ma trận 3 × 3 theo lớp (CPU tính sẵn, mục dưới) trộn `rgb = rgb + w_i·(M_i − I)·rgb`; các lớp áp theo thứ tự mảng.
- `temp` (slider −100..100): dịch `0,6 × temp` mired quanh điểm đối chiếu; **dương = ấm hơn**, âm = lạnh hơn; hệ số 0,6 chọn để ±100 bằng đúng trần ±60 mired của cân bằng trắng tự động (GĐ2c). `M_i` là ma trận chuyển thích nghi màu của mô hình cân bằng trắng đang dùng (cùng đường tính với `base.wb`) cho độ dịch đó; cách dựng chính xác chốt ở plan sau khi đọc `reference/wb`, kèm test: slider 0 → `M = I`; ±100 khớp ma trận `base.wb` kelvin tương ứng.
- Mặt nạ vào GPU: một `texture_2d_array<f32>` (R32Float, `textureLoad` không cần lọc nên không cần `FLOAT32_FILTERABLE`), mọi mặt nạ của một lần render phải cùng kích thước (khác kích thước thì engine phóng về kích thước lớn nhất bằng cùng phép song tuyến tính trên CPU; GĐ2g thực tế chỉ có 256 × 256). Uniform `layers[16]` (số lớp, EV, ma trận, opacity). `OpSig` thêm cờ `layers` để shader không có lớp thì **không chứa mã lớp** (golden cũ không đổi).
- Bước "pre" của khử nhiễu và clarity (lặp cân bằng trắng và phơi sáng) phải gọi cùng đoạn lớp, nếu không NLM và clarity thấy ảnh khác bản cuối; có test so khớp.
- Tile và halo: tọa độ mặt nạ theo toàn ảnh nên mỗi tile lấy mẫu đúng chỗ; tile phải giống từng bit với render nguyên ảnh (như các GĐ trước).
- Chrome và Edge: shader mới chạy trên WebGPU; chạy lại bộ so khớp như GĐ1b3b (ca có lớp thêm vào). Không bắt buộc đạt 5 backend nếu trình duyệt không chạy được; ghi rõ trong kết quả như các GĐ trước.

### 3.4 Số liệu mới (`edp-analyze`)

- `skin_luma(img, ev, &Mask) -> Option<SkinLuma { median, count }>`: duyệt mọi pixel ảnh đầy đủ (hoặc lấy mẫu mỗi 4 pixel như `estimate_wb`, chốt ở plan), trọng số = giá trị mặt nạ da lấy mẫu song tuyến tính; lấy **trung vị có trọng số** của luma tuyến tính Rec.2020 sau nhân `2^ev` (cùng ev chuẩn hóa), chỉ trên pixel có mặt nạ da ≥ 0,5; `None` khi số pixel dưới `SKIN_MIN_PIXELS` (đề xuất 0,25% diện tích ảnh). Histogram số nguyên, một luồng, tất định, giống phong cách `analyze`.
- `person_fraction(&Mask) -> f64`: trung bình giá trị mặt nạ người (diện tích người theo xác suất).
- `Analysis` thêm `skin_luma: Option<f64>`, `person_fraction: Option<f64>` (`None` khi nơi gọi không cung cấp mặt nạ), cùng kiểu với `skin_fraction`. Độ sáng đo **sau chuẩn hóa phơi sáng và trước vùng tông** (cùng nơi lớp áp, mục 3.3); các phép tông phía sau không tính vào mức đích (giới hạn đã biết, mục 6).
- Kiểm chứng độc lập: `tools/mask/subject_reference.py` (numpy) tính lại `skin_luma` và `person_fraction` từ cùng mặt nạ đã lưu `.f32`, so khớp với Rust.

### 3.5 Theme: mục `subject` (`edp-theme`)

`theme.json` thêm trường tùy chọn `subject` (vắng mặt = không thêm lớp, chủ đề cũ giữ nguyên hành vi). `deny_unknown_fields` vẫn áp.

```json
"subject": {
  "min_person_fraction": 0.05,
  "skin_target_luma": 0.28,
  "skin_ev_range": [-0.3, 1.5],
  "background_ev": -0.3,
  "skin_wb": "skin_only"
}
```

- `min_person_fraction`: chỉ thêm lớp khi `person_fraction` ≥ giá trị này (ngưỡng chốt sau S-7).
- `skin_target_luma`: mức đích của `skin_luma`. Lớp da: `exposure = clamp(log2(skin_target_luma / skin_luma), lo, hi)` theo `skin_ev_range`; bỏ lớp nếu `|exposure| < 0,05` hoặc `skin_luma` là `None`. Mặt nạ lớp da = `skin`.
- `background_ev` (≤ 0): EV của lớp nền (mặt nạ `background`); bỏ lớp nếu bằng 0.
- `skin_wb`: `global` (hành vi hiện tại) hoặc `skin_only`: khi `analysis.wb.applied` thì `base.wb` giữ `as_shot` (ghi chú vào `notes`) và lớp da nhận `temp = clamp(−cast_mired / 0,6, −100, 100)` (làm lạnh da bằng đúng phần ấm mà cân bằng trắng toàn ảnh định bỏ; **tint không sửa ở lớp**, giới hạn đã biết). Nền giữ tông cảnh như lúc chụp.
- Giá trị đề xuất cho 5 chủ đề (chỉnh theo mắt chủ dự án ở bảng so sánh): `neutral-muse` (0,05; 0,28; [−0,3, 1,5]; −0,3; `skin_only`), `elegant` (0,05; 0,22; [−0,3, 1,2]; −0,5; `skin_only`), `dreamy-muse` (0,05; 0,34; [−0,3, 1,5]; 0; `skin_only`), `warm-film` (0,05; 0,26; [−0,3, 1,5]; −0,2; `skin_only`), `studio-pro` (0,05; 0,30; [−0,3, 1,5]; 0; `global`: nền trắng cần được trung hòa). Tất cả là **đề xuất của trợ lý**; `version` của 5 chủ đề lên 3.
- `auto_edit_with_subject(img, theme, f) -> Result<ThemeResult, ThemeError>` với `f: FnOnce(&ImageBuf, f64) -> Result<(f64, SubjectMasks), String>` (trả `skin_fraction` kèm mặt nạ). `ThemeResult` thêm `masks: LayerMasks` (rỗng khi không có lớp) và `layers` đã nằm trong `recipe.layers`. Lớp tự sinh có `id` cố định `auto-skin` và `auto-background`, `name` mô tả, `recipe.theme` giữ như cũ. `auto_edit_with_skin` và `auto_edit` giữ nguyên (không lớp).
- Thứ tự: chuẩn hóa phơi sáng (có ev), luật `when/then` chạy như cũ, rồi bước `subject` (đọc `Analysis` đã có `skin_luma` và `person_fraction`, tính lớp). Luật `protect-skin` dùng `skin_fraction` không đổi.

### 3.6 `edp-auto`

- Khi có model da (mặc định) gọi `auto_edit_with_subject`; `--no-skin` tắt cả luật da lẫn lớp (như hiện nay). Thêm cờ `--no-layers`: có model da nhưng không thêm lớp (để so sánh).
- Render ảnh đầy đủ (`render_tiled_with_masks`) và bản xem trước (sau `resize_linear`) dùng **cùng** `LayerMasks` (toạ độ chuẩn hóa nên không cần chỉnh theo `scale`).
- `.recipe.json` chứa `layers`; `.report.json` thêm `subject: {person_fraction, skin_luma, layers: [id...], skipped: lý do}`; `summary.csv` thêm cột `layers`. Không ghi mặt nạ ra đĩa mặc định.
- Ảnh có sẵn đầu ra thì bỏ qua (hành vi cũ): ảnh chạy với GĐ2f phải dùng `--overwrite` để chạy lại.

### 3.7 Công cụ duyệt và kiểm

- `crates/edp-engine/examples/subject_compare.rs` (tên chốt ở plan): với mỗi ảnh và mỗi chủ đề, ghi bản **không lớp** (GĐ2f) và **có lớp** (GĐ2g), cùng cạnh dài, in số: EV, `person_fraction`, `skin_luma`, EV lớp da, EV lớp nền, `temp`; `tools/themes/compare_sheets.py` dùng lại (trái là GĐ2f, phải là GĐ2g, nhãn đổi). Thêm lớp phủ tùy chọn **chỉ cho chủ dự án xem**: bản mặt nạ da và người (đen trắng) cho từng ảnh.
- Bộ ảnh duyệt: `nef`, `x07`, `x30`, `x13`, `x28`, `x32` (đã có nhận xét) cộng vài ảnh có người ở bộ 42 do S-7 chỉ ra (mã `xNN`), và một ảnh **không có người** (kỳ vọng không thêm lớp).
- Chạy lại 42 ảnh bằng `edp-auto` để đo tỷ lệ ảnh có lớp, thời gian thêm, và kiểm tất định.

### 3.8 Spike S-7 (làm đầu tiên, kết quả `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`)

Câu hỏi: mặt nạ mềm từ model có đủ tốt để dẫn lớp da và lớp nền? Việc đo (chỉ đọc số, không mở ảnh): (1) đầu ra là xác suất hay logit (tổng 6 lớp mỗi ô); (2) với 42 ảnh (5 cũ và 37 bổ sung): `person_fraction`, `skin_fraction`, tỷ lệ ô có độ chắc giữa 0,2 và 0,8 (mép); (3) riêng `x30`, `x07`, `nef`: `person_fraction` và số ô da; (4) với 100 ảnh mặt tổng hợp có nhãn (GĐ2d): so mặt nạ da mềm với nhãn (IoU ở ngưỡng 0,5); (5) chốt `min_person_fraction` và `SKIN_MIN_PIXELS` từ phân phối đo được. **Điều kiện dừng:** nếu `x30` có `person_fraction` dưới 0,02 (model không nhận ra người) thì S-7 ghi `BLOCKED` cho `x30`, plan vẫn tiếp tục với `nef` và `x07`, và chủ dự án quyết hướng cho `x30` (ví dụ cọ ở GĐ3).

## 4. Phạm vi triển khai (task dự kiến, chốt ở plan)

1. S-7 spike (công cụ đo trong `tools/mask/`, kết quả `docs/spikes/S-7-results.md`, `S-7.json`).
2. `edp-core`: `Mask`, `Recipe.layers`, kiểm, kẹp, test (JSON cũ không đổi).
3. `edp-engine` tham chiếu CPU f64: lớp vùng (`exposure`, `temp`), lấy mẫu song tuyến tính, test.
4. `edp-engine` shader và API `*_with_masks`: golden có lớp, so khớp CPU ở 3 backend native, tile, bước pre; golden cũ không đổi.
5. `edp-mask` mặt nạ mềm; `edp-analyze` `skin_luma`, `person_fraction`; kiểm numpy.
6. `edp-theme`: `subject`, `auto_edit_with_subject`, 5 chủ đề `version` 3, `check_recipes.py` mở rộng (schema có `layers`).
7. `edp-auto` và công cụ so sánh; chạy 12 ảnh và 42 ảnh.
8. Cổng duyệt bằng mắt của chủ dự án; Chrome và Edge.
9. Tài liệu (`recipe-theme.md` mục 2 và `layers`, `themes.md`, `color-pipeline.md`, `mask-ai.md`, `GD2g-results.md`, `GD2g.json`, hướng dẫn duyệt), CLAUDE.md, memory.

## 5. Câu hỏi mở và quyết định

| # | Điểm | Quyết định | Lý do |
|---|---|---|---|
| D1 | Cách đưa mặt nạ vào engine | Texture nhỏ, lấy mẫu song tuyến tính tự viết trong compute pass hợp nhất | Chủ dự án chọn (brainstorm); hợp tile và halo; render nhiều lần chậm gấp 3 ở 51 MP; sửa ảnh trước bằng CPU sai thứ tự pipeline |
| D2 | Vị trí lớp trong pipeline | Ngay sau cân bằng trắng và phơi sáng toàn cục, trước vùng tông | `exposure` và `temp` là phép tuyến tính; sau LUT là sai; tông phía sau tự nén vùng sáng. Đổi câu mục 2 của `recipe-theme.md` |
| D3 | Thanh `adjust` hỗ trợ | Chỉ `exposure` và `temp` (bốn ảnh cần hai thanh này) | YAGNI; mỗi thanh thêm là thêm shader, tham chiếu CPU, golden. **Thu hẹp so với thiết kế đã duyệt (có thêm `saturation`)**; chủ dự án duyệt hoặc đổi khi duyệt spec |
| D4 | Mức sáng da | Tự tính theo `skin_luma` thật so với `skin_target_luma` của chủ đề, kẹp trong khoảng | Chủ dự án chọn (brainstorm) |
| D5 | Nền | Mặt nạ nền = 1 − người; hạ nhẹ theo `background_ev` của chủ đề, chỉ khi `person_fraction` đủ lớn | Chủ dự án chọn (brainstorm); `x30` cần mặt nạ cả người, không chỉ da |
| D6 | Cấu hình ở đâu | Mục `subject` trong `theme.json`, không thêm hành động vào DSL | DSL chỉ có hằng số; cần công thức đích |
| D7 | Cân bằng trắng cho da | `skin_wb: skin_only` giữ `as_shot` toàn ảnh và sửa nhiệt độ riêng cho da | Giải `x07`; `studio-pro` giữ `global` vì nền trắng cần trung hòa |
| D8 | Mép mặt nạ | Mặt nạ 256 × 256 mềm, phóng lên bằng lấy mẫu song tuyến tính; không guided filter | Đủ cho mức "lớp tự động nhẹ"; guided filter để GĐ3 khi dùng mặt nạ cho chỉnh mạnh |
| D9 | Baseline | Không đổi SRS, BRD, Diagrams v0.10 | Cài đúng FR-018, FR-020, UC-006 đã duyệt; không thêm yêu cầu |

## 6. Rủi ro và giới hạn (khai báo trước)

1. **`x30`:** model thấy 0,3% là da; nếu cũng không thấy người, lớp không thêm và `x30` không được giải (S-7 quyết).
2. **Mặt nạ thô 256 × 256:** có thể viền sáng hoặc tối quanh người khi nâng da hoặc hạ nền; chất lượng mép do chủ dự án duyệt trên ảnh thật.
3. **Model chưa đo công bằng theo tông da** (đã ghi từ GĐ2d): da đen có thể bị mặt nạ nhận kém; lớp da nâng nhiều nhất ở chính trường hợp này (`nef`).
4. **Mức đích đo trước vùng tông:** `skin_luma` đo ở tuyến tính sau phơi sáng; contrast, `highlights` và đường cong phía sau đổi độ sáng da lần nữa; mức đích là điểm khởi đầu theo mắt, không phải độ sáng cuối.
5. **Da sáng có thể chạm trần** khi nâng; chỉ có `skin_ev_range` làm giới hạn; chưa có kiểm tra cháy riêng vùng da.
6. **`skin_wb: skin_only` chưa sửa tint** (cân bằng trắng toàn ảnh có thể lệch tint như `x30` −23,5); nền ở ảnh ám nặng giữ nguyên ám.
7. **Ngưỡng và giá trị chủ đề là đề xuất** hiệu chỉnh trên ít ảnh (nguy cơ khớp quá mức); chỉ chủ dự án xem ảnh.
8. **Chi phí:** thêm texture, uniform và vòng lặp lớp vào shader; chỉ có thời gian ở 51 MP đo được sau khi cài (tiêu chí ghi số, không đặt chỉ tiêu: Q-009 còn hoãn).
9. **Ảnh có nhiều người hoặc người rất nhỏ:** một mặt nạ cho cả ảnh, một EV cho mọi người; chưa phân biệt từng người.
10. Dữ liệu đo (S-7) chủ yếu là ảnh tổng hợp (100 mặt) và 42 RAW không có nhãn.

## 7. Tiêu chí ra

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | S-7 chạy xong, kết quả ghi `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER` kèm số đo; ngưỡng chốt từ số đo | `docs/spikes/S-7-results.md` |
| 2 | Không lớp thì **giống từng bit** như trước: golden cũ (398 ca) và test hiện có không đổi; JSON Recipe không có lớp giống từng byte | `cargo test --workspace`; so băm |
| 3 | Lớp vùng: tham chiếu CPU f64 so GPU ở 3 backend native, ΔE2000 và lệch 8-bit không vượt ngưỡng đã dùng ở GĐ1b3b (0,111346 và 1 bậc làm chuẩn tham chiếu, ghi số thật); tile giống từng bit; bước pre khớp | test engine |
| 4 | `skin_luma`, `person_fraction` khớp numpy độc lập | `tools/mask/subject_reference.py` |
| 5 | 5 chủ đề `version` 3 hợp lệ; 5 chủ đề × ảnh duyệt cho Recipe hợp lệ theo `recipe.schema.json` (có `layers`) | `check_recipes.py` |
| 6 | Chạy 42 ảnh bằng `edp-auto`: 42/42 `ok`, tất định (hai lần giống từng byte), 0 kiểm tra hỏng, ghi số ảnh có lớp và thời gian | `tools/auto/check_outputs.py` |
| 7 | wasm build được (`edp-core`, `edp-engine` có lớp, không `edp-mask`); ghi kích thước | `cargo build --target wasm32-unknown-unknown` |
| 8 | Chrome và Edge chạy bộ ca có lớp (hoặc ghi rõ nếu không chạy được) | như GĐ1b3b |
| 9 | **Chủ dự án duyệt bằng mắt** bảng cũ và mới (`nef`, `x07`, `x30`, ảnh đối chiếu, ảnh có người, ảnh không người): `nef` da sáng hơn, `x07` da trắng hơn và nền giữ tông nắng, `x30` người nổi hơn nền; ảnh đối chiếu không xấu đi | bảng ghép và lớp phủ mặt nạ |
| 10 | Tài liệu và CLAUDE.md cập nhật; baseline v0.10 không đổi | băm tệp |

## 8. Việc để sau

- GĐ3: giao diện cọ, tinh chỉnh biên (`feather`, `expand`), guided filter, các thanh còn lại của `layerAdjust`, mặt nạ chủ thể không phải người, lưu mặt nạ ở máy chủ (`mask.ref`).
- Nén vùng sáng mềm (roll-off) ở bước render cho `x04`; tham số chuẩn hóa theo từng chủ đề (GĐ2f D6).
- Sửa tint cho da; chống cháy riêng vùng da; phân biệt từng người; đo công bằng theo tông da.
- Nền máy chủ `edp-api`, giao diện, xem trước WASM, xuất `.cube`, Linear DNG, DNG kèm XMP; chủ đề cá nhân (UC-008, không chứa `layers`).

## 9. Điều chỉnh sau khi kiểm chứng (controller, 2026-11-14, chờ chủ dự án thấy ở bước duyệt plan)

Các điều chỉnh dưới đây có từ spike S-7 và bản thử đã chạy ở thư mục probe `E:\tools\probe\gd2g`; **thay cho** câu tương ứng ở mục 3 và 5 nếu mâu thuẫn. Chúng thuộc quyền của controller (kỹ thuật), không đổi mục tiêu hay phạm vi đã duyệt, trừ ghi chú R3 là một giá trị thẩm mỹ.

| # | Điều chỉnh | Căn cứ |
|---|---|---|
| R1 | Đầu ra của model là **logit** (tổng 6 lớp từ −3,6 đến 2,4), không phải xác suất; mặt nạ mềm lấy qua **softmax** f64 tất định theo từng ô (mục 3.1 đã ghi "nếu là logit thì áp softmax") | S-7: tổng sau softmax bằng 1 (sai số 7e-16) |
| R2 | `person_fraction` = **tỷ lệ ô mặt nạ người có giá trị từ 0,5 trở lên** (diện tích), không phải trung bình mềm | S-7: trung bình mềm có nền nhiễu khoảng 0,08 (nhỏ nhất 0,090 trên 42 ảnh), không phân biệt được ảnh ít người; diện tích ≥ 0,5 có phân bố từ 0,007 đến lớn, ngưỡng 0,05 loại 2 trên 42 ảnh (`cr2` 0,007 và `x22` 0,033) |
| R3 | `skin_ev_range` đổi thành **[0, cao]** (`elegant` [0; 1,2], bốn chủ đề khác [0; 1,5]): lớp da **không bao giờ hạ** da | Bản thử với [−0,3; ...]: ở `x07`, `x28`, `x04`, `arw` da đã sáng hơn mức đích (độ sáng da 0,41 đến 0,51 so với 0,28) nên lớp da hạ −0,30 EV, ngược mục tiêu "da sáng, trắng hơn". Mức đích chỉ dùng để nâng. **Giá trị thẩm mỹ: chủ dự án chỉnh theo mắt ở bảng so sánh.** |
| R4 | `skin_luma` và `person_fraction` **không** nằm trong `Analysis`; chúng là hàm tự do của `edp-analyze` (`skin_luma`, `person_fraction`) và kết quả ghi vào `ThemeResult.subject: Option<SubjectInfo>` | `skin_luma` phải đo tại EV cuối của Recipe (`exposure_ev` cộng `normalize.exposure_offset`), chỉ có sau `apply_theme`; để `Analysis` nguyên thì không phải sửa mọi nơi tạo `Analysis` |
| R5 | `skin_luma` = phần tử thứ `n / 2` của dãy luma đã sắp (không có "trọng số"): chỉ các điểm lấy mẫu có mặt nạ da ≥ 0,5; `SKIN_MIN_FRACTION` 0,25% giữ nguyên (loại 1 trên 42 ảnh: `cr2`) | S-7 phân bố `skin_ge05`: dưới 0,25% có 1 ảnh, `x30` và `x34` sát biên (0,0025) |
| R6 | Lớp da lấy `temp` từ phần ấm của cân bằng trắng **đã kẹp** (mired của `analysis.wb.kelvin`), không từ nghiệm gốc | giữ đúng điều cân bằng trắng toàn ảnh định làm |
| R7 | Mặt nạ của một lần render nên **cùng kích thước** (GĐ2g: luôn 256 × 256); khác kích thước thì engine phóng về kích thước lớn nhất trên CPU, là xấp xỉ so với lấy mẫu trực tiếp (không có test so khớp tuyệt đối cho trường hợp này) | texture mảng cần cùng kích thước |
| R8 | **Chrome và Edge không chạy lại** ở GĐ2g (khai báo giới hạn): shader chạy trên 3 backend native (naga) và wasm build được; chưa kiểm bằng Tint của trình duyệt | giữ tiêu chí 8 ở dạng "hoặc ghi rõ nếu không chạy được" |
| R9 | Tên chỉnh: ghi chú bỏ qua của lớp da có dạng "EV cần X, sau khi kẹp Y (dưới 0,05)" | rõ hơn "gần mức đích" khi EV bị kẹp về 0 |

**Kết quả probe (số đo của controller, chưa phải kết quả đóng):** 125 test `lib` và 6 test `layers_parity` của `edp-engine`; GPU so tham chiếu CPU trên `nvidia_vulkan`, `nvidia_dx12`, `warp`: 11 ca × 3 ảnh, ΔE2000 tối đa 0,109465, lệch 8-bit tối đa 1; tile giống từng bit; lớp trọng số 0 giống từng bit với không có lớp; `skin_luma` và `person_fraction` khớp numpy trên 100 ảnh (chênh 0 và 1,5e-16).
