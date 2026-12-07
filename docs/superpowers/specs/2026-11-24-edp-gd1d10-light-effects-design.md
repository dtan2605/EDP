# GĐ1d10 — Gỡ vùng Tóc và bộ công cụ hiệu ứng sáng tạo: thiết kế

Ngày: 2026-11-24. Nguồn: yêu cầu trực tiếp của chủ dự án (nguyên văn): "bỏ phần tóc giúp tôi ngoài ra tôi muốn phần mềm thêm effect nữa chẳng hạn như ánh nắng chiếu, hoặc rim light ở vùng tóc hoặc tạo hào quang tự nhiên do ánh nắng chiếu ngược sáng lên người, cho phép chỉnh manual và đồng thời được phép nhập lệnh yêu cầu AI chỉnh nhé"; rồi: "tôi không muốn chỉ thêm 3 hiệu ứng nhé tôi muốn đầy đủ công cụ đủ để tôi sáng tạo". Thực thi theo chỉ dẫn tự chủ 2026-11-20. Baseline BRD/SRS v0.11 không đổi (thuộc phạm vi chỉnh ảnh FR-020, lệnh câu chữ FR-021/FR-022; nếu muốn thành FR riêng thì làm qua Change Request, mục 9).

## 1. Hai việc và cách chia lát

1. **Gỡ vùng Tóc** (hoàn tác GĐ1d9b): bỏ `MaskType::Hair`, mặt phẳng `hair`, nút Hair, từ khóa tóc; `EDPMASKS` về **version 2** (`skin`, `person`, `clothes`), khóa đệm `masks-v2-ev<mask_ev>`; `Editor::set_masks(w, h, skin, person, clothes)`. Giữ nguyên Quần áo (d9a). Tài liệu d9b ghi "ĐÃ GỠ" (không xóa tệp). Recipe nào đã có lớp `mask.type: "hair"` sẽ không còn hợp lệ.
2. **Ngăn xếp hiệu ứng** — "đủ công cụ để sáng tạo" nên làm **hệ thống tổ hợp được**, không phải vài hiệu ứng cố định: người dùng thêm nhiều hiệu ứng, mỗi cái chọn **hình dạng** (nó nằm ở đâu), **màu**, **kiểu hòa trộn**, **vùng giới hạn**, và có **mẫu dựng sẵn** (Sunlight, Rim light, Halo, Spotlight, Light leak, Lens flare, Vignette, Fade, Color gradient, Grain). Chia lát:
   - **d10a** (spec này, mục 2 đến 7): ngăn xếp, các hình dạng "điểm" (không cần lọc không gian), giao diện, lệnh từ khóa.
   - **d10b**: hiệu ứng **lọc không gian** (cần engine nhiều lượt): Glow/Bloom, Soft focus, Halation, Làm mờ nền (lens blur theo mặt nạ Người), Sắc sai (chromatic aberration), Sương mù/Dehaze, Tia sáng (god rays). Mục 8.
   - **d10c**: chế độ AI hiểu hiệu ứng (v2 của prompt, mục 6) và cọ vẽ mặt nạ cho hiệu ứng.

## 2. Mô hình dữ liệu

`Recipe.effects: Vec<Effect>` (tối đa 12, thứ tự mảng = thứ tự áp, **sau** các lớp vùng và **trước** vùng tông; vắng mặt hoặc rỗng = không xuất ra JSON):

```json
{ "id": "fx1", "type": "rim", "name": "Rim light", "enabled": true,
  "opacity": 100, "intensity": 40, "blend": "add",
  "color": { "hue": 35, "sat": 55 },
  "shape": { "angle": 45, "width": 30, "spread": 40 },
  "mask": { "type": "subject", "invert": false, "feather": 0, "expand": 0 } }
```

