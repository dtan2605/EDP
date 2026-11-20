# Bộ 5 chủ đề tone màu ban đầu — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: **đề xuất chờ chủ dự án duyệt** (DEC-012). Định dạng Theme theo `docs/specs/recipe-theme.md` mục 5; Recipe hợp lệ theo `docs/specs/recipe.schema.json`.

**Cảnh báo trung thực:** các giá trị dưới đây là điểm xuất phát thiết kế từ kinh nghiệm chung về phong cách màu, **chưa được thử trên ảnh thật** và engine chưa tồn tại. Thang slider của dự án này không trùng với Lightroom/Affinity, nên chắc chắn phải chỉnh lại sau khi nhìn ảnh mẫu thật (mục 4). Không coi đây là kết quả cuối.

Cập nhật 2026-11-13 theo GĐ2b (docs/gd2/GD2b-results.md): `themes/<id>/theme.json` là **nguồn chính** của chủ đề từ GĐ2b; các khối JSON dưới đây là bản ban đầu, có thể khác nguồn chính. Ngưỡng `mean_saturation` của `studio-pro` đã đổi `< 0,08` thành `< 0,02`, vì mọi ảnh mẫu (6 ảnh, 0,0026 đến 0,0535) đều thỏa `< 0,08` nên quy tắc không phân biệt được. Chủ dự án chốt 2026-11-13, không chỉnh tham số, `version` các chủ đề giữ 1.

Cập nhật 2026-11-14 theo GĐ2f (docs/gd2/GD2f-results.md): cả 5 chủ đề thêm ba luật tông ở cuối `rules` và tăng `version` lên 2: `lift-deep-shadows` (`luma_p05 < 0,01` thì cộng `tone.shadows` 25), `tame-bright-areas` (`luma_p95 > 0,85` thì cộng `tone.highlights` −25) và `tame-clipping` (`clipped_highlights > 0,02` thì cộng `tone.highlights` −15; `studio-pro` không thêm vì đã có `protect-highlights` giống hệt). Các khối JSON trong tài liệu này không có ba luật đó; nguồn chính là `themes/<id>/theme.json`. Ngưỡng và mức cộng là đề xuất của trợ lý, chủ dự án đã xem biến thể E ở `neutral-muse` (2026-11-14).

Cập nhật 2026-11-14 theo GĐ2g (docs/gd2/GD2g-results.md): cả 5 chủ đề thêm mục `subject` và tăng `version` lên 3. Giá trị đọc từ `themes/<id>/theme.json` hiện tại (nguồn chính, không lấy từ các khối JSON cũ):

| Chủ đề | `min_person_fraction` | `skin_target_luma` | `skin_ev_range` | `background_ev` | `skin_wb` |
|---|---|---|---|---|---|
| `studio-pro` | 0,05 | 0,3 | [0, 1,5] | 0 | `global` |
| `dreamy-muse` | 0,05 | 0,34 | [0, 1,5] | 0 | `skin_only` |
| `neutral-muse` | 0,05 | 0,28 | [0, 1,5] | −0,3 | `skin_only` |
| `elegant` | 0,05 | 0,22 | [0, 1,2] | −0,5 | `skin_only` |
| `warm-film` | 0,05 | 0,26 | [0, 1,5] | −0,2 | `skin_only` |

Cách tính:
- Lớp `auto-skin`: `exposure = clamp(log2(skin_target_luma ÷ skin_luma), thấp, cao)` với `[thấp, cao]` là `skin_ev_range`; bỏ lớp nếu |EV| dưới 0,05. Cận dưới bằng 0 nên không hạ sáng da.
- `skin_wb = skin_only`: giữ `as_shot` toàn ảnh và sửa nhiệt độ riêng cho lớp da (`temp`); `global` giữ cân bằng trắng toàn ảnh như trước.
- Lớp `auto-background`: cộng `background_ev` (EV) cho nền.

Các giá trị (mức đích, `background_ev`, `skin_ev_range`, `skin_wb`, `min_person_fraction` 0,05) là đề xuất của trợ lý, hiệu chỉnh trên ít ảnh. Chủ dự án đã xem bảng so sánh GĐ2g (11 bảng, trái GĐ2f, phải GĐ2g) và nhận xét về `nef` (2026-11-14), rồi chốt "hiện tại đã ổn": **không đổi tham số**; biên bản không chấm từng ảnh khác và không chấm từng chủ đề. Việc hiệu chỉnh lại trên nhiều ảnh hơn nằm trong "Việc còn mở sau GĐ2g" của `docs/gd2/GD2g-results.md`.

