# Lệnh câu chữ: bộ từ khóa và quy tắc diễn giải

Phiên bản 0.1 · 2026-11-20 · **Tài liệu do trợ lý đề xuất (SRC-004)**, không phải yêu cầu đã duyệt; yêu cầu đã duyệt là **UC-007, FR-021, FR-022, BR-008, DEC-016, NFR-011** trong SRS. Spec thực thi: `docs/superpowers/specs/2026-11-20-edp-gd1d6c4-text-commands-design.md`. Nguồn dữ liệu của bộ từ khóa (để mở rộng không cần đổi mã): `web/src/editor/commands/lexicon.ts`; bộ diễn giải: `web/src/editor/commands/interpret.ts`.

## 1. Nguyên tắc

- **Cục bộ:** chạy trong trình duyệt, không có yêu cầu mạng, không gửi gì ra ngoài (DEC-016, NFR-011).
- **Không đoán:** câu hoặc mệnh đề không khớp bộ từ khóa thì không cho ra thay đổi nào; hiện câu mẫu (AC-FR-021-02).
- **Không tự áp:** diễn giải chỉ tạo **danh sách đề xuất** (giá trị cũ → mới, sửa được, bỏ chọn được); Recipe đổi **chỉ khi bấm Apply**, là **một bước hoàn tác** (BR-008, FR-022).
- **Giới hạn an toàn:** giá trị mới kẹp vào khoảng của thanh; lệnh lặp lại cộng dồn từ giá trị hiện tại (mỗi lần một bước).
- **Hai ngôn ngữ, có dấu hoặc không dấu:** chuẩn hóa chữ thường, bỏ dấu tiếng Việt (`đ` thành `d`), bỏ dấu câu; cả hai ngôn ngữ nhận bất kể ngôn ngữ giao diện (DEC-009).

## 2. Cấu trúc câu

Câu được tách thành **mệnh đề** ở dấu phẩy, chấm phẩy, chấm và các từ nối `và`, `and`, `rồi`, `then`, `nhưng`, `but`, `đồng thời`, `also`, `plus`. Mỗi mệnh đề có: **vùng** (tùy chọn), **thuộc tính hoặc màu**, **chiều**, **mức độ** (tùy chọn, áp cho cả mệnh đề). Mệnh đề không nêu vùng thì **kế thừa vùng của mệnh đề trước** (nếu có), ngược lại là **toàn ảnh**.

## 3. Vùng

| Vùng | Từ khóa (chuẩn hóa) |
|---|---|
| Skin (Da) | da, skin, face, khuôn mặt |
| Background (Nền) | nền, hậu cảnh, background, backdrop, bầu trời, trời, sky |
| Person (Người) | người, chủ thể, subject, person, people |
| Toàn ảnh | cả ảnh, toàn ảnh, toàn bộ ảnh, whole photo/image/picture, overall, the photo/image/picture; gợi ý yếu: ảnh, photo, image, picture (chỉ khi mệnh đề không nêu vùng khác) |

Vùng AI (Da, Nền, Người) cần mặt nạ (tải lười) và có người trong ảnh; ảnh không có người thì dòng đề xuất bị khóa kèm gợi ý vẽ vùng mới.

## 4. Thuộc tính và chiều

