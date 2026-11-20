# GĐ1d6c3c — Kết quả: chỉnh màu theo vùng (Saturation, Vibrance, HSL)

Ngày: 2026-11-20. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 7 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-20-edp-gd1d6c3c-layer-color-design.md (duyệt theo chỉ dẫn tự chủ 2026-11-20). Plan: docs/superpowers/plans/2026-11-20-edp-gd1d6c3c-layer-color.md (bảng băm 18 tệp ở `...-manifest.sha256`).

Máy: Windows 11, RTX 3050 Laptop 4 GB; Chrome 157 và Edge 157. Mã do controller viết và kiểm chứng ở `E:\tools\probe\gd1d6c3c`; Haiku 5.5 chép theo bảng băm (18/18 khớp) và chạy lệnh theo plan; controller đọc lại log và chạy lại độc lập (băm, `tsc`, i18n, Vitest, kích thước dist, log Playwright và máy chủ, log `cargo test --workspace`).

## Việc đã làm

Lớp vùng hỗ trợ `adjust.saturation`, `adjust.vibrance` và `adjust.hsl` (8 dải × hue, sat, lum), đạt **AC-FR-020-01** ("giảm saturation của dải cam trên lớp Da thì chỉ vùng da đổi"), điều kiện cho lệnh câu chữ (FR-021). **Ngữ nghĩa:** mỗi phép màu **nhân độ mạnh với trọng số `w = opacity × mặt nạ`** (`apply_saturation(lab, w·s)`, `apply_vibrance(lab, w·v)`, `apply_hsl` với mọi giá trị dải nhân `w`), chuyển Oklab rồi ngược lại, theo thứ tự saturation, vibrance, HSL, ngay sau `temp` và `exposure` của lớp (nên chạy **trước** vùng tông, contrast, đường cong và phép màu toàn cục); `w = 0` không đổi gì (bỏ qua hẳn khối màu nên giống từng bit), `w = 1` đúng bằng phép toàn cục. **Engine:** `PreparedLayer` thêm `sat`, `vib`, `hsl`; WGSL `apply_hsl_layer` (chỉ nằm trong tiền đề của shader có lớp nên shader không có lớp giữ nguyên văn bản) và khối màu trong vòng lớp; uniform `layer_color` (16 × vec4) và `layer_hsl` (128 × vec4). `edp-core`: `unsupported()` chỉ còn từ chối `contrast`, `highlights`, `shadows`, `tint`. **Web:** bảng vùng thêm Saturation, Vibrance và nhóm HSL thu gọn được (ô màu chọn dải, ba thanh); câu ghi chú cuối bảng cập nhật. Không đổi `edp-wasm`, `edp-api`, `edp-auto` (dùng chung engine), schema, API.

