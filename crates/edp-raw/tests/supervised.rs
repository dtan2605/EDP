//! `run_supervised` (spec GĐ1d5d mục 4.2): chạy lệnh bất kỳ trong Job Object, đọc đầu ra, hết giờ và hủy. Không cần RAW hay biến môi trường.
use edp_raw::{run_supervised, Limits, SupervisedError};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn limits(ms: u64) -> Limits {
    Limits { timeout: Duration::from_millis(ms), max_memory: Some(1 << 30) }
}

fn cmd(args: &[&str]) -> Command {
    let mut c = Command::new("cmd");
    c.arg("/C").args(args);
    c
}

#[test]
fn captures_stdout_stderr_and_exit_status() {
    let r = run_supervised(cmd(&["echo hello& echo oops 1>&2& exit 3"]), &limits(20_000), &AtomicBool::new(false)).expect("tự kết thúc");
    assert_eq!(r.status.code(), Some(3));
    assert!(r.stdout.contains("hello"), "{:?}", r.stdout);
    assert!(r.stderr.contains("oops"), "{:?}", r.stderr);
    assert!(r.peak_memory_bytes > 0);
}

#[test]
fn success_has_zero_status() {
    let r = run_supervised(cmd(&["echo ok"]), &limits(20_000), &AtomicBool::new(false)).expect("tự kết thúc");
    assert!(r.status.success());
}

#[test]
fn timeout_kills_the_child() {
    let t = Instant::now();
    let r = run_supervised(cmd(&["ping -n 30 127.0.0.1 >nul"]), &limits(300), &AtomicBool::new(false));
    assert!(matches!(r, Err(SupervisedError::Timeout)), "{r:?}");
    assert!(t.elapsed() < Duration::from_secs(10), "{:?}", t.elapsed());
}

#[test]
fn cancel_flag_kills_the_child() {
    let flag = Arc::new(AtomicBool::new(false));
    let f2 = flag.clone();
    let h = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        f2.store(true, Ordering::Relaxed);
    });
    let t = Instant::now();
    let r = run_supervised(cmd(&["ping -n 30 127.0.0.1 >nul"]), &limits(60_000), &flag);
    h.join().unwrap();
    assert!(matches!(r, Err(SupervisedError::Cancelled)), "{r:?}");
    assert!(t.elapsed() < Duration::from_secs(10), "{:?}", t.elapsed());
}

#[test]
fn missing_program_is_an_io_error() {
    let r = run_supervised(Command::new("khong-co-chuong-trinh-nay.exe"), &limits(5_000), &AtomicBool::new(false));
    assert!(matches!(r, Err(SupervisedError::Io(_))), "{r:?}");
}
