# GĐ2c — Cân bằng trắng tự động (`edp-analyze`, `edp-theme`, `edp-engine`): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-13 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-13: "duyệt").** Khi brainstorm (2026-11-13) chủ dự án chọn: tách "cân bằng trắng tự động" (GĐ2c, spec này) khỏi "mask da" (GĐ2d, làm sau), làm cân bằng trắng trước; mức can thiệp **thận trọng**; duyệt phần 1 (luồng dữ liệu, hướng A: điểm gần trung tính) và phần 2 (ngưỡng đề xuất, kiểu kết quả, tiêu chí ra) |
| Thuộc | GĐ2 (tự động chỉnh); tiếp nối GĐ2a (chuẩn hóa phơi sáng) và GĐ2b (áp Theme) |
| Dựa trên | FR-010 (một phần: phần cân bằng trắng), UC-003 (`docs/srs/srs.md`); `docs/specs/color-pipeline.md` mục 7 (dòng WB: "bắt đầu từ `as_shot`; chỉ dùng `auto` khi ước lượng đủ tin cậy; ước lượng kém thì quay về `as_shot`"); `docs/specs/recipe-theme.md` (`base.wb.mode` = `auto` "dùng ước lượng của `edp-analyze`"); `docs/gd1/GD1b1-results.md` (WB Bradford, kelvin và tint tương đối so với 6500 K); ADR-003, ADR-005 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và phạm vi

Khi chủ đề đặt `normalize.wb: "auto"`, `auto_edit` ước lượng phần lệch màu còn lại của ảnh (sau khi camera đã áp cân bằng trắng lúc chụp, `as_shot`) và, **nếu đủ tin cậy và độ lệch đủ rõ**, ghi `base.wb` = (kelvin, tint) để sửa. Ngược lại giữ `as_shot` và ghi lý do. Chủ dự án chọn mức **thận trọng**: ưu tiên không làm hỏng ảnh có tông ấm hoặc lạnh chủ ý (hoàng hôn, đèn vàng, Warm Film) hơn là bắt hết ảnh ám nhẹ.

**Trong phạm vi:** ước lượng điểm gần trung tính (`estimate_wb`) và kết quả có cấu trúc; quy tắc quyết định (vùng chết, mức trần); ghi vào Recipe qua `apply_theme`; engine coi `auto` như `manual` theo kelvin và tint đã lưu; công cụ duyệt so sánh trước và sau; kiểm độc lập bằng numpy và bằng ảnh tổng hợp.

**Ngoài phạm vi:**
- cân bằng trắng theo vùng hoặc theo khuôn mặt (cần mask da: GĐ2d);
- cường độ riêng từng chủ đề (tham số trong `theme.json`): chưa có số đo nào để chọn giá trị;
- hướng thay thế B (shades-of-gray, gray-edge) và C (B khớp A): chỉ xét lại nếu số đo cho thấy A không đủ;
- giao diện, chủ đề cá nhân, xử lý hàng loạt;
- đánh giá **độ chính xác tuyệt đối**: không có bảng xám hay ảnh có đáp án đúng (ASM-010), nên chỉ chứng minh được "Rust khớp numpy", "tìm lại được lệch đã biết trên ảnh tổng hợp" và "chủ dự án thấy ổn".

Hệ quả: FR-010 phần cân bằng trắng đạt ở chế độ thận trọng; phần mask da (luật bảo vệ da) vẫn mở. SRS vẫn đúng, không cần Change Request.

## 2. Dữ kiện đã có (controller, 2026-11-13)

