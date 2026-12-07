# GĐ1d7a — Kho chủ đề cá nhân: kế hoạch thực thi

> **Cho người thực thi:** dùng skill `superpowers:subagent-driven-development` (mỗi task một subagent Haiku 5.5, mô hình chính duyệt). Mã trong plan là bản đề xuất đầy đủ; nếu trình biên dịch hoặc API thật khác chữ ký ghi ở đây, sửa cho khớp **mã có sẵn** và ghi lệch vào báo cáo. Không `git init`, không commit (CLAUDE.md quy tắc 6).

**Mục tiêu:** người dùng lưu phần toàn cục của Recipe thành chủ đề cá nhân, dùng như 5 chủ đề có sẵn, quản lý được (đổi tên, cập nhật, xóa).

**Kiến trúc:** `edp-theme::personal` dựng `Theme` từ `base_recipe` + tệp mặc định cố định; `edp-api` thêm bảng `personal_theme`, `store_themes.rs`, `themes.rs` (handler và `resolve_theme` thay 4 chỗ tra `st.themes`); `web/` thêm hộp thoại lưu, nhóm "Chủ đề của tôi" ở bước ②.

**Spec:** [docs/superpowers/specs/2026-11-20-edp-gd1d7a-personal-themes-design.md](2026-11-20-edp-gd1d7a-personal-themes-design.md) (đọc trước; ID: FR-023, FR-024, UC-008, BR-007).

## Ràng buộc chung

- Tiếng Việt cho chú thích, thông điệp, i18n VI; tên mã, trường, mã lỗi tiếng Anh.
- Tên ghi tệp bằng công cụ Write/Edit, **không** `Set-Content`/`Out-File` (BOM).
- PowerShell: mỗi lệnh `cargo` phải bắt đầu bằng `. E:\tools\edp-env.ps1`. Build `edp-api` dùng `-j 1` nếu bộ nhớ ảo trống dưới 6 GB.
- **Kiểm trước khi build:** `Get-Process edp-api -ErrorAction SilentlyContinue`; nếu đang chạy (máy chủ thử của chủ dự án) thì **dừng báo BLOCKED, không kill**. Bộ nhớ ảo trống dưới 3 GB cũng dừng báo BLOCKED.
- Không thêm crate hay gói npm. Không sửa baseline `docs/brd|srs|diagrams`.
- Mã lỗi tạo mới: `THEME_NAME_INVALID` (422), `THEME_NAME_EXISTS` (409), `THEME_LIMIT_REACHED` (409), `THEME_NOT_FOUND` (404, có sẵn), `RECIPE_INVALID` (422, có sẵn), `THEME_UPDATE_EMPTY` (422).
- Hằng số: tiền tố id `my-`, tối đa 50 chủ đề mỗi người, tên 1 đến 60 ký tự.

---

## Task 1 — `edp-theme::personal` và tệp mặc định

**Tệp:**
- Tạo `themes/personal-defaults.json`
- Tạo `crates/edp-theme/src/personal.rs`
- Sửa `crates/edp-theme/src/lib.rs` (thêm `mod personal;` và `pub use personal::{global_part, personal_theme};`)

**Giao diện sinh ra:**
```rust
pub fn global_part(recipe: &Recipe) -> (Recipe, Vec<&'static str>);
pub fn personal_theme(id: &str, version: u32, name: &str, base_recipe: &Recipe) -> Result<Theme, String>;
```

- [ ] **Bước 1: `themes/personal-defaults.json`.** Tạo bằng Write, nội dung: đối tượng có ba khóa `normalize`, `subject`, `rules`.
  - `normalize`: `{ "exposure": "auto", "exposure_offset": 0, "wb": "auto", "targets": { "mid_gray_luma": 0.18 } }`.
  - `subject`: lấy **nguyên giá trị** của `themes/studio-pro/theme.json` (`min_person_fraction` 0.05, `skin_target_luma` 0.3, `skin_ev_range` [0, 1.5], `background_ev` 0, `skin_wb` `global`).
  - `rules`: sao **nguyên văn** bốn luật `protect-skin`, `lift-deep-shadows`, `tame-bright-areas`, `tame-clipping` từ `themes/neutral-muse/theme.json` (cùng thứ tự đó).
  Không sửa `themes/<id>/theme.json` nào.

- [ ] **Bước 2: test viết trước** (cuối `personal.rs`, `#[cfg(test)] mod tests`). Mẫu tạo ảnh tổng hợp: lấy từ `crates/edp-theme/src/tests.rs` (hàm dựng `ImageBuf` có sẵn ở đó, tái dùng cách làm, không phát minh API mới). Các test:
  1. `global_part_drops_per_image_parts`: Recipe `{"base":{"exposure":1.5},"tone":{"contrast":10},"theme":{"id":"x","version":1}}` → `dropped == ["base"]`, `g.base == Base::default()`, `serde_json::to_value(&g)["tone"]["contrast"].as_f64() == Some(10.0)`, `g.theme.is_none()`.
  2. `global_part_drops_layers_and_lut`: tìm một lớp hợp lệ tối thiểu trong test của `crates/edp-core/src/layers.rs` và một `lut` hợp lệ (`{"id":"x.cube"}`); Recipe có cả hai → `dropped == ["layers", "lut"]` (thứ tự `base`, `layers`, `lut`), `g.layers.is_empty()`, `g.lut.is_none()`.
  3. `global_part_of_plain_recipe_drops_nothing`.
  4. `personal_theme_is_valid_and_has_the_four_guard_rules`: `personal_theme("my-abc", 1, "Của tôi", &Recipe::from_json("{}")...)` là `Ok`; `t.id == "my-abc"`, `t.version == 1`, `t.name.en == t.name.vi == "Của tôi"`, `t.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>() == ["protect-skin","lift-deep-shadows","tame-bright-areas","tame-clipping"]`, `t.subject.is_some()`.
  5. `personal_theme_keeps_tone_color_detail_and_curve`: Recipe có `tone.contrast` 12, `color.saturation` −5, `detail.clarity` 10 và `tone.curve` 3 điểm → `t.base_recipe` giữ nguyên các trường đó.
  6. `personal_theme_rejects_per_image_parts`: đưa vào Recipe có `base.exposure` 1.0 (không qua `global_part`) → `Err` (do `Theme::from_json` có sẵn).
  7. `personal_theme_applies_to_an_image`: dựng ảnh tổng hợp như test có sẵn, `edp_theme::auto_edit(&img, &theme)` trả `Ok` và `result.recipe.theme == Some(ThemeRef{ id: "my-abc", version: 1 })`, `result.recipe.validate().is_ok()`.

