# Mô hình dữ liệu và lưu trữ — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp. Thời hạn lưu và hạn mức là **chưa quyết định** (xem câu hỏi mở trong SRS); bảng dưới nêu tham số cấu hình, không nêu giá trị cam kết.

## 1. Thực thể

```mermaid
erDiagram
    USER ||--o{ IMAGE : owns
    IMAGE ||--o{ RECIPE_REVISION : has
    IMAGE ||--o{ MASK : has
    IMAGE ||--o{ EXPORT : has
    IMAGE ||--o{ JOB : triggers
    THEME ||--o{ RECIPE_REVISION : "generated from"
    EXPORT ||--|| JOB : "produced by"
```

| Thực thể | Mô tả |
|---|---|
| `user` | Tài khoản. Cơ chế xác thực chưa chốt |
| `image` | Một ảnh RAW đã tải lên; giữ đường dẫn tệp gốc, metadata, trạng thái xử lý |
| `recipe_revision` | Một phiên bản bất biến của Recipe; revision mới thay vì sửa cũ |
| `mask` | Mask đã sinh (loại, kích thước, đường dẫn tệp) |
| `theme` | Chủ đề: 5 chủ đề có sẵn (`owner_id` rỗng, quản trị sửa) và chủ đề cá nhân do người dùng tạo (`owner_id` là chủ sở hữu, chỉ chủ sở hữu thấy; DEC-024, BR-007). Định nghĩa lưu dạng JSON theo `docs/specs/recipe-theme.md` |
| `job` | Công việc nền (`ingest`, `mask`, `export`) |
| `export` | Kết quả xuất: tệp, định dạng, báo cáo, hạn tải |

## 2. Lược đồ SQLite (đề xuất)