- `type` (hình dạng, bảng mục 3): `rim`, `halo`, `linear`, `radial`, `flare`, `uniform`, `grain`.
- `opacity` 0…100 (mặc định 100); `intensity` 0…100 (độ mạnh của phần "sơn"); `w = opacity/100 × hình dạng(u,v) × mặt nạ(u,v)`.
- `blend` ∈ `add` (cộng ánh sáng), `screen`, `normal`, `multiply`.
- `color`: `hue` 0…360, `sat` 0…100; màu sơn là sRGB `HSV(hue, sat, 1)` chuyển sang tuyến tính Rec.2020 (cùng hàm chuyển màu có sẵn của engine); mọi kiểu hòa trộn dùng `v` = `color.value` (0…100, mặc định 100; vignette đen đặt `value` 0, Fade đặt 20). (Sửa sau khi xem ảnh mẫu: bản đầu chỉ dùng `value` ở `multiply` và `normal` nên Fade ở `screen` trắng xóa.)
- `shape`: các trường theo `type` (mục 3), mặc định ở mục 3; trường thừa bị bỏ qua.
- `mask` (tùy chọn): vùng giới hạn hiệu ứng, cùng kiểu `LayerMask` hiện có (loại `skin`, `background`, `subject`, `clothes`, `brush`; `invert`, `feather`, `expand`, `strokes`); vắng = cả ảnh. Nhân với hình dạng. Giao diện d10a chỉ đặt loại, `invert`, `feather`; cọ ở d10c.

**Cách sơn** (`c` = màu tuyến tính, `a = w · intensity/100`):

| `blend` | công thức trên `rgb` tuyến tính |
|---|---|
| `add` | `rgb += a · LIGHT_GAIN · c`, `LIGHT_GAIN = 0,5` |
| `screen` | `rgb = 1 − (1 − rgb)·(1 − a·c)` (từng kênh; `rgb` âm hoặc > 1 thì dùng `max(0,·)`, bỏ qua phần vượt 1) |
| `normal` | `rgb = rgb + a·(c − rgb)` |
| `multiply` | `rgb = rgb · (1 + a·(c − 1))` |

`grain` không dùng bảng này (mục 3).

**Hiện thực dùng lại hạ tầng lớp vùng:** mỗi hiệu ứng bật và có `opacity·intensity > 0` có mặt nạ cuối ở khóa `layer:fx-<id>` do `mask_resolve` dựng trên lưới 1024 (= hình dạng × mặt nạ vùng giới hạn), cùng mảng texture mặt nạ với các lớp vùng; engine áp ngăn xếp hiệu ứng ngay sau vòng lặp lớp vùng, cùng cờ `sig.layers`. Giới hạn texture mặt nạ nội bộ = `MAX_LAYERS + MAX_EFFECTS` = 16 + 12 = 28. Id hiệu ứng chỉ gồm chữ, số, `-`, `_` (1 đến 32 ký tự), duy nhất trong ngăn xếp. Hiệu ứng **không** nằm trong chủ đề và chủ đề cá nhân không lưu `effects` (như lớp vùng); `.cube` bỏ hiệu ứng (cùng cách báo như bỏ lớp vùng).

## 3. Hình dạng (dựng trên lưới `gw × gh` của `mask_resolve`, chỉ `+ − × /`, so sánh, `sqrt`; tái dùng `expand`, `feather`, `resample`)

`P` = mặt nạ Người trên lưới. `sx = W/max(W,H)`, `sy = H/max(W,H)`. `L = (sin a, −cos a)` với `a = shape.angle` (độ → radian, hằng π do mã): vectơ đơn vị **hướng về nguồn sáng**, ảnh có y hướng xuống (0° từ trên, 90° từ phải, 180° từ dưới, 270° từ trái). `smoothstep(e0, e1, x) = t²(3 − 2t)`, `t = clamp((x − e0)/(e1 − e0), 0, 1)`.

| `type` | `shape` (mặc định) | Hình dạng `s(u,v)` ∈ [0,1] |
|---|---|---|
| `rim` | `angle` 45, `width` 30, `spread` 40 | viền **trong** của `P` có hướng (3.1); cần mặt nạ Người |
| `halo` | `angle` 45, `size` 50, `directional` 70 | quầng **ngoài** quanh `P` thiên về phía nguồn sáng (3.2); cần mặt nạ Người |
| `linear` | `angle` 45, `reach` 60 | dải chéo từ phía nguồn sáng (3.3) |
| `radial` | `x` 50, `y` 30, `radius` 40, `softness` 60 | đĩa mềm (3.4); `mask.invert` hoặc `shape.invert: true` đảo thành vignette |
| `flare` | `x` 80, `y` 15, `size` 50, `streak` 40, `ghosts` 40 | chói sáng + vệt + bóng ma (3.5) |
| `uniform` | không có | mọi ô = 1 |
| `grain` | `size` 30, `amount` 40 | **không có mặt nạ hình dạng** (mục 3.6); `intensity` không dùng, `amount` thay |

