//! Số đo nền (chỉ ghi nhận, không phải chỉ tiêu; Q-009 và DEC-018 vẫn hoãn).
//! Dùng: cargo run --release -p edp-engine --example bench -- [số lần đo, mặc định 5]
//! Tách ba phần: tải lên (CPU -> GPU), tính (compute pass), đọc về (GPU -> CPU), bằng trung vị của N lần.
use edp_engine::gpu::AdapterSelector;
use edp_engine::testutil::*;
use edp_engine::Renderer;
use std::time::Instant;

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let runs: usize = std::env::args().nth(1).map(|s| s.parse().expect("số lần đo")).unwrap_or(5);
    let sizes = [("24MP (6000x4000)", 6000u32, 4000u32), ("2MP proxy (1600x1250)", 1600, 1250)];
    let recipe_names = ["neutral", "all_ops"];
    let all = recipes();
    println!("{{\"runs\": {runs}, \"results\": [");
    let mut first = true;
    for (bname, sel) in [("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12())] {
        let mut r = pollster::block_on(Renderer::new(&sel)).expect(bname);
        for (label, w, h) in sizes {
            let img = noise(w, h, 0.0, 1.0, 99);
            for rn in recipe_names {
                let recipe = all.iter().find(|(n, _)| n == rn).unwrap().1.clone();
                let lut = lut_for(&recipe);
                // khởi động: biên dịch pipeline, cấp phát
                let src = r.upload(&img).unwrap();
                r.flush();
                let _ = pollster::block_on(r.render_region(&recipe, lut.as_ref(), &src, 0, 0, w, h)).unwrap();
                let (mut up, mut comp, mut rb) = (Vec::new(), Vec::new(), Vec::new());
                for _ in 0..runs {
                    let t = Instant::now();
                    let src = r.upload(&img).unwrap();
                    r.flush();
                    up.push(t.elapsed().as_secs_f64() * 1e3);
                    let t = Instant::now();
                    let out = r.dispatch(&recipe, lut.as_ref(), &src, 0, 0, w, h).unwrap();
                    r.wait_idle();
                    comp.push(t.elapsed().as_secs_f64() * 1e3);
                    let t = Instant::now();
                    let _img = pollster::block_on(r.readback(&out)).unwrap();
                    rb.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let (u, c, d) = (median(&mut up), median(&mut comp), median(&mut rb));
                println!(
                    "{}  {{\"backend\": \"{bname}\", \"adapter\": \"{}\", \"image\": \"{label}\", \"recipe\": \"{rn}\", \"upload_ms\": {u:.2}, \"compute_ms\": {c:.2}, \"readback_ms\": {d:.2}, \"total_ms\": {:.2}}}",
                    if first { " " } else { "," },
                    r.gpu.summary.name,
                    u + c + d
                );
                first = false;
            }
        }
    }
    println!("]}}");
}
