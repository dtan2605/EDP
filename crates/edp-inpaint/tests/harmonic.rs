//! Đối chiếu `harmonic_fill` với `tools/inpaint/harmonic_reference.py` (numpy, float64). Biến `EDP_HARMONIC_REF` trỏ tới JSON do script sinh;
//! thiếu biến thì in lý do và bỏ qua (không fail).
use edp_inpaint::harmonic_fill;

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    w: usize,
    h: usize,
    rgb_in: Vec<f64>,
    hole: Vec<u8>,
    rgb_out: Vec<f64>,
}

#[derive(serde::Deserialize)]
struct Ref {
    cases: Vec<Case>,
}

#[test]
fn harmonic_fill_matches_numpy_reference() {
    let Ok(path) = std::env::var("EDP_HARMONIC_REF") else {
        println!("bỏ qua: đặt EDP_HARMONIC_REF (JSON từ tools/inpaint/harmonic_reference.py)");
        return;
    };
    let text = std::fs::read_to_string(&path).expect("đọc JSON tham chiếu");
    let refs: Ref = serde_json::from_str(&text).expect("JSON tham chiếu sai");
    let mut worst = 0f64;
    for c in &refs.cases {
        let mut rgb: Vec<f32> = c.rgb_in.iter().map(|&v| v as f32).collect();
        let hole: Vec<bool> = c.hole.iter().map(|&b| b != 0).collect();
        harmonic_fill(&mut rgb, c.w, c.h, &hole);
        let mut case_worst = 0f64;
        for (i, (&got, &want)) in rgb.iter().zip(c.rgb_out.iter()).enumerate() {
            let d = (got as f64 - want).abs();
            case_worst = case_worst.max(d);
            assert!(d <= 1e-4, "{} phần tử {i}: Rust {got} khác numpy {want} (lệch {d})", c.name);
        }
        println!("{}: lệch tối đa {case_worst:.3e}", c.name);
        worst = worst.max(case_worst);
    }
    println!("harmonic: {} ca, lệch tối đa {worst:.3e} (ngưỡng 1e-4)", refs.cases.len());
}
