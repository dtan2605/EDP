# GĐ1d7a — Kho chủ đề cá nhân (thiết kế)

Ngày: 2026-11-20. Trạng thái: duyệt theo chỉ dẫn tự chủ 2026-11-20 (chủ dự án cho phép tự đi tiếp, ghi quyết định để hỏi lại).
Dựa trên: UC-008, FR-023, FR-024, BR-007, DEC-024, DEC-034 (SRS v0.11); lát đầu của đường d7 (d7a kho chủ đề cá nhân, d7b sinh chủ đề từ mô tả, FR-038).

## 1. Mục tiêu và phạm vi

Cho mỗi người dùng **lưu phần toàn cục của Recipe hiện tại thành chủ đề cá nhân có tên**, rồi dùng chủ đề đó như 5 chủ đề có sẵn: xem trước, auto-edit trên ảnh khác, quản lý (đổi tên, cập nhật, xóa). Đây là nền để d7b chỉ cần "sinh một Recipe toàn cục từ câu mô tả" rồi lưu vào đúng kho này.

**Trong phạm vi:** bảng lưu trữ, API (tạo, sửa, xóa, danh sách hợp nhất), thay chỗ tra chủ đề ở máy chủ (4 nơi), nút "Lưu thành chủ đề của tôi" ở Editor, mục "Chủ đề của tôi" ở bước ② (đổi tên, xóa), kiểm thử, hướng dẫn duyệt.

**Ngoài phạm vi (giữ nguyên hiện trạng):** sinh từ mô tả (d7b); quản trị chủ đề có sẵn (FR-025, UC-012); chia sẻ chủ đề giữa người dùng (không có trong yêu cầu, BR-007: chỉ chủ sở hữu); LUT trong chủ đề (chưa có kho LUT); nhập/xuất chủ đề thành tệp.

## 2. Quyết định (tự chủ, có thể đổi nếu chủ dự án muốn khác)

| # | Quyết định | Lý do | Giá nếu sai |
|---|---|---|---|
| R1 | Chủ đề cá nhân chỉ lưu **`base_recipe` (phần toàn cục) và tên**; `normalize`, `subject` và `rules` do hệ thống gắn từ một tệp dữ liệu cố định `themes/personal-defaults.json` | FR-023 chỉ nói tone, màu, chi tiết; CR-002 cũng chốt "luật cố định do hệ thống gắn, AI không viết luật"; không phải tuần tự hóa mô hình `Theme` | Sửa tệp mặc định làm kết quả của mọi chủ đề cá nhân đổi (xem R2) |
| R2 | Tệp `personal-defaults.json` ghi **tham số không riêng của thể loại**: `normalize` mặc định (exposure auto, offset 0, wb auto), `subject` lấy giá trị của `studio-pro` (`skin_target_luma` 0,3, `background_ev` 0, `skin_wb` global), `rules` là bốn luật bảo vệ đã dùng ở 4 chủ đề có sẵn: `protect-skin`, `lift-deep-shadows`, `tame-bright-areas`, `tame-clipping` (giá trị y hệt `neutral-muse`) | Không đặt số mới: chỉ sao giá trị đã được chủ dự án duyệt ở GĐ2f, GĐ2g | Chủ dự án có thể muốn chủ đề cá nhân không áp lớp da tự động; khi đó đặt `subject` thành `null` trong tệp |
| R3 | Lưu từ Recipe: bỏ `base` (phơi sáng, cân bằng trắng), `layers`, `lut`, `theme`; giữ `tone` (kể cả đường cong), `color`, `detail`. Kẹp biên rồi kiểm schema trước khi lưu. Phản hồi liệt kê phần đã bỏ (`dropped`: `base`, `layers`, `lut`) | AC-FR-023-01 | — |
| R4 | `id` = `my-` + 32 ký tự hex ngẫu nhiên (không trùng id chủ đề có sẵn); `version` bắt đầu 1, **tăng 1 mỗi lần cập nhật nội dung** (đổi tên không tăng) | `version` vào khóa đệm xem trước và truy vết Recipe | — |
| R5 | Tên: cắt khoảng trắng hai đầu, 1 đến 60 ký tự, không ký tự điều khiển; **không phân biệt hoa thường** khi kiểm trùng (theo từng người dùng). `name.en` và `name.vi` đều bằng tên người dùng đặt | AC-FR-024-01 | — |
| R6 | Tối đa **50** chủ đề mỗi người (hằng số, không cấu hình); kiểm và chèn trong một câu lệnh SQL để không vượt khi gọi đồng thời | AC-FR-024-02 | — |
| R7 | Xóa chủ đề **không đổi** Recipe của ảnh đã áp (Recipe chỉ giữ `theme {id, version}` để truy vết, FR-025 AC-01 cùng tinh thần). Job auto-edit đang chờ mà chủ đề đã xóa thì job thất bại `THEME_NOT_FOUND` (đường lỗi có sẵn) | — | — |
| R8 | Chủ đề của người khác, hoặc id chủ đề có sẵn ở các lệnh sửa/xóa: **404 `THEME_NOT_FOUND`** (không lộ sự tồn tại, DEC-022, AC-FR-023-02) | — | — |
| R9 | Mục "Chủ đề của tôi" ở bước ②: **không tự render xem trước cả danh sách** (tối đa 50 lần render CPU, mỗi lần hàng chục giây ở bản dev, hàng đợi 2); thẻ có nút **Preview** để tải xem trước từng chủ đề khi cần. 5 thẻ có sẵn giữ nguyên | spike S-9: xem trước chậm | Người dùng phải bấm thêm một lần |
| R10 | Không ghi nhật ký quản trị cho thao tác chủ đề (không có trong DEC-029) | YAGNI | — |

