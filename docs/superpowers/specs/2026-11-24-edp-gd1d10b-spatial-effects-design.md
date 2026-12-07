# GĐ1d10b: hiệu ứng lọc không gian (Glow, Soft focus, Halation, Làm mờ nền, Tia sáng, Sắc sai) — thiết kế

Ngày 2026-11-24. Theo yêu cầu trực tiếp của chủ dự án ("làm luôn d10b") và chỉ dẫn tự chủ 2026-11-20. Tiếp nối spec d10a ([2026-11-24-edp-gd1d10-light-effects-design.md](2026-11-24-edp-gd1d10-light-effects-design.md) mục 8). Mọi hằng số và công thức là **đề xuất của trợ lý**, chưa hiệu chuẩn.

## 1. Phạm vi

Thêm 6 kiểu hiệu ứng vào `Recipe.effects`, dùng chung mô hình `Effect` của d10a (id, enabled, opacity, intensity, color, shape, mask) nên Undo, lưu, lệnh từ khóa và giao diện dùng lại:

| `type` | Tên | Ý nghĩa |
|---|---|---|
| `glow` | Glow/Bloom | làm mờ phần sáng rồi cộng kiểu screen: quầng sáng quanh vùng sáng |
| `soft` | Soft focus | trộn ảnh với bản mờ của chính nó (kiểu Orton): da mịn, mơ |
| `halation` | Halation | quầng đỏ cam quanh vùng sáng (phim) |
| `blur` | Làm mờ (nền) | trộn ảnh với bản mờ; mặc định giới hạn vào vùng Nền để tách chủ thể |
| `rays` | Tia sáng | làm mờ hướng tâm từ một điểm, chỉ phần sáng, cộng kiểu screen |
| `chroma` | Sắc sai | lệch kênh đỏ và xanh dương theo hướng tâm ảnh (viền màu ở mép) |

Ngoài phạm vi (ghi giới hạn): mờ ống kính dạng đĩa bokeh (dùng Gaussian), Dehaze (bỏ sương; thêm sương làm bằng mẫu `linear` + `normal` trắng), cọ riêng cho hiệu ứng (d10c-sau), bóng đổ.

## 2. Mô hình

### 2.1. `edp-core` (`effects.rs`)
- `FxType` thêm `Glow, Soft, Halation, Blur, Rays, Chroma` (JSON `glow`, `soft`, `halation`, `blur`, `rays`, `chroma`). `FxType::is_spatial()` đúng cho sáu kiểu này.
- `EffectShape` và `Shape` thêm hai trường số 0…100: `threshold` (ngưỡng tách vùng sáng) và `length` (độ dài tia). Có trong `shape_slots`, `filled`, schema `docs/specs/recipe.schema.json`, kiểm khoảng và kẹp như các trường khác.
- Mặc định theo kiểu (trường không liệt kê là 0):

| Kiểu | `radius` (σ) | `threshold` | `length` | `x`, `y` | `intensity` mặc định của mẫu |
|---|---|---|---|---|---|
| glow | 30 | 60 | | | 50 |
| soft | 25 | | | | 40 |
| halation | 30 | 70 | | | 50 |
| blur | 40 | | | | 100 |
| rays | | 60 | 50 | 80, 15 | 50 |
| chroma | | | | | 40 (`intensity` là độ lệch) |

- `Effect::is_active` giữ nguyên (cần `intensity` > 0).
- Hình dạng của kiểu không gian trong `resolve_effect_masks` là **1,0 ở mọi nơi** (kiểu `uniform`); vùng giới hạn (`mask`) nhân như cũ. Khóa mặt nạ vẫn `layer:fx-<id>`. `needs_person` không đổi (đúng khi `mask.type` là Skin, Background, Subject, Clothes).

### 2.2. Vị trí trong đường xử lý
Hiệu ứng không gian chạy **sau cùng**, trên ảnh đã render (đã mã hóa theo không gian đích, rgba f16 trên GPU; f32 trên CPU), nhận giá trị mã hóa `e ∈ [0, 1]` từng kênh. Điều này đơn giản hóa (không cần sửa nhiều lượt hiện có) và khớp cách các phần mềm sửa ảnh hay làm (Glow trong không gian gamma). Hiệu ứng điểm ảnh của d10a (`rim`, `halo`, …) giữ nguyên chỗ cũ (tuyến tính, trước vùng tông). Hiệu ứng không gian áp **theo thứ tự mảng** `Recipe.effects`, bỏ qua kiểu không hoạt động. Hiệu ứng điểm ảnh bỏ qua kiểu không gian và ngược lại.

