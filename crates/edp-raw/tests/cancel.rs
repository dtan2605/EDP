//! GĐ1d5b: `decode_isolated_cancellable`: đặt cờ hủy giữa chừng thì tiến trình con bị kill và trả `RawError::Cancelled` (mã `RAW_CANCELLED`);
//! không đặt cờ thì giống `decode_isolated`.
mod common;
use common::*;
use edp_raw::{decode_isolated, decode_isolated_cancellable, DecodeOptions, HighlightMode, Limits, RawError};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn cli() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_edp-raw-cli"))
}

fn generous() -> Limits {
    Limits { timeout: Duration::from_secs(120), max_memory: None }
}

#[test]
fn cancel_flag_kills_the_child_and_returns_cancelled() {
    let path = sample("nef");
    let out = scratch("cancel_mid");
    let cancel = Arc::new(AtomicBool::new(false));
    let c2 = cancel.clone();
    let setter = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        c2.store(true, Ordering::Relaxed);
    });
    let start = Instant::now();
    // mặc định Rebuild(7): giải mã mất vài giây, nên 300 ms là giữa chừng
    let r = decode_isolated_cancellable(&cli(), &path, &out, &DecodeOptions::default(), &generous(), &cancel);
    setter.join().unwrap();
    let e = r.expect_err("phải bị hủy");
    assert!(matches!(e, RawError::Cancelled), "{e}");
    assert_eq!(e.code(), Some("RAW_CANCELLED"));
    assert!(start.elapsed() < Duration::from_secs(3), "hủy phải nhanh, mất {:?}", start.elapsed());
}

#[test]
fn unset_flag_behaves_like_decode_isolated() {
    let path = sample("nef");
    let opts = DecodeOptions::default().with_highlight(HighlightMode::Clip);
    let a = decode_isolated(&cli(), &path, &scratch("cancel_plain_a"), &opts, &generous()).unwrap();
    let b = decode_isolated_cancellable(&cli(), &path, &scratch("cancel_plain_b"), &opts, &generous(), &AtomicBool::new(false)).unwrap();
    assert!(std::fs::read(&a.f32_path).unwrap() == std::fs::read(&b.f32_path).unwrap());
    assert_eq!(a.info.width, b.info.width);
}

#[test]
fn cancelled_error_round_trips_through_the_report() {
    let r = RawError::Cancelled.to_report();
    assert_eq!(r.code, "RAW_CANCELLED");
    assert!(matches!(RawError::from_report(r), RawError::Cancelled));
}
