# GĐ1b2 — Thông số kỹ thuật các phép màu và gamut mapping

Dành cho: chủ dự án (người vừa phát triển vừa đánh giá bằng mắt). Bản dễ đọc, cùng nội dung bằng lời thường: [GD1b2-thong-so-de-hieu.md](GD1b2-thong-so-de-hieu.md).

> **Đã cập nhật theo lần chỉnh 1 và chủ dự án đã duyệt (2026-11-09):** sáu giá trị đã đổi so với bản đầu: `VIB_SKIN_HUE` 55° → 35°, `VIB_SKIN_HALF` 25° → 45°, `VIB_SKIN_PROTECT` 0,5 → 0,8; saturation dương ×(1 + 0,5·s) thay ×(1 + s) (`SAT_POS_GAIN` mới); HSL lum nhân L với (1 ± 0,35) (`HSL_LUM_GAIN` thay `HSL_LUM_RANGE` cộng 0,15). Mọi bảng số và công thức dưới đây là số **sau** lần chỉnh (tính lại từ engine bằng `examples/param_guide.rs`). Lý do chỉnh: [GD1b2-results.md](GD1b2-results.md), mục "Lần chỉnh 1".

Mọi công thức dưới đây là **đề xuất của trợ lý** (không phải hành vi của Lightroom, Affinity hay phần mềm khác), trừ thuật toán gamut mapping (Ottosson, có nguồn công bố). Mọi con số ở các bảng được **tính từ chính engine** bằng ví dụ `crates/edp-engine/examples/param_guide.rs` (bản tham chiếu CPU f64) ngày 2026-11-09; chưa có con số nào được mắt chủ dự án duyệt (tiêu chí 6 của GĐ1b2 đang `PENDING_OWNER`). Mã nguồn: `crates/edp-engine/src/params.rs` (hằng số), `reference/coloradj.rs` (phép màu), `reference/gamut.rs` (gamut mapping); shader dịch từng công thức một.

## 1. Quy ước chung

### 1.1 Không gian tính: OkLCh

Mọi phép màu chạy trong **Oklab** (Björn Ottosson), ở dạng cực OkLCh:

| Ký hiệu | Nghĩa | Khoảng thường gặp |
|---|---|---|
| L | độ sáng cảm nhận | 0 (đen) đến 1 (trắng) |
| C | chroma, độ rực: √(a² + b²) | 0 (xám) đến khoảng 0,32 (màu sRGB bão hòa nhất) |
| h | hue, góc màu: atan2(b, a), đơn vị độ, 0 đến 360 | xem bảng 1.2 |

Chuỗi tính: linear Rec.2020 → Oklab → (L, C, h) → phép → Oklab → linear Rec.2020. L không phải độ sáng tuyến tính: bảng đổi L sang xám sRGB 8-bit (xám trung tính, tính từ engine):

| L | 0 | 0,1 | 0,2 | 0,3 | 0,4 | 0,5 | 0,6 | 0,7 | 0,8 | 0,9 | 1,0 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| xám 8-bit | 0 | 3 | 22 | 46 | 72 | 99 | 128 | 158 | 190 | 222 | 255 |

### 1.2 Hue của các màu tham chiếu (đo bằng engine)

| Màu sRGB tham chiếu | Hue OkLCh (độ) | Chroma C | L |
|---|---|---|---|
| đỏ (255,0,0) | 29,23 | 0,258 | 0,628 |
| cam (255,128,0) | 52,77 | 0,186 | 0,731 |
| vàng (255,255,0) | 109,79 | 0,211 | 0,968 |
| lục (0,255,0) | 142,51 | 0,295 | 0,866 |
| aqua (0,255,255) | 194,81 | 0,155 | 0,905 |
| lam (0,0,255) | 264,06 | 0,313 | 0,452 |
| tím (128,0,255) | 293,77 | 0,293 | 0,530 |
| magenta (255,0,255) | 328,35 | 0,323 | 0,702 |

### 1.3 Thứ tự và điều kiện áp dụng

