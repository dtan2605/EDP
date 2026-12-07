# GĐ1d15 — Xóa vật thể và bù nền (FR-040): kết quả

Ngày: 2026-11-25 → 2026-11-26. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (`PENDING_OWNER`, AC-FR-040-01 và AC-FR-040-03).** Spec: [2026-11-25-edp-gd1d15-object-removal-design.md](../superpowers/specs/2026-11-25-edp-gd1d15-object-removal-design.md); plan: [2026-11-25-edp-gd1d15-object-removal.md](../superpowers/plans/2026-11-25-edp-gd1d15-object-removal.md); spike: [S-15](../spikes/S-15-results.md). Yêu cầu: FR-040 (CR-005, DEC-038, baseline v0.12 APPROVED, DEC-039).

## Đã làm
- **`edp-core`:** `HealMethod {Lama, Smooth}`, `HealOp`, `Recipe.heal` (tối đa 50 op, 1–50 nét mỗi op, chỉ `add`), kiểm và kẹp; Recipe không có `heal` giống từng byte; schema.
- **Crate mới `edp-inpaint` (chỉ native):** `LamaModel` (tract-onnx, ghim SHA-256), `harmonic_fill` (SOR), `choose_method` (độ lệch chuẩn luma trên vành 3–15 px ngoài mép lỗ, < 6 → `smooth`), `heal_image` (mặt nạ từ nét, vùng cắt 512, mã hóa `k`, vá, giải mã, dán chỉ trong `alpha > 0`). Công cụ duyệt `examples/heal_review.rs` + `tools/inpaint/heal_review.py`; tham chiếu numpy `tools/inpaint/harmonic_reference.py`.
- **`edp-api`:** nạp LaMa lúc `serve` (thiếu tệp chỉ cảnh báo), `POST /v1/images/{id}/heal/method`, `GET /v1/images/{id}/proxy?heal=1` (đệm theo tiền tố op để Undo/Redo dùng lại, ETag, 304, 503 `INPAINT_MODEL_UNAVAILABLE`), xem trước, mặt nạ, xem trước chủ đề dùng proxy đã xóa.
- **`edp-auto render`:** áp `heal` trên ảnh nguyên độ phân giải ngay sau giải mã (cùng EV với mặt nạ), `timings.heal`, mã `EXPORT_INPAINT`.
- **Web:** công cụ **Remove** (VI "Xóa vật thể") ở thẻ Adjust, nhóm Retouch: tô → máy chủ chọn phương pháp → thêm op (một bước Undo) → tải proxy đã xóa; lớp phủ và trạng thái chờ; danh sách "Removed objects" (đổi Detail/Smooth, bật/tắt, xóa); i18n EN/VI.
- **Mô hình:** `models/lama_fp32.onnx` (Carve/LaMa-ONNX, Apache-2.0, SHA-256 1faef530…68d6, 208 MB), **không vào git** (`.gitignore`), nguồn và băm ở `models/MODEL.md`.

## Số đo (tôi chạy lại độc lập)
- `edp-core` 77 test đạt; `edp-inpaint` (release) đạt toàn bộ: `harmonic_fill` khớp numpy lệch tối đa 2,98e-8; **LaMa qua tract khớp onnxruntime** trên 5 vùng ảnh thật lệch tuyệt đối tối đa 0,0049 (thang 0..255; ≤ 1 bậc 8-bit ở ≤ 0,013% điểm ảnh); `edp-api --lib` 50, `--test heal` 6 (gồm LaMa thật), hồi quy `--test previews` 25; `edp-auto render` 3.
- **Ảnh JPEG của chủ dự án qua đường Rust thật** (`heal_review`, 5568×3712): con ruồi trên váy tự chọn `smooth`, xóa trong **0,09 s**, sạch khi phóng 3 lần; sợi tóc, ngón tay sát tóc, môi, má tự chọn `lama`, mỗi op 9,0–9,7 s, nhìn liền mạch; **0 điểm ảnh đổi** ngoài vùng ảnh hưởng (trên 20,4 triệu điểm). Bảng: `target\review\g1d15\fly2\heal_review_sheet.jpg`.
- Web: `tsc` sạch, Vitest **739** đạt (44 tệp). Playwright thật (Chrome, RAW thật, mô hình thật) **13/13**: `[d15]` (tô một nét, vùng tô đổi > 200 điểm, góc xa lệch ≤ 1 bậc, Undo bỏ op, Redo trả lại, xuất JPEG thành công) và hồi quy `d10`, `d10c`, `d10d`, `d12` ×3, `d14` ×4, `d6b`, `d8a`. Edge chưa chạy; `cargo test --workspace` không chạy cả bộ.

## Lỗi tìm được và đã sửa
- Bản cài đầu đo vành chọn phương pháp từ mép lỗ **thêm** bán kính nét (gấp đôi spike) nên vành chạm nền tối và con ruồi bị chọn `lama` (9,4 s, có nguy cơ vòng tròn lệch tông). Đã sửa thành vành 3–15 px ngoài mép lỗ; spec ghi lại.

## Giới hạn và việc mở
- **Chậm với `lama`** (khoảng 9–10 s mỗi op trên CPU; xuất nguyên độ phân giải chạy lại mỗi op). `smooth` gần như tức thì.
- Không dựng lại chính xác phần lớn bị che (cả con mắt), chữ, hình in; vùng vá ở tệp xuất có thể khác chi tiết so với xem trước (độ phân giải khác); vùng sáng vượt 1,0 bị kẹp trong vùng vá.
- Ảnh có con ruồi mới thử ở dạng **JPEG** chủ dự án gửi (đường Rust thật, không qua giải mã RAW); bài e2e dùng RAW thật nhưng tô ở vùng bất kỳ. Thử trên RAW của chính ảnh có con ruồi cần chủ dự án tải RAW đó.
- Mỗi lần thả chuột là một op; chưa có phím Esc để thoát công cụ; lớp phủ chưa kiểm bằng mắt.
- Điều khoản dữ liệu huấn luyện của LaMa (Places2) chưa rõ, chưa có tư vấn pháp lý (RISK-012).

## Cách duyệt bằng mắt
Máy chủ thử `http://127.0.0.1:18195`. Mở một ảnh ở Editor → thẻ **Adjust** → nhóm **Retouch** → **Remove**; tô lên vật thể nhỏ (ví dụ đốm, côn trùng, rác), chờ "Removing…" (vùng phẳng gần như tức thì, vùng có chi tiết khoảng 10 s); phóng 100% xem mép; thử Undo/Redo, đổi Detail/Smooth, tắt/xóa trong danh sách; xuất JPEG xem phần đã xóa có trong tệp.