```sql
CREATE TABLE user (
  id            TEXT PRIMARY KEY,
  email         TEXT NOT NULL UNIQUE,
  password_hash TEXT NOT NULL,     -- băm bằng thuật toán chuyên dụng, không lưu mật khẩu
  is_admin      INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  disabled_at   TEXT,
  quota_bytes   INTEGER,          -- NULL = theo cấu hình mặc định
  -- GĐ1d5a (docs/gd1/GD1d5a-results.md):
  must_change_password INTEGER NOT NULL DEFAULT 1,  -- mật khẩu tạm do quản trị đặt (AC-FR-003-04)
  failed_count  INTEGER NOT NULL DEFAULT 0,         -- đăng nhập sai liên tiếp trong cửa sổ 15 phút (FR-002)
  first_failed_at TEXT,
  locked_until  TEXT,
  -- GĐ1d23 (CR-008, migration 0008_auth_v2.sql): xác thực v2
  token_version INTEGER NOT NULL DEFAULT 0,        -- tăng để thu hồi mọi JWT của người dùng
  mfa_enabled   INTEGER NOT NULL DEFAULT 0,
  mfa_secret_enc TEXT,                             -- secret TOTP mã hóa bằng EDP_MFA_KEY (chacha20poly1305), không bao giờ trả ra ngoài
  mfa_confirmed_at TEXT,
  mfa_last_step INTEGER,                           -- bước TOTP đã dùng; mã mới phải có bước lớn hơn
  mfa_failed_count INTEGER NOT NULL DEFAULT 0,     -- 5 lần sai trong 15 phút thì khóa 15 phút (FR-047)
  mfa_first_failed_at TEXT,
  mfa_locked_until TEXT
);

-- GĐ1d5a: phiên đăng nhập. `id` là SHA-256 (hex) của mã phiên; mã thật chỉ nằm trong cookie.
CREATE TABLE session (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  created_at    TEXT NOT NULL,
  last_seen_at  TEXT NOT NULL,     -- hết hạn khi không hoạt động quá EDP_SESSION_IDLE_SECONDS (DEC-029)
  revoked_at    TEXT
);
CREATE INDEX session_user ON session(user_id);

CREATE TABLE image (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  filename      TEXT NOT NULL,       -- tên hiển thị; loại nguồn suy ra từ stored_name (png, jpg, raw, cr3)
  sha256        TEXT NOT NULL,
  size_bytes    INTEGER NOT NULL,
  make          TEXT,
  model         TEXT,
  width         INTEGER,
  height        INTEGER,
  status        TEXT NOT NULL CHECK (status IN ('queued','processing','ready','failed')),
  error_code    TEXT,
  libraw_version TEXT,
  created_at    TEXT NOT NULL
  -- GĐ1d5b (docs/gd1/GD1d5b-results.md): bỏ `deleted_at` (xóa cứng, FR-032); thêm `stored_name TEXT NOT NULL` (tên tệp ngẫu nhiên trong original/)
  -- và `error_detail TEXT` (thông điệp ngắn không chứa đường dẫn). Migration thực tế: crates/edp-api/migrations/0002_images.sql.
);
CREATE INDEX image_user ON image(user_id, created_at DESC);

CREATE TABLE recipe_revision (
  image_id      TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  revision      INTEGER NOT NULL,
  schema_version INTEGER NOT NULL,
  recipe_json   TEXT NOT NULL,
  theme_id      TEXT,
  theme_version INTEGER,
  label         TEXT,
  created_at    TEXT NOT NULL,
  PRIMARY KEY (image_id, revision)
  -- GĐ1d5c (docs/gd1/GD1d5c-results.md): `label TEXT NOT NULL` với giá trị `auto` (job auto-edit), `manual` (PUT) hoặc `restore:<N>`;
  -- revision bắt đầu từ 1, `revision 0` là quy ước API cho "chưa có Recipe" (không có dòng); bất biến, chỉ thêm, không sửa;
  -- ghi trong giao dịch `BEGIN IMMEDIATE` so với `base_revision` (xung đột → 409). Mặt nạ không lưu (tính lại khi xuất, d5d).
  -- Migration thực tế: crates/edp-api/migrations/0003_recipes.sql.
  -- GĐ1d5d (migration 0004): thêm `mask_ev REAL` (EV chuẩn hóa đưa vào mô hình mặt nạ khi xuất): job auto_edit ghi `analysis.exposure_ev` (bit-exact),
  -- revision `manual` kế thừa từ revision mới nhất, `restore:N` lấy của revision được khôi phục; NULL nếu chưa từng có revision `auto` trong chuỗi.
);

-- GĐ1d6c3b: bảng `mask` KHÔNG được dùng. Nét cọ nằm trong Recipe (`layers[].mask.strokes`) và mặt nạ được dựng lại ở phía trước engine,
-- nên không có mặt nạ do máy chủ lưu (spec docs/superpowers/specs/2026-11-19-edp-gd1d6c3b-brush-design.md). Giữ lại như đề xuất cũ, chưa có migration tạo bảng này.
CREATE TABLE mask (
  id            TEXT PRIMARY KEY,
  image_id      TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  type          TEXT NOT NULL CHECK (type IN ('skin','background','subject','brush')),
  width         INTEGER NOT NULL,
  height        INTEGER NOT NULL,
  model_id      TEXT,
  created_at    TEXT NOT NULL
);

CREATE TABLE job (
  id            TEXT PRIMARY KEY,
  image_id      TEXT REFERENCES image(id) ON DELETE CASCADE,
  kind          TEXT NOT NULL CHECK (kind IN ('ingest','auto_edit','mask','export')),
  status        TEXT NOT NULL CHECK (status IN ('queued','running','done','failed')),
  attempt       INTEGER NOT NULL DEFAULT 0,
  error_code    TEXT,
  payload_json  TEXT NOT NULL,
  result_json   TEXT,
  created_at    TEXT NOT NULL,
  started_at    TEXT,
  finished_at   TEXT
);
CREATE INDEX job_status ON job(status, created_at);

-- GĐ1d5d (docs/gd1/GD1d5d-results.md; migration thực tế crates/edp-api/migrations/0004_exports.sql): một gói xuất (1 đến 100 ảnh, cùng cấu hình) và các mục.
CREATE TABLE export (
  id            TEXT PRIMARY KEY,
  user_id       TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  status        TEXT NOT NULL CHECK (status IN ('running','packing','done','partial','failed','expired')),
  config_json   TEXT NOT NULL,      -- format, color_space, max_long_edge, quality, cube, cube_size (đã chuẩn hóa)
  file_name     TEXT,               -- tên tệp tải về (một tệp xuất hoặc ZIP)
  size_bytes    INTEGER,
  expires_at    TEXT NOT NULL,      -- created_at + EDP_EXPORT_TTL_SECONDS (mặc định 7 ngày, FR-031)
  created_at    TEXT NOT NULL,
  finished_at   TEXT
);
CREATE INDEX export_user ON export(user_id, created_at DESC);

CREATE TABLE export_item (
  export_id       TEXT NOT NULL REFERENCES export(id) ON DELETE CASCADE,
  image_id        TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  job_id          TEXT NOT NULL,    -- job `export` (payload có export_id, revision, mask_ev, recipe_json đóng băng)
  recipe_revision INTEGER NOT NULL, -- revision mới nhất tại lúc yêu cầu
  stem            TEXT NOT NULL,    -- tên gốc đã làm sạch và không trùng trong gói
  status          TEXT NOT NULL CHECK (status IN ('queued','running','done','failed')),
  error_code      TEXT,
  error_detail    TEXT,             -- thông điệp cố định theo mã, không chứa đường dẫn
  files_json      TEXT,             -- [{name, size_bytes}]; xóa khi hết hạn
  report_json     TEXT,
  PRIMARY KEY (export_id, image_id)
);
CREATE INDEX export_item_image ON export_item(image_id);
```

