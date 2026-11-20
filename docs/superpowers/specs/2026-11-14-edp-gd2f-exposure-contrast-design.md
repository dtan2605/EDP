# GĐ2f — Phơi sáng cho ảnh tương phản cao và ngược sáng: thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-14 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-14: "duyệt").** Khi brainstorm (2026-11-14) chủ dự án chọn: mở GĐ2f sau khi đóng GĐ2e có điều kiện; xem 5 biến thể trên 8 ảnh (4 ảnh lỗi `x13`, `x14`, `x22`, `x30` và 4 ảnh đối chiếu `x01`, `x07`, `x08`, `nef`) và nhận xét nguyên văn **"các E hiện tại quá tốt"** (biến thể E); chọn áp cho **cả 5 chủ đề** rồi duyệt lại |
| Thuộc | GĐ2 (tự động chỉnh); sửa lại phần chuẩn hóa phơi sáng của GĐ2a và luật của 5 chủ đề (GĐ2b) |
| Dựa trên | FR-010 (`docs/srs/srs.md`); `docs/gd2/GD2e-results.md` (mục Phát hiện: bốn ảnh lỗi phơi sáng); spec GĐ2a (`docs/superpowers/specs/2026-11-12-edp-gd2a-exposure-normalize-design.md`) và GĐ2b; `docs/specs/themes.md`, `docs/specs/recipe-theme.md`, `docs/specs/color-pipeline.md` |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và phạm vi

Ở GĐ2e chủ dự án thấy bốn ảnh lỗi phơi sáng sau khi tự động chỉnh: `x22` và `x30` **cháy sáng** (`x30` mất "vibe truyền thống"), `x13` và `x14` **vẫn tối**. Nguyên nhân (số đo, mục 2): một EV chung cho cả ảnh cộng giới hạn chống cháy chỉ đếm tỷ lệ điểm ảnh chạm trần (tối đa 5%) không xử lý được cảnh có vùng sáng nhỏ nhưng rất sáng cạnh chủ thể tối. Biến thể **E** (đã được chủ dự án xem và khen) đổi ba thứ cùng lúc: (a) nâng sáng tối đa **2 EV** thay vì 4; (b) cho phép tối đa **15%** điểm ảnh chạm trần thay vì 5%; (c) thêm **luật tông** nâng bóng và nén vùng sáng theo số liệu ảnh. GĐ2f đưa E vào hệ thống cho cả 5 chủ đề.

**Trong phạm vi:**
- đổi mặc định `NormalizeParams` ở `edp-analyze` (`max_abs_ev` 4,0 → 2,0; `clip_limit` 0,05 → 0,15) và các test, ví dụ, công cụ đang ghim giá trị cũ;
- thêm luật tông vào `themes/<id>/theme.json` của cả 5 chủ đề, tăng `version` lên 2;
- công cụ so sánh cũ và mới cho 5 chủ đề (`exposure_compare`) và bảng ghép để chủ dự án duyệt;
- kiểm độc lập bằng numpy cho bộ tham số mới; chạy lại 42 ảnh bằng `edp-auto`;
- cập nhật tài liệu (`themes.md`, `recipe-theme.md`, `color-pipeline.md`).

**Ngoài phạm vi:**
- tham số chuẩn hóa theo từng chủ đề (`normalize.clip_limit`, `max_ev` trong `theme.json`): chưa cần (mục 5, D6);
- thuật toán mới (tone mapping cục bộ, hợp nhất phơi sáng, trọng số theo khuôn mặt hay vùng, phục hồi vùng cháy ngoài `Rebuild(7)`);
- cân bằng trắng, tỷ lệ da, giải mã, xuất file (không đổi);
- giao diện, máy chủ, thanh kéo; hiệu chuẩn tinh từng chủ đề (chủ dự án sẽ duyệt và nêu chỗ cần chỉnh sau khi xem);
- đánh giá **thẩm mỹ** (không có đáp án đúng; chỉ chủ dự án xem).

Hệ quả: FR-010 (tự động chỉnh theo chủ đề) được cải thiện ở ảnh tương phản cao; SRS vẫn đúng, không cần Change Request.

## 2. Dữ kiện đã có (controller, 2026-11-14)

