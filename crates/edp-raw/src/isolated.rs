//! Giải mã trong tiến trình con có giới hạn thời gian và bộ nhớ (ADR-004, NFR-010). Giới hạn bộ nhớ dùng Windows Job Object.
use crate::{DecodeOptions, ErrorReport, RawError, RawInfo};
use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
};

/// Giới hạn cho tiến trình con. Giá trị mặc định chưa đặt ở (c) (spec mục 3.5, NFR-010): nơi gọi tự chọn.
#[derive(Debug, Clone)]
pub struct Limits {
    pub timeout: Duration,
    /// byte bộ nhớ cam kết tối đa của tiến trình con; `None` = không giới hạn (vẫn đo bộ nhớ đỉnh)
    pub max_memory: Option<u64>,
}

#[derive(Debug)]
pub struct Isolated {
    pub info: RawInfo,
    pub f32_path: PathBuf,
    pub json_path: PathBuf,
    pub elapsed: Duration,
    /// bộ nhớ cam kết đỉnh của tiến trình con (byte), theo Job Object
    pub peak_memory_bytes: u64,
}

struct Job(windows_sys::Win32::Foundation::HANDLE);

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

fn make_job(max_memory: Option<u64>) -> std::io::Result<Job> {
    unsafe {
        let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if h.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        let job = Job(h);
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if let Some(m) = max_memory {
            info.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
            info.ProcessMemoryLimit = m as usize;
        }
        let ok = SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(job)
    }
}

fn peak_memory(job: &Job) -> u64 {
    unsafe {
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        let ok = QueryInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            &mut info as *mut _ as *mut _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            std::ptr::null_mut(),
        );
        if ok == 0 {
            0
        } else {
            info.PeakProcessMemoryUsed as u64
        }
    }
}

/// Chạy `cli decode <raw> --out <out_dir> --highlight <chế độ>` như tiến trình con và đọc kết quả. `cli` là đường dẫn `edp-raw-cli.exe`.
/// Vượt `limits.timeout` thì kill và trả `RAW_DECODE_LIMIT`; vượt bộ nhớ thì tiến trình con thất bại, cũng trả `RAW_DECODE_LIMIT`.
/// Lưu ý: tiến trình con được gán vào Job Object ngay sau khi tạo, nên giới hạn áp cho phần cấp phát sau đó.
pub fn decode_isolated(cli: &Path, raw: &Path, out_dir: &Path, options: &DecodeOptions, limits: &Limits) -> Result<Isolated, RawError> {
    decode_isolated_cancellable(cli, raw, out_dir, options, limits, &AtomicBool::new(false))
}