Trạng thái gói: `running` (còn mục chưa xong), `packing` (đang đóng gói), `done`, `partial` (có mục `done` và có mục `failed`), `failed` (không mục nào xong), `expired` (đã xóa tệp, giữ dòng để báo hết hạn và cho xuất lại).

Quy ước: thời gian lưu dạng ISO-8601 UTC; id là ULID/UUID; `recipe_json` luôn qua JSON Schema trước khi ghi; không có cột lưu thông tin cá nhân ngoài mức tối thiểu cần để xác thực.

### 2.0 Bảng chủ đề (DEC-024)

```sql
CREATE TABLE theme (
  id            TEXT NOT NULL,
  version       INTEGER NOT NULL,
  owner_id      TEXT REFERENCES user(id) ON DELETE CASCADE,  -- NULL = chủ đề có sẵn
  is_builtin    INTEGER NOT NULL DEFAULT 0,
  name_en       TEXT NOT NULL,
  name_vi       TEXT,
  definition_json TEXT NOT NULL,   -- qua JSON Schema Theme trước khi ghi
  hidden        INTEGER NOT NULL DEFAULT 0,
  created_at    TEXT NOT NULL,
  PRIMARY KEY (id, version)
);
CREATE INDEX theme_owner ON theme(owner_id);
```

Truy vấn danh sách chủ đề của một người dùng: các chủ đề có sẵn không bị ẩn cộng các chủ đề có `owner_id` bằng chính họ. Không bao giờ trả chủ đề cá nhân của người khác (BR-007). Chủ đề cá nhân chỉ chứa phần toàn cục của Recipe, không có `layers` và không có `rules`; số chủ đề tối đa mỗi người: chưa chốt (Phase 3).

### 2.0b Nhật ký hoạt động và cấu hình lưu trữ (DEC-026, DEC-029)

```sql
CREATE TABLE audit_log (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id     TEXT,
  action      TEXT NOT NULL CHECK (action IN (
    'login','login_failed','logout',
    'account_create','account_lock','account_unlock','password_reset','password_change',
    'upload','export','delete','account_data_delete')),   -- GĐ1d5a mở rộng ngoài DEC-029 (chủ dự án duyệt 2026-11-15)
  target_id   TEXT,                 -- id ảnh hoặc tài khoản, không chứa nội dung ảnh
  created_at  TEXT NOT NULL
);
CREATE INDEX audit_created ON audit_log(created_at);

CREATE TABLE storage_config (
  key         TEXT PRIMARY KEY,     -- 'originals_dir', 'cache_dir', 'backup_dir'
  path        TEXT NOT NULL,
  updated_at  TEXT NOT NULL
);
```

Bản ghi `audit_log` quá 90 ngày bị xóa định kỳ. Đổi `originals_dir` không tự di chuyển dữ liệu cũ; cách di chuyển chốt khi thiết kế (UC-013).

### 2.1 Bổ sung cho xử lý hàng loạt (DEC-010)

```sql
CREATE TABLE batch (
  id          TEXT PRIMARY KEY,
  user_id     TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  theme_id    TEXT NOT NULL,
  theme_version INTEGER NOT NULL,
  created_at  TEXT NOT NULL
);

CREATE TABLE batch_item (
  batch_id    TEXT NOT NULL REFERENCES batch(id) ON DELETE CASCADE,
  image_id    TEXT NOT NULL REFERENCES image(id) ON DELETE CASCADE,
  job_id      TEXT REFERENCES job(id),
  flags_json  TEXT,                 -- dấu hiệu cần chú ý cho màn hình Review
  PRIMARY KEY (batch_id, image_id)
);
```

Trạng thái của batch được suy ra từ trạng thái các job con, không lưu riêng, để không bị lệch.

### 2.2 Xác thực v2 (GĐ1d23, CR-008)

Migration `0008_auth_v2.sql`. Mọi cột thời gian ISO-8601 UTC; mã vé, mã khôi phục và refresh token **chỉ lưu băm** (SHA-256 hex), mã thật chỉ nằm trong phản hồi một lần hoặc trong cookie.

