# GĐ1d14 — Tia nắng, nắng xuyên lá, nắng xuyên cửa sổ: thiết kế

Ngày: 2026-11-25. Nguồn: chủ dự án trả lời câu hỏi cuối GĐ1d13 (nguyên văn): "tia nắng, nắng xuyên lá và nắng xuyên cửa sổ". Thực thi theo chỉ dẫn tự chủ 2026-11-20. Baseline BRD/SRS v0.11 không đổi.

## 1. Cách làm

Ba hiệu ứng là **hoa văn ánh sáng**, không phải màu thêm vào: mảng sáng và tối do tán lá hay khung cửa cắt (`dapple`, `window`), và các vệt sáng tỏa ra từ mặt trời (`shafts`). Mỗi cái là một **hình dạng** mới của hiệu ứng (như `rim`, `radial`): `edp_core::mask_resolve` dựng mặt nạ [0,1] trên lưới cố định 1024, engine trộn bằng kiểu hòa trộn hiện có (`relight` cho mảng sáng bám bề mặt, `multiply` đảo cho phần bóng, `add` cho tia sáng trong không khí). Engine CPU và WGSL **không đổi** (mặt nạ là texture, như mọi hình dạng khác); CPU xem trước ở máy chủ và WASM dùng cùng mã. Mặt nạ chỉ dùng `+ − × /`, so sánh, `sqrt`, `floor` và hàm băm số nguyên 32-bit để tất định giữa native và WASM.

**Bản tham chiếu chuẩn: `tools/effects/gobo_reference.py` (numpy float64).** Công thức nằm ở đó (nguồn sự thật); Rust phải khớp, lệch tối đa ≤ 1e-5 trên 9 ca của `CASES` (sinh `target/review/g1d14/gobo_ref.json`). Số hạng và hằng trong đó chọn bằng thử trên ảnh `DSC_1796` (2026-11-25, `scratchpad/gobo_proto.py`, `gobo2.py`, `gobo3.py`, ảnh `target/review/g1d14/`), đều là **đề xuất của trợ lý**. Điểm nhìn thấy ở thử nghiệm: hoa văn lá và cửa sổ đạt cảm giác thật khi dùng `relight` cộng với `multiply` đảo; tia nắng kiểu `add` màu vàng cam đặc trông như sơn, còn kiểu trắng ngà nhạt (sat 0,15 đến 0,28), vệt ít và rộng thì giống tia nắng xuyên tán cây; `relight` cho tia nắng gần như vô hình trên tán lá tối.

## 2. Mô hình dữ liệu

`Effect.type` thêm `shafts`, `dapple`, `window` (không phải kiểu không gian; hiệu ứng điểm ảnh như `radial`). `Shape` (các trường đều tùy chọn, `filled(kind)` điền mặc định theo loại, kẹp 0…100 trừ khi ghi khác) thêm: `density`, `seed` (số nguyên 0…100, làm tròn khi dùng), `height`, `columns` (1…8), `rows` (1…8), `bars`. Trường sẵn có dùng lại: `x`, `y`, `length`, `size`, `softness`, `angle` (0…360), `reach`, `width`, `invert`. Trường thừa bị bỏ qua. Mặc định:

| `type` | mặc định |
|---|---|
| `shafts` | x 88, y 0, length 95, size 30, softness 70, density 28, seed 5 |
| `dapple` | size 18, density 55, softness 30, angle 60, reach 80, seed 3 |
| `window` | x 55, y 42, width 62, height 68, columns 2, rows 3, bars 22, angle 60, softness 30 |

`invert` (cả ba loại): mặt nạ cuối `1 − m`. Hiệu ứng không dùng mặt nạ Người; `mask` giới hạn vùng, `follow`, `opacity`, `intensity`, `blend`, `color` hoạt động như mọi hiệu ứng. Mặt nạ cuối là `m · mặt nạ vùng giới hạn`, khóa `layer:fx-<id>` như hiện có.

## 3. Mẫu dựng sẵn (một bấm thêm nhiều hiệu ứng, một bước Undo; hướng chọn được)

| mẫu | hiệu ứng | `blend` | màu | `intensity` | `follow` | ghi chú |
|---|---|---|---|---|---|---|
| **Leaf light** (nắng xuyên lá) | `dapple` "Leaf light" | `relight` | 32/70/100 | 100 | 50 | |
| | `dapple` "Leaf shade" | `multiply` | 220/20/85 | 45 | 0 | cùng shape, `invert` true |
| **Window light** (nắng xuyên cửa sổ) | `window` "Window light" | `relight` | 32/70/100 | 100 | 40 | |
| | `window` "Window shade" | `multiply` | 220/20/85 | 40 | 0 | cùng shape, `invert` true |
| **Light shafts** (tia nắng) | `shafts` "Light shafts" | `add` | 42/28/100 | 90 | 0 | mặc định size 30, softness 70, density 28 |

Hướng: Leaf light và Window light lấy `angle` A theo `from` (bảng góc hiện dùng, mặc định 60); `Light shafts` lấy `x, y` theo bảng điểm mặt trời của GĐ1d13 (`sunPoint`). Nhóm có nút hướng và thanh Strength như Sunlight (tiền tố tên "Leaf ", "Window ", "Light shafts"). **Mẫu `rays` cũ (không gian, dịch ảnh) giữ nguyên nhưng không còn được từ khóa "tia nắng" gọi.**