`radial` có thêm `invert` (bool, mặc định false) trong `shape`.

3.1 **Rim.** `inner = max(0, P − expand(P, −e))`, `e = 5 + 35·width/100`; `inner = feather(inner, 25)`. Pháp tuyến hướng ra `n = −∇F/|∇F|` với `F = feather(P, 12)` (sai phân trung tâm hai ô; `|∇F| < 1e-4` thì hệ số hướng 0). `t = 0,8 − 1,8·spread/100`; `d = clamp((n·L − t)/(1 − t), 0, 1)`. `s = clamp(inner·d / m, 0, 1)` với `m = max(inner)` (nếu `m < 1e-4` thì `s` = 0 mọi ô).
3.2 **Halo.** `e = 5 + 25·size/100`, `f = 20 + 60·size/100`; `out = feather(expand(P, +e), f)`; `halo = out·(1 − 0,85·P)`; `d` như 3.1 với `spread` = 100; `k = directional/100`; `s = clamp(halo·(1 − k + k·d), 0, 1)`.
3.3 **Linear.** `x = (u − 0,5)·sx`, `y = (v − 0,5)·sy`, `p = x·L.x + y·L.y`, `r = 0,3 + 1,2·reach/100`, `q = clamp(1 − (0,6 − p)/r, 0, 1)`, `s = q·q`.
3.4 **Radial.** tâm `(cx, cy) = (x/100, y/100)`; `dist = sqrt(((u − cx)·sx)² + ((v − cy)·sy)²)`; `R = 0,03 + 0,97·radius/100` (phần cạnh dài); `S = max(0,02, softness/100)`; `s = 1 − smoothstep(R·(1 − S), R, dist)`; `invert` thì `s = 1 − s`.
3.5 **Flare.** nguồn `c0 = (x/100, y/100)`; `g = 0,02 + 0,12·size/100`; `glow = 1/(1 + (dist/g)²)²`; trục chiếu `A = (0,5, 0,5) − c0` (vectơ từ nguồn tới tâm ảnh); **vệt** nằm ngang: `streak_s = (streak/100)·1/(1 + (dy/0,006)²)·1/(1 + (dx/(0,35 + 0,3·size/100))²)` với `dx = (u − cx)·sx`, `dy = (v − cy)·sy`; **bóng ma** `i = 1, 2, 3`: tâm `c0 + t_i·A`, `t = (0,7; 1,2; 1,8)`, bán kính `ρ = (0,05; 0,035; 0,07)·(0,5 + size/100)`, trọng số `(0,5; 0,35; 0,25)·ghosts/100`, mỗi cái `w_i·(1 − smoothstep(ρ·0,5, ρ, d_i))` (`d_i` khoảng cách có `sx, sy`); `s = clamp(glow + streak_s + Σ ghost_i, 0, 1)`. (Công thức và hằng là đề xuất của trợ lý, hiệu chuẩn bằng mắt.)
3.6 **Grain** (điểm ảnh, ở engine, không qua `mask_resolve` trừ mặt nạ vùng giới hạn): mỗi điểm lấy ô `(xi, yi)`: `N = 2200 − 2000·size/100` (số ô theo cạnh dài; `size` 0 = hạt mịn nhất), `xi = floor(u·N·sx)`, `yi = floor(v·N·sy)` (u, v toàn ảnh nên khung xem trước và xuất cùng một hạt tương đối); `n1`, `n2` ∈ [−1, 1] từ hàm băm số nguyên 32-bit `h(xi, yi, seed)` (hằng seed 1 và 2, hàm băm ghi trong spec triển khai, cài **giống hệt** ở CPU và WGSL); `n = (n1 + n2)/2` (phân phối tam giác). `Yc = clamp(Y_tuyến tính, 0, 1)`, `mt = 4·Yc·(1 − Yc)`; `rgb *= 1 + 0,3·(amount/100)·w·n·(0,3 + 0,7·mt)` với `w = opacity/100 × mặt nạ vùng giới hạn`.

