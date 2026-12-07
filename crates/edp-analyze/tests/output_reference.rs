//! GĐ1d17 Task 1: so `output_metrics` và `noise_sigma` với tham chiếu numpy độc lập (`tools/themes/output_metrics_reference.py`).
//! Cần biến `EDP_OUTPUT_REF` = thư mục có `output_reference.json` và các `<tên>.f32`/`<tên>.json` (ảnh tuyến tính Rec.2020) cùng
//! `<tên>.out.f32`/`<tên>.out.json` (ảnh kết quả sRGB) nếu có. Thiếu biến thì bỏ qua (in thông báo), giống `EDP_GOBO_REF`.
use edp_analyze::{noise_sigma, output_metrics, OutputMetrics};
use edp_core::ImageBuf;
use std::path::Path;

fn read_f32(path: &Path, meta_path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(meta_path).unwrap_or_else(|e| panic!("thiếu {}: {e}", meta_path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn close(a: f64, b: f64, what: &str, name: &str) {
    let tol = if b.abs() < 1e-6 { 1e-9 } else { 1e-6 * b.abs() };
    assert!((a - b).abs() <= tol, "{name} {what}: Rust {a} khác numpy {b}");
}

#[test]
fn output_metrics_and_noise_match_the_numpy_reference() {
    let Ok(dir) = std::env::var("EDP_OUTPUT_REF") else {
        eprintln!("bỏ qua: thiếu EDP_OUTPUT_REF");
        return;
    };
    let dir = Path::new(&dir);
    let reference: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("output_reference.json")).expect("thiếu output_reference.json: chạy tools/themes/output_metrics_reference.py")).unwrap();
    let mut worst = 0f64;
    for (name, r) in reference.as_object().unwrap() {
        let meta = dir.join(format!("{name}.json"));
        let img = read_f32(&dir.join(format!("{name}.f32")), &meta);
        let ev = serde_json::from_slice::<serde_json::Value>(&std::fs::read(&meta).unwrap()).unwrap()["exposure_ev"].as_f64().unwrap_or(0.0);
        let s = noise_sigma(&img, ev).unwrap();
        let want = r["noise_sigma"].as_f64().unwrap();
        println!("{name}: noise_sigma {s:.10} (numpy {want:.10})");
        close(s, want, "noise_sigma", name);
        worst = worst.max((s - want).abs());

        if r["output"].is_null() {
            continue;
        }
        let out_img = read_f32(&dir.join(format!("{name}.out.f32")), &dir.join(format!("{name}.out.json")));
        let m: OutputMetrics = output_metrics(&out_img).unwrap();
        let o = &r["output"];
        close(m.l_median, o["l_median"].as_f64().unwrap(), "l_median", name);
        close(m.l_spread, o["l_spread"].as_f64().unwrap(), "l_spread", name);
        close(m.chroma_mean, o["chroma_mean"].as_f64().unwrap(), "chroma_mean", name);
        close(m.clip_hi, o["clip_hi"].as_f64().unwrap(), "clip_hi", name);
        close(m.clip_lo, o["clip_lo"].as_f64().unwrap(), "clip_lo", name);
        match (m.warmth, o["warmth"].as_f64()) {
            (None, None) => {}
            (Some(a), Some(b)) => close(a, b, "warmth", name),
            (a, b) => panic!("{name} warmth: Rust {a:?} khác numpy {b:?}"),
        }
        println!("{name}: output {m:?}");
    }
    println!("chênh tối đa noise_sigma so numpy: {worst:.3e}");
}
