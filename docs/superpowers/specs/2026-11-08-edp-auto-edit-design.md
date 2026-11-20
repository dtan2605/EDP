# EDP – Công cụ auto-edit ảnh RAW theo chủ đề tone màu: Thiết kế

Ngày: 2026-11-08 · Trạng thái: chờ duyệt

## 1. Mục tiêu và phạm vi

Người dùng đưa ảnh RAW (Canon, Nikon, Sony, Fuji, Lumix, Leica, Hasselblad và các hãng khác) vào web app, chọn một **chủ đề tone màu**. Hệ thống tự edit theo chủ đề đó. Sau đó người dùng có thể yêu cầu chỉnh một phần nhỏ (màu da, nền) và kéo slider để tinh chỉnh. Kết quả xuất ra JPEG, PNG, WebP hoặc giữ dạng RAW để đưa sang Photoshop/Affinity.

**Đã chốt:**

| Hạng mục | Quyết định |
|---|---|
| Nền tảng | Web app + backend xử lý |
| Engine edit | Preset/LUT + phân tích ảnh (không dùng AI học style trong MVP) |
| Kiến trúc | Hướng C: engine Rust + wgpu/WGSL, chạy native trên server và WASM/WebGPU trên trình duyệt |
| Quy mô | Cá nhân / studio nhỏ, 1–20 user |
| Định dạng xuất | JPEG, PNG, WebP, TIFF 16-bit, Linear DNG (bake), DNG gốc + XMP + .cube |

**Ngoài phạm vi MVP:** AI học style từ dataset, multi-tenant/billing, autoscale GPU, app desktop.

## 2. Kiến trúc tổng thể

```
Browser (React + TS)                     Server (Rust, axum)
 Chọn chủ đề · Slider · Mask UI    REST   API · Job queue (SQLite)
 Before/After                    ──────►  Storage (local/S3)
 edp-engine.wasm (WebGPU)        WebSocket  ├─ edp-raw      decode RAW (LibRaw) → linear float16
 → preview realtime                         ├─ edp-engine   pipeline wgpu/WGSL (lõi dùng chung)
                                            ├─ edp-analyze  phân tích ảnh, chọn tham số theo Theme
                                            ├─ edp-mask     ONNX: da, nền, chủ thể
                                            └─ edp-export   JPEG/PNG/WebP · TIFF16 · DNG · XMP · .cube
```

### Luồng dữ liệu

1. Upload RAW. `edp-raw` decode một lần ra ảnh linear float16, sinh proxy khoảng 2MP rồi cache.
2. `edp-analyze` chuẩn hóa phơi sáng và cân bằng trắng, ghép với Theme để tạo **Recipe**.
3. Slider chỉ sửa Recipe. Trình duyệt render proxy bằng WASM. Server render full-res bằng cùng shader WGSL.
4. Chỉnh cục bộ (da, nền) dùng mask từ `edp-mask`, lưu như lớp có mask trong Recipe.
5. Export đọc Recipe và xuất đúng định dạng được chọn.

### Nguyên tắc cốt lõi

`edp-engine` là hàm thuần `render(recipe, ảnh) → ảnh`. Mọi nơi render và mọi định dạng xuất đều gọi đúng hàm này. Không có logic màu nằm ngoài engine.

## 3. Techstack

| Lớp | Lựa chọn |
|---|---|
| Lõi engine | Rust, wgpu, WGSL. Build thêm target WASM/WebGPU |
| Decode RAW | LibRaw qua FFI (link động vì giấy phép LGPL/CDDL) |
| Xuất DNG | `dnglab`/`rawler` (Rust) |
| Quản lý màu | Working space linear float16 (ProPhoto hoặc Rec.2020), `lcms2` cho ICC, đầu ra sRGB / Display P3 / AdobeRGB |
| Encode | mozjpeg, libwebp, crate `png`, crate `tiff` (16-bit) |
| Mask AI | ONNX Runtime qua crate `ort` |
| Server | axum + tokio, SQLite qua sqlx (nâng lên Postgres khi cần), hàng đợi job trong process, lưu file local hoặc S3 |
| Frontend | React + TypeScript + Vite, Zustand. Không có WebGPU thì fallback sang render server |
| Hạ tầng | Docker, GPU Vulkan (NVIDIA container toolkit), fallback CPU qua lavapipe |
| Test | cargo test, golden-image test cho engine, Playwright cho UI |

## 4. Recipe và Theme

**Recipe** là JSON có version, là nguồn sự thật duy nhất của mọi phép chỉnh:

