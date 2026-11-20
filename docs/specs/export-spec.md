# Đặc tả xuất file — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp.

**Cảnh báo về độ tin cậy:** các tên tag XMP/DNG và hành vi của Photoshop/Affinity ở tài liệu này là hiểu biết chung, **chưa được kiểm chứng trên phần mềm thật**. Chúng phải được xác minh ở GĐ0 (spike S-3) và GĐ4 bằng cách xuất thử và so sánh với file do Lightroom/ACR tạo ra. Ô nào chưa kiểm chứng được đánh dấu rõ.

## 1. Hai chế độ và các định dạng

| Chế độ | Định dạng | Độ chính xác | Ghi chú |
|---|---|---|---|
| **Chính xác (đã bake)** | JPEG, PNG, WebP | Khớp pixel với preview | Đầu ra cuối, 8-bit (PNG có thể 16-bit) |
| | TIFF 16-bit | Khớp pixel | Nhúng ICC |
| | Linear DNG đã bake | Khớp pixel với dữ liệu ghi trong file | Hành vi khi mở trong ACR/Affinity cần kiểm chứng (S-3) |
| **Chỉnh sửa tiếp (xấp xỉ)** | DNG gốc lossless + XMP + .cube | Xấp xỉ | Chỉ phần ACR hiểu được |

UI phải gắn nhãn: "Chính xác (đã bake)" và "Chỉnh sửa tiếp (xấp xỉ)".

### 1.1 Ưu tiên Affinity (DEC-008)

Chủ dự án muốn tối ưu nhất cho Affinity, phiên bản đích 3.3 (DEC-030). Chủ dự án chưa dùng Photoshop nên Photoshop/ACR là ưu tiên thấp. Hệ quả cho thiết kế (chưa kiểm chứng trên Affinity thật):

| Điểm | Đề xuất |
|---|---|
| XMP | Affinity nhiều khả năng không đọc các thông số chỉnh trong XMP kiểu Adobe, nên chế độ "xấp xỉ" ít giá trị với Affinity. Không dùng làm đường chính cho Affinity |
| TIFF 16-bit | Đường chính mặc định cho Affinity: khớp pixel, nhúng ICC. Cần xác nhận không gian màu nào Affinity xử lý tốt nhất (ví dụ sRGB, Display P3 hay ROMM/ProPhoto) |
| Linear DNG đã bake | Hấp dẫn nếu Affinity mở đúng và không tự áp tone curve riêng; phải thử ở spike S-3 với phiên bản Affinity thật (Q-008) |
| .cube | Dùng qua lớp LUT trong Affinity; cần kiểm chứng định dạng và kích thước LUT mà Affinity chấp nhận |
| JPEG/PNG/WebP | Dùng cho đầu ra cuối |

Trong UI, khi người dùng chọn "Affinity" làm ứng dụng đích (nếu có tùy chọn này), hệ thống đề xuất sẵn TIFF 16-bit và ẩn tùy chọn XMP.

## 2. Tham số chung

| Tham số | Giá trị |
|---|---|
| Kích thước | Gốc, hoặc cạnh dài tối đa người dùng nhập; resize bằng thuật toán chất lượng cao (Lanczos), thực hiện trong linear |
| Không gian màu đích | sRGB, Display P3, AdobeRGB (8-bit); thêm ProPhoto, Rec.2020 cho 16-bit |
| ICC | Luôn nhúng profile tương ứng |
| Metadata | Giữ EXIF/IPTC của file gốc (hướng ảnh đã áp, nên đặt Orientation=1); tùy chọn xóa GPS |
| Tên file | `<tên gốc>_edp.<đuôi>`; nếu trùng thì thêm số thứ tự |
| Nguồn tham số | Recipe tại thời điểm tạo job (đóng băng version) |

## 3. JPEG / PNG / WebP

| Định dạng | Tham số | Mặc định (Đề xuất) |
|---|---|---|
| JPEG | `quality` 1–100, chroma subsampling 4:4:4 hoặc 4:2:0, progressive | 92, 4:4:4, progressive |
| PNG | 8-bit hoặc 16-bit, mức nén | 8-bit, nén trung bình |
| WebP | `quality` 1–100, lossless tùy chọn | 90, lossy |