**Giá trị chốt sau thử bằng engine thật trên `DSC_1796` (2026-11-25, `target/review/g1d14/`):** bảng trên là mặc định ban đầu; các mẫu dùng giá trị sau (ghi đè `shape` và `intensity` của bảng):
- **Leaf light:** `dapple` `relight` 32/70/100, `intensity` 100, `shape` {`angle` A, `follow` 10, `density` 70, `size` 30}; **Leaf shade:** `dapple` `multiply` 220/20/85, `intensity` **15**, `shape` {`angle` A, `invert` true, `density` 70, `size` 30}. (Bản đầu với shade 45 làm cả ảnh tối 7 bậc.)
- **Window light:** đúng bảng (`follow` 40, shade `intensity` 40); đo: điểm tối trong người +5,62, điểm sáng gần +13,53, xa −13,52.
- **Light shafts:** `shafts` `add` 42/28/100, `intensity` **60**, `shape` {`follow` 40, `size` 30}.
Đo (metric2: điểm tối trong người / điểm sáng gần mặt trời / điểm sáng xa): Leaf bản chốt (leaf3) +0,52 / +6,18 / −1,85; Window +5,62 / +13,53 / −13,52; Light shafts bản chốt (khoảng shafts2 và shafts3) **+19,7 đến +23,9** / +8,1 đến +9,2 / +2,3 đến +2,6 (bản đầu `intensity` 90 không có `follow`: +48,2 / +11,2 / +3,3). **Tiêu chí 3 cho shafts được sửa:** tia nắng ngoài đời cũng làm sáng cả vùng tối (tán sáng trong không khí), nên ngưỡng điểm tối đổi từ ≤ 6 thành ≤ 25 bậc và nửa xa ≤ 3 bậc; **Leaf**: điểm tối trong người ≤ 3, **Window**: điểm tối trong người ≤ 8 (đề xuất của trợ lý, rút từ ảnh này).

## 4. AI và lệnh câu chữ

- Từ khóa EN/VI (`commands/lexicon.ts`, `docs/specs/text-commands.md`): Leaf light: "nắng xuyên lá", "nắng qua tán lá", "bóng lá", "ánh nắng lá", "dappled", "leaf light", "foliage light", "sun through leaves"; Window light: "nắng cửa sổ", "nắng xuyên cửa sổ", "ánh sáng cửa sổ", "window light", "sun through the window"; Light shafts: "tia nắng", "tia sáng", "tia nắng xuyên", "god rays", "light shafts", "sunbeams".
- **Prompt và schema AI v6** (v1–v5 đóng băng): enum `preset` thêm `shafts`, `dapple`, `window` (21 → 24 mẫu), mô tả trong prompt và 3 ví dụ; `EDP_AI_EDIT_PROMPT_VERSION` mặc định 6 **chỉ sau khi** kiểm hồi quy không tệ đi (bộ `ai_ctx_eval_d12.json`, `blind2`, e2e `d10c`). Web `effectsFromAi` đổi `dapple`/`window`/`shafts` thành mẫu tương ứng (hướng theo `from`, độ mạnh theo `amount`: slight 0,6; moderate 1; strong 1,3); `remove`, `stronger`, `weaker` thao tác cả nhóm. Cẩn thận như bài học GĐ1d12: mô tả mới không được kéo mô hình chọn nhầm (nắng thường vẫn là `sunlight`, ngược sáng vẫn là `backlight`).

## 5. Tiêu chí

1. `edp-core`: mặt nạ ở [0,1], tất định (hai lần dựng giống từng bit), `invert` ra `1 − m`, mật độ trung bình của `dapple` mặc định trong [0,12; 0,22] và của `shafts` mặc định trong [0,08; 0,16] trên lưới 1024 (chỉ để bắt lỗi, số rút từ bản tham chiếu), Rust khớp numpy ≤ 1e-5 trên 9 ca.
2. Engine (CPU so GPU) có một ca parity cho mỗi loại, ΔE2000 ≤ 0,25, lệch 8-bit ≤ 1 (mặt nạ qua texture như mọi hình dạng).
3. Trên `DSC_1796` bằng engine thật: Leaf light làm điểm tối trong vùng Người (Y gốc < 0,02) sáng thêm ≤ 3 bậc 8-bit (đen giữ đen nhờ `relight`); Light shafts đạt ngưỡng không làm bạc: điểm tối (Y gốc < 0,02) toàn ảnh sáng thêm ≤ 6 bậc và vùng nửa xa mặt trời (khoảng cách > 0,9 cạnh dài) sáng thêm ≤ 1 bậc. Ngưỡng là đề xuất của trợ lý, rút từ một ảnh.
4. Vitest, `edp-core`, `edp-engine`, `edp-api --test ai_edit`, Playwright d10, d10c, d12 và bài mới d14 đạt.
5. Chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 6. Giới hạn đã biết (khai báo trước)
Hoa văn là **thủ tục**, không dò tán lá hay cửa sổ thật trong ảnh; bóng lá rơi lên mọi thứ kể cả khuôn mặt (người dùng có thể dùng vùng giới hạn); `window` là hình bình hành phẳng, không có phối cảnh thật; `shafts` không biết vật cản trong ảnh nên không có "khoảng tối" đúng chỗ; mặt nạ Người thô vẫn ảnh hưởng khi giới hạn vùng. Thử trên một ảnh.