- [ ] **Bước 3: chạy test, thấy hỏng** (`error: cannot find ...`). Lệnh: `. E:\tools\edp-env.ps1; cargo test -p edp-theme personal`.

- [ ] **Bước 4: cài đặt `personal.rs`:**
```rust
//! Chủ đề cá nhân (GĐ1d7a, spec mục 4): dựng `Theme` từ phần toàn cục của một Recipe cộng tham số cố định của hệ thống
//! (`themes/personal-defaults.json`: normalize, subject, bốn luật bảo vệ). AI hay người dùng không viết luật.
use crate::model::Theme;
use edp_core::recipe::Base;
use edp_core::Recipe;
use serde_json::{json, Value};

const DEFAULTS: &str = include_str!("../../../themes/personal-defaults.json");

/// Phần toàn cục của Recipe (FR-023): bỏ `base` (phơi sáng, cân bằng trắng), `layers`, `lut` và `theme`.
/// Trả thêm tên các phần **thực sự có nội dung** đã bỏ (`base`, `layers`, `lut`, theo thứ tự đó).
pub fn global_part(recipe: &Recipe) -> (Recipe, Vec<&'static str>) {
    let mut r = recipe.clone();
    let mut dropped = Vec::new();
    if r.base != Base::default() {
        dropped.push("base");
        r.base = Base::default();
    }
    if !r.layers.is_empty() {
        dropped.push("layers");
        r.layers.clear();
    }
    if r.lut.is_some() {
        dropped.push("lut");
        r.lut = None;
    }
    r.theme = None;
    (r, dropped)
}

/// Dựng chủ đề cá nhân. `base_recipe` phải là kết quả của `global_part` (không `base`, không `theme`); lỗi là chuỗi tiếng Việt của `Theme::from_json`.
pub fn personal_theme(id: &str, version: u32, name: &str, base_recipe: &Recipe) -> Result<Theme, String> {
    let d: Value = serde_json::from_str(DEFAULTS).map_err(|e| format!("personal-defaults.json sai: {e}"))?;
    let base = serde_json::to_value(base_recipe).map_err(|e| e.to_string())?;
    let mut t = json!({"id": id, "version": version, "name": {"en": name, "vi": name}, "base_recipe": base});
    for k in ["normalize", "subject", "rules"] {
        if let Some(v) = d.get(k) {
            t[k] = v.clone();
        }
    }
    Theme::from_json(&t.to_string())
}
```
Nếu `edp_core::recipe::Base` hoặc `r.layers`, `r.lut` không truy cập được theo đường dẫn trên, sửa theo mã có sẵn.

- [ ] **Bước 5: chạy lại** `cargo test -p edp-theme` (toàn bộ crate) → tất cả đạt, kể cả test cũ. Chạy `cargo build -p edp-wasm --target wasm32-unknown-unknown` (kiểm `edp-theme` vẫn build wasm32 nếu `edp-wasm` phụ thuộc; nếu không phụ thuộc, chạy `cargo build -p edp-theme --target wasm32-unknown-unknown`).

- [ ] **Bước 6: báo cáo** vào tin nhắn trả lời (không ghi tệp `.md`): số test đạt, lệch so plan.

---

## Task 2 — Kho lưu trữ, API và `resolve_theme` ở `edp-api`

**Tệp:**
- Tạo `crates/edp-api/migrations/0005_personal_themes.sql`
- Sửa `crates/edp-api/src/store.rs` (thêm bước migrate `v < 5`; nếu trường `pool` là private với module khác thì đổi thành `pub(crate)` như `store_images.rs` đang dùng)
- Tạo `crates/edp-api/src/store_themes.rs`
- Tạo `crates/edp-api/src/themes.rs`
- Sửa `crates/edp-api/src/lib.rs` (`pub mod store_themes; pub mod themes;`)
- Sửa `crates/edp-api/src/routes.rs` (đường dẫn và bỏ `recipes::themes`)
- Sửa `crates/edp-api/src/recipes.rs`, `previews.rs`, `queue.rs` (dùng `resolve_theme`)
- Tạo `crates/edp-api/tests/themes.rs`
- Sửa `docs/api/openapi.yaml`

**Giao diện sinh ra:** `themes::resolve_theme`, `themes::clean_name`, `store_themes::{PersonalThemeRow, InsertTheme, UpdateTheme, MAX_PERSONAL_THEMES}`.

- [ ] **Bước 1: migration** (Write):
```sql
BEGIN;

CREATE TABLE personal_theme (
  id           TEXT PRIMARY KEY,
  user_id      TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
  name         TEXT NOT NULL,
  name_key     TEXT NOT NULL,
  version      INTEGER NOT NULL,
  recipe_json  TEXT NOT NULL,
  created_at   TEXT NOT NULL,
  updated_at   TEXT NOT NULL,
  UNIQUE (user_id, name_key)
);
CREATE INDEX personal_theme_user ON personal_theme(user_id, created_at);

PRAGMA user_version = 5;

COMMIT;
```
  Trong `store.rs::migrate` thêm sau khối `v < 4`: `if v < 5 { sqlx::raw_sql(include_str!("../migrations/0005_personal_themes.sql")).execute(&self.pool).await?; }`. Kiểm bảng người dùng tên `user` (đúng như `0001_init.sql`; nếu khác, theo tên thật).

