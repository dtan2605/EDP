# GĐ1b3a — Hạ tầng nhiều lượt và halo, clarity, sharpen: thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-09 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-09); đã thực thi và đóng 2026-11-10**; plan: `docs/superpowers/plans/2026-11-09-edp-gd1b3a-clarity-sharpen.md` (khai báo 10 điểm lệch spec khi lập plan, trong đó điểm 1 khác mục 3.7 và điểm 2 là một lỗi tiềm ẩn của (b2) được phát hiện và sửa) |
| Thuộc | GĐ1, sub-project (b3a) trong (b3) phép cần halo; (b1), (b2) đã đóng 2026-11-09; (b3b) là khử nhiễu |
| Dựa trên | `docs/specs/color-pipeline.md` mục 1, 2, 8; `docs/specs/recipe-theme.md` mục 2, 3 (giai đoạn 4b, 8b; `detail.clarity`, `detail.sharpen`); `docs/specs/recipe.schema.json` (`detail`); `docs/architecture/architecture.md` mục 6 (tile và halo); FR-014 (`docs/srs/srs.md`); kết quả `docs/gd1/GD1b2-results.md`; spec GĐ1a mục 3.4 |
| Quyết định của chủ dự án đã nhận | tách (b3) thành (b3a) hạ tầng cộng clarity cộng sharpen, rồi (b3b) khử nhiễu (2026-11-09); thiết kế mục 3 được duyệt trong hội thoại 2026-11-09 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Dựng hạ tầng cho phép có **hàng xóm** (nhiều lượt GPU với kết quả trung gian, lề chồng khi render theo tile) và cài hai phép dùng nó: **clarity** (tương phản cục bộ vùng tông giữa, giai đoạn 4b) và **sharpen** (làm nét, giai đoạn 8b). Mọi công thức là **đề xuất của trợ lý** (không phải hành vi của phần mềm khác), tham số thẩm mỹ chỉnh theo mắt chủ dự án. Khử nhiễu để (b3b), dùng lại hạ tầng này.

## 2. Phạm vi

**Trong phạm vi**
1. Mở rộng `Recipe` ở `edp-core`: `detail.clarity` (−100 đến +100), `detail.sharpen.{amount, radius, masking}` (0 đến 150; 0,5 đến 3 px; 0 đến 100), mặc định 0, 1,0 và 0 (theo `recipe-theme.md` mục 3), kèm `validate()`. Trường `detail.denoise` của schema vẫn bị bỏ qua khi đọc (chưa phép nào dùng, (b3b)).
2. Hạ tầng nhiều lượt: kết quả trung gian dạng f32, hai lượt làm mờ Gaussian tách theo trục, lượt cuối ghi f16 như cũ.
3. Halo: render một vùng (tile) tự mở rộng vùng tính theo bán kính các phép lân cận và chỉ ghi phần lõi.
4. Clarity và sharpen (mục 3.3, 3.4), đặt đúng thứ tự `recipe-theme.md` mục 2.
5. Hệ số `scale` của lần render (mục 3.6) để bán kính sharpen tính bằng pixel của ảnh đầu ra khớp giữa ảnh xem trước thu nhỏ và ảnh đầy đủ.
6. Bản tham chiếu CPU f64 độc lập, test tính chất, test tile có halo, golden, 3 backend native và hai trình duyệt như (a), (b1), (b2).
7. Gói ảnh duyệt bằng mắt gọn (mục 3.8) trên ảnh RAW do chủ dự án chọn.

**Ngoài phạm vi**
- Khử nhiễu (b3b). Làm nét ở độ phân giải xuất file sau resize (phần (d), vì resize thuộc xuất file). Bộ lọc giữ biên (guided filter, bilateral) cho clarity: chỉ làm nếu duyệt bằng mắt thấy quầng sáng (mục 6).
- Mask và lớp cục bộ (GĐ3): ràng buộc thiết kế giữ nguyên (mỗi phép là hàm của pixel, tham số và giá trị lân cận).
- Chuẩn hóa phơi sáng tự động (GĐ2, `edp-analyze`); decode RAW trong Rust (phần (c)); xuất file (phần (d)); API, UI.

## 3. Thiết kế

### 3.1 Thứ tự phép (theo `recipe-theme.md` mục 2, không đổi)