- Engine (GĐ1b1): `reference/wb.rs` có `wb_matrix(kelvin, tint)` = Bradford trong linear Rec.2020: coi nguồn sáng là (kelvin, tint) rồi đưa về điểm trắng của (6500 K, tint 0); (6500, 0) là ma trận đơn vị. Kelvin thấp làm ảnh xanh hơn (nguồn ấm được trung hòa), kelvin cao làm ảnh ấm hơn. Hàm Planckian (Kim và cộng sự) chỉ hợp lệ 1667 đến 25000 K; ngoài khoảng bị kẹp. Hằng số: `WB_REFERENCE_KELVIN`, `WB_MODEL_MIN_KELVIN`, `WB_MODEL_MAX_KELVIN`, `WB_TINT_DUV_AT_150` ở `edp-engine/src/params.rs`.
- `edp-core::Recipe`: `base.wb { mode: AsShot | Auto | Manual, kelvin (2000…50000, mặc định 6500), tint (−150…+150, mặc định 0) }`. **Hiện engine chỉ dùng kelvin và tint khi `mode == Manual`** (`reference/mod.rs`, điều kiện `w.mode == WbMode::Manual && (kelvin != 6500 || tint != 0)`); `Auto` chưa có tác dụng.
- `edp-analyze` (GĐ2a, GĐ2b): `analyze`, `image_metrics`, `Analysis` (kiểu `Copy`), chuyển Rec.2020 tuyến tính sang Oklab (bản sao hằng số kèm test khớp engine), lấy mẫu `x % 4 == 0 && y % 4 == 0`. Chỉ phụ thuộc `edp-core`; `edp-engine` là dev-dependency cho test.
- `edp-theme` (GĐ2b): `apply_theme(&Theme, &Analysis)`; `normalize.wb` ∈ `auto | as_shot`; với `auto` hiện chỉ ghi ghi chú "chưa có ước lượng cân bằng trắng tự động, dùng as_shot"; `base_recipe` của chủ đề **không được** đặt `base.wb`. Cả 5 chủ đề hiện đặt `wb: auto`.
- RAW đi vào pipeline đã áp hệ số cân bằng trắng của camera (`as_shot`); ảnh JPG dùng làm phép thử (`white`) là ảnh đã chỉnh.
- Công cụ duyệt (`theme_review`, `check_recipes.py`) của GĐ2b; `check_recipes.py` hiện đòi `base.wb.mode` là `as_shot` (phải đổi).

## 3. Thiết kế

### 3.1 Ước lượng điểm gần trung tính (`edp-analyze`)

Hàm công khai `estimate_wb(img: &ImageBuf, ev: f64) -> Result<WbEstimate, AnalyzeError>`; `analyze` gọi nó ở EV cuối và đặt kết quả vào `Analysis.wb` (nên `Analysis` và `estimate_wb` luôn khớp, như `image_metrics`).

1. **Lấy mẫu:** mỗi 4 pixel theo cả hai chiều (`x % 4 == 0 && y % 4 == 0`); giá trị là linear Rec.2020 nhân `2^ev`. Số mẫu là `n_sampled`.
2. **Chọn điểm gần trung tính** (đề xuất khởi điểm, chỉnh sau khi đo, mục 3.6): `max(R,G,B) ≤ 0,9` (không cháy); luma tuyến tính (Rec.2020) `≥ 0,05` (không quá tối); chroma Oklab `≤ 0,02` (**điều chỉnh 2026-11-13**: đề xuất đầu là 0,05; xem mục 3.6).
3. **Điều kiện đủ điểm:** `neutral_count ≥ 500` **và** `neutral_fraction = neutral_count / n_sampled ≥ 0,02`. Thiếu thì `reason = TooFewNeutrals` và dừng (không giải).
4. **Màu trung bình** `m` = trung bình cộng (linear, sau nhân EV) của các điểm đã chọn.
5. **Giải (kelvin, tint)** sao cho `wb_matrix(kelvin, tint) · m` là trung tính trong working space, tức ba kênh bằng nhau (`R' = G' = B'`; (1,1,1) của Rec.2020 là điểm trắng D65). Đây là hệ hai ẩn hai phương trình (hai tỷ số kênh); dùng bộ giải **tất định** (lặp cố định số bước, điểm đầu (6500, 0); kelvin được tham số hóa theo mired để bước đều), dư cuối `< 1e-9`; không hội tụ, hoặc nghiệm ngoài khoảng mô hình (kelvin ngoài [1667, 25000], hoặc `|tint| > 150`, ngoài khoảng của Recipe) thì `reason = SolveFailed`. Tham số hóa: ẩn là (mired, tint); Jacobi sai phân trung tâm với bước 0,5; tối đa 60 lần lặp, bước tối đa 50 mỗi lần, dư `< 1e-12`. Ma trận Bradford, hàm Planckian và `wb_matrix` được **sao** sang `edp-analyze` (module `wb`), có test khớp bản tham chiếu của `edp-engine` đến 1e-12 trên một lưới (kelvin, tint) (như đã làm với Oklab).
6. **Độ lệch:** `cast_mired = 1e6/kelvin − 1e6/6500` (dương = nguồn ấm hơn 6500 K, ảnh ám cam/vàng; âm = ám xanh); `tint` giữ nguyên dấu của engine (dương = ngả xanh lá).