## 3. Cơ sở dữ liệu

Migration `0005_personal_themes.sql` (`PRAGMA user_version = 5`):

```sql
CREATE TABLE personal_theme (
  id           TEXT PRIMARY KEY,
  user_id      TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  name         TEXT NOT NULL,
  name_key     TEXT NOT NULL,          -- tên viết thường để kiểm trùng
  version      INTEGER NOT NULL,
  recipe_json  TEXT NOT NULL,          -- base_recipe đã bỏ phần riêng của ảnh
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL,
  UNIQUE (user_id, name_key)
);
CREATE INDEX personal_theme_user ON personal_theme(user_id, created_at);
```

`store_themes.rs` (mọi truy vấn của bảng này nằm ở đây, theo bố cục có sẵn):
- `insert_personal_theme(row) -> Insert {Ok, NameExists, LimitReached}` (một câu `INSERT ... SELECT ... WHERE (SELECT COUNT(*) ...) < 50`; vi phạm UNIQUE → `NameExists`);
- `list_personal_themes(user_id)` sắp theo `created_at`, `id`;
- `get_personal_theme(user_id, id)`;
- `update_personal_theme(user_id, id, name: Option, recipe_json: Option, now) -> Update {Ok(row), NotFound, NameExists}` (tăng `version` khi có `recipe_json`);
- `delete_personal_theme(user_id, id) -> bool`.

## 4. Lõi Theme (`edp-theme`)

Mô-đun `personal.rs` (CPU thuần, vẫn build được wasm32):
- `personal-defaults.json` ở `themes/personal-defaults.json`, nhúng bằng `include_str!`; kiểu `PersonalDefaults { normalize, subject, rules }` đọc bằng cùng các kiểu của `Theme`.
- `pub fn global_part(recipe: &Recipe) -> (Recipe, Vec<&'static str>)`: bản sao bỏ `base` (đưa về mặc định), `layers`, `lut`, `theme`; danh sách phần đã bỏ chỉ chứa `base`, `layers`, `lut` khi chúng thực sự có nội dung.
- `pub fn personal_theme(id: &str, version: u32, name: &str, base_recipe: &Recipe) -> Result<Theme, String>`: ghép JSON `{id, version, name{en,vi}, base_recipe, normalize, rules, subject}` rồi gọi `Theme::from_json` (dùng lại toàn bộ kiểm hợp lệ có sẵn).
- Test: `global_part` bỏ đúng các phần; `personal_theme` hợp lệ và có đúng 4 luật; chủ đề cá nhân áp được bằng `apply_theme` trên số liệu giả và cho Recipe hợp lệ; tệp mặc định đọc được.

## 5. API (`edp-api`)

Tệp `themes.rs` (handler) và hàm dùng chung:

```rust
/// Chủ đề có sẵn trước, rồi chủ đề cá nhân của chính `user_id`; không thấy thì `None`.
pub async fn resolve_theme(st: &AppState, user_id: &str, theme_id: &str) -> Result<Option<Theme>, ApiError>
```

`resolve_theme` thay bốn chỗ `st.themes.iter().find(...)`: `recipes.rs` (`auto_edit`), `previews.rs` (`theme_preview`), `queue.rs` (`run_auto_edit`, dùng `image.user_id`), cộng danh sách `GET /v1/themes`.

| Phương thức, đường dẫn | Việc |
|---|---|
| `GET /v1/themes` | Mảng như cũ, mỗi phần tử thêm `kind` (`builtin` hoặc `personal`); 5 chủ đề có sẵn trước, rồi chủ đề cá nhân của người dùng (`created_at` tăng) |
| `POST /v1/themes/personal` | Body `{name, recipe}`. 201 `{id, version, name, kind: "personal", dropped}`. Lỗi: 422 `THEME_NAME_INVALID`, 422 `RECIPE_INVALID`, 409 `THEME_NAME_EXISTS`, 409 `THEME_LIMIT_REACHED` |
| `PUT /v1/themes/personal/{id}` | Body `{name?, recipe?}` (ít nhất một). 200 như trên; `recipe` tăng `version`. Lỗi như trên cộng 404 `THEME_NOT_FOUND` |
| `DELETE /v1/themes/personal/{id}` | 204; 404 `THEME_NOT_FOUND` |

