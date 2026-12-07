//! Chương trình `edp-auto` (spec GĐ2e mục 3.4, 3.5). Mã thoát: 0 đạt, 1 có ảnh lỗi, 2 lỗi môi trường, 64 sai tham số.
use edp_auto::*;
use edp_raw::Limits;
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // GĐ1d5d: lệnh con `probe` và `render` (đường theo chủ đề bên dưới giữ nguyên)
    match args.first().map(String::as_str) {
        Some("probe") => return ExitCode::from(run_probe() as u8),
        Some("render") => {
            return match parse_render_args(&args[1..]) {
                Ok(cli) => ExitCode::from(run_render(&cli) as u8),
                Err(m) => {
                    eprintln!("lỗi tham số: {m}\n{RENDER_USAGE}");
                    ExitCode::from(64)
                }
            };
        }
        _ => {}
    }
    let cli = match parse_args(&args) {
        Ok(c) => c,
        Err(m) => {
            eprintln!("lỗi tham số: {m}\n{USAGE}");
            return ExitCode::from(64);
        }
    };
    if cli.list_themes {
        match edp_theme::builtin_themes() {
            Ok(ts) => ts.iter().for_each(|t| println!("{}", t.id)),
            Err(e) => {
                eprintln!("không đọc được chủ đề: {e}");
                return ExitCode::from(2);
            }
        }
        return ExitCode::SUCCESS;
    }
    let theme = match validate_theme(&cli.theme) {
        Ok(t) => t,
        Err(m) => {
            eprintln!("lỗi tham số: {m}");
            return ExitCode::from(64);
        }
    };
    let inputs = match discover_inputs(&cli.inputs) {
        Ok(v) => v,
        Err(m) => {
            eprintln!("lỗi đầu vào: {m}");
            return ExitCode::from(64);
        }
    };
    if let Err(e) = std::fs::create_dir_all(&cli.out) {
        eprintln!("lỗi tham số: không tạo được thư mục ra {}: {e}", cli.out.display());
        return ExitCode::from(64);
    }
    let raw_cli = match resolve_raw_cli(&cli.raw_cli) {
        Ok(p) => p,
        Err(m) => {
            eprintln!("lỗi môi trường: {m}");
            return ExitCode::from(2);
        }
    };
    let tmp_dir = cli.tmp.clone().unwrap_or_else(|| cli.out.join(".edp-tmp"));
    let mut session = match Session::new(&SessionOptions { raw_cli, models_dir: cli.models_dir.clone(), models_required: cli.models_required, tmp_dir: tmp_dir.clone() }) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("lỗi môi trường: {e}");
            return ExitCode::from(2);
        }
    };
    if cli.use_skin && !session.has_skin_model() {
        eprintln!("cảnh báo: không có model tỷ lệ da, luật protect-skin bị bỏ qua (xem ghi chú trong báo cáo)");
    }
    let job = Job {
        theme,
        out_dir: cli.out.clone(),
        formats: cli.formats.clone(),
        space: cli.space,
        preview_long_edge: cli.preview_long_edge,
        with_baseline: cli.with_baseline,
        overwrite: cli.overwrite,
        use_skin: cli.use_skin,
        use_layers: cli.use_layers,
        use_adapt: cli.use_adapt,
        cube: cli.cube,
        highlight: cli.highlight,
        tile: cli.tile,
        limits: Limits { timeout: Duration::from_secs(cli.timeout_s), max_memory: Some(cli.max_memory_gb * 1024 * 1024 * 1024) },
    };
    let collisions = stem_collisions(&inputs);
    let mut rows = Vec::new();
    let mut failed = 0usize;
    let n = inputs.len();
    for (i, input) in inputs.iter().enumerate() {
        let out = if collisions.contains(&i) {
            let stem = stem_of(input);
            let report = serde_json::json!({"status": "failed", "error": {"code": "AUTO_OUTPUT_COLLISION", "detail": "tên tệp trùng với một ảnh đứng trước trong lô"}});
            let summary = SummaryRow {
                stem: stem.clone(),
                status: Status::Failed,
                error_code: "AUTO_OUTPUT_COLLISION".to_string(),
                formats: job.formats.iter().map(format_name).collect::<Vec<_>>().join(";"),
                width: 0,
                height: 0,
                skin_fraction: None,
                exposure_ev: None,
                wb_applied: None,
                total_seconds: 0.0,
                layers: String::new(),
                cube: String::new(),
            };
            Outcome { status: Status::Failed, stem, report, files: Vec::new(), summary }
        } else {
            session.process(input, &job)
        };
        let detail = match out.status {
            Status::Ok => format!("{:.1} s", out.summary.total_seconds),
            Status::SkippedExists => "đã có đầu ra, bỏ qua".to_string(),
            Status::Failed => format!("LỖI {}", out.summary.error_code),
        };
        println!("[{}/{}] {}: {} ({})", i + 1, n, out.stem, out.status.as_str(), detail);
        if out.status == Status::Failed {
            failed += 1;
        }
        rows.push(out.summary);
    }
    let csv_path = cli.out.join("summary.csv");
    if let Err(e) = std::fs::write(&csv_path, summary_csv(&rows)) {
        eprintln!("không ghi được {}: {e}", csv_path.display());
        return ExitCode::from(2);
    }
    println!("xong: {} ảnh, {} lỗi; {}", n, failed, csv_path.display());
    if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