### 3.2 Quyết định thận trọng và kết quả

Đề xuất khởi điểm (chỉnh sau khi đo):

- **Vùng chết:** nếu `|cast_mired| < 10` **và** `|tint| < 5` thì giữ `as_shot` (`reason = WithinDeadZone`).
- **Mức trần:** nếu độ lệch vượt, kẹp `cast_mired` vào ±60 (quanh 6500 K khoảng 4673 K đến 10638 K) và `tint` vào ±40, rồi đặt `clamped = true`. Nghĩa là **sửa một phần, không sửa hết**.
- Ngược lại `applied = true`, `reason = Applied`; `kelvin` trả về là kelvin sau khi kẹp (quy từ mired).

```text
WbEstimate {
  applied: bool, clamped: bool, reason: WbReason,        // Applied | TooFewNeutrals | WithinDeadZone | SolveFailed
  kelvin: f64, tint: f64,                                // giá trị sẽ ghi vào Recipe (6500, 0 khi không áp)
  raw_kelvin: f64, raw_tint: f64, cast_mired: f64,       // nghiệm chưa kẹp (6500, 0, 0 khi TooFewNeutrals hoặc SolveFailed; điều chỉnh 2026-11-13: dùng số thay vì NaN để `Analysis` vẫn so sánh bằng nhau được)
  neutral_count: u64, neutral_fraction: f64,
}
```

`WbEstimate` là `Copy`; `Analysis` thêm trường `wb: WbEstimate`.

### 3.3 Ghi vào Recipe (`edp-theme`)

Trong `apply_theme`, khi `theme.normalize.wb == Auto`:
- `analysis.wb.applied`: `recipe.base.wb = Wb { mode: Auto, kelvin, tint }` và ghi chú nêu kelvin, tint, `clamped`;
- ngược lại `base.wb.mode = AsShot` và ghi chú nêu `reason`.

`wb: as_shot` trong chủ đề giữ nguyên hành vi (không ước lượng được áp). Quy tắc `when/then` **không** đọc số liệu WB (không thêm `Metric` mới ở GĐ2c) và vẫn không được ghi `base.*`. `ThemeResult` không đổi kiểu; `analysis.wb` có sẵn trong `ThemeResult.analysis`.

### 3.4 Engine coi `auto` như `manual`

`edp-engine/src/reference/mod.rs`: điều kiện dùng WB đổi từ `w.mode == WbMode::Manual && ...` thành `matches!(w.mode, WbMode::Manual | WbMode::Auto) && ...` (kelvin và tint lấy từ Recipe). Không đổi shader, không đổi `params.rs`; Recipe cũ không đổi kết quả (`Auto` với kelvin 6500 và tint 0, hoặc `AsShot`, vẫn là không đổi). Test mới: Recipe `auto` kelvin K tint t cho ảnh giống từng bit Recipe `manual` cùng K và t (tham chiếu CPU); và đường GPU khớp CPU cho một ca `auto` (dung sai và backend như `b1_parity`).