Mọi định dạng 8-bit dùng dither nhẹ trước lượng tử hóa. WebP/JPEG giới hạn kích thước: WebP tối đa 16383 px mỗi cạnh theo đặc tả định dạng; ảnh lớn hơn phải resize hoặc báo lỗi rõ ràng.

## 4. TIFF 16-bit

- 16-bit nguyên, 3 kênh (RGB), tùy chọn nén lossless; BigTIFF khi vượt 4GB.
- Không gian màu: ProPhoto hoặc Rec.2020 (mặc định ProPhoto để khớp thói quen Photoshop), hoặc AdobeRGB/sRGB theo lựa chọn; nhúng ICC.
- Không dùng alpha.

## 5. Linear DNG đã bake

Ý đồ: dữ liệu đã áp toàn bộ Recipe (kể cả lớp cục bộ), lưu dạng DNG 3 kênh đã demosaic để Photoshop/Affinity mở như file RAW.

| Thuộc tính DNG (tên theo đặc tả DNG) | Giá trị dự kiến |
|---|---|
| `PhotometricInterpretation` | LinearRaw |
| `SamplesPerPixel` | 3 |
| `BitsPerSample` | 16 (hoặc 32 float cho dải động mở rộng) |
| `DNGVersion` | Chọn phiên bản tối thiểu cần cho các tag dùng |
| `ColorMatrix1`, `CalibrationIlluminant1` | Mô tả working space đã bake sang XYZ |
| `AsShotNeutral` | (1, 1, 1) vì WB đã bake |
| `BaselineExposure` | 0 |
| `DefaultCropSize/Origin` | Khung crop của ảnh |

**Vấn đề đã biết cần kiểm chứng (S-3):**
1. ACR có thể áp tone curve/profile mặc định lên DNG, làm ảnh không khớp pixel với bản bake. Phương án giảm thiểu: nhúng camera profile tuyến tính (không tone curve), hoặc cờ chỉ định thể hiện. Phải thử với bản Photoshop/ACR thực tế.
2. Hành vi của Affinity với Linear DNG và DNG float ở các phiên bản khác nhau.
3. Giới hạn kích thước file: 100MP × 3 × 2 byte ≈ 600MB; kiểm tra thời gian mở.

Nếu spike S-3 cho thấy Linear DNG không đạt, **TIFF 16-bit là chế độ chính xác duy nhất** cho dữ liệu "RAW-like", và UI bỏ lựa chọn Linear DNG.

**Cập nhật 2026-11-15 (spike S-3b, `docs/spikes/S-3b-results.md`): không làm Linear DNG ở Affinity 3.3.3.** Năm biến thể DNG (sRGB hay ProPhoto tuyến tính, 16-bit hay số thực 32-bit, có hay không `ForwardMatrix1`) đều lệch ΔE2000 tối đa 16,9 khi mở mặc định vì Tone Curve của Affinity; tắt Tone Curve thủ công còn tối đa 7,14 (ô xanh dương bão hòa) và 22/24 ô dưới 1 ở bản ProPhoto. Đã loại các giả thuyết `ColorMatrix1` và độ chính xác 16-bit. Theo AC-FR-028-02 tùy chọn Linear DNG không xuất hiện; GĐ1d5d đã trả `EXPORT_FORMAT_UNSUPPORTED` cho `linear_dng`. Đường chính xác cho Affinity là TIFF 16-bit và PNG-16, đường chỉnh sửa tiếp là `.cube`.

## 6. DNG gốc lossless + XMP + .cube (chế độ xấp xỉ)

### 6.1 DNG gốc
- Chuyển RAW của hãng sang DNG lossless bằng `dnglab`/`rawler`, giữ dữ liệu cảm biến gốc; không áp bất kỳ phép chỉnh nào vào dữ liệu pixel.
- Với RAW không thể chuyển sang DNG (model chưa hỗ trợ), cho phép đi kèm file RAW gốc không đổi cùng XMP sidecar `<tên>.xmp`.

### 6.2 XMP
Tham số Recipe nào ACR hiểu thì ghi sang namespace `crs:`. Đây là **bảng ánh xạ dự kiến**; tên tag và thang số phải đối chiếu với file XMP do Lightroom/ACR thật xuất ra (chưa kiểm chứng):

