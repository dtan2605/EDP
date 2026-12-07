//! Đối chiếu LaMa qua tract với onnxruntime trên 5 vùng của S-15 (`EDP_S15_PARITY_DIR`), mô hình qua `EDP_INPAINT_MODEL`.
//! Thiếu một trong hai biến thì in lý do và bỏ qua. Ngưỡng: lệch tuyệt đối tối đa ≤ 0,01 trên thang 0..255.
use edp_inpaint::LamaModel;
use std::path::PathBuf;

const NAMES: [&str; 5] = ["hair_R", "finger_R", "lip", "eye", "fly"];

fn read_f32(path: &PathBuf) -> Vec<f32> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("đọc {}: {e}", path.display()));
    bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

#[test]
fn lama_matches_onnxruntime_on_s15_regions() {
    let (Ok(model_path), Ok(dir)) = (std::env::var("EDP_INPAINT_MODEL"), std::env::var("EDP_S15_PARITY_DIR")) else {
        println!("bỏ qua: đặt EDP_INPAINT_MODEL (lama_fp32.onnx) và EDP_S15_PARITY_DIR (target\\review\\s15\\parity)");
        return;
    };
    let t0 = std::time::Instant::now();
    let model = LamaModel::load(&PathBuf::from(model_path)).expect("nạp LaMa (kiểm băm)");
    println!("nạp mô hình: {:.2} s", t0.elapsed().as_secs_f64());
    let dir = PathBuf::from(dir);
    let mut worst = 0f64;
    for name in NAMES {
        let img = read_f32(&dir.join(format!("{name}.img.f32")));
        let mask = read_f32(&dir.join(format!("{name}.mask.f32")));
        let ort = read_f32(&dir.join(format!("{name}.ort.f32")));
        let t = std::time::Instant::now();
        let out = model.run(&img, &mask).expect("chạy LaMa");
        let secs = t.elapsed().as_secs_f64();
        assert_eq!(out.len(), ort.len(), "{name}: số phần tử đầu ra");
        let d = out.iter().zip(ort.iter()).map(|(a, b)| (*a as f64 - *b as f64).abs()).fold(0f64, f64::max);
        println!("{name}: lệch tối đa {d:.5} (thang 0..255), {secs:.2} s mỗi lần chạy");
        worst = worst.max(d);
    }
    println!("LaMa: lệch tối đa {worst:.5} trên 5 vùng (ngưỡng 0,01)");
    assert!(worst <= 0.01, "LaMa lệch {worst} > 0,01");
}
