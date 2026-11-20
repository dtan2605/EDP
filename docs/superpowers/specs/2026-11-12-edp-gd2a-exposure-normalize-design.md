# GĐ2a — Chuẩn hóa phơi sáng tự động (`edp-analyze`): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-12 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-12).** Chủ dự án chọn phạm vi "phơi sáng + chống cháy sáng" và hướng A (trung vị về `mid_gray_luma`, kẹp, chống cháy) ngày 2026-11-12; plan: `docs/superpowers/plans/2026-11-12-edp-gd2a-exposure-normalize.md` (đã duyệt 2026-11-12); **thực thi xong, GĐ2a đóng 2026-11-12** (chủ dự án chọn `max_abs_ev` = 4, `clip_limit` = 0,05), kết quả: `docs/gd2/GD2a-results.md`. **Sửa đổi r1 (mục 8, 2026-11-12): trung vị chỉ được tăng sáng**, plan: `docs/superpowers/plans/2026-11-12-edp-gd2a-r1-no-darken.md` (đã duyệt 2026-11-12); thực thi xong 2026-11-12, tiêu chí r1.1 đến r1.5 và r1.7 PASS, r1.6 (chủ dự án xem `6_white.png`) PASS; r1 đã đóng 2026-11-12). Sau khi duyệt, khi dựng mã thử (2026-11-12) controller sửa ba chỗ kỹ thuật: dung sai so với numpy (mục 3.4 điểm 2, tiêu chí 3), bất biến lật/xoay của `mean_luma` (mục 3.4 điểm 1) và nơi đặt test ảnh thật (`edp-analyze/tests`, không phải `edp-engine/tests`) |
| Thuộc | GĐ2 (phân tích ảnh, theo `docs/superpowers/specs/2026-11-08-edp-auto-edit-design.md` dòng "GĐ2"); sub-project đầu tiên của `edp-analyze` |
| Dựa trên | FR-010 (AC-FR-010-01, AC-FR-010-02), UC-003 (`docs/srs/srs.md`); `docs/specs/color-pipeline.md` mục 7 (hàng "Phơi sáng" và "Chống cháy sáng", cột Phương pháp là Đề xuất); `docs/specs/recipe-theme.md` mục 3 (`base.exposure`), 5.2, 5.3; `docs/specs/themes.md` mục 1 điểm 3; `docs/architecture/architecture.md` (dòng `edp-analyze`); `docs/gd1/GD1c2-results.md` (ảnh đầu vào có thể vượt 1,0) |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu

Tạo crate `edp-analyze` với hàm thuần **tính EV chuẩn hóa phơi sáng** cho một ảnh đã giải mã (f32 tuyến tính Rec.2020, có thể lớn hơn 1,0), để bước áp Theme sau này ghi vào `base.exposure` (FR-010, UC-003). Lý do cần: RAW giải mã tuyến tính không tự làm sáng; `DSC_0995.NEF` phải tăng khoảng +2 EV mới xem được (`docs/gd1/GD1b2-results.md`), còn ảnh R6 đã có 35% pixel chạm 1,0.

Chỉ phần **phơi sáng và chống cháy sáng**. Cân bằng trắng tự động, vùng khuôn mặt, quy tắc thích ứng của Theme và sinh Recipe đầy đủ nằm ngoài phạm vi (mục 4).

## 2. Dữ kiện đã đo (controller, 2026-11-12; chỉ số, không xem ảnh)

Luma là tổ hợp tuyến tính Y = 0,2627 R + 0,6780 G + 0,0593 B của ảnh decode f32 (hệ số BT.2020 cho Rec.2020; engine hiện không có hằng số luma này vì dùng Oklab, nên đây là định nghĩa mới của `edp-analyze`). NEF, ARW, CR2 và CR3 EOS RP đo ở chế độ `Clip` (dữ liệu `target/review/c-ref`); R6 ở `Rebuild(7)` (`target/review/c2/rebuild7.f32`). Mặc định giải mã hiện là `Rebuild(7)`, nên bảng phải đo lại trên dữ liệu `Rebuild(7)` của cả 5 ảnh (tiêu chí 4). Cột "EV trung vị" là `log2(0,18 ÷ trung vị Y)`. Cột "EV trần" là `−log2(M_q)`, với M_q là phân vị `1 − L` của giá trị lớn nhất ba kênh `M = max(R,G,B)`, tức EV lớn nhất để không quá tỷ lệ L pixel vượt 1,0 sau khi nhân.

