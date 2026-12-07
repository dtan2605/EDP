//! Truy vấn gộp lô cho Thư viện hai tab (GĐ1d24, spec CR-009 mục 2.3–2.5). Cùng tầng với `store_images.rs`:
//! mọi truy vấn SQLite nằm ở đây. Mỗi ảnh thuộc đúng một mục: lô mới nhất chứa nó, hoặc chính nó.
use crate::store::Store;
use crate::store_images::{image_from, img_cols, ImageRow};
use sqlx::sqlite::SqliteRow;
use sqlx::{QueryBuilder, Row, Sqlite};

/// Thông tin lô hiển thị ở thẻ (spec mục 2.4). `total`/`done`/`failed` **đếm lại** từ `batch_item` hiện có
/// (xóa ảnh làm lệch cột đã lưu), `status`/`created_at` lấy từ bảng `batch`.
#[derive(Debug, Clone)]
pub struct LibraryBatch {
    pub id: String,
    pub total: i64,
    pub done: i64,
    pub failed: i64,
    pub status: String,
    pub created_at: String,
}

/// Một thẻ trong thư viện: ảnh đại diện, các ảnh thành viên (dùng cho hộp chọn và xuất cả lô) và lô (nếu là thẻ lô).
#[derive(Debug, Clone)]
pub struct LibraryItemRow {
    pub image: ImageRow,
    pub image_ids: Vec<String>,
    pub batch: Option<LibraryBatch>,
}

/// Một nhóm (Đang chỉnh hoặc Chưa chỉnh) đã phân trang.
#[derive(Debug, Clone)]
pub struct LibraryGroup {
    pub total_images: i64,
    pub total_items: i64,
    pub items: Vec<LibraryItemRow>,
    pub next_cursor: Option<String>,
}

/// CTE `member` + `grp`: mỗi ảnh của người dùng gắn `group_key` (`b:<batch>` hoặc `i:<image>`), rồi gom theo khóa.
/// `edited = 1` khi có ít nhất một thành viên `revision >= 1`; `sort_edited`/`sort_fresh` là khóa sắp xếp của hai nhóm.
const MEMBER_GRP: &str = "\
WITH member AS ( \
  SELECT i.id AS image_id, i.created_at, \
         COALESCE((SELECT MAX(r.revision) FROM recipe_revision r WHERE r.image_id = i.id), 0) AS revision, \
         (SELECT r.created_at FROM recipe_revision r WHERE r.image_id = i.id ORDER BY r.revision DESC LIMIT 1) AS last_edit_at, \
         COALESCE( \
           (SELECT 'b:' || b.id FROM batch_item bi JOIN batch b ON b.id = bi.batch_id \
            WHERE bi.image_id = i.id AND b.user_id = i.user_id \
            ORDER BY b.created_at DESC, b.rowid DESC LIMIT 1), \
           'i:' || i.id) AS group_key \
  FROM image i WHERE i.user_id = ? \
), \
grp AS ( \
  SELECT group_key, \
         MAX(CASE WHEN revision >= 1 THEN 1 ELSE 0 END) AS edited, \
         MAX(CASE WHEN revision >= 1 THEN last_edit_at END) AS sort_edited, \
         MAX(created_at) AS sort_fresh, \
         COUNT(*) AS n_images \
  FROM member GROUP BY group_key \
) ";

/// Ảnh đại diện của mục (spec mục 2.3 điều 5): ưu tiên thành viên đã chỉnh, rồi thời điểm chỉnh/tạo lớn nhất, rồi `id` giảm dần.
const REP_IMAGE: &str = "\
(SELECT m.image_id FROM member m WHERE m.group_key = grp.group_key \
 ORDER BY (m.revision >= 1) DESC, COALESCE(m.last_edit_at, m.created_at) DESC, m.image_id DESC LIMIT 1)";

fn batch_from(r: &SqliteRow) -> LibraryBatch {
    LibraryBatch {
        id: r.get("id"),
        total: r.get("total"),
        done: r.get("done"),
        failed: r.get("failed"),
        status: r.get("status"),
        created_at: r.get("created_at"),
    }
}

