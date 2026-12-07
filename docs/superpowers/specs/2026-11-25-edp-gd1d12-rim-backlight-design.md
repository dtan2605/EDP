# GĐ1d12 — Rim light bám sợi tóc, mẫu Backlight, rào chắn AI: thiết kế

Ngày: 2026-11-25. Nguồn: chủ dự án gửi ảnh mẫu ngược sáng và ảnh `DSC_1796` (tốt nghiệp, ảnh xuất `DSC_1796_edp.jpg` không có nắng hay rim light), nguyên văn: "tôi đang muốn tạo nắng và rim light tóc hoặc body thì ít nhất phải ra được như hình mẫu tôi gửi"; rồi "đồng ý thực hiện từ bước 1 đến 4". Thực thi theo chỉ dẫn tự chủ 2026-11-20. Baseline BRD/SRS v0.11 không đổi (FR-020 chỉnh ảnh, FR-021/FR-022 lệnh câu chữ; mở rộng hiệu ứng của GĐ1d10).

## 1. Chẩn đoán (đo trên ảnh thật của chủ dự án, 2026-11-25)

Recipe lưu của ảnh (revision 40): `Sunlight` (`linear`, `intensity` 14, `opacity` 35) và `Rim light` (`rim`, `intensity` 54) với **`mask: background`**. Hai lỗi:
1. **Sai vùng:** rim gắn vào Nền nên không có viền sáng nào quanh người; sunlight quá yếu.
2. **Rim làm đục tóc đen:** render thử cùng Recipe với `mask: subject` (bản 1) thì mũ và tóc bị phủ lớp sương màu sữa thay vì viền sáng mỏng. Nguyên nhân (giả thuyết của trợ lý, chưa đo riêng): rim cộng ánh sáng cố định `a·0,5·c` vào dải sát mép mặt nạ Người (lưới 256×256, thô), nên chỗ vốn gần đen (tóc, mũ) chỉ thành xám đục; viền thật chỉ sáng ở sợi tóc đã được chiếu sáng.

## 2. Bốn việc

1. **`shape.follow` (0…100, mặc định 0)** — "chỉ sáng nơi đã có sáng": hiệu ứng ánh sáng điểm ảnh (`rim`, `halo`, `linear`, `radial`, `flare`, `uniform`; mọi `blend`) nhân trọng số với cổng độ sáng của chính điểm ảnh:
   `gate = (1 − f) + f · smoothstep(FOLLOW_LO, FOLLOW_HI, Y)`, `f = follow/100`, `Y` = luma tuyến tính Rec.2020 của `rgb` ngay trước hiệu ứng đó, `FOLLOW_LO = 0,01`, `FOLLOW_HI = 0,15` (hằng của `edp_core::effects`, WGSL dùng cùng giá trị). `aw = a · mask · gate`. `follow` = 0 hoặc vắng thì **giống từng bit** bản cũ (CPU và GPU). `grain` và kiểu không gian bỏ qua `follow`. Recipe cũ không đổi. Hằng là đề xuất của trợ lý, hiệu chuẩn bằng mắt trên ảnh của chủ dự án.
2. **Mẫu Backlight (ngược sáng)** — một mẫu dựng sẵn **thêm nhiều hiệu ứng cùng lúc, một bước Undo**: rim bám tóc (`follow` cao, vùng Người), quầng halo thiên về nguồn sáng, glow ấm quanh vùng sáng, nâng đen nhẹ (`uniform` `screen`), và dải sáng chéo từ phía nguồn sáng (`linear`); hướng nguồn sáng chọn được (mặc định trên-phải). Thành phần và hằng số chốt ở mục 5 sau khi thử trên ảnh thật.
3. **Rào chắn AI:** `rim` và `halo` **luôn** gắn vùng Người (kiểu `subject`) dù mô hình hay lệnh nêu vùng khác; mô hình biết mẫu `backlight` (prompt và schema **v5**, v1 đến v4 giữ đóng băng; `EDP_AI_EDIT_PROMPT_VERSION` mặc định 5 sau khi đạt kiểm hồi quy).
4. **Kiểm trên ảnh mẫu của chủ dự án:** đo bằng số (mục 4) và để chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 3. Phạm vi thay đổi

- `edp-core`: `EffectShape.follow: Option<f64>`, `Shape.follow`, kẹp 0…100, `FOLLOW_LO`, `FOLLOW_HI`; `recipe.schema.json`; `docs/api/openapi.yaml` nếu có mô tả `shape`.
- `edp-engine`: `reference/effects.rs` (`PreparedFx.follow`, cổng), `shader.rs` (`fx_color[k].w` = `f`, cổng trong vòng hiệu ứng, hằng WGSL), test parity CPU/GPU.
- `web/`: kiểu Recipe, thanh "Lit areas only" (`follow`) cho hiệu ứng ánh sáng, mẫu `backlight`, mẫu `rim`/`halo` mặc định `follow` 70, rào chắn vùng, từ khóa EN/VI ("ngược sáng", "backlight", "contre-jour"), `effectsFromAi` hiểu `backlight`, bản dịch EN/VI.
- `edp-api`: `ai_edit_prompt_v5.txt`, `ai_edit_schema_v5.json`, cấu hình mặc định, test.
- Không đổi: `mask_resolve` (mặt nạ hình dạng), định dạng `EDPMASKS`, chủ đề, `.cube`.

