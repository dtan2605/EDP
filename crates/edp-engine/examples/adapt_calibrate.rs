//! Công cụ hiệu chuẩn chủ đề thích ứng (GĐ1d17, Task 3; spec mục 3.3 và 3.5).
//! Đầu vào: `<tên>.f32` + `<tên>.json` (ảnh tuyến tính Rec.2020, cạnh dài ≤ 1024) và `<tên>.stride.f32` + `.json` (bản lấy mẫu cách điểm của ảnh đầy đủ).
//! Với mỗi ảnh và mỗi chủ đề: `before` = `auto_edit_with_subject`; `after` = `auto_edit_adaptive` (chỉ khi chủ đề có `target`).
//! Đo ảnh kết quả bằng `render_for_measure` ở 512 px. Ghi `metrics.csv`; với `--gains` ghi `gains.csv` (độ dốc theo tham số, dùng để đặt GAIN_*);
//! với `--png` ghi `<tên>.<chủ đề>.before.png` và `.after.png` (render đầy đủ Recipe, 8-bit sRGB) để xem bằng mắt.
//! Dùng: cargo run --release -p edp-engine --example adapt_calibrate -- <thư mục cal> <model .onnx> <thư mục ra> [--themes <thư mục>] [--codes nef,arw,...] [--only id1,id2] [--gains] [--png]
//! `--themes` đọc `<thư mục>/<id>/theme.json`; thiếu thì dùng chủ đề có sẵn trong bản dựng (`builtin_themes`).
use edp_analyze::{noise_sigma, output_metrics, OutputMetrics};
use edp_core::recipe::{Wb, WbMode};
use edp_core::{ImageBuf, LayerMasks, Recipe, SubjectMasks};
use edp_engine::reference::{render_for_measure, render_with_masks, shrink_for_measure, RenderOpts, MEASURE_LONG_EDGE};
use edp_export::*;
use edp_mask::SkinModel;
use edp_theme::{auto_edit_adaptive, auto_edit_with_subject, builtin_themes, Theme, ThemeResult};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

const HEADER: &str = "code,theme,variant,l_median,l_spread,chroma_mean,warmth,clip_hi,clip_lo,noise_sigma,noise_sigma_full,exposure,contrast,vibrance,kelvin,denoise_luma,sharpen,rounds,out_of_range";
/// Bước dịch mired dùng khi đo độ dốc cân bằng trắng.
const WB_PROBE_MIRED: f64 = -10.0;

struct Args {
    cal: PathBuf,
    model: PathBuf,
    out: PathBuf,
    themes: Option<PathBuf>,
    codes: Option<Vec<String>>,
    gains: bool,
    png: bool,
    only: Option<Vec<String>>,
}

fn usage() -> ! {
    eprintln!("dùng: adapt_calibrate <thư mục cal> <model .onnx> <thư mục ra> [--themes <thư mục>] [--codes a,b,...] [--only id1,id2] [--gains] [--png]");
    std::process::exit(64);
}

fn parse_args() -> Args {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.len() < 3 {
        usage();
    }
    let mut a = Args {
        cal: PathBuf::from(&argv[0]),
        model: PathBuf::from(&argv[1]),
        out: PathBuf::from(&argv[2]),
        themes: None,
        codes: None,
        gains: false,
        png: false,
        only: None,
    };
    let mut i = 3;
    while i < argv.len() {
        match argv[i].as_str() {
            "--themes" => {
                i += 1;
                a.themes = Some(PathBuf::from(argv.get(i).unwrap_or_else(|| usage())));
            }
            "--codes" => {
                i += 1;
                let v = argv.get(i).unwrap_or_else(|| usage());
                a.codes = Some(v.split(',').map(|s| s.trim().to_string()).collect());
            }
            "--only" => {
                i += 1;
                let v = argv.get(i).unwrap_or_else(|| usage());
                a.only = Some(v.split(',').map(|s| s.trim().to_string()).collect());
            }
            "--gains" => a.gains = true,
            "--png" => a.png = true,
            _ => usage(),
        }
        i += 1;
    }
    a
}

