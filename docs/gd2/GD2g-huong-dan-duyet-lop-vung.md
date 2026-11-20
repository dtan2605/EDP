# GĐ2g — Hướng dẫn duyệt bằng mắt: lớp vùng tự động cho da và nền (tiêu chí 9)

Dành cho chủ dự án. GĐ2g cho hệ thống chỉnh **riêng vùng da và vùng nền** khi ảnh có người, ngoài phần chỉnh toàn ảnh của GĐ2f (spec: `docs/superpowers/specs/2026-11-14-edp-gd2g-subject-layers-design.md`):
- **Lớp da:** nâng độ sáng da lên mức đích của chủ đề (chỉ nâng, không hạ da); với chủ đề `skin_only` thì cân bằng trắng toàn ảnh giữ như lúc chụp và phần "bỏ ám ấm" chỉ áp cho da (da trắng hơn, nền giữ tông nắng).
- **Lớp nền:** hạ nhẹ độ sáng phần không phải người (mức theo chủ đề) để người nổi hơn.

**Controller (tôi) không mở ảnh; chỉ đọc số.** Bạn là người duyệt bằng mắt. Ảnh gọi bằng mã `xNN` (ánh xạ ở `target\review\g2d\ext\mapping.csv`), hoặc `nef`, `arw`.

## 1. Bạn cần quyết gì

1. **`nef`** (da đen, ảnh tối): da đã sáng hơn chưa? Nền có bị tối quá không?
2. **`x07`** (muốn da trắng, nền giữ tông vàng nắng): da có trắng hơn và nền có còn tông nắng không?
3. **`x30`** (muốn người sáng hơn, nền tối đi): người có nổi hơn nền chưa?
4. **`x13`, `x28`, `x32`** (bạn đã khen ở GĐ2f): không bị xấu đi chứ?
5. **Ảnh đối chiếu** (`x08`, `x01`, `arw`, `x04`): lớp vùng có làm xấu không (da sáng quá, viền sáng quanh người, nền tối quá)?
6. **`x22`:** ảnh gần như không có người (người chiếm 3,3%), **không** được thêm lớp; hai bên trái và phải phải giống nhau.
7. **Chủ đề nào cần chỉnh?** Mức đích sáng da, mức hạ nền và cân bằng trắng của từng chủ đề là đề xuất của tôi; nêu chủ đề và ảnh có vấn đề.
8. Chốt: duyệt như hiện tại, hoặc nêu cách chỉnh.

## 2. Nên xem tệp nào

Thư mục `E:\Project\EDP\target\review\g2g\sheets`, **11 tệp** `<mã>_so_sanh.jpg`. Mỗi tệp có **5 hàng** (mỗi hàng một chủ đề: `studio-pro`, `dreamy-muse`, `neutral-muse`, `elegant`, `warm-film`); trong mỗi hàng, **trái là CŨ (GĐ2f, không lớp vùng)**, **phải là MỚI (GĐ2g)**, có nhãn.

Ảnh đơn từng chủ đề (cạnh dài 1000 px): `target\review\g2g\cmp\<mã>_<chủ đề>_cu.jpg` và `_moi.jpg`. **Mặt nạ da (trái) và mặt nạ người (phải), đen trắng:** `target\review\g2g\cmp\<mã>_mask.jpg` (xem mặt nạ có bắt đúng người, tóc, da không; chỗ trắng là vùng được coi là da hoặc người).

| Nhóm | Mã |
|---|---|
| Ảnh bạn nêu ở GĐ2f | `nef`, `x07`, `x30` |
| Ảnh bạn đã khen | `x13`, `x28`, `x32` |
| Ảnh đối chiếu | `x08`, `x01`, `arw`, `x04` |
| Ảnh không nên có lớp | `x22` |

## 3. Số đo của controller (`neutral-muse`; số của lần chạy thử, lần chạy chính thức xác nhận lại)

Lớp được thêm khi diện tích người từ 5% trở lên. `skin_luma` là độ sáng da đo được (mức đích của `neutral-muse` là 0,28; EV lớp da = log2(đích ÷ đo), kẹp trong [0; 1,5]).

