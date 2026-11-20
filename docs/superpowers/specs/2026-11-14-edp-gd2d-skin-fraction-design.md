# GĐ2d — Tỷ lệ da `skin_fraction` bằng model (`edp-mask`, `edp-theme`): thiết kế

| Mục | Giá trị |
|---|---|
| Ngày | 2026-11-14 |
| Trạng thái | **Đã duyệt (chủ dự án, 2026-11-14: "duyệt").** Khi brainstorm (2026-11-13 đến 2026-11-14) chủ dự án chọn: phạm vi hẹp (chỉ `skin_fraction`; không `dominant_hue`, không cân bằng trắng theo da, không lớp mask trong engine); đường "spike trước rồi dùng MediaPipe" sau khi luật màu bị số đo loại; crate `edp-mask` riêng dùng `tract-onnx`; duyệt thiết kế (6 phần) và dặn "khi nào cần thêm hình ảnh thì báo". **Điều chỉnh 2026-11-14:** chủ dự án chủ động bổ sung 37 ảnh RAW vào `spikes/samples` (mục 2 và 3.9) |
| Thuộc | GĐ2 (tự động chỉnh); tiếp nối GĐ2b (áp Theme) và GĐ2c (cân bằng trắng tự động) |
| Dựa trên | FR-010 (phần còn lại: bảo vệ da), FR-018 và UC-006 (chỉ làm nền, không cài ở đây), NFR-011, NFR-016 (`docs/srs/srs.md`); `docs/specs/themes.md` (luật `protect-skin`), `docs/specs/recipe-theme.md`; `docs/ml/mask-ai.md`; `docs/spikes/S-4-mediapipe-eval.md`, `docs/spikes/S-6-results.md`; ADR-003, ADR-005 |
| Giai đoạn kế | Plan triển khai (skill `superpowers:writing-plans`), chạy bằng subagent Haiku 5.5 theo CLAUDE.md quy tắc 5 |

## 1. Mục tiêu và phạm vi

Bốn chủ đề (`neutral-muse`, `elegant`, `dreamy-muse`, `warm-film`) có luật `protect-skin`: khi `skin_fraction > 0,05` thì kẹp `color.hsl.orange.sat` để da không bị đẩy cam quá tay. Từ GĐ2b luật này bị bỏ qua và ghi lại vì chưa có `skin_fraction`. GĐ2d tính `skin_fraction` (tỷ lệ diện tích ảnh là da) bằng model phân đoạn người của MediaPipe chạy trong Rust, để các luật chạy lại.

**Trong phạm vi:**
- crate `edp-mask` (chỉ native): nạp model ONNX có kiểm băm, `estimate` ra `skin_fraction` và bản đồ lớp 256×256;
- `Analysis.skin_fraction: Option<f64>`; luật dùng `skin_fraction` chỉ bị bỏ qua khi số này vắng (theo từng ảnh);
- `auto_edit_with_skin` trong `edp-theme` nhận hàm tính `skin_fraction`; `auto_edit` giữ nguyên;
- tệp model `.onnx` ở `models/` kèm `MODEL.md` và công cụ chuyển đổi để tái tạo;
- công cụ duyệt (số, bảng ghép tô vùng da), kiểm độc lập bằng numpy và nhãn;
- ADR mới và cập nhật `architecture.md`, `mask-ai.md`.

**Ngoài phạm vi:**
- `dominant_hue` (không chủ đề nào dùng; vẫn "chưa có", luật dùng nó vẫn bị bỏ qua);
- cân bằng trắng theo da hay theo vùng; lớp mask trong Recipe và engine (FR-018, UC-006); mask chủ thể, nền, tóc (GĐ3);
- hiệu chỉnh ngưỡng `0,05` của luật (giữ nguyên, chưa có số đo trên ảnh thật);
- chạy trên GPU hoặc trong trình duyệt; model khác MediaPipe; đo công bằng theo tông da (bộ dữ liệu không có nhãn tông da);
- đánh giá **độ chính xác trên RAW thật**: chưa có ảnh RAW có nhãn da (ASM-011).

