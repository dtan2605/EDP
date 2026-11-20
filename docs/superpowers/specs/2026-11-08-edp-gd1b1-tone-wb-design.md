# GĐ1b1 — Cân bằng trắng, vùng tông, contrast và đường cong: thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-08 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-08). Plan: `docs/superpowers/plans/2026-11-09-edp-gd1b1-tone-wb.md`** |
| Thuộc | GĐ1, sub-project (b1) trong (b1) cân bằng trắng và tone, (b2) màu và gamut mapping, (b3) phép cần halo; chủ dự án đồng ý cách chia (2026-11-08) |
| Dựa trên | `docs/specs/color-pipeline.md` mục 1, 2, 5, 8; `docs/specs/recipe-theme.md` mục 2, 3; FR-014 (thanh kéo toàn cục, `docs/srs/srs.md`); kết quả GĐ1a (`docs/gd1/GD1a-results.md`); spec GĐ1a mục 3.3 (điểm tạm P1) |
| Quyết định của chủ dự án đã nhận | tiêu chí đạt là **test tính chất cộng với chủ dự án duyệt bằng mắt**, không đối chiếu phần mềm khác (2026-11-08); giữ **hai phương án** không gian xử lý để so cạnh (2026-11-08) |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Cài các công thức mà `color-pipeline.md` mục 5 ghi "Chốt ở GĐ1" cho cân bằng trắng, highlights, shadows, whites, blacks và contrast; đóng điểm tạm **P1** (đường cong tone áp lên không gian nào); giữ khả năng so hai cách xử lý để chủ dự án chọn bằng mắt. Mọi công thức ở đây là **đề xuất do trợ lý thiết kế** (không phải hành vi của phần mềm khác), tham số thẩm mỹ chỉnh theo mắt chủ dự án.

## 2. Phạm vi

**Trong phạm vi**
1. Cân bằng trắng thủ công (kelvin, tint) bằng chuyển đổi thích nghi sắc độ trong working space.
2. Bốn thanh vùng tông: highlights, shadows, whites, blacks.
3. Contrast và đường cong tone (`tone.curve`), áp lên **hai phương án** không gian (mục 3.6).
4. Mở rộng `Recipe` ở `edp-core`, shader, bản tham chiếu CPU f64, test tính chất, golden, chạy trên 5 backend như (a).
5. Gói ảnh so trước/sau để chủ dự án duyệt bằng mắt (mục 3.8), kèm cầu nối tạm để dùng ảnh RAW của chủ dự án.

**Ngoài phạm vi**
- HSL, vibrance, saturation, color grading, gamut mapping (phần (b2)); clarity, sharpen, denoise và tile có halo (phần (b3)).
- `base.wb.mode = auto` (cần `edp-analyze`) và ước lượng kelvin gốc của ảnh (cần dữ liệu máy ảnh từ phần (c)).
- Decode RAW trong Rust (phần (c)); xuất file (phần (d)); API, UI.

## 3. Thiết kế

### 3.1 Thứ tự phép (theo `recipe-theme.md` mục 2, không đổi)

cân bằng trắng → phơi sáng → vùng tông → contrast → đường cong → LUT → biến đổi đầu ra. Phơi sáng, đường cong, LUT và biến đổi đầu ra đã có từ (a); (b1) thêm cân bằng trắng, vùng tông và contrast. Contrast và đường cong dùng chung hàm tông `f` (mục 3.5, 3.6).

### 3.2 Recipe mở rộng (`edp-core`)

Trường trùng tên trong `recipe.schema.json`: `base.wb.{mode, kelvin, tint}` (mode `as_shot`, `auto`, `manual`; kelvin 2000 đến 50000; tint −150 đến +150), `tone.{contrast, highlights, shadows, whites, blacks}` (−100 đến +100, mặc định 0). `mode` `as_shot` và `auto` là phép không đổi ở (b1). `kelvin` và `tint` chỉ có tác dụng khi `manual`.

### 3.3 Cân bằng trắng (Bradford trong working space)

