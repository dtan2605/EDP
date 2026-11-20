# GĐ1d6c3c — Chỉnh màu theo vùng: Saturation, Vibrance, HSL cho lớp vùng

Ngày: 2026-11-20. Trạng thái: **bản nháp, duyệt theo chỉ dẫn tự chủ của chủ dự án (2026-11-20)**. Dựa trên: SRS **FR-020** (AC-FR-020-01: "Given lớp Da, when giảm saturation của dải cam, then chỉ vùng da thay đổi"; AC-FR-020-02: tối đa 16 lớp), `docs/specs/recipe-theme.md` mục 3 (`layers[].adjust.*` "như trên, không có curve, grade, lut"), spec GĐ2g (lớp vùng, engine chỉ `exposure` và `temp`), spec GĐ1d6c3a và GĐ1d6c3b2. Không đổi baseline BRD, SRS, Diagrams (v0.10 APPROVED): d6c3c làm cho Recipe và engine đạt đúng FR-020 đã duyệt (hiện chưa đạt AC-FR-020-01).

## 1. Mục tiêu và phạm vi

**Chọn việc này vì:** (1) AC-FR-020-01 chưa đạt (engine từ chối `adjust.hsl`, `adjust.saturation`, `adjust.vibrance` của lớp: `LAYER_ADJUST_UNSUPPORTED`); (2) lệnh câu chữ FR-021 ("da đỏ quá" → giảm bão hòa dải đỏ và cam của lớp Da) cần đúng các thanh này; (3) chủ dự án muốn chỉnh theo vùng (d6c3a, d6c3b, d6c3b2).

**Trong phạm vi:** engine hỗ trợ ba nhóm thanh của lớp vùng, **`saturation`, `vibrance` (−100…+100) và `hsl` (8 dải × hue, sat, lum, mỗi giá trị −100…+100)**, trên cả bản tham chiếu CPU và shader GPU; web thêm các thanh này vào bảng vùng (Saturation, Vibrance, nhóm HSL chọn dải bằng ô màu như HSL toàn cục); tài liệu, test, e2e.

**Ngoài phạm vi (để d6c3c2):** `contrast`, `highlights`, `shadows`, `tint` của lớp (cần phép tông theo vùng); `whites`, `blacks`, đường cong, grading, LUT theo vùng (schema vốn không có); lệnh câu chữ (việc riêng sau d6c3c); đổi công thức màu toàn cục.

## 2. Ngữ nghĩa (engine)

Lớp có trọng số `w = opacity × m(u, v)` (`m` là mặt nạ lấy mẫu song tuyến tính, `invert` thì `1 − m`) như hiện tại. Mỗi lớp áp **theo thứ tự mảng**, tại vị trí hiện nay của lớp (ngay sau cân bằng trắng và phơi sáng toàn cục, trước vùng tông, contrast, đường cong và các phép màu toàn cục): `temp`, `exposure` (như cũ), **rồi các phép màu theo thứ tự saturation, vibrance, HSL** (cùng thứ tự với phép màu toàn cục):

```
nếu lớp có saturation, vibrance hoặc hsl khác 0:
  lab = rec2020_to_oklab(rgb)
  lab = apply_saturation(lab, w × saturation)       (nếu saturation ≠ 0)
  lab = apply_vibrance(lab, w × vibrance)           (nếu vibrance ≠ 0)
  lab = apply_hsl(lab, w × mỗi giá trị hue, sat, lum của 8 dải)   (nếu có dải ≠ 0)
  rgb = oklab_to_rec2020(lab)
```

Cách nhân độ mạnh với `w` (thay vì pha trộn hai ảnh) cho kết quả liên tục theo `w`, `w = 0` không đổi gì, `w = 1` đúng bằng phép toàn cục với cùng giá trị (kiểm bằng test). Dùng **đúng các hàm** của phép màu toàn cục (`coloradj.rs`, và các hàm WGSL tương ứng), tham số lấy từ lớp thay vì từ Recipe toàn cục.

**Hệ quả cần khai báo:** phép màu của lớp chạy **trước** vùng tông, contrast, đường cong và phép màu toàn cục (nên chịu ảnh hưởng của chúng ở sau); không có gamut mapping riêng cho lớp (gamut mapping toàn cục ở cuối vẫn áp).

## 3. Cài đặt

### 3.1 `edp-core`
- `LayerAdjust::unsupported()` (và `check_supported`) **không còn** liệt kê `saturation`, `vibrance`, `hsl`; vẫn từ chối `contrast`, `highlights`, `shadows`, `tint` (`LAYER_ADJUST_UNSUPPORTED`). Khoảng giá trị giữ nguyên (đã kiểm ở `validate_layers`).
- Không đổi Recipe schema (đã có `layers[].adjust.{saturation, vibrance, hsl}`).

### 3.2 `edp-engine` (CPU tham chiếu)
- `PreparedLayer` thêm `sat`, `vib` và `hsl: Option<[HslBand; 8]>` (đã chia 100 theo quy ước của phép toàn cục); `apply_layers` thêm khối màu ở trên. Dùng chung `apply_saturation`, `apply_vibrance`, `apply_hsl` của `coloradj.rs` (đưa các hàm này vào dạng nhận tham số nếu hiện đang đọc từ `ColorOps`).