### 3.5 Hệ quả với tài liệu Recipe

`docs/specs/recipe-theme.md` ghi `base.wb.kelvin` "chỉ khi `manual`": đổi thành "khi `manual` hoặc `auto` (với `auto` là giá trị do `edp-analyze` ước lượng, người dùng kéo thanh vẫn sửa được)". `recipe.schema.json` không cần đổi (kelvin và tint vốn hợp lệ ở mọi chế độ; kiểm bằng `check_recipes.py`).

### 3.6 Hiệu chỉnh ngưỡng bằng số đo (làm khi thực thi, như GĐ2b)

Controller chạy `estimate_wb` trên 6 ảnh mẫu (5 RAW và `white`) và ghi bảng: `neutral_count`, `neutral_fraction`, nghiệm, quyết định. Nếu ngưỡng khởi điểm làm cho **cả 6 ảnh cùng một kết quả** (luôn áp hay luôn bỏ qua) không phân biệt được gì, chỉnh ngưỡng chọn điểm, vùng chết hoặc mức trần theo số đo, ghi mọi thay đổi vào mục "Điều chỉnh" của spec này và khai báo trong kết quả. Không chỉnh để "đẹp ảnh": chỉnh về thẩm mỹ là việc của vòng duyệt bằng mắt (tiêu chí 6).

**Điều chỉnh 2026-11-13 (số đo của controller, `tools/analyze/wb_reference.py` và thử độ nhạy; ảnh sau chuẩn hóa tại EV của GĐ2a):** ngưỡng chroma 0,05 cho ước lượng **không ổn định theo ngưỡng**: với 0,05 tập "gần trung tính" lẫn màu của cảnh (đĩa chroma 0,05 quanh xám của Oklab chứa cả mảng màu nhạt), nên màu trung bình nghiêng theo màu cảnh. Ví dụ `nef` (EV +2,17): chroma ≤ 0,02 cho tint −34,0 và lệch +6,2 mired; ≤ 0,03 cho tint −66,1 và +11,9 mired; ≤ 0,05 cho tint −127,4 và +23,1 mired; ≤ 0,08 bộ giải không hội tụ. Ở ngưỡng 0,02 cả 6 ảnh cho nghiệm ôn hòa (lệch −13,2 đến +6,2 mired; tint −34,0 đến +11,5; ảnh `white` −2,2 mired và tint −3,8), nên **đổi `WB_MAX_CHROMA` từ 0,05 xuống 0,02**; các ngưỡng khác giữ nguyên. Hệ quả cần biết: (a) ám màu đủ nặng để chroma của vật trung tính vượt 0,02 (thử trên ảnh tổng hợp: lệch khoảng 35 mired trở lên với dải xám sáng) thì không còn đủ điểm và giữ `as_shot`, nên **mức trần 60 mired thực tế khó chạm tới** (trần tint 40 vẫn chạm được: `nef` tại EV +1,5 cho tint −42,7); (b) ước lượng phụ thuộc EV vì EV đổi tập pixel được chọn (không cháy và không quá tối): ví dụ `r6` lệch −1,8 mired tại EV −1,0 nhưng +6,4 mired tại EV 0,0 và +9,8 tại EV +1,5 (bản mốc dùng EV chuẩn hóa thật của ảnh).

### 3.7 Công cụ duyệt

Ví dụ mới `crates/edp-engine/examples/wb_review.rs <thư mục đích> <thư mục .f32>`: với mỗi ảnh trong 6 ảnh, render hai ảnh ở cạnh dài 1280 và 640: **mốc (chỉ chuẩn hóa EV) với `as_shot`** và **mốc với WB tự động**, cùng một chủ đề do plan chọn (đề xuất: `neutral-muse`) cho cả hai; bảng ghép 2 cột (`as_shot` | `auto`) × 2 hàng (mốc | chủ đề); `report.json` ghi `analysis.wb` từng ảnh. Chỉ in số, không mở ảnh. `theme_review` của GĐ2b dùng `auto_edit` nên tự đổi theo (kết quả 30 Recipe mới); `check_recipes.py` đổi để đòi: `base.wb.mode == "auto"` với kelvin và tint **bằng** `analysis.wb` của báo cáo khi `applied`, ngược lại `as_shot`.