- [ ] **Bước 2: `store_themes.rs`** (theo kiểu `store_images.rs`; mọi truy vấn của bảng này chỉ nằm ở đây):
```rust
//! Bảng `personal_theme` (GĐ1d7a). Cùng tầng với `store.rs`.
use crate::store::Store;
use sqlx::sqlite::SqliteRow;
use sqlx::Row;

/// FR-024 (Đề xuất): tối đa 50 chủ đề cá nhân mỗi người.
pub const MAX_PERSONAL_THEMES: i64 = 50;

#[derive(Debug, Clone)]
pub struct PersonalThemeRow {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub version: i64,
    pub recipe_json: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum InsertTheme {
    Ok,
    NameExists,
    LimitReached,
}

#[derive(Debug)]
pub enum UpdateTheme {
    Ok(PersonalThemeRow),
    NotFound,
    NameExists,
}

const COLS: &str = "id, user_id, name, version, recipe_json, created_at, updated_at";

fn from_row(r: &SqliteRow) -> PersonalThemeRow {
    PersonalThemeRow { id: r.get("id"), user_id: r.get("user_id"), name: r.get("name"), version: r.get("version"), recipe_json: r.get("recipe_json"), created_at: r.get("created_at"), updated_at: r.get("updated_at") }
}

fn is_unique(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(d) if d.is_unique_violation())
}

impl Store {
    /// Chèn nếu người dùng chưa đủ 50 chủ đề (một câu lệnh, không có khoảng hở giữa đếm và chèn); trùng `name_key` của cùng người dùng thì `NameExists`.
    pub async fn insert_personal_theme(&self, t: &PersonalThemeRow, name_key: &str) -> Result<InsertTheme, sqlx::Error> {
        let r = sqlx::query(
            "INSERT INTO personal_theme (id, user_id, name, name_key, version, recipe_json, created_at, updated_at) \
             SELECT ?, ?, ?, ?, ?, ?, ?, ? WHERE (SELECT COUNT(*) FROM personal_theme WHERE user_id = ?) < ?",
        )
        .bind(&t.id)
        .bind(&t.user_id)
        .bind(&t.name)
        .bind(name_key)
        .bind(t.version)
        .bind(&t.recipe_json)
        .bind(&t.created_at)
        .bind(&t.updated_at)
        .bind(&t.user_id)
        .bind(MAX_PERSONAL_THEMES)
        .execute(&self.pool)
        .await;
        match r {
            Ok(res) if res.rows_affected() == 1 => Ok(InsertTheme::Ok),
            Ok(_) => Ok(InsertTheme::LimitReached),
            Err(e) if is_unique(&e) => Ok(InsertTheme::NameExists),
            Err(e) => Err(e),
        }
    }

    pub async fn list_personal_themes(&self, user_id: &str) -> Result<Vec<PersonalThemeRow>, sqlx::Error> {
        let rows = sqlx::query(&format!("SELECT {COLS} FROM personal_theme WHERE user_id = ? ORDER BY created_at, id")).bind(user_id).fetch_all(&self.pool).await?;
        Ok(rows.iter().map(from_row).collect())
    }

    pub async fn get_personal_theme(&self, user_id: &str, id: &str) -> Result<Option<PersonalThemeRow>, sqlx::Error> {
        let row = sqlx::query(&format!("SELECT {COLS} FROM personal_theme WHERE id = ? AND user_id = ?")).bind(id).bind(user_id).fetch_optional(&self.pool).await?;
        Ok(row.as_ref().map(from_row))
    }

    /// Đổi tên và/hoặc nội dung; có `recipe_json` thì `version` tăng 1 (đổi tên thì không).
    pub async fn update_personal_theme(&self, user_id: &str, id: &str, name: Option<(&str, &str)>, recipe_json: Option<&str>, now: &str) -> Result<UpdateTheme, sqlx::Error> {
        let mut sql = String::from("UPDATE personal_theme SET updated_at = ?");
        if name.is_some() {
            sql.push_str(", name = ?, name_key = ?");
        }
        if recipe_json.is_some() {
            sql.push_str(", recipe_json = ?, version = version + 1");
        }
        sql.push_str(" WHERE id = ? AND user_id = ?");
        let mut q = sqlx::query(&sql).bind(now);
        if let Some((n, k)) = name {
            q = q.bind(n).bind(k);
        }
        if let Some(j) = recipe_json {
            q = q.bind(j);
        }
        match q.bind(id).bind(user_id).execute(&self.pool).await {
            Ok(res) if res.rows_affected() == 0 => Ok(UpdateTheme::NotFound),
            Ok(_) => Ok(match self.get_personal_theme(user_id, id).await? {
                Some(row) => UpdateTheme::Ok(row),
                None => UpdateTheme::NotFound,
            }),
            Err(e) if is_unique(&e) => Ok(UpdateTheme::NameExists),
            Err(e) => Err(e),
        }
    }

    pub async fn delete_personal_theme(&self, user_id: &str, id: &str) -> Result<bool, sqlx::Error> {
        Ok(sqlx::query("DELETE FROM personal_theme WHERE id = ? AND user_id = ?").bind(id).bind(user_id).execute(&self.pool).await?.rows_affected() == 1)
    }
}
```