| Ảnh | Trung vị Y | EV trung vị | Trần L=2% | Trần L=5% | Cuối (kẹp ±2) L=2% | Cuối L=5% | Trung vị sau (L=5%) | Pixel có kênh ≥ 0,999 ở EV 0 |
|---|---|---|---|---|---|---|---|---|
| NEF (Z 30) | 0,0110 | +4,03 | +1,55 | +2,18 | +1,55 | +2,00 | 0,044 | 0,20% |
| ARW (ILCE-7M4) | 0,0398 | +2,18 | +0,42 | +0,92 | +0,42 | +0,92 | 0,075 | 0,13% |
| CR2 (5D II) | 0,1487 | +0,28 | +2,00 | +2,04 | +0,28 | +0,28 | 0,180 | 0% |
| CR3 (EOS RP) | 0,1410 | +0,35 | +0,66 | +0,96 | +0,35 | +0,35 | 0,180 | 0,03% |
| CR3 (EOS R6) | 0,2307 | −0,36 | −0,82 | −0,82 | −0,82 | −0,82 | 0,131 | 34,9% |

Số liệu từ `/e/tools/tmp/luma_stats.py` và `/e/tools/tmp/cap_stats.py` (chạy trong phiên này; plan phải chép thành script trong `tools/` rồi chạy lại làm tham chiếu độc lập, mục 6 tiêu chí 4). Ba nhận xét từ số đo, **không** phải kết luận thẩm mỹ:

1. **Chống cháy sáng là ràng buộc chính ở ảnh tối và nhiều dải tương phản** (NEF, ARW), không phải trung vị: với L = 2%, NEF chỉ lên +1,55 EV (trung vị sau 0,032) và ARW +0,42 EV (0,053). Ngưỡng L quyết định ảnh tối có sáng lên hay không.
2. **Ảnh R6** bị chống cháy hạ xuống −0,82 EV, đúng `−log2(1,763)`: pixel cháy hẳn lên tới trần dữ liệu thật của (c2) (hệ số 1,763), nên sau khi hạ chúng nằm đúng ở 1,0 (trắng), không ám màu.
3. Ảnh CR2 và CR3 (EOS RP) gần đúng mục tiêu mà không bị ràng buộc.

Ngưỡng cháy trong các quy tắc Theme (`themes.md`): `protect-highlights` kích hoạt khi `clipped_highlights` lớn hơn 0,02 đến 0,03. Nếu chuẩn hóa đã giữ L bằng 2% thì các quy tắc đó không bao giờ chạy; vì vậy đề xuất L ban đầu **5%** (mục 3.3).

## 3. Thiết kế

### 3.1 Crate và API

Crate mới `crates/edp-analyze` (thêm vào `members`), phụ thuộc duy nhất `edp-core` (lấy `ImageBuf`). Thuần CPU, chạy một luồng, không `unsafe`, không phụ thuộc ngoài, build được `wasm32-unknown-unknown`.

