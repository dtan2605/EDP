//! GĐ2b: so `image_metrics` (clipped_shadows, mean_saturation, mean_hue_warmth) với tham chiếu numpy độc lập trên ảnh thật (spec mục 3.9 điểm 3).
//! Đọc `nef/arw/cr2/cr3/r6/white .f32` cùng `.json` và `metrics_reference.json` (do `tools/analyze/metrics_reference.py` sinh) trong thư mục ở biến môi trường
//! `EDP_EXPOSURE_F32`. Thiếu biến hoặc thiếu tệp thì test HỎNG (không bỏ qua im lặng). Chỉ đọc và so số, không ghi ảnh.
use edp_analyze::image_metrics;
use edp_core::ImageBuf;
use std::path::{Path, PathBuf};

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
const EVS: [f64; 3] = [-1.0, 0.0, 1.5];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu .json cùng tên với {}: {e}", path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

#[test]
fn image_metrics_match_the_numpy_reference_on_real_samples() {
    let dir = PathBuf::from(std::env::var("EDP_EXPOSURE_F32").expect("đặt EDP_EXPOSURE_F32 = thư mục có nef.f32 ... white.f32 và metrics_reference.json (tools/analyze/metrics_reference.py)"));
    let reference: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("metrics_reference.json")).expect("thiếu metrics_reference.json: chạy tools/analyze/metrics_reference.py")).unwrap();
    let mut worst = (0f64, 0f64, 0f64);
    for name in NAMES {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        for ev in EVS {
            let m = image_metrics(&img, ev).unwrap();
            let r = &reference[name][format!("ev_{ev:?}")];
            let (rs, rsat, rw) = (r["clipped_shadows"].as_f64().unwrap(), r["mean_saturation"].as_f64().unwrap(), r["mean_hue_warmth"].as_f64().unwrap());
            println!("{name} / ev {ev:+.1}: clipped_shadows {:.6} (numpy {:.6}); mean_saturation {:.6} ({:.6}); mean_hue_warmth {:.6} ({:.6})", m.clipped_shadows, rs, m.mean_saturation, rsat, m.mean_hue_warmth, rw);
            let (d_shadow, d_sat, d_warm) = ((m.clipped_shadows - rs).abs(), (m.mean_saturation - rsat).abs(), (m.mean_hue_warmth - rw).abs());
            worst = (worst.0.max(d_shadow), worst.1.max(d_sat), worst.2.max(d_warm));
            assert!(d_shadow <= 1e-12, "{name}/{ev}: clipped_shadows {} khác {}", m.clipped_shadows, rs);
            assert!(d_sat <= 1e-9, "{name}/{ev}: mean_saturation {} khác {}", m.mean_saturation, rsat);
            assert!(d_warm <= 1e-9, "{name}/{ev}: mean_hue_warmth {} khác {}", m.mean_hue_warmth, rw);
        }
    }
    println!("chênh tối đa so với numpy: clipped_shadows {:.3e}, mean_saturation {:.3e}, mean_hue_warmth {:.3e}", worst.0, worst.1, worst.2);
}