- Ảnh vào đã được decode với cân bằng trắng của máy (đúng như S-1). Vì chưa biết kelvin gốc, (b1) định nghĩa thanh **tương đối**: `kelvin = 6500` và `tint = 0` là không đổi.
- Điểm trắng nguồn `W_s = xy(kelvin, tint)` và điểm trắng đích `W_d = xy(6500, 0)` cùng tính bằng một hàm Planckian locus xấp xỉ có nguồn công bố; `tint` dịch theo hướng Duv một lượng tỉ lệ tuyến tính `tint/150` nhân với biên độ tham số `WB_TINT_DUV` (đề xuất, chỉnh theo mắt).
- Ma trận: `M = Rec2020←XYZ · Bradford⁻¹ · diag(ρ_d / ρ_s) · Bradford · XYZ←Rec2020`, với ρ là đáp ứng nón của từng điểm trắng. Hướng: kelvin thấp hơn 6500 làm ảnh **xanh hơn** (nguồn sáng ngả cam được bù), kelvin cao hơn làm ảnh **ấm hơn**.
- **Hai nguồn số liệu phải đọc từ nguồn chính thức và ghi URL trong plan trước khi dùng** (không chép từ trí nhớ): (i) hàm Planckian locus xấp xỉ và dải hợp lệ của nó; (ii) ma trận Bradford. Nếu hàm xấp xỉ không phủ hết 2000 đến 50000 K, plan phải nêu cách xử lý phần ngoài dải (nguồn khác, hoặc ghi rõ kẹp) và **hỏi chủ dự án nếu cần chọn**; không tự ngoại suy. **Đã quyết (chủ dự án, 2026-11-09): giữ kẹp ở 25000 K**; kelvin 25000 đến 50000 cho cùng kết quả.

### 3.4 Highlights, shadows, whites, blacks

- Độ sáng `Y` là hàng Y của ma trận Rec.2020→XYZ. Cửa sổ theo stop so với xám 18 %: `u = log2(max(Y, 1e-6) / 0.18)`.
- Mỗi thanh là một **gain theo trọng số mềm** nhân đều ba kênh (giữ tỉ lệ kênh nên không lệch hue, màu xám không ngả màu): `rgb' = rgb · 2^( Σ R_k · s_k · w_k(u) )` với `s_k = slider/100`, và `w_k` là hàm smoothstep theo `u`: shadows ở vùng tối, highlights ở vùng sáng, whites ở vùng sáng nhất, blacks ở vùng tối nhất. Các biên cửa sổ và biên độ `R_k` (đơn vị stop) là **tham số thẩm mỹ đề xuất**, để ở một bảng hằng số có tên trong mã, chỉnh theo mắt chủ dự án ở bước duyệt.
- Giữ nguyên ngoài [0,1]: không cắt (color-pipeline.md mục 1.3).

### 3.5 Contrast

Áp lên giá trị tông `x` (kênh L hoặc kênh mã hóa, xem 3.6), chuẩn hóa về [0,1], điểm trụ `m` là giá trị của xám 18 % trong không gian đó:

`g = 2^(C_RANGE · s)`, với `s = slider/100`;
`f(x) = m · (x/m)^g` khi `x < m`; `f(x) = 1 − (1−m) · ((1−x)/(1−m))^g` khi `x ≥ m`.

`f(0)=0`, `f(m)=m`, `f(1)=1`, đạo hàm tại `m` bằng `g` từ hai phía (liên tục), đơn điệu với mọi `g > 0`. Ngoài [0,1] giữ độ dốc 1 (`f(x) = x`), không cắt. `C_RANGE` là tham số thẩm mỹ đề xuất.

### 3.6 Hai phương án không gian cho contrast và đường cong (so cạnh)