- **Mặc định hiện tại** (`crates/edp-analyze/src/lib.rs`): `NormalizeParams { mid_gray_luma: 0.18, max_abs_ev: 4.0, clip_limit: 0.05 }`, do chủ dự án chốt bằng mắt ở GĐ2a (2026-11-12) trên **5 ảnh**. `analyze` đưa trung vị luma tuyến tính về `mid_gray_luma` **chỉ theo chiều tăng sáng** (sửa đổi r1), rồi hạ EV nếu hơn `clip_limit` điểm ảnh có `max(R,G,B) × 2^EV > 1,0`, rồi kẹp `±max_abs_ev`. `EvLimit` ghi ràng buộc nào quyết định (`None`, `MaxEv`, `MinEv`, `Highlights`, `NoDarken`).
- **Số đo bốn ảnh lỗi** (`analyze` và `theme_review`, chủ đề `neutral-muse`): `x13` EV −1,32 bị chặn bởi vùng sáng (`Highlights`), `luma_p05` 0,0045, `luma_p95` 0,944, 4,94% chạm trần; `x14` −1,34, `Highlights`, p05 0,0059, p95 0,944, 4,66%; `x22` +3,14, không bị chặn, `mean_luma` 0,248, 2,84% chạm trần; `x30` +3,25, không bị chặn, `mean_luma` 0,435, 4,38% chạm trần.
- **Siết giới hạn cháy xuống 1% làm mọi ảnh tối hẳn**: `nef` từ +2,17 xuống +0,96 EV, `x30` từ +3,25 xuống −0,17 EV (thử nghiệm của controller): các ảnh này có vùng sáng nhỏ (1 đến 5% điểm ảnh) rất sáng, nên hạ EV cả ảnh để cứu vùng đó là sai; cần nới giới hạn và nén vùng sáng bằng tông.
- **Biến thể E** (thử nghiệm của controller, mã ném đi `exposure_variants.rs` ở thư mục thử `E:\tools\probe\gd2e`; bản xem trước 1000 px; chủ đề `neutral-muse`; chủ dự án xem ở `target\review\g2f\probe\<mã>_bien_the.jpg` và nhận xét "các E hiện tại quá tốt"): `NormalizeParams { max_abs_ev: 2.0, clip_limit: 0.15 }` cộng ba luật tông. Số đo: `x13` EV −0,48, `x14` −0,71 (nâng khoảng 0,8 EV, `mean_luma` 0,19 → 0,35 và 0,22 → 0,34); `x22` +2,00 (`MaxEv`), chạm trần 1,2%; `x30` +2,00, chạm trần 2,4%; `nef` +2,00, 4,1%; `x01` +1,37; `x07` +1,39 (14,9% chạm trần); `x08` −0,07.
- **Luật tông đã thử** (DSL của `theme.json`, GĐ2b): `lift-deep-shadows`: `luma_p05 < 0,01` thì cộng `tone.shadows` +25; `tame-bright-areas`: `luma_p95 > 0,85` thì cộng `tone.highlights` −25; `tame-clipping`: `clipped_highlights > 0,02` thì cộng `tone.highlights` −15.
- **Luật có sẵn của các chủ đề khác**: `studio-pro` đã có `protect-highlights` (`clipped_highlights > 0,02` thì cộng `tone.highlights` −15), **trùng đúng** `tame-clipping`; `dreamy-muse` có `protect-highlights` (`> 0,03` thì cộng `tone.whites` −10), `dont-lift-blacks-on-bright`; `elegant` có `tone.shadows` nền −5 và `recover-crushed-shadows`; `warm-film` có đường cong. Offset EV: `neutral-muse` +0,2, `studio-pro` +0,1, `dreamy-muse` +0,3, `elegant` −0,1, `warm-film` 0.
- **Nơi ghim giá trị cũ** (đọc từ mã): `lib.rs:646` (test `default` của `NormalizeParams`), các test và ví dụ dùng `NormalizeParams::default()` (`edp-theme`, `edp-analyze/tests/wb_estimate.rs`, `edp-auto/tests/report.rs`, ví dụ `theme_review`, `wb_review`, `export_demo`); `real_samples.rs` đã tự đặt ba bộ tham số (`clip_limit`, `max_abs_ev`) nên không phụ thuộc mặc định.
- **Chạy thử 42 ảnh với mặc định mới** (controller, 2026-11-14, `edp-auto`, `neutral-muse`, thư mục thử `gd2f`): 42/42 `ok`, `check_outputs.py` 0 kiểm tra hỏng. **25 trên 42 ảnh đổi EV hơn 0,25**; EV đổi trung bình +0,37; ràng buộc EV: cũ `Highlights` 31 và `None` 11, mới `None` 18, `MaxEv` 14 và `Highlights` 10; EV mới nằm trong [−0,71, +2,00]. Giảm nhiều nhất: `x30` +3,25 → +2,00, `x22` +3,14 → +2,00, `x31` +2,73 → +2,00. **Tăng nhiều nhất:** `x28` −1,09 → +1,01 (`mean_luma` mới 0,584, p95 4,19, 11,1% chạm trần), `x32` −0,29 → +1,29 (0,525, 14,9%), `x07` −0,09 → +1,39 (0,493, 14,9%), `x04` +0,77 → +2,00 (0,444, 11,3%), `arw` +0,91 → +2,00 (0,354, 9,9%): các ảnh này sáng hơn nhiều và nhiều vùng sáng bị nén bằng tông; chủ dự án chưa xem.
- Bộ 42 ảnh RAW ở `spikes/samples` (5 cũ, 37 bổ sung; spec GĐ2d D7); kết quả GĐ2e ở `target\review\g2e\run42` dùng làm "trước" cho `neutral-muse` (EV từng ảnh trong `report.json`).

