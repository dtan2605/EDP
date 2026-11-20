# GĐ1b3b — Khử nhiễu (non-local means): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-10 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-10); đã thực thi 2026-11-12, tiêu chí 5 (duyệt bằng mắt) chủ dự án chốt 2026-11-12, GĐ1b3b đóng; kết quả `docs/gd1/GD1b3b-results.md`**; thiết kế mục 3 đã được duyệt trong hội thoại 2026-11-10; chủ dự án chọn non-local means cho luma; plan: `docs/superpowers/plans/2026-11-10-edp-gd1b3b-denoise.md`. **Mở rộng phạm vi theo yêu cầu của chủ dự án (2026-11-10):** thêm mục 3.8, sửa lệch gamut mapping có sẵn từ (b2) |
| Thuộc | GĐ1, sub-project (b3b) trong (b3); (b3a) đã đóng 2026-11-10 |
| Dựa trên | `docs/specs/recipe-theme.md` mục 2, 3 (giai đoạn 2b; `detail.denoise.luma/chroma`); `docs/specs/recipe.schema.json` (`detail.denoise`); `docs/specs/themes.md` (giá trị khử nhiễu của 5 chủ đề); `docs/specs/color-pipeline.md` mục 1, 2, 8; `docs/architecture/architecture.md` mục 6 (tile và halo); FR-014 (`docs/srs/srs.md`); spec và kết quả (b3a): `docs/superpowers/specs/2026-11-09-edp-gd1b3a-clarity-sharpen-design.md`, `docs/gd1/GD1b3a-results.md` |
| Quyết định của chủ dự án đã nhận | tách (b3) thành (b3a) rồi (b3b) (2026-11-09); luma dùng non-local means (2026-11-10); thiết kế mục 3 duyệt trong hội thoại 2026-11-10 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Cài giai đoạn **2b khử nhiễu** (`detail.denoise.luma`, `detail.denoise.chroma`) bằng hạ tầng nhiều lượt và halo của (b3a). Công thức là **đề xuất của trợ lý** (không phải hành vi của phần mềm khác); tham số thẩm mỹ chỉnh theo mắt chủ dự án.

## 2. Phạm vi

**Trong phạm vi**
1. Mở rộng `Recipe` ở `edp-core`: `detail.denoise.{luma, chroma}` (0 đến 100, mặc định 0) kèm `validate()`. Trường này hiện bị bỏ qua khi đọc.
2. Lượt `Den` (cân bằng trắng, phơi sáng, đổi sang Oklab, ghi f32) và lượt **non-local means** (mục 3.3) trong pipeline nhiều lượt, đặt đúng thứ tự `recipe-theme.md` mục 2 (sau phơi sáng, trước vùng tông).
3. Halo của khử nhiễu cộng vào halo của clarity và sharpen; render theo tile giống từng bit với ảnh nguyên.
4. Bản tham chiếu CPU f64 độc lập, test tính chất trên nhiễu tổng hợp, test tile có halo, golden, 3 backend native và hai trình duyệt như (a) đến (b3a).
5. Gói ảnh duyệt bằng mắt (mục 3.7) trên ảnh nhiễu nhất và một ảnh sạch.
6. Sửa lệch gamut mapping giữa GPU và tham chiếu CPU gần cusp xanh dương, có sẵn từ (b2) (mục 3.8), kèm test quét màu dày và golden sinh lại.

**Ngoài phạm vi**
- Tự ước lượng mức nhiễu theo ảnh hoặc ISO, tự chọn cường độ: thuộc `edp-analyze` (GĐ2). Thanh kéo là cường độ tuyệt đối.
- Khử nhiễu trên dữ liệu thô của cảm biến (trước demosaic): thuộc phần (c) decode RAW trong Rust, nếu sau này cần.
- Lọc nhiều lượt cho vệt màu rất to (blotch): ghi nhận nếu duyệt thấy chưa đủ, không làm trong (b3b) (mục 6).
- Mask và lớp cục bộ (GĐ3), decode RAW (c), xuất file (d), API, UI.

## 3. Thiết kế

### 3.1 Thứ tự phép

cân bằng trắng → phơi sáng → **khử nhiễu (2b)** → vùng tông → contrast và đường cong → clarity → … (phần còn lại như (b3a)). Recipe có `denoise.luma = 0` **và** `denoise.chroma = 0` thì phép vắng mặt: không thêm lượt nào, kết quả giống từng bit với hiện tại, golden hiện có (378 tệp) giữ giống từng byte.

