//! Spike GĐ1d6b (tiêu chí 4): ghi các biến thể xem trước CPU (có và không khử nhiễu) của một Recipe có sẵn (do `edp-auto` sinh từ ảnh đầy đủ) thành PNG 8-bit
//! để so với ảnh đầy đủ (render GPU) thu nhỏ bằng Python. Mã thăm dò.
//! Dùng: preview_accuracy <tệp danh sách RAW> <model.onnx> <chỉ số ảnh> <recipe.json> <thư mục ra> <mask_ev>; cần EDP_RAW_CLI.
use edp_api::preview::{layer_masks, render};
use edp_api::proxy;
use edp_core::{ImageBuf, Recipe};
use edp_export::{export, resize_linear, ColorSpace, ExportMeta, ExportOptions, Format, PngDepth};
use edp_mask::SkinModel;
use edp_raw::{decode_isolated, DecodeOptions, Limits};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let files: Vec<PathBuf> = std::fs::read_to_string(&a[1]).unwrap().lines().filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect();
    let skin = SkinModel::load(Path::new(&a[2])).expect("model");
    let idx: usize = a[3].parse().unwrap();
    let recipe = Recipe::from_json(&std::fs::read_to_string(&a[4]).unwrap()).expect("recipe");
    let out = PathBuf::from(&a[5]);
    let mask_ev: f64 = a[6].parse().unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let cli = PathBuf::from(std::env::var("EDP_RAW_CLI").expect("EDP_RAW_CLI"));
    let tmp = std::env::temp_dir().join("edp-preview-acc");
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
    let masks = if recipe.layers.is_empty() { Default::default() } else { layer_masks(skin.estimate_masks(&proxy_img, mask_ev).expect("masks").1) };
    let png = Format::Png { depth: PngDepth::Eight };
    for size in [640u32, 1280] {
        for (label, nodenoise) in [("full", false), ("nodenoise", true)] {
            let mut r = recipe.clone();
            if nodenoise {
                r.detail.denoise.luma = 0.0;
                r.detail.denoise.chroma = 0.0;
            }
            let img = render(&r, &masks, &proxy_img, full_long, size).expect("render");
            let bytes = export(&img, &ExportMeta::default(), &ExportOptions { format: png.clone(), color_space: ColorSpace::Srgb }).expect("png");
            std::fs::write(out.join(format!("{label}_{size}.png")), bytes).unwrap();
        }
    }
    println!("{} {}x{} full_long {}", h.width, h.width, h.height, full_long);
}