Hệ quả: FR-010 đạt thêm phần bảo vệ da ở mức "tỷ lệ da toàn ảnh". SRS vẫn đúng, không cần Change Request.

## 2. Dữ kiện đã có (controller, 2026-11-14)

- **Luật màu bị loại bằng số đo** (thăm dò của controller, 100 ảnh FaceSynthetics có nhãn, lấy mẫu mỗi 4 pixel): cửa sổ hue, chroma, L trong Oklab tốt nhất cho IoU 0,46, tương quan giữa tỷ lệ da dự đoán và tỷ lệ da nhãn **0,05 đến 0,15**, sai số tuyệt đối 0,09 đến 0,12 (tỷ lệ da nhãn trung bình 0,1175). Đây là thăm dò, không phải mã của dự án.
- **S-6 PASS (đường ONNX):** `docs/spikes/S-6-results.md`. `.tflite` → ONNX bằng `tf2onnx` 1.17.0 (cần TensorFlow 2.22.0rc0, bản ứng viên), chạy bằng `tract-onnx` 0.23.10 trong Rust: chênh tối đa 8,46e-05 so với LiteRT trên 100 ảnh, argmax giống tối thiểu 99,998%, skin mIoU 0,81707, độ trễ CPU trung vị khoảng 265 ms, nạp khoảng 213 ms; tương quan tỷ lệ da dự đoán so nhãn **0,702**, sai số tuyệt đối trung bình 0,019. Controller đã chạy lại và khớp. `tract-tflite` 0.23.10 BLOCKED (thiếu `TRANSPOSE_CONV`).
- **Model:** `selfie_multiclass_256x256.tflite`, SHA-256 `c6748b1253a99067ef71f7e26ca71096cd449baefa8f101900ea23016507e0e0`; ONNX tạo ra 16 454 520 byte, đầu vào `[1,256,256,3]` f32 NHWC, đầu ra `[1,256,256,6]` f32 NHWC (6 lớp; da = lớp 2 `body-skin` và 3 `face-skin`; ánh xạ S-4). **Chuẩn hóa đầu vào đúng là `x/127,5 − 1`** (đo ở S-6: skin mIoU 0,8171, so với 0,8002 khi dùng `x/255`). Model card ghi Apache 2.0, không nêu dữ liệu huấn luyện (`docs/spikes/S-4-candidates-addendum.md`).
- `edp-theme` (GĐ2b, GĐ2c): `apply_theme(&Theme, &Analysis)`; `Metric::SkinFraction` và `Metric::DominantHue` có `available() == false` cố định, `metric_value` trả `None`; quy tắc chứa chúng thành `RuleStatus::Skipped`. `Analysis` là kiểu `Copy`. 4 chủ đề có luật `protect-skin` (kẹp `color.hsl.orange.sat` vào `[−15, 5]`, `[−10, 6]`, `[−12, 6]`, `[−10, 5]` tùy chủ đề); `studio-pro` không có.
- Ảnh trong pipeline là **tuyến tính Rec.2020** (`ImageBuf`, f32); `normalize` cho EV (`analysis.exposure_ev`), như GĐ2c đo cân bằng trắng ở EV này.
- **Ảnh bổ sung (chủ dự án thêm 2026-11-14):** 37 RAW mới trong `spikes/samples`, chưa có trong `manifest.csv`: 13 tệp ở thư mục gốc (10 ARW, 3 CR2) và 24 tệp ARW trong thư mục `drive-download-20261114T020914Z-1-001` (khoảng 2,0 GB; mỗi tệp khoảng 85 MB nên độ phân giải cao, ước lượng 60 MP nhưng chưa đo). Controller chưa mở ảnh, chưa đọc model máy ảnh, chưa biết ảnh nào có người. Tên tệp ghi tên người chụp hoặc mã đợt chụp, và nhiều tệp ghi "stock suu tam" (sưu tầm): **nguồn gốc và sự đồng ý chưa rõ**; tài liệu của dự án chỉ gọi chúng bằng mã `x01` đến `x37` (bảng ánh xạ chỉ nằm ở `target\review`, không vào `docs`).
- Dữ liệu đo: 100 ảnh mặt tổng hợp ở `spikes/samples/masks_eval/facesynthetics_100_raw` (giấy phép R-UDA, nghiên cứu phi thương mại); 6 ảnh của chủ dự án ở `target\review\e1` (`nef`, `arw`, `cr2`, `cr3`, `r6` RAW; `white` là JPG nền trắng đã tone). Controller không biết ảnh nào có người; số `skin_fraction` sẽ cho biết.