Mọi tham số tỷ lệ với **cạnh dài của ảnh đầy đủ** `L` (để xem trước, xuất, tile cho cùng kết quả):
- σ (điểm ảnh) = `max(1, radius/100 · 0,04 · L)`; bán kính nhân = `detail::blur_radius(σ)`.
- `rays`: độ dài `Lpx = length/100 · 0,12 · L`.
- `chroma`: độ lệch tối đa `d = intensity/100 · 0,01 · L` điểm ảnh (ở góc ảnh).

### 2.3. Công thức (CPU tham chiếu f64; WGSL cùng công thức bằng f32)
`a = (opacity/100) · (intensity/100) · w`, với `w` là mặt nạ cuối của hiệu ứng lấy mẫu song tuyến tính tại điểm ảnh (như hiệu ứng điểm ảnh). `a = 0` thì điểm ảnh không đổi (giống từng bit). Màu `c` = `HSV(hue, sat, value/100)` dùng thẳng làm giá trị mã hóa (xấp xỉ khi đích không phải sRGB; ghi giới hạn). Mặc định màu theo mẫu (mục 4); `Effect.blend` **bị bỏ qua** ở kiểu không gian (giao diện ẩn ô Blend).
- Tách sáng (glow, halation, rays): `h(p) = clamp((Y(p) − t) / (1 − t), 0, 1)` với `Y = 0,2126·R + 0,7152·G + 0,0722·B` của ảnh mã hóa, `t = min(threshold/100, 0,95)`; vùng sáng giữ màu: `H(p) = e(p) · h(p)` (từng kênh).
- **glow**: `B = G_σ(H)` (Gaussian tách trục, từng kênh); `out = 1 − (1 − e)(1 − a · c · B)` (screen; `c` mặc định gần trắng ấm).
- **halation**: `B = G_σ(H)`; `out = min(1, e + a · c · B)` (cộng; `c` mặc định đỏ cam).
- **soft**: `B = G_σ(e)`; `S = 1 − (1 − e)(1 − B)`; `out = e·(1 − a) + S·a`.
- **blur**: `B = G_σ(e)`; `out = e·(1 − a) + B·a`.
- **rays**: hướng đơn vị `d(p) = (s − p)/|s − p|` với `s` là điểm nguồn `(x/100·W, y/100·H)` (đúng như `radial`), `N = 24` mẫu `p_i = p + d(p) · Lpx · (i/N)`, `i = 1…N`, trọng số `w_i = 1 − i/(N+1)`; `R = Σ w_i · H(p_i) / Σ w_i` (lấy mẫu song tuyến tính, kẹp biên ảnh); `out = 1 − (1 − e)(1 − a · c · R)`. Khi `|s − p|` < 1 điểm ảnh thì `d = 0` (R = H(p)).
- **chroma**: `o = (p − tâm)` (tâm = giữa ảnh), `k = d / (L/2)`; `out.R = e_R(p + o·k)`, `out.B = e_B(p − o·k)`, `out.G = e_G(p)` (song tuyến tính, kẹp biên); rồi `out = e·(1 − a_w) + out·a_w` với `a_w = (opacity/100)·w` (cường độ đã nằm trong `d`, không nhân lần nữa).
- Kết quả kẹp về [0, 1] mỗi kênh.

Gaussian tách trục dùng **đúng** `detail::kernel_weights(σ)` và `detail::blur_radius(σ)` của lượt clarity; biên: kẹp tọa độ vào vùng ảnh đang xử lý.