- [ ] **Bước 3: `themes.rs`:**
```rust
//! Chủ đề cá nhân ở tầng API (GĐ1d7a): danh sách hợp nhất, tạo, sửa, xóa, và `resolve_theme` thay chỗ tra `st.themes`.
use crate::clock::fmt;
use crate::error::ApiError;
use crate::routes::{ActiveUser, AppState};
use crate::store_themes::{InsertTheme, PersonalThemeRow, UpdateTheme};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use edp_core::Recipe;
use edp_theme::{global_part, personal_theme, Theme};
use serde::Deserialize;
use serde_json::{json, Value};

pub const PERSONAL_PREFIX: &str = "my-";

fn name_invalid() -> ApiError {
    ApiError::bad_request("THEME_NAME_INVALID", "Tên chủ đề phải từ 1 đến 60 ký tự, không có ký tự điều khiển")
}

fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "THEME_NOT_FOUND", "Không có chủ đề này")
}

fn invalid(detail: String) -> ApiError {
    ApiError::bad_request("RECIPE_INVALID", "Recipe không hợp lệ").with_extra(json!({"detail": detail.chars().take(200).collect::<String>()}))
}

/// Cắt khoảng trắng hai đầu, kiểm 1 đến 60 ký tự và không ký tự điều khiển. Trả (tên, khóa so trùng không phân biệt hoa thường).
pub fn clean_name(raw: &str) -> Result<(String, String), ApiError> {
    let n = raw.trim();
    let len = n.chars().count();
    if len == 0 || len > 60 || n.chars().any(char::is_control) {
        return Err(name_invalid());
    }
    Ok((n.to_string(), n.to_lowercase()))
}

fn theme_of(row: &PersonalThemeRow) -> Result<Theme, ApiError> {
    let recipe = Recipe::from_json(&row.recipe_json).map_err(|e| {
        tracing::error!(theme_id = %row.id, "Recipe chủ đề cá nhân hỏng: {e}");
        ApiError::internal()
    })?;
    personal_theme(&row.id, row.version as u32, &row.name, &recipe).map_err(|e| {
        tracing::error!(theme_id = %row.id, "không dựng được chủ đề cá nhân: {e}");
        ApiError::internal()
    })
}

/// Chủ đề có sẵn trước, rồi chủ đề cá nhân của chính `user_id`; không thấy (kể cả của người khác) thì `None`.
pub async fn resolve_theme(st: &AppState, user_id: &str, theme_id: &str) -> Result<Option<Theme>, ApiError> {
    if let Some(t) = st.themes.iter().find(|t| t.id == theme_id) {
        return Ok(Some(t.clone()));
    }
    if !theme_id.starts_with(PERSONAL_PREFIX) {
        return Ok(None);
    }
    match st.store.get_personal_theme(user_id, theme_id).await? {
        Some(row) => Ok(Some(theme_of(&row)?)),
        None => Ok(None),
    }
}

fn item(row: &PersonalThemeRow) -> Value {
    json!({"id": row.id, "version": row.version, "name": {"en": row.name, "vi": row.name}, "kind": "personal"})
}

/// Đọc, kẹp biên, kiểm schema như `PUT /recipe`, rồi lấy phần toàn cục và thử dựng thành chủ đề. Trả (JSON đã lưu, phần đã bỏ).
fn prepare(recipe: Value) -> Result<(String, Vec<&'static str>), ApiError> {
    let mut r: Recipe = serde_json::from_value(recipe).map_err(|e| invalid(e.to_string()))?;
    r.clamp_to_ranges();
    r.validate().map_err(invalid)?;
    let (g, dropped) = global_part(&r);
    personal_theme("my-check", 1, "check", &g).map_err(invalid)?;
    Ok((serde_json::to_string(&g).map_err(|e| invalid(e.to_string()))?, dropped))
}

pub async fn list(State(st): State<AppState>, ActiveUser(user): ActiveUser) -> Result<Json<Value>, ApiError> {
    let mut items: Vec<Value> = st.themes.iter().map(|t| json!({"id": t.id, "version": t.version, "name": {"en": t.name.en, "vi": t.name.vi}, "kind": "builtin"})).collect();
    items.extend(st.store.list_personal_themes(&user.id).await?.iter().map(item));
    Ok(Json(Value::Array(items)))
}

#[derive(Deserialize)]
pub struct CreateBody {
    name: String,
    recipe: Value,
}

pub async fn create(State(st): State<AppState>, ActiveUser(user): ActiveUser, Json(b): Json<CreateBody>) -> Result<Response, ApiError> {
    let (name, key) = clean_name(&b.name)?;
    let (recipe_json, dropped) = prepare(b.recipe)?;
    let now = fmt(st.now());
    let row = PersonalThemeRow { id: format!("{PERSONAL_PREFIX}{}", uuid::Uuid::new_v4().simple()), user_id: user.id.clone(), name, version: 1, recipe_json, created_at: now.clone(), updated_at: now };
    match st.store.insert_personal_theme(&row, &key).await? {
        InsertTheme::Ok => {
            let mut v = item(&row);
            v["dropped"] = json!(dropped);
            Ok((StatusCode::CREATED, Json(v)).into_response())
        }
        InsertTheme::NameExists => Err(ApiError::new(StatusCode::CONFLICT, "THEME_NAME_EXISTS", "Đã có chủ đề cùng tên")),
        InsertTheme::LimitReached => Err(ApiError::new(StatusCode::CONFLICT, "THEME_LIMIT_REACHED", "Đã đạt tối đa 50 chủ đề cá nhân")),
    }
}

#[derive(Deserialize)]
pub struct UpdateBody {
    name: Option<String>,
    recipe: Option<Value>,
}

pub async fn update(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>, Json(b): Json<UpdateBody>) -> Result<Response, ApiError> {
    if b.name.is_none() && b.recipe.is_none() {
        return Err(ApiError::bad_request("THEME_UPDATE_EMPTY", "Cần name hoặc recipe"));
    }
    let name = b.name.as_deref().map(clean_name).transpose()?;
    let prepared = b.recipe.map(prepare).transpose()?;
    let (recipe_json, dropped) = match prepared {
        Some((j, d)) => (Some(j), d),
        None => (None, Vec::new()),
    };
    let nm = name.as_ref().map(|(n, k)| (n.as_str(), k.as_str()));
    match st.store.update_personal_theme(&user.id, &id, nm, recipe_json.as_deref(), &fmt(st.now())).await? {
        UpdateTheme::Ok(row) => {
            let mut v = item(&row);
            v["dropped"] = json!(dropped);
            Ok(Json(v).into_response())
        }
        UpdateTheme::NotFound => Err(not_found()),
        UpdateTheme::NameExists => Err(ApiError::new(StatusCode::CONFLICT, "THEME_NAME_EXISTS", "Đã có chủ đề cùng tên")),
    }
}

pub async fn delete(State(st): State<AppState>, ActiveUser(user): ActiveUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    if st.store.delete_personal_theme(&user.id, &id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found())
    }
}
```