## 1. Nguyên tắc thiết kế chung

1. Mỗi chủ đề có **mục đích** và **điều không được làm** rõ ràng.
2. v1 **không dùng LUT**. Phong cách đến từ tone, HSL, color grading và đường cong, để mọi thứ chỉnh được bằng slider và xuất sang .cube sau này. LUT có thể thêm ở phiên bản Theme sau.
3. Phơi sáng do `edp-analyze` chuẩn hóa; chủ đề chỉ cộng độ lệch bằng `normalize.exposure_offset` (EV), không ghi đè `base.exposure`.
4. Da người được bảo vệ: chủ đề dùng quy tắc kẹp `color.hsl.orange.sat` khi ảnh có nhiều da (`skin_fraction`). Từ GĐ2d `skin_fraction` do `edp-mask` tính bằng model phân đoạn người (`docs/gd2/GD2d-results.md`); ngưỡng `0,05` chưa hiệu chỉnh trên ảnh thật.
5. Bộ máy của bạn (5D II, 450D đời cũ) nhiễu nhiều ở ISO cao, nên mỗi chủ đề có khử nhiễu nhẹ; mức khử nhiễu sẽ cần chỉnh theo từng model.

## 2. Năm chủ đề

### 2.1 Studio Professional (`studio-pro`) — Chuyên nghiệp studio

- **Dùng cho:** ảnh sản phẩm thời trang, phụ kiện.
- **Mục đích:** màu sản phẩm đúng và nhất quán, nền sạch, chi tiết vải và chất liệu rõ.
- **Không được làm:** đổi hue của màu sản phẩm; ngả màu chung (không color grading, không HSL).
- **Ghi chú:** đây là chủ đề "trung thực màu". Cân bằng trắng tự động chỉ nên dùng khi ước lượng đủ tin cậy; nếu không thì giữ `as_shot` (`color-pipeline.md` mục 7).

```json
{
  "id": "studio-pro",
  "version": 1,
  "name": { "en": "Studio Professional", "vi": "Chuyên nghiệp studio" },
  "base_recipe": {
    "version": 1,
    "tone": { "contrast": 8, "highlights": -12, "shadows": 12, "whites": 8, "blacks": -4 },
    "color": { "vibrance": 4, "saturation": 0 },
    "detail": { "sharpen": { "amount": 60, "radius": 1.0, "masking": 20 }, "clarity": 8, "denoise": { "luma": 10, "chroma": 20 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.02 }, "then": { "add": { "path": "tone.highlights", "value": -15 } } },
    { "id": "low-saturation-no-boost", "when": { "metric": "mean_saturation", "op": "<", "value": 0.08 }, "then": { "set": { "path": "color.vibrance", "value": 0 } } }
  ]
}
```

### 2.2 Dreamy Muse (`dreamy-muse`) — Thơ mộng

- **Dùng cho:** chân dung, tone tươi nhẹ, cảm giác nàng thơ.
- **Mục đích:** sáng, mềm, da hồng nhẹ, bóng đổ nhẹ nhàng, màu xanh lá dịu.
- **Không được làm:** làm da vàng/ám cam, để đen bị nhạt quá khi ảnh vốn đã sáng, làm mất chi tiết khuôn mặt vì quá mềm.

```json
{
  "id": "dreamy-muse",
  "version": 1,
  "name": { "en": "Dreamy Muse", "vi": "Thơ mộng" },
  "base_recipe": {
    "version": 1,
    "tone": { "contrast": -8, "highlights": -10, "shadows": 20, "whites": 5, "blacks": 12 },
    "color": {
      "vibrance": 10,
      "saturation": -8,
      "hsl": {
        "orange": { "sat": -8, "lum": 8 },
        "yellow": { "hue": -5, "sat": -10, "lum": 4 },
        "green": { "hue": 10, "sat": -18, "lum": 6 },
        "aqua": { "sat": -10 },
        "blue": { "sat": -12, "lum": 4 },
        "magenta": { "sat": 6 }
      },
      "grade": {
        "shadows": { "hue": 340, "sat": 8 },
        "midtones": { "hue": 30, "sat": 4 },
        "highlights": { "hue": 50, "sat": 8 },
        "blending": 60,
        "balance": 10
      }
    },
    "detail": { "sharpen": { "amount": 25, "radius": 1.2, "masking": 40 }, "clarity": -10, "denoise": { "luma": 20, "chroma": 25 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.3, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "dont-lift-blacks-on-bright", "when": { "metric": "mean_luma", "op": ">", "value": 0.55 }, "then": { "set": { "path": "tone.blacks", "value": 4 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -12, "max": 6 } } },
    { "id": "protect-highlights", "when": { "metric": "clipped_highlights", "op": ">", "value": 0.03 }, "then": { "add": { "path": "tone.whites", "value": -10 } } }
  ]
}
```