Thứ tự trong pipeline (`docs/specs/recipe-theme.md` mục 2): cân bằng trắng → phơi sáng → vùng tông → contrast và đường cong → **saturation → vibrance → HSL → grading → gamut mapping** → LUT → biến đổi đầu ra. Trường vắng mặt hoặc bằng 0 thì phép đó **không chạy** (kết quả giống từng bit khi mọi trường màu bằng 0).

Đơn vị slider: tất cả −100…+100 và chia 100 trước khi dùng, trừ hue của bánh grading (0…360 độ), sat của bánh grading (0…100) và `blending` (0…100, mặc định 50).

### 1.4 Cổng chroma (gần xám)

`γ(C) = smoothstep(0, COLOR_GATE_C, C)` với `COLOR_GATE_C = 0,02`. Pixel gần xám (C < 0,02) có hue không ổn định, nên các phép dựa trên hue (dịch hue, dịch L của HSL) được nhân với γ để tắt dần về 0. Xám không bao giờ đổi hue. `smoothstep(e0, e1, x) = t²(3 − 2t)` với `t = clamp((x − e0)/(e1 − e0), 0, 1)`.

## 2. Saturation

Phía âm: `C' = C · (1 + s)`; phía dương: `C' = C · (1 + SAT_POS_GAIN · s)` với `SAT_POS_GAIN = 0,5`; `s = slider/100`. L và hue giữ nguyên.

| slider | hệ số nhân chroma | hiệu ứng |
|---|---|---|
| −100 | ×0 | về xám, **giữ nguyên độ sáng L** |
| −50 | ×0,5 | |
| 0 | ×1 | không đổi |
| +50 | ×1,25 | |
| +100 | ×1,5 | tăng một nửa chroma; màu vượt gam sRGB bị gamut mapping kéo về |

Tính chất: tác động **đều** lên mọi pixel có màu, kể cả màu đã bão hòa (khác vibrance). Hệ quả: màu bão hòa sẽ chạm trần gam sRGB sớm, nên slider +50 đến +100 cho ít khác biệt ở màu rực nhất (đỏ và lục bão hòa gần như không khác nhau giữa +50 và +100). Màu mẫu qua saturation (hex sRGB, tính từ engine):

| màu mẫu | −100 | −50 | 0 | +50 | +100 |
|---|---|---|---|---|---|
| da sáng #E8BEAC | #C8C8C8 | #D9C3BA | #E8BEAC | #EFBBA5 | #F7B89D |
| da ngăm #C68642 | #969696 | #AF8F71 | #C68642 | #D18019 | #D37F00 |
| lá nhạt #A0BE82 | #B2B2B2 | #A9B89B | #A0BE82 | #9BC174 | #96C365 |
| trời nhạt #96BEE6 | #B9B9B9 | #A8BCD0 | #96BEE6 | #8CBFF1 | #82BFFC |
| đỏ bão hòa #DC1E1E | #787878 | #B05C53 | #DC1E1E | #E10011 | #E10011 |
| lục bão hòa #1EB43C | #969696 | #6DA770 | #1EB43C | #00B535 | #00B435 |

