# GĐ1d15 — Xóa vật thể và bù nền (FR-040): thiết kế

Ngày: 2026-11-25. Nguồn: FR-040 (CR-005, DEC-038, v0.12 nháp), spike S-15 ([S-15-results.md](../../spikes/S-15-results.md)). Chủ dự án chọn giữ `tract-onnx` (ADR-012) và chấp nhận khoảng 10 đến 16 giây mỗi lần xóa trên CPU. Thực thi theo chỉ dẫn tự chủ 2026-11-20.

## 1. Nguyên tắc
- **Xóa áp lên ảnh nguồn tuyến tính, trước mọi chỉnh sửa** (cân bằng trắng, phơi sáng, lớp vùng, hiệu ứng đều chạy sau trên ảnh đã xóa). Vì vậy engine CPU, WGSL và `edp-wasm` **không đổi**; Editor chỉ cần nhận proxy đã xóa.
- **Ngoài vùng tô không đổi:** chỉ dán trong vùng tô (mép mềm theo độ cứng nét cọ).
- **Phương pháp lưu trong Recipe** (chọn một lần khi tạo, không chọn lại khi xuất) để xem trước và xuất dùng cùng cách: `lama` (vùng có cấu trúc) hoặc `smooth` (nội suy điều hòa, vùng phẳng). S-15: `smooth` sạch hơn Telea ở nền phẳng (con ruồi trên váy), LaMa tốt nhất ở tóc, tay, môi, mi mắt.
- **Chạy cục bộ, chỉ native** (như `edp-mask`): mô hình LaMa float32 (`Carve/LaMa-ONNX` `lama_fp32.onnx`, Apache-2.0, SHA-256 `1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6`, 208 044 816 byte) nạp bằng `tract-onnx`, kiểm băm khi nạp. Tệp mô hình ở thư mục mô hình (`EDP_MODEL_DIR`, mặc định `models/`), **không đưa vào kho** (quá lớn); `models/MODEL.md` ghi nguồn tải và băm.

## 2. Dữ liệu (Recipe)
`Recipe.heal: Vec<HealOp>` (tối đa 50; rỗng thì không xuất JSON), theo thứ tự áp:
```json
{ "id": "h1", "enabled": true, "method": "lama",
  "strokes": [ { "mode": "add", "radius": 40, "hardness": 80, "pts": [7650, 9130, 7660, 9140] } ] }
```
- `id`: chữ, số, `-`, `_`, 1 đến 32 ký tự, duy nhất. `method`: `lama` | `smooth`. `strokes`: dùng lại kiểu `Stroke` của lớp vùng (tọa độ và bán kính theo phần mười nghìn; chỉ `mode: add`; `snap` bỏ qua), 1 đến 50 nét, tổng điểm theo giới hạn chung của Recipe. Lỗi → 422 `RECIPE_INVALID`.
- `Recipe::has_heal()` = có op `enabled` có nét.

## 3. Thuật toán (crate mới `edp-inpaint`, chỉ native)
Cho ảnh tuyến tính Rec.2020 `img` (W×H, proxy hoặc nguyên độ phân giải), lần lượt từng op `enabled`:
1. **Mặt nạ:** rải các nét trên lưới W×H bằng hàm phủ nét có sẵn của `edp_core::mask_resolve` (cùng công thức bán kính, độ cứng) → `cov` ∈ [0,1]; lỗ `hole = cov > 0,02` nở thêm `max(2, 0,1·r_px)` px (`r_px` bán kính nét theo px); vùng dán `alpha = clamp(cov·1,25, 0, 1)` nở cùng mức rồi làm mềm 2 px.
2. **Vùng cắt:** khung bao `hole` nở thêm `max(32, bbox)` mỗi phía, kẹp trong ảnh; nếu cạnh dài khung ≤ 512 thì lấy khung vuông 512 quanh tâm (kẹp trong ảnh; ảnh nhỏ hơn 512 thì độn phản chiếu); nếu lớn hơn thì khung vuông cạnh `S`, thu về 512 bằng trung bình theo diện tích, kết quả phóng lại `S` bằng song tuyến.
3. **Mã hóa cho mô hình:** `k = min(2^ev, 1/p99)` với `p99` = phân vị 99,5 của `max(R,G,B)` trên vành ngoài lỗ (≥ 1e-6), `ev` = EV chuẩn hóa (`mask_ev` của revision; như mặt nạ); đổi Rec.2020 → sRGB, `x·k` kẹp [0,1], mã hóa sRGB.
4. **Vá:** `lama`: chạy mô hình (đầu vào ảnh [0,1] NCHW và mặt nạ {0,1}, đầu ra thang 0..255); `smooth`: nội suy điều hòa (Laplace, giữ biên là điểm ngoài lỗ) trên vùng cắt, lặp Gauss–Seidel/SOR đến khi thay đổi lớn nhất < 1e-4 hoặc tối đa 5000 vòng.
5. **Giải mã và dán:** sRGB → tuyến tính → chia `k` → Rec.2020; `img = img·(1 − alpha) + fill·alpha` chỉ trong khung; ngoài `alpha > 0` không đổi từng bit.
6. **Chọn phương pháp khi tạo op** (`choose_method(img, strokes)`): độ lệch chuẩn luma 8-bit (đã mã hóa như bước 3) trên vành **3 đến 15 px ngoài mép lỗ** (tương đương `r_px+3 < d ≤ r_px+15` tính từ tâm nét như S-15; sửa 2026-11-25 vì bản cài đầu đo từ mép lỗ thêm r_px nên vành chạm nền tối và chọn nhầm `lama` cho con ruồi), đo trên **proxy**: < 6 → `smooth`, ngược lại `lama` (S-15: ngưỡng 6, đề xuất của trợ lý). Người dùng đổi được.
Tất định: cùng ảnh, cùng op, cùng mô hình cho cùng kết quả (tract CPU).