### 2.3 Neutral Muse (`neutral-muse`) — Thơ neutral

- **Dùng cho:** chân dung cần cảm giác nàng thơ nhưng chất ảnh rõ, nét.
- **Mục đích:** giống Dreamy Muse về cảm xúc nhưng đen không bị nhạt, màu trung tính hơn, độ nét và clarity cao hơn.
- **Cách tôi hiểu yêu cầu:** "Thơ neutral = nàng thơ nhưng rõ ràng, nét". Nếu bạn muốn nghĩa khác (ví dụ trung tính về tông màu hơn nữa), hãy nói để chỉnh.
- **Không được làm:** làm da bị khô, nét quá mức, rõ lỗ chân lông.

```json
{
  "id": "neutral-muse",
  "version": 1,
  "name": { "en": "Neutral Muse", "vi": "Thơ neutral" },
  "base_recipe": {
    "version": 1,
    "tone": { "contrast": 6, "highlights": -10, "shadows": 12, "whites": 6, "blacks": 0 },
    "color": {
      "vibrance": 8,
      "saturation": -4,
      "hsl": {
        "orange": { "sat": -6, "lum": 5 },
        "green": { "sat": -12, "lum": 3 },
        "blue": { "sat": -8 }
      },
      "grade": {
        "shadows": { "hue": 220, "sat": 3 },
        "highlights": { "hue": 50, "sat": 4 },
        "blending": 50,
        "balance": 0
      }
    },
    "detail": { "sharpen": { "amount": 55, "radius": 0.9, "masking": 30 }, "clarity": 8, "denoise": { "luma": 15, "chroma": 25 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.2, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 5 } } },
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "set": { "path": "color.grade.highlights.sat", "value": 0 } } }
  ]
}
```

### 2.4 Elegant (`elegant`) — Thanh lịch, mạnh mẽ

- **Dùng cho:** chân dung, thời trang, ảnh doanh nghiệp cần cảm giác sang và có lực.
- **Mục đích:** tương phản sâu, màu ít bão hòa nhưng giàu, bóng đổ ngả lạnh nhẹ, vùng sáng ấm nhẹ, xanh lá/xanh dương trầm.
- **Không được làm:** làm tối mặt, bệt đen, mất chi tiết vùng tối.

```json
{
  "id": "elegant",
  "version": 1,
  "name": { "en": "Elegant", "vi": "Thanh lịch" },
  "base_recipe": {
    "version": 1,
    "tone": {
      "contrast": 22,
      "highlights": -20,
      "shadows": -5,
      "whites": 0,
      "blacks": -12,
      "curve": { "points": [[0, 0], [0.25, 0.21], [0.5, 0.5], [0.75, 0.79], [1, 1]] }
    },
    "color": {
      "vibrance": 5,
      "saturation": -10,
      "hsl": {
        "red": { "sat": 5, "lum": -5 },
        "orange": { "sat": -5 },
        "green": { "sat": -25, "lum": -10 },
        "aqua": { "sat": -15, "lum": -8 },
        "blue": { "sat": -15, "lum": -15 }
      },
      "grade": {
        "shadows": { "hue": 215, "sat": 10 },
        "highlights": { "hue": 45, "sat": 6 },
        "blending": 50,
        "balance": -10
      }
    },
    "detail": { "sharpen": { "amount": 50, "radius": 1.0, "masking": 30 }, "clarity": 12, "denoise": { "luma": 15, "chroma": 25 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": -0.1, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "recover-crushed-shadows", "when": { "metric": "clipped_shadows", "op": ">", "value": 0.05 }, "then": { "add": { "path": "tone.blacks", "value": 8 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -15, "max": 5 } } }
  ]
}
```

### 2.5 Warm Film (`warm-film`) — chủ đề do trợ lý đề xuất

- **Vì sao chọn:** bốn chủ đề trên phủ chân dung và sản phẩm; còn thiếu phong cách cho ảnh ngoài trời, lifestyle, đời thường (quán cà phê, du lịch, ảnh nhóm). Phong cách phim ấm là nhu cầu phổ biến cho các ảnh này. Bạn có thể thay bằng chủ đề khác.
- **Mục đích:** cảm giác hoài niệm, đen hơi nhạt, vùng sáng ấm, bóng đổ ngả xanh lam nhạt, màu xanh lá ngả vàng.
- **Không được làm:** ám vàng cả da, ngả màu nếu ảnh vốn đã ấm.