| Ảnh | Diện tích người | `skin_luma` | EV lớp da | `temp` lớp da | EV lớp nền |
|---|---|---|---|---|---|
| `nef` | 0,388 | 0,171 | +0,71 | −10,6 | −0,30 |
| `x07` | 0,405 | 0,412 | không (da đã sáng) | −73,0 (làm lạnh da) | −0,30 |
| `x30` | 0,127 | 0,201 | +0,48 | −46,6 | −0,30 |
| `x13` | 0,383 | 0,081 | +1,50 (kẹp ở mức tối đa) | không | −0,30 |
| `x28` | 0,095 | 0,505 | không | −20,1 | −0,30 |
| `x32` | 0,350 | 0,132 | +1,08 | không | −0,30 |
| `x08` | 0,734 | 0,176 | +0,67 | không | −0,30 |
| `x01` | 0,342 | 0,118 | +1,25 | −11,8 | −0,30 |
| `x04` | 0,099 | 0,435 | không | −20,2 | −0,30 |
| `arw` | 0,282 | 0,424 | không | −9,3 | −0,30 |
| `x22` | 0,033 | — | — | — | — (không thêm lớp) |

**Khác nhau theo chủ đề (đề xuất):** mức đích sáng da `elegant` 0,22 (tối, kín), `dreamy-muse` 0,34 (sáng, nhẹ), `warm-film` 0,26, `studio-pro` 0,30; hạ nền `elegant` −0,5, `warm-film` −0,2, `neutral-muse` −0,3, `dreamy-muse` và `studio-pro` 0 (không hạ nền); cân bằng trắng cho da (`skin_only`) ở mọi chủ đề trừ `studio-pro` (nền trắng cần được trung hòa nên giữ `global`).

**Kiểm chứng tôi đã làm trên bản thử:** GPU khớp tham chiếu CPU trên 3 backend (ΔE2000 tối đa 0,109; lệch 8-bit 1); render theo tile giống từng bit; `skin_luma` và `person_fraction` khớp tham chiếu numpy độc lập.

## 4. Những giới hạn cần biết khi xem

- **Mặt nạ thô** (lưới 256 × 256 phóng lên): có thể có viền sáng hoặc tối quanh người, tóc, ngón tay; bạn nhận xét mức độ ở ảnh thật.
- **`x30`:** model thấy người nhưng da rất ít (0,25%); lớp da nhỏ, lớp nền là lớp chính.
- **`x07`, `x28`, `x04`, `arw`:** da đã sáng hơn mức đích nên lớp da chỉ chỉnh nhiệt độ (làm lạnh da), không nâng sáng.
- Model da chưa được đo công bằng theo tông da (da đen có thể được nhận kém).
- Mức đích sáng da đo **trước** vùng tông (contrast, highlights...), nên độ sáng da cuối khác con số đích; chỉ là điểm khởi đầu theo mắt.
- `skin_only` chưa sửa tint; cân bằng trắng toàn ảnh bị tắt cho phần nền nên nền giữ nguyên ám của cảnh.
- `x04` (cháy sáng) **không** thuộc GĐ2g.
- Chrome và Edge chưa chạy lại cho shader mới (chỉ kiểm trên 3 backend native).
- Không có đáp án đúng về thẩm mỹ; chỉ bạn xem ảnh.

## 5. Tiêu chí duyệt (đề xuất, spec mục 7 tiêu chí 9)

1. `nef` da sáng hơn rõ; `x07` da trắng hơn và nền giữ tông nắng; `x30` người nổi hơn nền.
2. Ảnh bạn đã khen (`x13`, `x28`, `x32`) và ảnh đối chiếu không xấu đi một cách rõ ràng.
3. `x22` không đổi.
4. Mỗi chủ đề không xấu đi rõ ràng; chủ đề nào cần chỉnh thì bạn nêu.

## 6. Tôi làm gì theo kết quả

| Bạn báo | Việc tôi làm |
|---|---|
| Duyệt như hiện tại | ghi kết quả (PASS, có điều kiện khai báo nếu chỉ nhận xét chung), cập nhật tài liệu (`recipe-theme.md`, `themes.md`, `mask-ai.md`), đóng GĐ2g |
| Một chủ đề hay một ảnh cần chỉnh (da sáng quá, nền tối quá, ...) | chỉnh `themes/<id>/theme.json` (mức đích, hạ nền, khoảng EV, `skin_wb`; tăng `version`), chạy lại bảng so sánh và trình lại |
| Viền sáng hoặc tối quanh người rõ | mở việc làm mịn mép mặt nạ (guided filter; spec mục 8) và xem lại phạm vi |
| `x30` vẫn không ra ý | thảo luận hướng khác (ví dụ cọ ở GĐ3) |