- [ ] **Bước 4: nối đường dẫn và thay chỗ tra** (đọc từng tệp rồi sửa, giữ phần còn lại):
  - `routes.rs`: `use crate::{exports, images, previews, recipes, themes};`; thay dòng `.route("/v1/themes", get(recipes::themes))` bằng ba dòng: `.route("/v1/themes", get(themes::list))`, `.route("/v1/themes/personal", post(themes::create))`, `.route("/v1/themes/personal/{id}", put(themes::update).delete(themes::delete))`; thêm `delete` vào `use axum::routing::{...}`. Xóa hàm `recipes::themes` và import không còn dùng.
  - `recipes.rs::auto_edit`: `let theme = crate::themes::resolve_theme(&st, &user.id, &b.theme_id).await?.ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "THEME_NOT_FOUND", "Không có chủ đề này"))?;` (các chỗ dùng `theme.id`, `theme.version` giữ nguyên, nay là giá trị sở hữu).
  - `previews.rs::theme_preview`: dòng tra chủ đề (hiện `st.themes.iter().find(...).cloned()...`) → `crate::themes::resolve_theme(&st, &user.id, &theme_id).await?.ok_or_else(...)?` giữ nguyên mã lỗi `THEME_NOT_FOUND` 404.
  - `queue.rs::run_auto_edit`: `let theme = crate::themes::resolve_theme(st, &image.user_id, &theme_id).await.ok().flatten();` (đường lỗi `THEME_NOT_FOUND` phía dưới giữ nguyên).

- [ ] **Bước 5: test** `crates/edp-api/tests/themes.rs`. Sao các hàm trợ giúp (`rnd`, `Env`, `env`, `Resp`, `send`, `call`, `get`, `token_of`, `user_session`, `synthetic_proxy`, `seed`) từ đầu `tests/previews.rs` (dòng 1 đến khoảng 163) và thêm hàm `post_json`/`put_json`/`delete` theo mẫu `call`. Test (mỗi test một `env(&[], with_skin)`; chỉ test dùng xem trước cần `with_skin = true`):
  1. `create_list_update_delete`: A tạo hai chủ đề từ `{"tone":{"contrast":12}}` → 201, `id` bắt đầu `my-`, `version` 1, `kind` `personal`, `dropped` `[]`. `GET /v1/themes` có 5 phần tử `kind: builtin` trước rồi 2 phần tử `personal` theo thứ tự tạo. `PUT` đổi tên → `version` vẫn 1; `PUT` có `recipe` → `version` 2. `DELETE` → 204 rồi danh sách còn 1; `DELETE` lần hai → 404 `THEME_NOT_FOUND`.
  2. `names_are_validated_and_unique_per_user`: tên rỗng, toàn khoảng trắng, 61 ký tự, chứa `\n` → 422 `THEME_NAME_INVALID`; tên đúng 60 ký tự và có khoảng trắng đầu cuối được cắt → 201; `"Mẫu"` rồi `"mẪu"` → 409 `THEME_NAME_EXISTS`; `PUT` đổi tên sang tên của chủ đề khác → 409; người dùng B dùng được tên của A.
  3. `limit_is_50_per_user`: A tạo 50 (tên `t00`..`t49`), cái thứ 51 → 409 `THEME_LIMIT_REACHED`; B vẫn tạo được; xóa một của A rồi tạo lại → 201.
  4. `others_cannot_see_edit_delete_or_use_a_theme` (AC-FR-023-02): B thấy `GET /v1/themes` không có chủ đề của A; B `PUT`/`DELETE` id của A → 404 `THEME_NOT_FOUND`; B `GET .../theme-preview/<id của A>` và `POST .../auto-edit` với id của A (trên ảnh `seed` của B) → 404 `THEME_NOT_FOUND`.
  5. `builtin_ids_are_read_only`: `PUT`/`DELETE /v1/themes/personal/neutral-muse` → 404.
  6. `saving_drops_exposure_and_layers` (AC-FR-023-01): POST với Recipe có `base.exposure` 1.2 và một lớp hợp lệ (lấy mẫu lớp trong test của `previews.rs` có sẵn, ví dụ lớp `auto-skin` hay lớp cọ) → `dropped == ["base","layers"]`; đọc `st.store.get_personal_theme` thì `recipe_json` không chứa `"layers"` và `base.exposure` là 0.
  7. `bad_recipe_is_rejected`: `recipe` = `{"tone":{"contrast":"x"}}` → 422 `RECIPE_INVALID`; `recipe` vượt khoảng (`contrast` 500) được kẹp về 100 và lưu (kiểm bằng `get_personal_theme`); `PUT` chỉ `{}` → 422 `THEME_UPDATE_EMPTY`.
  8. `a_personal_theme_previews_and_the_version_changes_the_key` (`with_skin = true`): `seed` ảnh sẵn sàng cho A; tạo chủ đề; `GET /v1/images/{id}/theme-preview/{theme}?size=160` → 200 `image/jpeg`; có tệp `theme-<id>-v1-160.jpg` trong thư mục đệm (dùng `cache_files`); `PUT` có `recipe` → lần gọi tiếp ra tệp `...-v2-160.jpg` và `ETag` khác.
  9. `auto_edit_accepts_a_personal_theme` (`with_skin = true`): `POST /v1/images/{id}/auto-edit` với `theme_id` cá nhân → 202 có `theme_id` và `theme_version`; `GET /v1/jobs/{job_id}` → trạng thái `queued` (worker không chạy trong test).
  10. `deleting_a_theme_keeps_the_images_recipe`: `seed` ảnh kèm Recipe có `theme {id: "my-x", version: 1}` (hoặc tạo chủ đề thật rồi ghi Recipe qua `PUT /recipe` với `theme` đó); xóa chủ đề; `GET /recipe` không đổi.
  11. `resolve_theme_prefers_builtin_and_ignores_unknown_prefixes`: gọi trực tiếp `edp_api::themes::resolve_theme`: `neutral-muse` → `Some`; `my-khongco` → `None`; `khac` → `None`.