## 3. Thiết kế

### 3.1 Crate `edp-mask` (chỉ native, không vào `edp-wasm`)

Phụ thuộc: `edp-core`, `tract-onnx = "=0.23.10"`, một thư viện SHA-256 (`sha2`, phiên bản ghim theo `Cargo.lock` khi lập plan). Không phụ thuộc `edp-engine` (chỉ dev-dependency cho test khớp hằng số).

```rust
pub const MODEL_SHA256: &str = "794ff87ff8288bdccf1e3469edb6575328b7c6a3d91b85d065ec9c960aed0470"; // .onnx 16454520 byte, tệp đã kiểm chứng ở S-6
pub struct SkinModel { /* mô hình tract đã tối ưu */ }
pub struct SkinEstimate { pub skin_fraction: f64, pub class_map: Vec<u8> /* 256*256, lớp argmax 0..5 */ }
pub enum MaskError { Io(String), HashMismatch { expected: String, actual: String }, Model(String), InvalidImage(String) }
impl SkinModel {
    pub fn load(path: &Path) -> Result<SkinModel, MaskError>;          // đọc tệp, kiểm SHA-256 == MODEL_SHA256, nạp, tối ưu
    pub fn estimate(&self, img: &ImageBuf, ev: f64) -> Result<SkinEstimate, MaskError>;
}
```

`load` tốn khoảng 0,2 giây: nạp **một lần mỗi tiến trình** rồi dùng lại cho nhiều ảnh. Băm không khớp thì từ chối (`mask-ai.md` mục 6); đổi model là đổi băm và phiên bản.

### 3.2 Chuẩn bị ảnh cho model (đề xuất của trợ lý; số đo ở 3.8 và 3.6)

Với mỗi pixel nguồn `(r, g, b)` (tuyến tính Rec.2020): (1) nhân `2^ev`; (2) kẹp từng kênh vào `[0, 1]`; (3) co về 256×256 bằng **trung bình theo diện tích trong không gian tuyến tính** (ô đích `(i, j)` phủ vùng nguồn `[i·W/256, (i+1)·W/256) × [j·H/256, (j+1)·H/256)`, trọng số bằng phần diện tích phủ; ảnh không vuông bị **kéo giãn**, không cắt, nên tỷ lệ diện tích bảo toàn); (4) nhân ma trận Rec.2020 → sRGB tuyến tính (D65, không đổi điểm trắng; từ primaries như `edp-engine/src/reference/color.rs::rec2020_to_srgb`), kẹp `[0, 1]`; (5) mã hóa sRGB (hàm truyền sRGB); (6) `x_model = 2·v − 1` (tương đương `x/127,5 − 1` với `x = 255·v`). Tính bằng f64 hoặc f32 cố định thứ tự cộng để **tất định**.

`skin_fraction = (số ô 256×256 có lớp argmax ∈ {2, 3}) / 65536`. Không có ngưỡng "có người" riêng: ảnh không có người cho `skin_fraction` gần 0 và luật `protect-skin` tự không khớp (`< 0,05`).

### 3.3 Nối vào chủ đề (`edp-analyze`, `edp-theme`)