```rust
pub struct NormalizeParams {
    pub mid_gray_luma: f64, // mặc định 0,18; hợp lệ (0, 1]
    pub max_abs_ev: f64,    // mặc định 2,0; hợp lệ (0, 5] (khoảng của Recipe base.exposure)
    pub clip_limit: f64,    // mặc định 0,05; hợp lệ [0, 1)
}
pub enum EvLimit { None, MaxEv, MinEv, Highlights }
pub struct Analysis {
    pub exposure_ev: f64,        // EV chuẩn hóa cuối; ghi vào base.exposure ở bước sau
    pub ev_to_mid_gray: f64,     // log2(mid_gray ÷ trung vị Y); +∞ nếu trung vị bằng 0
    pub ev_highlight_cap: f64,   // EV lớn nhất để tỷ lệ pixel cháy không vượt clip_limit; +∞ nếu không giới hạn
    pub limited_by: EvLimit,
    // Số liệu sau chuẩn hóa (luma TUYẾN TÍNH, mục 5 điểm 3):
    pub mean_luma: f64,
    pub luma_p05: f64,
    pub luma_p95: f64,
    pub clipped_highlights: f64, // tỷ lệ pixel có max(R,G,B) × 2^exposure_ev > 1,0
}
pub enum AnalyzeError { EmptyImage, NonFinite, InvalidParams }
pub fn analyze(img: &edp_core::ImageBuf, p: &NormalizeParams) -> Result<Analysis, AnalyzeError>;
```

`Default` cho `NormalizeParams` là ba giá trị mặc định ở trên (giá trị Đề xuất, mục 3.3). Không có trạng thái ngoài hàm.

### 3.2 Thuật toán (hướng A)

1. **Một lượt đọc toàn ảnh** (không lấy mẫu, để kết quả bất biến theo lật và xoay): với mỗi pixel tính `Y = max(0, 0,2627 r + 0,6780 g + 0,0593 b)` và `M = max(0, r, g, b)` bằng f32, theo thứ tự phép tính cố định; giá trị không hữu hạn trả `NonFinite`. Mỗi giá trị vào một **histogram thô** với chỉ số `bit(f32) >> 17` (8 bit mũ, 6 bit phần định trị đầu: 64 ô mỗi lũy thừa 2, chỉ dùng số nguyên, không `log`/`pow`, nên chạy giống nhau trên native và wasm32). Ô 0 gom cả 0 và số dưới chuẩn. Tổng Y cộng vào bộ cộng f64 theo thứ tự quét.
2. **Phân vị** của histogram: ô nhỏ nhất mà tổng tích lũy đạt `ceil(p × N)`; giá trị đại diện là điểm giữa ô (chỉ để tính trung vị, p05, p95); sai số tương đối tối đa 0,78% (nửa ô), nghĩa là tối đa 0,0112 EV cho trung vị, p05, p95. Với `M_q` ở bước 4 (cạnh trên của ô) sai số chỉ một phía: `ev_highlight_cap` thấp hơn giá trị chính xác tối đa một ô đầy, nghĩa là tối đa 0,0224 EV.
3. `ev_to_mid_gray = log2(mid_gray ÷ trung vị Y)` (f64).
4. `ev_highlight_cap = −log2(M_q)` với `M_q` là **cạnh trên** của ô chứa phân vị `1 − clip_limit` của M (cạnh trên để bảo đảm tỷ lệ vượt không quá L); `+∞` nếu ô đó là ô 0.
5. `exposure_ev = clamp(min(ev_to_mid_gray, ev_highlight_cap), −max_abs_ev, +max_abs_ev)`. `limited_by`: `MaxEv` hoặc `MinEv` nếu clamp có tác dụng; nếu không, `Highlights` khi `ev_highlight_cap < ev_to_mid_gray`; còn lại `None`. **Đã sửa ở r1 (mục 8): `ev_to_mid_gray` trong công thức này được thay bằng `max(ev_to_mid_gray, 0)` và thêm `limited_by` = `NoDarken`.**
6. **Số liệu sau chuẩn hóa**: `mean_luma`, `luma_p05`, `luma_p95` bằng giá trị trước nhân với `2^exposure_ev` (phép nhân tuyến tính nên đúng chính xác). `clipped_highlights` đếm chính xác lượt thứ hai: `M × g > 1,0` với `g = 2^exposure_ev` đổi sang f32.

Hàm không đổi ảnh, không cấp phát lớn (histogram 2 mảng cố định). Thời gian đo ghi nhận, không phải chỉ tiêu (DEC-018).

### 3.3 Tham số: giá trị ban đầu và cách chốt

