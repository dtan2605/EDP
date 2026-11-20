//! Spike GĐ1d6c1: sinh dữ liệu thử cho trang đo trình duyệt (proxy f16 ở 1800, 1280 và 900 px, Recipe và mặt nạ của chủ đề, ảnh tham chiếu CPU 1280 px, ước lượng cân bằng trắng native).
//! Mã thăm dò. Dùng: spike_assets <tệp danh sách RAW UTF-8> <model.onnx> <thư mục ra> <số ảnh> [chủ đề]; cần EDP_RAW_CLI. Không in tên hay đường dẫn tệp RAW.
use edp_api::preview::{render, theme_result};
use edp_api::proxy;
use edp_core::ImageBuf;
use edp_export::resize_linear;
use edp_mask::SkinModel;
use edp_raw::{decode_isolated, DecodeOptions, Limits};
use edp_theme::builtin_themes;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn f32_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let files: Vec<PathBuf> = std::fs::read_to_string(&a[1]).unwrap().lines().filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect();
    let skin = SkinModel::load(Path::new(&a[2])).expect("model");
    let out = PathBuf::from(&a[3]);
    let n: usize = a[4].parse().unwrap();
    let theme_id = a.get(5).cloned().unwrap_or_else(|| "neutral-muse".into());
    std::fs::create_dir_all(&out).unwrap();
    let cli = PathBuf::from(std::env::var("EDP_RAW_CLI").expect("EDP_RAW_CLI"));
    let tmp = std::env::temp_dir().join("edp-spike-assets");
    std::fs::create_dir_all(&tmp).unwrap();
    let limits = Limits { timeout: Duration::from_secs(600), max_memory: Some(12 * 1024 * 1024 * 1024) };
    let theme = builtin_themes().unwrap().into_iter().find(|t| t.id == theme_id).expect("theme");
    let mut manifest = Vec::new();
    for (i, raw) in files.iter().take(n).enumerate() {
        let iso = decode_isolated(&cli, raw, &tmp, &DecodeOptions::default(), &limits).expect("decode");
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
        let p1800 = ImageBuf::new(h.width, h.height, px).unwrap();
        let p1280 = resize_linear(&p1800, 1280).unwrap();
        let p900 = resize_linear(&p1800, 900).unwrap();
        std::fs::write(out.join(format!("p1800_{i}.f16")), proxy::encode(&p1800)).unwrap();
        std::fs::write(out.join(format!("p1280_{i}.f16")), proxy::encode(&p1280)).unwrap();
        std::fs::write(out.join(format!("p900_{i}.f16")), proxy::encode(&p900)).unwrap();

        let tr = theme_result(&p1800, &theme, &skin).expect("theme");
        std::fs::write(out.join(format!("recipe_{i}.json")), serde_json::to_string(&tr.recipe).unwrap()).unwrap();
        // `edp-theme` chỉ trả `skin` và `background` (khi có lớp); `person` = 1 − `background`, giống mặt nạ mô hình dùng ở `edp-auto render`
        let (mw, mh, skin_d, person_d) = match (tr.masks.get("skin"), tr.masks.get("background")) {
            (Some(s), Some(b)) => (s.width, s.height, s.data.clone(), b.inverted().data),
            _ => (256, 256, vec![0.0; 256 * 256], vec![0.0; 256 * 256]),
        };
        let mut mb = f32_bytes(&skin_d);
        mb.extend(f32_bytes(&person_d));
        std::fs::write(out.join(format!("masks_{i}.f32")), mb).unwrap();

        // tham chiếu CPU đúng như `GET /preview?size=1280` của máy chủ (đầy đủ Recipe)
        let r = render(&tr.recipe, &tr.masks, &p1800, full_long, 1280).expect("render ref");
        assert_eq!((r.width, r.height), (p1280.width, p1280.height));
        let rgb8: Vec<u8> = r.data.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8).collect();
        std::fs::write(out.join(format!("ref1280_{i}.rgb8")), rgb8).unwrap();

        let ev = tr.recipe.base.exposure;
        let wb = edp_analyze::estimate_wb(&p1800, ev).expect("wb");
        manifest.push(json!({
            "i": i, "w1800": p1800.width, "h1800": p1800.height, "w1280": p1280.width, "h1280": p1280.height, "w900": p900.width, "h900": p900.height,
            "full_long": full_long, "scale1280": 1280.0 / full_long as f64, "scale900": 900.0 / full_long as f64, "scale1800": 1800.0 / full_long as f64,
            "mask_w": mw, "mask_h": mh, "layers": tr.recipe.layers.len(), "ev": ev,
            "wb": {"applied": wb.applied, "raw_kelvin": wb.raw_kelvin, "raw_tint": wb.raw_tint, "kelvin": wb.kelvin, "tint": wb.tint, "neutral_count": wb.neutral_count},
        }));
        eprintln!("i{:02} xong", i + 1);
    }
    std::fs::write(out.join("manifest.json"), serde_json::to_string_pretty(&manifest).unwrap()).unwrap();
    eprintln!("xong");
}