## Tiêu chí nghiệm thu (spec mục 4)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `edp-core` chấp nhận ba trường, vẫn từ chối `contrast`, `highlights`, `shadows`, `tint`; lớp tắt bị bỏ qua | **PASS** | `edp-core` lib 55 passed (test `check_supported_*` cập nhật) |
| 2 | CPU tham chiếu | **PASS** | 5 test mới ở `reference/layers.rs` (`edp-engine --lib reference::layers`: 10 passed): `w = 1` bằng phép toàn cục (lệch < 1e-9 trên 5 bộ giá trị × 6 màu); `w = 0` và opacity 0 không đổi từng bit; đơn điệu theo `w` (11 mức); thứ tự `temp`, `exposure`, rồi màu và thứ tự lớp; dải cam chỉ giảm bão hòa màu cam (chroma cam giảm > 40%, xanh dương đổi < 2%) |
| 3 | GPU so CPU; tile từng bit; golden cũ không đổi | **PASS** | `layer_color_parity` 4 passed: 6 ca × 2 ảnh × 3 backend (NVIDIA Vulkan, NVIDIA D3D12, WARP) ΔE2000 tối đa **0,101654**, lệch 8-bit tối đa **1**; tile 37×23 và 100×7 giống từng bit trên 3 backend; điểm ảnh có mặt nạ 0 **giống từng bit** ảnh không có lớp; lớp chỉ có exposure và temp giữ đường cũ; `brush_layers_parity` 5 passed (ΔE2000 tối đa 0,100781 trước đó); toàn bộ `edp-engine` 169 passed 0 failed (golden không đổi) |
| 4 | AC-FR-020-01 trên ảnh thật | **PASS** | e2e: lớp Da giảm Orange saturation −80 và Saturation −40: **71293** điểm ảnh đổi, chỉ **0,22%** nằm ngoài vùng Da (ngưỡng 10% của d6c3a) |
| 5 | Hồi quy | **PASS** | `cargo test --workspace` **489 passed, 0 failed** (64 bộ; d6c3b2: 480); Vitest **312** (22 tệp; 303 + 9); `tsc` 0; i18n **349**; Playwright **42/42** (21 mỗi trình duyệt; 46,5 phút); `edp-api --test previews` 20 passed; WASM 715454 byte (d6c2b: 713296, tăng do shader); giấy phép runtime 11 gói 0 ngoài nhóm thoáng; tương phản thoát 0; log máy chủ 1932 dòng: mật khẩu, `argon2`, `edp_session=`, đuôi RAW, 5xx: 0; `/masks` 200 (24) và 304 (10), `/preview` 200 (22) |
| 6 | e2e thật (Chrome và Edge, RAW thật) | **PASS** | vùng Da: số đo ở dòng 4; vùng Nền: Vibrance +60 đổi **276326** điểm ảnh, 0% ngoài vùng; vùng tự vẽ (Saturation +50, Blue luminance +30, Orange hue +40): 15724 điểm ảnh đổi, **0,01%** ngoài vùng; Editor (WASM) so xem trước máy chủ (`blocks4`) mean **0,778**, p95 **2**, max 9; Undo đưa Saturation vùng tự vẽ về 0; tải lại trang ảnh giống hệt; xuất JPEG 200 (với `edp-auto` bản release dựng lại); axe 0 serious; không tràn ngang |
| 7 | Duyệt bằng mắt của chủ dự án | **PENDING_OWNER** | [GD1d6c3c-huong-dan-duyet-mau-theo-vung.md](GD1d6c3c-huong-dan-duyet-mau-theo-vung.md) |

## Lỗi và bài học

- Bài e2e xuất file thất bại lần đầu vì `edp-auto.exe` bản release còn là bản cũ (chưa hỗ trợ màu theo vùng nên báo `LAYER_ADJUST_UNSUPPORTED`): **mỗi lần đổi engine phải dựng lại `edp-auto` bản release trước e2e** (đã ghi vào plan Task 2 Bước 5).
- Hai lỗi của test (không phải của mã): Undo sau khi tải lại trang bị khóa (lịch sử hoàn tác chỉ sống trong phiên); Recipe máy chủ trả về luôn đủ trường `adjust` (giá trị 0, không phải `undefined`).
- Một test engine cũ (`gpu_matches_cpu_reference_on_real_recovered_highlights...`) cần biến `EDP_HIGHLIGHT_F32`: chạy `cargo test -p edp-engine` trần sẽ hỏng (không phải hồi quy).

## Giới hạn (khai báo)

- Thứ tự áp (phép màu của lớp chạy **trước** vùng tông, contrast, đường cong, phép màu toàn cục) là đề xuất của trợ lý; nếu chủ dự án thấy lệch ý thì chuyển sang giai đoạn màu (việc lớn hơn).
- Cách "nhân độ mạnh với `w`" cho vibrance và HSL là xấp xỉ liên tục hợp lý, không phải pha trộn hai ảnh.
- Uniform `Params` tăng khoảng 2,3 KB; chưa đo ảnh hưởng thời gian dựng.
- Vẫn chưa có `contrast`, `highlights`, `shadows`, `tint` theo vùng (d6c3c2: cần phép tông theo vùng và golden); màu ô HSL, bản dịch tiếng Việt, bước thanh là đề xuất của trợ lý; chủ dự án chưa xem; không HTTPS.