```sql
-- Mã khôi phục MFA: 10 mã dạng XXXXX-XXXXX, mỗi mã dùng một lần (FR-047).
CREATE TABLE mfa_recovery_code (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id    TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  code_hash  TEXT NOT NULL,
  created_at TEXT NOT NULL,
  used_at    TEXT,
  UNIQUE (user_id, code_hash)
);

-- Vé tạm sau khi đúng mật khẩu nhưng chưa qua MFA; hạn EDP_MFA_TICKET_SECONDS (mặc định 300 giây).
CREATE TABLE mfa_ticket (
  id         TEXT PRIMARY KEY,
  user_id    TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  purpose    TEXT NOT NULL CHECK (purpose IN ('verify','enroll')),
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  used_at    TEXT
);

-- Refresh token đục, xoay vòng theo họ; dùng lại token đã dùng thì thu hồi cả họ (TOKEN_REUSED).
CREATE TABLE refresh_token (
  id          TEXT PRIMARY KEY,
  user_id     TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  family_id   TEXT NOT NULL,
  token_hash  TEXT NOT NULL UNIQUE,
  created_at  TEXT NOT NULL,
  expires_at  TEXT NOT NULL,
  used_at     TEXT,
  revoked_at  TEXT,
  replaced_by TEXT
);

-- Lời mời một lần do quản trị phát (FR-046); token thật chỉ nằm trong liên kết gửi đi.
CREATE TABLE registration_invite (
  id         TEXT PRIMARY KEY,
  email      TEXT NOT NULL,
  token_hash TEXT NOT NULL UNIQUE,
  created_by TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL,
  used_at    TEXT,
  revoked_at TEXT,
  email_sent INTEGER NOT NULL DEFAULT 0
);
```

`audit_log` được dựng lại: thêm `request_id TEXT`, `result TEXT NOT NULL DEFAULT 'ok'` và các action mới `invite_create`, `invite_email_sent`, `invite_email_failed`, `invite_revoke`, `invite_accept`, `mfa_enroll_start`, `mfa_enroll`, `mfa_verify_failed`, `mfa_disable`, `mfa_reset`, `token_issue`, `token_refresh`, `token_revoke`, `rate_limited`. Không có cột IP hay user-agent (Q-032). Tác vụ dọn định kỳ xóa vé MFA, refresh token và lời mời đã hết hạn quá 30 ngày.

## 3. Bố cục lưu trữ tệp

```
data/
  users/<user_id>/
    images/<image_id>/
      original/<stored_name>       # RAW gốc, bất biến; tên ngẫu nhiên 128 bit + đuôi `raw` (họ TIFF) hoặc `cr3`; tên gốc chỉ ở cột image.filename (GĐ1d5b)
      linear/                      # ảnh linear f16, dạng tile (xem mục 4); CHƯA cài: ingest không lưu bản nguyên độ phân giải (quyết định GĐ1d5b)
      proxy.f16                    # proxy cạnh dài 1800 px (~2MP) cho preview (GĐ1d5b)
      thumb.webp                   # cạnh dài 320 px (GĐ1d5b)
      cache/                       # ảnh xem trước JPEG do máy chủ render (GĐ1d6b): `preview-r<revision>-<size>.jpg`, `base-<size>.jpg`, `theme-<theme_id>-v<version>-<size>.jpg`; GĐ1d6c1 thêm `masks-ev<mask_ev>.bin` (mặt nạ da và người cho Editor, định dạng `EDPMASKS`, khóa theo `mask_ev` của revision làm tròn 6 chữ số); dữ liệu dẫn xuất tạo lại được; xóa cùng thư mục ảnh, không tính hạn mức, chưa dọn theo tuổi
      masks/<mask_id>.png
    exports/<export_id>/           # gói xuất, có hạn (GĐ1d5d; nằm dưới người dùng, không dưới ảnh, vì một gói có thể chứa nhiều ảnh)
      items/<image_id>/<tên gốc>_edp.<đuôi>   # tệp từng ảnh (kèm .cube và .base.tif nếu yêu cầu)
      package.zip                  # chỉ khi nhiều tệp (nhiều ảnh, có .cube hoặc có ảnh lỗi); kèm export_report.json
```

Phân quyền tệp: chỉ tiến trình dịch vụ đọc/ghi. Tải xuống bằng cookie phiên của chủ gói, không có URL ký (GĐ1d5d, quyết định của chủ dự án; `docs/security/security-privacy.md`). Xóa một ảnh xóa mọi gói xuất chứa ảnh đó (FR-032).

