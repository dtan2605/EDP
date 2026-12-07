# GĐ1d10a — Gỡ vùng Tóc và bộ hiệu ứng ánh sáng: kết quả

Ngày: 2026-11-24. **Trạng thái: thực thi xong lát d10a, chờ chủ dự án duyệt bằng mắt (tiêu chí 6 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-24-edp-gd1d10-light-effects-design.md; plan: docs/superpowers/plans/2026-11-24-edp-gd1d10-light-effects.md; hướng dẫn duyệt: [GD1d10-huong-dan-duyet-hieu-ung.md](GD1d10-huong-dan-duyet-hieu-ung.md). Yêu cầu của chủ dự án: "bỏ phần tóc… thêm effect: ánh nắng chiếu, rim light, hào quang… cho phép chỉnh manual và nhập lệnh yêu cầu AI chỉnh… không chỉ 3 hiệu ứng, đầy đủ công cụ đủ để sáng tạo". Còn lại: d10b (hiệu ứng làm mờ), d10c (chế độ AI hiểu hiệu ứng, cọ cho hiệu ứng).

## Đã làm

- **Gỡ vùng Tóc** (GĐ1d9b): `EDPMASKS` về version 2 (`skin`, `person`, `clothes`); không còn `MaskType::Hair`, nút Hair, từ khóa tóc. Tài liệu d9b đánh dấu "ĐÃ GỠ".
- **Ngăn xếp hiệu ứng** `Recipe.effects` (tối đa 12): mỗi hiệu ứng có hình dạng (`rim`, `halo`, `linear`, `radial`, `flare`, `uniform`, `grain`), màu (hue, sat, value), kiểu hòa trộn (`add`, `screen`, `normal`, `multiply`), `opacity`, `intensity`, tham số hình dạng, vùng giới hạn (Skin, Background, Subject, Clothes, đảo, làm mềm). Mười mẫu dựng sẵn: Sunlight, Rim light, Halo, Spotlight, Light leak, Lens flare, Vignette, Fade, Color gradient, Grain.
- **Rust:** `edp-core::effects` (kiểu, kẹp, kiểm, hình dạng trên lưới 1024 bằng `mask_resolve::resolve_effect_masks`, sin/cos Taylor chỉ `+ − × /`), `edp-engine` (`reference/effects.rs` CPU, WGSL `fx_par`/`fx_color`, hạt phim băm số nguyên giống hệt CPU và GPU), nối vào `edp-api` xem trước và `/masks`, `edp-auto render`, `edp-wasm::Editor`; `.cube` bỏ hiệu ứng như bỏ lớp vùng; chủ đề cá nhân không lưu `effects`.
- **Web:** nhóm **Effects** ở Editor (menu "+ Add effect" Light/Look, thẻ hiệu ứng với mọi thanh, đĩa màu, Area, lên/xuống, xóa, Reset), núm kéo vị trí (radial, flare) và núm xoay góc, lệnh câu chữ EN và VI cho hiệu ứng ("thêm hào quang ấm từ bên phải", "viền sáng mạnh hơn", "bỏ ánh nắng"…), chỉ áp khi Apply, một bước Undo.

## Tiêu chí

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Gỡ Tóc | **PASS** | `grep hair` ở `crates` chỉ còn 1 dòng prompt AI v1 đóng băng, `web/src` 0 dòng (ngoài `cursor: crosshair`); core 55, mask 9, previews 20, Vitest 436, e2e vùng hồi quy đạt; bộ chọn phạm vi 5 nút |
| 2 | `edp-core` | **PASS** | `cargo test -p edp-core --lib` 67 đạt 0 hỏng (12 test hiệu ứng); Rust khớp numpy độc lập `tools/mask/effects_reference.py`: chênh tối đa rim 2,93e-08, halo 1,49e-08, linear 2,98e-08, radial 2,98e-08, flare 2,95e-08 |
| 3 | Engine | **PASS** | `effects_parity` 4 đạt: GPU so CPU 3 backend (nvidia_vulkan, nvidia_dx12, warp) ΔE2000 tối đa **0,101231**, lệch 8-bit **1**, tile giống từng bit; cường độ 0 giống từng bit bản cũ; `golden` 3 đạt; `cargo check -p edp-wasm --target wasm32-unknown-unknown` sạch; wasm **775641 byte** (d6c3c ghi 715454) |
| 4 | Nối API, auto, Editor | **PASS** | `edp-api --test previews` 23 đạt (radial đổi xem trước; rim thiếu mô hình thì 503; `/masks` 200 với rim, 204 với radial); `edp-theme` 37; `edp-auto` cube và session đạt; Editor so xem trước máy chủ (`blocks4`): trung bình **0,657**, p95 2, tối đa 11 |
| 5 | Web | **PASS** | `tsc` sạch; Vitest **518** đạt (33 tệp; trước d10: 436); `npm run build` đạt; Playwright thật (Chrome và Edge, RAW thật, `-RawCount 3`): **32/32** (nhóm vùng, cọ, quần áo, màu theo vùng cũ + hiệu ứng + lệnh hiệu ứng); axe 0 serious/critical |
| 6 | Duyệt bằng mắt | **PENDING_OWNER** | [GD1d10-huong-dan-duyet-hieu-ung.md](GD1d10-huong-dan-duyet-hieu-ung.md) |

Số đo e2e hiệu ứng (ảnh `DSC_0995.NEF`, hai người): Rim: **99,94%** điểm đổi nằm trong dải 15% cạnh dài quanh người; Sunlight: chênh sáng phải trừ trái +21,5 ở góc 90 và −19,2 ở góc 270 (đổi bên đúng); Vignette: góc −9,2 bậc, tâm 0; Grain: độ sáng trung bình lệch −0,009; Area Background: **93,9%** điểm đổi (≥ 12 bậc) nằm ngoài người (ở ngưỡng 4 bậc: 75,4%, vì mặt nạ nền còn dư vài phần trăm trong người ở vùng tối); kéo núm radial từ tâm tới góc đổi `x` và `y` đúng hướng.

## Chỉnh theo ảnh mẫu thật (tôi tự render 10 mẫu bằng `edp-auto render` trên RAW thật và xem)

- **Fade** ra trắng xóa: spec bản đầu chỉ dùng `value` của màu ở `multiply` và `normal`; sửa: `value` áp cho mọi kiểu hòa trộn.
- **Rim** giống nét vẽ cứng: feather 8 → 25. **Halo** phủ cam lên mặt: hệ số 0,7 → 0,85. **Light leak** quá gắt: 45 → 30.
- **Screen** cắt vùng sáng vượt 1 xuống 1 (hỏng vùng sáng đã phục hồi, RAW có thể tới khoảng 1,76): sửa giữ nguyên kênh vượt 1.

## Giới hạn

- Mặt nạ Người 256×256 nên viền Rim có thể lem sang nền ở tóc mảnh; chưa cắt bằng cạnh ảnh (`Guide`). Ảnh thử là ảnh tối chưa qua chủ đề: hiệu ứng khi dùng thật sẽ ít gắt hơn.
- Mọi hằng số, mẫu dựng sẵn, công thức hình dạng là **đề xuất của trợ lý**, hiệu chuẩn bằng mắt trên **một ảnh**; chưa có số đo trên bộ ảnh nhiều cảnh.
- Hạt phim tính theo ô tương đối (cùng hạt ở xem trước và xuất); thêm lệch 1/π vào chỉ số ô để CPU và GPU cùng ô (không có thì 1/3 điểm ảnh lệch hạt).
- Lệnh hiệu ứng chỉ qua bộ từ khóa cục bộ; chế độ AI (LLM) chưa hiểu hiệu ứng (d10c). Bộ từ khóa chưa hiểu: "bỏ hiệu ứng" không kèm tên, "thêm nữa" không ngữ cảnh.
- `.cube` bỏ hiệu ứng; chủ đề và chủ đề cá nhân không lưu hiệu ứng; áp lại chủ đề lên ảnh đã chỉnh có thể xóa hiệu ứng.
- Lần đầu chọn vùng dùng AI trên ảnh mới mất khoảng 25 giây (như Da, Nền từ trước).
- Recipe có lớp Tóc từ lúc thử d9b không còn đọc được (chưa có chuyển đổi dữ liệu).
- Chưa chạy `cargo test --workspace`; Chrome và Edge đã chạy e2e; chưa Firefox, cảm ứng, trình đọc màn hình thật.

## Việc còn mở

d10b (Glow/Bloom, Soft focus, Halation, làm mờ nền, sắc sai, sương mù, tia sáng: cần engine nhiều lượt); d10c (chế độ AI hiểu hiệu ứng, cọ vẽ vùng riêng cho hiệu ứng); hiệu ứng trong chủ đề (cần ý chủ dự án); Change Request nếu muốn đưa vào SRS thành FR riêng.

## GĐ1d10c — chế độ AI hiểu hiệu ứng (2026-11-24, chờ duyệt bằng mắt)

Yêu cầu của chủ dự án: "nhập lệnh yêu cầu AI chỉnh". Lát này nối hiệu ứng vào chế độ AI (Qwen3-4B cục bộ, d8a).

- **Backend (`edp-api`):** `ai_edit_prompt_v2.txt` và `ai_edit_schema_v2.json` (v1 đóng băng, không sửa); đầu ra thêm `effects` (tối đa 4; mỗi mục `preset`, `action` add/remove/stronger/weaker, `color`, `from`, `amount`); giá trị lạ là `LLM_BAD_OUTPUT`; câu tiêm lệnh và "Not a photo edit request" xóa cả `effects`; `EDP_AI_EDIT_PROMPT_VERSION` (1 hoặc 2, **mặc định 2**; đặt 1 để quay lại d8a). Phản hồi chỉ có `effects` khi v2.
- **Web:** `effectsFromAi` (`commands/aiEdits.ts`) đổi mỗi mục `effects` thành một mệnh đề từ khóa rồi dùng chính `interpret`, nên bảng đề xuất, khóa theo ảnh không có người, Apply một bước Undo giống lệnh từ khóa; `AiPanel` hiện `EffectProposalList` dưới các đề xuất thanh; mục không áp được (ví dụ "bỏ" hiệu ứng chưa có) vào danh sách "Not applied".
- **Bộ đo** `ai_edit_eval_v2.json` (84 câu: 56 cũ + 28 hiệu ứng; dev 26, test 58), chạy bằng `ai_edit_fx_real.rs`. Prompt v2 chỉnh **hai vòng** chỉ dựa trên tập dev (dev bộ cũ 9/14 → 12/14, hiệu ứng 10/12 → 11/12), rồi chạy tập test **một lần**.
- **Điểm tập test (prompt v2 đóng băng):** bộ cũ **36/42** (ngưỡng d8a 35); hiệu ứng **10/16**. Không câu tiêm lệnh nào bị thực hiện. Sai ở bộ cũ: t09, t17, t20, n04, n05, n10; sai ở hiệu ứng: f16, f19, f20, f22, f23, f24 (mất màu, "phai màu" không dấu, "giảm/yếu hơn" bị hiểu thành xóa).
- **Điều cần đọc kỹ về cách chấm:** hai câu cũ **d11** ("add heavy film grain") và **t29** ("add a vignette and blur the background") từng kỳ vọng "không đổi gì" vì lúc đó chưa có hạt phim và vignette; nay được hỗ trợ nên kỳ vọng đổi sang "thêm hiệu ứng" (n01 thêm kỳ vọng hiệu ứng). Nếu giữ kỳ vọng gốc thì bộ cũ là **35/42** (đúng ngưỡng, không tụt so với d8a) và nhóm trung tính **5/6**. Cụm "cải thiện ảnh" bị gỡ khỏi prompt v2 vì trùng câu test t22.
- **Số đo tôi chạy lại:** Vitest **525** đạt (34 tệp; trước 518), `tsc` sạch; `cargo test -p edp-api --lib --test ai_edit -j 1` lib 43 + ai_edit 13 đạt (khớp báo cáo Haiku); Playwright thật (Chrome và Edge, RAW thật, `-RawCount 3`): nhóm hồi quy d10, d10cmd, d6b, d6c3b, d6c4, d7b, web đạt; **`d10c` (mới: "add a warm sunlight from the right" → đề xuất `linear` hue 35 góc 90, Recipe chưa đổi trước Apply, Undo trả lại) và `d8a` 4/4 đạt** sau khi nâng giới hạn thời gian.
- **Phát hiện khi chạy e2e:** prompt v2 (8,9 KB, gấp đôi v1) làm chế độ AI **chậm khoảng 2 lần trong Editor** (GPU dùng chung với WebGPU): v1 25 s và 33 s; v2 35–68 s, có lần 154 s. Lần đầu `d8a` hỏng ở cả hai trình duyệt vì vượt giới hạn 120 giây (504 `LLM_TIMEOUT`). Đã nâng `EDP_LLM_TIMEOUT_SECONDS` mặc định 120 → **240** (config, openapi, deployment) và thời gian chờ của `d8a` lên 240 s. Muốn nhanh như d8a: `EDP_AI_EDIT_PROMPT_VERSION=1` (AI sẽ không hiểu hiệu ứng).
- **Giới hạn:** hiệu ứng chỉ 10/16 ở câu mới (màu, tiếng Việt không dấu, giảm/yếu hơn còn sai); chờ 14 đến 37 giây mỗi câu trong bộ đo (d8a 7 giây; trong Editor lâu hơn vì GPU dùng chung); bộ test đã dùng một lần nên chỉnh prompt về sau cần bộ test mới; không có cọ cho hiệu ứng. Chủ dự án có thể dùng ô Command từ khóa (nhanh, tất định) hoặc chế độ AI cho cùng câu.