### 2.4. Tile và halo
Halo thêm của hiệu ứng không gian: `Hf = Σ` (**tổng**, vì hiệu ứng sau đọc kết quả hiệu ứng trước nên lề cộng dồn; đo ở Task 2: dùng max thì ca chồng 6 kiểu lệch 1e-6) trên các hiệu ứng đang hoạt động của: `blur_radius(σ)` (glow, soft, halation, blur), `ceil(Lpx) + 2` (rays), `ceil(√2·d) + 2` (chroma; lệch đầy đủ ở góc ảnh). Vùng cần là vùng yêu cầu mở rộng `Hf` mỗi phía (cắt theo biên ảnh). Khi có hiệu ứng không gian: engine render vùng mở rộng bằng đường hiện có (đã có halo riêng của clarity, sharpen, khử nhiễu), chạy chuỗi hiệu ứng không gian trên vùng mở rộng, rồi cắt về vùng yêu cầu. Tọa độ dùng cho mặt nạ, nguồn tia và tâm sắc sai là **tọa độ ảnh đầy đủ**. Vì halo ≥ bán kính, kết quả tile giống từng bit kết quả cả ảnh ở vùng giữa (cùng tiêu chí d6c: tile giống từng bit trên 3 backend native).

Không có hiệu ứng không gian thì đường cũ chạy nguyên: mã và shader cũ không đổi, golden cũ không đổi, đầu ra giống từng bit bản trước.

## 3. Engine

- CPU (`reference/spatial.rs`): `prepare_spatial(recipe, masks) -> Vec<PreparedSpatial>`, `apply_spatial(&[PreparedSpatial], img: &mut ImageBuf (mã hóa f32/f64 theo kiểu hiện có), origin (x0, y0), full (W, H))`. `render_image_impl` và `render_region_with(_masks)` gọi sau khi render xong (vùng: render vùng mở rộng rồi cắt). `Prepared.fx` chỉ gồm kiểu điểm ảnh.
- GPU (`render.rs` và `shader.rs`): đường mới chỉ khi `prep.spatial` không rỗng. Render vùng mở rộng vào texture rgba16f tạm (đường cũ), rồi mỗi hiệu ứng không gian: (a) glow, halation: kernel tách sáng ghi texture rgba32f `H`, làm mờ ngang rồi dọc (hai kernel Gaussian rgba32f mới, cùng trọng số), kernel trộn; (b) soft, blur: làm mờ ngang và dọc `e`, kernel trộn; (c) rays: một kernel; (d) chroma: một kernel. Ghép nối giữa các hiệu ứng bằng hai texture rgba16f qua lại (ping-pong), kết quả cuối `copy_texture_to_texture` phần cắt sang texture đầu ra (đầu ra thêm cờ `COPY_DST`). Mặt nạ lấy từ mảng mặt nạ như hiệu ứng điểm ảnh: `mask_refs` = lớp vùng, hiệu ứng điểm ảnh, rồi hiệu ứng không gian; chỉ số của hiệu ứng không gian là `layers + fx + k`.
- `Prepared` và `OpSig` đường cũ không đổi hình dạng (chỉ ghi nhận số hiệu ứng không gian riêng).
- `edp-api` (xem trước CPU), `edp-auto render` (GPU, tile 2048), `edp-wasm::Editor` dùng `Renderer`/`render_with_masks` nên tự có; `.cube` bỏ hiệu ứng không gian như bỏ hiệu ứng khác. `edp-wasm::Editor::masks_for` thêm mặt nạ cho cả kiểu không gian (đã lấy theo `effects`, kiểm lại). `Recipe::needs_ai_masks` giữ.

## 4. Mẫu dựng sẵn mới (web, `effectsEdit.ts`)

Thêm 6 mẫu không gian và 4 mẫu dựng từ kiểu cũ (không đổi engine):