- `edp-analyze::Analysis` thêm trường `pub skin_fraction: Option<f64>` (vẫn `Copy`); `analyze` luôn đặt `None`; chỉ `edp-theme` hoặc nơi gọi điền.
- `edp-theme`: `Metric::available()` bị bỏ. Hàm nội bộ `unavailable(cond, analysis)` coi `SkinFraction` là vắng khi `analysis.skin_fraction.is_none()` và `DominantHue` luôn vắng; `metric_value` trả `analysis.skin_fraction` cho `SkinFraction`. Quy tắc vắng số liệu vẫn `Skipped("số liệu skin_fraction chưa có")`.
- `pub fn auto_edit_with_skin<F>(img: &ImageBuf, theme: &Theme, skin: F) -> Result<ThemeResult, ThemeError> where F: FnOnce(&ImageBuf, f64) -> Result<f64, String>`: gọi `analyze`, rồi `skin(img, analysis.exposure_ev)`; `Ok(f)` thì `analysis.skin_fraction = Some(f)`; `Err(m)` thì để `None` và thêm ghi chú `"skin_fraction không tính được: {m}"`; rồi `apply_theme`. Gọi hàm này với hàm đóng `|img, ev| model.estimate(img, ev).map(|e| e.skin_fraction).map_err(|e| e.to_string())`. `edp-theme` không biết tới `tract`.
- `auto_edit(img, theme)` giữ nguyên hành vi: `skin_fraction = None`, luật bị bỏ qua và ghi lại như GĐ2b, GĐ2c.
- Dùng EV **chuẩn hóa** (`analysis.exposure_ev`, chưa cộng `exposure_offset` của chủ đề), như GĐ2c; `ThemeResult.analysis` ghi `skin_fraction`.

### 3.4 Tệp model và cách tái tạo

- `models/selfie_multiclass_256x256.onnx` (không nhúng vào binary; đọc theo đường dẫn, kiểm băm) và `models/MODEL.md`: nguồn (URL chính thức của `.tflite`), SHA-256 của `.tflite` và `.onnx`, giấy phép theo model card (Apache 2.0) kèm điều chưa biết (dữ liệu huấn luyện), giấy phép của công cụ chuyển (`tf2onnx` Apache-2.0, TensorFlow Apache-2.0 theo metadata), lệnh chuyển đổi, ngày kiểm (NFR-016).
- `tools/mask/convert_tflite_to_onnx.py`: tái tạo `.onnx` từ `.tflite` (venv riêng có `tf2onnx` 1.17.0 và TensorFlow 2.22.0rc0; **không** vào `spikes\.venv`); in băm kết quả. Chuyển đổi không nhất thiết cho băm giống từng byte ở máy khác: băm đã ghim là của tệp đã kiểm chứng; công cụ chỉ để minh bạch nguồn gốc và kiểm lại số học (chênh tối đa so với LiteRT).
- Ghi **ADR-012**: chạy model bằng `tract-onnx` thay `ort` (lý do: `ort` có bản dựng sẵn nhắm MSVC trong khi dự án dùng `x86_64-pc-windows-gnu`, chưa kiểm; `tract-onnx` thuần Rust, đã chạy ở S-6; `tract-tflite` không đủ toán tử); cập nhật `architecture.md` (hàng `edp-mask`) và `mask-ai.md` (mục 3 bước 2 và mục 4 phần "Kết quả S-4").

### 3.5 Công cụ duyệt và kiểm độc lập

- `edp-engine/examples/skin_review.rs` (dev-dependency `edp-mask`): với 6 ảnh `.f32` của e1: `analyze`, `estimate`, in `skin_fraction`; `auto_edit` chủ đề `neutral-muse` **không có** và **có** `skin_fraction`; render (đích sRGB, như `wb_review`); bảng ghép 3 ô cho từng ảnh: (1) chủ đề không `skin_fraction`, (2) chủ đề có `skin_fraction`, (3) ảnh với vùng da tô màu (từ `class_map`, trong suốt 40%); `report.json` (số, trạng thái luật `protect-skin`, ghi chú). Ảnh có thể chứa người: chỉ chủ dự án xem.
- `tools/mask/skin_reference.py`: numpy độc lập: đổi 100 PNG (sRGB 8-bit) sang `.f32` tuyến tính Rec.2020 (cùng định dạng `target\review\e1`), tự cài bước 3.2 (trung bình theo diện tích, ma trận, mã hóa, chuẩn hóa) rồi chạy **onnxruntime** (CPU) lấy `skin_fraction` tham chiếu; ghi `reference.json` gồm tham chiếu và tỷ lệ da theo nhãn (`GT_SKIN = (1, 2, 7, 8, 12)`, như S-4). Cùng thuật toán để so từng số với Rust; không phụ thuộc mã Rust.
- `tools/themes/check_recipes.py` mở rộng: khi `analysis.skin_fraction` có mặt, kiểm trạng thái luật `protect-skin` khớp ngưỡng (`> 0,05` thì Applied hoặc đã trong biên, ngược lại NotMatched) và `color.hsl.orange.sat` của Recipe nằm trong biên của luật khi luật Applied.

