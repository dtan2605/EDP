//! Dịch cụm đối tượng sang tiếng Anh trước khi gọi SAM 3 (CR-012, 2026-12-06).
//!
//! SAM 3 dùng tokenizer CLIP huấn luyện tiếng Anh: câu tiếng Việt trả 0 mask
//! (đo 2026-12-06, xem `docs/gd1/CR-012-results.md`). Mô hình ngôn ngữ cục bộ
//! chỉ trả MỘT cụm danh từ; mã dự án kiểm, chuẩn hóa và đệm lại, nên mô hình
//! không quyết định gì ngoài việc dịch.
use crate::routes::AppState;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub const PROMPT: &str = include_str!("../resources/object_prompt_v1.txt");
pub const SCHEMA: &str = include_str!("../resources/object_prompt_schema_v1.json");
/// Phiên bản prompt và schema (vào khóa đệm).
pub const PROMPT_VERSION: u32 = 1;

const CACHE_MAX: usize = 128;
const MAX_WORDS: usize = 5;
const MAX_CHARS: usize = 40;

/// Từ chỉ có (hoặc gần như chỉ có) trong tiếng Việt, đã bỏ dấu. Chỉ dùng để
/// quyết định có cần dịch; đoán nhầm sang tiếng Anh chỉ tốn thời gian, không
/// đổi kết quả. Từ trùng tiếng Anh ("do", "but", "day", "them"…) cố ý không có.
const VI_WORDS: [&str; 60] = [
    "cai", "chiec", "cua", "trong", "tren", "duoi", "voi", "hinh", "anh", "nguoi", "vung", "doi", "tuong", "xe", "coc",
    "ghe", "nha", "cay", "hoa", "troi", "nuoc", "bien", "nui", "meo", "toc", "ao", "quan", "mu", "kinh", "giay", "dep",
    "tui", "sach", "dien", "thoai", "banh", "keo", "dia", "thia", "vai", "xuong", "nhat", "xanh", "vang", "nau", "trang",
    "xam", "bac", "dang", "ong", "chu", "tao", "xoa", "chon", "sua", "lam", "cho", "giup", "nhe", "vay",
];

/// Từ trong cụm dịch không được chứa: chúng nói về yêu cầu, không nói về đối tượng.
const BAD_WORDS: [&str; 10] = ["mask", "layer", "photo", "image", "picture", "select", "selection", "none", "unknown", "object"];

fn cache() -> &'static Mutex<HashMap<String, String>> {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// `true` khi câu không phải tiếng Anh thuần: có ký tự ngoài ASCII (thường là
/// dấu tiếng Việt) hoặc có từ tiếng Việt đã bỏ dấu.
pub fn needs_translation(command: &str) -> bool {
    if !command.is_ascii() {
        return true;
    }
    let folded = crate::intent::fold(command);
    folded
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .any(|w| VI_WORDS.contains(&w))
}

/// Thân yêu cầu chat: tất định, tắt "thinking", ép đầu ra theo schema.
pub fn request_body(command: &str) -> String {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema dịch cụm đối tượng hợp lệ (có kiểm trong test)");
    json!({
        "model": "x",
        "messages": [
            {"role": "system", "content": PROMPT},
            {"role": "user", "content": command},
        ],
        "temperature": 0,
        "seed": 1,
        "max_tokens": 48,
        "cache_prompt": true,
        "chat_template_kwargs": {"enable_thinking": false},
        "response_format": {"type": "json_schema", "json_schema": {"name": "object", "strict": true, "schema": schema}},
    })
    .to_string()
}

/// Đọc `{"object": "..."}` rồi chuẩn hóa thành cụm tiếng Anh ngắn; `None` nếu
/// mô hình không trả cụm dùng được (khi đó nơi gọi giữ cụm từ khóa cũ).
pub fn parse(content: &str) -> Option<String> {
    let v: Value = serde_json::from_str(content.trim()).ok()?;
    clean_phrase(v.get("object")?.as_str()?)
}

/// Chỉ giữ chữ ASCII, số và khoảng trắng; tối đa 5 từ và 40 ký tự. Cụm còn
/// ký tự ngoài ASCII nghĩa là mô hình chưa dịch xong, trả `None`.
pub fn clean_phrase(raw: &str) -> Option<String> {
    if !raw.is_ascii() {
        return None;
    }
    let s: String = raw
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() || s.chars().count() > MAX_CHARS {
        return None;
    }
    let words = s.split(' ').collect::<Vec<_>>();
    if words.len() > MAX_WORDS || words.iter().any(|w| BAD_WORDS.contains(w)) {
        return None;
    }
    Some(s)
}

/// Dịch câu lệnh thành cụm đối tượng tiếng Anh, có đệm theo câu đã bỏ dấu.
/// `None` khi chưa cấu hình mô hình, mô hình bận, hoặc đầu ra không dùng được.
pub async fn english_phrase(st: &AppState, command: &str) -> Option<String> {
    let key = crate::intent::fold(command).trim().to_string();
    if key.is_empty() {
        return None;
    }
    if let Some(hit) = cache().lock().ok().and_then(|c| c.get(&key).cloned()) {
        return Some(hit);
    }
    let started = Instant::now();
    let content = crate::llm::run_chat(st, request_body(command)).await.ok()?;
    let phrase = parse(&content)?;
    if let Ok(mut c) = cache().lock() {
        if c.len() >= CACHE_MAX {
            c.clear();
        }
        c.insert(key, phrase.clone());
    }
    tracing::info!(chars = command.chars().count(), ms = started.elapsed().as_millis() as u64, "đã dịch cụm đối tượng cho SAM3");
    Some(phrase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vietnamese_and_english_commands_are_told_apart() {
        for vi in ["tạo mask cho hình chữ nhật đỏ", "thêm mask cho chiếc cốc", "tao mask cho hinh chu nhat do", "xóa vật thể trong ảnh", "chọn người đàn ông"] {
            assert!(needs_translation(vi), "phải cần dịch: {vi}");
        }
        for en in ["add a mask for the red rectangle", "create a layer for the cup", "select the blue car", "make it warmer"] {
            assert!(!needs_translation(en), "không cần dịch: {en}");
        }
    }

    #[test]
    fn parses_and_cleans_the_model_output() {
        assert_eq!(parse(r#"{"object":"Red Rectangle"}"#).as_deref(), Some("red rectangle"));
        assert_eq!(parse(r#"{"object":"  blue   cup! "}"#).as_deref(), Some("blue cup"));
        assert_eq!(parse(r#"{"object":""}"#), None);
        assert_eq!(parse(r#"{"object":"mask layer"}"#), None);
        assert_eq!(parse(r#"{"object":"one two three four five six"}"#), None);
        assert_eq!(parse(r#"{"object":"hình chữ nhật đỏ"}"#), None);
        assert_eq!(parse("not json"), None);
        // dấu câu bị bỏ, không làm hỏng cụm
        assert_eq!(clean_phrase("woman's-shirt").as_deref(), Some("woman s shirt"));
    }

    #[test]
    fn request_body_is_valid_json_with_schema() {
        let v: Value = serde_json::from_str(&request_body("tạo mask cho chiếc cốc")).unwrap();
        assert_eq!(v["temperature"], 0);
        assert_eq!(v["response_format"]["type"], "json_schema");
        assert_eq!(v["messages"][1]["content"], "tạo mask cho chiếc cốc");
        assert!(v["messages"][0]["content"].as_str().unwrap().contains("English"));
    }
}