Mọi hằng và công thức ở mục 3 là đề xuất của trợ lý, hiệu chuẩn bằng mắt ở bước duyệt.

**Quyết định sau Task 2 (2026-11-24, mô hình chính, chủ dự án chưa duyệt chi tiết):** (a) tiêu chí kiểm halo đổi thành: trong người giá trị ≤ 0,15 (hệ số 0,85 sau khi xem ảnh mẫu) và đỉnh nằm ngoài người (không còn "≥ 80% khối lượng ngoài", vì vòng quầng mỏng hơn hình người); (b) `radial`: `shape.invert` và `mask.invert` đều áp, đảo hai lần thì triệt tiêu; (c) khoảng `shape`: `angle` 0…360, các trường khác 0…100; (d) hàm kiểm "có lớp hoặc hiệu ứng" tên `Recipe::has_paint()`; (e) sin/cos của `angle` cài bằng chuỗi Taylor chỉ `+ − × /` (tất định native và WASM); (f) hàm đổi HSV → tuyến tính Rec.2020 nằm ở `edp-engine` (`reference/effects.rs`), không ở `edp-core`; (g) mặt nạ vùng giới hạn loại `brush` chưa có nét thì cho 0 (vô hình) đến d10c.

**Chỉnh sau khi xem ảnh mẫu thật (2026-11-24, mô hình chính):** rim làm mềm hơn (feather 8 → 25; bản đầu giống nét vẽ cứng), halo bớt phủ lên người (0,7 → 0,85), Light leak giảm 45 → 30, `color.value` áp cho mọi kiểu hòa trộn.

## 4. Engine, WGSL, mọi nơi gọi

- `edp-core`: `Effect`, `EffectColor`, `EffectShape` (mọi trường số có mặc định; `type` và `blend` là enum), `Recipe.effects`, kiểm khoảng và kẹp (`ClampedField`), schema `recipe.schema.json` (`effects`, tối đa 12), `Recipe::needs_ai_masks()` (lớp AI **hoặc** hiệu ứng `rim`/`halo` bật **hoặc** `mask.type` AI), `Recipe::has_visible_layers_or_effects()` (thay các kiểm `layers.is_empty()` ở nơi gọi). Id trùng hoặc sai ký tự bị từ chối (422 `RECIPE_INVALID`).
- `mask_resolve`: `resolve_effect_masks(effects, base, guide, gw, gh) -> Result<Vec<(String, Mask)>, String>`; `resolve_layer_masks` gọi nó; thiếu `person` cho `rim`/`halo` hoặc cho `mask` AI thì `LAYER_MASK_MISSING: fx-<id>`. Không có hiệu ứng thì kết quả giống từng bit bản cũ.
- `edp-engine` CPU: `reference/effects.rs` (`PreparedFx`, `prepare_effects`, `apply_effects`, hàm băm hạt), gọi sau `apply_layers` trong `pixel_base_at`. GPU: `shader.rs` thêm uniform `fx_par: array<vec4<f32>, 12>` (x = loại sơn/blend 0…3 hoặc 4 = grain, y = `a` đã nhân opacity·intensity, z = `amount`/`size` của grain, w = chỉ số mặt nạ), `fx_color: array<vec4<f32>, 12>` (rgb tuyến tính Rec.2020, w dự phòng), `fx_n`; texture mặt nạ đủ 28 lớp; cờ `sig.layers` bật khi có lớp **hoặc** hiệu ứng. Hiệu ứng rỗng thì giống từng bit bản cũ (CPU và GPU).
- Nơi gọi đổi `recipe.layers.is_empty()` và `needs_ai_masks(&recipe.layers)` thành các hàm mới: `edp-api` (`preview.rs`, `previews.rs`: `/masks` 204 chỉ khi không lớp **và** không hiệu ứng cần mặt nạ AI), `edp-auto` (`render.rs`, `cube.rs`, `report.json` ghi `effects`), `edp-engine::bake`, `edp-wasm`.

## 5. Giao diện