### 3.2 Recipe mở rộng (`edp-core`)

`detail.denoise.luma` và `detail.denoise.chroma`: 0…100, mặc định 0. Ngoài khoảng bị `validate()` từ chối; trường vắng mặt là mặc định. Hai thanh là cường độ tuyệt đối: ảnh tăng sáng nhiều thì nhiễu cũng tăng, người dùng tự chọn mức; chọn tự động thuộc GĐ2.

### 3.3 Thuật toán (không gian Oklab, sau phơi sáng)

Làm trên (L, a, b) của ảnh sau cân bằng trắng và phơi sáng. Không cần bước ổn định phương sai riêng vì L của Oklab là căn bậc ba; số đo ở mục 3.6 cho thấy σ của L gần như không đổi theo độ sáng.

Với mỗi pixel `p`, cửa sổ tìm `q = p + o`, `o` chạy hàng rồi cột trong `[−R_s, +R_s]²` (`R_s = DN_SEARCH_R`), mảnh `[−R_p, +R_p]²` (`R_p = DN_PATCH_R`). Giá trị ứng viên là pixel tại `clamp(p + o)`; mỗi pixel của mảnh tại `p + u` và `p + o + u` được kẹp từng toạ độ về pixel biên ảnh (không kẹp `p + o` trước rồi cộng `u`). Mọi tổng chạy theo thứ tự cố định (hàng rồi cột) để tile và ảnh nguyên giống từng bit.

- Khoảng cách mảnh: `dL² = mean_u (L(p+u) − L(q+u))²`, `dC² = mean_u [(a(p+u) − a(q+u))² + (b(p+u) − b(q+u))²]`, trung bình trên `(2R_p+1)²` điểm.
- **Luma:** `h_L = (luma/100) · DN_H_LUMA_MAX`; `w_L = exp(−dL² / h_L²)`; `L' = Σ w_L · L(q) / Σ w_L`. `luma = 0` thì `L' = L`.
- **Chroma:** `h_C = (chroma/100) · DN_H_CHROMA_MAX`; `w_C = exp(−(dL² + dC²) / h_C²)`; `(a', b') = Σ w_C · (a, b)(q) / Σ w_C`. `chroma = 0` thì `(a', b') = (a, b)`. Khoảng cách chung ba kênh giữ cạnh màu: nơi có cạnh màu thật, `dC²` lớn nên không trộn qua cạnh.
- Điểm giữa (`o = 0`) có `d = 0` nên `w = 1`.
- Điểm xuất phát (đề xuất, chủ dự án chỉnh bằng mắt): `DN_SEARCH_R = 5` (cửa sổ 11×11), `DN_PATCH_R = 2` (mảnh 5×5), `DN_H_LUMA_MAX = 0,035`, `DN_H_CHROMA_MAX = 0,08` (đơn vị của L, a, b Oklab). Căn cứ: mục 3.6. Giá trị luma ban đầu là 0,05; chủ dự án duyệt gói ảnh NEF ngày 2026-11-12 (luma dùng được tối đa cột 4 = luma 70, cột 100 quá mạnh; chroma 100 vẫn ổn) nên hạ còn 0,05 × 0,7 = 0,035 để thanh luma 100 bằng mức cột 4.

### 3.4 Kiến trúc engine

- **Các lượt khi có khử nhiễu:** (1) `Den`: đọc nguồn, cân bằng trắng, phơi sáng, đổi sang Oklab, ghi `Lab` (RGBA f32) trên vùng `rect0`; (2) non-local means: đọc `Lab`, ghi `Lab'` trên vùng nhỏ hơn mỗi phía `DN_SEARCH_R + DN_PATCH_R` (= 7 px); (3) các lượt hiện có của (b3a) (hoặc lượt hợp nhất khi không có clarity và sharpen) đọc `Lab'` (đổi lại RGB) thay vì nguồn cộng cân bằng trắng cộng phơi sáng. Không có khử nhiễu thì không có lượt (1), (2) và các lượt sau giữ đúng mã hiện tại.
- **Halo:** vùng `rect0` = vùng cần ra mở rộng `(DN_SEARCH_R + DN_PATCH_R)` cộng halo của clarity và sharpen mỗi phía (cắt theo biên ảnh). Mỗi lượt chỉ đọc ô nằm trong vùng đầu vào của nó nên kẹp biên nội bộ không bao giờ được dùng; chỉ kẹp ở biên ảnh thật. Kết quả: tile **giống từng bit** với ảnh nguyên, kể cả tile nhỏ hơn halo.
- **Định dạng:** `Lab` và `Lab'` là RGBA f32. Lấy ảnh vào và ảnh ra vẫn f16 theo ADR-005; bản CPU f64 nhận ảnh vào đã qua f16 như (a).
- **Pipeline:** `OpSig` thêm `denoise: bool` (đúng khi `luma > 0` hoặc `chroma > 0`); pipeline non-local means riêng (như pipeline làm mờ của (b3a)); `h_L`, `h_C` và các bán kính nằm trong uniform hoặc hằng số WGSL.
- **Bản tham chiếu CPU:** `reference/denoise.rs`, f64, viết thẳng từ định nghĩa mục 3.3 (không chia sẻ mã với shader). Phép ngoài khử nhiễu giữ nguyên mô hình (b3a): phép có hàng xóm định nghĩa trên cả ảnh, vùng là phần cắt.

