//! Spike GĐ1d6b: chi phí từng bước của render CPU (khử nhiễu, clarity, sharpen) ở 640 và 1280 px trên một ảnh. Mã thăm dò.
//! Dùng: render_ablation <tệp danh sách RAW> <model.onnx> <chỉ số ảnh từ 0> [chủ đề, mặc định neutral-muse]; cần EDP_RAW_CLI.
use edp_api::preview::{render, theme_result};
use edp_api::proxy;
use edp_core::{ImageBuf, Recipe};
use edp_export::resize_linear;
use edp_mask::SkinModel;
use edp_raw::{decode_isolated, DecodeOptions, Limits};
use edp_theme::builtin_themes;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn diff8(a: &ImageBuf, b: &ImageBuf) -> f64 {
    a.data.iter().zip(&b.data).map(|(x, y)| ((x.clamp(0.0, 1.0) - y.clamp(0.0, 1.0)) * 255.0).abs() as f64).sum::<f64>() / a.data.len() as f64
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let files: Vec<PathBuf> = std::fs::read_to_string(&a[1]).unwrap().lines().filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect();
    let skin = SkinModel::load(Path::new(&a[2])).expect("model");
    let idx: usize = a[3].parse().unwrap();
    let theme_id = a.get(4).cloned().unwrap_or_else(|| "neutral-muse".into());
    let cli = PathBuf::from(std::env::var("EDP_RAW_CLI").expect("EDP_RAW_CLI"));
    let tmp = std::env::temp_dir().join("edp-render-ablation");
    std::fs::create_dir_all(&tmp).unwrap();
    let limits = Limits { timeout: Duration::from_secs(600), max_memory: Some(12 * 1024 * 1024 * 1024) };
    let iso = decode_isolated(&cli, &files[idx], &tmp, &DecodeOptions::default(), &limits).expect("decode");
    let bytes = std::fs::read(&iso.f32_path).unwrap();
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    drop(bytes);
    let full = ImageBuf::new(iso.info.width, iso.info.height, data).unwrap();
    let _ = std::fs::remove_file(&iso.f32_path);
    let _ = std::fs::remove_file(&iso.json_path);
    let full_long = full.width.max(full.height);
    let p0 = resize_linear(&full, 1800).unwrap();
    drop(full);
    let (h, px) = proxy::decode_pixels(&proxy::encode(&p0)).unwrap();
    let proxy_img = ImageBuf::new(h.width, h.height, px).unwrap();
    let theme = builtin_themes().unwrap().into_iter().find(|t| t.id == theme_id).expect("theme");
    let tr = theme_result(&proxy_img, &theme, &skin).expect("theme");
    let base: Recipe = tr.recipe.clone();
    eprintln!("recipe: clarity {} sharpen.amount {} denoise luma {} chroma {} layers {}", base.detail.clarity, base.detail.sharpen.amount, base.detail.denoise.luma, base.detail.denoise.chroma, base.layers.len());
    for size in [640u32, 1280] {
        let mut reference: Option<ImageBuf> = None;
        for (label, nd, nc, ns, nl) in [("full", false, false, false, false), ("no_denoise", true, false, false, false), ("no_denoise_clarity", true, true, false, false), ("no_detail", true, true, true, false), ("no_detail_no_layers", true, true, true, true)] {
            let mut r = base.clone();
            if nd {
                r.detail.denoise.luma = 0.0;
                r.detail.denoise.chroma = 0.0;
            }
            if nc {
                r.detail.clarity = 0.0;
            }
            if ns {
                r.detail.sharpen.amount = 0.0;
            }
            let masks = if nl {
                r.layers.clear();
                Default::default()
            } else {
                tr.masks.clone()
            };
            let t = Instant::now();
            let img = render(&r, &masks, &proxy_img, full_long, size).expect("render");
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            let d = reference.as_ref().map(|x| diff8(x, &img)).unwrap_or(0.0);
            if reference.is_none() {
                reference = Some(img);
            }
            println!("size {size} {label}: {ms:.0} ms, diff so voi full {d:.3}");
        }
    }
}
