# GĐ1d12 — Rim light bám sợi tóc, mẫu Backlight, rào chắn AI: kết quả

Ngày: 2026-11-25. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).** Spec: [2026-11-25-edp-gd1d12-rim-backlight-design.md](../superpowers/specs/2026-11-25-edp-gd1d12-rim-backlight-design.md). Yêu cầu của chủ dự án (nguyên văn): "tôi đang muốn tạo nắng và rim light tóc hoặc body thì ít nhất phải ra được như hình mẫu tôi gửi, tuy nhiên kết quả lại ra là DSC_1796_edp.jpeg", rồi "đồng ý thực hiện từ bước 1 đến 4". Baseline BRD/SRS v0.11 không đổi.

## Chẩn đoán (đọc Recipe lưu revision 40 và xem ảnh xuất)
1. Rim light bị gắn vùng **Nền** (`mask: background`), nên không có viền sáng quanh người; Sunlight chỉ `intensity` 14.
2. Khi chuyển Rim sang vùng Người (bản thử), tóc và mũ bị phủ **sương đục** (cộng ánh sáng cố định vào dải sát mép mặt nạ 256×256, chỗ vốn gần đen chỉ thành xám). Nguyên nhân là giả thuyết của trợ lý, chưa đo riêng; cách sửa đã loại được hiện tượng đó trên ảnh này.

## Đã làm
> **Cập nhật (GĐ1d13, cùng ngày):** mẫu Backlight 4 hiệu ứng bên dưới đã được **làm lại** thành 5 hiệu ứng dùng kiểu `relight` (bản cộng màu làm điểm tối sáng +45,6 bậc); xem [GD1d13-results.md](GD1d13-results.md). `shape.follow`, rào chắn vùng và AI v5 vẫn giữ.

- **`shape.follow` (0…100, mặc định 0)**: "chỉ sáng nơi đã có sáng". `gate = (1 − f) + f·smoothstep(0,01; 0,15; Y)` nhân vào trọng số của hiệu ứng ánh sáng điểm ảnh (rim, halo, linear, radial, flare, uniform); `follow` 0 giống từng bit bản cũ. `edp-core` (kiểu, kẹp, schema), `edp-engine` CPU và WGSL (`fx_color[k].w`).
- **Mẫu Backlight** (một bấm thêm 4 hiệu ứng, một bước Undo): rim (intensity 100, width 15, spread 80, follow 35), halo (35), glow (40), sunlight (35); hướng nguồn sáng mặc định 60° (trên-phải); đã **bỏ Fade** khỏi mẫu vì nó cộng khoảng 80 bậc 8-bit và làm mặt bạc. Mẫu Rim light và Halo thường cũng đổi (Rim: intensity 80, width 15, spread 80, follow 55, feather 20).
- **Rào chắn vùng**: `rim` và `halo` luôn mask `subject` qua mọi đường (giao diện, từ khóa, AI); thẻ hiệu ứng không còn bộ chọn vùng cho hai loại này.
- **Giao diện**: thanh "Lit areas only", ô Backlight trong nhóm Light, từ khóa EN/VI ("backlight", "backlit", "contre-jour", "ngược sáng", "nắng ngược", "ánh sáng ngược").
- **AI v5**: prompt và schema v5 (v1–v4 đóng băng) thêm mẫu `backlight`, câu quy tắc "rim và halo luôn áp lên người", 2 ví dụ; mặc định `EDP_AI_EDIT_PROMPT_VERSION` = **5**; web `effectsFromAi` đổi `backlight` thành mẫu Backlight (hướng theo `from`, độ mạnh theo `amount`).

