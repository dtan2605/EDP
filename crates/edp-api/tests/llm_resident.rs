//! Test máy chủ mô hình chạy sẵn (GĐ1d10d, mục 2.1) với `fake_llama` (không cần GPU hay mô hình thật).
//! Chạy với `--test-threads=1`: test (e) đếm tiến trình `fake_llama.exe` trên toàn máy.
use edp_api::llm::{self, LlmState};
use edp_api::{ApiError, AppState, Config, Store};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{OnceCell, Semaphore};

const FAKE: &str = env!("CARGO_BIN_EXE_fake_llama");

struct Fixture {
    state: AppState,
    dir: PathBuf,
    model: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn fixture(idle_seconds: &str) -> Fixture {
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("edp-llm-resident-{nonce}"));
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("fake-model.gguf");
    std::fs::write(&model, b"fake").unwrap();
    let cfg = Config::from_lookup(|k| match k {
        "EDP_DATA_DIR" => Some(dir.to_string_lossy().into_owned()),
        "EDP_LLAMA_SERVER" => Some(FAKE.to_string()),
        "EDP_LLM_MODEL" => Some(model.to_string_lossy().into_owned()),
        "EDP_LLM_IDLE_SECONDS" => Some(idle_seconds.to_string()),
        _ => None,
    })
    .unwrap();
    let store = Store::open(&cfg.db_path).await.unwrap();
    let mut state = AppState::new(store, Arc::new(cfg), edp_api::system_clock());
    // tệp giả không có băm thật: coi như kiểm băm đã đạt (đường kiểm băm thật do test khác và `real` chạy)
    state.llm = Arc::new(LlmState {
        sem: Semaphore::new(1),
        cache: Default::default(),
        model_checked: OnceCell::new_with(Some(Ok(()))),
        vlm_checked: OnceCell::new(),
        resident: Default::default(),
    });
    Fixture { state, dir, model }
}

/// Tệp đếm do `fake_llama` ghi: mỗi lần khởi động một dòng.
fn starts(f: &Fixture) -> usize {
    std::fs::read_to_string(format!("{}.starts", f.model.display())).map(|s| s.lines().count()).unwrap_or(0)
}

async fn chat(st: &AppState, desc: &str) -> Result<String, ApiError> {
    llm::run_chat(st, llm::request_body(desc)).await
}

async fn resident_running(st: &AppState) -> bool {
    st.llm.resident.lock().await.is_some()
}

fn fake_process_count() -> usize {
    let name = Path::new(FAKE).file_name().unwrap().to_string_lossy().into_owned();
    let out = std::process::Command::new("tasklist").args(["/FI", &format!("IMAGENAME eq {name}"), "/NH"]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains(&name)).count()
}

/// (a) Hai yêu cầu liên tiếp dùng chung một tiến trình.
#[tokio::test(flavor = "multi_thread")]
async fn second_request_reuses_process() {
    let f = fixture("300").await;
    assert!(chat(&f.state, "warm sunlight").await.is_ok());
    assert!(chat(&f.state, "cooler shadows").await.is_ok());
    assert_eq!(starts(&f), 1, "yêu cầu thứ hai phải dùng lại tiến trình");
    llm::stop_resident(&f.state).await;
}

/// (b) Rỗi quá `EDP_LLM_IDLE_SECONDS` thì dừng; chưa rỗi thì không dừng.
#[tokio::test(flavor = "multi_thread")]
async fn idle_stop_after_threshold() {
    let f = fixture("1").await;
    assert!(chat(&f.state, "warm sunlight").await.is_ok());
    llm::stop_if_idle(&f.state).await;
    assert!(resident_running(&f.state).await, "vừa dùng xong thì chưa được dừng");
    tokio::time::sleep(Duration::from_secs(2)).await;
    llm::stop_if_idle(&f.state).await;
    assert!(!resident_running(&f.state).await, "rỗi quá ngưỡng phải dừng");
    assert!(chat(&f.state, "cooler shadows").await.is_ok());
    assert_eq!(starts(&f), 2, "sau khi dừng thì yêu cầu kế tiếp khởi động lại");
    llm::stop_resident(&f.state).await;
}

/// (c) `stop_resident` (như khi job export bắt đầu) rồi yêu cầu mới thì khởi động lại.
#[tokio::test(flavor = "multi_thread")]
async fn stop_then_restart() {
    let f = fixture("300").await;
    assert!(chat(&f.state, "warm sunlight").await.is_ok());
    llm::stop_resident(&f.state).await;
    assert!(!resident_running(&f.state).await);
    assert!(chat(&f.state, "cooler shadows").await.is_ok());
    assert_eq!(starts(&f), 2);
    llm::stop_resident(&f.state).await;
}

/// (d) Lỗi chat (máy chủ giả trả 500) thì dừng tiến trình; yêu cầu sau khởi động lại.
#[tokio::test(flavor = "multi_thread")]
async fn chat_error_stops_process() {
    let f = fixture("300").await;
    let bad = chat(&f.state, "FAKE_500").await;
    assert!(bad.is_err(), "máy chủ trả 500 phải thành lỗi");
    assert!(!resident_running(&f.state).await, "lỗi chat phải dừng tiến trình chạy sẵn");
    assert!(chat(&f.state, "warm sunlight").await.is_ok());
    assert_eq!(starts(&f), 2);
    llm::stop_resident(&f.state).await;
}

/// (e) Sau khi dừng không còn tiến trình `fake_llama` nào.
#[tokio::test(flavor = "multi_thread")]
async fn stop_leaves_no_process() {
    let f = fixture("300").await;
    assert!(chat(&f.state, "warm sunlight").await.is_ok());
    assert!(fake_process_count() >= 1, "phải thấy tiến trình đang chạy trước khi dừng");
    llm::stop_resident(&f.state).await;
    assert_eq!(fake_process_count(), 0, "sau khi dừng không được còn tiến trình");
}