| Thanh | Tăng (+) | Giảm (−) | Bước cơ bản |
|---|---|---|---|
| Exposure | sáng hơn, tăng sáng, làm sáng, tối quá, brighter, brighten, lighter, too dark, … | tối hơn, giảm sáng, làm tối, sáng quá, darker, darken, too bright, … | ±0,3 EV |
| Warmth (vùng: `temp`; toàn ảnh: Kelvin) | ấm hơn, lạnh quá, warmer, warm up, too cold, … | lạnh hơn, mát hơn, ấm quá, cooler, cool down, too warm, … | ±15 (vùng); ±400 K (toàn ảnh) |
| Saturation | bão hòa hơn, tăng bão hòa, đậm hơn, nhạt quá, more saturated, saturate, too pale, … | ít/bớt/giảm bão hòa, nhạt hơn, đậm quá, less saturated, desaturate, too saturated, … | ±20 |
| Vibrance | rực hơn, sống động hơn, more vibrant, … | ít/bớt/giảm độ rực, rực quá, less vibrant, … | ±20 |
| Contrast (chỉ toàn ảnh) | tương phản hơn, tăng tương phản, more contrast, too flat, … | ít/bớt/giảm tương phản, tương phản quá, less contrast, too contrasty, … | ±15 |
| Highlights, Shadows (chỉ toàn ảnh) | tăng vùng sáng/tối, lift shadows, raise highlights, … | giảm vùng sáng/tối, dịu vùng sáng, lower highlights, … | ±20 |

Contrast, Highlights, Shadows **theo vùng** chưa hỗ trợ (engine chưa có, GĐ1d6c3c2): dòng đề xuất bị khóa kèm lý do.

## 5. Màu → dải HSL

Mẫu: **"\<vùng\> \<màu\> quá"**, **"too \<màu\>"**, **"bớt/less \<màu\>"** giảm bão hòa các dải gần màu đó; **"\<màu\> hơn"**, **"more \<màu\>"** tăng. Mỗi dải bước ±25 (Saturation của dải).

| Màu (từ khóa) | Dải bị tác động |
|---|---|
| đỏ, red | Red, Orange |
| cam, orange | Orange, Red |
| vàng, yellow | Yellow, Orange |
| xanh lá, green | Green |
| xanh ngọc, aqua, teal, cyan | Aqua |
| xanh dương, xanh, blue | Blue |
| tím, purple, violet | Purple, Magenta |
| hồng, magenta, pink | Magenta, Red |

Ví dụ: **"da đỏ quá"** → Skin: Red saturation −25 và Orange saturation −25 (AC-FR-021-01). Màu không kèm vùng áp cho **toàn ảnh** (HSL toàn cục).

## 6. Mức độ

| Mức | Từ khóa | Hệ số |
|---|---|---|
| nhẹ | hơi, một chút, chút, slightly, a bit, a little, a touch, somewhat | ×0,5 |
| thường | (không có) | ×1 |
| mạnh | rất, nhiều, khá nhiều, mạnh, much, very, a lot, way, significantly | ×2 |

## 6a. Hiệu ứng ánh sáng (GĐ1d10 Task 6)

Mệnh đề có cụm mẫu hiệu ứng là **mệnh đề hiệu ứng** (không đi qua các thanh ở mục 4 và 5). Kết quả là đề xuất thêm, chỉnh hoặc bỏ mục trong `Recipe.effects`; chỉ áp khi bấm Apply, là một bước hoàn tác. Spec: `docs/superpowers/specs/2026-11-24-edp-gd1d10-light-effects-design.md` mục 6.

| Mẫu | Từ khóa (chuẩn hóa) |
|---|---|
| Rim light | rim light, viền sáng, ánh sáng viền (luôn áp lên Người, GĐ1d12) |
| Backlight (GĐ1d12, GĐ1d13: nhóm năm hiệu ứng) | backlight, backlit, back light, contre-jour, ngược sáng, nắng ngược, ánh sáng ngược |
| Halo | halo, hào quang, quầng sáng, glow |
| Sunlight (GĐ1d13, nhóm ba hiệu ứng) | sunlight, sun light, sunshine, ánh nắng, nắng, nắng ấm, nắng chiếu, sun |
| Leaf light (GĐ1d14, nhóm hai hiệu ứng dapple) | nắng xuyên lá, nắng qua tán lá, bóng lá, ánh nắng lá, dappled, dapple, leaf light, foliage light, sun through leaves, sun through the leaves |
| Window light (GĐ1d14, nhóm hai hiệu ứng window) | nắng cửa sổ, nắng xuyên cửa sổ, ánh sáng cửa sổ, ánh nắng cửa sổ, window light, sun through the window, sun through window |
| Light shafts (GĐ1d14, một hiệu ứng shafts) | tia nắng, tia sáng, tia nắng xuyên, god rays, godrays, light shafts, sunbeams, sun beams, light beams, light rays, rays, tia (thay cho mẫu Light rays cũ, mẫu này không còn được từ khóa gọi) |