| Recipe | Tag XMP dự kiến | Cách quy đổi |
|---|---|---|
| `base.exposure` | `crs:Exposure2012` | Cùng đơn vị stop; thang có thể khác |
| `base.wb` | `crs:Temperature`, `crs:Tint` | Kelvin ↔ thang ACR; cần bảng quy đổi theo camera |
| `tone.contrast` | `crs:Contrast2012` | Thang −100…+100, công thức khác nhau → xấp xỉ |
| `tone.highlights/shadows/whites/blacks` | `crs:Highlights2012`, `crs:Shadows2012`, `crs:Whites2012`, `crs:Blacks2012` | Xấp xỉ |
| `tone.curve` | `crs:ToneCurvePV2012` | Chuyển điểm; ACR dùng nội suy riêng |
| `color.vibrance`, `color.saturation` | `crs:Vibrance`, `crs:Saturation` | Xấp xỉ |
| `color.hsl` | `crs:HueAdjustment<Dải>`, `crs:SaturationAdjustment<Dải>`, `crs:LuminanceAdjustment<Dải>` | Dải màu có thể không trùng ranh giới |
| `color.grade` | Nhóm tag color grading của ACR (tên cần xác minh) | Xấp xỉ |
| `lut` | Không có tag tương đương đáng tin cậy | Xuất riêng `.cube` (mục 6.3) |
| `layers` (mask AI/brush) | Không ánh xạ | Mất khi xuất XMP; báo trong UI |

Quy tắc: những gì không ánh xạ được thì **không** ghi âm thầm. Báo cáo xuất file liệt kê "đã chuyển / xấp xỉ / bỏ qua" cho từng nhóm tham số.

### 6.3 .cube
Bake phần **toàn cục** của pipeline (từ sau WB và phơi sáng) thành LUT 3D:
- Kích thước 33³ (Đề xuất), đầu vào/đầu ra sRGB-encoded [0,1], theo quy ước mục 6 của `recipe-theme.md`.
- Chỉ đại diện cho phép chỉnh không phụ thuộc vị trí pixel; lớp cục bộ không có trong LUT.
- Sai số nội suy so với pipeline đầy đủ: mục tiêu ΔE2000 tối đa nhỏ hơn 1 (kiểm tra bằng test plan).
- Dùng trong Photoshop qua Color Lookup và trong Affinity qua LUT layer (cần kiểm chứng định dạng/ngưỡng kích thước mà từng ứng dụng chấp nhận).

Cập nhật 2026-11-15 theo GĐ1d2 (docs/gd1/GD1d2-results.md): `.cube` 33³ được bake bằng chính engine từ phần look (tông, màu, LUT, gamut mapping), đi kèm ảnh nền `.base.tif` (TIFF 16-bit sRGB, chỉ phơi sáng và cân bằng trắng). `.cube` không gồm chi tiết (clarity, sharpen, khử nhiễu) và lớp vùng. Tiêu chí đạt là ΔE2000 trung bình < 0,25 và p99 < 1 ở điểm không bị kẹp (kênh lớn nhất của ảnh nền < 0,999); ΔE2000 tối đa không đạt (đến 6,829) nên chỉ báo. Tên tệp `<tên>.<chủ đề>.cube` và `<tên>.<chủ đề>.base.tif`; `report.json` có mục `cube` (kích thước, tỷ lệ điểm bị kẹp `clipped_fraction`, nhóm tham số đã bake và bị bỏ qua). Affinity 3.3.3 nạp được `.cube` này vào lớp LUT và nội suy tam tuyến (kết quả khớp phép áp tam tuyến độc lập với ΔE2000 tối đa 0,0045).

## 7. Báo cáo xuất (export report)

Mỗi export trả kèm JSON ngắn:

```json
{
  "mode": "approximate",
  "files": ["IMG_0001_edp.dng", "IMG_0001_edp.xmp", "film-warm.cube"],
  "mapped": ["base.exposure", "tone.contrast"],
  "approximated": ["color.hsl", "color.grade"],
  "dropped": ["layers[0] (skin mask)"],
  "recipe_version": 3
}
```

UI hiển thị nội dung này trước khi người dùng tải về.