### 3.6 Hiệu chỉnh bằng số đo (làm khi thực thi, như GĐ2b và GĐ2c)

Bước chuẩn bị ảnh ở 3.2 khác S-6 (S-6 co bằng PIL bilinear trên sRGB 8-bit; ở đây trung bình theo diện tích trong không gian tuyến tính). Nếu tiêu chí 3 (tương quan) không đạt, thử trung bình theo diện tích **trong không gian đã mã hóa sRGB** rồi đo lại; mọi thay đổi ghi vào spec này (mục "Điều chỉnh") và vào kết quả, không nới ngưỡng. Ngưỡng `skin_fraction > 0,05` của luật giữ nguyên.

### 3.7 Tính tất định và an toàn

- Cùng ảnh, cùng EV, cùng model cho cùng `skin_fraction` (tract CPU, một luồng; nếu số đo thấy dao động giữa các lần chạy thì ghi nhận và nới dung sai test có lý do).
- Ảnh không rời máy (NFR-011): chỉ đọc tệp model cục bộ, không mạng.
- Model hỏng, thiếu hoặc băm sai: `MaskError`; nơi gọi chọn bỏ qua (luật bị bỏ qua, có ghi chú), không panic.

### 3.8 Kiểm chứng

1. **Test `edp-mask`:** băm sai thì `HashMismatch`; ảnh có kích thước 0 bị từ chối; ảnh xám phẳng cho `skin_fraction` trong `[0, 1]` và tất định (hai lần chạy giống từng bit); ảnh không vuông và ảnh vuông cùng nội dung co (kéo giãn) cho kết quả hữu hạn; hằng số ma trận sRGB khớp `edp-engine` (dev-dependency).
2. **numpy độc lập (100 ảnh):** `skin_fraction` của Rust so với `reference.json`: chênh tuyệt đối tối đa ≤ 1e-3 (đề xuất: chênh số học nhỏ giữa tract và onnxruntime, cùng thuật toán).
3. **Trên nhãn (100 ảnh):** tương quan giữa `skin_fraction` của Rust và tỷ lệ da theo nhãn ≥ 0,65 (đề xuất; S-6 đo 0,702 với bước chuẩn bị khác); ghi thêm sai số tuyệt đối trung bình, độ lệch (bias) và số ảnh có quyết định `> 0,05` trùng với nhãn.
4. **Test `edp-theme`:** `Some(f)` với `f > 0,05` làm luật `protect-skin` thành Applied hoặc trạng thái đúng và kẹp `orange.sat`; `Some(f)` với `f ≤ 0,05` là NotMatched; `None` giữ `Skipped` (hành vi cũ); `Err` từ hàm đóng cho ghi chú và `Skipped`; `auto_edit` không đổi kết quả so với GĐ2c (bit-bằng); `dominant_hue` vẫn bị bỏ qua.
5. **Chuỗi trên ảnh thật:** `skin_review` chạy 6 ảnh: bảng số `skin_fraction` từng ảnh; `white` (không có người) cho `skin_fraction` gần 0 (đề xuất: `< 0,02`, ghi số thật); `theme_review` 30 Recipe (5 chủ đề × 6 ảnh) hợp lệ theo `recipe.schema.json`, `check_recipes.py` 0 kiểm tra hỏng.
6. **wasm:** `edp_wasm.wasm` giữ nguyên 1788272 byte (`edp-mask` không vào `edp-wasm`); `edp-analyze` và `edp-theme` vẫn build `wasm32-unknown-unknown`.