| Mẫu (id) | Kiểu và tham số chính |
|---|---|
| `glow` Glow | glow, màu trắng ấm (hue 40, sat 15), radius 30, threshold 50, intensity 60 |
| `soft` Soft focus | soft, radius 25, intensity 30 (đo e2e: ở 40 độ sáng trung bình tăng 18 bậc vì screen với bản mờ; 30 vẫn tăng khoảng 14) |
| `halation` Halation | halation, màu đỏ cam (hue 12, sat 85), radius 30, threshold 70, intensity 50 |
| `bgblur` Background blur | blur, radius 40, intensity 100, vùng giới hạn Background (feather 15) |
| `rays` Light rays | rays, màu vàng nhạt (hue 45, sat 25), x 80 y 15, length 50, threshold 60, intensity 70 |
| `chroma` Chromatic aberration | chroma, intensity 40 |
| `mist` Mist | linear (reach 80, angle 180 từ dưới), blend normal, màu trắng (sat 0, value 100), intensity 25 |
| `goldenhour` Golden hour | linear, add, màu vàng cam (hue 32, sat 70), angle 60, intensity 40 |
| `moody` Moody tint | uniform, multiply, màu xanh lam trầm (hue 215, sat 35, value 85), intensity 40 |
| `bluehour` Blue hour | gradient `linear` angle 0, screen, màu xanh (hue 220, sat 55), intensity 30 |

Hằng số trên là đề xuất. Giao diện: trường hình dạng theo kiểu (nhãn): glow/halation `radius` Radius, `threshold` Threshold; soft/blur `radius` Radius; rays `x,y` (núm kéo như flare), `length` Length, `threshold`; chroma không có trường hình dạng riêng. Ô Blend ẩn ở kiểu không gian. Nhóm menu Add effect: Light (…, Glow, Halation, Light rays), Look (…, Soft focus, Background blur, Chromatic aberration, Mist, Golden hour, Moody tint, Blue hour).

## 5. Lệnh từ khóa và AI
- Lexicon EN và VI thêm cụm cho 10 mẫu mới (ví dụ "phát sáng", "glow", "bloom", "mờ ảo", "soft focus", "xóa phông", "làm mờ nền", "blur the background", "tia sáng", "god rays", "sắc sai", "chromatic", "sương mù", "mist", "giờ vàng", "golden hour", "tông trầm"…).
- AI (d10d): prompt và schema thêm các `preset` mới (xem spec d10d).

## 6. Tiêu chí đạt
1. `edp-core`: kiểu mới đọc/ghi/kẹp/kiểm schema; hình dạng không gian = 1,0; test; schema JSON cập nhật.
2. CPU: ca giải tích (glow chỉ sáng thêm quanh vùng sáng và không đổi vùng tối xa; blur với mặt nạ Nền không đổi bit nào trong vùng Người; chroma không đổi tâm ảnh và ảnh xám phẳng; rays không đổi ảnh tối hoàn toàn; `a = 0` giống từng bit); `render_region` = cắt của `render` (giống từng bit) với mọi kiểu.
3. GPU so CPU trên 3 backend native: ΔE2000 tối đa ≤ 0,15, lệch 8-bit ≤ 1 ở ca có cả 6 kiểu; tile 2048 giống từng bit ảnh một lần; golden cũ và ảnh không có hiệu ứng không gian giống từng bit; `cargo check -p edp-wasm --target wasm32-unknown-unknown`.
4. Web: Vitest, `tsc`, build; e2e thật (Chrome và Edge, RAW thật): thêm Glow, Soft focus, Halation, Background blur (chỉ đổi ngoài người), Light rays, Chromatic aberration → ảnh đổi đúng, Undo trả ảnh, Editor khớp xem trước máy chủ (gộp khối 4×4 trung bình < 1,0), axe.
5. Tôi tự render từng mẫu trên RAW thật và xem ảnh (bài học d10a), chỉnh hằng số nếu xấu.
6. Duyệt bằng mắt của chủ dự án (`PENDING_OWNER`).

## 7. Giới hạn
- Làm trên không gian mã hóa nên Glow không "thấy" vùng cháy vượt 1 (đã kẹp); Gaussian thay cho bokeh đĩa; màu hiệu ứng là giá trị mã hóa (xấp xỉ khi xuất Display P3, AdobeRGB, ProPhoto, Rec.2020); xem trước ở độ phân giải nhỏ có σ tỷ lệ theo cạnh dài nên hình giống nhưng không giống từng điểm ảnh bản xuất.
- Mờ nền phụ thuộc mặt nạ Người 256×256 (viền có thể lem).
- Chi phí: mỗi hiệu ứng mờ thêm hai lượt Gaussian ở σ đến 4% cạnh dài; xuất ảnh lớn sẽ chậm hơn và dùng thêm VRAM (4 GB).
