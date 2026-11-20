# GĐ1d6c2b — Kết quả: Color grading và Đường cong trong Editor

Ngày: 2026-11-20. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 8 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-20-edp-gd1d6c2b-grading-curve-design.md (duyệt theo chỉ dẫn tự chủ 2026-11-20). Plan: docs/superpowers/plans/2026-11-20-edp-gd1d6c2b-grading-curve.md (bảng băm 16 tệp ở `...-manifest.sha256`).

Máy: Windows 11, RTX 3050 Laptop 4 GB; Chrome 157 và Edge 157. Mã do controller viết và kiểm chứng ở `E:\tools\probe\gd1d6c2b`; Haiku 5.5 chép theo bảng băm (16/16 khớp) và chạy lệnh theo plan; controller đọc lại log và chạy lại độc lập (băm, `tsc`, Vitest, kích thước dist, log Playwright và máy chủ).

## Việc đã làm (chỉ `web/`; không đổi Rust, shader, API, schema; WASM giữ 713296 byte)

- **Nhóm Color grading** (đóng sẵn, giữa HSL và Detail): ba bánh xe Shadows, Midtones, Highlights; mỗi bánh có **đĩa chọn màu** (kéo chuột đặt hue và saturation cùng lúc, nhấp đúp về 0; màu tô theo quy ước hue Oklab của engine), ba thanh Hue (0…360), Saturation (0…100), Luminance (−100…+100) và nút Reset; hai thanh Blending (mặc định 50), Balance; Reset color grading.
- **Trình sửa đường cong** trong nhóm Tone: khung vuông 240 px; nhấn chỗ trống thêm điểm (tối đa 32), kéo điểm, nhấp đúp hoặc Delete xóa điểm giữa, hai đầu chỉ lên xuống, khoảng cách điểm tối thiểu 0,01, phím mũi tên (0,01; Shift 0,05), ô Input và Output, Delete point, Reset curve; mỗi điểm là nút `role="slider"`. `curve.ts` cài lại nội suy Fritsch-Carlson khớp Rust; đường chéo thì không có khóa `curve`.
- `recipeEdit.ts`: điều khiển `grade-<bánh>-<hue|sat|lum>`, `gradeBlending`, `gradeBalance`, `setControls`, `resetWheel`, `resetGrading`; `groupModified` tính cả đường cong và grading (chấm "has changes").