- [ ] **Bước 6: chạy** (kiểm không có `edp-api.exe` đang chạy trước): `. E:\tools\edp-env.ps1; cargo test -p edp-api --test themes -j 1`, rồi `cargo test -p edp-api --lib -j 1` và `cargo test -p edp-api --test previews -j 1` (đảm bảo không hồi quy; `--test api` cũng chạy). Test cần mô hình ở `models/` (có sẵn). Tất cả đạt.

- [ ] **Bước 7: `docs/api/openapi.yaml`:** đọc cách khai báo `/v1/themes` hiện có; thêm trường `kind` (enum `builtin`, `personal`) vào lược đồ phần tử, và ba đường dẫn mới (`POST /v1/themes/personal`, `PUT` và `DELETE /v1/themes/personal/{id}`) theo đúng định dạng tệp (mã lỗi và thân như spec mục 5).

- [ ] **Bước 8: báo cáo** trong tin nhắn: số test đạt từng nhóm, lệch so plan, tệp đã đổi.

---

## Task 3 — Giao diện: hộp thoại lưu, nhóm "Chủ đề của tôi"

**Tệp:**
- Sửa `web/src/api/themes.ts`, `web/src/api/errors.ts`
- Tạo `web/src/components/SaveThemeDialog.tsx`, `web/src/components/PersonalThemeActions.tsx`
- Sửa `web/src/components/ThemeCard.tsx`, `web/src/screens/ThemeScreen.tsx`, `web/src/editor/EditorWorkspace.tsx`
- Sửa `web/src/i18n/en.json`, `vi.json`, `web/src/styles/components.css`
- Tạo `web/tests/d7a.test.tsx`

Trước khi viết: đọc `web/src/api/recipe.ts` (kiểu `Recipe`), `web/src/i18n/index.tsx` (`t(key, params)`), `components.css` (lớp `.dialog`, `.field`, `.field-hint`, `.theme-card`, `.banner`), `web/tests/d6b.test.tsx` (mẫu `mockFetch`, `mount`). Tái dùng, không phát minh API.

- [ ] **Bước 1: API client** (`api/themes.ts`):
```ts
export type ThemeKind = 'builtin' | 'personal'
export interface Theme { id: string; version: number; name: { en: string; vi: string }; kind?: ThemeKind }
export interface PersonalSaved { id: string; version: number; name: { en: string; vi: string }; kind: 'personal'; dropped: string[] }
export const isPersonal = (t: Theme) => t.kind === 'personal'
export const createPersonalTheme = (name: string, recipe: unknown) => api<PersonalSaved>('POST', '/v1/themes/personal', { name, recipe })
export const updatePersonalTheme = (id: string, body: { name?: string; recipe?: unknown }) => api<PersonalSaved>('PUT', `/v1/themes/personal/${encodeURIComponent(id)}`, body)
export const deletePersonalTheme = (id: string) => api<void>('DELETE', `/v1/themes/personal/${encodeURIComponent(id)}`)
```
  (giữ `listThemes`, `themeName`). `kind` tùy chọn để mã và test cũ không phải sửa; vắng mặt coi như `builtin`. `errors.ts`: thêm `THEME_NAME_INVALID`, `THEME_NAME_EXISTS`, `THEME_LIMIT_REACHED`, `RECIPE_INVALID`, `THEME_UPDATE_EMPTY` vào `KNOWN`.

- [ ] **Bước 2: i18n.** Thêm vào cả `en.json` và `vi.json` (cùng khóa, cùng số khóa):

| Khóa | EN | VI |
|---|---|---|
| `theme.mine` | My themes | Chủ đề của tôi |
| `theme.showPreview` | Preview | Xem trước |
| `theme.rename` | Rename | Đổi tên |
| `theme.nameLabel` | Theme name | Tên chủ đề |
| `theme.delete` | Delete | Xóa |
| `theme.deleteTitle` | Delete this theme? | Xóa chủ đề này? |
| `theme.deleteBody` | “{name}” will be removed. Photos already edited with it keep their edits. | “{name}” sẽ bị xóa. Ảnh đã chỉnh bằng chủ đề này vẫn giữ nguyên chỉnh sửa. |
| `editor.saveTheme` | Save as my theme | Lưu thành chủ đề của tôi |
| `saveTheme.title` | Save as my theme | Lưu thành chủ đề của tôi |
| `saveTheme.intro` | Saves the tone, color and detail settings so you can use them on other photos. | Lưu các thiết lập tông, màu và chi tiết để dùng cho ảnh khác. |
| `saveTheme.modeNew` | Save as a new theme | Lưu thành chủ đề mới |
| `saveTheme.modeUpdate` | Update “{name}” | Cập nhật “{name}” |
| `saveTheme.save` | Save | Lưu |
| `saveTheme.saved` | Saved “{name}”. You can pick it at the theme step. | Đã lưu “{name}”. Bạn chọn được nó ở bước chọn chủ đề. |
| `saveTheme.dropped` | Not included (these belong to this photo only): {parts}. | Không gồm (chỉ thuộc về ảnh này): {parts}. |
| `saveTheme.part.base` | exposure and white balance | phơi sáng và cân bằng trắng |
| `saveTheme.part.layers` | regions | vùng |
| `saveTheme.part.lut` | LUT | LUT |
| `error.THEME_NAME_INVALID` | The name must be 1 to 60 characters. | Tên phải từ 1 đến 60 ký tự. |
| `error.THEME_NAME_EXISTS` | You already have a theme with this name. | Bạn đã có chủ đề trùng tên này. |
| `error.THEME_LIMIT_REACHED` | You have reached the limit of 50 personal themes. Delete one first. | Bạn đã đạt tối đa 50 chủ đề cá nhân. Hãy xóa bớt một chủ đề. |
| `error.RECIPE_INVALID` | These settings cannot be saved as a theme. | Không lưu được các thiết lập này thành chủ đề. |
| `error.THEME_UPDATE_EMPTY` | Nothing to update. | Không có gì để cập nhật. |

  (nếu `common.save`, `common.cancel`, `common.close` đã có thì dùng lại, không thêm khóa trùng nghĩa.)

