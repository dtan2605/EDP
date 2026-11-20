# GĐ1b2 — Màu (saturation, vibrance, HSL, grading) và gamut mapping: thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-09 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-09); đã thực thi và đóng 2026-11-09 (kèm lần chỉnh 1 sau nhận xét)**; plan: `docs/superpowers/plans/2026-11-09-edp-gd1b2-color-gamut.md` (khai báo 10 điểm lệch spec khi lập plan, trong đó 3 điểm chỉnh điều mục 3.8: hướng đơn vị, hai bước Halley, ngưỡng trong gam 1e-6) |
| Thuộc | GĐ1, sub-project (b2) trong (b1) cân bằng trắng và tone (đã đóng 2026-11-09), (b2) màu và gamut mapping, (b3) phép cần halo |
| Dựa trên | `docs/specs/color-pipeline.md` mục 5, 6, 8, 9; `docs/specs/recipe-theme.md` mục 2, 3; `docs/specs/recipe.schema.json` (`hsl`, `grade`); FR-014 (`docs/srs/srs.md`); kết quả `docs/gd1/GD1b1-results.md`; spec GĐ1a mục 3.3 (điểm tạm P2); spec (b1) mục 3.6, 6 |
| Quyết định của chủ dự án đã nhận | phương án A (Oklab L) cho contrast và đường cong, xóa phương án B (2026-11-09); **gamut mapping dùng thuật toán Ottosson adaptive L0 (L0 = 0,5, alpha 0,05), đích sRGB** (2026-11-09); thiết kế mục 3 được duyệt trong hội thoại 2026-11-09 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Cài các công thức mà `color-pipeline.md` mục 5 ghi "Chốt ở GĐ1" cho vibrance, saturation, HSL 8 dải và color grading; đóng điểm tạm **P2** (xử lý màu ngoài gam sRGB, hiện đang cắt từng kênh, làm lệch hue) bằng gamut mapping giữ hue; dọn phương án B khỏi mã. Mọi công thức là **đề xuất do trợ lý thiết kế** (không phải hành vi của phần mềm khác) trừ thuật toán gamut mapping (nguồn công bố, mục 3.8); tham số thẩm mỹ chỉnh theo mắt chủ dự án.

## 2. Phạm vi

**Trong phạm vi**
1. Xóa phương án B (`ToneSpace::PerChannelSrgb`) và mọi mã chỉ phục vụ so cạnh A/B; kết quả A của (a) và (b1) phải giữ nguyên (mục 4, kiểm 0).
2. Mở rộng `Recipe` ở `edp-core`: `color.saturation`, `color.vibrance`, `color.hsl.{red, orange, yellow, green, aqua, blue, purple, magenta}.{hue, sat, lum}`, `color.grade.{shadows, midtones, highlights}.{hue, sat, lum}`, `color.grade.blending`, `color.grade.balance`, đúng khoảng giá trị trong `recipe.schema.json` và `recipe-theme.md` mục 3, kèm `validate()`.
3. Các phép màu trong OkLCh: saturation, vibrance, HSL, grading (mục 3.3 đến 3.7).
4. Gamut mapping Ottosson cho đích sRGB, đặt trước LUT (mục 3.8).
5. Shader, bản tham chiếu CPU f64 độc lập, test tính chất, golden, 5 backend như (a) và (b1).
6. Gói ảnh duyệt bằng mắt cho các phép mới và cho gamut mapping (mục 3.10).

**Ngoài phạm vi**
- Clarity, sharpen, denoise, tile có halo (phần (b3)); `base.wb.mode = auto`, decode RAW trong Rust (phần (c)).
- Gamut mapping cho đích khác sRGB (Display P3, AdobeRGB, ProPhoto, Rec.2020) và nhúng ICC (phần (d)).
- Lớp cục bộ `layers[]` và mask (GĐ3). Ràng buộc thiết kế: mỗi phép màu là hàm thuần của pixel và tham số, để GĐ3 trộn theo `opacity × mask` mà không viết lại.
- LUT (đã có ở (a)); API, UI.
- Làm mịn gam hay gamut compression (nén mềm dần trước biên); chỉ làm clipping như thuật toán đã chọn.

## 3. Thiết kế

### 3.1 Thứ tự phép (theo `recipe-theme.md` mục 2, không đổi)

cân bằng trắng → phơi sáng → vùng tông → contrast → đường cong → **saturation → vibrance → HSL → grading → gamut mapping** → LUT → biến đổi đầu ra. Phép màu và grading chạy trong OkLCh: Rec.2020 tuyến tính → Oklab (ma trận M1, M2 đã có ở `reference/color.rs`) → (L, C, h) → phép → Oklab → Rec.2020. Recipe mặc định cho các trường mới thì các phép vắng mặt (`None`), kết quả giữ nguyên.