Cụm dài thắng cụm ngắn: "nắng xuyên lá" là Leaf light, không phải Sunlight; "thêm ánh nắng" vẫn là Sunlight. Nhóm Leaf, Window, Light shafts có nút hướng (8 hướng) và thanh cường độ cả nhóm như Sunlight; Leaf và Window đổi góc của hoa văn, Light shafts đổi điểm (x, y) (spec GĐ1d14 mục 3–4).
| Spotlight | spotlight, đèn rọi, đèn pha |
| Light leak | light leak, rò sáng, lọt sáng |
| Lens flare | lens flare, lóa, chói, flare |
| Vignette | vignette, tối góc, viền tối |
| Fade | fade, mờ phim, phai màu, matte |
| Color gradient | gradient, chuyển màu |
| Grain | grain, hạt phim, nhiễu hạt, hạt |

- **Động từ:** thêm, add, bật, turn on, apply, áp dụng → thêm; bỏ, xóa, tắt, remove, delete, disable, turn off → xóa (phải có hiệu ứng cùng mẫu, tên khớp tên mẫu); mạnh hơn, stronger, more, tăng, thêm nữa → cường độ +20; yếu hơn, nhẹ hơn, softer, less, giảm, bớt → cường độ −20.
- **Có sẵn cùng mẫu:** "thêm" không thêm trùng mà tăng cường độ +20 (đề xuất kiểu chỉnh). Không có sẵn: "mạnh hơn" hoặc "yếu hơn" thêm mẫu với cường độ mẫu ±20; bỏ mà không có thì không hiểu.
- **Nhẹ:** "nhẹ", "slight", "subtle", "gentle" khi thêm mới dùng cường độ bằng một nửa mẫu.
- **Màu:** ấm/warm → hue 35, sat 55; lạnh/cool/cold → 210, 40; vàng/yellow → 50, 70; cam/orange → 25, 80; hồng/pink → 330, 45; xanh dương/xanh/blue → 215, 60; xanh lá/green → 120, 45; đỏ/red → 0, 75; tím/purple → 280, 50. "mặt" không là từ màu (trùng "mặt" của khuôn mặt).
- **Hướng:** từ bên trái, from left → góc 270 (và x 10 với radial, flare); từ bên phải, from right → 90 (x 90); từ trên, from above/top → 0 (y 10); từ dưới, from below/bottom → 180 (y 90); góc trên bên phải, top right → 45 (x 85, y 15); góc trên bên trái → 315 (x 15, y 15); góc dưới bên phải → 135 (x 85, y 85); góc dưới bên trái → 225 (x 15, y 85). Góc áp cho rim, halo, linear; x, y cho radial, flare.
- **Vùng:** trên da, trên nền, trên người, trên quần áo (và các từ vùng ở mục 3): đặt vùng giới hạn của hiệu ứng; "ca anh" hay "toàn ảnh" bỏ vùng.
- **Khóa:** Rim light, Halo, và mọi hiệu ứng có vùng AI bị khóa khi ảnh không có người (lý do giống lệnh vùng). Đủ 12 hiệu ứng thì thêm mới bị khóa.
- **Backlight (GĐ1d12, làm lại GĐ1d13):** một mệnh đề thêm cả nhóm năm hiệu ứng (rim, rim sheen, halo, radial sun, glow; spec GĐ1d13 mục 4), góc từ cụm hướng (mặc định 60), điểm mặt trời theo hướng. Đã có nhóm thì "thêm", "mạnh hơn" tăng cả nhóm +20; "yếu hơn" giảm −20; "nhẹ" khi thêm dùng hệ số 0,5; "bỏ ngược sáng" xóa cả nhóm (nhận ra theo tên bắt đầu "Backlight "). Màu trong câu bị bỏ qua. Chưa có nhóm thì "mạnh hơn" và "yếu hơn" thêm nhóm với hệ số 1,3 và 0,6. Đủ chỗ cho cả nhóm (12) thì không thêm gì.
- **Sunlight (GĐ1d13):** một mệnh đề thêm nhóm ba hiệu ứng (chiếu sáng `radial` kiểu `relight`, bóng `radial` đảo kiểu `multiply`, glow `add`; spec GĐ1d13 mục 4), đặt điểm mặt trời theo hướng trong câu (mặc định top_right: x 88, y 0; bảng hướng ở mục 4 của spec). Không cần người. Đã có nhóm (tên bắt đầu "Sunlight ") thì "thêm" hay "mạnh hơn" tăng cả nhóm +20; "yếu hơn" giảm −20; "bỏ ánh nắng" xóa cả nhóm. Mẫu đơn `sunlight` cũ vẫn đọc được trong Recipe nhưng các lệnh câu chữ không nhận diện nó (chỉ nhận nhóm).
- **Chiếu sáng `relight` (GĐ1d13):** kiểu hòa trộn mới, nhân sáng lên bề mặt; Golden hour và Spotlight dùng `relight` từ GĐ1d13 (Backlight làm lại bằng `relight`, năm hiệu ứng: rim, sheen, halo, sun, glow).
- **Rim và Halo luôn áp lên Người (GĐ1d12):** "rim light ở nền" vẫn ra Rim light nhưng vùng là Người; không có đảo vùng.
- **Ví dụ:** "thêm hào quang ấm từ bên phải" → Halo, màu ấm, góc 90, cường độ 30. "bỏ ánh nắng" → xóa Sunlight có sẵn. "tối góc nhẹ" → Vignette, cường độ 25. "đèn rọi lên mặt" → Spotlight (chưa đặt vùng Da; từ "mặt" không là vùng).
- **Giới hạn:** từ khóa hữu hạn; chỉ nhận tên mẫu đã đặt khi khớp tên (đổi tên thì thêm trùng); bộ đề xuất không có chế độ AI (d10c).