- [ ] **Bước 3: `SaveThemeDialog.tsx`.** Props `{ open: boolean; recipe: Recipe; onClose: () => void }`. Dùng `<dialog>` gốc theo mẫu `ConflictDialog` (`showModal` khi `open`, focus ô tên, Esc đóng khi không bận, `aria-labelledby`). Hành vi:
  - Khi mở: gọi `listThemes()`; `current = list.find(t => isPersonal(t) && t.id === recipe.theme?.id)`. Có `current` thì hiện hai radio `saveTheme.modeNew` (mặc định) và `saveTheme.modeUpdate` (tên `current`); không có thì không hiện radio.
  - Ô văn bản `theme.nameLabel` (`maxLength` 60, gắn nhãn đúng). Chế độ cập nhật ẩn ô tên.
  - Nút **Save**: chế độ mới → `createPersonalTheme(name, recipe)`; cập nhật → `updatePersonalTheme(current.id, { recipe })`. Lỗi → `apiErrorMessage(tk, e)` ở `role="alert"` trong hộp thoại, giữ hộp mở.
  - Thành công: thay nội dung bằng `saveTheme.saved` (+ `saveTheme.dropped` với `{parts}` nối bằng ", " từ `saveTheme.part.<phần>` nếu `dropped` không rỗng) và nút Close.
  - Đặt lại trạng thái khi mở lại.

- [ ] **Bước 4: Editor.** Trong `EditorWorkspace.tsx` thêm nút `type="button" className="button"` (biểu tượng `Bookmark` của `lucide-react`) nhãn `editor.saveTheme` ngay **trước** liên kết `result.change`, mở `SaveThemeDialog` với `recipe={state.recipe}`; thêm state `saveThemeOpen`. Không đổi hành vi khác.

- [ ] **Bước 5: `ThemeCard.tsx`.** Thêm hai prop tùy chọn: `lazy?: boolean` và `actions?: ReactNode`. Khi `lazy`: trạng thái `wanted` ban đầu `false`; chưa `wanted` thì **không** đặt `src` cho `<img>` (không có yêu cầu mạng) và khung ảnh hiện chữ tĩnh; một nút `type="button" className="button"` nhãn `theme.showPreview` đặt cạnh nút Retry (ngoài `<label>`) bật `wanted`. Không `lazy` thì hành vi cũ giữ nguyên từng chữ (test cũ không đổi). `actions` hiển thị dưới phần nhãn.

- [ ] **Bước 6: `PersonalThemeActions.tsx`.** Props `{ theme: Theme; onChanged: () => void; onDeleted: (id: string) => void }`. Hai nút `Rename` (`theme.rename`) và `Delete` (`theme.delete`). Rename: hiện ô nhập có nhãn `theme.nameLabel` (giá trị ban đầu là tên hiện tại) và nút Save/Cancel; Enter lưu, Esc hủy; gọi `updatePersonalTheme(id, { name })`; lỗi hiện thông điệp `role="alert"`; xong gọi `onChanged()`. Delete: `ConfirmDialog` với `theme.deleteTitle` và `theme.deleteBody` (`{name}`); xác nhận → `deletePersonalTheme(id)` rồi `onDeleted(id)`.

- [ ] **Bước 7: `ThemeScreen.tsx`.** Tách `themes` thành `builtin = themes.filter(t => !isPersonal(t))` và `mine = themes.filter(isPersonal)`. Nhóm có sẵn giữ nguyên (fieldset, legend `theme.group`). Nếu `mine.length > 0`: thêm `<fieldset className="theme-group" disabled={busy}>` legend `theme.mine` với `ThemeCard` truyền `lazy` và `actions={<PersonalThemeActions .../>}`. `onChanged` gọi `reloadThemes`; `onDeleted(id)` gọi `reloadThemes` và nếu `selected === id` thì `setSelected(null)`. `data-theme-id` trên thẻ giữ nguyên để selector cũ dùng được. Nút Apply dùng chung.

- [ ] **Bước 8: CSS.** Thêm tối thiểu vào `components.css` cho dòng hành động của thẻ cá nhân và ô đổi tên (tái dùng biến màu và khoảng cách có sẵn trong `tokens.css`, không màu mới tùy ý). Mục tiêu bấm: nút cao ít nhất như nút `.button` hiện có.

- [ ] **Bước 9: test** `web/tests/d7a.test.tsx` (mẫu `mockFetch`, `mount` từ `d6b.test.tsx`; danh sách chủ đề giả gồm 5 có sẵn `kind: 'builtin'` và 2 cá nhân `my-a` "Của tôi" và `my-b`):
  1. Bước ② hiện nhóm "My themes" với hai thẻ; **không** có yêu cầu `theme-preview/my-a` cho đến khi bấm Preview của thẻ đó; sau khi bấm có đúng một yêu cầu; 5 thẻ có sẵn vẫn tự tải.
  2. Không có chủ đề cá nhân → không có nhóm "My themes".
  3. Rename: bấm, nhập tên mới, Enter → `PUT /v1/themes/personal/my-a` thân `{name}` có tiêu đề `X-EDP-Request: 1`; sau đó gọi lại `GET /v1/themes`.
  4. Rename lỗi 409 `THEME_NAME_EXISTS` → hiện thông điệp `error.THEME_NAME_EXISTS` bằng tiếng Anh, ô nhập còn mở.
  5. Delete: bấm Delete → hộp xác nhận hiện tên; xác nhận → `DELETE /v1/themes/personal/my-a`; thẻ biến mất sau khi tải lại; nếu thẻ đang chọn thì Apply bị khóa trở lại.
  6. `SaveThemeDialog` (render riêng trong `I18nProvider`): lưu mới → `POST /v1/themes/personal` thân `{name, recipe}`; thành công hiện `saveTheme.saved` và dòng `saveTheme.dropped` với "exposure and white balance, regions" khi `dropped = ['base','layers']`; không hiện dòng đó khi `dropped = []`.
  7. `SaveThemeDialog`: lỗi 409 `THEME_LIMIT_REACHED` → hiện thông điệp, hộp còn mở; `recipe.theme.id = 'my-a'` thuộc danh sách cá nhân → có radio "Update “Của tôi”" và chọn nó rồi Save gọi `PUT /v1/themes/personal/my-a` thân `{recipe}`; recipe không có theme cá nhân → không có radio.
  8. i18n: `en.json` và `vi.json` có cùng tập khóa (test i18n có sẵn của dự án vẫn đạt).