### 3.5 Giới hạn đã biết

- Khử nhiễu trên ảnh đã demosaic và đã qua cân bằng trắng của rawpy (cầu nối hiện tại), không phải nhiễu thô của cảm biến, nên có thể khác kết quả của phần mềm khác. Không tuyên bố tương đương phần mềm nào.
- Chroma một lượt có thể chưa xóa hết vệt màu to (blotch).
- Chi phí lớn: `(2·R_s+1)² · (2·R_p+1)² = 3025` phép so sánh mỗi pixel ở điểm xuất phát. Đo ở mục 4; chưa có ngưỡng (DEC-018).

### 3.6 Số đo căn cứ cho tham số (lệnh đã chạy 2026-11-10)

Ước lượng σ nhiễu bằng độ lệch tuyệt đối trung vị (MAD, nhân 1,4826) của Laplacian 4 láng giềng chia `√20`, theo dải L của Oklab, trên ảnh đã chuyển bằng `tools/raw-bridge/raw_to_f32.py --long-edge` (1400 đến 1600 px, trung bình khối). Phép đo **bao gồm cả chi tiết thật** nên là cận trên; ảnh đã thu nhỏ nên nhiễu thấp hơn nhiễu ở độ phân giải gốc. Tập lệnh: `E:\tools\tmp\noise_lab.py`.

| Ảnh | σ_L | σ_a | σ_b |
|---|---|---|---|
| `DSC_0995.NEF` +2 EV | 0,0113 đến 0,0151 (L từ 0,05 đến 1) | 0,0070 đến 0,0144 | 0,0098 đến 0,0195 |
| `DSC_0995.NEF` 0 EV | 0,0066 đến 0,0089 | 0,0035 đến 0,0080 | 0,0050 đến 0,0105 |
| `KIM09957 BANG LANG TIM.arw` +0,5 EV | 0,0013 đến 0,0016 | 0,0007 đến 0,0014 | 0,0007 đến 0,0011 |

Nhận xét: σ_L gần như không đổi theo độ sáng (hỗ trợ cách làm thẳng trên L, không cần ổn định phương sai riêng); NEF nhiễu hơn ARW khoảng 8 đến 10 lần. `DN_H_LUMA_MAX = 0,05` ban đầu xấp xỉ 4 lần σ_L của NEF +2 EV (nay 0,035 sau duyệt bằng mắt, xem mục 3.3), `DN_H_CHROMA_MAX = 0,08` xấp xỉ 4 đến 6 lần σ_a và σ_b: **đề xuất khởi đầu**; giá trị luma đã chỉnh theo mắt chủ dự án, chroma được duyệt ở mức này trên gói thử.

### 3.7 Gói ảnh duyệt bằng mắt (gọn)

Trên **ảnh RAW ở độ phân giải đầy đủ của nguồn** (nhiễu chỉ thấy đúng ở độ phân giải gốc; ảnh thu nhỏ trung bình khối làm mất nhiễu): mặc định `DSC_0995.NEF`, +2 EV, vùng tối và vùng da; kèm `KIM09957 BANG LANG TIM.arw` (+0,5 EV) để kiểm chứng không mất chi tiết ở ảnh sạch. Các hàng: luma 0, 20, 40, 70, 100 (chroma 0); chroma 0, 20, 40, 70, 100 (luma 0); tổ hợp theo giá trị chủ đề trong `themes.md` (luma 10 đến 20, chroma 20 đến 25) và một tổ hợp mạnh; phóng 3 lần vùng tối và vùng cạnh. Cách chấm "theo cột trên từng hàng" như (b2). Hướng dẫn chấm chroma (cần thấy, không được thấy, cách chọn cột, cách tôi chỉnh tham số theo câu trả lời): `docs/gd1/GD1b3b-huong-dan-duyet-chroma.md`.