```
{ version,
  base:  { exposure, wb:{temp,tint} },
  tone:  { contrast, highlights, shadows, whites, blacks, curve },
  color: { hsl[8 dải], vibrance, saturation, grade:{shadows,mids,highlights} },
  lut:   { id, intensity },
  layers:[ { mask:{type: skin|background|subject|brush}, adjust:{...} } ] }
```

**Theme** là một Recipe mẫu cùng các quy tắc thích ứng theo ảnh. Ví dụ, Theme "film ấm" đẩy tông da trong ngưỡng an toàn và co lại nếu ảnh vốn đã ngả vàng. Slider sửa trực tiếp các trường của Recipe, vì vậy undo/redo và lưu preset không cần cơ chế riêng.

## 5. Xuất file

| Chế độ | Định dạng | Độ chính xác | Ghi chú |
|---|---|---|---|
| **Chính xác (đã bake)** | JPEG, PNG, WebP | Khớp pixel với preview | Đầu ra cuối |
| | TIFF 16-bit (ProPhoto/Rec.2020) | Khớp pixel | Mở được ở mọi phần mềm |
| | Linear DNG đã bake edit | Khớp pixel | Photoshop/Affinity coi như RAW, vẫn chỉnh được exposure/WB trên dữ liệu 16-bit float. Mất mosaic cảm biến gốc |
| **Chỉnh sửa tiếp (xấp xỉ)** | DNG gốc lossless + XMP + .cube | Xấp xỉ | XMP chỉ mang tham số ACR hiểu (exposure, WB, tone curve, HSL, color grading). 3D LUT xuất riêng thành .cube. Mask AI không chuyển được |

XMP không thể khớp tuyệt đối vì ACR/Lightroom dùng công cụ render riêng. UI phải ghi rõ nhãn "xấp xỉ" ở chế độ này.

## 6. Rủi ro và cách xử lý

1. **Độ chính xác khi xuất RAW:** dùng hai chế độ ở mục 5. Spike kiểm chứng Linear DNG với Photoshop và Affinity thật, gồm cả việc ACR có tự áp tone curve mặc định lên Linear DNG hay không.
2. **Máy mới chưa decode được:** quy trình cập nhật LibRaw định kỳ và ma trận hỗ trợ RAW.
3. **Màu RAW sau decode khác Lightroom:** không có camera profile của Adobe, cần hiệu chuẩn theo từng hãng. Đây là phần tốn thời gian nhất.
4. **GPU headless trong Docker:** cấu hình Vulkan và có đường fallback CPU.
5. **File 60–100MP (Hasselblad, Leica):** xử lý theo tile để không tràn VRAM.
6. **Giấy phép:** LibRaw và dnglab link động. Model segmentation phải cho phép dùng thương mại.
7. **Riêng tư và dung lượng:** RAW rất nặng, cần chính sách xóa ảnh và quota cho mỗi user.

## 7. Tài liệu cần viết

1. BRD
2. SRS + diagrams (làm bằng skill `ba-toolkit:srs-analysis`)
3. Kiến trúc + ADR
4. Đặc tả Recipe và Theme (JSON Schema)
5. Đặc tả color pipeline
6. Ma trận hỗ trợ RAW
7. Đặc tả xuất file (ánh xạ Recipe→XMP, cấu trúc Linear DNG, .cube)
8. API (OpenAPI)
9. Mô hình dữ liệu và lưu trữ
10. UI/UX (wireframe, danh sách slider)
11. Mask AI (model, giấy phép, ngưỡng chất lượng)
12. Test plan (golden image, ngưỡng ΔE)
13. Triển khai
14. Bảo mật và riêng tư

## 8. Lộ trình

- **GĐ0, spike kiểm chứng:**
  - decode một file RAW của mỗi hãng bằng LibRaw
  - chạy wgpu headless trên server mục tiêu và so khớp kết quả với WASM/WebGPU
  - mở Linear DNG trong Photoshop và Affinity thật
  - duyệt giấy phép model segmentation
- **GĐ1, lõi:** RAW → proxy → engine (exposure, WB, tone, màu) → xuất JPEG/PNG/WebP/TIFF16.
- **GĐ2, Theme và UI:** phân tích ảnh, chọn Theme, slider, preview WASM, before/after.
- **GĐ3, chỉnh cục bộ:** mask da, nền, chủ thể và các lớp có mask.
- **GĐ4, xuất RAW và màu:** Linear DNG, DNG gốc + XMP + .cube, hiệu chuẩn màu theo hãng.
- **GĐ5, hoàn thiện:** tile cho file 100MP, batch, quota, hardening.

Mỗi giai đoạn sẽ có spec và plan triển khai riêng. Spec này chỉ bao phủ thiết kế tổng thể và GĐ0 là bước tiếp theo.
