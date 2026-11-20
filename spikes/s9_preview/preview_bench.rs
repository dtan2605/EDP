//! Đo spike GĐ1d6b (spec mục 7, tiêu chí 3 và 4): thời gian và độ lệch của xem trước phía máy chủ trên ảnh thật. Mã thăm dò, không phải mã sản phẩm.
//! Dùng: preview_bench <tệp danh sách RAW UTF-8> <model.onnx> <csv ra> [số ảnh tối đa]; cần EDP_RAW_CLI. Không in tên hay đường dẫn tệp RAW (chỉ chỉ số ảnh).
use edp_api::preview::{jpeg, render, theme_result};
use edp_api::proxy;
use edp_core::ImageBuf;
use edp_export::resize_linear;
use edp_mask::SkinModel;
use edp_raw::{decode_isolated, DecodeOptions, Limits};
use edp_theme::builtin_themes;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn read_f32(path: &Path, w: u32, h: u32) -> ImageBuf {
    let bytes = std::fs::read(path).unwrap();
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// Độ lệch 8-bit giữa hai ảnh sRGB mã hóa cùng kích thước: (trung bình, p95, lớn nhất).
fn diff8(a: &ImageBuf, b: &ImageBuf) -> (f64, f64, f64) {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let mut d: Vec<f32> = a.data.iter().zip(&b.data).map(|(x, y)| ((x.clamp(0.0, 1.0) - y.clamp(0.0, 1.0)) * 255.0).abs()).collect();
    let mean = d.iter().map(|v| *v as f64).sum::<f64>() / d.len() as f64;
    let max = d.iter().cloned().fold(0.0f32, f32::max) as f64;
    let k = (((d.len() as f64) * 0.95) as usize).min(d.len() - 1);
    d.select_nth_unstable_by(k, |x, y| x.partial_cmp(y).unwrap());
    (mean, d[k] as f64, max)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let files: Vec<PathBuf> = std::fs::read_to_string(&a[1]).unwrap().lines().filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect();
    let skin = SkinModel::load(Path::new(&a[2])).expect("model");
    let cli = PathBuf::from(std::env::var("EDP_RAW_CLI").expect("EDP_RAW_CLI"));
    let take: usize = a.get(4).and_then(|s| s.parse().ok()).unwrap_or(files.len());
    let themes = builtin_themes().expect("themes");
    let tmp = std::env::temp_dir().join("edp-preview-bench");
    std::fs::create_dir_all(&tmp).unwrap();
    let limits = Limits { timeout: Duration::from_secs(600), max_memory: Some(12 * 1024 * 1024 * 1024) };
    let mut csv = String::from("image,theme,full_w,full_h,decode_ms,proxy_load_ms,theme_proxy_ms,theme_full_ms,render640_ms,jpeg640_ms,render1280_ms,jpeg1280_ms,jpeg640_bytes,jpeg1280_bytes,ev_proxy,ev_full,skin_proxy,skin_full,layers_proxy,layers_full,diff640_mean,diff640_p95,diff640_max\n");
    for (i, raw) in files.iter().take(take).enumerate() {
        let name = format!("i{:02}", i + 1);
        let t = Instant::now();
        let iso = decode_isolated(&cli, raw, &tmp, &DecodeOptions::default(), &limits).expect("decode");
        let decode_ms = ms(t);
        let full = read_f32(&iso.f32_path, iso.info.width, iso.info.height);
        let _ = std::fs::remove_file(&iso.f32_path);
        let _ = std::fs::remove_file(&iso.json_path);
        let full_long = full.width.max(full.height);
        // proxy như ingest: thu nhỏ 1800, ghi f16 rồi đọc lại (làm tròn f16 giống máy chủ)
        let p0 = resize_linear(&full, 1800).expect("resize");
        let bytes = proxy::encode(&p0);
        let t = Instant::now();
        let (h, px) = proxy::decode_pixels(&bytes).expect("proxy");
        let proxy_img = ImageBuf::new(h.width, h.height, px).unwrap();
        let proxy_load_ms = ms(t);
        for th in &themes {
            let t = Instant::now();
            let tp = theme_result(&proxy_img, th, &skin).expect("theme proxy");
            let theme_proxy_ms = ms(t);
            let t = Instant::now();
            let r640 = render(&tp.recipe, &tp.masks, &proxy_img, full_long, 640).expect("render640");
            let render640_ms = ms(t);
            let t = Instant::now();
            let j640 = jpeg(&r640).expect("jpeg640");
            let jpeg640_ms = ms(t);
            let t = Instant::now();
            let r1280 = render(&tp.recipe, &tp.masks, &proxy_img, full_long, 1280).expect("render1280");
            let render1280_ms = ms(t);
            let t = Instant::now();
            let j1280 = jpeg(&r1280).expect("jpeg1280");
            let jpeg1280_ms = ms(t);
            // auto-edit thật (phân tích trên ảnh đầy đủ), render trên cùng nguồn 640 từ proxy để chỉ đo ảnh hưởng của phân tích
            let t = Instant::now();
            let tf = theme_result(&full, th, &skin).expect("theme full");
            let theme_full_ms = ms(t);
            let rf640 = render(&tf.recipe, &tf.masks, &proxy_img, full_long, 640).expect("render640 full recipe");
            let (dm, dp, dx) = diff8(&r640, &rf640);
            csv.push_str(&format!(
                "{name},{},{},{},{decode_ms:.0},{proxy_load_ms:.1},{theme_proxy_ms:.0},{theme_full_ms:.0},{render640_ms:.0},{jpeg640_ms:.0},{render1280_ms:.0},{jpeg1280_ms:.0},{},{},{:.4},{:.4},{:.4},{:.4},{},{},{dm:.3},{dp:.2},{dx:.1}\n",
                th.id,
                full.width,
                full.height,
                j640.len(),
                j1280.len(),
                tp.analysis.exposure_ev,
                tf.analysis.exposure_ev,
                tp.analysis.skin_fraction.unwrap_or(-1.0),
                tf.analysis.skin_fraction.unwrap_or(-1.0),
                tp.recipe.layers.len(),
                tf.recipe.layers.len(),
            ));
            eprintln!("{name} {} proxy={theme_proxy_ms:.0}ms r640={render640_ms:.0}ms r1280={render1280_ms:.0}ms diff640 mean={dm:.2}", th.id);
        }
        std::fs::write(&a[3], &csv).unwrap();
    }
    std::fs::write(&a[3], &csv).unwrap();
    eprintln!("xong");
}