cân bằng trắng → phơi sáng → vùng tông → contrast và đường cong → **clarity (4b)** → saturation, vibrance, HSL, grading → gamut mapping → LUT → **sharpen (8b)** → biến đổi đầu ra. Cả hai phép chỉ biến đổi kênh L của Oklab, giữ nguyên a và b (cùng nguyên tắc phương án A của (b1)). Recipe có `clarity = 0` và `sharpen.amount = 0` thì hai phép vắng mặt và pipeline giữ **một lượt hợp nhất** như hiện nay (mọi golden hiện có giữ giống từng byte).

### 3.2 Recipe mở rộng (`edp-core`)

`detail.clarity`: −100…+100, mặc định 0. `detail.sharpen.amount`: 0…150, mặc định 0. `detail.sharpen.radius`: 0,5…3 (px), mặc định 1,0. `detail.sharpen.masking`: 0…100, mặc định 0. Ngoài khoảng bị `validate()` từ chối. Trường vắng mặt là mặc định.

### 3.3 Làm mờ Gaussian (dùng chung)

Nhân rời rạc: bán kính `R = max(1, ceil(3σ))`, trọng số `w_i = exp(−i² / (2σ²))` cho i từ −R đến R, **chuẩn hóa chia cho tổng**. Biên ảnh kẹp về pixel biên. Tính tách trục: ngang rồi dọc. Thứ tự cộng cố định (i tăng dần) để tile và ảnh nguyên giống từng bit trên GPU. Bản CPU dùng cùng định nghĩa nhân nhưng viết độc lập (f64).

### 3.4 Clarity

- Làm mờ kênh L (sau contrast và đường cong) bằng Gaussian với `σ_c = CLARITY_SIGMA_FRAC · cạnh_dài` (cạnh dài của **ảnh đang render**, không phải của tile), đề xuất `CLARITY_SIGMA_FRAC = 0,005` (khoảng 30 px ở ảnh 6000 px). Tỉ lệ theo cạnh dài giúp ảnh xem trước thu nhỏ khớp ảnh đầy đủ mà không cần `scale`.
- `d = clamp(L − B, −CLARITY_DETAIL_LIMIT, +CLARITY_DETAIL_LIMIT)` với `B` là L đã làm mờ; `CLARITY_DETAIL_LIMIT = 0,25` (giảm quầng sáng quanh cạnh mạnh).
- Trọng số vùng tông giữa `w(L) = clamp(4·L·(1 − L), 0, 1)` (bằng 1 ở L = 0,5, bằng 0 ở L = 0 và L = 1).
- `L' = L + c · CLARITY_GAIN · w(L) · d` với `c = slider/100`, `CLARITY_GAIN = 1,0` (±100 là ±100% chi tiết ở vùng giữa). a và b giữ nguyên.

### 3.5 Sharpen (unsharp mask có mặt nạ cạnh)

- Làm mờ kênh L của kết quả sau LUT bằng Gaussian `σ_s = radius · scale` (px của ảnh đầu ra nhân hệ số `scale`, mục 3.6).
- `d = L − B`. Mặt nạ cạnh theo `masking` (`m = masking/100`): nếu `m = 0` thì mặt nạ bằng 1 ở mọi nơi; nếu `m > 0` thì `lo = SHARPEN_MASK_THRESHOLD_MAX · m`, `hi = lo + SHARPEN_MASK_WIDTH`, mặt nạ `= smoothstep(lo, hi, |d|)` (chỗ chi tiết nhỏ hơn ngưỡng, thường là vùng phẳng hoặc nhiễu, không được làm nét). Đề xuất `SHARPEN_MASK_THRESHOLD_MAX = 0,03`, `SHARPEN_MASK_WIDTH = 0,02`.
- `L' = L + (amount/100) · d · mặt_nạ`, `amount` từ 0 đến 150. a và b giữ nguyên.
- Sharpen chạy **sau** gamut mapping và LUT, nên có thể đẩy một ít kênh ra ngoài gam; kênh được cắt ở bước đầu ra như cũ (khai báo giới hạn).

### 3.6 Hệ số `scale`