## Tiêu chí nghiệm thu (spec mục 4)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | Dữ liệu (đường Recipe, kẹp, Reset, điểm cong đúng quy tắc, đường chéo không có `curve`) | **PASS** | `grading.test.ts` 21 test thuần |
| 2 | `evalCurve` khớp `eval_curve` của Rust | **PASS** | giá trị đối chiếu do chương trình Rust (`curve.rs` không đổi, biên dịch bằng `rustc`) in ra, 7 bộ điểm × 46 điểm (S, nâng đen, đoạn phẳng, đoạn dốc, hai đầu khác 0 và 1, hai điểm, nhiều điểm): lệch tối đa ≤ 1e-9 |
| 3 | Đĩa: hình học và một bước Undo | **PASS** | Vitest: bốn hướng, tâm, viền, ngoài viền, vòng đi vòng lại; Editor giả: kéo đĩa gửi bản tạm rồi thả = **một** bước Undo, tự lưu đúng đường `color.grade` |
| 4 | Đường cong tương tác | **PASS** | `grading.test.tsx` 18 test: thêm, kéo, xóa, khóa x hai đầu, 0,01, tối đa 32, bàn phím, Input và Output, Reset, aria |
| 5 | Hồi quy | **PASS có điều kiện khai báo** | Vitest **303** (21 tệp; 264 cũ + 39 mới), `tsc` 0, i18n **349**, `vite build` JS **414072**, CSS **25317**, WASM **713296**, giấy phép runtime 11 gói 0 ngoài nhóm thoáng, tương phản thoát 0. **`cargo test --workspace` không chạy lại** vì Rust không đổi (kết quả gần nhất 480 passed, 0 failed ở d6c3b2) |
| 6 | e2e thật (Chrome và Edge, RAW thật) | **PASS** | **40/40** (38 cũ + 2 mới; 39,9 phút): kéo đĩa Shadows tới hue 270 sat 60 bằng chuột thật, Recipe lưu đúng; vùng tối ngả xanh: (xanh − đỏ) ở 25% điểm tối nhất từ 11,8 lên 24,3; điểm cong (0,5; 0,8) làm sáng ảnh 82,7 → 149,2, kéo xuống (0,5; 0,3) làm tối hơn lúc chưa có đường cong; Editor so xem trước máy chủ (`blocks4`) mean **0,691**, p95 **2**, max 9; Reset curve đưa ảnh về như trước (±0,5); Reset color grading đặt mọi giá trị về mặc định; Undo hai lần; tải lại trang ảnh giống hệt; xuất JPEG 200; `sizeSpreadPx` 0; axe 0 serious; không tràn ngang ở 768, 1024, 1280, 1440 px; log máy chủ 1779 dòng: mật khẩu, `argon2`, `edp_session=`, đuôi RAW, 5xx: 0; `/masks` 200 (23) và 304 (8), `/preview` 200 (20) |
| 7 | Tốc độ (ghi nhận) | **GHI NHẬN** | số lần vẽ khi kéo đĩa 6 đến 8 và khi kéo điểm cong 5 đến 6 (một lần kéo qua 12 bước chuột); kích thước ảnh không đổi khi kéo |
| 8 | Duyệt bằng mắt của chủ dự án | **PENDING_OWNER** | [GD1d6c2b-huong-dan-duyet-grading-cong.md](GD1d6c2b-huong-dan-duyet-grading-cong.md) |

## Lỗi và bài học

- Bài e2e đầu **treo 40 phút** vì Playwright chờ vô hạn khi không đặt timeout thao tác (bộ chọn `getByText('Color grading', {exact: true})` không khớp vì chủ đề Neutral Muse đã có grading nên tiêu đề nhóm có thêm chữ ẩn "has changes"): đã đổi sang bộ chọn `details[data-group="grade"] > summary` và đặt `page.setDefaultTimeout(60_000)` cho bài mới. Cần nhớ: **mọi bài e2e mới nên đặt `setDefaultTimeout`**, và tiêu đề nhóm có chấm "has changes" nên chọn bằng `data-group`.
- Chủ đề `neutral-muse` có sẵn `color.grade` (shadows hue 220 sat 3, highlights hue 50 sat 4) nên "Reset color grading" đặt về 0 khác giá trị chủ đề; test so ảnh với trước Reset curve, không với ảnh gốc.

## Giới hạn (khai báo)

- Màu đĩa là minh họa gần đúng (Oklab L = 0,75, C = 0,12, kẹp gam sRGB); ảnh mới là chuẩn.
- `evalCurve` là bản TypeScript cài lại; engine dựng bảng 1024 điểm và nội suy tuyến tính trên bảng (vẽ và ảnh có thể lệch rất nhỏ, không nhìn thấy).
- Một đường cong cho độ sáng (đúng engine), chưa có đường cong từng kênh RGB; chưa có preset; kích thước đĩa 128 px và khung 240 px, khoảng cách 0,01, bước phím, màu đĩa, bản dịch tiếng Việt là đề xuất của trợ lý (chủ dự án chưa đọc).
- Chưa thử cảm ứng và trình đọc màn hình thật; không HTTPS; `cargo test --workspace` chưa chạy lại.
- Ghi chú vận hành của Haiku: `steps.txt` ghi "da ghi danh sach 10 tep" dù chạy `-RawCount 3`: đúng hành vi của runner (lập danh sách 10 tệp rồi chỉ dùng 3 đầu).