fn read_f32(data_path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data_path.with_extension("json")).expect("thiếu .json cùng tên")).expect("json hỏng");
    let (w, h) = (meta["width"].as_u64().expect("width") as u32, meta["height"].as_u64().expect("height") as u32);
    let data: Vec<f32> = std::fs::read(data_path)
        .expect("không đọc được .f32")
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    ImageBuf::new(w, h, data).expect("kích thước .f32 không khớp")
}

fn load_themes(dir: Option<&Path>) -> Vec<Theme> {
    let builtin = builtin_themes().expect("đọc 5 chủ đề có sẵn");
    let Some(dir) = dir else {
        return builtin;
    };
    builtin
        .iter()
        .map(|t| {
            let p = dir.join(&t.id).join("theme.json");
            let json = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("không đọc {}: {e}", p.display()));
            Theme::from_json(&json).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        })
        .collect()
}

/// Mã của mọi ảnh có cả `.f32` và `.json` (không tính `.stride`), sắp theo tên.
fn list_codes(dir: &Path) -> Vec<String> {
    let mut codes: Vec<String> = std::fs::read_dir(dir)
        .expect("không mở được thư mục cal")
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".json") && !n.contains(".stride"))
        .map(|n| n.trim_end_matches(".json").to_string())
        .filter(|c| dir.join(format!("{c}.f32")).exists())
        .collect();
    codes.sort();
    codes
}

/// Dịch cân bằng trắng `dm` mired, cùng công thức với `edp_theme::adapt` (không công khai nên sao lại ở đây).
fn shift_wb(wb: &Wb, dm: f64) -> Wb {
    let (k0, tint, mode) = if wb.mode == WbMode::AsShot { (6500.0, 0.0, WbMode::Manual) } else { (wb.kelvin, wb.tint, wb.mode.clone()) };
    let kelvin = (1e6 / (1e6 / k0 + dm)).clamp(2000.0, 50000.0);
    Wb { mode, kelvin, tint }
}

fn opt(v: Option<f64>) -> String {
    v.map_or(String::new(), |x| format!("{x:.6}"))
}