- [ ] **Bước 10: chạy** (trong `web/`, `$env:npm_config_cache='E:\tools\npm-cache'`): `npm run build:wasm` (nếu `web/src/wasm/pkg` chưa có), `npm run typecheck` (tên script theo `package.json`), `npm test -- --run`, `npm run build`. Tất cả đạt; số Vitest cũ (394) giữ nguyên đạt và tăng thêm test mới.

- [ ] **Bước 11: báo cáo** trong tin nhắn: số Vitest, lệch so plan, kích thước JS/CSS sau build.

---

## Task 4 — Kiểm thử từ đầu đến cuối (Playwright, RAW thật) và hồi quy

**Tệp:** Tạo `web/e2e/d7a.spec.ts`; chỉ sửa `web/e2e/helpers.ts` nếu cần thêm hàm trợ giúp.

Trước khi viết đọc `web/e2e/d6c4.spec.ts` (mẫu gần nhất), `helpers.ts`, và `tools/web/run_e2e_web.ps1` (cách dựng máy chủ thật, biến môi trường, `-RawCount`). Mọi test đặt `page.setDefaultTimeout(60_000)` (bài học d6c2b).

- [ ] **Bước 1: dựng lại bản release cần thiết:** `edp-auto` không đổi so với trước d7a nhưng `edp-api` đổi; làm đúng theo `run_e2e_web.ps1` (nó dựng máy chủ thật). Kiểm không có `edp-api.exe` đang chạy trước khi chạy.

- [ ] **Bước 2: `d7a.spec.ts`**, luồng (trên 2 ảnh RAW, mỗi trình duyệt Chrome và Edge như các spec trước):
  1. Đăng nhập, mở ảnh A tới Editor, kéo thanh Contrast lên +20 và Saturation xuống −10; bấm **Save as my theme**, nhập tên `Thử nghiệm e2e`, Save → thấy thông báo đã lưu.
  2. Mở lại tên trùng (viết hoa khác) → thông báo `THEME_NAME_EXISTS`.
  3. Vào bước ② của ảnh B: có nhóm "My themes" với thẻ `Thử nghiệm e2e`, **chưa** có ảnh xem trước; bấm Preview → ảnh hiện (chờ tối đa 120 s); chọn thẻ, Apply → sang bước ③; Recipe của ảnh B có `theme.id` bắt đầu `my-` (đọc `GET /v1/images/{id}/recipe` bằng `page.request`) và `tone.contrast` khác 0 (đúng nguồn, trừ điều chỉnh của luật bảo vệ).
  4. Quay lại bước ②: Rename thành `Đổi tên e2e` → thẻ đổi tên; Delete, xác nhận → thẻ biến mất; Recipe của ảnh B không đổi (so sánh `revision` và `theme`).
  5. Cổng quyền: tài khoản thứ hai (dùng cách các spec trước tạo người dùng thứ hai nếu có; nếu không có sẵn thì dùng `page.request` đăng nhập tài khoản khác) không thấy chủ đề cá nhân của người dùng đầu trong `GET /v1/themes`.
  6. axe: 0 vi phạm serious/critical ở hộp thoại lưu (mở) và nhóm "My themes", theo cách các spec trước gọi axe.
  7. Không có yêu cầu mạng ra ngoài, không vi phạm CSP, không lỗi JavaScript (fixture có sẵn).

- [ ] **Bước 3: chạy** `tools\web\run_e2e_web.ps1 -RawCount 2` (khoảng 10 đến 15 phút; log UTF-8 ở `target\review\...` theo script). Hồi quy: toàn bộ e2e cũ cũng chạy (44/44 trước d7a) cộng test mới; ghi số đạt. Chạy `cargo test --workspace -j 1` **chỉ khi** bộ nhớ ảo trống ≥ 6 GB và theo các biến môi trường ở CLAUDE.md (mất khoảng 50 phút); nếu không đủ điều kiện, báo "chưa chạy" kèm lý do.

- [ ] **Bước 4: báo cáo** trong tin nhắn: số e2e đạt trên từng trình duyệt, lệch, lỗi tìm thấy; **không** tuyên bố đạt khi chưa thấy bằng chứng.

---

## Task 5 — Tài liệu và đóng lát (mô hình chính, không giao Haiku)

- [ ] `docs/gd1/GD1d7a-results.md` (tiêu chí 1 đến 8 của spec, số đo thật, giới hạn), `docs/gd1/GD1d7a-huong-dan-duyet-chu-de-ca-nhan.md` (hướng dẫn duyệt bằng mắt: dừng/xóa máy chủ thử, các bước lưu, xem, áp, đổi tên, xóa), cập nhật `CLAUDE.md` (bảng bản đồ tài liệu và dòng trạng thái), bộ nhớ dự án.
- [ ] Tiêu chí 8 (duyệt bằng mắt) là `PENDING_OWNER` cho đến khi chủ dự án trả lời.