Cập nhật 2026-11-12 theo GĐ1d1 (docs/gd1/GD1d1-results.md): đã cài và kiểm chứng độc lập phần xuất chính xác cho đích sRGB (crate `edp-export`): TIFF 16-bit, PNG 8 và 16-bit, JPEG, WebP; ICC sRGB do `moxcms` tạo (ICC v4.3, ngày tạo đặt cố định); EXIF tối thiểu và quy tắc GPS (GPS chỉ ở TIFF, BR-003); thu nhỏ Lanczos3 trong không gian tuyến tính; TIFF nén LZW và Deflate; BigTIFF. Kiểm chứng bằng Pillow, tifffile, OpenCV và scikit-image cho thấy TIFF 16-bit và PNG-16 giống từng bit; PNG-8, JPEG, WebP chỉ lệch do lượng tử và nén. Phép thử Affinity 3.3.3 do chủ dự án chạy ngày 2026-11-12 (tiêu chí 6): TIFF không nén, LZW, Deflate, BigTIFF, PNG-16 giống nguồn từng pixel; PNG-8 lệch tối đa 2,125 do lượng tử 8-bit; JPEG 4:4:4 và WebP chỉ lệch do nén; JPEG 4:2:0 lệch bản giải mã Pillow (tối đa 26,7), chưa rõ nguyên nhân, mặc định 4:4:4 không bị. Chưa phân biệt được Affinity hiểu ICC v4 với bỏ qua ICC (nguồn sRGB). Chưa làm: các không gian màu khác sRGB (Display P3, AdobeRGB, ProPhoto, Rec.2020), `.cube`, Linear DNG, DNG gốc kèm XMP, ZIP cả lô, hạn 7 ngày, API, UI. Mục 1 của tài liệu này chưa đổi nhãn.

Cập nhật 2026-11-13 theo GĐ1d1b (docs/gd1/GD1d1b-results.md): đã cài các không gian màu đích Display P3, AdobeRGB, ProPhoto và Rec.2020 (crate `edp-export`, kiểu `OutputSpace` dùng chung). PNG-8, JPEG và WebP chỉ cho sRGB, Display P3 và AdobeRGB; đích không hỗ trợ bị từ chối với `EXPORT_INVALID_COLORSPACE`. TIFF 16-bit và PNG-16 cho mọi đích (sRGB, Display P3, AdobeRGB, ProPhoto, Rec.2020), mỗi đích nhúng đúng ICC của nó (sRGB 616 byte, Display P3 600, AdobeRGB 536, ProPhoto 532, Rec.2020 572). Trường EXIF `ColorSpace` là 1 với sRGB và 0xFFFF (Uncalibrated) với đích khác sRGB. Kiểm chứng độc lập bằng `tools/export/verify_colorspaces.py`: 0 kiểm tra hỏng; lệch ICC so với lcms2 tối đa 1 mức 8-bit.

Kết quả phép thử Affinity 3.3.3 (tiêu chí 7, chủ dự án chạy ngày 2026-11-13, bảng màu S-3): Affinity giữ nguyên giá trị pixel khi mở và xuất lại, gắn lại đúng tên profile và kích thước profile của từng đích. Đọc theo profile nhúng rồi đổi sang sRGB, so với bảng màu gốc, ΔE2000 tối đa / trung bình: sRGB 0,0401 / 0,0187; Display P3 0,0424 / 0,0225; AdobeRGB 0,0441 / 0,0211; ProPhoto 0,0877 / 0,0310; Rec.2020 0,0686 / 0,0200. Hệ quả: Affinity hiểu và bảo toàn ICC của cả năm đích, nên không cần ép sRGB vì lý do "Affinity bỏ qua ICC". Điều kiện khai báo: (1) Affinity không hỏi và không chuyển đổi khi xuất, chưa thử chuyển sang sRGB bằng Affinity; (2) chỉ thử trong gam sRGB, chưa thử màu ngoài gam sRGB; (3) tệp xuất của Affinity là TIFF nén Deflate. Đích xuất mặc định cho Affinity vẫn quyết ở (d6). Chưa làm: `.cube`, Linear DNG, DNG gốc kèm XMP, ZIP cả lô, hạn 7 ngày, API, UI.

## 8. Lỗi và giới hạn

| Tình huống | Hành vi |
|---|---|
| Kích thước vượt giới hạn định dạng | Báo `EXPORT_TOO_LARGE`, gợi ý giảm kích thước |
| Hết VRAM khi render full-res | Tự giảm kích thước tile; vẫn lỗi thì job failed với `EXPORT_OOM` |
| Model không chuyển được sang DNG | Dùng đường dẫn RAW gốc + XMP sidecar (mục 6.1) |
| Không gian màu đích không hỗ trợ cho định dạng | Từ chối với `EXPORT_INVALID_COLORSPACE` |