## Số đo
- **Ảnh `DSC_1796` (một ảnh):** bản veil cũ: tỷ lệ (tăng sáng điểm tối)/(tăng sáng điểm viền sáng) 3,2, viền 4,97 bậc 8-bit; rim `follow` mới: 0,71 (viền 7,05) và 1,04 (viền 9,65): đạt ngưỡng của spec (tỷ lệ ≤ 1,2, viền ≥ 7). Ngưỡng là đề xuất của trợ lý, rút từ ba điểm đo trên chính ảnh này.
- Rust tôi chạy lại độc lập: `edp-core effects` 17 đạt, `edp-engine --lib effects` 6 đạt, `effects_parity` 4 đạt (CPU so GPU NVIDIA, gồm ca rim `follow` 70); `cargo test --workspace` **không** chạy lại cả bộ.
- Web: `tsc` sạch, Vitest 690 đạt (41 tệp).
- Playwright thật (Chrome, RAW thật, `-RawCount 3`): `d12` 3/3; hồi quy Rim, Spotlight, Background blur, Glow, `d10d`, `d8a`, `d6b` đạt; `d10c` **hỏng** lần đầu (xem dưới) rồi đạt sau sửa: lần chạy cuối 8/8 (`d10`, `d10c`, `d10d`, `d12` ×3, `d6b`, `d8a`). **Edge chưa chạy.**
- AI (mô hình thật Qwen3-4B, cùng bộ 40 câu `blind2`, đã bị xem kết quả từ trước nên chỉ là kiểm hồi quy): v4 33/40; v5 lần đầu 35/40; v5 sau siết 34/40. Bộ riêng `ai_ctx_eval_d12.json` 11 câu (do trợ lý viết; 3 câu nắng thường thêm sau khi thấy lỗi): 11/11.
- Lỗi do chính v5 gây ra và đã sửa: mô tả `backlight` nhắc "sun" nên câu "add a warm sunlight from the right" ra `rim` thay vì `sunlight` (làm hỏng `d10c`); đã siết mô tả (chỉ khi nắng ở **sau** người), thêm 3 câu kiểm; hash prompt v5 hiện `0EFCAF83…779B`.

## Giới hạn và việc mở
- Thử trên **một ảnh** và một hướng sáng; hằng số của Backlight chỉnh bằng mắt trên ảnh đó. Rim trên tóc **đen** chỉ là ánh ấm nhẹ ở mép, không bùng sáng như tóc nâu ở ảnh mẫu; mặt nạ Người 256×256 nên viền không bám từng sợi tóc.
- Chưa so với ảnh mẫu bằng số; chủ dự án duyệt bằng mắt.
- Recipe cũ có rim vùng Nền không tự sửa khi tải (chỉ sửa khi người dùng chạm vào hiệu ứng đó hoặc áp lại qua lệnh/AI).
- Bộ đo AI do trợ lý viết; mô hình 4B vẫn sai ở cách diễn đạt lạ (đã nêu ở d11a).
- Backlight chưa có thanh "hướng nguồn sáng" chung cho cả nhóm; chỉnh góc từng hiệu ứng.
- Chưa chạy axe riêng cho ô Backlight (bài axe sẵn có của nhóm Effects đạt).
- `edp-auto` release đã dựng lại sau khi thêm `follow`; wasm đã dựng lại.

## Cách duyệt bằng mắt
Máy chủ thử: `http://127.0.0.1:18195` (dữ liệu `target\review\g1d11\manual`). Mở ảnh có người ở Editor, thẻ **Effects**, bấm **Backlight**; xem tóc và vai bên phải có viền ấm, quầng sáng quanh người, mặt không bạc; đổi thanh "Lit areas only" của Rim; thử thẻ **Ask AI** gõ "tạo nắng và rim light tóc hoặc body". Ảnh so sánh: `target\review\g1d12\compare_b0_rim100_bl3_bl4.jpg` (từ trái: không hiệu ứng, chỉ rim, bản có Fade 10, bản chốt bl4); mã đo `target\review\g1d12\metric.py` và `variants2.py` (mã thăm dò, ném đi; đường dẫn ảnh và mặt nạ viết cứng cho ảnh của chủ dự án).