```json
{
  "id": "warm-film",
  "version": 1,
  "name": { "en": "Warm Film", "vi": "Phim ấm" },
  "base_recipe": {
    "version": 1,
    "tone": {
      "contrast": 10,
      "highlights": -12,
      "shadows": 8,
      "whites": 0,
      "blacks": 8,
      "curve": { "points": [[0, 0.03], [0.5, 0.5], [1, 0.97]] }
    },
    "color": {
      "vibrance": 0,
      "saturation": -5,
      "hsl": {
        "red": { "hue": -3, "sat": 4 },
        "orange": { "hue": -4, "sat": -4, "lum": 3 },
        "yellow": { "hue": -8, "sat": -6 },
        "green": { "hue": -12, "sat": -18, "lum": -4 },
        "aqua": { "hue": -10, "sat": -12 },
        "blue": { "hue": -5, "sat": -10, "lum": -6 }
      },
      "grade": {
        "shadows": { "hue": 200, "sat": 10 },
        "midtones": { "hue": 35, "sat": 4 },
        "highlights": { "hue": 42, "sat": 12 },
        "blending": 55,
        "balance": 5
      }
    },
    "detail": { "sharpen": { "amount": 35, "radius": 1.1, "masking": 30 }, "clarity": -4, "denoise": { "luma": 10, "chroma": 20 } }
  },
  "normalize": { "exposure": "auto", "exposure_offset": 0.0, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } },
  "rules": [
    { "id": "already-warm", "when": { "metric": "mean_hue_warmth", "op": ">", "value": 0.6 }, "then": { "scale": { "path": "color.grade.highlights.sat", "factor": 0.6 } } },
    { "id": "protect-skin", "when": { "metric": "skin_fraction", "op": ">", "value": 0.05 }, "then": { "clamp": { "path": "color.hsl.orange.sat", "min": -10, "max": 6 } } }
  ]
}
```

## 3. So sánh nhanh

| Chủ đề | Contrast | Đen | Bão hòa | Nét | Cảm giác |
|---|---|---|---|---|---|
| Studio Professional | Trung bình | Chuẩn | Giữ nguyên | Nét | Trung thực, sạch |
| Dreamy Muse | Thấp | Nhạt (mờ nhẹ) | Giảm nhẹ | Mềm | Sáng, mơ |
| Neutral Muse | Thấp đến trung bình | Chuẩn | Giảm nhẹ | Nét | Sáng, rõ |
| Elegant | Cao | Sâu | Giảm | Nét | Sang, mạnh |
| Warm Film | Trung bình | Nhạt (matte) | Giảm | Vừa | Hoài niệm, ấm |

## 4. Cách duyệt (cần bạn tham gia)

1. Chọn **khoảng 20 ảnh mẫu** cho mỗi chủ đề, từ chính máy của bạn: 5D II, 450D, RP, D750, Z30 và ảnh Sony: da sáng và da tối, trong nhà, ngoài trời, ngược sáng, ảnh có nền màu mạnh, ảnh sản phẩm trên nền trắng và nền màu.
2. Khi engine GĐ1/GĐ2 đã chạy được, áp từng chủ đề, so cạnh nhau với ảnh gốc đã chuẩn hóa.
3. Ghi lại với từng chủ đề: điều thích, điều không thích, kiểu ảnh bị hỏng. Điều chỉnh giá trị rồi tăng `version` của Theme.
4. Tiêu chí duyệt (Đề xuất): không có ảnh nào bị biến đổi màu da khó chịu; ảnh sản phẩm ở Studio Professional không bị đổi hue; không có ảnh bị cháy hay đen bệt do chủ đề.

## 5. Hạn chế đã biết

- Chưa có công thức shader chính xác (`color-pipeline.md` mục 5), nên ý nghĩa số của "contrast 22" chỉ chốt khi engine có thật.
- Chưa có metric nhận diện ảnh sản phẩm trên nền trắng; hiện chủ đề Studio Professional áp dụng như nhau cho mọi ảnh. Có thể thêm quy tắc sau khi có dữ liệu.
- Các giá trị `hsl` dùng 8 dải; ảnh có màu sản phẩm nằm giữa hai dải sẽ chịu ảnh hưởng của cả hai.