## 4. Máy chủ (`edp-api`)
- `POST /v1/images/{id}/heal/method` `{strokes}` → `{method}` (tính trên proxy, không lưu; < 1 s).
- `GET /v1/images/{id}/proxy?heal=1`: proxy đã áp mọi op `heal` của Recipe mới nhất (cùng định dạng `EDPPROXY`); không có op thì như proxy gốc. Đệm `images/<id>/cache/heal-<băm>.f16` theo băm nối tiếp các op (op thứ n dùng kết quả n−1 nên Undo/Redo dùng lại đệm), `ETag` theo băm. Dùng chung semaphore xem trước; mô hình LaMa nạp lúc `serve` (thiếu tệp thì xóa vật thể báo 503 `INPAINT_MODEL_UNAVAILABLE`, phần khác vẫn chạy).
- `GET /preview` và `GET /masks` dùng proxy đã xóa (mặt nạ AI tính trên ảnh đã xóa).
- Xuất: `edp-auto render` áp `heal` trên ảnh nguyên độ phân giải ngay sau giải mã (trước mặt nạ và render), nạp LaMa từ `--models`; `report.json` thêm `heal_s`. Cùng op, cùng phương pháp; khác độ phân giải nên chi tiết trong vùng vá có thể khác xem trước (ghi giới hạn).
- `.cube`: ảnh nền `.base.tif` có phần đã xóa (xóa nằm trong ảnh nguồn); `.cube` không đổi.

## 5. Giao diện (`web/`)
- Công cụ **Remove** (VI "Xóa vật thể") ở thẻ **Adjust**, nhóm "Retouch": bật công cụ → con trỏ cọ (cỡ cọ, độ cứng; dùng lại `BrushLayer`), tô lên vật thể, thả chuột → hỏi `heal/method` → thêm op vào Recipe (**một bước Undo**) → tự lưu → tải `proxy?heal=1` → `editor.set_image(...)` → render. Trong lúc chờ: lớp phủ tô đậm vùng đang xóa và dòng "Removing… (about 15 s)"; các thao tác khác vẫn dùng được.
- Danh sách "Removed objects": mỗi op một dòng (số thứ tự, phương pháp Auto: "Detail"/"Smooth" đổi được, bật/tắt, xóa). Bật/tắt, xóa, đổi phương pháp đều là một bước Undo và tải lại proxy.
- Lệnh từ khóa và AI: không trong lát này.

## 6. Tiêu chí (FR-040)
1. `edp-core`: `HealOp` đọc/ghi JSON, kẹp/kiểm giới hạn, schema; không có op thì Recipe cũ giống từng byte.
2. `edp-inpaint`: (a) điểm ảnh ngoài `alpha > 0` **không đổi từng bit**; (b) `smooth` khớp bản numpy tham chiếu (lệch ≤ 1e-4 trên vùng cắt thử); (c) LaMa qua tract khớp onnxruntime trên 5 vùng cắt của S-15 (đo ở `s15_parity.py`, ghi số); (d) trên ảnh của chủ dự án: chọn tự động ra `smooth` cho con ruồi và `lama` cho tóc/ngón tay; MAE trong vùng ở các điểm thử S-15 không tệ hơn số S-15 quá 10%.
3. `edp-api`: `heal/method`, `proxy?heal=1` (đệm, ETag, 503 khi thiếu mô hình), xem trước dùng proxy đã xóa; test.
4. `edp-auto render`: ảnh xuất có phần đã xóa; ngoài vùng tô so với render không xóa: lệch ≤ 1 bậc 8-bit.
5. Web: Vitest; e2e thật (Chrome): tô lên một điểm của ảnh có người, chờ, ảnh đổi trong vùng tô, ngoài vùng không đổi (≤ 1 bậc ở khối 4×4 cách xa mép), Undo về như cũ, xuất JPEG có phần đã xóa.
6. Chủ dự án duyệt bằng mắt (AC-FR-040-01, 03) trên ảnh con ruồi và chỗ khó (`PENDING_OWNER`).

## 7. Giới hạn khai báo trước
Chậm (10–16 s mỗi op trên CPU; xuất nguyên độ phân giải chạy lại mỗi op); không dựng đúng phần lớn bị che, chữ, hình in; vùng vá ở xuất có thể khác chi tiết so với xem trước (độ phân giải khác); vùng sáng vượt 1,0 bị kẹp trong vùng vá; điều khoản dữ liệu huấn luyện chưa rõ (RISK-012); VRAM không dùng (CPU).