## 3. Thiết kế

### 3.1 Mặc định chuẩn hóa mới (`edp-analyze`)

`NormalizeParams::default()` = `{ mid_gray_luma: 0.18, max_abs_ev: 2.0, clip_limit: 0.15 }`. Hai tham số vẫn là trường công khai nên ví dụ và test tự đặt được. Ý nghĩa: (a) EV bị kẹp trong ±2,0 **ở cả hai chiều** (ảnh cần nâng hơn +2 EV chỉ được +2; EV hạ cũng không quá −2); (b) hạ EV vì vùng sáng chỉ khi hơn 15% điểm ảnh chạm trần (thay vì 5%); trung vị vẫn chỉ được nâng (sửa đổi r1, không đổi). Thay đổi này **chung cho cả 5 chủ đề** và cho mọi nơi gọi `analyze` bằng mặc định (`edp-theme::auto_edit`, `edp-auto`, các công cụ duyệt). `analyze` không đổi thuật toán, chỉ đổi giá trị mặc định.

### 3.2 Luật tông thêm vào 5 chủ đề (`themes/<id>/theme.json`)

Thêm cuối danh sách `rules` của mỗi chủ đề (không đổi thứ tự các luật cũ):

| id | `when` | `then` | Chủ đề |
|---|---|---|---|
| `lift-deep-shadows` | `luma_p05 < 0,01` | `add tone.shadows +25` | cả 5 |
| `tame-bright-areas` | `luma_p95 > 0,85` | `add tone.highlights −25` | cả 5 |
| `tame-clipping` | `clipped_highlights > 0,02` | `add tone.highlights −15` | `neutral-muse`, `dreamy-muse`, `elegant`, `warm-film`; **không** thêm cho `studio-pro` (đã có `protect-highlights` giống hệt) |

`version` của mỗi chủ đề tăng từ 1 lên 2 (nội dung `theme.json` đổi). Các chỉ số ở điều kiện tính **sau** chuẩn hóa phơi sáng (theo GĐ2a: luma tuyến tính sau nhân `2^EV`); `tone.shadows` và `tone.highlights` còn được kẹp vào khoảng của schema (±100) bởi `Recipe::clamp_to_ranges` (đã có). Ba ngưỡng và ba mức cộng là **đề xuất của trợ lý**, đã thử trên 8 ảnh cùng chủ đề `neutral-muse`; các chủ đề khác chưa được chủ dự án xem với luật này (mục 6 điểm 3).

### 3.3 Công cụ so sánh cũ và mới (`edp-engine/examples/exposure_compare.rs`)

Với mỗi ảnh `.f32` (tuyến tính Rec.2020, định dạng `edp-raw-cli`) và mỗi chủ đề trong 5: tính **bản cũ** (`NormalizeParams` cũ `{max_abs_ev: 4.0, clip_limit: 0.05}`, chủ đề bỏ ba luật mới; riêng `studio-pro` giữ `protect-highlights` gốc) và **bản mới** (mặc định mới, chủ đề như trong `themes/`), render hai bản xem trước (cạnh dài 1000, đích sRGB) và ghi `<mã>_<chủ đề>_cu.jpg` và `_moi.jpg`, in EV, `limited_by`, tỷ lệ chạm trần, `mean_luma`, `luma_p05`, `luma_p95`, tông cuối. Script Python ghép bảng `<mã>_so_sanh.jpg`: mỗi hàng một chủ đề, hai ô (cũ trái, mới phải), nhãn chủ đề. Ảnh có thể chứa người: chỉ chủ dự án xem.