## 4. Tiêu chí

1. `follow` 0 giống từng bit bản cũ: toàn bộ test engine và parity cũ vẫn đạt; thêm test `follow`: điểm ảnh tối (Y ≈ 0,002) không đổi ở `follow` 100, điểm sáng (Y ≥ 0,2) đổi như không có `follow`, điểm giữa nằm giữa hai kết quả; CPU so GPU (3 backend native) ΔE2000 ≤ 0,25, lệch 8-bit ≤ 1 cho một Recipe có rim `follow` 70.
2. Trên ảnh `DSC_1796` (RAW của chủ dự án, không ghi vào kho), **chỉ hiệu ứng rim** (đặt riêng, không kèm hiệu ứng toàn ảnh): không làm đục tóc và mũ nhưng có viền sáng. Đo bằng `scratchpad/metric.py` (dải trong 1,2% cạnh dài của mặt nạ Người; "tối" = điểm trong vùng Người có Y tuyến tính < 0,02; "viền" = điểm dải trong sáng hơn trung bình dải): **tỷ lệ (tăng sáng điểm tối) / (tăng sáng điểm viền sáng) ≤ 1,2 và tăng sáng điểm viền sáng ≥ 7 bậc 8-bit** (luma sRGB 8-bit). Hiệu chuẩn: bản veil cũ của chủ dự án (rim `subject`, `follow` 0, kèm sunlight) có tỷ lệ 3,2 và viền 4,97; hai bản mới có 0,71 (viền 7,05) và 1,04 (viền 9,65). Ngưỡng là đề xuất của trợ lý, rút từ ba điểm đo trên **một ảnh**.
3. Rim/halo luôn vùng Người qua mọi đường vào (giao diện, từ khóa, AI): test.
4. Hồi quy AI: bộ `ai_ctx_eval_blind2.json` chạy cả v4 và v5, v5 không thấp hơn v4 quá 2 ca (bộ đã bị xem kết quả nên chỉ là kiểm hồi quy, không phải đo độ chính xác).
5. Vitest, `edp-core`, `edp-engine`, `edp-api --test ai_edit`, Playwright d10 và d10d đạt.
6. Chủ dự án duyệt bằng mắt trên ảnh của họ (`PENDING_OWNER`).

## 5. Điều chỉnh sau thử nghiệm

**Đã thử trên ảnh `DSC_1796` (2026-11-25, bốn vòng, xem bằng mắt và `metric.py`).** Phát hiện: `uniform` `screen` ở `value` 100 với `intensity` 8 đã cộng khoảng 80 bậc 8-bit (cộng trong không gian tuyến tính) và làm mặt bạc; **bỏ thành phần Fade khỏi Backlight** (người dùng muốn thì thêm Fade riêng, mẫu Fade có sẵn dùng `value` 20). **Mẫu Backlight chốt** (`A` = hướng nguồn sáng, mặc định 60° tức phía trên-phải; mọi hiệu ứng `enabled`, `opacity` 100; màu `hue/sat/value`):

| # | `type` | `blend` | màu | `intensity` | `shape` | `mask` |
|---|---|---|---|---|---|---|
| 1 | `rim` | `add` | 35/55/100 | 100 | `angle` A, `width` 15, `spread` 80, `follow` 35 | `subject`, `feather` 20 |
| 2 | `halo` | `add` | 35/55/100 | 35 | `angle` A, `size` 50, `directional` 70 | `subject`, `feather` 20 |
| 3 | `glow` | `add` | 40/25/100 | 40 | `radius` 35, `threshold` 55 | không |
| 4 | `linear` | `add` | 35/60/100 | 35 | `angle` A, `reach` 70 | không |

Kết quả bản thử (các bản này dùng `width` 12 hoặc 15, `follow` 35 đến 70, `feather` 20): rim đặt riêng `intensity` 100, `width` 15, `spread` 80, `follow` 55: tỷ lệ 1,04, viền 9,65 bậc; bản đầy đủ (kèm Fade 0) nhìn ra quầng ấm bám người và viền sáng ở tóc phải, mặt không bạc. **Giới hạn khai báo:** thử trên một ảnh, hướng sáng 60° hợp với ảnh này (bóng đổ về dưới-trái); rim trên tóc **đen** chỉ là ánh ấm nhẹ ở mép, không bùng sáng như tóc nâu của ảnh mẫu; mặt nạ Người 256×256 nên viền không bám từng sợi tóc; chưa so với ảnh mẫu bằng số (chỉ bằng mắt).