/// Như `decode_isolated`, nhưng ở mỗi vòng thăm dò (10 ms) nếu `cancel` đã đặt thì kill tiến trình con và trả `RawError::Cancelled` (GĐ1d5b).
pub fn decode_isolated_cancellable(cli: &Path, raw: &Path, out_dir: &Path, options: &DecodeOptions, limits: &Limits, cancel: &AtomicBool) -> Result<Isolated, RawError> {
    std::fs::metadata(raw).map_err(RawError::Io)?;
    let stem = raw.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "image".into());
    let job = make_job(limits.max_memory).map_err(RawError::Io)?;
    let start = Instant::now();
    let mut child = Command::new(cli)
        .arg("decode")
        .arg(raw)
        .arg("--out")
        .arg(out_dir)
        .arg("--highlight")
        .arg(options.highlight.name())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(RawError::Io)?;
    let assigned = unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle() as _) };
    if assigned == 0 {
        let e = std::io::Error::last_os_error();
        let _ = child.kill();
        let _ = child.wait();
        return Err(RawError::Io(e));
    }
    let mut stderr = child.stderr.take().expect("stderr đã nối ống");
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    let status = loop {
        match child.try_wait().map_err(RawError::Io)? {
            Some(st) => break st,
            None => {
                if cancel.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return Err(RawError::Cancelled);
                }
                if start.elapsed() >= limits.timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return Err(RawError::Limit { detail: format!("quá thời gian {} ms", limits.timeout.as_millis()) });
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    };
    let elapsed = start.elapsed();
    let err_text = reader.join().unwrap_or_default();
    let peak = peak_memory(&job);
    if status.success() {
        let f32_path = out_dir.join(format!("{stem}.f32"));
        let json_path = out_dir.join(format!("{stem}.json"));
        let info: RawInfo = serde_json::from_slice(&std::fs::read(&json_path).map_err(RawError::Io)?)
            .map_err(|e| RawError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?;
        return Ok(Isolated { info, f32_path, json_path, elapsed, peak_memory_bytes: peak });
    }
    // CLI thất bại có cấu trúc: dòng JSON cuối ở stderr
    if let Some(r) = err_text.lines().rev().find_map(|l| serde_json::from_str::<ErrorReport>(l.trim()).ok()) {
        return Err(RawError::from_report(r));
    }
    let code = status.code().map(|c| format!("{c:#x}")).unwrap_or_else(|| "?".into());
    if limits.max_memory.is_some() {
        Err(RawError::Limit { detail: format!("tiến trình giải mã thoát bất thường (mã {code}) khi có giới hạn bộ nhớ") })
    } else {
        Err(RawError::Unsupported { make: None, model: None, detail: format!("tiến trình giải mã thoát bất thường (mã {code})") })
    }
}

/// Kết quả của `run_supervised` khi tiến trình con tự kết thúc (kể cả mã thoát khác 0).
#[derive(Debug)]
pub struct Supervised {
    pub status: std::process::ExitStatus,
    pub stdout: String,
    pub stderr: String,
    pub elapsed: Duration,
    /// bộ nhớ cam kết đỉnh của tiến trình con (byte), theo Job Object
    pub peak_memory_bytes: u64,
}

#[derive(Debug)]
pub enum SupervisedError {
    Cancelled,
    Timeout,
    Io(std::io::Error),
}

/// Chạy một lệnh bất kỳ như tiến trình con trong Job Object (GĐ1d5d): kill khi vượt `limits.timeout` (`Timeout`) hoặc khi `cancel` được đặt (`Cancelled`,
/// kiểm mỗi 10 ms); `limits.max_memory` giới hạn bộ nhớ cam kết (vượt thì tiến trình con tự thất bại, nơi gọi thấy mã thoát khác 0). Đọc stdout và stderr đầy đủ.
/// Tiến trình con được gán vào Job Object ngay sau khi tạo (giống `decode_isolated`).
pub fn run_supervised(mut cmd: Command, limits: &Limits, cancel: &AtomicBool) -> Result<Supervised, SupervisedError> {
    let job = make_job(limits.max_memory).map_err(SupervisedError::Io)?;
    let start = Instant::now();
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(SupervisedError::Io)?;
    if unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle() as _) } == 0 {
        let e = std::io::Error::last_os_error();
        let _ = child.kill();
        let _ = child.wait();
        return Err(SupervisedError::Io(e));
    }
    let mut out = child.stdout.take().expect("stdout đã nối ống");
    let mut err = child.stderr.take().expect("stderr đã nối ống");
    let out_reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        s
    });
    let err_reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });
    let status = loop {
        match child.try_wait().map_err(SupervisedError::Io)? {
            Some(st) => break st,
            None => {
                let stop = if cancel.load(Ordering::Relaxed) {
                    Some(SupervisedError::Cancelled)
                } else if start.elapsed() >= limits.timeout {
                    Some(SupervisedError::Timeout)
                } else {
                    None
                };
                if let Some(e) = stop {
                    // giết cả cây tiến trình (ví dụ `edp-auto render` đã sinh `edp-raw-cli`): Job Object chứa cả tiến trình cháu
                    unsafe { TerminateJobObject(job.0, 1) };
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = out_reader.join();
                    let _ = err_reader.join();
                    return Err(e);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    };
    Ok(Supervised { status, stdout: out_reader.join().unwrap_or_default(), stderr: err_reader.join().unwrap_or_default(), elapsed: start.elapsed(), peak_memory_bytes: peak_memory(&job) })
}