### 3.8 Kiểm chứng

1. **Test `edp-analyze`:**
   - ảnh trung tính hoàn toàn (xám): `WithinDeadZone`, `kelvin = 6500`, `tint = 0`;
   - ảnh không có điểm gần trung tính (toàn màu bão hòa): `TooFewNeutrals`;
   - ảnh tổng hợp có lệch **đã biết**: lấy ảnh gồm dải xám và các mảng màu, nhân ma trận **nghịch đảo** của `wb_matrix(K, t)` (tham chiếu của engine) để tạo ám màu (K, t); `estimate_wb` phải tìm lại (K, t) trong dung sai ghi ở plan (mired và tint) khi lệch nằm trong mức trần, và `clamped = true` khi lệch vượt trần;
   - lệch trong vùng chết giữ `as_shot`;
   - hai lệch ngược dấu (ám cam và ám xanh) cho `cast_mired` ngược dấu;
   - `wb_matrix` sao khớp engine; EV không cắt điểm cháy sai (điểm cháy sau nhân EV không được chọn).
2. **numpy độc lập:** `tools/analyze/wb_reference.py` tính `neutral_count`, `neutral_fraction`, nghiệm (kelvin, tint) từ cùng `.f32` (tự cài Oklab, Planckian, Bradford và bộ giải; dùng **cùng thuật toán và số bước** để so từng số; không phụ thuộc mã Rust); Rust so với numpy trên 6 ảnh mẫu (dung sai ghi trong plan).
3. **Test `edp-theme`:** `wb: auto` khi `applied` ghi `Auto` với kelvin và tint của `analysis.wb`; khi không áp ghi `AsShot` và ghi chú nêu `reason`; `wb: as_shot` không bao giờ ghi `Auto`; kết quả tất định.
4. **Test `edp-engine`:** mục 3.4.
5. **Chuỗi trên ảnh thật:** `theme_review` (30 Recipe) và `check_recipes.py` đổi như 3.7: 0 kiểm tra hỏng; `wb_review` chạy 6 ảnh; bảng quyết định và số đo từng ảnh vào báo cáo.
6. **wasm:** `edp-analyze` và `edp-theme` build `wasm32-unknown-unknown`; `edp_wasm.wasm` có thể đổi kích thước (engine đổi mã): ghi số mới.

## 4. Phạm vi

**Trong phạm vi:** mục 3; `GD2c-results.md`, `GD2c.json`; hướng dẫn duyệt (`docs/gd2/GD2c-huong-dan-duyet-can-bang-trang.md`, controller viết); cập nhật `docs/specs/color-pipeline.md` mục 7 (dòng WB: chế độ thận trọng, vùng chết, mức trần), `docs/specs/recipe-theme.md` (ngữ nghĩa `base.wb.mode = auto`, bảng số liệu nếu cần, mục 5.3), `docs/architecture/architecture.md` (hàng `edp-analyze`), `CLAUDE.md` (hàng bảng và trạng thái).

**Ngoài phạm vi:** xem mục 1; không sửa BRD, SRS, Diagrams, `recipe.schema.json` (trừ khi `check_recipes.py` phát hiện cần), shader, `edp-raw`, `edp-export`, `edp-wasm` (chỉ build lại).

## 5. Câu hỏi mở và quyết định

