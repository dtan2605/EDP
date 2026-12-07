//! Đo nhanh chi phí dựng mặt nạ của một lớp cọ theo lưới và số điểm (tạm thời, không vào bản build).
use edp_core::mask_resolve::{resolve_effect_masks, resolve_layer_mask_on_grid, Guide};
use edp_core::{Effect, ImageBuf, Layer, LayerAdjust, LayerMask, LayerMasks, Mask, MaskType, Stroke, StrokeMode};
use std::time::Instant;

fn layer(pts_n: usize, feather: f64, expand: f64) -> Layer {
    let mut pts = Vec::new();
    for i in 0..pts_n {
        pts.push((100 + i * 5) as u32);
        pts.push((100 + i * 3) as u32);
    }
    Layer {
        id: "a".into(),
        name: None,
        enabled: true,
        opacity: 100.0,
        mask: LayerMask { kind: MaskType::Brush, reference: None, semantic: None, feather, expand, invert: false, strokes: vec![Stroke { mode: StrokeMode::Add, radius: 300, hardness: 50.0, snap: 0.0, pts }] },
        adjust: LayerAdjust::default(),
    }
}

fn time(l: &Layer, gw: u32, gh: u32) -> f64 {
    time_with(l, &LayerMasks::new(), None, gw, gh)
}

fn time_with(l: &Layer, base: &LayerMasks, guide: Option<&Guide>, gw: u32, gh: u32) -> f64 {
    // gọi nóng bộ đệm nét thông minh của Guide trước (khung đầu đắt hơn)
    let _ = resolve_layer_mask_on_grid(l, base, guide, gw, gh);
    let reps = 20;
    let t = Instant::now();
    for _ in 0..reps {
        let _ = resolve_layer_mask_on_grid(l, base, guide, gw, gh).unwrap();
    }
    t.elapsed().as_secs_f64() * 1000.0 / reps as f64
}

/// Lớp Quần áo thật của chủ dự án (Recipe 2026-12-07): 16 nét (13 nét snap 50, 2 nét snap 5, 1 nét thường), 354 điểm, feather 15.
fn real_layer(snap_ok: bool) -> Layer {
    let lens = [30usize, 16, 10, 10, 12, 26, 30, 14, 4, 8, 28, 44, 32, 2, 66, 22];
    let snaps = [50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 50.0, 0.0, 5.0, 5.0];
    let mut strokes = Vec::new();
    for (k, n) in lens.iter().enumerate() {
        let mut pts = Vec::new();
        for i in 0..*n {
            pts.push(1000 + k as u32 * 400 + i as u32 * 12);
            pts.push(1000 + k as u32 * 300 + i as u32 * 9);
        }
        strokes.push(Stroke { mode: StrokeMode::Add, radius: 800, hardness: 50.0, snap: if snap_ok { snaps[k] } else { 0.0 }, pts });
    }
    Layer {
        id: "auto-clothes".into(),
        name: None,
        enabled: true,
        opacity: 100.0,
        mask: LayerMask { kind: MaskType::Clothes, reference: None, semantic: None, feather: 15.0, expand: 0.0, invert: false, strokes },
        adjust: LayerAdjust::default(),
    }
}

fn main() {
    for (gw, gh) in [(1024u32, 683u32), (256, 171)] {
        println!("lưới {gw}x{gh}");
        for n in [10usize, 100, 400, 800] {
            println!("  nét {n} điểm: {:.2} ms", time(&layer(n, 0.0, 0.0), gw, gh));
        }
        println!("  feather 60 (100 điểm): {:.2} ms", time(&layer(100, 60.0, 0.0), gw, gh));
        println!("  expand 40 (100 điểm): {:.2} ms", time(&layer(100, 0.0, 40.0), gw, gh));
        println!("  hiệu ứng halo (mask subject, feather 37, follow 69): {:.2} ms", time_effect(gw, gh));
    }
    let img = ImageBuf::new(1800, 1200, vec![0.3f32; 1800 * 1200 * 3]).unwrap();
    let guide = Guide::from_image(&img, 1024, 683);
    println!("lớp Quần áo thật (16 nét, 354 điểm, feather 15)");
    let mut base = LayerMasks::new();
    base.insert("clothes".into(), Mask::new(256, 256, vec![0.5f32; 256 * 256]).unwrap());
    println!("  lưới 1024 + Guide + snap (hiện tượng giật): {:.2} ms", {
        let l = real_layer(true);
        time_with(&l, &base, Some(&guide), 1024, 683)
    });
    println!("  lưới 512, bỏ snap khi kéo (thử cho lớp phủ nét hơn): {:.2} ms", {
        let l = real_layer(false);
        time_with(&l, &base, None, 512, 341)
    });
    println!("  lưới 256, bỏ snap khi kéo (sau khi sửa): {:.2} ms", {
        let l = real_layer(false);
        time_with(&l, &base, None, 256, 171)
    });
}

/// Một hiệu ứng halo như Recipe thật (có mặt nạ người); đo ở lưới cho trước.
fn time_effect(gw: u32, gh: u32) -> f64 {
    let mut base = LayerMasks::new();
    let n = 256usize;
    let mut person = Vec::with_capacity(n * n);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 / n as f32 - 0.5, y as f32 / n as f32 - 0.5);
            person.push((1.0 - (dx * dx + dy * dy).sqrt() * 2.0).clamp(0.0, 1.0));
        }
    }
    base.insert("person".into(), Mask::new(n as u32, n as u32, person).unwrap());
    let e: Effect = serde_json::from_value(serde_json::json!({
        "id": "fx2", "type": "halo", "enabled": true, "opacity": 100.0, "intensity": 30.0, "blend": "add",
        "shape": {"angle": 45.0, "size": 50.0, "directional": 70.0, "follow": 69.0},
        "mask": {"type": "subject", "invert": false, "feather": 37.0, "expand": 0.0}
    }))
    .unwrap();
    let reps = 10;
    let t = Instant::now();
    for _ in 0..reps {
        let _ = resolve_effect_masks(std::slice::from_ref(&e), &base, None, gw, gh).unwrap();
    }
    t.elapsed().as_secs_f64() * 1000.0 / reps as f64
}