## 9. Cập nhật GĐ2e (docs/gd2/GD2e-results.md)

- Chương trình `edp-auto` xuất JPEG, PNG (8 hoặc 16-bit), TIFF 16-bit và WebP, một hoặc nhiều định dạng trong một lần chạy (`--format jpeg,webp,tiff16`), cùng một không gian màu (`--space`).
- Mặc định JPEG chất lượng 92, 4:4:4, progressive, sRGB; WebP chất lượng 90. Chất lượng chỉnh bằng `--jpeg-quality` và `--webp-quality`.
- PNG 8-bit, JPEG và WebP chỉ cho sRGB, Display P3 và AdobeRGB; TIFF 16-bit và PNG 16-bit cho mọi đích. Tổ hợp không hợp lệ bị từ chối trước khi xử lý ảnh. `png8` và `png16` không chọn cùng lúc vì cùng đuôi `.png`.
- Metadata lấy từ RAW (hãng, model, ISO, tốc độ, khẩu độ, tiêu cự, thời điểm chụp), không có số seri. GPS chỉ ở TIFF và chỉ khi hợp lệ (FR-030).
- Bản xem trước: JPEG sRGB, chất lượng 85, cạnh dài mặc định 1280. Đây là xấp xỉ của ảnh đầy đủ thu nhỏ (spec GĐ2e mục 3.7), không phải đảm bảo.

## 10. Cập nhật GĐ1d5d (docs/gd1/GD1d5d-results.md)

- **Lớp máy chủ đã cài (FR-026, FR-027, FR-030, FR-031, FR-032):** `POST /v1/exports` xuất 1 đến 100 ảnh (Recipe revision mới nhất, đóng băng lúc yêu cầu) ra một trong `jpeg`, `png8`, `png16`, `webp`, `tiff16`, 5 không gian màu (8-bit chỉ sRGB, Display P3, AdobeRGB), `max_long_edge`, `quality`, `cube` kèm ảnh nền. Mỗi ảnh là một job chạy tiến trình con `edp-auto render` (chế độ mới: nhận Recipe có sẵn, không phân tích, không áp chủ đề; tính lại mặt nạ nếu Recipe có lớp vùng).
- **Mặt nạ khi xuất giống từng byte với `edp-auto`:** mô hình mặt nạ nhận EV chuẩn hóa (`mask_ev`, lưu theo revision), không phải `base.exposure` (khác nhau theo `exposure_offset` của chủ đề: đo thật khác 22% điểm ảnh). Xuất từ Recipe `auto` đã lưu cho JPEG, TIFF 16-bit, `.cube` và ảnh nền giống từng byte với đầu ra của `edp-auto`.
- **Tên tệp:** `<tên gốc>_edp.<đuôi>` (ký tự cấm của Windows và ZIP thành `_`; tên trùng trong một gói thêm `_2`, `_3`, không phân biệt hoa thường); `.cube` và ảnh nền là `<tên gốc>_edp.cube`, `<tên gốc>_edp.base.tif`. Một ảnh một tệp (không `.cube`) tải thẳng; còn lại `package.zip` có `export_report.json` (cấu hình, từng ảnh: trạng thái, mã lỗi, tệp, revision, báo cáo). Lô có ảnh lỗi là `partial`; mọi ảnh lỗi là `failed`.
- **Hạn 7 ngày (BR-005):** `EDP_EXPORT_TTL_SECONDS` (mặc định 604800); quá hạn thì tải trả 410 `EXPORT_EXPIRED` và tác vụ nền xóa tệp (giữ cấu hình để xuất lại).
- **Mã lỗi mới của mục xuất:** `EXPORT_TIMEOUT`, `EXPORT_MASK`, `EXPORT_RENDER`, `EXPORT_CUBE`, `EXPORT_IO`, `EXPORT_RECIPE_INVALID`, `GPU_UNAVAILABLE`, `MODEL_UNAVAILABLE`; `EXPORT_OOM` khi tiến trình thoát bằng mã lỗi cấp phát; thông điệp cố định. **Chưa làm:** tự giảm tile khi hết VRAM (mục 8 vẫn là mục tiêu: hiện báo `EXPORT_OOM`), Linear DNG và DNG kèm XMP (từ chối `EXPORT_FORMAT_UNSUPPORTED`), chế độ xấp xỉ, ZIP64 chưa được thử.