| | Phương án A | Phương án B |
|---|---|---|
| Không gian | Oklab: chỉ biến đổi kênh **L**, giữ nguyên a và b | Từng kênh R, G, B **sRGB mã hóa** (Rec.2020 tuyến tính → sRGB tuyến tính → mã hóa), biến đổi mỗi kênh bằng cùng `f` và `tone.curve`, rồi trả về |
| Điểm trụ `m` | `cbrt(0.18)` (L của xám 18 %) | `srgb_encode(0.18)` |
| Đặc điểm kỳ vọng | giữ hue, màu không tự đổi bão hòa; có thể trông ít "sống" ở vùng tối | cách phổ biến ở nhiều phần mềm: tăng contrast thì tăng bão hòa, có thể lệch hue; giá trị ngoài [0,1] không được cắt nhưng chỉ có nghĩa trong dải mã hóa |
| Kiểm tra | như nhau (mục 4) | như nhau |

Chọn phương án qua một tham số engine `ToneSpace` (không nằm trong Recipe) **chỉ trong giai đoạn so sánh**. **Đã chọn (chủ dự án, 2026-11-09): phương án A**, theo đề xuất của trợ lý dựa trên số đo (A giữ hue và chroma theo cấu tạo, phù hợp ảnh sản phẩm cần đúng màu; điểm yếu là một phần màu sáng bão hòa ra ngoài gam, xử lý bằng gamut mapping ở (b2)). Phương án B vẫn có trong lần thực thi này để có gói ảnh so cạnh; sau khi chủ dự án xem gói đó và xác nhận thì phương án còn lại bị xóa khỏi mã (YAGNI) và quyết định được ghi vào `docs/gd1/` và ADR. Phương án A là điều (a) đã dùng cho đường cong; bộ golden hiện có không đổi.

### 3.7 Kiến trúc engine

- Giữ **một compute pass hợp nhất** (spec GĐ1a mục 3.4): thêm phép cân bằng trắng (ma trận 3×3 trong uniform), vùng tông, contrast; `OpSig` mở rộng cờ cho phép mới và `ToneSpace`; pipeline cache theo chữ ký.
- Bản tham chiếu CPU f64 viết lại độc lập từng công thức mới (không dùng chung hàm với shader, ngoại trừ hằng số ma trận suy ra từ cùng nguồn); đường cong tone vẫn dùng chung bảng Fritsch–Carlson với đường GPU như (a) (đã khai báo ở `GD1a-results.md`, mục "Lệch so với spec").

### 3.8 Gói ảnh duyệt bằng mắt

- Ví dụ `review_pack` ghi PNG 8-bit sRGB vào `target/review/b1/`: mỗi thanh ở −100, −50, 0, +50, +100 (kelvin: các mức cố định quanh 6500; tint như thanh) trên ảnh tổng hợp (dải xám, gradient, bảng 24 màu) và trên ảnh RAW do chủ dự án chọn; riêng contrast và đường cong in **cạnh nhau phương án A và B**.
- **Cầu nối RAW tạm:** script Python dùng bước decode của spike S-1 (`spikes/s1_raw_decode.py`) ghi ảnh linear Rec.2020 float32 đã thu nhỏ (cạnh dài khoảng 1600 px) cho engine; mã ném đi, không thay `edp-raw` của phần (c). **Chủ dự án chọn tệp RAW nào được dùng** (mặc định: không tệp nào); trợ lý không mở ảnh người, chỉ ghi tệp ra máy để chủ dự án xem.
- Bằng chứng duyệt: chủ dự án xem và ghi lại (qua hội thoại) phương án A hay B, và các tham số cần chỉnh; trợ lý chỉnh rồi sinh lại gói đến khi chủ dự án duyệt.

## 4. Kiểm chứng