| Tham số | Giá trị ban đầu | Nguồn | Cách chốt |
|---|---|---|---|
| `mid_gray_luma` | 0,18 | `recipe-theme.md` 5.1 (`targets.mid_gray_luma`), `color-pipeline.md` mục 7 | theo Theme (khóa `normalize.targets`), mặc định 0,18 |
| `max_abs_ev` | 2,0 | `color-pipeline.md` mục 7 ("kẹp trong ±2 EV", Đề xuất) | chủ dự án duyệt bằng mắt ở gói ảnh (tiêu chí 6); NEF cần +4,03 nên gói có cột ±4 để so |
| `clip_limit` | 0,05 | **Đề xuất của spec này**, không có trong tài liệu: tài liệu chỉ ghi ngưỡng "chốt khi thử với ảnh thật"; chọn lớn hơn ngưỡng 0,02 đến 0,03 của quy tắc Theme để các quy tắc đó còn tác dụng | chủ dự án duyệt bằng mắt; gói có cột L = 2%, 5%, 10% để so |

`exposure_offset` của Theme (`themes.md`) cộng **sau** vào `base.exposure` ở bước áp Theme; `analyze` không biết về nó.

### 3.4 Kiểm chứng và gói ảnh

1. **Test đơn vị trên ảnh tổng hợp** (`edp-analyze`): ảnh đồng nhất (EV đúng, `limited_by`), dốc đều, một ô sáng nhỏ làm chống cháy hoạt động (đúng `Highlights`), kẹp `MaxEv` và `MinEv`, ảnh toàn đen (`ev_to_mid_gray` = +∞, kẹp `MaxEv`), `NonFinite`, `EmptyImage`, `InvalidParams`; **bất biến**: nhân ảnh với `2^k` thì `ev_to_mid_gray` và `ev_highlight_cap` giảm đúng `k` (histogram dịch nguyên `64k` ô; sai khác tối đa 1e-12 do `log2` f64); lật ngang, lật dọc và xoay 90° cho cùng mọi trường bằng nhau từng bit, trừ `mean_luma` (tổng f64 theo thứ tự quét) chênh tương đối tối đa 1e-12.
2. **So với tham chiếu độc lập (Python numpy) trên 5 ảnh mẫu**: giải mã bằng `edp-raw-cli` (mặc định `Rebuild(7)`) ra `.f32`; script numpy tính trung vị và phân vị chính xác theo cùng công thức Y, M, đưa ra EV trung vị, EV trần, EV cuối; test của Rust (đặt ở `crates/edp-analyze/tests/real_samples.rs`, cùng quy ước của (c2): biến môi trường `EDP_EXPOSURE_F32` trỏ thư mục `.f32` và `reference.json`, thiếu thì test **hỏng**) so ba EV: `ev_to_mid_gray` **chênh tối đa 0,0125 EV**; `ev_highlight_cap` và `exposure_ev` **chênh tối đa 0,025 EV** và `ev_highlight_cap` của Rust không lớn hơn giá trị numpy (sai số một phía, mục 3.2 điểm 2). Giới hạn lấy từ sai số ô, không phải dung sai tùy ý.
3. **Engine**: thêm `edp-analyze` làm dev-dependency của `edp-engine` để ví dụ dùng; `edp-engine` và `edp-wasm` không phụ thuộc `edp-analyze` trong mã chạy (chỉ ví dụ của engine dùng).
4. **Gói ảnh duyệt** (ví dụ `review_exposure` trong `crates/edp-engine/examples`, cùng khuôn `review_highlight`): với mỗi ảnh trong 5 ảnh mẫu, thu nhỏ trong không gian tuyến tính (trung bình theo diện tích, không dùng thư viện ngoài) về chiều rộng cố định (chốt ở plan), render bằng engine với Recipe chỉ có `base.exposure` (các giá trị khác mặc định), xuất PNG 8-bit sRGB, mỗi tệp một hàng cột: **EV 0**, **tự động (L 2%, ±2)**, **tự động (L 5%, ±2)**, **tự động (L 5%, ±4)**, kèm README ghi EV của từng cột, `limited_by` và số liệu sau chuẩn hóa. Subagent **không mở ảnh** (CLAUDE.md quy tắc 9); chỉ chủ dự án xem.
5. **Bảng số trên 5 ảnh**: EV, `limited_by`, trung vị Y trước và sau, `clipped_highlights` trước và sau, thời gian `analyze` (ghi nhận).
6. `cargo build -p edp-analyze --target wasm32-unknown-unknown --release` đạt; `cargo tree` của `edp-wasm` không đổi (kích thước wasm của `edp-wasm` không đổi).

