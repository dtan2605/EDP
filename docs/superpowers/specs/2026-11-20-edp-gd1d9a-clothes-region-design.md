# GĐ1d9a — Vùng "Quần áo" (mặt nạ thân và quần áo không phải da)

Ngày 2026-11-20. Theo yêu cầu trực tiếp của chủ dự án (nguyên văn): "hiện tại về phần mask thì tôi chưa thấy có mask của body tức là phần quần áo và dính liền với cơ thể mà không phải skin". Duyệt theo chỉ dẫn tự chủ. Nền: FR-018, FR-020, UC-006, GĐ2g (lớp vùng), d6c3a (bộ chọn phạm vi), d6c3c (màu theo vùng), S-7, S-13.

## 1. Quyết định

| # | Quyết định | Lý do |
|---|---|---|
| C1 | Thêm vùng **Quần áo** (`clothes`) = xác suất mềm của **lớp 4** của model MediaPipe Multiclass (nhãn của model: 0 nền, 1 tóc, 2 da thân, 3 da mặt, 4 quần áo, 5 khác), tính bằng cùng softmax với mặt nạ Da và Người; **không thêm model, không thêm lần chạy** | model đã phân sẵn lớp này, hiện chưa dùng; ghi ở `models/MODEL.md` |
| C2 | Chỉ **lớp 4**, không gộp lớp 5 ("khác") | đo S-13: lớp 4 IoU **0,916**, gộp lớp 5 còn 0,886 |
| C3 | **Tóc không làm ở lát này** (S-13: IoU 0,81, thấp hơn; chủ dự án chưa yêu cầu). Mã làm tổng quát để thêm sau chỉ là thêm một mặt phẳng | ponytail: chưa cần |
| C4 | Vùng Quần áo đi **đúng đường** của Da và Nền: `MaskType::Clothes` (JSON `clothes`), khóa mặt nạ `"clothes"`, thanh vùng hiện có (Exposure, Warmth, Saturation, Vibrance, HSL, Opacity), tải lười `GET /masks?force=1`, khóa khi ảnh không có người, lớp phủ vùng, cọ Add/Erase, Feather, Expand, Invert; không đổi engine ngoài việc nhận thêm khóa mặt nạ | tái dùng toàn bộ d6c3 |
| C5 | Nhị phân `EDPMASKS` lên **version 2**, **3 mặt phẳng** theo thứ tự `skin`, `person`, `clothes`; khóa đệm máy chủ đổi (`masks-v2-ev<mask_ev>`) để không dùng tệp đệm version 1 | tránh đọc nhầm đệm cũ |
| C6 | Lệnh từ khóa (d6c4) hiểu "áo", "quần áo", "clothes", "clothing", "shirt", "outfit"… là vùng Quần áo. **Chế độ AI (d8a) chưa thêm vùng này** (đổi prompt làm mất bộ đo đã đóng băng; ghi là việc tiếp theo) | giữ tính nhất quán của số đo d8a |
| C7 | **Mỗi lần áp chủ đề** (cả 5 chủ đề có sẵn và chủ đề cá nhân), khi ảnh có người (`person_fraction ≥ min_person_fraction`, cùng ngưỡng với lớp Da và Nền), `edp_theme` thêm lớp **`auto-clothes`** ("Quần áo (tự động)", kiểu `clothes`, `adjust` trung tính, mặt nạ khóa `clothes`) vào `Recipe.layers` cùng với `auto-skin` và `auto-background`, và đưa mặt nạ `clothes` vào kết quả. Lớp trung tính không đổi ảnh; có sẵn để người dùng chỉnh tiếp ở Editor và ở mọi lần xuất. Không thêm tham số chủ đề mới (chưa có EV hay màu riêng cho quần áo trong chủ đề). Báo cáo `subject` ghi `clothes_layer` | chủ dự án yêu cầu 2026-11-20: "mỗi lần apply theme thì trong mask cũng phải có cả phân vùng body, không phải chỉ áp dụng cho ảnh hiện tại"; (đảo quyết định C7 trước đó "chủ đề không tự thêm lớp") |

## 2. Thay đổi theo lớp