### 3.9 Bộ ảnh mở rộng (Điều chỉnh 2026-11-14)

Mục đích: xem `skin_fraction` phân bố thế nào trên nhiều ảnh thật (có người và không có người, nhiều máy, nhiều cảnh) và kiểm tra chuỗi chạy ổn trên ảnh lớn. **Không có nhãn da** nên không đo độ chính xác và không có PASS/FAIL về chất lượng.

- Công cụ `tools/mask/skin_extended.py` (Python, mã chạy-một-lần) duyệt 37 RAW **lần lượt từng ảnh**: giải mã bằng `edp-raw-cli decode` (mặc định `Rebuild(7)`) ra `.f32` tạm ở `target\review\e3`, chạy `skin_review` cho đúng ảnh đó, rồi **xóa `.f32`** (một ảnh 60 MP ở f32 chiếm khoảng 0,7 GB; giữ cả 37 ảnh sẽ vượt 25 GB ổ trống). Mỗi ảnh ghi vào `target\review\g2d\ext\x01` đến `x37`: `contact_*.png`, hai Recipe và `report.json`; tổng hợp `summary.csv`: mã `xNN`, định dạng, kích thước nguồn, `skin_fraction`, trạng thái `protect-skin`, EV, thời gian giải mã và suy luận.
- Bảng ánh xạ `xNN` → tên tệp ghi ở `target\review\g2d\ext\mapping.csv` (cục bộ, không vào `docs`). Tài liệu chỉ ghi mã.
- Thống kê vào kết quả: số ảnh có `skin_fraction > 0,05`, phân bố (nhỏ nhất, trung vị, lớn nhất, ba nhóm: `< 0,02`, từ `0,02` đến `0,05`, `> 0,05`), thời gian trung vị giải mã và suy luận, ảnh nào lỗi giải mã hoặc suy luận (nếu có), kèm kết luận về việc ngưỡng `0,05` có hợp lý hay không **chỉ ở mức mô tả** (không điều chỉnh ngưỡng).
- Bảng ghép (3 ô: không có, có `skin_fraction`, vùng da tô hồng) sinh cho cả 37 ảnh; controller chọn một **danh sách ngắn theo số** (khoảng 8 ảnh: vài ảnh `skin_fraction` lớn nhất, vài ảnh sát ngưỡng 0,03 đến 0,08, vài ảnh gần 0) để chủ dự án xem trước; chủ dự án có thể xem thêm tùy ý. Controller không mở ảnh.

## 4. Phạm vi triển khai (task dự kiến, chốt ở plan)

1. `edp-analyze`: `Analysis.skin_fraction`; `edp-theme`: `unavailable` theo từng ảnh, `auto_edit_with_skin`, test.
2. Tệp model, `MODEL.md`, `tools/mask/convert_tflite_to_onnx.py`; crate `edp-mask` (nạp, kiểm băm, tiền xử lý, suy luận) và test.
3. `tools/mask/skin_reference.py`, test so numpy và nhãn trên 100 ảnh.
4. `skin_review`, `theme_review` và `check_recipes.py` mở rộng; chạy 6 ảnh.
5. `tools/mask/skin_extended.py`: chạy bộ ảnh mở rộng 37 RAW từng ảnh một (mục 3.9). *(Điều chỉnh 2026-11-14.)*
6. Toàn workspace, wasm, kết quả `docs/gd2/GD2d-results.md`; hướng dẫn duyệt; cập nhật tài liệu (ADR-012, `architecture.md`, `mask-ai.md`, `themes.md`, `recipe-theme.md`, CLAUDE.md).

## 5. Câu hỏi mở và quyết định

