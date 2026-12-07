# GĐ1d7a — Kết quả: kho chủ đề cá nhân

Ngày: 2026-11-20. **Trạng thái: thực thi xong, chờ chủ dự án duyệt bằng mắt (tiêu chí 8 `PENDING_OWNER`).** Spec: docs/superpowers/specs/2026-11-20-edp-gd1d7a-personal-themes-design.md (duyệt theo chỉ dẫn tự chủ 2026-11-20). Plan: docs/superpowers/plans/2026-11-20-edp-gd1d7a-personal-themes.md.

Máy: Windows 11, RTX 3050 Laptop 4 GB; Chrome và Edge. Haiku 5.5 viết mã theo plan từng task; controller đọc lại và chạy lại độc lập (test, `tsc`, i18n, log Playwright).

## Việc đã làm

Đạt **UC-008, FR-023, FR-024, BR-007** (phần lưu và quản lý; phần sinh từ mô tả là d7b, FR-038):

- **`edp-theme`**: `personal.rs` (`global_part` bỏ `base`, `layers`, `lut`, `theme`; `personal_theme(id, version, name, base_recipe)` ghép với `themes/personal-defaults.json` rồi qua `Theme::from_json`). Tệp mặc định chỉ sao giá trị đã duyệt: `normalize`, `subject` của `studio-pro`, bốn luật bảo vệ của `neutral-muse`.
- **`edp-api`**: migration `0005` (`personal_theme`, UNIQUE theo người dùng và tên viết thường); `store_themes.rs` (tối đa 50 chủ đề mỗi người trong **một** câu `INSERT … SELECT`); `themes.rs` (`resolve_theme` thay bốn chỗ tra `st.themes`; `GET /v1/themes` có `kind`; `POST /v1/themes/personal`, `PUT|DELETE /v1/themes/personal/{id}`); mã lỗi `THEME_NAME_INVALID` 422, `THEME_NAME_EXISTS` 409, `THEME_LIMIT_REACHED` 409, `THEME_UPDATE_EMPTY` 422, `RECIPE_INVALID` 422, `THEME_NOT_FOUND` 404 (chủ đề của người khác hoặc có sẵn); `openapi.yaml` cập nhật.
- **`web/`**: nút **Save as my theme** ở Editor (`SaveThemeDialog`, có lựa chọn Update khi Recipe đang dùng chủ đề cá nhân, báo phần không được lưu); nhóm **My themes** ở bước ② với thẻ xem trước **lười** (nút Preview, tránh tới 50 lần render CPU) và Rename, Delete có xác nhận; 23 khóa i18n mới (EN và VI, 388 khóa mỗi tệp).

## Tiêu chí nghiệm thu (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `edp-theme` | **PASS** | 33 test (7 mới); 5 chủ đề có sẵn không đổi |
| 2 | API không cần GPU/RAW | **PASS** | `cargo test -p edp-api --test themes` 11 test: tạo, trùng tên không phân biệt hoa thường, đủ 50 rồi từ chối, đổi tên không tăng `version`, cập nhật nội dung tăng, xóa, người dùng B nhận 404 khi xem, sửa, xóa, xem trước, `kind` và thứ tự, Recipe có lớp và phơi sáng khi lưu thì chủ đề không chứa chúng (AC-FR-023-01) |
| 3 | Job `auto_edit` thật với chủ đề cá nhân | **PASS** | e2e thật: sau Apply, Recipe ảnh B có `theme.id` bắt đầu `my-` và `tone.contrast` khác 0 |
| 4 | Xóa chủ đề không đổi Recipe | **PASS** | e2e: so envelope Recipe của ảnh B trước và sau khi xóa: giống |
| 5 | Hồi quy | **PASS** | `cargo test --workspace -j 1 -- --test-threads=1` thoát 0: **507 passed, 0 failed** (d6c4: 489; thêm 7 + 11); WASM bindgen **715454** byte (không đổi); `Cargo.lock`, `package.json`, `package-lock.json` không đổi từ 2026-11-16 nên không thêm gói (không chạy lại công cụ giấy phép) |
| 6 | Vitest và i18n | **PASS** | Vitest **403** (9 test mới trong `d7a.test.tsx`); `tsc --noEmit` 0 lỗi; i18n EN = VI = 388 khóa |
| 7 | Playwright thật | **PASS** | **46/46** (Chrome 23, Edge 23; 58,4 phút; `-RawCount 3`): bài `d7a.spec.ts` mỗi trình duyệt (khoảng 1,9 phút): lưu từ Editor (Contrast +20, Saturation −10), trùng tên bị `THEME_NAME_EXISTS`, ảnh B thấy My themes, thẻ chưa có ảnh rồi Preview, chọn và Apply, đổi tên, xóa có xác nhận, người dùng thứ hai không thấy (GET) và nhận 404 (PUT, DELETE), axe 0 serious/critical ở hộp Save, hộp xóa, nhóm My themes, 0 yêu cầu mạng ra ngoài, 0 vi phạm CSP, 0 lỗi JS; 44 bài cũ vẫn đạt |
| 8 | Duyệt bằng mắt | **PENDING_OWNER** | [GD1d7a-huong-dan-duyet-chu-de-ca-nhan.md](GD1d7a-huong-dan-duyet-chu-de-ca-nhan.md) |

## Quyết định tự chủ cần chủ dự án biết (spec mục 2, R1 đến R10)

Chủ đề cá nhân chỉ lưu phần toàn cục (tone gồm đường cong, màu, chi tiết) và tên; **phơi sáng, cân bằng trắng, lớp vùng, LUT không lưu** (ảnh nào cũng phải tự chuẩn hóa); luật bảo vệ cố định do hệ thống gắn; tối đa 50 chủ đề; Preview theo yêu cầu. Muốn khác thì báo ở bước duyệt.

## Giới hạn (khai báo)

- Đổi `themes/personal-defaults.json` làm mọi chủ đề cá nhân đổi kết quả dù `version` không đổi.
- Bản dịch tiếng Việt và mọi nhãn do trợ lý viết, chưa người bản ngữ rà; không HTTPS.
- Xem trước từng thẻ chậm như thẻ có sẵn (spike S-9). Không chia sẻ, nhập, xuất chủ đề; không quản trị chủ đề có sẵn (FR-025); không nhật ký quản trị cho thao tác chủ đề.
- Người dùng thứ hai trong e2e tạo qua API, không qua giao diện quản trị.
- Chưa thử cảm ứng, trình đọc màn hình thật, Firefox.

## Bài học

- Bài e2e cũ d6c3a và d6c3b mở `rawFiles()[2]` nên chạy cả bộ phải dùng `-RawCount 3` (với 2 sẽ hỏng, không phải lỗi sản phẩm).
- Hàm `recipeOf` của helpers e2e trả cả envelope `{revision, recipe, …}`: đọc `tone` ở `.recipe.tone`.
- sqlx 0.9 chỉ nhận SQL tĩnh: lệnh cập nhật động phải viết thành các câu cố định; sắp xếp danh sách cần `rowid` khi tạo nhiều mục trong cùng một giây.
- Công cụ `run_workspace_tests.ps1` (log và mã thoát) nằm ở `target\review\g1d7a`; `target\debug` bị dọn từ trước nên lần chạy đầu biên dịch lại toàn bộ (khoảng 50 phút tổng).