### 3.3 `edp-engine` (GPU)
- Uniform `Params` thêm `layer_color: array<vec4<f32>, 16>` (x: saturation, y: vibrance, z: có HSL hay không, w: dự phòng) và `layer_hsl: array<vec4<f32>, 128>` (16 lớp × 8 dải, xyz = hue, sat, lum). Vòng lớp trong `push_base_ops` thêm khối màu tương ứng (chuyển Oklab, các hàm WGSL của phép toàn cục nhận tham số, chuyển ngược), chỉ khi lớp có phép màu (nhánh rẽ theo `layer_color`). `OpSig` thêm `layer_color: bool` để các shader không có lớp màu giữ **nguyên mã** (golden hiện có không đổi).
- Giới hạn 16 lớp và kích thước uniform không đổi quy tắc; kiểm giới hạn bộ nhớ uniform của wgpu.

### 3.4 `web/`
- Bảng vùng (`RegionPanel`) thêm **Saturation**, **Vibrance** (−100…+100, bước 1) và nhóm **HSL** (hàng 8 ô màu chọn dải; ba thanh Hue, Saturation, Luminance của dải; ô có chấm khi dải ≠ 0) cho mọi vùng (Da, Nền, Người, vùng tự vẽ), dùng cùng `Slider`, đường kéo và lưu như Exposure, Warmth; chữ EN và VI mới; `regions.ts` thêm điều khiển vùng `saturation`, `vibrance`, `hsl-<dải>-<hue|sat|lum>`; kéo dùng khung tạm như các thanh vùng khác (bỏ phần chi tiết).
- Không đổi `edp-wasm`, `edp-api`, `edp-auto` (dùng chung engine).

## 4. Kiểm chứng và tiêu chí nghiệm thu

1. **`edp-core`:** `check_supported` chấp nhận `saturation`, `vibrance`, `hsl`; vẫn từ chối `contrast` (và `highlights`, `shadows`, `tint`); lớp tắt bị bỏ qua.
2. **CPU tham chiếu:** `w = 0` không đổi pixel; `w = 1` (mặt nạ 1, opacity 100) cho kết quả **đúng bằng** phép màu toàn cục với cùng giá trị (lệch ≤ 1e-9); đơn điệu theo `w`; thứ tự lớp; mặt nạ nửa chừng cho giá trị trung gian.
3. **GPU so CPU:** bộ ca mới (Da: giảm saturation dải cam; Nền: vibrance; vùng tự vẽ: HSL nhiều dải; nhiều lớp phối hợp; `invert`; `opacity`) trên 3 backend native (NVIDIA Vulkan, NVIDIA D3D12, WARP): ΔE2000 tối đa ≤ ngưỡng đang dùng của dự án (`within_tolerance`), lệch 8-bit tối đa 1; render theo tile giống từng bit; **golden hiện có và các test engine cũ không đổi** (OpSig mới tắt).
4. **AC-FR-020-01:** test trên ảnh thật hoặc tổng hợp: lớp Da giảm saturation dải cam chỉ đổi điểm ảnh trong vùng Da (≥ 99% điểm ảnh đổi nằm trong vùng ở e2e).
5. **Hồi quy:** `cargo test --workspace` (480 hiện tại, thêm test mới), Vitest, `tsc`, i18n, Playwright toàn bộ (Chrome và Edge), wasm build (kích thước ghi nhận), giấy phép không đổi, log máy chủ sạch.
6. **e2e thật** (Chrome và Edge, RAW thật): chỉnh Saturation, Vibrance và HSL cho vùng Da và vùng tự vẽ: Recipe lưu đúng, ảnh đổi đúng vùng, **Editor (WASM) khớp xem trước máy chủ** (`blocks4` trung bình ≤ 1, p95 ≤ 3), Undo, tải lại trang, xuất JPEG (edp-auto render) có hiệu ứng; mọi test d6c1 đến d6c2b vẫn đạt.
7. **Duyệt bằng mắt của chủ dự án.**

## 5. Giới hạn và rủi ro (khai báo trước)

- Thứ tự áp (trước tông và phép màu toàn cục) là đề xuất của trợ lý; có thể khác cảm giác so với chỉnh sau tông. Nếu chủ dự án thấy lệch, chuyển phép màu của lớp sang giai đoạn màu (cần đổi cách gắn mặt nạ vào lượt màu, việc lớn hơn).
- Cách "nhân độ mạnh với `w`" cho các phép phi tuyến (vibrance, HSL) là một xấp xỉ liên tục hợp lý, không phải pha trộn hai ảnh; ở mép mặt nạ hiệu ứng nhỏ dần đều.
- Thêm hai bộ tham số uniform: tăng kích thước `Params` (2 KB); chưa đo ảnh hưởng thời gian dựng.
- Chưa có `contrast`, `highlights`, `shadows`, `tint` theo vùng (d6c3c2); chưa có lệnh câu chữ.
- Màu ô HSL, bản dịch, bước thanh là đề xuất của trợ lý; không HTTPS.

## 6. Kế hoạch triển khai (tóm tắt; chi tiết ở plan)

Controller viết và kiểm chứng mã ở thư mục thử `E:\tools\probe\gd1d6c3c` (bản chép của dự án sau d6c2b), Haiku 5.5 chép theo bảng băm và chạy lệnh theo plan, controller kiểm lại độc lập. Thứ tự: (1) `edp-core` + CPU tham chiếu + test; (2) shader GPU và so GPU với CPU trên 3 backend; (3) web (`regions.ts`, `RegionPanel`, i18n) + Vitest; (4) e2e + đo; (5) tài liệu, kết quả, hướng dẫn duyệt.