### 3.4 Kiểm chứng

1. **Test:** `cargo test --workspace` (bốn biến môi trường). Chỉ sửa test **đang ghim giá trị mặc định cũ hoặc phụ thuộc EV cũ**, mỗi sửa đổi nêu lý do trong báo cáo; không nới dung sai, không bỏ test. Thêm test: mặc định mới (`NormalizeParams::default()`), và test cho từng luật tông (điều kiện đúng và sai, kẹp khoảng).
2. **numpy độc lập:** thêm **bộ tham số thứ tư** (`clip_limit` 0,15, `max_abs_ev` 2,0) vào `tools/analyze/exposure_reference.py` và `crates/edp-analyze/tests/real_samples.rs`; Rust khớp numpy trên các ảnh của gói `target\review\e1` (dung sai như GĐ2a).
3. **Chủ đề hợp lệ:** 5 `theme.json` nạp được (`builtin_themes`), `version` 2, `check_recipes.py` 0 kiểm tra hỏng trên 30 Recipe (6 ảnh × 5 chủ đề).
4. **So sánh cũ và mới:** chạy `exposure_compare` cho **12 ảnh** × 5 chủ đề: 4 ảnh lỗi (`x13`, `x14`, `x22`, `x30`), 4 ảnh đối chiếu (`x01`, `x07`, `x08`, `nef`) và 4 ảnh có EV tăng nhiều nhất ở lần chạy thử 42 ảnh (`x28`, `x32`, `x04`, `arw`; chọn theo số, controller chưa xem ảnh); bảng số (EV, tỷ lệ chạm trần, `mean_luma`) vào kết quả.
5. **Bộ 42 ảnh bằng `edp-auto`** (`neutral-muse`, JPEG, `--with-baseline`): 42 trên 42 `ok`; `check_outputs.py` 0 kiểm tra hỏng; bảng EV cũ (từ `run42` của GĐ2e) so với mới từng ảnh (mã `xNN`): số ảnh đổi EV hơn 0,25 EV, nhiều nhất tăng và giảm; thời gian không đổi đáng kể.
6. **wasm:** `edp_wasm.wasm` giữ 1788272 byte; `edp-analyze` và `edp-theme` vẫn build `wasm32`.
7. **Duyệt bằng mắt:** chủ dự án xem bảng `exposure_compare` (8 ảnh × 5 chủ đề) và một số ảnh xuất đầy đủ; nêu chủ đề nào cần chỉnh luật riêng (ví dụ `elegant`).

## 4. Phạm vi triển khai (task dự kiến, chốt ở plan)

1. `edp-analyze`: mặc định mới, test, bộ tham số thứ tư ở numpy và `real_samples.rs`.
2. 5 `theme.json` (luật tông, `version` 2) và test chủ đề.
3. `exposure_compare` và script ghép bảng; chạy 8 ảnh × 5 chủ đề.
4. Chạy 42 ảnh bằng `edp-auto`, kiểm độc lập, bảng EV cũ và mới.
5. Toàn workspace, wasm, kết quả `docs/gd2/GD2f-results.md`; hướng dẫn duyệt.
6. Sau khi chủ dự án duyệt: cập nhật tài liệu (`themes.md`, `recipe-theme.md`, `color-pipeline.md`, CLAUDE.md).

## 5. Câu hỏi mở và quyết định

| # | Điều | Trạng thái |
|---|---|---|
| D1 | Hướng xử lý: biến thể E (nâng tối đa 2 EV, cho chạm trần 15%, luật tông) | **Đã quyết (chủ dự án: "các E hiện tại quá tốt")** |
| D2 | Phạm vi: cả 5 chủ đề, rồi duyệt lại | **Đã quyết (chủ dự án)** |
| D3 | Giá trị: `max_abs_ev` 2,0, `clip_limit` 0,15; ba luật tông (ngưỡng 0,01, 0,85, 0,02; mức +25, −25, −15) | Đề xuất của trợ lý, đã thử trên 8 ảnh ở `neutral-muse` (chủ dự án thấy tốt) |
| D4 | `studio-pro` không thêm `tame-clipping` vì đã có `protect-highlights` giống hệt | Quyết định của trợ lý (tránh áp hai lần) |
| D5 | `elegant` (cố ý hạ bóng, tương phản cao) nhận cả `lift-deep-shadows` ở bản đầu | Quyết định của trợ lý (đồng nhất 5 chủ đề); chủ dự án sẽ xem và nêu chỗ chỉnh riêng |
| D6 | Tham số chuẩn hóa theo từng chủ đề | Để sau: chưa cần; làm khi có chủ đề cần giá trị khác (xem `exposure_compare`) |

