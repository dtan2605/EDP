//! GĐ1d22a: `apply_geometry` khớp bản tham chiếu numpy (tools/geometry/geometry_reference.py). Cần biến `EDP_GEOMETRY_REF`
//! trỏ tới thư mục do script sinh (cases.json, <ca>.in.f32, <ca>.out.f32, <ca>.out.json); thiếu biến thì bỏ qua.
use edp_core::geometry::{apply_geometry, fit_crop, output_size, Geometry};
use edp_core::ImageBuf;
use serde_json::Value;

fn read_f32(path: &std::path::Path) -> Vec<f32> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("đọc {}: {e}", path.display()));
    bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()
}

#[test]
fn matches_numpy_reference() {
    let Ok(dir) = std::env::var("EDP_GEOMETRY_REF") else {
        eprintln!("bỏ qua: thiếu EDP_GEOMETRY_REF");
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let cases: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(dir.join("cases.json")).unwrap()).unwrap();
    assert!(cases.len() >= 8, "cần ≥ 8 ca, có {}", cases.len());
    let mut worst_interp = 0f64;
    for c in &cases {
        let name = c["name"].as_str().unwrap();
        let (w, h) = (c["w"].as_u64().unwrap() as u32, c["h"].as_u64().unwrap() as u32);
        let g: Geometry = serde_json::from_value(c["geometry"].clone()).unwrap();
        g.validate().unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(g.fits(w, h), "{name}: khung lòi ra ngoài ảnh đã xoay");
        assert_eq!(fit_crop(&g, w, h), g, "{name}: khung hợp lệ mà fit_crop đổi");
        let img = ImageBuf::new(w, h, read_f32(&dir.join(c["input"].as_str().unwrap()))).unwrap();
        let out = apply_geometry(&img, &g);
        let meta: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(c["meta"].as_str().unwrap())).unwrap()).unwrap();
        let (ow, oh) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
        assert_eq!((out.width, out.height), (ow, oh), "{name}: kích thước ra");
        assert_eq!(output_size(&g, w, h), (ow, oh), "{name}: output_size");
        let want = read_f32(&dir.join(c["output"].as_str().unwrap()));
        assert_eq!(out.data.len(), want.len(), "{name}: độ dài");
        if g.angle == 0.0 {
            // Đường nhanh: sao chép điểm nguyên, phải bằng nhau từng bit.
            assert!(out.data == want, "{name}: đường nhanh không bằng nhau từng bit");
        } else {
            let d = out.data.iter().zip(&want).map(|(a, b)| (f64::from(*a) - f64::from(*b)).abs()).fold(0.0, f64::max);
            println!("{name}: lệch tối đa so numpy {d:e}");
            worst_interp = worst_interp.max(d);
            assert!(d <= 1e-6, "{name}: lệch {d:e} > 1e-6");
        }
    }
    println!("lệch tối đa đường nội suy (tất cả ca): {worst_interp:e}");
}

#[test]
fn fit_crop_always_fits_and_is_deterministic() {
    let loose = [
        Geometry { rotate90: 0, angle: 30.0, crop: Some(edp_core::Crop { cx: 0.5, cy: 0.5, w: 1.0, h: 1.0 }) },
        Geometry { rotate90: 1, angle: -45.0, crop: Some(edp_core::Crop { cx: 0.05, cy: 0.95, w: 0.9, h: 0.9 }) },
        Geometry { rotate90: 3, angle: 45.0, crop: Some(edp_core::Crop { cx: 0.0, cy: 0.0, w: 1.0, h: 1.0 }) },
    ];
    for g in &loose {
        for (w, h) in [(600u32, 400u32), (400, 600), (97, 61)] {
            let f = fit_crop(g, w, h);
            assert!(f.fits(w, h), "{g:?} {w}x{h}");
            assert_eq!(f, fit_crop(g, w, h));
            assert!(f.validate().is_ok());
        }
    }
}