## 4. Phạm vi

**Trong phạm vi:** mục 3 (crate, API, thuật toán, tham số, test, tham chiếu numpy, gói ảnh), script tham chiếu trong `tools/`, kết quả (`docs/gd2/GD2a-results.md`, `GD2a.json`), cập nhật `docs/specs/color-pipeline.md` mục 7 và `docs/specs/recipe-theme.md` mục 5.3 (ghi định nghĩa luma tuyến tính), `docs/architecture/architecture.md` (xác nhận cài đặt phần phơi sáng của `edp-analyze`), `CLAUDE.md`.

**Ngoài phạm vi:** cân bằng trắng tự động (`as_shot` vẫn là mặc định); vùng quan trọng theo khuôn mặt (chưa có mask trong Rust, dùng cả ảnh); các số liệu còn lại của `recipe-theme.md` 5.3 (`clipped_shadows`, `mean_hue_warmth`, `mean_saturation`, `skin_fraction`, `dominant_hue`; `clipped_shadows` thiếu định nghĩa ngưỡng trong tài liệu); bộ quy tắc Theme, áp Theme và sinh Recipe (FR-010 đầy đủ, AC-FR-010-01, AC-FR-010-02); API, UI, ghi vào cơ sở dữ liệu. Không sửa BRD, SRS, Diagrams (không cần Change Request: cài đặt phần của FR-010 đã duyệt).

## 5. Rủi ro và giới hạn

1. **Ảnh sản phẩm nền trắng (mục đích chính của studio-pro).** Trung vị của cả ảnh sẽ cao (nền chiếm nhiều diện tích) nên `ev_to_mid_gray` âm lớn, kẹp ở −`max_abs_ev`: nền trắng bị kéo xuống xám đến 2 EV. Chống cháy không cứu được vì nó chỉ hạ EV. Tài liệu đề xuất vùng quan trọng theo khuôn mặt, nhưng ảnh sản phẩm không có mặt. **Chưa có mẫu ảnh loại này** trong `spikes/samples`; gói ảnh không chứng minh được. Cần chủ dự án thêm 1 đến 2 RAW sản phẩm nền trắng để thử (mục 6 tiêu chí 6), nếu không thì ghi nhận là giới hạn đã biết.
2. **Ảnh cố ý tối hoặc sáng (low-key, high-key)** cũng bị kéo về trung bình; Theme có `exposure_offset` để bù, nhưng đó là hằng số theo Theme, không theo ảnh.
3. **Luma tuyến tính hay mã hóa sRGB.** `mid_gray_luma` 0,18 là tuyến tính; các ngưỡng trong `themes.md` (ví dụ `mean_luma > 0,55` ở `dreamy-muse`) đọc như giá trị mã hóa. Spec này định nghĩa mọi số liệu luma là **tuyến tính**; các ngưỡng đó phải chỉnh lại khi áp Theme (giai đoạn sau). Cần ghi rõ ở `recipe-theme.md` 5.3 (cập nhật ở mục 4).
4. Số liệu Theme tính trên ảnh **sau** chuẩn hóa là cách hiểu của spec (quy tắc chạy sau bước chuẩn hóa, `recipe-theme.md` 5.2), tài liệu không nói rõ.
5. Chỉ 5 ảnh (5 model, mỗi model một ảnh); NEF, ARW, CR2, CR3 EOS RP chưa rõ nội dung cảnh vì không xem ảnh; kết luận chất lượng chỉ từ chủ dự án.
6. Histogram thô có sai số tối đa 0,0112 EV trên trung vị và phân vị và 0,0224 EV trên mức chống cháy (mục 3.2 điểm 2); dung sai so với numpy ở mục 3.4 điểm 2 dựa trên hai con số này.
7. Chỉ kiểm build `wasm32`, **chưa chạy** `analyze` trên wasm32 để so số với native; `clipped_highlights` dùng `2^ev` bằng f64 (`exp2`) có thể khác 1 ulp giữa nền tảng, nên pixel ngay ở ngưỡng có thể đếm khác một hai điểm.
8. Thời gian `analyze` trên ảnh 33 MP chưa đo (hai lượt đọc, một luồng); chỉ ghi nhận (DEC-018).

