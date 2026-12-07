# GĐ1d13 — Ánh sáng "thật": chiếu sáng nhân lên bề mặt và mẫu Sunlight có chi tiết: thiết kế

Ngày: 2026-11-25. Nguồn: chủ dự án (nguyên văn): "các effect tôi thấy chỉ đơn giản là bạn thêm màu vào thôi, nó không thật sự là một effect ánh nắng và các effect khác cũng không tạo được cảm giác thật, hoặc khi nhập prompt AI thì hệ thống cũng chỉ đơn giản là nếu tôi bảo thêm ánh nắng thì chỉ là thêm một lớp sun light thôi chứ không thêm các chi tiết trong sun light có gì". Thực thi theo chỉ dẫn tự chủ 2026-11-20. Baseline BRD/SRS v0.11 không đổi.

## 1. Chẩn đoán

Ba kiểu hòa trộn hiện có (`add`, `screen`, `normal`, `multiply`) đều **thêm một màu** lên ảnh: `add` cộng ánh sáng cố định (làm xám bóng và da đen), `screen`/`normal` pha màu. Nắng thật nhân lên **bề mặt**: ảnh sáng = phản xạ bề mặt × chiếu sáng; thêm nắng nghĩa là vùng đã được chiếu sáng sáng hơn và ấm hơn, vùng bóng gần như không đổi, phía xa mặt trời hơi tối và lạnh. Mẫu `sunlight` hiện chỉ là một dải màu `add`. Thí nghiệm numpy trên ảnh `DSC_1796` (2026-11-25, `scratchpad/sun_proto.py`, mã thăm dò ném đi):
- **nhân sáng bề mặt** (hệ số `1 + k·f·(0,25 + 0,75·lit)·màu ấm`, `f` giảm dần theo khoảng cách tới mặt trời ở góc trên-phải, `lit` = cổng độ sáng) + phía xa mặt trời tối và lạnh nhẹ: trông như nắng mạnh lên thật (thân cây, cỏ, mái nhà phía trên-phải đón nắng), da và tóc vẫn tự nhiên;
- **bloom** từ các điểm thật sự sáng (cửa sổ, bó hoa): thêm cảm giác nắng đập vào vật, cần giảm để áo cam không cháy;
- **tia sáng** (dịch ảnh sáng về phía mặt trời) và **sương ấm** ở mức thử: ảnh bị bạc và phẳng, chưa đạt.

## 2. Việc làm

1. **Kiểu hòa trộn `relight` ("chiếu sáng")**: `rgb_i ← rgb_i · (1 + aw · RELIGHT_GAIN · c_i)`, `aw = a · mặt nạ · cổng follow`, `c` = màu sơn tuyến tính Rec.2020 (`HSV(hue, sat, value)`), `RELIGHT_GAIN = 1,0` (hằng của `edp_core::effects`, WGSL cùng giá trị). Đen giữ đen, vùng sáng nhận nhiều hơn; dùng chung `follow` để chỉ tăng ở bề mặt đã sáng. Thêm vào enum `Blend` (JSON `relight`), schema, CPU, WGSL (`kind` 4, hạt đổi thành 5), test parity.
2. **Mẫu Sunlight có chi tiết** (thay mẫu một lớp; một bấm thêm nhiều hiệu ứng, một bước Undo, hướng mặt trời chọn được, mặc định trên-phải): chiếu sáng (`radial` tâm là điểm mặt trời, `relight`), bóng phía xa (`radial` `invert`, `multiply`, màu lạnh), glow từ điểm sáng, sương ấm (`radial`, `screen`, nhẹ), tia sáng (`rays`) với cường độ nhẹ. Thành phần và hằng số chốt ở mục 4 sau khi thử bằng engine thật trên ảnh của chủ dự án.
3. **AI**: `sunlight` do mô hình trả (và lệnh/từ khóa "nắng", "sunlight", "ánh nắng") thêm **cả mẫu Sunlight có chi tiết**, hướng theo `from`, độ mạnh theo `amount`; `remove`, `stronger`, `weaker` thao tác cả nhóm. Mô hình không phải sinh từng chi tiết (4B chưa tin cậy); các chi tiết nằm trong mẫu do hệ thống dựng.
4. **Rà các mẫu còn lại**: Golden hour, Spotlight, Backlight (phần nắng) dùng `relight` thay `add` khi có lợi (xét bằng ảnh thật, ghi vào mục 4).

## 3. Tiêu chí