### 3.8 Sửa giao điểm gamut mapping (có sẵn từ (b2); mở rộng phạm vi theo yêu cầu của chủ dự án 2026-11-10)

Phát hiện khi thử khử nhiễu: ở dải hue khoảng 263,5° đến 266,5° (cusp của xanh dương sRGB), với màu ngoài gam sRGB, shader dùng bước Halley đơn của tác giả cho giao điểm với biên gam và cho `t > 1` (điểm nằm ngoài đường chiếu, sai), lệch tham chiếu CPU (quét rồi chia đôi) tối đa 46,5 bậc 8-bit (lưới 7200 màu; 219 màu lệch từ 2 bậc; quét thô 14400 màu bước hue 0,5° không thấy).

Sửa: shader tìm giao điểm **đầu tiên** của đường chiếu `L = L0 (1 − t) + t L1`, `C = t C1` với biên gam bằng quét `GAMUT_SCAN_STEPS` bước đều tìm t đầu tiên ra ngoài gam rồi chia đôi `GAMUT_BISECT_STEPS` lần, trả về cận phía trong gam: cùng định nghĩa với `clip_bisect` (tham chiếu của dự án, quét 512 bước rồi chia đôi 80 lần). Giá trị: `GAMUT_SCAN_STEPS = 256` (64 vẫn lệch 34 bậc ở một màu có khoảng vào lại gam rộng 0,011 trên đường chiếu; 256 và 512 cho kết quả như nhau trên 7200 màu), `GAMUT_BISECT_STEPS = 20`. Bỏ đa thức cusp và bước Halley khỏi shader (bản chép của tác giả `clip_halley` vẫn nằm ở `reference/gamut.rs` để chẩn đoán). Các phần khác của gamut mapping không đổi (L0 thích ứng, hướng đơn vị, ngưỡng trong gam).

Tác động: kết quả đổi rất nhỏ ở pixel ngoài gam (so golden cũ: ΔE2000 tối đa 0,119, lệch 8-bit tối đa 1, trên các tệp golden đổi), nên golden **sinh lại** và ghi rõ; chi phí tính tăng ở pixel ngoài gam (đo ở mục 4).

## 4. Kiểm chứng

**Kiểm 0:** golden hiện có (378 tệp) giữ **giống từng byte** khi `luma = 0` và `chroma = 0`, kiểm sau khi cài khử nhiễu và trước khi sửa gamut mapping (mục 3.8, vốn đổi ít byte ở pixel ngoài gam). Sau khi sửa gamut mapping, golden sinh lại; ghi số tệp đổi và sai khác lớn nhất so với golden trước (bằng `golden_delta`).

**Test gamut mapping (mục 3.8):** quét màu dày (hue 0 đến 359,5° bước 0,5° × 5 mức L × 4 mức C = 14400 màu; quét hẹp hue 263,5° đến 266,49° bước 0,01° × 4 mức L × 6 mức C = 7200 màu): GPU khớp tham chiếu CPU trong dung sai trên 3 backend native và hai trình duyệt; test phải **hỏng trước khi sửa** (đã quan sát: ΔE2000 4,99, lệch 47 bậc ở quét hẹp).

**Test tính chất** (CPU f64 và GPU, nhiễu tổng hợp có hạt giống cố định): (1) ảnh phẳng không đổi; (2) hai thanh bằng 0 giống từng bit với Recipe không có phép; (3) vùng phẳng cộng nhiễu Gaussian: độ lệch chuẩn của L giảm rõ khi `luma` tăng (ngưỡng đặt trước trong plan); (4) cạnh bậc thang: cạnh không bị nhòe quá ngưỡng đặt trước, không có vượt biên mới; (5) nhiễu chỉ ở a, b: a và b giảm độ lệch chuẩn khi `chroma` tăng, L không đổi khi `luma = 0`; (6) cạnh màu có độ sáng bằng nhau (L đều, hue khác): `chroma` mạnh không trộn màu qua cạnh; (7) đơn điệu theo thanh kéo (độ lệch chuẩn dư không tăng khi thanh tăng); (8) khoảng giá trị: ngoài khoảng bị `validate()` từ chối; (9) tile có halo: render theo nhiều kích thước tile (gồm tile nhỏ hơn halo và tile không chia hết), có và không có clarity và sharpen, giống từng bit với ảnh nguyên trên 3 backend native.

