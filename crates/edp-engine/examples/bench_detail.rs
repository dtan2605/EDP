//! Số đo hiệu năng của clarity và sharpen trên ảnh 24 MP (chỉ ghi nhận, không phải chỉ tiêu; Q-009 và DEC-018 vẫn hoãn).
//! Dùng: cargo run --release -p edp-engine --example bench_detail -- [số lần đo, mặc định 3]
//! Mỗi Recipe được đo hai cách: cả ảnh một lần, và theo tile 2048x2048 (render cả ảnh rồi chờ GPU xong, không tính tải lên và
//! đọc về). In kèm ước lượng bộ nhớ trung gian f32 của một lần dispatch (tile hoặc cả ảnh).
use edp_core::Recipe;
use edp_engine::gpu::AdapterSelector;
use edp_engine::reference::detail;
use edp_engine::testutil::noise;
use edp_engine::Renderer;
use std::time::Instant;

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// Số byte trung gian f32 của một lần dispatch trên vùng mở rộng ew x eh.
fn inter_bytes(clarity: bool, sharpen: bool, ew: u64, eh: u64) -> u64 {
    let px = ew * eh;
    let mut b = 0;
    if clarity {
        b += px * (16 + 4 + 4); // A (rgba32f), L (r32f), B (r32f)
    }
    if sharpen {
        b += px * (16 + 4 + 4); // C, Lc, B2
    }
    b + px * 4 // tmp (r32f)
}

fn main() {
    let runs: usize = std::env::args().nth(1).map(|s| s.parse().expect("số lần đo")).unwrap_or(3);
    let (w, h) = (6000u32, 4000u32);
    let img = noise(w, h, 0.0, 1.0, 99);
    let recipes: Vec<(&str, &str)> = vec![
        ("neutral", "{}"),
        ("clarity_p100", r#"{"detail":{"clarity":100}}"#),
        ("sharpen_a100_r1", r#"{"detail":{"sharpen":{"amount":100,"radius":1,"masking":0}}}"#),
        ("sharpen_a150_r3", r#"{"detail":{"sharpen":{"amount":150,"radius":3,"masking":0}}}"#),
        ("clarity_sharpen", r#"{"detail":{"clarity":60,"sharpen":{"amount":80,"radius":1.5,"masking":30}}}"#),
    ];
    let long_edge = w.max(h) as f64;
    println!("{{\"image\": \"24MP (6000x4000)\", \"runs\": {runs}, \"clarity_sigma_px\": {:.1}, \"results\": [", detail::clarity_sigma(long_edge));
    let mut first = true;
    for (bname, sel) in [("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12())] {
        let mut r = pollster::block_on(Renderer::new(&sel)).expect(bname);
        let src = r.upload(&img).unwrap();
        r.flush();
        for (name, json) in &recipes {
            let recipe = Recipe::from_json(json).unwrap();
            let (c, s) = (recipe.detail.clarity != 0.0, recipe.detail.sharpen.amount != 0.0);
            let halo = (if c { detail::blur_radius(detail::clarity_sigma(long_edge)) } else { 0 } + if s { detail::blur_radius(detail::sharpen_sigma(recipe.detail.sharpen.radius, 1.0)) } else { 0 }) as u64;
            let mut results = Vec::new();
            for (mode, tw, th) in [("whole", w, h), ("tiles_2048", 2048u32, 2048u32)] {
                // khởi động
                let go = |r: &mut Renderer| -> Result<(), String> {
                    let mut y = 0;
                    while y < h {
                        let hh = th.min(h - y);
                        let mut x = 0;
                        while x < w {
                            let ww = tw.min(w - x);
                            let _ = r.dispatch(&recipe, None, &src, x, y, ww, hh)?;
                            r.wait_idle();
                            x += ww;
                        }
                        y += hh;
                    }
                    Ok(())
                };
                if let Err(e) = go(&mut r) {
                    results.push(format!("{{\"mode\": \"{mode}\", \"error\": \"{e}\"}}"));
                    continue;
                }
                let mut ms = Vec::new();
                for _ in 0..runs {
                    let t = Instant::now();
                    go(&mut r).unwrap();
                    ms.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let (ew, eh) = ((tw as u64 + 2 * halo).min(w as u64), (th as u64 + 2 * halo).min(h as u64));
                results.push(format!("{{\"mode\": \"{mode}\", \"compute_ms\": {:.1}, \"intermediate_mb\": {:.1}}}", median(&mut ms), inter_bytes(c, s, ew, eh) as f64 / 1048576.0));
            }
            println!("{} {{\"backend\": \"{bname}\", \"adapter\": \"{}\", \"recipe\": \"{name}\", \"halo_px\": {halo}, \"runs\": [{}]}}", if first { " " } else { "," }, r.gpu.summary.name, results.join(", "));
            first = false;
        }
    }
    println!("]}}");
}