1. `relight` đúng công thức (test CPU tay), đen giữ đen, `aw` 0 không đổi; CPU so GPU ΔE2000 ≤ 0,25 và lệch 8-bit ≤ 1; kiểu cũ giống từng bit.
2. Trên `DSC_1796`, mẫu Sunlight: điểm tối (Y gốc < 0,02) trong vùng Người tăng sáng trung bình ≤ 2 bậc 8-bit; điểm đã sáng (Y gốc ≥ 0,2) ở nửa gần mặt trời tăng sáng trung bình ≥ 8 bậc; nửa xa mặt trời không sáng lên (≤ 1 bậc). Ngưỡng là đề xuất của trợ lý.
3. AI "thêm ánh nắng" ra nhóm Sunlight đủ các hiệu ứng (kiểm e2e và Vitest), không còn một hiệu ứng `linear`.
4. Vitest, `edp-core`, `edp-engine`, `edp-api --test ai_edit`, Playwright d10, d10c, d12 đạt (đổi kỳ vọng của test cũ chỉ khi do quyết định này).
5. Chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 4. Điều chỉnh sau thử nghiệm

**Đã thử bằng engine thật trên `DSC_1796` (2026-11-25, mã `target\review\g1d13\variants3.py`, `metric.py`, `metric2.py`; một ảnh).** Mặt trời mặc định ở (x 88, y 0) (trên-phải, ngoài khung). Hình `radial` dùng `radius` 100, `softness` 100 (giảm dần theo khoảng cách tới mặt trời).

**Mẫu Sunlight chốt** (3 hiệu ứng, `opacity` 100, màu `hue/sat/value`):

| # | tên | `type` | `blend` | màu | `intensity` | `shape` |
|---|---|---|---|---|---|---|
| 1 | Sunlight light | `radial` | `relight` | 32/70/100 | 100 | x, y = mặt trời, radius 100, softness 100, `follow` 75 |
| 2 | Sunlight shade | `radial` | `multiply` | 220/20/85 | 35 | cùng x, y, radius, softness, `invert` true |
| 3 | Sunlight glow | `glow` | `add` | 38/45/100 | 30 | radius 30, threshold 60 |

Đo (metric2: điểm tối trong vùng Người tăng sáng / điểm đã sáng gần mặt trời / điểm đã sáng xa mặt trời, luma 8-bit): chỉ hiệu ứng 1: +1,69 / +18,87 / +0,15; thêm 2: −0,46 / +16,36 / −12,19; đủ 3 (glow 30): **+1,63 / +18,58 / −10,40**, đạt tiêu chí 2 (≤ 2; ≥ 8; ≤ 1, "không sáng lên"). Bản glow 40: +2,33 (vượt 2): nên glow 30.
**Không đưa vào Sunlight:** sương (`radial` `screen`) và tia sáng (`rays`): làm điểm tối sáng lên +24,6 và ảnh bạc, phẳng; giữ làm mẫu riêng (Mist, Light rays).

**Mẫu Backlight làm lại bằng `relight`** (thay mẫu `add` của GĐ1d12; bản cũ làm điểm tối trong người sáng lên **+45,6** bậc), 5 hiệu ứng: rim `relight` (35/55/100, 100, `angle` A, width 15, spread 80, `follow` 20, `subject`, feather 20); **sheen** (ánh bóng mép tóc đen: `relight` không làm sáng màu đen) `rim` `add` (38/40/100, 30, `angle` A, width 10, spread 85, `follow` 30, `subject`, feather 20); halo `relight` (35/55/100, 80, `angle` A, size 50, directional 70, `follow` 40, `subject`, feather 20); sun `radial` `relight` (32/70/100, 80, x, y = mặt trời, radius 100, softness 100, `follow` 75); glow `add` (38/45/100, 30, radius 30, threshold 60). Đo (metric.py: điểm tối bị sáng lên / viền sáng): bản cũ 45,55 / 17,29; bản mới (bl7) **12,65 / 22,08**; không kèm sheen 5,99 / 19,45 (rim trên tóc đen gần như không hiện); bản sheen 50: 17,78 / 23,63 nhưng mặt hơi bạc. Tiêu chí 2 áp cho Sunlight; Backlight cố ý sáng ở mép tóc và mũ nên ngưỡng điểm tối ≤ 15 và viền ≥ 8 (đề xuất của trợ lý, rút từ các điểm đo trên một ảnh).

**Hướng mặt trời**: bảng từ `from` (và góc A) sang (x, y): top (50, 0), top_right (88, 0), right (100, 35), bottom_right (88, 100), bottom (50, 100), bottom_left (12, 100), left (0, 35), top_left (12, 0); mặc định top_right; A theo bảng góc hiện dùng cho `from`.

**Golden hour và Spotlight** đổi sang `relight` (Golden hour `linear` `relight` 32/70/100, intensity 70, `follow` 60; Spotlight `relight` intensity 60, `follow` 60): chưa thử riêng bằng ảnh, là đề xuất của trợ lý.

**Giới hạn khai báo:** một ảnh, một hướng sáng; `relight` không làm sáng điểm đen (cần `add` nhẹ nếu muốn ánh bóng); `rays` và sương cần làm lại (chưa đạt); chưa có "ánh nắng xuyên tán lá" (dappled light).