## 6. Tiêu chí ra

Kết quả mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`; số đo lấy từ lệnh đã chạy.

1. `cargo test --workspace` đạt (cần thêm biến môi trường thư mục `.f32` theo quy ước (c2), ghi ở `CLAUDE.md`), build `wasm32` của `edp-wasm` và của `edp-analyze` đạt, kích thước wasm của `edp-wasm` không đổi.
2. Test đơn vị mục 3.4 điểm 1 đạt, gồm các bất biến (nhân `2^k`, lật, xoay).
3. Trên 5 ảnh mẫu, ba EV của Rust chênh script numpy trong các giới hạn của mục 3.4 điểm 2 (0,0125 và 0,025 EV).
4. Script numpy tham chiếu nằm trong `tools/` và chạy lại được; số trong bảng mục 2 khớp đầu ra của nó (sửa spec nếu khác).
5. Bảng số mục 3.4 điểm 5 ghi vào kết quả (ghi nhận).
6. **Chủ dự án duyệt bằng mắt** gói ảnh (mục 3.4 điểm 4), chọn `max_abs_ev` và `clip_limit` (hoặc giữ giá trị ban đầu) và xác nhận cách xử lý ảnh sản phẩm nền trắng (thêm mẫu hoặc ghi nhận giới hạn); trước đó `PENDING_OWNER`.
7. `docs/gd2/GD2a-results.md` và `GD2a.json` ghi mọi số đo, khai báo điểm lệch và giới hạn; cập nhật tài liệu mục 4; không sửa BRD, SRS, Diagrams.

## 7. Việc để sau

- Cân bằng trắng tự động (`as_shot` hay `auto` theo độ tin cậy), kèm hiệu chuẩn nhiệt độ màu theo model.
- Vùng quan trọng theo khuôn mặt hoặc theo mask khi có (GĐ3), và xử lý ảnh sản phẩm nền trắng nếu gói ảnh cho thấy cần.
- Các số liệu còn lại của `recipe-theme.md` 5.3 và định nghĩa `clipped_shadows`.
- Bộ quy tắc Theme, áp Theme, sinh Recipe (FR-010 đầy đủ), hiệu chỉnh ngưỡng trong `themes.md` theo luma tuyến tính.
- Khử nhiễu theo ISO (`docs/superpowers/specs/2026-11-10-edp-gd1b3b-denoise-design.md`, mục "ngoài phạm vi").

## 8. Sửa đổi r1 (2026-11-12): trung vị chỉ được tăng sáng

**Bối cảnh.** Rủi ro mục 5 điểm 1 (ảnh sản phẩm nền trắng bị kéo xám) được thử bằng ảnh JPG nền trắng do chủ dự án cung cấp (`spikes/samples/pexels-felipepelaquim-10234879.jpg`, 3024×4032, giả định sRGB vì không có ICC, đổi sang f32 tuyến tính Rec.2020; chỉ đo số, không xem ảnh; JPG đã qua tone màu nên chỉ là phép thử gần đúng). Số đo (controller, 2026-11-12): trung vị luma tuyến tính 0,914 (p05 0,830; p95 0,965); 28,5% pixel có kênh lớn nhất ≥ 0,95; EV về 0,18 là −2,34; với mặc định hiện tại (L 5%, ±4 EV) EV cuối −2,35 và luma trung bình của khung ảnh đi từ 244 xuống 117 (thang 255): nền trắng thành xám trung bình. Chống cháy không cứu được vì trần của nó chỉ +0,04 EV.

**Quyết định của chủ dự án (2026-11-12):** chọn hướng "trung vị chỉ được tăng sáng" (trong ba hướng: trung vị chỉ tăng; bỏ pixel gần trắng khi tính trung vị; giữ nguyên chờ mask).

**Thay đổi.** `analyze` dùng `mid_up = max(ev_to_mid_gray, 0)` thay cho `ev_to_mid_gray` khi tính EV cuối: `exposure_ev = clamp(min(mid_up, ev_highlight_cap), −max_abs_ev, +max_abs_ev)`. Trung vị không bao giờ hạ sáng; chỉ chống cháy mới hạ (và `exposure_offset` của Theme hoặc thanh kéo, ngoài phạm vi `analyze`). `Analysis.ev_to_mid_gray` vẫn là giá trị thô (có thể âm). Thêm `EvLimit::NoDarken` (trung vị đòi hạ sáng nhưng bị chặn ở 0 EV). Thứ tự đặt `limited_by`: `MaxEv` (candidate > max), `MinEv` (candidate < −max), `Highlights` (`ev_highlight_cap < mid_up`), `NoDarken` (`ev_to_mid_gray < 0`), còn lại `None`. Không thêm tham số mới (hằng số 0 EV, ghi chú trong mã).

**Tác động đã đo (thư mục thử, 2026-11-12).** 5 ảnh RAW: mọi EV giữ nguyên (nef 1,5406; 2,0000; 2,1671; arw 0,4150; 0,9125; 0,9125; cr2 0,2687; cr3 0,3462; r6 −0,8202; ba bộ L2% ±2, L5% ±2, L5% ±4), vì chỉ R6 có EV trung vị âm và chống cháy đã thấp hơn (−0,82). Ảnh nền trắng: EV 0 ở cả ba bộ, `limited_by` = `NoDarken`, luma trung bình của khung ảnh giữ 244,4.

**Hệ quả chấp nhận.** Ảnh sáng nhưng chưa cháy (trung vị cao) không còn bị hạ về xám trung bình; muốn hạ phải dùng thanh kéo hoặc `exposure_offset`. Rủi ro mục 5 điểm 2 (ảnh cố ý sáng) giảm theo; điểm 1 giảm cho trường hợp nền trắng (chưa thử RAW thật).

**Mẫu thứ sáu `white` (JPG, phép thử gần đúng).** Thêm `tools/analyze/jpg_to_f32.py` (cầu nối JPG sang f32 tuyến tính Rec.2020; ma trận tính từ các màu cơ bản chuẩn); `white` vào danh sách ảnh của script numpy, test `real_samples` và ví dụ gói ảnh. Giới hạn: JPG là ảnh đã tone màu, không thay thế RAW; chưa có RAW nền trắng.

**Tiêu chí r1** (mỗi tiêu chí chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`):
1. 12 test đơn vị của `edp-analyze` đạt, gồm test mới `bright_image_without_clipping_is_not_darkened_by_the_median`.
2. `real_samples` đạt trên 6 ảnh × 3 bộ tham số, các EV của Rust chênh numpy trong giới hạn mục 3.4 điểm 2.
3. EV của 5 ảnh RAW giữ nguyên so với `docs/gd2/GD2a-results.md` (15 dòng).
4. Ảnh `white`: EV 0 và `NoDarken` ở cả ba bộ.
5. `cargo test --workspace` (ba biến môi trường; kỳ vọng 182 test), build wasm32 của `edp-wasm` và `edp-analyze` đạt, kích thước wasm không đổi.
6. **Chủ dự án xem `6_white.png`** trong gói ảnh mới (`target/review/e1/pack`) và xác nhận nền trắng giữ trắng, năm ảnh còn lại không đổi; chủ dự án xác nhận "đạt" 2026-11-12.
7. Cập nhật `docs/gd2/GD2a-results.md`, `GD2a.json`, `docs/specs/color-pipeline.md` mục 7, `CLAUDE.md`; không sửa BRD, SRS, Diagrams.