| # | Điều | Trạng thái |
|---|---|---|
| D1 | Tính `skin_fraction` bằng luật màu hay model | **Đã quyết (chủ dự án):** model, sau khi số đo loại luật màu (mục 2) |
| D2 | Crate riêng native-only `edp-mask` với `tract-onnx`, không nhúng model, ghim băm | **Đã quyết (chủ dự án)** |
| D3 | Phạm vi hẹp (chỉ `skin_fraction`) | **Đã quyết (chủ dự án)** |
| D4 | Cách chuẩn bị ảnh (3.2) | Đề xuất của trợ lý, đã trình bày cho chủ dự án; hiệu chỉnh theo số đo (3.6) |
| D5 | Cần thêm ảnh RAW có người và không có người để kiểm thật | **Đã có (chủ dự án bổ sung 37 RAW 2026-11-14, mục 3.9)**; số đo 6 ảnh cũ: 3 có da (`skin_fraction` 0,07 đến 0,17), 3 ít hoặc không |
| D7 | Nguồn gốc và sự đồng ý của 37 ảnh bổ sung (nhiều tệp ghi "stock suu tam"; có thể có người) | **Đã quyết (chủ dự án, 2026-11-14): dùng cả 37 ảnh làm ảnh duyệt nội bộ**, với điều kiện controller đã nêu và chủ dự án chấp nhận: chỉ xử lý cục bộ, không gửi ra ngoài, không đưa tên tệp hay ảnh vào `docs` (chỉ mã `x01` đến `x37`), controller chỉ đọc số, chỉ chủ dự án xem bảng ghép (CLAUDE.md quy tắc 9, `mask-ai.md` mục 5). Chủ dự án không nêu thêm thông tin về nguồn gốc; tài liệu không khẳng định nguồn gốc hay giấy phép của các ảnh này |
| D6 | Chốt phiên bản TensorFlow và `tf2onnx` ổn định cho công cụ chuyển đổi | Để sau; spec ghi giới hạn (bản ứng viên) |

## 6. Rủi ro và giới hạn (khai báo trước)

1. **Dữ liệu đo là ảnh tổng hợp:** FaceSynthetics là mặt render; cả 100 ảnh đều là chân dung (100/100 có tỷ lệ da nhãn trên 0,05), nên số đo trên nhãn không kiểm được ca "ảnh không có người"; ca đó chỉ kiểm trên `white`.
2. **Chưa có RAW thật có nhãn da** (ASM-011): độ chính xác trên ảnh RAW của chủ dự án chỉ được đánh giá bằng số `skin_fraction` và mắt chủ dự án.
3. **Model chưa đo công bằng theo tông da:** bộ dữ liệu không có nhãn tông da; chỉ có nhóm theo độ sáng làm đại diện (S-4). Model card không nêu dữ liệu huấn luyện.
4. **Chuỗi chuyển đổi dùng TensorFlow 2.22.0rc0 (bản ứng viên)**, chỉ thử một lần; ảnh hưởng chỉ tới công cụ tái tạo, không tới sản phẩm lúc chạy.
5. **Ngưỡng `0,05` của luật chưa hiệu chỉnh trên ảnh thật;** ảnh có ít da (người nhỏ trong cảnh rộng) có thể không đủ ngưỡng, ảnh có vật cam lớn có thể bị model nhận nhầm là da (S-4 ghi các ca nhầm).
6. **Hiệu ứng có thể rất nhỏ:** luật chỉ kẹp bão hòa cam xuống biên khi chủ đề đẩy cao hơn biên; trên 6 ảnh có thể không thấy khác biệt bằng mắt. Khi đó tiêu chí duyệt là "không làm xấu" chứ không phải "đẹp hơn".
7. **Chỉ CPU, chỉ native:** khoảng 0,2 giây nạp (một lần) và 0,27 giây suy luận cho mỗi ảnh; chưa đo trên ảnh lớn thật hay hàng loạt.
8. **Tiền xử lý khác S-6** (3.2 so với PIL bilinear): số S-6 là về model, không phải về bước chuẩn bị này; tiêu chí 3 đo lại.
9. Tất cả ngưỡng tiêu chí là **đề xuất của trợ lý**, chưa được chủ dự án duyệt.

