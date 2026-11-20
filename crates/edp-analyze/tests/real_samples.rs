//! GĐ2a: so `analyze` với tham chiếu numpy độc lập trên ảnh thật (spec mục 3.4 điểm 2). Đọc `nef/arw/cr2/cr3/r6/white .f32` cùng `.json` và `reference.json`
//! (do `tools/analyze/exposure_reference.py` sinh) trong thư mục ở biến môi trường `EDP_EXPOSURE_F32`. Thiếu biến hoặc thiếu tệp thì test HỎNG
//! (không bỏ qua im lặng). Ảnh thật có thể chứa người: test chỉ đọc và so số, không ghi ảnh.
use edp_analyze::{analyze, NormalizeParams};
use edp_core::ImageBuf;
use std::path::{Path, PathBuf};
use std::time::Instant;

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
/// (khóa trong reference.json, clip_limit, max_abs_ev): ba bộ tham số của gói ảnh duyệt GĐ2a và bộ mặc định mới của GĐ2f.
const SETS: [(&str, f64, f64); 4] = [("l2_ev2", 0.02, 2.0), ("l5_ev2", 0.05, 2.0), ("l5_ev4", 0.05, 4.0), ("l15_ev2", 0.15, 2.0)];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu .json cùng tên với {}: {e}", path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

/// `null` trong JSON là +vô cực.
fn num(v: &serde_json::Value) -> f64 {
    if v.is_null() {
        f64::INFINITY
    } else {
        v.as_f64().unwrap()
    }
}

#[test]
fn analyze_matches_the_numpy_reference_on_real_samples() {
    let dir = PathBuf::from(std::env::var("EDP_EXPOSURE_F32").expect("đặt EDP_EXPOSURE_F32 = thư mục có nef.f32 ... white.f32 và reference.json (tools/analyze/exposure_reference.py)"));
    let reference: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("reference.json")).expect("thiếu reference.json: chạy tools/analyze/exposure_reference.py")).unwrap();
    for name in NAMES {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        for (set, clip, max_ev) in SETS {
            let p = NormalizeParams { clip_limit: clip, max_abs_ev: max_ev, ..NormalizeParams::default() };
            let t = Instant::now();
            let a = analyze(&img, &p).unwrap();
            let secs = t.elapsed().as_secs_f64();
            let r = &reference[name][set];
            let (r_mid, r_cap, r_ev) = (num(&r["ev_to_mid_gray"]), num(&r["ev_highlight_cap"]), num(&r["exposure_ev"]));
            println!(
                "{name} / {set}: ev {:+.4} (numpy {:+.4}); trung vị→0,18 {:+.4} ({:+.4}); trần {:+.4} ({:+.4}); giới hạn {:?}; cháy sau {:.4} (numpy {:.4}); trung bình {:.4}; p05 {:.5}; p95 {:.5}; {:.2} s",
                a.exposure_ev, r_ev, a.ev_to_mid_gray, r_mid, a.ev_highlight_cap, r_cap, a.limited_by, a.clipped_highlights, num(&r["clipped_after"]), a.mean_luma, a.luma_p05, a.luma_p95, secs
            );
            assert!(a.ev_to_mid_gray == r_mid || (a.ev_to_mid_gray - r_mid).abs() <= 0.0125, "{name}/{set}: ev_to_mid_gray {} khác {}", a.ev_to_mid_gray, r_mid);
            assert!(a.ev_highlight_cap == r_cap || (a.ev_highlight_cap <= r_cap + 1e-9 && r_cap - a.ev_highlight_cap <= 0.025), "{name}/{set}: ev_highlight_cap {} khác {}", a.ev_highlight_cap, r_cap);
            assert!((a.exposure_ev - r_ev).abs() <= 0.025, "{name}/{set}: exposure_ev {} khác {}", a.exposure_ev, r_ev);
        }
    }
}