**So CPU f64 và giữa backend** theo dung sai của (a): ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1; 3 backend native và Chrome, Edge; ca thử khử nhiễu riêng, cùng clarity và sharpen, và cùng phép màu; golden mới cho các ca nhỏ (sinh từ NVIDIA Vulkan, đã được chủ dự án chấp nhận ở (a)).

**Đo hiệu năng (chỉ ghi số, không có ngưỡng đạt, DEC-018):** thời gian và bộ nhớ trung gian của khử nhiễu ở điểm xuất phát trên ảnh tổng hợp 24 MP, riêng và cùng clarity cộng sharpen; tile 2048.

**Duyệt bằng mắt:** mục 3.7; `PENDING_OWNER` đến khi chủ dự án chốt.

## 5. Tiêu chí ra của (b3b)

1. `cargo test --workspace` đạt; build `wasm32` đạt.
2. Kiểm 0 đạt và được ghi (378 golden giữ nguyên).
3. Test tính chất mục 4 đạt trên CPU và GPU, gồm tile có halo giống từng bit.
4. GPU khớp CPU f64 trên 5 backend trong dung sai.
5. **Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số**; trước đó `PENDING_OWNER`.
6. `docs/gd1/GD1b3b-results.md` và `GD1b3b.json` ghi mọi số đo (gồm số đo hiệu năng), mọi giá trị là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER` (CLAUDE.md quy tắc 4); khai báo điểm lệch spec và giới hạn của bằng chứng.
7. Lệch gamut mapping (mục 3.8) được sửa: test quét màu mục 4 đạt trên 5 backend, golden sinh lại và ghi sai khác.

## 6. Rủi ro và câu hỏi mở

| Điều | Cách xử lý |
|---|---|
| Non-local means chậm ở 24 MP và hơn | đo ở mục 4; nếu cần giảm cửa sổ tìm (7×7) hoặc mảnh (3×3) theo thương lượng với chủ dự án, ghi lại; chưa có ngưỡng hiệu năng |
| Luma mạnh làm da và kết cấu "nhựa" | `DN_H_LUMA_MAX` chỉnh theo mắt; hàng duyệt có cả mức thấp và chủ đề |
| Chroma một lượt chưa xóa hết vệt màu to | ghi nhận nếu thấy; việc riêng ngoài (b3b) |
| Tham số khởi đầu chỉ dựa trên một ảnh nhiễu (NEF, thu nhỏ khi đo) | vòng duyệt ở độ phân giải gốc; ghi giới hạn một ảnh nhiễu; ảnh CR2 5D II, CR3 EOS RP chưa dùng làm ảnh nhiễu (mẫu hiện có ít nhiễu theo số đo thô mục 3.6 và đợt đo ngày 2026-11-10) |
| Làm trên Oklab của ảnh sau phơi sáng chứ không trên dữ liệu thô | ghi nhận ở mục 3.5; thuộc phần (c) nếu cần |
| Lab trung gian f32 tốn bộ nhớ ở tile lớn | đo và ghi ở mục 4 |
| Giao điểm gamut mapping bằng quét tốn tính ở pixel ngoài gam (hàng trăm lần thử mỗi pixel ở ảnh toàn pixel ngoài gam) | đo ở mục 4 (ảnh thử nhiễu đều trong Rec.2020 gần như toàn pixel ngoài gam, là trường hợp xấu nhất; ảnh thật ít pixel ngoài gam hơn); chưa có ngưỡng (DEC-018); nếu cần, tối ưu sau bằng bước Halley làm giá trị gợi ý thu hẹp đoạn quét |

## 7. Quy tắc làm việc

- Code do subagent Haiku 5.5 viết, mô hình chính lập plan và duyệt; mã trong plan được biên dịch và chạy trước khi giao, như (a) đến (b3a).
- Mọi số liệu lấy từ lệnh đã chạy hoặc nguồn chính thức có URL; thiếu thông tin thì hỏi chủ dự án (CLAUDE.md quy tắc 2, 4).
- Không sửa `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); thay đổi đi qua Change Request.
- Không `git init`, không commit; công cụ Write cho `.rs`, `.wgsl`, `.md`, `.toml`; không `Set-Content`/`Out-File`.
- Ảnh người: không mở, không gửi ra ngoài máy; gói ảnh RAW chỉ do chủ dự án xem.
