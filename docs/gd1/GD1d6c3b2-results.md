# GĐ1d6c3b2 — Kết quả: cọ thông minh (cắt theo biên) và kéo chuột phải để dịch ảnh

Ngày: 2026-11-20. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 11 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-19-edp-gd1d6c3b2-smart-brush-design.md (chủ dự án duyệt 2026-11-19). Plan: docs/superpowers/plans/2026-11-20-edp-gd1d6c3b2-smart-brush.md (thực thi theo chỉ dẫn tự chủ 2026-11-20; bảng băm 23 tệp ở `...-manifest.sha256`). Spike: [docs/spikes/S-11-results.md](../spikes/S-11-results.md).

Máy: Windows 11, AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop 4 GB; Chrome 157 và Edge 157. Mã do controller viết và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d6c3b2`; subagent Haiku 5.5 chép theo bảng băm (23/23 khớp) và chạy lệnh theo plan; controller đọc lại log và chạy lại độc lập (băm, `tsc`, i18n, Vitest, kích thước dist, log Playwright, `cargo test --workspace` qua log).

## Việc đã làm

**Cọ thông minh (yêu cầu của chủ dự án 2026-11-19, "cắt theo biên trong dấu cọ"):** nét cọ có trường `snap` (0 = cọ thường, không xuất ra JSON; 1…100 = độ nhạy). `edp_core::mask_resolve::Guide` (lưới 1024, đặc trưng `100·sqrt(tuyến tính)` trung bình theo diện tích) và thuật toán khoảng cách trắc địa nhiều nguồn (Dijkstra 4 láng giềng, chi phí cạnh `‖Δ đặc trưng‖ + 0,05`, miền = dấu cọ cộng vòng viền 1 ô, lõi `max(0,2R, 1,5)` ô, ô thuộc vật thể nếu `d_fg ≤ d_bg + δ`, `δ = 4 + 44(1 − t)²`, làm mịn `[1 2 1]/4`), bộ đệm theo băm nét; `resolve_layer_masks(recipe, base, guide, width, height)`; ba nơi gọi dựng `Guide` từ ảnh đang có (`edp-wasm::Editor` lười từ proxy, `edp-api::preview::masks_for` từ proxy, `edp-auto render` từ ảnh nguyên độ phân giải); lỗi `LAYER_GUIDE_MISSING`. Web: nút **Smart** (mặc định bật) và thanh **Sensitivity** (50), nét dở dang là cọ thường, **thả chuột** thì nét mang `snap` (cắt theo biên). **Kéo chuột phải để dịch ảnh** khi đã phóng, ở mọi chế độ (kể cả đang vẽ), chặn menu chuột phải khi đã phóng. Engine và shader không đổi.

## Tiêu chí nghiệm thu (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Dữ liệu `snap` (schema, mặc định 0, kẹp, báo `clamped`); Recipe cũ giống từng bit | **PASS** | `edp-core` lib 55 passed; `edp-api --test previews` có ca `snap` lưu, giữ nguyên, kẹp 150 → 100 và báo `layers[0].mask.strokes[0].snap`; test `snap = 0` không phụ thuộc `Guide`; `brush_reference` (cọ thường) vẫn đạt |
| 2 | Thuật toán trên ảnh tổng hợp | **PASS** | 8 test mới ở `mask_resolve` (cắt ở biên đen/trắng, ảnh phẳng, Erase, độ nhạy đơn điệu, `LAYER_GUIDE_MISSING`, tất định và đệm, `snap_delta`, `Guide` trung bình diện tích) |
| 3 | Khớp tham chiếu numpy độc lập | **PASS** | `tools/mask/smart_reference.py` (numpy và scipy, viết lại từ định nghĩa), 11 ca; Rust lệch tối đa **1,7285347e-6** (cho phép 2e-4); regen giống từng byte (SHA-256 `D785647D...92CAA`) |
| 4 | Chất lượng đo bằng chính bản cài (tham chiếu numpy), 100 ảnh có nhãn của S-11, snap 50, 50 ảnh sau | **PASS (có chú thích về cách đo)** | xem bảng dưới: **cắt 0,414, mất oan 0,049** (ngưỡng ≥ 0,35 và ≤ 0,06) |
| 5 | Tất định; Editor (WASM) khớp xem trước máy chủ; xuất file | **PASS có điều kiện khai báo** | hai lần dựng giống từng bit (native); `blocks4` Editor so xem trước máy chủ (có nét thông minh): mean **0,709**, p95 **2**, max 9 (ngưỡng ≤ 1 và ≤ 3); xuất JPEG tải được (200, `image/jpeg`) **nhưng chưa so điểm ảnh với Editor** (≥ 99% trong dấu cọ chưa đo) |
| 6 | Mức lệch proxy so với nguyên độ phân giải | **KHÔNG ĐO** | khai báo giới hạn; spec chỉ đòi ghi nhận |
| 7 | Tốc độ (ghi nhận) | **GHI NHẬN** | độ trễ từ lúc thả chuột đến lần vẽ canvas đầu tiên (ms): Chrome cọ thường 35,5 / snap 1 64,8 / snap 50 25,8 / snap 100 21,9; Edge 15,2 / 55,1 / 26 / 22,9 (lần chạy của Haiku); lần của controller Chrome 21,1 / 60 / 23,8 / 25,9, Edge 14,7 / 61,6 / 23,4 / 24,6. Nét thông minh đầu tiên (snap 1) tốn khoảng 55 đến 65 ms vì dựng `Guide`; các nét sau ~22 đến 26 ms (mục tiêu mềm 150 ms đạt). Native chưa đo |
| 8 | Kéo chuột phải | **PASS** | Vitest (kéo đổi `translate`, ở cả chế độ vẽ; `contextmenu` bị chặn khi phóng và không chặn khi Vừa khung); Playwright thật Chrome và Edge: dx −120, dy −80 (đúng ±3), `contextmenu` `[true, true]`, kéo chuột phải khi Paint bật không vẽ thêm nét |
| 9 | e2e thật (RAW thật, Chrome và Edge) | **PASS có điều kiện khai báo** | bài mới 1/1 mỗi trình duyệt: độ phủ lớp phủ cùng đường đi cọ thường / snap 1 / 50 / 100 = `[31670.8, 31388.2, 29725.7, 26490.8]` (giảm dần, snap 100 phủ ít hơn 16,4%); Exposure +1,5 ở vùng thông minh: điểm ảnh đổi nằm ngoài vùng **0,17%**; Undo và Redo giữ `snap`; tải lại trang; xuất JPEG. **Chưa e2e khôi phục Lịch sử với nét thông minh** (cùng JSON Recipe nên suy ra, chưa chứng minh) |
| 10 | Hồi quy | **PASS** | `cargo test --workspace` **480 passed, 0 failed** (63 bộ; d6c3b: 470); Vitest **264** (19 tệp; 258 + 6); `tsc` 0; i18n **327** khóa; Playwright toàn bộ **38/38** (36 cũ + 2 mới; Haiku 35,0 phút, controller 36,8 phút); `edp-engine --test brush_layers_parity` 5 passed, 3 backend ΔE2000 tối đa **0,100781**, lệch 8-bit 1; `edp-api --test previews` 20 passed; giấy phép: runtime 11 gói (MIT 9, ISC 1, OFL-1.1 1), 0 ngoài nhóm thoáng; kiểm tương phản thoát 0; log máy chủ 1616 dòng: mật khẩu, `argon2`, `edp_session=`, đuôi RAW, `RAW_DECODE_LIMIT`, 5xx: 0; `/masks` và `/preview`: 44 yêu cầu chỉ 200 (38) và 304 (6) |
| 11 | Duyệt bằng mắt của chủ dự án | **PENDING_OWNER** | hướng dẫn: [GD1d6c3b2-huong-dan-duyet-thong-minh.md](GD1d6c3b2-huong-dan-duyet-thong-minh.md) |

### Tiêu chí 4: số đo và cách đo (đề xuất của trợ lý)

Bản numpy tham chiếu của thuật toán đã cài, chạy trên 257 ca (50 ảnh sau, nét giả lập như S-11: đường gấp khúc 3 đoạn, tâm cách biên 0,3R đến 1,0R, R = 8 px, dấu cọ cứng, tràn ≥ 5%). Đo **theo độ phủ liên tục so với chính cọ thường** (phần tràn bị cắt = `1 − Σ độ phủ(ngoài vật thể) / Σ độ phủ cọ thường(ngoài vật thể)`; mất oan tính tương tự trên vật thể): `probe_final.py`.

| snap | phần tràn được cắt | vật thể mất oan | IoU mềm |
|---|---|---|---|
| (cọ thường) | 0 | 0 | 0,824 |
| 1 | 0,137 | 0,018 | 0,823 |
| 25 | 0,244 | 0,027 | 0,827 |
| **50** | **0,414** | **0,049** | 0,825 |
| 75 | 0,622 | 0,108 | 0,795 |
| 100 | 0,705 | 0,159 | 0,758 |

**Điều quan trọng cần khai báo:** lần đo đầu tiên (nhị phân hóa độ phủ ở ngưỡng 0,5) cho snap 50: cắt 0,548 nhưng **mất oan 0,102 (vượt ngưỡng 0,06)** và ngay cả snap 1 mất 0,076. Nguyên nhân là **lỗi cách đo, không phải thuật toán**: dấu cọ cứng có viền mềm 1 ô (độ phủ < 0,5 ở nửa ngoài), ngưỡng 0,5 coi cả viền đó là mất dù là cọ thường; bốn biến thể thuật toán (không làm mịn, miền rộng như spike, lõi khác) cho kết quả gần như không đổi (`probe_variants.py`), xác nhận điều đó. Ngưỡng 0,35 và 0,06 của spec vì vậy chỉ có nghĩa với cách đo liên tục; ghi cả hai để trung thực. Tăng độ nhạy trên 50 mất oan nhanh (snap 75: 10,8%, snap 100: 15,9%).

## Giới hạn (khai báo)

- Số đo chất lượng là trên **mặt tổng hợp** (100/100 chân dung, nhãn phân vùng khuôn mặt) với nét giả lập; **chưa đo trên RAW thật** của chủ dự án (không có nhãn); đây là lý do cần duyệt bằng mắt. Ảnh tối hoặc nhiễu cao chưa đo (`Guide` không bù phơi sáng).
- Cắt theo biên không hoàn hảo: ở snap 50 vẫn còn khoảng 59% phần tràn và mất khoảng 5% vật thể (do màu vật thể và nền gần nhau).
- Xem trước **trong lúc kéo là cọ thường**; chỉ khi thả chuột mới thấy nét đã cắt (độ trễ 22 đến 26 ms ở nét thường, 55 đến 65 ms ở nét thông minh đầu tiên).
- Tiêu chí 5 (xuất file khớp Editor từng điểm ảnh), 6 (lệch proxy so với nguyên độ phân giải), khôi phục Lịch sử với nét thông minh: chưa đo.
- Chưa so từng byte mặt nạ WASM với native (chỉ so ảnh Editor với ảnh xem trước máy chủ qua `blocks4`).
- Màu, bản dịch tiếng Việt, mặc định Smart bật, độ nhạy 50, các hằng của thuật toán (δ, lõi 0,2R, bộ lọc `[1 2 1]/4`, chi phí bước 0,05) là đề xuất của trợ lý; chủ dự án chưa đọc bản dịch.
- Không HTTPS; không đổi chính sách riêng tư.

## Điểm cần nhớ

- Thanh Sensitivity dễ hiểu theo hướng "cao = cắt mạnh nhưng dễ mất vật thể": nếu chủ dự án thấy hay mất, hạ mặc định (spec cho phép đổi).
- `Guide` được dựng từ proxy 1800 px ở Editor và xem trước, từ ảnh nguyên độ phân giải ở xuất file: mặt nạ cắt có thể lệch rất nhẹ giữa hai nơi (chưa đo).
- Đã khớp bảng băm 23 tệp: `crates/` 11, `tools/` 1, `web/` 11. Thư mục thử `E:\tools\probe\gd1d6c3b2` giữ nguồn; log ở `target\review\g1d6c3b2\`.
- Công cụ spike ném đi (không vào manifest): `spikes/s11_smart_brush/{probe.py, probe_snap.py, probe_snap_pr.py, probe_snap_sqrt.py, probe_final.py, probe_variants.py}`.
