//! Dò chủ đề có sẵn khớp câu mô tả (GĐ1d7c): `POST /v1/themes/match`. Tất định, không gọi mô hình, chạy tức thì.
//! Người dùng gõ mô tả: nếu một chủ đề (có sẵn hoặc của chính họ) đã diễn đạt đúng ý thì dùng nó; không thì mới tạo chủ đề mới.
use crate::error::ApiError;
use crate::intent::fold;
use crate::llm;
use crate::routes::{ActiveUser, AppState};
use axum::extract::State;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

/// Từ khóa chủ đề có sẵn (`themes/theme-keywords.json`, khóa `_note` bỏ qua).
const KEYWORDS: &str = include_str!("../../../themes/theme-keywords.json");

/// Từ đệm (đã bỏ dấu) không mang ý phong cách. Không đưa `toi` (tối) và `do` (đỏ) vào đây vì trùng chữ sau khi bỏ dấu.
const STOP: &[&str] = &[
    "a", "an", "the", "and", "with", "of", "in", "on", "for", "to", "look", "style", "tone", "tones", "theme", "photo", "photos", "image", "very", "more", "slightly", "bit", "little", "my", "me", "i", "want",
    "make", "it", "is", "be", "like", "some", "va", "voi", "mot", "kieu", "phong", "cach", "tong", "mau", "anh", "hoi", "rat",
];

/// Phần câu mô tả phải được chủ đề giải thích mới coi là khớp (3/4 số từ có nghĩa).
const MIN_COVER_NUM: usize = 3;
const MIN_COVER_DEN: usize = 4;

fn tokens(s: &str) -> BTreeSet<String> {
    fold(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !STOP.contains(w)).map(str::to_string).collect()
}

/// Ứng viên: tên (khớp đúng tên được ưu tiên) và từ khóa.
pub struct Cand {
    pub id: String,
    pub personal: bool,
    pub names: Vec<String>,
    pub keywords: Vec<String>,
}

/// Chỉ số ứng viên khớp nhất và tỷ lệ từ được giải thích (đếm, tổng), hoặc `None` khi không đủ rõ hay hòa.
pub fn best(desc: &str, cands: &[Cand]) -> Option<(usize, usize, usize)> {
    let d = tokens(desc);
    if d.is_empty() {
        return None;
    }
    // (số từ được giải thích, khớp đúng tên, của người dùng, chỉ số)
    let mut scored: Vec<(usize, bool, bool, usize)> = Vec::new();
    for (i, c) in cands.iter().enumerate() {
        let name_sets: Vec<BTreeSet<String>> = c.names.iter().map(|n| tokens(n)).collect();
        let mut set: BTreeSet<String> = name_sets.iter().flatten().cloned().collect();
        for k in &c.keywords {
            set.extend(tokens(k));
        }
        let covered = d.iter().filter(|w| set.contains(*w)).count();
        if covered * MIN_COVER_DEN < d.len() * MIN_COVER_NUM {
            continue;
        }
        let exact = name_sets.iter().any(|n| !n.is_empty() && *n == d);
        scored.push((covered, exact, c.personal, i));
    }
    scored.sort_by(|a, b| (b.0, b.1, b.2).cmp(&(a.0, a.1, a.2)));
    let top = *scored.first()?;
    if scored.get(1).is_some_and(|s| (s.0, s.1, s.2) == (top.0, top.1, top.2)) {
        return None; // hòa: không đoán
    }
    Some((top.3, top.0, d.len()))
}

fn keyword_map() -> &'static HashMap<String, Vec<String>> {
    static M: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    M.get_or_init(|| {
        let v: Value = serde_json::from_str(KEYWORDS).expect("themes/theme-keywords.json hợp lệ");
        v.as_object()
            .expect("themes/theme-keywords.json là đối tượng")
            .iter()
            .filter(|(k, _)| !k.starts_with('_'))
            .map(|(k, v)| (k.clone(), v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()))
            .collect()
    })
}

/// Từ khóa của một chủ đề có sẵn (rỗng nếu chưa khai báo).
pub fn builtin_keywords(id: &str) -> Vec<String> {
    keyword_map().get(id).cloned().unwrap_or_default()
}

#[derive(Deserialize)]
pub struct MatchBody {
    description: String,
}

