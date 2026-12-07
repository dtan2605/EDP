# GĐ1d13 — Ánh sáng "thật": chiếu sáng nhân lên bề mặt, Sunlight có chi tiết: kết quả

Ngày: 2026-11-25. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).** Spec: [2026-11-25-edp-gd1d13-real-light-design.md](../superpowers/specs/2026-11-25-edp-gd1d13-real-light-design.md). Yêu cầu của chủ dự án (nguyên văn): "các effect tôi thấy chỉ đơn giản là bạn thêm màu vào thôi, nó không thật sự là một effect ánh nắng và các effect khác cũng không tạo được cảm giác thật, hoặc khi nhập prompt AI thì hệ thống cũng chỉ đơn giản là nếu tôi bảo thêm ánh nắng thì chỉ là thêm một lớp sun light thôi chứ không thêm các chi tiết trong sun light có gì". Baseline BRD/SRS v0.11 không đổi.

## Chẩn đoán (đúng như chủ dự án nhận xét)
Các kiểu hòa trộn cũ (`add`, `screen`, `normal`, `multiply`) đều **thêm một màu** lên ảnh; `add` còn làm xám bóng và da đen. Nắng thật nhân lên **bề mặt** (phản xạ × chiếu sáng): vùng đã có nắng sáng và ấm hơn, vùng bóng gần như không đổi, phía xa mặt trời hơi tối. Mẫu Sunlight cũ chỉ là một dải màu `add`. Số đo: Backlight cũ (cộng màu) làm điểm tối trong vùng Người sáng lên **+45,6 bậc 8-bit** (ảnh bạc).

## Đã làm
- **Kiểu hòa trộn `relight`**: `rgb_i ← rgb_i·(1 + aw·1,0·c_i)`, dùng chung `shape.follow`; đen giữ đen. `edp-core` (enum, schema), `edp-engine` CPU và WGSL (`kind` 4, hạt đổi thành 5).
- **Mẫu Sunlight có chi tiết** (một bấm, 3 hiệu ứng, một Undo): "light" (`radial` `relight` quanh điểm mặt trời), "shade" (`radial` `multiply` đảo, phía xa tối và lạnh nhẹ), "glow" (bloom từ điểm sáng). Không đưa sương và tia sáng vào mẫu vì thử thấy bạc và phẳng.
- **Mẫu Backlight làm lại** (5 hiệu ứng): rim `relight`, "sheen" (ánh bóng mép tóc đen, `add` nhẹ có `follow`), halo `relight`, sun `relight`, glow.
- **Điều khiển nhóm** (`LookControls`): 8 nút la bàn chọn hướng mặt trời và thanh Strength 40…160% cho nhóm Sunlight/Backlight, mỗi thay đổi một bước Undo.
- **Golden hour và Spotlight** đổi sang `relight` (chưa thử riêng trên ảnh; đề xuất của spec).
- **AI và lệnh câu chữ:** "thêm ánh nắng", "sunlight", "nắng" thêm **cả nhóm Sunlight** (hướng theo `from`, độ mạnh theo `amount`); "ngược sáng" thêm Backlight; "mạnh hơn/yếu hơn/bỏ" thao tác cả nhóm. Prompt AI v5 giữ nguyên (mô hình vẫn chỉ trả `sunlight` hoặc `backlight`; chi tiết do hệ thống dựng).

## Số đo (một ảnh `DSC_1796`, engine thật)
| mẫu | điểm tối trong người | điểm sáng gần mặt trời | điểm sáng xa mặt trời |
|---|---|---|---|
| Sunlight (đủ 3, glow 30) | +1,63 | +18,58 | −10,40 |
| chỉ hiệu ứng light | +1,69 | +18,87 | +0,15 |
| thêm sương và tia sáng (không dùng) | +24,63 | +24,71 | −7,37 |

Tiêu chí 2 của spec (tối ≤ 2, gần ≥ 8, xa không sáng lên) đạt cho Sunlight. Backlight (metric: điểm tối bị sáng lên / viền sáng): bản cũ 45,55 / 17,29; bản mới 12,65 / 22,08 (ngưỡng đề xuất của trợ lý: tối ≤ 15, viền ≥ 8). Ảnh so sánh: `target\review\g1d13\compare_*.jpg`; mã thăm dò `variants3.py`, `metric.py`, `metric2.py`, `sun_proto.py` cùng thư mục (mã ném đi).
Kiểm tra: Rust (tôi chạy lại độc lập) `edp-core` 18, `edp-engine --lib effects` 7, `effects_parity` 4 (CPU so GPU, gồm ca `relight`); `tsc` sạch; Vitest 711 đạt (42 tệp); Playwright thật (Chrome, RAW thật): 13/13 (`d10` ×6, `d10c`, `d10d`, `d12` ×3, `d6b`, `d8a`); Edge chưa chạy; `cargo test --workspace` không chạy lại cả bộ.

## Giới hạn và việc mở
- Thử trên **một ảnh**, một hướng sáng; Golden hour và Spotlight (relight) chưa thử ảnh riêng.
- `relight` không làm sáng điểm đen (nên Backlight có sheen `add` nhẹ ở mép tóc đen); rim trên tóc đen vẫn chỉ là ánh bóng.
- **Chưa có:** tia nắng (god rays) và sương nhìn thật (bản thử bị bạc), ánh nắng xuyên tán lá (dappled light), flare theo mặt trời; các mẫu còn lại (Light leak, Lens flare, Halo thường, Moody...) chưa rà "thật" hơn; mặt nạ Người thô.
- Mẫu đơn `sunlight` (một hiệu ứng) trong Recipe cũ vẫn đọc được nhưng lệnh và AI chỉ nhận nhóm "Sunlight ".
- Thanh Strength luôn bắt đầu từ 100 mỗi lần mở thẻ (hệ số tương đối); `LookControls` chưa có Vitest riêng (kiểm qua e2e).
- Bộ đo AI không đổi từ GĐ1d12; chưa đo lại bộ `blind2` sau thay đổi này (prompt không đổi).

## Cách duyệt bằng mắt
Máy chủ thử `http://127.0.0.1:18195`. Mở ảnh ngoài trời ở Editor, thẻ **Effects**: bấm **Sunlight** (xem vùng đã có nắng ấm lên, phía xa tối nhẹ, bloom ở chỗ sáng), thử 8 nút hướng và thanh Strength; bấm **Backlight**; thẻ **Ask AI** gõ "thêm ánh nắng" và "ngược sáng rim light tóc". Nếu vẫn "chưa thật", cho tôi biết bạn muốn thứ gì (tia nắng, nắng xuyên lá, sương mù, lens flare) để làm tiếp theo từng loại.