Thư mục tạm `<data>/tmp/` (GĐ1d5b): tệp đang nhận (`upload-<hex>`) và đầu ra giải mã của job (`tmp/<job_id>/`); được xóa sạch và tạo lại mỗi lần khởi động. Mọi đường dẫn dựng từ `user_id` và `image_id` do hệ thống sinh (UUID), không từ dữ liệu người dùng.

## 4. Định dạng proxy và tile

| Mục | Mô tả |
|---|---|
| Proxy | Tệp nhị phân: header (magic, phiên bản, width, height, kênh, kiểu dữ liệu f16, working space id) + dữ liệu RGB f16 liên tục theo hàng. **Đã cài ở GĐ1d5b** (đề xuất của trợ lý): tiêu đề 32 byte little-endian = `EDPPROXY` (8 byte), version u32 = 1, width u32, height u32, channels u32 = 3, dtype u32 = 1 (f16), working_space_id u32 = 1 (linear Rec.2020); rồi RGB xen kẽ theo hàng từ trên xuống, 2 byte mỗi giá trị; giá trị ngoài phạm vi f16 kẹp ở giá trị hữu hạn lớn nhất, NaN thành 0; giá trị trên 1,0 được giữ (vùng cháy phục hồi). Mã: `crates/edp-api/src/proxy.rs` |
| Tile ảnh linear | Lưới tile (Đề xuất 2048×2048), mỗi tile một khối trong tệp có bảng chỉ mục ở đầu |
| Mask | PNG xám 8-bit, độ phân giải bằng proxy; mask độ phân giải đầy đủ được tinh chỉnh khi export |

Header có trường `working_space_id` để phát hiện sau này nếu working space đổi (ADR-005) và cache cần tạo lại.

## 5. Cache và vòng đời

| Dữ liệu | Có thể tạo lại? | Chính sách (tham số cấu hình) |
|---|---|---|
| RAW gốc | Không | Giữ đến khi người dùng tự xóa (DEC-020) |
| Linear tile, proxy, thumbnail | Có (decode lại) | Có thể xóa theo LRU khi đầy ổ đĩa; tạo lại khi cần |
| Mask | Có thể (sinh lại) nhưng kết quả có thể khác khi model đổi | Giữ như dữ liệu người dùng, gắn `model_id` |
| Export | Có (render lại từ Recipe) | Xóa sau `export_ttl` |
| Recipe revision | Không | Giữ cùng ảnh; có thể gộp bớt revision cũ theo chính sách |

Xóa ảnh phải xóa toàn bộ dữ liệu dẫn xuất, kể cả cache và export (xóa cứng), và ghi nhận hoàn tất.

## 6. Hạn mức

| Tham số | Ghi chú |
|---|---|
| `max_upload_bytes` | Giới hạn kích thước một tệp RAW (cần đủ cho 100MP, thường vài chục tới trên trăm MB) |
| `user_quota_bytes` | Tổng dung lượng gốc cho mỗi user |
| `export_ttl` | Thời gian giữ tệp xuất |
| `max_concurrent_jobs` | Mặc định 1 job GPU |

Giá trị cụ thể: chờ quyết định (câu hỏi mở trong SRS). **Chủ dự án đã chốt ở GĐ1d5b (2026-11-15):** `max_upload_bytes` = 200 MiB (`EDP_MAX_UPLOAD_BYTES`, mẫu lớn nhất 82,1 MB); `user_quota_bytes` = 5 GiB mỗi người dùng thường (`EDP_USER_QUOTA_BYTES`), **tài khoản quản trị không giới hạn**, `user.quota_bytes` riêng của từng người ưu tiên hơn mặc định (đặt bằng `PUT /v1/admin/users/{id}/quota`); số job ingest song song 2 (`EDP_MAX_INGEST_JOBS`, đề xuất của trợ lý). `export_ttl` vẫn chờ (ASM-009: 7 ngày).

## 7. Migration và sao lưu

- Migration schema bằng tệp SQL đánh số tăng dần, chạy khi khởi động; có test tạo DB mới và nâng cấp từ bản trước.
- Sao lưu: SQLite dùng backup API hoặc `VACUUM INTO` định kỳ; RAW gốc sao lưu cùng. Chi tiết ở `docs/ops/deployment.md`.
- Đường nâng cấp lên Postgres: chỉ đổi lớp truy cập dữ liệu; schema giữ nguyên ý nghĩa.
### 2.1a Thư viện hai tab (GĐ1d24, CR-009)

Không thêm bảng hoặc migration. `GET /v1/library` chỉ đọc và gom dữ liệu từ `image`, `batch`, `batch_item` và `recipe_revision`, lọc theo `user_id`; `GET /v1/images/{id}` chỉ bổ sung tham chiếu `batch`.
