# GĐ1b2 — Các thanh kéo màu, nói bằng lời thường

Dành cho: chủ dự án đọc để hiểu và chấm bằng mắt, không cần đọc công thức. Bản đầy đủ có công thức và hằng số: [GD1b2-thong-so-ky-thuat.md](GD1b2-thong-so-ky-thuat.md).

> **Đã cập nhật theo lần chỉnh 1 và chủ dự án đã duyệt (2026-11-09):** sáu giá trị đã đổi so với bản đầu: `VIB_SKIN_HUE` 55° → 35°, `VIB_SKIN_HALF` 25° → 45°, `VIB_SKIN_PROTECT` 0,5 → 0,8; saturation dương ×(1 + 0,5·s) thay ×(1 + s) (`SAT_POS_GAIN` mới); HSL lum nhân L với (1 ± 0,35) (`HSL_LUM_GAIN` thay `HSL_LUM_RANGE` cộng 0,15). Mọi bảng số và công thức dưới đây là số **sau** lần chỉnh (tính lại từ engine bằng `examples/param_guide.rs`). Lý do chỉnh: [GD1b2-results.md](GD1b2-results.md), mục "Lần chỉnh 1".

**Nhắc trước:** các mức ở đây đã được bạn duyệt trên một ảnh (`DSC_0995.NEF`) sau lần chỉnh 1; chưa kiểm trên ảnh khác. Nếu sau này gặp ảnh thấy mạnh hoặc yếu quá, phiếu chấm ở mục 6 vẫn dùng được. Các con số trong ví dụ (mã màu như `#E8BEAC`) được tính từ chính engine.

## 0. Ba chữ cần biết

Engine nhìn mỗi màu bằng ba con số (hệ Oklab, được thiết kế để khớp với cảm nhận của mắt hơn RGB):

- **Độ sáng** (L): tối đến sáng, 0 là đen, 1 là trắng. Xám trung bình nằm ở khoảng 0,5; độ sáng 0,3 tương đương xám khá tối, 0,7 là xám khá sáng.
- **Độ rực** (chroma): màu "đậm" đến mức nào. 0 là xám hoàn toàn; khoảng 0,3 là màu rực nhất mà màn hình sRGB hiển thị được. Da người nằm ở mức thấp đến trung bình (khoảng 0,05 đến 0,12).
- **Sắc** (hue): màu gì, tính theo vòng tròn 360 độ: đỏ khoảng 29°, cam 53°, vàng 110°, lục 143°, aqua 195°, lam 264°, tím 294°, magenta 328°. Da nằm khoảng từ 0° đến 80° (trong ảnh của bạn là 0° đến 30°, ngả đỏ hồng).

Mỗi thanh kéo chỉ đụng vào một hoặc hai trong ba thứ đó.

## 1. Saturation (độ bão hòa)

**Nói đơn giản:** vặn cả ảnh "đậm màu hơn" hoặc "nhạt màu hơn", đều cho mọi màu.

- Kéo về **−100**: ảnh thành trắng đen (giữ nguyên độ sáng từng điểm).
- Kéo **−50**: màu còn một nửa độ rực.
- **0**: không đổi.
- Kéo **+50**: độ rực tăng 1,25 lần; **+100**: tăng 1,5 lần (đã giảm từ gấp đôi sau nhận xét của bạn).