**Test tính chất tự động** (cả CPU f64 và GPU, trên ảnh tổng hợp): (1) mọi thanh ở 0 và wb 6500/0 thì kết quả giống hệt (a); (2) wb: `W_s` được ánh xạ đúng sang `W_d` (điểm trắng nguồn thành trung tính), hướng kelvin đúng, tint đổi đúng chiều; (3) bốn thanh vùng tông: màu xám giữ trung tính, tỉ lệ kênh không đổi (hue giữ), gain tăng đơn điệu theo thanh với `Y` cố định, và `Y' (Y)` không giảm theo `Y` trong khoảng −100 đến +100 với tham số đề xuất; (4) contrast: `f(0)=0`, `f(m)=m`, `f(1)=1`, đơn điệu, `g=1` là phép đồng nhất, độ dốc 1 ngoài [0,1]; (5) giá trị HDR (lớn hơn 1) và âm không bị cắt giữa các giai đoạn; (6) đúng khoảng −100 đến +100, ngoài khoảng bị `validate()` từ chối.
**So CPU f64 và giữa backend** theo dung sai của (a): ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1, tile giống từng bit; trên 3 backend native và Chrome, Edge; golden mới cho các Recipe mới (sinh từ NVIDIA Vulkan, đã được chủ dự án chấp nhận ở (a)); ca biên: mỗi thanh ở ±100, kelvin 2000 và biên hợp lệ của hàm Planckian, tổ hợp mọi phép.
**Duyệt bằng mắt:** mục 3.8; kết quả ghi `PENDING_OWNER` đến khi chủ dự án duyệt.

## 5. Tiêu chí ra của (b1)

1. `cargo test --workspace` đạt; build `wasm32` đạt.
2. Test tính chất mục 4 đạt trên CPU và GPU.
3. GPU khớp CPU f64 trên 5 backend (cả hai phương án A và B) trong dung sai; tile giống từng bit.
4. Mọi nguồn số liệu mới (Planckian locus, Bradford) có URL và đã đối chiếu bằng test với giá trị công bố.
5. **Chủ dự án duyệt bằng mắt gói ảnh, chọn phương án A hoặc B và chốt tham số**; trước đó kết quả tiêu chí này là `PENDING_OWNER`, và (b1) chưa được tuyên bố đóng.
6. `docs/gd1/GD1b1-results.md` và `GD1b1.json` ghi mọi số đo; mọi giá trị là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER` (CLAUDE.md quy tắc 4); khai báo đủ điểm lệch spec và giới hạn của bằng chứng (bài học review cuối của (a)).

## 6. Rủi ro và câu hỏi mở

| Điều | Cách xử lý |
|---|---|
| Hàm Planckian locus không phủ 2000 đến 50000 K | đọc nguồn trước; nếu thiếu, nêu phương án trong plan và hỏi chủ dự án; không tự ngoại suy |
| Công thức vùng tông có thể không đơn điệu theo `Y` ở mức ±100 | test tính chất (mục 4, 3); chỉnh biên độ cho đến khi đạt |
| Phương án A giữ a, b khi L đổi có thể đẩy màu sáng ra ngoài gam | ghi nhận trong gói duyệt; xử lý bằng gamut mapping ở (b2) |
| Phương án B làm lệch hue và dùng giá trị đã mã hóa ngoài [0,1] | chỉ ghi nhận để so; không phải mặc định cho đến khi chủ dự án chọn |
| Cầu nối RAW dùng mã ném đi và rawpy | giới hạn ở gói duyệt; không thành phần sản phẩm |
| Thêm thư viện ghi PNG | chọn thư viện giấy phép tự do, ghim phiên bản, ghi nguồn trong plan |
| Tham số thẩm mỹ chỉ chỉnh bằng mắt | vòng duyệt có giới hạn; chủ dự án chốt |

## 7. Quy tắc làm việc

- Code do subagent Haiku 5.5 viết, mô hình chính lập plan và duyệt; mã trong plan được biên dịch và chạy trước khi giao, như (a).
- Mọi số liệu lấy từ lệnh đã chạy hoặc nguồn chính thức có URL; thiếu thông tin thì hỏi chủ dự án (CLAUDE.md quy tắc 2, 4).
- Không sửa `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); thay đổi đi qua Change Request.
- Không `git init`, không commit; công cụ Write cho `.rs`, `.wgsl`, `.md`, `.toml`; không `Set-Content`/`Out-File`.
- Ảnh người: không mở, không gửi ra ngoài máy; chỉ ảnh tổng hợp và RAW do chủ dự án chọn, kết quả ghi cục bộ.
