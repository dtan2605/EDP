//! Số đo hiệu năng của khử nhiễu trên ảnh 24 MP (chỉ ghi nhận, không phải chỉ tiêu; Q-009 và DEC-018 vẫn hoãn).
//! Dùng: cargo run --release -p edp-engine --example bench_denoise -- [số lần đo, mặc định 2] [whole]
//! Mỗi Recipe được đo theo tile 2048x2048 (render cả ảnh rồi chờ GPU xong, không tính tải lên và đọc về); thêm đối số `whole`
//! thì đo cả ảnh một lần (tốn rất nhiều bộ nhớ trung gian và thời gian). In kèm ước lượng bộ nhớ trung gian f32 của một lần
//! dispatch (công thức từ kích thước vùng, không đo VRAM thật).
use edp_core::Recipe;
use edp_engine::gpu::AdapterSelector;
use edp_engine::params::{DN_PATCH_R, DN_SEARCH_R};
use edp_engine::reference::detail;
use edp_engine::testutil::noise;
use edp_engine::Renderer;
use std::time::Instant;

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// Số byte trung gian f32 của một lần dispatch: Lab vào (rgba32f trên vùng dw x dh), Lab ra (rgba32f trên vùng ew x eh), cộng phần của
/// clarity (A, L, B) và sharpen (C, Lc, B2) và tmp trên vùng ew x eh.
fn inter_bytes(clarity: bool, sharpen: bool, ew: u64, eh: u64, dw: u64, dh: u64) -> u64 {
    let px = ew * eh;
    let mut b = dw * dh * 16 + px * 16;
    if clarity {
        b += px * (16 + 4 + 4);
    }
    if sharpen {
        b += px * (16 + 4 + 4);
    }
    if clarity || sharpen {
        b += px * 4;
    }
    b
}

fn main() {
    let mut args = std::env::args().skip(1);
    let runs: usize = args.next().map(|s| s.parse().expect("số lần đo")).unwrap_or(2);
    let whole = args.next().as_deref() == Some("whole");
    let (w, h) = (6000u32, 4000u32);
    let img = noise(w, h, 0.0, 1.0, 99);
    let recipes: Vec<(&str, &str)> = vec![
        ("neutral", "{}"),
        ("denoise_luma_100", r#"{"detail":{"denoise":{"luma":100}}}"#),
        ("denoise_chroma_100", r#"{"detail":{"denoise":{"chroma":100}}}"#),
        ("denoise_50_50", r#"{"detail":{"denoise":{"luma":50,"chroma":50}}}"#),
        ("theme_clarity_sharpen_denoise", r#"{"detail":{"clarity":30,"sharpen":{"amount":60,"radius":1,"masking":20},"denoise":{"luma":15,"chroma":25}}}"#),
    ];
    let long_edge = w.max(h) as f64;
    let dn_halo = (DN_SEARCH_R + DN_PATCH_R) as u64;
    println!("{{\"image\": \"24MP (6000x4000)\", \"runs\": {runs}, \"dn_halo_px\": {dn_halo}, \"results\": [");
    let mut first = true;
    for (bname, sel) in [("nvidia_vulkan", AdapterSelector::nvidia_vulkan()), ("nvidia_dx12", AdapterSelector::nvidia_dx12())] {
        let mut r = pollster::block_on(Renderer::new(&sel)).expect(bname);
        let src = r.upload(&img).unwrap();
        r.flush();
        for (name, json) in &recipes {
            let recipe = Recipe::from_json(json).unwrap();
            let (c, s) = (recipe.detail.clarity != 0.0, recipe.detail.sharpen.amount != 0.0);
            let dn = recipe.detail.denoise.luma != 0.0 || recipe.detail.denoise.chroma != 0.0;
            let halo = (if c { detail::blur_radius(detail::clarity_sigma(long_edge)) } else { 0 } + if s { detail::blur_radius(detail::sharpen_sigma(recipe.detail.sharpen.radius, 1.0)) } else { 0 }) as u64;
            let mut results = Vec::new();
            let modes: Vec<(&str, u32, u32)> = if whole { vec![("whole", w, h), ("tiles_2048", 2048, 2048)] } else { vec![("tiles_2048", 2048, 2048)] };
            for (mode, tw, th) in modes {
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
                let dh_ = if dn { dn_halo } else { 0 };
                let (dw, dh) = ((ew + 2 * dh_).min(w as u64), (eh + 2 * dh_).min(h as u64));
                let mb = if dn { inter_bytes(c, s, ew, eh, dw, dh) } else if c || s { inter_bytes(c, s, ew, eh, 0, 0) - ew * eh * 16 } else { 0 };
                results.push(format!("{{\"mode\": \"{mode}\", \"compute_ms\": {:.1}, \"intermediate_mb\": {:.1}}}", median(&mut ms), mb as f64 / 1048576.0));
            }
            println!("{} {{\"backend\": \"{bname}\", \"adapter\": \"{}\", \"recipe\": \"{name}\", \"halo_px\": {}, \"runs\": [{}]}}", if first { " " } else { "," }, r.gpu.summary.name, halo + if dn { dn_halo } else { 0 }, results.join(", "));
            first = false;
        }
    }
    println!("]}}");
}