`RenderOpts.scale` (mặc định 1,0) là tỉ lệ cạnh dài ảnh đang render so với ảnh đầu ra đầy đủ (ví dụ ảnh xem trước 1000 px của ảnh 6000 px có `scale = 1/6`). Chỉ sharpen dùng nó. Clarity theo tỉ lệ cạnh dài nên không cần.

### 3.7 Kiến trúc engine

- **Các lượt:** (1) lượt tiền xử lý chạy mọi phép từng pixel đến contrast và đường cong, ghi `A` (RGBA f32) và mặt phẳng L (R f32); (2) nếu có clarity: làm mờ ngang rồi dọc mặt phẳng L, ra `B`; (3) lượt giữa chạy clarity (nếu có), phép màu, gamut mapping và LUT, ghi `C` (RGBA f32) và mặt phẳng L của `C` nếu có sharpen; (4) nếu có sharpen: làm mờ ngang rồi dọc mặt phẳng L của `C`; (5) lượt cuối chạy sharpen (nếu có) và biến đổi đầu ra, ghi f16. Lượt nào không cần thì bỏ; không có clarity và sharpen thì dùng đúng lượt hợp nhất hiện có.
- **Halo:** với vùng cần ra `R`, lượt tiền xử lý chạy trên `R` mở rộng `ceil(3σ_c) + ceil(3σ_s)` mỗi phía (cắt theo biên ảnh), lượt giữa chạy trên `R` mở rộng `ceil(3σ_s)`, lượt cuối chạy trên `R`. Mỗi lượt chỉ đọc ô nằm trong vùng đầu vào của nó nên kẹp biên nội bộ không bao giờ được dùng; kẹp về biên ảnh chỉ xảy ra ở biên ảnh thật. Kết quả: render theo tile **giống từng bit** với render nguyên ảnh, kể cả tile nhỏ hơn halo.
- **Định dạng trung gian:** f32 (không chịu sàn độ chính xác f16 giữa các lượt; ảnh vào và ảnh ra vẫn f16 theo ADR-005). Bản tham chiếu CPU tính f64 từ ảnh vào đã qua f16 như (a).
- Pipeline cache theo chữ ký phép (`OpSig` thêm `clarity`, `sharpen`); tham số trong uniform; kích thước nhân tính từ `σ` và biết trước ở mỗi lần dispatch.

### 3.8 Gói ảnh duyệt bằng mắt (gọn)

`review_compact` mở rộng: trên **một** ảnh RAW do chủ dự án chọn (mặc định `DSC_0995.NEF`, tăng sáng theo yêu cầu): clarity −100, −50, 0, +50, +100; sharpen: hàng amount (0, 50, 100, 150), hàng radius (0,5, 1,0, 2,0, 3,0) ở amount 100, hàng masking (0, 30, 60, 100) ở amount 100; kèm một ảnh phóng to cạnh mạnh (cắt vùng 200×200 phóng 3 lần) để thấy quầng và nhiễu. Mỗi tệp một nhóm thanh, theo cách chấm "theo cột trên từng hàng" đã dùng ở (b2).

## 4. Kiểm chứng

**Kiểm 0:** golden hiện có (324 tệp) giữ **giống từng byte** khi `clarity = 0` và `sharpen.amount = 0` (một lượt hợp nhất không đổi).

**Test tính chất** (CPU f64 và GPU): (1) ảnh phẳng (một màu) không đổi qua clarity và sharpen; (2) `clarity = 0` và `amount = 0` giống từng bit với Recipe không có phép đó; (3) Gaussian: tổng trọng số bằng 1, ảnh phẳng giữ nguyên, kẹp biên đúng; (4) clarity: trọng số vùng tông giữa bằng 0 ở L = 0 và L = 1; chi tiết tăng khi slider dương, giảm khi âm; a và b không đổi; (5) sharpen: ở cạnh bậc xuất hiện vượt biên (overshoot) khi amount dương; amount 0 không đổi; masking cao không làm nét nhiễu biên độ nhỏ hơn ngưỡng và vẫn làm nét cạnh mạnh; bán kính lớn tác động vùng rộng hơn; (6) khoảng giá trị: ngoài khoảng bị `validate()` từ chối; (7) tile có halo: render theo nhiều kích thước tile (gồm tile nhỏ hơn halo và tile không chia hết) giống từng bit với ảnh nguyên, trên 3 backend native; (8) `scale`: sharpen trên ảnh thu nhỏ với `scale` đúng gần với ảnh đầy đủ thu nhỏ (kiểm bằng số, dung sai khai báo).

