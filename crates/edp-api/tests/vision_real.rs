//! Thử thật mô tả ảnh (GĐ1d18, spike S-16): cần `llama-server`, mô hình thị giác, bộ chiếu và bộ ảnh hiệu chuẩn GĐ1d17; thiếu biến thì bỏ qua.
//! Chạy: `cargo test -j 2 -p edp-api --test vision_real -- --nocapture --test-threads=1`.
//! Đệm và dữ liệu thử ghi ở `target/review/g1d18/vision_data` (không nằm trong kho). Test không in mô tả ảnh ra màn hình.
use edp_api::vision;
use edp_api::{AppState, Config, Store};
use edp_core::ImageBuf;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

const DATA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/review/g1d18/vision_data");
const USER: &str = "u-vision-test";
const IMAGE: &str = "i-nef";

fn load_f32(cal: &str, code: &str) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(format!("{cal}/{code}.json")).unwrap()).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let data: Vec<f32> = std::fs::read(format!("{cal}/{code}.f32")).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

#[tokio::test]
async fn describe_nef_real() {
    let vars = ["EDP_LLAMA_SERVER", "EDP_VLM_MODEL", "EDP_VLM_MMPROJ", "EDP_G1D17_CAL"];
    if vars.iter().any(|v| std::env::var(v).is_err()) {
        eprintln!("bỏ qua: thiếu một trong {vars:?}");
        return;
    }
    let cal = std::env::var("EDP_G1D17_CAL").unwrap();
    let data = PathBuf::from(DATA_DIR);
    // xóa đệm cũ để lần 1 thật sự gọi mô hình
    let _ = std::fs::remove_file(data.join("users").join(USER).join("images").join(IMAGE).join("cache").join("vision-v1.json"));
    std::fs::create_dir_all(&data).unwrap();
    let dir_s = data.to_string_lossy().into_owned();
    let db_s = data.join("edp.sqlite").to_string_lossy().into_owned();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(dir_s.clone()),
        "EDP_DB_PATH" => Some(db_s.clone()),
        _ => std::env::var(k).ok(),
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let st = AppState::new(store, Arc::new(cfg), edp_api::system_clock());

    let img = load_f32(&cal, "nef");
    let ev = edp_analyze::analyze(&img, &edp_analyze::NormalizeParams::default()).unwrap().exposure_ev;

    let t1 = Instant::now();
    let first = vision::describe(&st, USER, IMAGE, &img, ev).await.unwrap().expect("mô hình thị giác đã cấu hình");
    let ms1 = t1.elapsed().as_millis();
    let t2 = Instant::now();
    let second = vision::describe(&st, USER, IMAGE, &img, ev).await.unwrap().expect("đã có đệm");
    let ms2 = t2.elapsed().as_millis();
    eprintln!("lần 1: {ms1} ms; lần 2 (đệm): {ms2} ms");
    // dừng llama-server trước khi kiểm: nếu không, runtime chờ tiến trình chạy sẵn và treo khi kết thúc test
    edp_api::llm::stop_resident(&st).await;

    assert_eq!(first, second, "lần 2 phải lấy đúng từ đệm");
    assert!(ms2 < 50, "lần 2 chậm {ms2} ms: không lấy từ đệm");
    assert_eq!(first.people, 2, "số người");
    assert_eq!(first.scene, "indoor", "trong nhà");
}