Nhóm **Effects** ở Editor (thu gọn được, chấm "có thay đổi", nhớ trạng thái mở ở `localStorage`): nút **+ Add effect** mở menu theo nhóm **Light** (Sunlight, Rim light, Halo, Spotlight, Light leak, Lens flare) và **Look** (Vignette, Fade, Color gradient, Grain), mỗi mục chèn một hiệu ứng với mẫu dựng sẵn (mục 5.1). Danh sách thẻ hiệu ứng, mỗi thẻ: công tắc bật, tên (đổi được), xóa, di chuyển lên/xuống, thanh `Opacity` và `Intensity`, chọn `Blend`, bộ chọn **Color** (đĩa màu hue/sat, thanh Value khi cần), các thanh `shape` theo loại (nhãn rõ: Angle, Width, Spread, Size, Reach, X, Y, Radius, Softness, Streak, Ghosts), và **Area** (Whole photo / Skin / Background / Subject / Clothes + Invert + Feather). Rim và Halo, hoặc Area dùng AI, bị khóa kèm chú thích khi ảnh không có người (cùng cách d6c3a). Vị trí `x, y` của `radial` và `flare` kéo trực tiếp trên ảnh (một núm tròn ở `ZoomStage` khi thẻ đó đang chọn); hướng `angle` có núm xoay trên thẻ. Đổi thanh = một bước Undo; Before/After, tự lưu, lịch sử dùng chung; kéo thanh xem trước tức thời bằng WASM (bỏ chi tiết như mọi thanh).

5.1 **Mẫu dựng sẵn** (đề xuất của trợ lý; đều là hiệu ứng thường, sửa được mọi thứ):

| Mẫu | type | blend | color (hue, sat, value) | shape và intensity |
|---|---|---|---|---|
| Sunlight | `linear` | `add` | 38, 55, — | angle 45, reach 60; intensity 30 |
| Rim light | `rim` | `add` | 35, 45, — | angle 45, width 30, spread 40; intensity 40; Area: Subject |
| Halo | `halo` | `add` | 35, 55, — | angle 45, size 50, directional 70; intensity 30; Area: toàn ảnh |
| Spotlight | `radial` | `add` | 40, 30, — | x 50, y 30, radius 35, softness 70; intensity 35 |
| Light leak | `radial` | `screen` | 18, 85, — | x 5, y 40, radius 55, softness 90; intensity 30 |
| Lens flare | `flare` | `add` | 40, 25, — | x 80, y 15, size 50, streak 40, ghosts 40; intensity 50 |
| Vignette | `radial` (invert) | `multiply` | 0, 0, 0 | x 50, y 50, radius 80, softness 70; intensity 50 |
| Fade | `uniform` | `screen` | 0, 0, 20 | intensity 30 |
| Color gradient | `linear` | `normal` | 210, 50, 60 | angle 0, reach 60; intensity 30 |
| Grain | `grain` | — | — | size 30, amount 40 |

## 6. Lệnh câu chữ và chế độ AI

- **Lệnh từ khóa (ô Command, d6c4; d10a):** từ khóa EN và VI cho từng mẫu (`rim light|viền sáng|ngược sáng|backlight`, `halo|hào quang|quầng sáng`, `sunlight|ánh nắng|nắng|sun`, `spotlight|đèn rọi|đèn pha`, `light leak|rò sáng|lọt sáng`, `lens flare|chói|flare`, `vignette|tối góc|viền tối`, `fade|mờ phim|phai màu|matte`, `gradient|chuyển màu`, `grain|hạt phim|nhiễu hạt`), động từ (thêm, bỏ/xóa/tắt, mạnh/yếu hơn: ±20 `intensity`, đổi màu theo từ màu `ấm|lạnh|vàng|cam|hồng|xanh|đỏ|tím`, hướng `từ trái|phải|trên|dưới` ↔ `angle` 270/90/0/180 và EN, `góc trên bên phải`…), và Area (`trên da|trên nền|trên người|trên quần áo`). Chỉ áp khi bấm Apply, một bước Undo; không mạng.
- **Chế độ AI (d10c):** prompt và schema v1 đóng băng (bộ đo 56 câu). Làm v2: thêm khối `effects` (mỗi mục `{preset, action: add|remove|stronger|weaker, color_word, from: tám hướng chữ}`); mã đổi thành thao tác lên ngăn xếp (qua bộ từ khóa cục bộ để dựng), trình duyệt thành đề xuất như `aiEdits.ts`. Cổng: bộ 56 câu cũ không tụt (35/42, trung tính 6/6); câu hiệu ứng ghi riêng; nếu v2 làm tụt thì giữ v1 và nhận câu hiệu ứng ở chế độ AI bằng bộ từ khóa cục bộ (khai báo rõ).