- **edp-mask:** `soft_masks` trả thêm `clothes` (= p(lớp 4)), `SubjectMasks` có trường `clothes`; mọi nơi dựng `SubjectMasks` (kể cả test) cập nhật.
- **edp-core:** `MaskType::Clothes` (`snake_case` → `clothes`); `mask_key` `"clothes"`; `needs_ai_mask` và `mask_resolve` coi `Clothes` là mặt nạ AI; `docs/specs/recipe.schema.json` enum `mask.type` thêm `clothes`.
- **edp-api:** `preview::layer_masks` thêm khóa `clothes`; `encode_masks` và `decode_masks` version 2, 3 mặt phẳng; `/masks` đổi khóa đệm; mọi nơi dùng `SubjectMasks` cập nhật; `openapi.yaml` mô tả định dạng.
- **edp-auto render** và **edp-wasm** (`Editor::set_masks`): nhận và chuyển mặt phẳng `clothes` thành mặt nạ khóa `clothes`.
- **web:** `REGIONS` thêm `clothes`; bộ chọn phạm vi (Whole, Skin, Background, Subject, **Clothes**); lớp phủ có màu riêng; `regions.ts` (mã lớp, lấy mặt nạ, khóa vùng khi không có người, `needsAiMasks`); bộ giải `EDPMASKS` version 2; i18n EN và VI ("Clothes" và "Quần áo"); lexicon và `CmdScope` của lệnh từ khóa.

## 3. Tiêu chí nghiệm thu

| # | Tiêu chí | Cách kiểm |
|---|---|---|
| 1 | Rust: `soft_masks` trên logit tổng hợp (ô lớp 4 → `clothes` ≈ 1, ô lớp khác ≈ 0; softmax tổng 1); `MaskType::Clothes` vào/ra JSON; `mask_key`; `needs_ai_mask`; schema chấp nhận `clothes`; `encode`/`decode` version 2 khứ hồi, version 1 bị từ chối; `/masks` trả version 2 và khóa đệm mới; Recipe có lớp `clothes` render được bằng engine CPU tham chiếu với mặt nạ khóa `clothes` | `cargo test` (edp-mask, edp-core, edp-engine, edp-api, edp-auto) |
| 2 | Web: bộ giải version 2; bộ chọn phạm vi có Clothes; chỉnh vùng Clothes tạo lớp `clothes` đúng và Undo; khóa khi không có người; lệnh từ khóa "áo sáng hơn" → vùng Quần áo; i18n EN = VI; `tsc` sạch; mọi test cũ đạt | `npm test` |
| 3 | e2e thật (Chrome, Edge, RAW có người): chọn Clothes, lớp phủ hiện, chỉnh Exposure chỉ đổi điểm ảnh trong vùng (≤ 10% ngoài vùng, ngưỡng như d6c3a), Undo, tải lại giữ nguyên, khớp ảnh xem trước máy chủ; hồi quy d6c3a, d6c3b, d6c3c, d6c4 | Playwright |
| 3b | Mỗi lần áp chủ đề trên ảnh có người: Recipe có lớp `auto-clothes` (trung tính, kiểu `clothes`); ảnh có người dưới ngưỡng và chủ đề không có mục `subject` thì không có; hình ảnh render giống từng bit so với trước khi thêm lớp trung tính; `summary.csv` và `report.json` ghi lớp; chạy trên cả 5 chủ đề và chủ đề cá nhân | test `edp-theme`, `edp-api` (auto-edit job), `edp-auto`, e2e |
| 4 | S-13 (đã đo): lớp 4 IoU ≥ 0,85 trên 100 ảnh có nhãn | đã có |
| 5 | Chủ dự án duyệt bằng mắt trên ảnh thật của họ (quần áo có được bắt đúng không; áo cổ cao, áo không tay, đồ trùng màu da, ảnh nhiều người) | `PENDING_OWNER` |

## 4. Giới hạn đã biết

Số đo S-13 trên **ảnh tổng hợp chân dung** (FaceSynthetics: nhãn clothing là phần ngực trở lên), chưa trên RAW thật; mặt nạ 256×256 thô (cọ sửa được); ảnh chụp toàn thân, đồ chồng nhiều lớp, đồ phản quang, áo cùng màu da, ảnh nhiều người chưa đo; ảnh không thấy quần áo (chân dung cận mặt) thì vùng gần rỗng; chưa GPU parity riêng cho lớp `clothes` (engine xử lý mặt nạ theo khóa chung, kiểm bằng CPU tham chiếu); chưa so Rust với numpy độc lập cho mặt phẳng `clothes` (chỉ unit test và đo S-13 bằng numpy). Chưa có Tóc và chưa có vùng này ở chế độ AI.