10. **Bộ ảnh mở rộng không có nhãn** (mục 3.9): chỉ cho biết phân bố và ổn định của chuỗi chạy, không đo độ chính xác; chưa biết ảnh nào có người, nên không kết luận về từng nhóm; ảnh 60 MP làm thời gian giải mã (`Rebuild(7)`) và chuẩn bị ảnh dài hơn 6 ảnh cũ (chưa đo).
11. **Phát hiện khi thực thi (2026-11-14): ảnh bổ sung đặt ở gốc `spikes/samples` làm hỏng test GĐ1c của `edp-raw`.** `crates/edp-raw/tests/common/mod.rs` đòi đúng một tệp mỗi đuôi (`nef`, `arw`, `cr2`, `cr3`) trong gốc thư mục mẫu, nên 13 tệp mới (10 ARW, 3 CR2) làm `four_samples_decode_and_match_the_rawpy_reference_bit_for_bit` hỏng. Sửa tối thiểu, controller làm trực tiếp: khi thư mục mẫu có `manifest.csv`, test chỉ coi tệp được liệt kê trong đó là mẫu; ảnh bổ sung không ghi vào `manifest.csv` bị bỏ qua. Ý nghĩa của test không đổi (vẫn bốn mẫu đã đo ở S-1, giống rawpy từng bit); hệ quả: **không ghi ảnh bổ sung vào `manifest.csv` khi còn dùng cơ chế này**, vì `tools/mask/skin_extended.py` cũng coi "không có trong `manifest.csv`" là ảnh bổ sung.

## 7. Tiêu chí ra

| # | Tiêu chí | Cách chứng minh |
|---|---|---|
| 1 | Test đạt, wasm không đổi | `cargo test --workspace` (bốn biến môi trường: ba cũ và biến cho tham chiếu da); `edp-analyze`, `edp-theme` build wasm32; `edp_wasm.wasm` 1788272 byte |
| 2 | Rust khớp numpy độc lập trên 100 ảnh | 3.8 điểm 2 (≤ 1e-3) |
| 3 | `skin_fraction` tương quan với nhãn | 3.8 điểm 3 (tương quan ≥ 0,65) |
| 4 | Luật `protect-skin` chạy đúng và `auto_edit` không đổi | 3.8 điểm 4 |
| 5 | 30 Recipe hợp lệ, `white` gần 0, 6 ảnh có số; **bộ ảnh mở rộng (3.9): 37 ảnh chạy hết không lỗi, có `summary.csv` và thống kê phân bố** | 3.8 điểm 5; `target\review\g2d\ext\summary.csv` |
| 6 | Tài liệu cập nhật (ADR-012, `architecture.md`, `mask-ai.md`, `themes.md`, `recipe-theme.md`, `MODEL.md`) | kiểm tệp |
| 7 | Chủ dự án duyệt bằng mắt bảng ghép của 6 ảnh cũ và danh sách ngắn của bộ mở rộng (vùng da tô và so sánh có/không `protect-skin`) | `PASS` nếu duyệt, có điều kiện khai báo nếu chỉ nhận xét chung hoặc ít ảnh có người |

Kết quả chỉ là `PASS`, `FAIL`, `BLOCKED` hoặc `PENDING_OWNER`.

## 8. Việc để sau

- Lớp mask trong Recipe và engine, mask da dùng để chỉnh riêng vùng da (FR-018, UC-006), mask chủ thể và nền (GĐ3); khi đó chốt ADR cho model mask theo `mask-ai.md` mục 4.
- Cân bằng trắng theo da; `dominant_hue`.
- Hiệu chỉnh ngưỡng `skin_fraction` theo bộ ảnh thật (cỡ chuẩn khoảng 20 ảnh, có người và không có người) và đo theo nhóm tông da.
- Chạy trên GPU hoặc trong trình duyệt; chốt phiên bản TensorFlow và `tf2onnx` ổn định.
- Tư vấn pháp lý cho RISK-006 và RISK-010 (giấy phép model và dữ liệu huấn luyện); NFR-016 ghi hạn chế trong `MODEL.md`.