**So CPU f64 và giữa backend** theo dung sai của (a): ΔE2000 tối đa nhỏ hơn 1, lệch 8-bit tối đa 1; 3 backend native và Chrome, Edge; ca thử clarity, sharpen và tổ hợp với phép khác trên ảnh đủ lớn để nhân Gaussian có nhiều tap (ảnh 640×400 trở lên, vì σ_c tỉ lệ cạnh dài); golden mới cho các ca nhỏ (sinh từ NVIDIA Vulkan, đã được chủ dự án chấp nhận ở (a)).

**Đo hiệu năng (chỉ ghi số, không có ngưỡng đạt, DEC-018):** thời gian và bộ nhớ trung gian của clarity cộng sharpen trên ảnh tổng hợp 24 MP.

**Duyệt bằng mắt:** mục 3.8; `PENDING_OWNER` đến khi chủ dự án chốt.

## 5. Tiêu chí ra của (b3a)

1. `cargo test --workspace` đạt; build `wasm32` đạt.
2. Kiểm 0 đạt và được ghi (324 golden giữ nguyên).
3. Test tính chất mục 4 đạt trên CPU và GPU, gồm tile có halo giống từng bit.
4. GPU khớp CPU f64 trên 5 backend trong dung sai.
5. **Chủ dự án duyệt bằng mắt gói ảnh và chốt tham số**; trước đó `PENDING_OWNER`.
6. `docs/gd1/GD1b3a-results.md` và `GD1b3a.json` ghi mọi số đo (gồm số đo hiệu năng), mọi giá trị là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER` (CLAUDE.md quy tắc 4); khai báo điểm lệch spec và giới hạn của bằng chứng.

## 6. Rủi ro và câu hỏi mở

| Điều | Cách xử lý |
|---|---|
| Gaussian cho quầng sáng quanh cạnh mạnh ở clarity | giới hạn chi tiết `CLARITY_DETAIL_LIMIT`; ghi nhận trong gói ảnh; bộ lọc giữ biên chỉ làm nếu chủ dự án thấy quầng không chấp nhận được |
| Nhân Gaussian lớn trên ảnh 24 MP và 100 MP chậm | đo ở mục 4, chưa có ngưỡng; nếu cần, giảm mẫu cho σ lớn ở bước sau (không trong (b3a)) |
| Sharpen sau gamut mapping đẩy màu ra ngoài gam | kênh bị cắt ở đầu ra; ghi nhận; không làm lại gamut mapping sau sharpen |
| Tham số thẩm mỹ chỉ chỉnh bằng mắt | vòng duyệt có giới hạn; chủ dự án chốt |
| Ảnh RAW mẫu rất tối và ít nhiễu hơn kỳ vọng ở một số vùng, khó thấy làm nét | gói ảnh dùng mức tăng sáng do chủ dự án chọn; ghi nhận giới hạn của một ảnh |
| Intermediate f32 tốn bộ nhớ ở tile lớn | tile 2048² cộng halo: vài chục MB mỗi trung gian; đo và ghi |
| `scale` chỉ chính xác khi tỉ lệ thu nhỏ đồng đều | giả định ảnh xem trước thu nhỏ đồng tỉ lệ; ghi nhận |

## 7. Quy tắc làm việc

- Code do subagent Haiku 5.5 viết, mô hình chính lập plan và duyệt; mã trong plan được biên dịch và chạy trước khi giao, như (a), (b1), (b2).
- Mọi số liệu lấy từ lệnh đã chạy hoặc nguồn chính thức có URL; thiếu thông tin thì hỏi chủ dự án (CLAUDE.md quy tắc 2, 4).
- Không sửa `docs/brd`, `docs/srs`, `docs/diagrams` (v0.10 APPROVED); thay đổi đi qua Change Request.
- Không `git init`, không commit; công cụ Write cho `.rs`, `.wgsl`, `.md`, `.toml`; không `Set-Content`/`Out-File`.
- Ảnh người: không mở, không gửi ra ngoài máy; gói ảnh RAW chỉ do chủ dự án xem.
