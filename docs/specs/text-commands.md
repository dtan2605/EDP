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

## 7. Câu mẫu (hiện khi không hiểu)

Tiếng Anh: "skin looks too red", "make the background brighter", "less saturated", "warmer", "more contrast and a bit cooler". Tiếng Việt: "da đỏ quá", "nền sáng hơn", "bớt bão hòa", "ấm hơn", "tăng tương phản và lạnh hơn một chút".

## 8. Giới hạn đã biết

Bộ từ khóa **hữu hạn** (RISK-009): nhiều cách nói tự nhiên không hiểu; không nhận lỗi chính tả, viết tắt, thổ ngữ; không có hội thoại nhiều lượt ("thêm nữa"); không có lệnh về xuất, chủ đề hay lưu. Bước cơ bản, từ đồng nghĩa và ánh xạ màu → dải là đề xuất của trợ lý, chưa kiểm với người dùng thật.