1. Thuật toán (hướng A), mọi ngưỡng (0,9; 0,05; **0,02** sau điều chỉnh ở mục 3.6; 500 điểm; 2%; vùng chết 10 mired và 5 tint; trần 60 mired và 40 tint) là **đề xuất của trợ lý** (SRC-004); chủ dự án duyệt cùng spec và có thể chỉnh sau lần xem đầu.
2. `auto` hoạt động như `manual` theo giá trị đã lưu (3.4) là đề xuất của trợ lý để Recipe tự đủ thông tin; chủ dự án duyệt cùng spec.
3. Ảnh duyệt: 5 RAW và 1 JPG nền trắng (của chủ dự án); chưa đạt cỡ khoảng 20 ảnh; ảnh có người chỉ chủ dự án xem.

## 6. Rủi ro và giới hạn

1. **Không có đáp án đúng** (không bảng xám, ASM-010): "đúng" chỉ là "Rust khớp numpy" và "chủ dự án thấy ổn".
2. **Giả định có vật trung tính:** ảnh toàn mảng màu lớn (cỏ, tường màu, ảnh macro) có thể có đủ điểm nhưng sai ("trung tính" chỉ là mảng màu nhạt): vùng chết và mức trần giới hạn thiệt hại; ảnh quá ít điểm thì giữ `as_shot`.
3. **Ám nặng bị bỏ qua:** nếu ám màu làm chroma của vật trung tính vượt 0,02 thì không đủ điểm và giữ `as_shot` (đúng tinh thần thận trọng, nhưng không sửa được ám nặng; mức trần 60 mired gần như không bao giờ chạm tới, mục 3.6).
3b. **Ước lượng phụ thuộc EV chuẩn hóa** (mục 3.6): đổi EV (ví dụ bằng `exposure_offset` của chủ đề) không đổi ước lượng đã ghi, vì WB đo tại EV chuẩn hóa chưa cộng offset.
4. **Tông ấm chủ ý** (hoàng hôn, đèn vàng): có thể bị sửa một phần (tối đa 60 mired); chủ đề Warm Film áp grading ấm **sau** cân bằng trắng nên vẫn có tông ấm của chủ đề.
5. **WB thay đổi độ sáng nhẹ** (Bradford trong linear Rec.2020): EV đã chuẩn hóa trước WB, không đo lại sau WB.
6. **Ảnh JPG đã tone** (`white`) chỉ là phép thử gần đúng; chưa có RAW nền trắng thật.
7. wasm đổi kích thước do engine đổi mã (ghi số mới).

## 7. Tiêu chí ra

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; số đo lấy từ lệnh đã chạy.

1. Test mục 3.8 điểm 1, 3, 4 đạt; `cargo test --workspace` (ba biến môi trường) đạt; `edp-analyze` và `edp-theme` build `wasm32`; ghi kích thước wasm.
2. Rust khớp numpy độc lập trên 6 ảnh (mục 3.8 điểm 2).
3. Ảnh tổng hợp: tìm lại lệch đã biết trong dung sai; ca không đủ điểm và vùng chết giữ `as_shot` đúng lý do.
4. Chuỗi 5 chủ đề × 6 ảnh: 30 Recipe hợp lệ theo schema, `check_recipes.py` đổi (0 kiểm tra hỏng); `base.wb` khớp `analysis.wb`; engine coi `auto` giống `manual` (test CPU và GPU).
5. Tài liệu mục 4 cập nhật; `GD2c-results.md` và `GD2c.json` ghi mọi số đo và khai báo (gồm điều chỉnh ngưỡng nếu có); BRD, SRS, Diagrams không đổi.
6. **Chủ dự án duyệt bằng mắt** bảng ghép `as_shot` và `auto` (không ảnh nào bị ám màu nặng hơn; ảnh tông ấm chủ ý không bị mất hẳn tông); trước đó `PENDING_OWNER`.

## 8. Việc để sau

Mask da và `skin_fraction` (GĐ2d; luật `protect-skin`, cân bằng trắng theo vùng khuôn mặt); cường độ cân bằng trắng theo chủ đề; hướng B hoặc C nếu A không đủ; duyệt trên bộ ảnh lớn hơn (khoảng 20 ảnh); RAW nền trắng thật.