pub async fn handler(State(st): State<AppState>, ActiveUser(user): ActiveUser, Json(b): Json<MatchBody>) -> Result<Json<Value>, ApiError> {
    let desc = llm::clean_description(&b.description)?;
    let mut cands: Vec<Cand> = st.themes.iter().map(|t| Cand { id: t.id.clone(), personal: false, names: vec![t.name.en.clone(), t.name.vi.clone()], keywords: builtin_keywords(&t.id) }).collect();
    let mut meta: Vec<Value> = st.themes.iter().map(|t| json!({"id": t.id, "version": t.version, "name": {"en": t.name.en, "vi": t.name.vi}, "kind": "builtin"})).collect();
    for row in st.store.list_personal_themes(&user.id).await? {
        cands.push(Cand { id: row.id.clone(), personal: true, names: vec![row.name.clone()], keywords: Vec::new() });
        meta.push(json!({"id": row.id, "version": row.version, "name": {"en": row.name, "vi": row.name}, "kind": "personal"}));
    }
    let found = best(&desc, &cands).map(|(i, covered, total)| {
        let mut m = meta[i].clone();
        m["covered"] = json!(covered);
        m["total"] = json!(total);
        m
    });
    Ok(Json(json!({ "match": found })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builtin(id: &str, names: &[&str]) -> Cand {
        Cand { id: id.into(), personal: false, names: names.iter().map(|s| s.to_string()).collect(), keywords: builtin_keywords(id) }
    }
    fn all() -> Vec<Cand> {
        vec![
            builtin("studio-pro", &["Studio Professional", "Chuyên nghiệp studio"]),
            builtin("dreamy-muse", &["Dreamy Muse", "Thơ mộng"]),
            builtin("neutral-muse", &["Neutral Muse", "Thơ neutral"]),
            builtin("elegant", &["Elegant", "Thanh lịch, mạnh mẽ"]),
            builtin("warm-film", &["Warm Film", "Phim ấm"]),
        ]
    }
    fn id(desc: &str, c: &[Cand]) -> Option<String> {
        best(desc, c).map(|(i, _, _)| c[i].id.clone())
    }

    #[test]
    fn mo_ta_cua_chu_du_an_khop_warm_film() {
        let c = all();
        assert_eq!(id("nắng chiều vàng ấm", &c).as_deref(), Some("warm-film"));
        assert_eq!(id("nang chieu vang am", &c).as_deref(), Some("warm-film")); // không dấu
        assert_eq!(id("warm golden hour", &c).as_deref(), Some("warm-film"));
        assert_eq!(id("ảnh phim ấm áp", &c).as_deref(), Some("warm-film"));
    }

    #[test]
    fn khop_theo_ten_va_tu_khoa_khac() {
        let c = all();
        assert_eq!(id("Dreamy Muse", &c).as_deref(), Some("dreamy-muse"));
        assert_eq!(id("tông màu thơ mộng", &c).as_deref(), Some("dreamy-muse"));
        assert_eq!(id("luxury and elegant style", &c).as_deref(), Some("elegant"));
        assert_eq!(id("clean white background product", &c).as_deref(), Some("studio-pro"));
    }

    #[test]
    fn mo_ta_rieng_hay_lan_ca_hai_chieu_thi_khong_khop() {
        let c = all();
        assert_eq!(id("black and white high contrast", &c), None);
        assert_eq!(id("gloomy rainy city at dusk", &c), None);
        assert_eq!(id("warm black and white with heavy vignette", &c), None); // "warm" chỉ giải thích một phần
        assert_eq!(id("soft warm", &c), None); // hai chủ đề, mỗi chủ đề một nửa
        assert_eq!(id("làm da đỏ hơn", &c), None);
        assert_eq!(id("chào bạn", &c), None);
        assert_eq!(id("the and of", &c), None); // chỉ từ đệm
    }

    #[test]
    fn chu_de_ca_nhan_khop_theo_ten_va_duoc_uu_tien_khi_hoa() {
        let mut c = all();
        c.push(Cand { id: "my-1".into(), personal: true, names: vec!["Cà phê sáng".into()], keywords: vec![] });
        assert_eq!(id("cà phê sáng", &c).as_deref(), Some("my-1"));
        assert_eq!(id("ca phe", &c).as_deref(), Some("my-1")); // mô tả là một phần của tên vẫn khớp
        // cùng tên với chủ đề có sẵn: chủ đề của người dùng thắng
        c.push(Cand { id: "my-2".into(), personal: true, names: vec!["Phim ấm".into()], keywords: vec![] });
        assert_eq!(id("phim ấm", &c).as_deref(), Some("my-2"));
        // hai chủ đề cá nhân trùng nhau thì không đoán
        c.push(Cand { id: "my-3".into(), personal: true, names: vec!["Phim ấm".into()], keywords: vec![] });
        assert_eq!(id("phim ấm", &c), None);
    }

    #[test]
    fn moi_chu_de_co_san_deu_co_tu_khoa() {
        let themes = edp_theme::builtin_themes().unwrap();
        for t in &themes {
            assert!(!builtin_keywords(&t.id).is_empty(), "thiếu từ khóa cho {}", t.id);
        }
        for k in keyword_map().keys() {
            assert!(themes.iter().any(|t| &t.id == k), "từ khóa của chủ đề không tồn tại: {k}");
        }
    }
}
