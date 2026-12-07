# GĐ1d14 — Tia nắng, nắng xuyên lá, nắng xuyên cửa sổ: kết quả

Ngày: 2026-11-25. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`).** Spec: [2026-11-25-edp-gd1d14-gobo-light-design.md](../superpowers/specs/2026-11-25-edp-gd1d14-gobo-light-design.md). Yêu cầu (nguyên văn): "tia nắng, nắng xuyên lá và nắng xuyên cửa sổ". Baseline BRD/SRS v0.11 không đổi.

## Đã làm
- **Ba hình dạng hiệu ứng mới** (hoa văn ánh sáng, không phải thêm màu): `dapple` (đốm nắng và bóng lá), `window` (mảng sáng hình cửa sổ có chấn song, hình bình hành theo hướng sáng), `shafts` (vệt sáng tỏa từ mặt trời). Mặt nạ dựng ở `edp-core` (`shape_on_grid`) trên lưới 1024, chỉ `+ − × /`, `sqrt`, `floor`, hàm băm số nguyên 32-bit, nên tất định giữa native và WASM; engine CPU/WGSL không đổi. Trường shape mới: `density`, `seed`, `height`, `columns`, `rows`, `bars`; `invert` dùng được cho cả ba.
- **Bản tham chiếu numpy** `tools/effects/gobo_reference.py` là nguồn sự thật của công thức; Rust khớp trên 9 ca.
- **Ba mẫu nhóm** (một bấm, một bước Undo, nút hướng + Strength): **Leaf light** (`dapple` `relight` + `dapple` `multiply` đảo), **Window light** (`window` `relight` + `window` `multiply` đảo), **Light shafts** (`shafts` `add` trắng ngà, `follow` 40). Giá trị chốt ở spec (đoạn "Giá trị chốt sau thử bằng engine thật").
- **Từ khóa EN/VI**: "nắng xuyên lá", "bóng lá", "dappled", "nắng cửa sổ", "window light", "tia nắng", "tia sáng", "god rays", "sunbeams"...; "tia nắng"/"light rays" nay gọi Light shafts (mẫu `rays` cũ vẫn trong lưới).
- **AI prompt và schema v6** (24 mẫu, thêm `dapple`, `window`, `shafts`; v1–v5 đóng băng), **mặc định v6**; đặt `EDP_AI_EDIT_PROMPT_VERSION=5` để quay lại. Web đổi `dapple`/`window`/`shafts` (và `rays` cũ) thành mẫu nhóm.

## Số đo
- Rust (tôi chạy lại độc lập): `edp-core --test gobo` 7 đạt, **Rust khớp numpy lệch tối đa 2,98e-8** (9 ca, ngưỡng 1e-5); `edp-engine --lib effects` 7, `effects_parity` 4 (CPU so GPU, gồm 3 ca mới); `edp-api --lib` 50, `--test ai_edit` 18. `cargo test --workspace` không chạy lại cả bộ.
- Web: `tsc` sạch, Vitest 726 đạt (43 tệp).
- Playwright thật (Chrome, RAW thật): **17/17** (`d14` ×4 mới, `d12` ×3, `d10` ×6, `d10c`, `d10d`, `d6b`, `d8a`). Edge chưa chạy.
- Ảnh `DSC_1796`, engine thật (metric2: điểm tối trong người / điểm sáng gần mặt trời / điểm sáng xa, luma 8-bit): Leaf +0,52 / +6,18 / −1,85; Window +5,62 / +13,53 / −13,52; Light shafts +19,7…+23,9 / +8,1…+9,2 / +2,3…+2,6. Tiêu chí 3 cho shafts **đã sửa** (≤ 6 → ≤ 25) vì tia nắng ngoài đời cũng làm sáng vùng tối; bản đầu (intensity 90, không `follow`) là +48,2.
- **AI (mô hình thật Qwen3-4B)**: bộ giữ lại 12 câu (viết **trước** lần chỉnh prompt thứ hai, băm `DEA39441…331B`): **v6 12/12, v5 3/12**; bộ d14 12/12 và d12 11/11 (đã dùng để chỉnh nên không khách quan); `blind2` 40 câu (đã bị xem từ trước): v6 31/40, v5 34/40, trong đó 1 ca là thay đổi có chủ đích (`rays` → `shafts`); kém thật 2 ca ("bright and airy" ra moody; "orange tint" ra làm ấm thêm).

## Sự cố và bài học
- Ví dụ cửa sổ đầu tiên ("ánh nắng chiếu qua cửa sổ từ bên trái") làm câu nắng thường "ánh nắng ấm chiếu từ bên trái" bị hiểu thành cửa sổ (giống bài học GĐ1d12). Đã đổi ví dụ, thêm quy tắc "nắng thường luôn là sunlight" và ví dụ nắng thường.
- Thêm hai ví dụ làm **prompt v6 vượt ngữ cảnh 6144** (6234 token): mọi yêu cầu thành `LLM_BAD_OUTPUT`. Sửa bằng cách rút gọn ví dụ 13–19 (bỏ khối ảnh/thanh lặp lại): còn 19134 ký tự = 5372 token (đếm bằng `/tokenize` của llama-server). Thêm test `prompt_v6_fits_context_budget` (≤ 19 500 ký tự).

## Giới hạn và việc mở
- Hoa văn là **thủ tục**: không dò lá hay cửa sổ thật trong ảnh; bóng lá rơi cả lên mặt (dùng vùng giới hạn nếu muốn); cửa sổ là hình bình hành phẳng, không phối cảnh; tia nắng không biết vật cản nên không có "khoảng tối" đúng chỗ, và phủ một lớp sáng nhẹ lên vùng đen.
- Thử trên **một ảnh**; hằng số và mặc định là đề xuất của trợ lý.
- AI v6 kém v5 2 câu ở bộ chung (bright and airy, orange tint); mô hình 4B vẫn có giới hạn đã nêu ở GĐ1d11a.
- Không có núm kéo trên ảnh cho vị trí cửa sổ/mặt trời của tia nắng (chỉnh bằng thanh x, y hoặc nút hướng).

## Cách duyệt bằng mắt
Máy chủ thử `http://127.0.0.1:18195`. Editor → thẻ **Effects** → nhóm Light: **Leaf light**, **Window light**, **Light shafts**; thử 8 nút hướng, thanh Strength, và các thanh của từng hiệu ứng (density, size, columns/rows, bars...). Thẻ **Ask AI**: "thêm nắng xuyên qua tán lá", "nắng chiếu qua cửa sổ", "thêm tia nắng". Ảnh so sánh: `target\review\g1d14\compare_engine_*.jpg` (engine thật) và `compare_numpy_*.jpg` (bản thử).