**Điểm cần biết:** màn hình không hiển thị được màu rực hơn mức tối đa của nó, nên với những màu vốn đã rực, kéo từ +50 lên +100 hầu như không khác gì (ví dụ đỏ #DC1E1E ra #E10011 ở cả +50 và +100). Phần tăng được mạnh nhất là các màu nhạt và vừa.

**Xem ở đâu để đánh giá:** `target/review/b2c/1_saturation_vibrance.png`, **hàng trên**, năm cột từ −100 đến +100. Nhìn: (1) cột −100 có thật sự thành đen trắng và độ sáng các vùng còn đúng không; (2) cột +100 có "cháy màu", da có bị cam quá không.

Ảnh minh họa không có người: ![màu mẫu qua saturation](../../target/review/b2c/mau-mau/sat_mau.png) (6 hàng màu mẫu: da sáng, da ngăm, lá nhạt, trời nhạt, đỏ rực, lục rực; 5 cột −100, −50, 0, +50, +100).

**Bạn nói tôi:** "saturation +100 quá mạnh/vừa", "−100 ok".

## 2. Vibrance (độ rực thông minh)

**Nói đơn giản:** như saturation nhưng **tăng nhiều ở màu nhạt, gần như bỏ qua màu đã rực**, và **bớt tay với tông da**. Dùng khi muốn ảnh sống động mà không làm đỏ cháy hay da cam gắt.

- Màu nhạt (độ rực dưới 0,04) được tăng **đủ** (+100 thành gấp đôi).
- Càng rực thì được tăng càng ít; từ độ rực 0,20 trở lên **không đổi chút nào**.
- Ở tông da (tâm 35°, rộng ±45°, tức hue từ −10° đến 80°; đo từ da trong ảnh của bạn) mức tăng tối đa chỉ còn **1,2 lần** thay vì 2 lần.

Ví dụ: đỏ rực #DC1E1E và lục rực #1EB43C **đứng yên hoàn toàn** ở mọi mức vibrance. Trời nhạt #96BEE6 ở +100 thành #7DBFFF (xanh rõ hơn nhiều). Da sáng #E8BEAC ở +100 chỉ thành #F0BBA4 (ấm nhẹ); da ngăm #C68642 ở +100 vẫn thành #D37F00 (màu mẫu này nằm gần 55°, sát rìa dải bảo vệ).

**Điều tôi muốn bạn xem kỹ:** vibrance **−100** làm các màu **nhạt** mất hẳn màu (về xám) nhưng **giữ nguyên màu rực**. Có thể ảnh sẽ trông "lạ" (chỗ nhạt thành xám, chỗ rực còn nguyên). Nếu bạn thấy gắt, tôi sẽ làm mềm.

**Xem ở đâu:** `1_saturation_vibrance.png`, **hàng dưới**. Nhìn: da có bị cam, vàng quá không; vùng trời, tường nhạt có "sống" lên không; các vật rực (áo đỏ chẳng hạn) có đứng yên không.

Ảnh minh họa: ![màu mẫu qua vibrance](../../target/review/b2c/mau-mau/vib_mau.png) (hai hàng cuối cùng phải đứng yên).

**Bạn nói tôi:** "vibrance +100 mạnh quá/yếu quá", "da bị cam", "vibrance âm gắt quá".

## 3. HSL 8 dải

**Nói đơn giản:** tám "núm" riêng cho tám nhóm màu: đỏ, cam, vàng, lục, aqua, lam, tím, magenta. Mỗi nhóm có ba thanh:

- **Hue (sắc):** xoay nhóm màu đó sang màu bên cạnh. ±100 xoay tối đa **30 độ trên vòng màu** (ví dụ đỏ −100 ra hồng đậm #F40084, đỏ +100 ra cam nâu #C76E00; lục −100 ra vàng chanh #D3DB00, lục +100 ra lục xanh ngọc #00F1C3).
- **Sat (độ rực):** −100 đưa nhóm đó về xám, +100 tăng gấp đôi độ rực.
- **Lum (độ sáng):** −100 làm tối, +100 làm sáng, theo **tỉ lệ** (nhân độ sáng với 0,65 và 1,35), nên vùng tối chỉ đổi ít và đen vẫn đen (đỏ −100 thành đỏ sẫm #8F0000; vàng +100 gần trắng #FFFFF8; đỏ +100 thành hồng nhạt #FFB2A5).

**Nhóm màu có "ranh giới mềm":** mỗi màu thuộc về hai nhóm kề nhau theo tỉ lệ, không bị cắt gắt. Ví dụ một màu ở 80° (giữa cam và vàng) bị ảnh hưởng 54% từ nhóm cam và 46% từ nhóm vàng. Hệ quả: kéo "orange" cũng tác động lên da ngả đỏ hoặc ngả vàng; nhóm **orange hẹp** (chỉ khoảng 23 độ từ red tới orange) nên sát tông da.

**Xám và màu gần xám không bị đụng**, nên kéo HSL không làm nền xám bị ngả màu.

**Xem ở đâu:** `2_hsl_hue.png`, `3_hsl_sat.png`, `4_hsl_lum.png` — mỗi tệp có **8 hàng (mỗi hàng một nhóm màu theo thứ tự đỏ, cam, vàng, lục, aqua, lam, tím, magenta)** và **3 cột: −100, ảnh gốc, +100**. Nhìn từng hàng: màu thuộc nhóm đó có đổi đúng hướng không; các vùng không thuộc nhóm đó có đứng yên không; có chỗ nào thấy viền hoặc dải màu nhảy cục không.

Ảnh minh họa (không có người): ![màu đại diện qua HSL](../../target/review/b2c/mau-mau/hsl_mau.png) — mỗi hàng một nhóm màu rực; cột 1 gốc, cột 2-3 là hue −100 và +100, cột 4-5 sat −100 và +100, cột 6-7 lum −100 và +100. (Màu mẫu đã ở độ rực tối đa nên cột sat +100 trông như gốc; trên ảnh thật các màu nhạt hơn sẽ thấy rõ.)

**Bạn nói tôi:** ví dụ "hue lục +100 xoay quá nhiều", "lum vàng +100 cháy quá", "orange sat −100 làm da xám".

## 4. Color grading (3 bánh màu)

**Nói đơn giản:** phủ một màu lên **vùng tối**, **vùng giữa** hoặc **vùng sáng** của ảnh, như lọc màu điện ảnh (bóng tối xanh ngọc, vùng sáng cam…). Khác HSL, **grading tô cả vùng xám**.

Mỗi bánh (shadows, midtones, highlights) có:
- **Hue:** phủ màu gì (0 đến 360 độ: 30 là cam, 120 là lục, 200 là xanh ngọc, 250 là lam, 320 là hồng tím).
- **Sat:** phủ đậm cỡ nào (0 đến 100). Ở 100, mức tô tối đa bằng khoảng **một phần năm** độ rực của màu đậm nhất, nên đủ thấy rõ nhưng không át ảnh.
- **Lum:** làm vùng đó sáng hơn hoặc tối hơn (±100 tương đương ±0,10 độ sáng).

Hai thanh chung:
- **Blending:** ranh giới giữa ba vùng sắc (0) hay mềm, chồng lấn nhiều (100). Mặc định 50.
- **Balance:** kéo dương thì vùng sáng lan xuống phần tối hơn (phủ màu vùng sáng lên cả vùng giữa); kéo âm thì vùng tối lan lên phần sáng hơn.

**Nơi mỗi bánh tác động (mặc định, blending 50):** vùng tối là độ sáng dưới khoảng 0,3 (xám 8-bit dưới khoảng 46); vùng giữa quanh 0,5 (khoảng 99); vùng sáng là từ khoảng 0,7 (khoảng 158) trở lên. Xám 8-bit khoảng #0B0B0B qua bánh shadows "teal" thành #000E10 (tô nhẹ vì đã quá tối); #2E2E2E thành #243132 (thấy rõ); #636363 (giữa) **không đổi** khi chỉ có bánh shadows; #DEDEDE qua bánh highlights hue 40 sat 50 thành #F1D8D0 (hồng cam nhạt).

**Xem ở đâu:** `5_grading.png`, 4 hàng, 3 cột (gốc, nửa mức, đủ mức):
- hàng 1: bóng tối xanh ngọc (shadows hue 200, sat 60, lum −20);
- hàng 2: vùng sáng cam (highlights hue 40, sat 50, lum 15);
- hàng 3: vùng giữa hồng tím (midtones hue 320, sat 40);
- hàng 4: "split tone" bóng tối lam + vùng sáng cam (hue 250 và 30, sat 80).

Nhìn: màu phủ có nằm đúng vùng không (tối chỉ tô chỗ tối, sáng chỉ tô chỗ sáng); đậm quá hay nhạt quá; da có bị nhuộm không.

Ảnh minh họa (không có người): ![xám qua grading](../../target/review/b2c/mau-mau/grade_mau.png) — hàng 1 là 5 mức xám từ tối đến sáng; hàng 2-5 là các bánh theo thứ tự ở trên.

**Bạn nói tôi:** "tô quá đậm/nhạt", "vùng tối ngả màu bẩn", "split tone lệch hướng".

## 5. Gamut mapping (xử lý màu "không hiển thị nổi")

**Nói đơn giản:** sau khi vặn màu, có những màu rực đến mức màn hình sRGB không hiển thị được. Cách cũ của engine là **cắt cụt từng kênh đỏ, lục, lam**: màu rực bị méo sắc (ví dụ một xanh lục rực bị ép thành lục thuần #00FF00). Cách mới **giữ nguyên sắc, nén độ rực và chỉnh nhẹ độ sáng** cho vừa với màn hình: xanh lục rực của Rec.2020 thành lục ngả xanh ngọc nhưng cùng sắc ban đầu. Màu đã hiển thị được thì **không bị đụng**.

**Tại sao bạn chọn cách này:** phương án chỉnh contrast của bạn (A) giữ sắc nhưng đẩy một phần màu sáng và rực ra ngoài khả năng hiển thị; gamut mapping là phần xử lý hậu quả đó.

**Xem ở đâu:** `6_gamut_cu_tren_moi_duoi_sat_grid.png` — **hàng trên cách cũ, hàng dưới cách mới**, cùng bảng 216 màu thử (nhiều màu quá rực). Nhìn: những ô khác nhau giữa hai hàng, ô cách mới có tự nhiên hơn, giữ sắc hơn không; có ô nào bị nhạt quá không. Trên ảnh chụp thường (đặc biệt ảnh RAW chưa chỉnh mạnh) bạn có thể thấy hai cách gần giống nhau, vì ít màu vượt gam.

**Bạn nói tôi:** "ô X ở hàng dưới nhạt quá", "chấp nhận".

## 6. Phiếu chấm nhanh

Bạn điền hoặc nói bằng lời, mỗi dòng một lựa chọn (vừa / mạnh quá / yếu quá / lạ):

| Thanh | Cần xem ở | Vừa? |
|---|---|---|
| Saturation +100 | `1_saturation_vibrance.png` hàng trên, cột phải | |
| Saturation −100 | cột trái | |
| Vibrance +100 (da, trời, vật rực) | hàng dưới, cột phải | |
| Vibrance −100 (có "lạ"?) | hàng dưới, cột trái | |
| HSL hue ±100 (xoay có nhiều quá?) | `2_hsl_hue.png` | |
| HSL sat ±100 | `3_hsl_sat.png` | |
| HSL lum ±100 (có cháy/tối quá?) | `4_hsl_lum.png` | |
| Grading: shadows xanh ngọc | `5_grading.png` hàng 1 | |
| Grading: highlights cam | hàng 2 | |
| Grading: midtones | hàng 3 | |
| Grading: split tone | hàng 4 | |
| Gamut mapping | `6_gamut_cu_tren_moi_duoi_sat_grid.png` | |

## 7. Tôi sẽ chỉnh thế nào khi bạn nhận xét

Mỗi hằng số có tên rõ ràng trong `crates/edp-engine/src/params.rs` (danh sách đầy đủ và tác dụng tăng, giảm ở mục 8 của bản kỹ thuật). Ví dụ:

- "da bị cam khi vibrance cao" → tăng mức bảo vệ da (hiện giảm 80%; có thể tăng lên bảo vệ hoàn toàn) hoặc mở rộng dải bảo vệ.
- "hue xoay quá nhiều" → giảm góc xoay tối đa (hiện 30 độ).
- "lum HSL sáng quá tay" → giảm mức nhân độ sáng (hiện ±35%).
- "grading tô quá đậm" → giảm mức tô tối đa (hiện 0,06).
- "ranh giới các vùng sáng/tối của grading lộ" → tăng độ rộng chồng lấn.

Sau mỗi lần chỉnh tôi sinh lại gói ảnh gọn để bạn xem lại, đến khi bạn chốt.

## 8. Điều chưa biết và tôi chưa kiểm

- **Chưa ai nhìn ảnh thật để chốt**; mọi hướng chỉnh ở trên đều là phỏng đoán từ số liệu.
- Dải bảo vệ da (35° ± 45°) suy ra từ **một ảnh** của bạn; nếu da trong ảnh khác ngả khác thì vibrance sẽ không bảo vệ đúng.
- Hue của bánh grading dùng thang sắc của engine; các giá trị ví dụ trong `docs/specs/themes.md` (như shadows 340) viết trước khi có engine nên có thể ra màu khác ý đồ.
- Mới chỉ thử trên NVIDIA (Vulkan, D3D12), WARP và hai trình duyệt chạy cùng GPU NVIDIA; chưa thử GPU khác.
- Gamut mapping chỉ cho màn hình sRGB; các hệ khác (Display P3, AdobeRGB) làm ở phần xuất file.