## 6b. Vùng Quần áo (GĐ1d9a)

Cụm vùng `clothes` (đã chuẩn hóa không dấu): `ao`, `quan ao`, `trang phuc`, `clothes`, `clothing`, `shirt`, `outfit`, `garment`, `dress`. Ví dụ: "áo sáng hơn", "make the shirt brighter" → vùng Quần áo, Exposure +. Chế độ AI (d8a) chưa nhận vùng này.

**Vùng Tóc (GĐ1d9b) đã gỡ (GĐ1d10):** không còn cụm `hair`; các từ "tóc", "hair" không còn được nhận là vùng.

## 7. Câu mẫu (hiện khi không hiểu)

Tiếng Anh: "skin looks too red", "make the background brighter", "less saturated", "warmer", "more contrast and a bit cooler". Tiếng Việt: "da đỏ quá", "nền sáng hơn", "bớt bão hòa", "ấm hơn", "tăng tương phản và lạnh hơn một chút".

## 8. Giới hạn đã biết

Bộ từ khóa **hữu hạn** (RISK-009): nhiều cách nói tự nhiên không hiểu; không nhận lỗi chính tả, viết tắt, thổ ngữ; không có hội thoại nhiều lượt ("thêm nữa"); không có lệnh về xuất, chủ đề hay lưu. Bước cơ bản, từ đồng nghĩa và ánh xạ màu → dải là đề xuất của trợ lý, chưa kiểm với người dùng thật.