Mọi lệnh thay đổi cần `X-EDP-Request: 1` (middleware có sẵn). `recipe` đi qua đúng chuỗi như `PUT /recipe`: đọc, kẹp biên, kiểm schema; sai cấu trúc thì `RECIPE_INVALID` kèm `detail`.

Tài liệu: `docs/api/openapi.yaml` thêm các đường dẫn trên và trường `kind`.

## 6. Giao diện (`web/`)

- `api/themes.ts`: `Theme` thêm `kind`; `createPersonalTheme(name, recipe)`, `updatePersonalTheme(id, body)`, `deletePersonalTheme(id)`.
- **Editor:** nút **Save as my theme** ở thanh công cụ (biểu tượng dấu trang) mở `SaveThemeDialog`: ô tên; nếu Recipe hiện tại có `theme.id` thuộc chủ đề cá nhân của người dùng thì thêm lựa chọn "Cập nhật «tên»" bên cạnh "Lưu mới". Dùng Recipe đang có trong Editor (kể cả phần chưa tự lưu). Lưu xong hiện thông báo thành công; nếu `dropped` không rỗng thì ghi rõ "Không gồm: lớp vùng, phơi sáng và cân bằng trắng của ảnh". Lỗi tên trùng, đầy 50, tên sai hiện bằng thông điệp i18n tại hộp thoại.
- **Bước ②:** `ThemeScreen` tách hai nhóm: "Chủ đề có sẵn" (5 thẻ như cũ) và "Chủ đề của tôi" (thẻ nhẹ `PersonalThemeCard`: nút radio, tên, nút **Preview** (tải ảnh xem trước khi bấm, tái dùng phần tải ảnh của `ThemeCard`), **Rename** (nhập trực tiếp), **Delete** (hộp xác nhận)). Danh sách rỗng thì ẩn nhóm. Chọn và **Apply theme** dùng chung đường auto-edit.
- i18n EN và VI cho mọi chuỗi mới (cả hai tệp cùng số khóa).

## 7. Tiêu chí đạt

1. `cargo test -p edp-theme` có test mới ở mục 4 đạt; `Theme::from_json` của 5 chủ đề có sẵn không đổi.
2. Test `edp-api` (không cần GPU, RAW): tạo, trùng tên (không phân biệt hoa thường), đủ 50 rồi từ chối, sửa tên, cập nhật nội dung tăng `version`, xóa; người dùng B không thấy, không sửa, không xóa, không xem trước chủ đề của A (404); `GET /v1/themes` có `kind` và thứ tự đúng; Recipe có lớp và phơi sáng khi lưu thì chủ đề không chứa chúng (AC-FR-023-01); `theme-preview` và `auto-edit` với chủ đề cá nhân chạy được (xem trước dùng proxy tổng hợp, có mô hình mặt nạ).
3. Job `auto_edit` thật với chủ đề cá nhân ghi `theme {id: my-..., version}` vào revision (test có mô hình và RAW như `tests/autoedit.rs`; nếu thiếu RAW thì kiểm bằng `resolve_theme` và ghi nhận giới hạn).
4. Xóa chủ đề không đổi Recipe đã lưu của ảnh từng áp nó (R7).
5. `cargo test --workspace` 0 hỏng; wasm không đổi kích thước trừ phần `edp-theme` (kiểm lại số byte và ghi); giấy phép: không thêm gói.
6. Vitest cho `SaveThemeDialog`, nhóm "Chủ đề của tôi", `PersonalThemeCard`; i18n EN và VI cùng số khóa.
7. Playwright thật (Chrome và Edge, RAW thật): từ Editor lưu chủ đề cá nhân, sang bước ② thấy trong "Chủ đề của tôi", Preview, Apply áp lên ảnh khác, đổi tên, xóa; axe 0 serious/critical.
8. Duyệt bằng mắt của chủ dự án (`PENDING_OWNER`) theo hướng dẫn `docs/gd1/GD1d7a-huong-dan-duyet-chu-de-ca-nhan.md`.

## 8. Rủi ro và giới hạn

- Khi `personal-defaults.json` đổi, kết quả của chủ đề cá nhân đổi dù `version` không đổi (khác chủ đề có sẵn, `version` tăng khi sửa). Chấp nhận ở d7a; ghi trong tài liệu: đổi tệp này phải kèm ghi nhận.
- Chủ đề lưu từ Recipe chỉnh tay không có đường cong "thích nghi theo ảnh" ngoài luật bảo vệ cố định; ảnh khác phơi sáng khác có thể cho kết quả khác nguồn (đúng bản chất chủ đề).
- Không có giao diện chia sẻ, nhập hay xuất.
- Xem trước từng thẻ cá nhân chậm như thẻ có sẵn (spike S-9).