fn main() {
    let args = parse_args();
    std::fs::create_dir_all(&args.out).expect("không tạo được thư mục ra");
    let model = SkinModel::load(&args.model).expect("nạp model da");
    let mut themes = load_themes(args.themes.as_deref());
    if let Some(only) = &args.only {
        themes.retain(|t| only.contains(&t.id));
    }
    let codes = match &args.codes {
        Some(f) => f.clone(),
        None => list_codes(&args.cal),
    };
    let mut csv = String::from(HEADER);
    csv.push('\n');
    let mut gains_csv = String::from("code,theme,d_spread_per_contrast,d_chroma_per_vibrance,d_warmth_per_mired\n");

    for code in &codes {
        let t0 = Instant::now();
        let img = read_f32(&args.cal.join(format!("{code}.f32")));
        let stride = read_f32(&args.cal.join(format!("{code}.stride.f32")));
        let long = img.width.max(img.height);
        let small = shrink_for_measure(&img, MEASURE_LONG_EDGE);
        // Mặt nạ theo EV, dùng chung cho mọi chủ đề của ảnh này (cùng EV chuẩn hóa thì không chạy model lại).
        let mut cache: Option<(f64, f64, SubjectMasks)> = None;
        let mut est = |i: &ImageBuf, ev: f64| -> Result<(f64, SubjectMasks), String> {
            if cache.as_ref().is_none_or(|c| c.0 != ev) {
                let (e, m) = model.estimate_masks(i, ev).map_err(|e| e.to_string())?;
                cache = Some((ev, e.skin_fraction, m));
            }
            let c = cache.as_ref().expect("đã có cache");
            Ok((c.1, c.2.clone()))
        };
        let meas = |r: &Recipe, m: &LayerMasks| -> OutputMetrics {
            let out = render_for_measure(r, &small, long, m).expect("render đo");
            output_metrics(&out).expect("đo ảnh ra")
        };

        for t in &themes {
            let before = auto_edit_with_subject(&img, t, &mut est).expect("auto_edit_with_subject");
            let before_m = meas(&before.recipe, &before.masks);
            let sigma = noise_sigma(&img, before.recipe.base.exposure).expect("noise_sigma");
            let sigma_full = noise_sigma(&stride, before.recipe.base.exposure).expect("noise_sigma (stride)");

            // `after`: chỉ chạy thích ứng khi có target; không có thì ghi lại chính `before` (rounds 0).
            let (after_owned, after_m, rounds, oor): (Option<ThemeResult>, OutputMetrics, usize, String) = if t.target.is_some() {
                let (res, rep) = auto_edit_adaptive(&img, t, &mut est, |r, m| render_for_measure(r, &small, long, m)).expect("auto_edit_adaptive");
                let m = meas(&res.recipe, &res.masks);
                let oor = rep.out_of_range.join(";").replace('"', "'");
                (Some(res), m, rep.rounds.len(), oor)
            } else {
                (None, before_m, 0, String::new())
            };
            let after: &ThemeResult = after_owned.as_ref().unwrap_or(&before);

            for (variant, res, m, rounds_v, oor_v) in [("before", &before, before_m, 0usize, String::new()), ("after", after, after_m, rounds, oor)] {
                let r = &res.recipe;
                let _ = writeln!(
                    csv,
                    "{code},{tid},{variant},{l:.6},{ls:.6},{cm:.6},{w},{ch:.6},{cl:.6},{sg:.6},{sf:.6},{ex:.6},{co:.6},{vi:.6},{kel:.1},{dl:.6},{sh:.6},{rounds_v},\"{oor_v}\"",
                    tid = t.id,
                    l = m.l_median,
                    ls = m.l_spread,
                    cm = m.chroma_mean,
                    w = opt(m.warmth),
                    ch = m.clip_hi,
                    cl = m.clip_lo,
                    sg = sigma,
                    sf = sigma_full,
                    ex = r.base.exposure,
                    co = r.tone.contrast,
                    vi = r.color.vibrance,
                    kel = r.base.wb.kelvin,
                    dl = r.detail.denoise.luma,
                    sh = r.detail.sharpen.amount,
                );
            }

            if args.gains {
                let c1 = {
                    let mut r = before.recipe.clone();
                    r.tone.contrast += 10.0;
                    meas(&r, &before.masks)
                };
                let c2 = {
                    let mut r = before.recipe.clone();
                    r.color.vibrance += 10.0;
                    meas(&r, &before.masks)
                };
                let c3 = {
                    let mut r = before.recipe.clone();
                    r.base.wb = shift_wb(&before.recipe.base.wb, WB_PROBE_MIRED);
                    meas(&r, &before.masks)
                };
                let d_spread = (c1.l_spread - before_m.l_spread) / 10.0;
                let d_chroma = (c2.chroma_mean - before_m.chroma_mean) / 10.0;
                let d_warm = match (c3.warmth, before_m.warmth) {
                    (Some(a), Some(b)) => Some((a - b) / WB_PROBE_MIRED),
                    _ => None,
                };
                let _ = writeln!(gains_csv, "{code},{},{d_spread:.8},{d_chroma:.8},{}", t.id, opt(d_warm));
            }

            if args.png {
                let full = |r: &Recipe, m: &LayerMasks| -> Vec<u8> {
                    let out = render_with_masks(r, None, &img, RenderOpts::default(), m).expect("render đầy đủ");
                    export(&out, &ExportMeta::default(), &ExportOptions { format: Format::png(PngDepth::Eight), color_space: ColorSpace::Srgb }).expect("xuất PNG")
                };
                std::fs::write(args.out.join(format!("{code}.{}.before.png", t.id)), full(&before.recipe, &before.masks)).expect("ghi PNG before");
                std::fs::write(args.out.join(format!("{code}.{}.after.png", t.id)), full(&after.recipe, &after.masks)).expect("ghi PNG after");
            }
        }
        println!("{code}: {}x{} xong {:.1} s", img.width, img.height, t0.elapsed().as_secs_f64());
    }

    std::fs::write(args.out.join("metrics.csv"), csv).expect("ghi metrics.csv");
    if args.gains {
        std::fs::write(args.out.join("gains.csv"), gains_csv).expect("ghi gains.csv");
    }
    println!("ghi {}", args.out.join("metrics.csv").display());
}