### 3.2 Recipe mở rộng (`edp-core`)

Trường và khoảng giá trị theo `recipe.schema.json`: `saturation`, `vibrance`, `hsl.<dải>.{hue,sat,lum}` và `grade.<vùng>.lum`, `grade.balance` trong −100 đến +100; `grade.<vùng>.hue` 0 đến 360; `grade.<vùng>.sat` 0 đến 100; `grade.blending` 0 đến 100, mặc định 50. Mọi trường vắng mặt là 0 (riêng `blending` là 50). `validate()` từ chối giá trị ngoài khoảng như ở (b1).

### 3.3 Hàm dùng chung

- `h` là hue OkLCh theo độ, `h = atan2(b, a)` trong [0, 360). `C = sqrt(a² + b²)`.
- Cổng chroma `γ(C) = smoothstep(0, GATE_C, C)` với `GATE_C` đề xuất 0,02: gần xám thì hue không có nghĩa nên các phép dựa trên hue được tắt dần về 0. Xám không bao giờ đổi hue hay bị tô màu bởi HSL hoặc vibrance.
- `smoothstep` như (b1).

### 3.4 Saturation

`C' = C · (1 + s/100)`, `s ∈ [−100, +100]`. `s = −100` cho ra xám (C' = 0) cùng L; `s = 0` là đồng nhất; `s = +100` gấp đôi chroma. L và hue giữ nguyên (theo cấu tạo).

### 3.5 Vibrance

`C' = C · (1 + (v/100) · w_c(C) · w_h(h))`, `v ∈ [−100, +100]`.
- `w_c(C) = 1 − smoothstep(VIB_C_LO, VIB_C_HI, C)`: màu ít bão hòa chịu tác động nhiều hơn màu đã bão hòa (đề xuất `VIB_C_LO = 0,04`, `VIB_C_HI = 0,20`).
- `w_h(h) = 1 − VIB_SKIN_PROTECT · bump(h − VIB_SKIN_HUE; VIB_SKIN_HALF)` với `bump(d; H) = 0,5 · (1 + cos(π d / H))` khi `|d| < H`, còn lại 0, d tính theo hiệu hue vòng tròn (đề xuất `VIB_SKIN_HUE = 55°`, `VIB_SKIN_HALF = 25°`, `VIB_SKIN_PROTECT = 0,5`). Đây là "giảm tác động quanh dải hue của da" ở `color-pipeline.md` mục 5.
- Hệ số nhân luôn ≥ 0 với mọi `v` trong khoảng (vì `w_c · w_h ≤ 1`).

Thứ tự trong cùng bước: saturation trước, vibrance sau.

### 3.6 HSL 8 dải

- Tám tâm hue `H_k` (theo thứ tự tăng quanh vòng tròn: red, orange, yellow, green, aqua, blue, purple, magenta) là hue OkLCh của tám màu sRGB tham chiếu: đỏ (1,0,0), cam (1,0.5,0), vàng (1,1,0), lục (0,1,0), aqua (0,1,1), lam (0,0,1), tím (0.5,0,1), magenta (1,0,1), **đo bằng lệnh khi cài đặt** và ghi vào bảng hằng số (không chép từ trí nhớ). Đây là đề xuất, chỉnh theo mắt.
- Trọng số: hue `h` nằm giữa hai tâm kề nhau `H_i ≤ h < H_{i+1}` (vòng tròn), `t = (h − H_i)/(H_{i+1} − H_i)`, `w_i = 0,5·(1 + cos(π t))`, `w_{i+1} = 1 − w_i`, các dải khác 0. Tổng trọng số luôn 1 (không hở giữa các dải), bằng 1 tại đúng tâm và 0 tại tâm dải kề.
- Với `γ = γ(C)`:
  `h' = h + γ · Σ w_k · (hue_k/100) · HSL_HUE_RANGE`;
  `C' = C · (1 + Σ w_k · (sat_k/100))`;
  `L' = L + γ · Σ w_k · (lum_k/100) · HSL_LUM_RANGE`.
  Đề xuất `HSL_HUE_RANGE = 30°`, `HSL_LUM_RANGE = 0,15`. Trọng số lấy theo hue gốc (trước khi dịch hue).
- Một dải có `hue = sat = lum = 0` không tác động; chỉ đặt một dải thì pixel có hue ở tâm các dải khác không đổi.

### 3.7 Color grading

- Ba bánh xe `shadows`, `midtones`, `highlights`, mỗi bánh có `hue` (độ, cùng quy ước hue OkLCh với mục 3.3), `sat` (0 đến 100), `lum` (−100 đến +100).
- Trọng số theo L của pixel: `w_s(L)` (giảm dần theo L), `w_h(L)` (tăng dần theo L), `w_m = clamp(1 − w_s − w_h, 0, 1)`; các hàm là smoothstep với hai ranh giới quanh tâm `c = 0,5 − GRADE_BALANCE_RANGE · balance/100` lệch ±`GRADE_SPREAD`, độ rộng mỗi ranh giới tăng tuyến tính với `blending` từ `GRADE_WIDTH_MIN` (blending 0) đến `GRADE_WIDTH_MAX` (blending 100). `balance` dương làm vùng highlights lan xuống phần tối hơn. Mỗi trọng số thuộc [0, 1] và `w_s + w_h ≤ 1` (test). Đề xuất: `GRADE_BALANCE_RANGE = 0,25`, `GRADE_SPREAD = 0,20`, `GRADE_WIDTH_MIN = 0,05`, `GRADE_WIDTH_MAX = 0,25`.
- Với mỗi bánh x có trọng số `w_x`: `(a, b) += GRADE_MAX_CHROMA · (sat_x/100) · w_x · (cos h_x, sin h_x)` và `L += GRADE_LUM_RANGE · (lum_x/100) · w_x`, tổng ba bánh. Đề xuất `GRADE_MAX_CHROMA = 0,06`, `GRADE_LUM_RANGE = 0,10`. Grading tô cả màu xám (khác HSL), đúng nghĩa của bánh màu.
- Bánh xe có `sat = 0` và `lum = 0` không tác động.

### 3.8 Gamut mapping (Ottosson adaptive L0, đích sRGB)

- **Nguồn:** Björn Ottosson, "sRGB gamut clipping", https://bottosson.github.io/posts/gamutclipping/ (đăng 25 tháng 1 năm 2021). Mã nguồn trên trang theo **giấy phép MIT** (Copyright (c) 2021 Björn Ottosson); mã phải ghi nguồn và nội dung giấy phép ở đầu tệp. Giấy phép cho phép dùng nội bộ nghiên cứu (NFR-016).
- **Thuật toán:** giữ hue, chỉ đổi L và C, chiếu theo đường thẳng về điểm (L0, 0) trên trục xám với `L0` thích nghi: `Ld = L − 0,5`, `e1 = 0,5 + |Ld| + α·C`, `L0 = 0,5 · (1 + sgn(Ld) · (e1 − sqrt(e1² − 2|Ld|)))`, `α = 0,05` (giá trị tác giả khuyến nghị làm mặc định). Giao điểm với biên gam sRGB tính bằng công thức của tác giả (xấp xỉ đa thức cho độ bão hòa tối đa theo hue cộng một bước Halley, rồi một bước Halley cho giao điểm đường chiếu). Trang ghi rõ mã chỉ cho sRGB (hằng số riêng của sRGB).
- **Ghép vào pipeline:** pixel Rec.2020 tuyến tính → sRGB tuyến tính (ma trận đã có). Nếu mọi kênh nằm trong [0, 1] thì **trả về nguyên giá trị**, không tính gì (pixel trong gam không đổi, bit-exact). Ngược lại chuyển sang Oklab theo ma trận chính của tác giả cho sRGB (dùng cùng hằng số với các hệ số giao điểm để tự nhất quán), chiếu, rồi về sRGB tuyến tính và Rec.2020. Ma trận Oklab của tác giả cho sRGB và ma trận M1, M2 của dự án (qua XYZ) cùng một định nghĩa nhưng làm tròn khác nhau; sai khác phải đo và khai báo (đã biết một chênh khoảng 1,2e-4 ở trắng, chưa điều tra, xem `GD1a-results.md`).
- **Vị trí:** ngay sau grading, trước LUT, **luôn bật**, thay cho phép cắt từng kênh ở P2. Phép cắt từng kênh còn lại ở đầu ra và trước tra LUT chỉ như bảo vệ sai số làm tròn float. Giá trị HDR (lớn hơn 1) và âm đi qua cùng một thuật toán; yêu cầu: không sinh NaN hay vô cực với mọi đầu vào hữu hạn (test).
- **Hệ quả cho golden:** ca (a) và (b1) có pixel nằm ngoài gam sRGB sẽ cho kết quả khác golden cũ (gamut mapping thay cắt từng kênh); ca chỉ gồm pixel trong gam giữ nguyên. Plan sinh lại golden, giữ bản cũ để đối chiếu và ghi rõ ca nào đổi (mục 4, kiểm 0b).

### 3.9 Kiến trúc engine

- Giữ **một compute pass hợp nhất** (spec GĐ1a mục 3.4). `OpSig` thêm cờ cho saturation/vibrance, HSL, grading; gamut mapping luôn có trong shader. Tham số trong uniform (mảng HSL 8×3, ba bánh grading, các hệ số).
- WGSL không có `cbrt`: dùng `pow(x, 1/3)` cho giá trị dương và xử lý dấu; có `atan2`, `sin`, `cos`. Hue được tính bằng `atan2`.
- Bản tham chiếu CPU f64 viết độc lập từng công thức mới. **Riêng gamut mapping:** tham chiếu **không** dùng xấp xỉ đa thức, bước Halley hay công thức cusp của tác giả; nó tìm giao điểm đường chiếu với biên gam bằng **chia đôi** trên cùng đường chiếu (cùng công thức `L0`, cùng ma trận Oklab của tác giả), nên kiểm được phần dễ chép sai nhất. Khai báo trong kết quả: `L0` dùng chung công thức.
- Kiểm hằng số chép từ trang của tác giả (do công cụ đọc, không phải tải trực tiếp): ma trận Oklab-sRGB của tác giả phải khớp nghịch đảo suy ra từ M1, M2 trong sai số khai báo; các hệ số cusp phải khớp độ bão hòa tối đa tìm bằng chia đôi trên lưới hue (test).

### 3.10 Gói ảnh duyệt bằng mắt

- Ví dụ `review_pack` (mở rộng của (b1)) ghi PNG vào `target/review/b2/`: saturation và vibrance ở −100, −50, 0, +50, +100; mỗi dải HSL ở hue, sat, lum (−100, 0, +100); bánh xe grading (ba vùng, vài hue); `blending` và `balance`; trên ảnh tổng hợp (dải xám, gradient, bảng 24 màu, và bảng màu tổng hợp bão hòa cao để thấy gamut mapping) và trên ảnh RAW do chủ dự án chọn.
- Riêng gamut mapping: cặp trước/sau (cắt từng kênh cũ so với Ottosson) trên bảng bão hòa cao và trên contrast +100.
- Cầu nối RAW tạm của (b1) (`tools/raw-bridge/raw_to_f32.py`) tái dùng. **Chủ dự án chọn tệp RAW dùng**; trợ lý không mở ảnh người, chỉ ghi tệp ra máy để chủ dự án xem (CLAUDE.md quy tắc 9).
- Bằng chứng duyệt: chủ dự án xem và nêu (qua hội thoại) tham số cần chỉnh; trợ lý chỉnh rồi sinh lại gói đến khi chủ dự án chốt. Ghi `PENDING_OWNER` đến khi đó.

## 4. Kiểm chứng

**Kiểm 0 (xóa phương án B):** sau khi xóa B, golden của các ca A giữ **giống từng byte** với golden hiện có; số đo (a) (ΔE2000 0,099952, lệch 1 bậc) và (b1) cho các ca A giữ nguyên; test của B bị xóa cùng B, không để lại test vô nghĩa.
**Kiểm 0b (hệ quả gamut mapping):** liệt kê các ca golden đổi do gamut mapping; ca không có pixel ngoài gam sRGB giữ giống từng byte.

**Test tính chất tự động** (CPU f64 và GPU, ảnh tổng hợp): (1) trường mới ở 0 thì kết quả giống (b1) với ca trong gam; (2) saturation: `−100` cho C = 0 và L giữ nguyên, `0` đồng nhất, hue và L giữ nguyên, đơn điệu theo `s`; (3) vibrance: hệ số nhân ≥ 0 với mọi `v` trong khoảng, tác động giảm khi C tăng, tại hue da nhỏ hơn tại hue khác cùng C, xám không đổi; (4) HSL: tổng trọng số bằng 1 và thuộc [0, 1] với mọi hue (lưới mịn), bằng 1 tại tâm và 0 tại tâm kề, xám không đổi, chỉ đặt một dải thì pixel ở tâm dải khác không đổi, chiều dịch hue đúng dấu, `lum` chỉ đổi L, `sat` chỉ đổi C; (5) grading: trọng số thuộc [0, 1] và `w_s + w_h ≤ 1`, bánh `sat = lum = 0` không tác động, xám bị tô đúng hướng hue của bánh, `blending` và `balance` đổi đúng chiều; (6) gamut mapping: mọi đầu ra nằm trong [0, 1] sRGB (trong sai số float khai báo), pixel trong gam không đổi từng bit, hue Oklab giữ (sai lệch dưới ngưỡng khai báo), liên tục khi đi qua biên gam (không nhảy), không NaN/vô cực với đầu vào cực trị (HDR, âm, xám, `C` rất nhỏ), khớp tham chiếu chia đôi trong sai số khai báo; (7) khoảng −100 đến +100 và các khoảng khác: ngoài khoảng bị `validate()` từ chối.
**So CPU f64 và giữa backend** theo dung sai của (a): ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1, tile giống từng bit; 3 backend native và Chrome, Edge; golden mới (sinh từ NVIDIA Vulkan, đã được chủ dự án chấp nhận ở (a)); ca biên: mỗi thanh ở ±100, tổ hợp mọi phép, ảnh bão hòa cao ngoài gam. Nếu GPU lệch hơn dung sai (đặc biệt `atan2`, `cos`, `pow` trong f32), điều tra nguyên nhân, không nới dung sai.
**Duyệt bằng mắt:** mục 3.10; `PENDING_OWNER` đến khi chủ dự án chốt.

## 5. Tiêu chí ra của (b2)

1. Phương án B đã xóa; kiểm 0 và 0b đạt và được ghi.
2. `cargo test --workspace` đạt; build `wasm32` đạt.
3. Test tính chất mục 4 đạt trên CPU và GPU.
4. GPU khớp CPU f64 trên 5 backend trong dung sai; tile giống từng bit.
5. Nguồn gamut mapping có URL, giấy phép ghi trong mã và tài liệu; hằng số đã đối chiếu độc lập (mục 3.9).
6. **Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số**; trước đó `PENDING_OWNER`, (b2) chưa được tuyên bố đóng.
7. `docs/gd1/GD1b2-results.md` và `GD1b2.json` ghi mọi số đo; mọi giá trị là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER` (CLAUDE.md quy tắc 4); khai báo điểm lệch spec và giới hạn của bằng chứng.

## 6. Rủi ro và câu hỏi mở

| Điều | Cách xử lý |
|---|---|
| Mã Ottosson do công cụ đọc lại, có thể chép sai | tham chiếu chia đôi độc lập và test hằng số (mục 3.9); báo cáo nêu rõ cách đọc |
| Thuật toán chỉ cho sRGB | phạm vi (b2) chỉ sRGB; đích khác ở (d), khai báo |
| Lệch nhỏ giữa ma trận Oklab của tác giả và M1, M2 của dự án | đo và khai báo; gamut mapping dùng ma trận của tác giả để tự nhất quán |
| Hue không ổn định gần xám trên GPU f32 | cổng `γ(C)` tắt các phép dựa trên hue; ca biên gần xám trong test |
| `atan2`, `cos`, `pow` f32 trên GPU khác f64 CPU làm ΔE2000 vượt dung sai | điều tra nguyên nhân, không nới dung sai; ghi nếu phải đổi công thức |
| Golden cũ đổi do gamut mapping | giữ bản cũ, liệt kê ca đổi, chủ dự án đã được báo trước (2026-11-09) |
| Tâm hue da (55°), tâm 8 dải, biên độ HSL và grading là tham số đề xuất, chưa thử bằng mắt | vòng duyệt có giới hạn; không dùng ảnh người để chỉnh trong phiên của trợ lý, chủ dự án tự xem trên ảnh của mình (CLAUDE.md quy tắc 9) |
| Quy ước hue của bánh xe grading (hue OkLCh) có thể không khớp ý đồ hue trong `themes.md` (ví dụ shadows 340, midtones 30) | ghi như giả định; kiểm khi chỉnh theme ở giai đoạn sau |
| Giữ hàm thuần cho GĐ3 (lớp cục bộ) | ràng buộc thiết kế mục 2; không có mask ở (b2) |

## 7. Quy tắc làm việc

- Code do subagent Haiku 5.5 viết, mô hình chính lập plan và duyệt; mã trong plan được biên dịch và chạy trước khi giao, như (a) và (b1).
- Mọi số liệu lấy từ lệnh đã chạy hoặc nguồn chính thức có URL; thiếu thông tin thì hỏi chủ dự án (CLAUDE.md quy tắc 2, 4).
- Không sửa `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); thay đổi đi qua Change Request.
- Không `git init`, không commit; công cụ Write cho `.rs`, `.wgsl`, `.md`, `.toml`; không `Set-Content`/`Out-File`.
- Ảnh người: không mở, không gửi ra ngoài máy; chỉ ảnh tổng hợp và RAW do chủ dự án chọn, kết quả ghi cục bộ.