## 6. Rủi ro và giới hạn (khai báo trước)

1. **Thay đổi toàn cục và thay quyết định đã chốt của GĐ2a** (4 EV, 5%, chủ dự án chốt trên 5 ảnh): ảnh đã quen kết quả cũ sẽ đổi EV; bộ 42 ảnh ghi số ảnh đổi nhiều.
2. **Ngưỡng và mức cộng của luật tông suy từ 4 ảnh lỗi** (nguy cơ khớp quá mức); 4 ảnh đối chiếu chỉ là phép kiểm hồi quy sơ bộ, không phải bộ đánh giá lớn.
3. **Chỉ `neutral-muse` đã được chủ dự án xem với biến thể E**; bốn chủ đề còn lại chưa xem (đặc biệt `elegant`, cố ý tối và tương phản cao; `studio-pro`, nền trắng có thể chạm trần nhiều hơn).
4. **Cho phép 15% điểm ảnh chạm trần** có thể làm cháy vùng sáng lớn ở ảnh khác ngoài các ảnh đã xem: ở lần chạy thử, `x28`, `x32`, `x07` sáng hơn rất nhiều (độ sáng trung bình mới 0,5 đến 0,58, p95 đến 4,19) và 14 ảnh chạm giới hạn nâng 2 EV; nén vùng sáng chỉ bằng `tone.highlights` (tối đa −50 sau luật) và `whites`. **Đây là rủi ro lớn nhất: chủ dự án phải xem các ảnh này** (mục 3.4 điểm 4 và 7).
5. **Ảnh cần nâng hơn +2 EV** (như `x22`, `x30`) chỉ được nâng +2 nên tối hơn mức trung vị 0,18 (chủ dự án thấy tốt ở E).
6. Chưa kiểm trên ảnh nền trắng RAW thật (chỉ có JPG `white` ở bộ GĐ2a); chưa đo trên ảnh ngoài bộ 42.
7. Không có đáp án đúng về thẩm mỹ; mọi tham số là đề xuất; chỉ chủ dự án xem ảnh.

## 7. Tiêu chí ra

| # | Tiêu chí | Cách chứng minh |
|---|---|---|
| 1 | Test đạt, wasm không đổi | `cargo test --workspace`; wasm 1788272 byte; `edp-analyze`, `edp-theme` build wasm32 |
| 2 | Mặc định mới và luật tông có test; Rust khớp numpy ở bộ tham số mới | 3.4 điểm 1 và 2 |
| 3 | 5 chủ đề hợp lệ, `version` 2; 30 Recipe hợp lệ | 3.4 điểm 3 |
| 4 | So sánh cũ và mới: bảng số cho 12 ảnh × 5 chủ đề | 3.4 điểm 4 |
| 5 | Bộ 42 ảnh chạy hết (42 / 42 `ok`), 0 kiểm tra hỏng, bảng EV cũ và mới | 3.4 điểm 5 |
| 6 | Tài liệu cập nhật | kiểm tệp |
| 7 | Chủ dự án duyệt bằng mắt (ảnh lỗi đã tốt hơn, ảnh đối chiếu không xấu đi, mỗi chủ đề không xấu rõ ràng) | `PASS` nếu duyệt, có điều kiện khai báo nếu chỉ nhận xét chung hoặc chỉ ra chủ đề cần chỉnh |

Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`.

## 8. Việc để sau

- Tham số chuẩn hóa theo từng chủ đề; luật tông riêng và hiệu chuẩn tinh từng chủ đề sau khi chủ dự án xem.
- Thuật toán mới nếu luật tông không đủ (tone mapping cục bộ, hợp nhất phơi sáng, trọng số theo vùng).
- Bộ ảnh đánh giá lớn hơn (khoảng 20 ảnh mỗi chủ đề, có ảnh nền trắng RAW và nhiều cảnh ngược sáng), đo công bằng theo tông da.
- Nền máy chủ, giao diện, chỉnh cục bộ (GĐ3), xuất `.cube` và DNG (như đã ghi ở GĐ2e).