impl Store {
    /// Một nhóm của Thư viện (`edited = true` là "Đang chỉnh", `false` là "Chưa chỉnh"), đã phân trang.
    /// `cursor` là `(sort_key, group_key)` của mục cuối trang trước; `limit` áp cho số **thẻ** của nhóm này.
    pub async fn list_library(&self, user_id: &str, edited: bool, cursor: Option<(&str, &str)>, limit: i64) -> Result<LibraryGroup, sqlx::Error> {
        let (sort_col, group_filter) = if edited { ("sort_edited", "edited = 1") } else { ("sort_fresh", "edited = 0") };
        let (c_sort, c_key) = match cursor {
            Some((a, b)) => (Some(a), Some(b)),
            None => (None, None),
        };

        // Trang thẻ: khóa nhóm + ảnh đại diện kèm đủ cột của `image_json`.
        let page_sql = format!(
            "{MEMBER_GRP} \
             SELECT p.group_key, p.sort, {cols} \
             FROM ( \
               SELECT group_key, {sort_col} AS sort, {rep} AS rep_image_id \
               FROM grp WHERE {group_filter} \
                 AND (? IS NULL OR {sort_col} < ? OR ({sort_col} = ? AND group_key < ?)) \
               ORDER BY sort DESC, group_key DESC LIMIT ? \
             ) p JOIN image ON image.id = p.rep_image_id \
             ORDER BY p.sort DESC, p.group_key DESC",
            cols = img_cols!(),
            rep = REP_IMAGE,
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(page_sql))
            .bind(user_id)
            .bind(c_sort)
            .bind(c_sort)
            .bind(c_sort)
            .bind(c_key)
            .bind(limit + 1)
            .fetch_all(&self.pool)
            .await?;

        let mut page: Vec<(String, String, ImageRow)> = rows
            .iter()
            .map(|r| (r.get::<String, _>("group_key"), r.get::<String, _>("sort"), image_from(r)))
            .collect();
        let next_cursor = if page.len() as i64 > limit {
            page.truncate(limit as usize);
            page.last().map(|(key, sort, _)| format!("{sort}_{key}"))
        } else {
            None
        };

        // Lô: lấy thứ tự ảnh thành viên và thông tin lô (đếm lại) trong hai truy vấn cho cả trang.
        let batch_ids: Vec<&str> = page.iter().filter_map(|(key, _, _)| key.strip_prefix("b:")).collect();
        let mut members: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        let mut batches: std::collections::HashMap<String, LibraryBatch> = std::collections::HashMap::new();
        if !batch_ids.is_empty() {
            // `image_ids` của thẻ lô là **tất cả** ảnh thành viên theo `batch_item.position` (spec 2.3 điều 4, plan 1.4),
            // khớp với `batch.total` đếm lại từ `batch_item`.
            let mut qb = QueryBuilder::<Sqlite>::new("SELECT batch_id, image_id FROM batch_item WHERE batch_id IN (");
            let mut sep = qb.separated(", ");
            for id in &batch_ids {
                sep.push_bind(*id);
            }
            qb.push(") ORDER BY batch_id, position");
            for r in qb.build().fetch_all(&self.pool).await? {
                members.entry(r.get("batch_id")).or_default().push(r.get("image_id"));
            }

            let mut qb = QueryBuilder::<Sqlite>::new(
                "SELECT b.id, b.status, b.created_at, COUNT(bi.image_id) AS total, \
                 COALESCE(SUM(CASE WHEN bi.status = 'done' THEN 1 ELSE 0 END), 0) AS done, \
                 COALESCE(SUM(CASE WHEN bi.status = 'failed' THEN 1 ELSE 0 END), 0) AS failed \
                 FROM batch b JOIN batch_item bi ON bi.batch_id = b.id \
                 WHERE b.user_id = ",
            );
            qb.push_bind(user_id);
            qb.push(" AND b.id IN (");
            let mut sep = qb.separated(", ");
            for id in &batch_ids {
                sep.push_bind(*id);
            }
            qb.push(") GROUP BY b.id");
            for r in qb.build().fetch_all(&self.pool).await? {
                let b = batch_from(&r);
                batches.insert(b.id.clone(), b);
            }
        }

        let items: Vec<LibraryItemRow> = page
            .into_iter()
            .map(|(key, _sort, image)| match key.strip_prefix("b:") {
                Some(batch_id) => LibraryItemRow {
                    image_ids: members.get(batch_id).cloned().unwrap_or_default(),
                    batch: batches.get(batch_id).cloned(),
                    image,
                },
                None => LibraryItemRow { image_ids: vec![image.id.clone()], batch: None, image },
            })
            .collect();

        // Tổng của nhóm: số thẻ và tổng số ảnh thành viên.
        let count_sql = format!("{MEMBER_GRP} SELECT COUNT(*) AS total_items, COALESCE(SUM(n_images), 0) AS total_images FROM grp WHERE {group_filter}");
        let counts = sqlx::query(sqlx::AssertSqlSafe(count_sql)).bind(user_id).fetch_one(&self.pool).await?;

        Ok(LibraryGroup { total_images: counts.get("total_images"), total_items: counts.get("total_items"), items, next_cursor })
    }
}