## 7. Tiêu chí đạt d10a

1. Gỡ Tóc: `grep -ri hair` trong `crates` và `web/src` chỉ còn ghi chú lịch sử; `EDPMASKS` v2; test Rust, Vitest và e2e vùng cũ đạt; bộ chọn phạm vi 5 nút.
2. `edp-core`: `effects` đọc/ghi/kẹp/kiểm schema; mặt nạ rim, halo, linear, radial, flare tất định, mọi giá trị ∈ [0, 1]; kiểm hình học (rim chủ yếu trong người: < 5% khối lượng ngoài; halo ≥ 80% ngoài; đổi `angle` 180° đổi bên; radial đỉnh ở tâm; vignette đảo; linear sáng về phía nguồn sáng); Python numpy độc lập khớp Rust (báo chênh tối đa).
3. Engine: bốn kiểu hòa trộn đúng công thức mục 2 (tay tính); grain tất định và CPU giống GPU (cùng hàm băm); ngăn xếp rỗng giống từng bit; **GPU so CPU** trên 3 backend native: ΔE2000 tối đa ≤ 0,15, lệch 8-bit ≤ 1 ở ca có ≥ 6 loại hiệu ứng; golden cũ không đổi; `cargo check -p edp-wasm --target wasm32-unknown-unknown`.
4. Nối: `edp-auto render` và `edp-api` xem trước cho ảnh khớp Editor (gộp khối 4×4: trung bình < 1,0, p95 ≤ 2).
5. Web: Vitest, `tsc`, build đạt; e2e thật (Chrome và Edge, RAW thật): thêm từng mẫu → ảnh đổi đúng chỗ (Rim: ≥ 90% điểm đổi trong dải 15% cạnh dài quanh người), Undo trả ảnh, đổi blend/màu/vùng giới hạn đúng, kéo núm radial, lệnh từ khóa, tải lại giữ nguyên, axe 0 lỗi nghiêm trọng.
6. **Duyệt bằng mắt của chủ dự án** (`PENDING_OWNER`): các mẫu trông tự nhiên không, đủ để sáng tạo không, thiếu công cụ nào.

## 8. d10b: hiệu ứng lọc không gian (để sau d10a, cần spec riêng khi làm)

Danh sách dự kiến: **Glow/Bloom** (làm mờ vùng sáng rồi screen), **Soft focus**, **Halation** (viền đỏ cam quanh vùng cháy), **Làm mờ nền** (lens blur theo mặt nạ nền), **Sắc sai**, **Sương mù/Dehaze**, **Tia sáng** (god rays: làm mờ hướng tâm từ nguồn sáng). Cần pass làm mờ màu nhiều lượt và tile có halo (hạ tầng của clarity, sharpen, khử nhiễu đã có), CPU tham chiếu, WGSL, golden. Dùng cùng mô hình `Effect` (thêm giá trị `type`) nên giao diện, Undo, lệnh và AI dùng lại.

## 9. Giới hạn và việc để sau

- Mặt nạ Người 256×256 nên viền rim có thể lem sang nền ở tóc mảnh; chưa cắt bằng `Guide`.
- Hạt phim tính theo ô tương đối (cùng hạt ở xem trước và xuất, nhưng mịn hơn ở độ phân giải cao).
- Chưa có cọ vẽ mặt nạ riêng cho hiệu ứng (d10c), chưa có hiệu ứng lọc không gian (d10b), chưa có bóng đổ.
- Mọi hằng số, mẫu dựng sẵn và công thức là đề xuất của trợ lý, chưa hiệu chuẩn.
- Có thể cần CR nếu muốn thành FR riêng trong SRS (không bắt buộc).