Ảnh: ![màu mẫu qua saturation](../../target/review/b2c/mau-mau/sat_mau.png) (hàng theo thứ tự bảng, cột −100, −50, 0, +50, +100). Ví dụ tính chất cần nhìn: cột −100 mỗi hàng là một màu xám, nhưng **xám khác nhau** theo hàng (#C8C8C8, #969696, ...) vì độ sáng L được giữ; đỏ và lục bão hòa ở +50 và +100 gần như không khác nhau (đã chạm trần gam).

## 3. Vibrance

`C' = C · (1 + v · w_c(C) · w_h(h))`, `v = slider/100`.

- `w_c(C) = 1 − smoothstep(VIB_C_LO, VIB_C_HI, C)`: tác động mạnh ở màu ít bão hòa, giảm dần về 0 khi C tiến tới `VIB_C_HI`.
- `w_h(h) = 1 − VIB_SKIN_PROTECT · bump(h − VIB_SKIN_HUE; VIB_SKIN_HALF)`, trong đó `bump(d; H) = 0,5·(1 + cos(π·d/H))` nếu |d| < H, ngược lại 0 (d là hiệu hue theo vòng tròn). Đây là "bảo vệ dải hue da".

| Hằng số (params.rs) | Giá trị | Ý nghĩa |
|---|---|---|
| `VIB_C_LO` | 0,04 | dưới mức chroma này tác động đủ (w_c = 1) |
| `VIB_C_HI` | 0,20 | từ mức này trở lên **không tác động** (w_c = 0) |
| `VIB_SKIN_HUE` | 35° | tâm dải da (đo từ một ảnh: da của `DSC_0995.NEF` nằm ở hue 0 đến 30°; chưa kiểm trên ảnh khác) |
| `VIB_SKIN_HALF` | 45° | nửa rộng dải da: bảo vệ từ −10° đến 80° |
| `VIB_SKIN_PROTECT` | 0,8 | mức giảm tác động ở đúng 35°: còn 20% (hệ số tối đa ×1,2 ở +100) |

Hệ số nhân chroma của vibrance **+100** (cột đầu) và **−100** (cột sau) theo chroma (tính từ engine):

| chroma C | tâm dải da 35° +100 | −100 | vàng 110° +100 | −100 | aqua 195° +100 | −100 | lam 264° +100 | −100 |
|---|---|---|---|---|---|---|---|---|
| 0,00 đến 0,04 | ×1,200 | ×0,800 | ×2,000 | ×0,000 | ×2,000 | ×0,000 | ×2,000 | ×0,000 |
| 0,08 | ×1,169 | ×0,831 | ×1,844 | ×0,156 | ×1,844 | ×0,156 | ×1,844 | ×0,156 |
| 0,12 | ×1,100 | ×0,900 | ×1,500 | ×0,500 | ×1,500 | ×0,500 | ×1,500 | ×0,500 |
| 0,16 | ×1,031 | ×0,969 | ×1,156 | ×0,844 | ×1,156 | ×0,844 | ×1,156 | ×0,844 |
| 0,20 trở lên | ×1,000 | ×1,000 | ×1,000 | ×1,000 | ×1,000 | ×1,000 | ×1,000 | ×1,000 |

Tính chất:
- Tác động **không bao giờ vượt** ×(1 + v) và **không bao giờ âm** (hệ số nhân chroma ≥ 0).
- Màu có C ≥ 0,20 (đỏ #DC1E1E, lục #1EB43C của bảng mẫu) **không đổi chút nào**.
- **Vibrance −100 làm màu ít bão hòa (C ≤ 0,04) mất hẳn màu** (×0), nhưng giữ nguyên màu rực. Đây là hệ quả của công thức, cần bạn xem có chấp nhận được không (ghi ở mục 9).
- Ở tâm dải da hệ số tối đa là ×1,2 chứ **không phải ×1**: da vẫn được tăng nhẹ, ít hơn nhiều so với các màu khác (×2).

Màu mẫu qua vibrance (hex sRGB, tính từ engine):

| màu mẫu | −100 | −50 | 0 | +50 | +100 |
|---|---|---|---|---|---|
| da sáng #E8BEAC | #E0C1B4 | #E4C0B0 | #E8BEAC | #ECBCA8 | #F0BBA4 |
| da ngăm #C68642 | #B28E6C | #BC8A59 | #C68642 | #D08120 | #D37F00 |
| lá nhạt #A0BE82 | #AEB5A8 | #A7BA96 | #A0BE82 | #99C26C | #91C651 |
| trời nhạt #96BEE6 | #B6BABE | #A7BCD2 | #96BEE6 | #84BFF9 | #7DBFFF |
| đỏ bão hòa #DC1E1E | #DC1E1E | #DC1E1E | #DC1E1E | #DC1E1E | #DC1E1E |
| lục bão hòa #1EB43C | #1EB43C | #1EB43C | #1EB43C | #1EB43C | #1EB43C |

Ảnh: ![màu mẫu qua vibrance](../../target/review/b2c/mau-mau/vib_mau.png). Hai hàng cuối (đỏ và lục bão hòa) phải **hoàn toàn đứng yên**; da ngăm ở +100 vẫn chạm trần gam (#D37F00, cam đậm) vì màu mẫu này nằm ở hue gần 55°, sát rìa dải bảo vệ; da sáng chỉ đổi rất nhẹ.

## 4. HSL 8 dải

Tám dải theo thứ tự hue tăng dần: red, orange, yellow, green, aqua, blue, purple, magenta. Mỗi dải có ba slider −100…+100: `hue`, `sat`, `lum`.

### 4.1 Trọng số theo hue

Tâm các dải `HSL_CENTERS` (độ OkLCh, **đo từ 8 màu tham chiếu ở bảng 1.2**): 29,227136 / 52,772466 / 109,787449 / 142,511173 / 194,810828 / 264,058541 / 293,767875 / 328,345955.

Pixel có hue h nằm giữa hai tâm kề nhau H_i và H_{i+1} (theo vòng tròn): `t = (h − H_i)/(H_{i+1} − H_i)`, `w_i = 0,5·(1 + cos(π·t))`, `w_{i+1} = 1 − w_i`, các dải khác bằng 0. Hệ quả: tổng trọng số **luôn bằng 1** (không có khe hở), bằng 1 đúng tại tâm dải và 0 tại tâm dải kề; bằng 0,5 đúng ở trung điểm giữa hai tâm.

| dải | tâm (độ) | ảnh hưởng ≥50% từ | đến | trải rộng (0%→100%→0%) từ | đến |
|---|---|---|---|---|---|
| red | 29,2 | 358,8 | 41,0 | 328,3 | 52,8 |
| orange | 52,8 | 41,0 | 81,3 | 29,2 | 109,8 |
| yellow | 109,8 | 81,3 | 126,1 | 52,8 | 142,5 |
| green | 142,5 | 126,1 | 168,7 | 109,8 | 194,8 |
| aqua | 194,8 | 168,7 | 229,4 | 142,5 | 264,1 |
| blue | 264,1 | 229,4 | 278,9 | 194,8 | 293,8 |
| purple | 293,8 | 278,9 | 311,1 | 264,1 | 328,3 |
| magenta | 328,3 | 311,1 | 358,8 | 293,8 | 29,2 |

Ví dụ trọng số (các dải còn lại bằng 0): hue 40° → red 0,57 và orange 0,43; hue 80° → orange 0,54 và yellow 0,46; hue 125° → yellow 0,56 và green 0,44; hue 170° → aqua 0,54 và green 0,46; hue 230° → blue 0,51 và aqua 0,49; hue 280° → purple 0,56 và blue 0,44; hue 350° → magenta 0,72 và red 0,28.

Lưu ý: dải **orange chỉ rộng 23,5°** giữa tâm red và tâm orange, nên da (khoảng 55°) nằm sát tâm orange; dải aqua và blue rộng hơn nhiều.

### 4.2 Công thức

Với `w_k` là trọng số theo hue **gốc** của pixel và `γ` là cổng chroma (mục 1.4):

- `h' = h + γ · Σ_k w_k · hue_k · HSL_HUE_RANGE`, với `hue_k = slider/100`; `HSL_HUE_RANGE = 30°` (slider ±100 dịch ±30°).
- `C' = C · (1 + Σ_k w_k · sat_k)`; sat −100 cho C' = 0 (về xám).
- `L' = L · (1 + γ · Σ_k w_k · lum_k · HSL_LUM_GAIN)`; `HSL_LUM_GAIN = 0,35` (slider ±100 nhân L với 1 ± 0,35; **nhân tỉ lệ** nên vùng tối chỉ đổi ít, đen vẫn đen).

Màu đại diện từng dải qua hue, sat, lum ở ±100 (hex sRGB, tính từ engine; **chỉ đặt một dải**, màu mẫu nằm đúng tâm dải đó):

| dải (màu gốc) | hue −100 | hue +100 | sat −100 | sat +100 | lum −100 | lum +100 |
|---|---|---|---|---|---|---|
| red #FF0000 | #F40084 | #C76E00 | #888888 | #FD0000 | #8F0000 | #FFB2A5 |
| orange #FF8000 | #FF7876 | #D59D00 | #A8A8A8 | #FC7E00 | #8F4500 | #FFE6D7 |
| yellow #FFFF00 | #FFE4B9 | #C5FFB8 | #F4F4F4 | #F1F100 | #8F8F00 | #FFFFF8 |
| green #00FF00 | #D3DB00 | #00F1C3 | #D3D3D3 | #00F501 | #008F00 | #F0FFEF |
| aqua #00FFFF | #6BFFC6 | #A8E6FF | #E0E0DF | #00F7F7 | #008F8F | #F8FFFF |
| blue #0000FF | #005E82 | #6700CE | #565656 | #0031E6 | #001783 | #3F77FF |
| purple #8000FF | #1452FF | #AB00BA | #6C6C6C | #8000FE | #460090 | #A98AFF |
| magenta #FF00FF | #AE7FFF | #FF559C | #9F9F9F | #FA00FB | #8F008F | #FFCCFC |

Ảnh: ![màu đại diện qua HSL](../../target/review/b2c/mau-mau/hsl_mau.png). Cột 1 là màu gốc; cột 2 và 3 hue −100 và +100; cột 4 và 5 sat −100 và +100; cột 6 và 7 lum −100 và +100; hàng theo thứ tự dải. Điều cần nhìn: sat +100 gần như không đổi màu mẫu (màu mẫu đã chạm trần gam sRGB; trên ảnh thật các màu kém bão hòa hơn sẽ thấy rõ); lum +100 đưa màu về pastel rất sáng (vàng thành gần trắng #FFFFF8) và −100 về màu tối đậm (đỏ #8F0000); mức nhân 35% đã được chủ dự án duyệt trên ảnh thật.

## 5. Color grading

Ba bánh `shadows`, `midtones`, `highlights`, mỗi bánh: `hue` (0…360, hue OkLCh), `sat` (0…100), `lum` (−100…+100). Hai thanh chung: `blending` (0…100, mặc định 50), `balance` (−100…+100).

### 5.1 Trọng số theo độ sáng L

```
c      = 0,5 − GRADE_BALANCE_RANGE · balance            (tâm ranh giới, balance = slider/100)
width  = GRADE_WIDTH_MIN + (GRADE_WIDTH_MAX − GRADE_WIDTH_MIN) · blending
cs = c − GRADE_SPREAD,  ch = c + GRADE_SPREAD
w_shadows    = 1 − smoothstep(cs − width, cs + width, L)
w_highlights = smoothstep(ch − width, ch + width, L)
w_midtones   = clamp(1 − w_shadows − w_highlights, 0, 1)
```

Tính chất (có test): mỗi trọng số thuộc [0, 1] và `w_shadows + w_highlights ≤ 1` với mọi L, blending, balance.

Trọng số theo L (tính từ engine). **blending 0, balance 0**: ranh giới sắc nét

| L | 0,1 | 0,2 | 0,3 | 0,4 | 0,5 | 0,6 | 0,7 | 0,8 | 0,9 |
|---|---|---|---|---|---|---|---|---|---|
| shadows | 1,00 | 1,00 | 0,50 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 |
| midtones | 0,00 | 0,00 | 0,50 | 1,00 | 1,00 | 1,00 | 0,50 | 0,00 | 0,00 |
| highlights | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,50 | 1,00 | 1,00 |

**blending 50, balance 0** (mặc định):

| L | 0,1 | 0,2 | 0,3 | 0,4 | 0,5 | 0,6 | 0,7 | 0,8 | 0,9 |
|---|---|---|---|---|---|---|---|---|---|
| shadows | 1,00 | 0,93 | 0,50 | 0,07 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 |
| midtones | 0,00 | 0,07 | 0,50 | 0,93 | 1,00 | 0,93 | 0,50 | 0,07 | 0,00 |
| highlights | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,07 | 0,50 | 0,93 | 1,00 |

**blending 100, balance 0**: chồng lấn rộng nhất

| L | 0,1 | 0,2 | 0,3 | 0,4 | 0,5 | 0,6 | 0,7 | 0,8 | 0,9 |
|---|---|---|---|---|---|---|---|---|---|
| shadows | 0,97 | 0,78 | 0,50 | 0,22 | 0,03 | 0,00 | 0,00 | 0,00 | 0,00 |
| midtones | 0,03 | 0,22 | 0,50 | 0,78 | 0,94 | 0,78 | 0,50 | 0,22 | 0,03 |
| highlights | 0,00 | 0,00 | 0,00 | 0,00 | 0,03 | 0,22 | 0,50 | 0,78 | 0,97 |

**blending 50, balance −100**: vùng shadows lan lên sáng hơn

| L | 0,1 | 0,2 | 0,3 | 0,4 | 0,5 | 0,6 | 0,7 | 0,8 | 0,9 |
|---|---|---|---|---|---|---|---|---|---|
| shadows | 1,00 | 1,00 | 1,00 | 1,00 | 0,74 | 0,26 | 0,00 | 0,00 | 0,00 |
| midtones | 0,00 | 0,00 | 0,00 | 0,00 | 0,26 | 0,74 | 1,00 | 1,00 | 0,74 |
| highlights | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,26 |

**blending 50, balance +100**: vùng highlights lan xuống tối hơn

| L | 0,1 | 0,2 | 0,3 | 0,4 | 0,5 | 0,6 | 0,7 | 0,8 | 0,9 |
|---|---|---|---|---|---|---|---|---|---|
| shadows | 0,26 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 | 0,00 |
| midtones | 0,74 | 1,00 | 1,00 | 0,74 | 0,26 | 0,00 | 0,00 | 0,00 | 0,00 |
| highlights | 0,00 | 0,00 | 0,00 | 0,26 | 0,74 | 1,00 | 1,00 | 1,00 | 1,00 |

### 5.2 Tác động của một bánh

Với bánh x (trọng số `w_x`, hue `h_x`, sat `S` trong [0, 1], lum `Lm` trong [−1, 1]):

```
a += GRADE_MAX_CHROMA · S · w_x · cos(h_x)
b += GRADE_MAX_CHROMA · S · w_x · sin(h_x)
L += GRADE_LUM_RANGE · Lm · w_x
```

cộng ba bánh. `GRADE_MAX_CHROMA = 0,06`, `GRADE_LUM_RANGE = 0,10`. Khác HSL, **grading tô cả màu xám** (đúng nghĩa của bánh màu): chroma cộng thêm tối đa 0,06 (so với chroma của màu rực nhất khoảng 0,3), tức tối đa khoảng một phần năm.

| Hằng số | Giá trị |
|---|---|
| `GRADE_BALANCE_RANGE` | 0,25 |
| `GRADE_SPREAD` | 0,20 |
| `GRADE_WIDTH_MIN` | 0,05 |
| `GRADE_WIDTH_MAX` | 0,25 |
| `GRADE_MAX_CHROMA` | 0,06 |
| `GRADE_LUM_RANGE` | 0,10 |

Xám qua grading (hex sRGB, tính từ engine; xám gốc theo L = 0,15; 0,3; 0,5; 0,7; 0,9):

| xám gốc | shadows hue 200 sat 60 | highlights hue 40 sat 50 | midtones hue 320 sat 40 | split: shadows 250/80 + highlights 30/80 |
|---|---|---|---|---|
| #0B0B0B | #000E10 | #0B0B0B | #0B0B0B | #000C1C |
| #2E2E2E | #243132 | #2E2E2E | #312C32 | #252F3A |
| #636363 | #636363 | #636363 | #695F6C | #636363 |
| #9E9E9E | #9E9E9E | #A79B97 | #A29CA3 | #AD9996 |
| #DEDEDE | #DEDEDE | #F1D8D0 | #DEDEDE | #FDD3CC |

Ảnh: ![xám qua grading](../../target/review/b2c/mau-mau/grade_mau.png). Hàng 1 là xám gốc (5 mức, trái tối đến phải sáng); hàng 2 đến 5 theo thứ tự các cột của bảng. Điều cần nhìn: bánh shadows chỉ tô hai mức tối; bánh highlights chỉ tô hai mức sáng; bánh midtones tô mức giữa và hơi lan ra hai bên.

## 6. Gamut mapping (Ottosson adaptive L0, đích sRGB)

Mục đích: màu sau các phép trên có thể nằm **ngoài gam sRGB** (một kênh sRGB tuyến tính nhỏ hơn 0 hoặc lớn hơn 1). Trước đây engine **cắt từng kênh** (làm lệch hue của màu rực). Giờ engine đưa màu về trong gam **giữ nguyên hue**, chỉ đổi L và C.

- Nguồn: Björn Ottosson, "sRGB gamut clipping", https://bottosson.github.io/posts/gamutclipping/ (đăng 25 tháng 1 năm 2021), mã theo giấy phép MIT (ghi ở đầu `reference/gamut.rs`).
- Chiếu theo đường thẳng về điểm (L0, 0) trên trục xám, với `L0` thích nghi: `Ld = L − 0,5`, `e1 = 0,5 + |Ld| + α·C`, `L0 = 0,5·(1 + sgn(Ld)·(e1 − √(e1² − 2|Ld|)))`, `α = 0,05` (`GAMUT_ALPHA`). Màu ít sáng hoặc tối cực đoan được chiếu gần như về một điểm; màu bình thường chủ yếu giữ L và nén chroma.
- Pixel có mọi kênh sRGB tuyến tính trong [−1e−6, 1 + 1e−6] được coi là trong gam và **giữ nguyên** (`GAMUT_EPS_IN`).
- Luôn bật, đặt ngay sau grading, trước LUT. Chỉ cho đích sRGB.
- So với mã của tác giả có 3 điểm khác (đã khai báo ở `GD1b2-gamut-notes.md`): hướng (a, b) luôn là vector đơn vị; cusp dùng 2 bước Halley (`CUSP_STEPS = 2`); ngưỡng trong gam 1e−6.

Tác động đã đo: ΔE2000 giữa golden cũ (cắt từng kênh) và mới (gamut mapping) tới 56,9 ở ảnh nhiễu HDR; chỉ pixel ngoài gam đổi. Ảnh dẫn chứng: `target/review/b2c/6_gamut_cu_tren_moi_duoi_sat_grid.png` (hàng trên cũ, hàng dưới mới).

## 7. Tương tác giữa các phép

1. Saturation rồi vibrance cộng dồn theo thứ tự: chroma nhân (1 + s) trước, sau đó vibrance tính theo chroma **đã** đổi.
2. HSL dùng hue **gốc** (trước khi dịch hue) để tính trọng số, nhưng chroma và L đã qua saturation và vibrance.
3. Grading chạy sau HSL: tô màu lên kết quả của HSL.
4. Gamut mapping chạy sau cùng, nên mọi phép ở trên có thể đẩy màu ra ngoài gam mà không bị cắt gắt ngay.
5. LUT (nếu có) nhận kết quả đã trong gam sRGB.

## 8. Bảng tất cả hằng số (params.rs)

| Hằng số | Giá trị | Tăng thì | Giảm thì |
|---|---|---|---|
| `COLOR_GATE_C` | 0,02 | HSL và vibrance tắt dần ở màu gần xám rộng hơn | màu gần xám cũng bị dịch hue (nguy cơ hue nhảy) |
| `VIB_C_LO` | 0,04 | vùng tác động đủ mạnh rộng hơn | màu ít bão hòa được tăng ít hơn |
| `VIB_C_HI` | 0,20 | vibrance chạm tới cả màu khá rực | vibrance chỉ chạm màu rất nhạt |
| `VIB_SKIN_HUE` | 35° | dải da dịch về phía vàng | dải da dịch về phía đỏ |
| `VIB_SKIN_HALF` | 45° | dải bảo vệ da rộng hơn | hẹp hơn |
| `VIB_SKIN_PROTECT` | 0,8 | da được bảo vệ mạnh hơn (1,0 = da không đổi) | da gần như như mọi màu khác |
| `SAT_POS_GAIN` | 0,5 | saturation dương mạnh hơn (1,0 = ×2 ở +100) | nhẹ hơn |
| `HSL_CENTERS` | đo từ 8 màu | (không chỉnh bằng tay: đo bằng lệnh) | |
| `HSL_HUE_RANGE` | 30° | slider hue dịch xa hơn | dịch ít hơn |
| `HSL_LUM_GAIN` | 0,35 | slider lum sáng, tối mạnh hơn (nhân L) | nhẹ hơn |
| `GRADE_BALANCE_RANGE` | 0,25 | slider balance dịch ranh giới xa hơn | |
| `GRADE_SPREAD` | 0,20 | midtones rộng hơn (shadows và highlights thu hẹp) | midtones hẹp hơn |
| `GRADE_WIDTH_MIN` | 0,05 | ranh giới mềm hơn ở blending 0 | sắc hơn |
| `GRADE_WIDTH_MAX` | 0,25 | ranh giới mềm hơn ở blending 100 | |
| `GRADE_MAX_CHROMA` | 0,06 | bánh sat 100 tô đậm hơn | nhạt hơn |
| `GRADE_LUM_RANGE` | 0,10 | lum của bánh sáng, tối mạnh hơn | |
| `GAMUT_ALPHA` | 0,05 | gamut mapping hy sinh thêm độ sáng cho màu rất sáng/tối | gần "giữ độ sáng, nén chroma" |

Đổi một hằng số: sửa `crates/edp-engine/src/params.rs` (bản CPU và shader dùng chung), build lại, **sinh lại golden** (`make_golden`) và ghi lý do. Chỉ trợ lý đổi, theo nhận xét của bạn.

## 9. Giới hạn và điều chưa kiểm

- Tham số đã được chủ dự án duyệt **trên một ảnh** (`DSC_0995.NEF`, tăng sáng +2 EV) sau lần chỉnh 1; chưa kiểm trên ảnh khác. Dải da 35° ± 45° suy ra từ phân bố hue của ảnh đó (da ở hue 0 đến 30°), nên có thể phải chỉnh lại khi gặp tông da khác.
- Quy ước hue của bánh grading là hue OkLCh; hue trong `docs/specs/themes.md` (ví dụ shadows 340, midtones 30) viết trước khi có engine nên có thể lệch ý đồ.
- Vibrance −100 xóa hẳn màu của các màu ít bão hòa (C ≤ 0,04) và giữ nguyên màu rực: nếu bạn thấy quá gắt, hướng chỉnh là nâng giá trị tối thiểu của hệ số (hiện bằng 0) bằng một hằng số mới.
- Gamut mapping chỉ cho đích sRGB; Display P3, AdobeRGB, ProPhoto và Rec.2020 làm ở phần (d).
- Gói ảnh dẫn chứng thật là ảnh RAW của bạn: [target/review/b2c/README.md](../../target/review/b2c/README.md); ảnh mẫu màu ở trên là ảnh tổng hợp.

## 10. Ảnh dẫn chứng: xem ở đâu để đánh giá từng thông số

| Thông số | Tệp (trong `target/review/b2c/`) | Hàng và cột |
|---|---|---|
| saturation, vibrance (trên ảnh của bạn) | `1_saturation_vibrance.png` | hàng trên saturation, hàng dưới vibrance; cột −100, −50, 0, +50, +100 |
| HSL hue | `2_hsl_hue.png` | 8 hàng theo dải red, orange, yellow, green, aqua, blue, purple, magenta; cột −100, gốc, +100 |
| HSL sat | `3_hsl_sat.png` | như trên |
| HSL lum | `4_hsl_lum.png` | như trên |
| grading | `5_grading.png` | hàng 1 shadows hue 200 sat 60 lum −20; hàng 2 highlights hue 40 sat 50 lum 15; hàng 3 midtones hue 320 sat 40; hàng 4 split tone; cột gốc, nửa mức, đủ mức |
| gamut mapping | `6_gamut_cu_tren_moi_duoi_sat_grid.png` | hàng trên cũ, hàng dưới mới |
| mẫu màu saturation, vibrance, HSL, grading (tổng hợp, số liệu ở các bảng trên) | `mau-mau/sat_mau.png`, `vib_mau.png`, `hsl_mau.png`, `grade_mau.png` | theo mô tả ở từng mục |
