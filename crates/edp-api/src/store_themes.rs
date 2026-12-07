//! Bảng `personal_theme` (GĐ1d7a, GĐ1d7b thêm `exposure_offset`). Cùng tầng với `store.rs`.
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
    pub exposure_offset: f64,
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

fn from_row(r: &SqliteRow) -> PersonalThemeRow {
    PersonalThemeRow {
        id: r.get("id"),
        user_id: r.get("user_id"),
        name: r.get("name"),
        version: r.get("version"),
        recipe_json: r.get("recipe_json"),
        exposure_offset: r.get("exposure_offset"),
        created_at: r.get("created_at"),
        updated_at: r.get("updated_at"),
    }
}

fn is_unique(e: &sqlx::Error) -> bool {
    matches!(e, sqlx::Error::Database(d) if d.is_unique_violation())
}

impl Store {
    /// Chèn nếu người dùng chưa đủ 50 chủ đề (một câu lệnh, không có khoảng hở giữa đếm và chèn); trùng `name_key` của cùng người dùng thì `NameExists`.
    pub async fn insert_personal_theme(&self, t: &PersonalThemeRow, name_key: &str) -> Result<InsertTheme, sqlx::Error> {
        let r = sqlx::query(
            "INSERT INTO personal_theme (id, user_id, name, name_key, version, recipe_json, exposure_offset, created_at, updated_at) \
             SELECT ?, ?, ?, ?, ?, ?, ?, ?, ? WHERE (SELECT COUNT(*) FROM personal_theme WHERE user_id = ?) < ?",
        )
        .bind(&t.id)
        .bind(&t.user_id)
        .bind(&t.name)
        .bind(name_key)
        .bind(t.version)
        .bind(&t.recipe_json)
        .bind(t.exposure_offset)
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
        let rows = sqlx::query("SELECT id, user_id, name, version, recipe_json, exposure_offset, created_at, updated_at FROM personal_theme WHERE user_id = ? ORDER BY created_at, rowid")
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.iter().map(from_row).collect())
    }

    pub async fn get_personal_theme(&self, user_id: &str, id: &str) -> Result<Option<PersonalThemeRow>, sqlx::Error> {
        let row = sqlx::query("SELECT id, user_id, name, version, recipe_json, exposure_offset, created_at, updated_at FROM personal_theme WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.as_ref().map(from_row))
    }

    /// Đổi tên, nội dung và/hoặc độ lệch phơi sáng; vắng tham số thì giữ cột cũ (COALESCE). Đổi nội dung hoặc độ lệch thì `version` tăng 1; đổi tên thì không.
    pub async fn update_personal_theme(
        &self,
        user_id: &str,
        id: &str,
        name: Option<(&str, &str)>,
        recipe_json: Option<&str>,
        exposure_offset: Option<f64>,
        now: &str,
    ) -> Result<UpdateTheme, sqlx::Error> {
        let content_changed = i64::from(recipe_json.is_some() || exposure_offset.is_some());
        let r = sqlx::query(
            "UPDATE personal_theme SET updated_at = ?, name = COALESCE(?, name), name_key = COALESCE(?, name_key), \
             recipe_json = COALESCE(?, recipe_json), exposure_offset = COALESCE(?, exposure_offset), version = version + ? \
             WHERE id = ? AND user_id = ?",
        )
        .bind(now)
        .bind(name.map(|(n, _)| n))
        .bind(name.map(|(_, k)| k))
        .bind(recipe_json)
        .bind(exposure_offset)
        .bind(content_changed)
        .bind(id)
        .bind(user_id)
        .execute(&self.pool)
        .await;
        match r {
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
