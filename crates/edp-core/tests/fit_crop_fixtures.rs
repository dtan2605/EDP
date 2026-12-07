//! GĐ1d22b: tệp đối chiếu `fit_crop` và `output_size` với bản TS (`web/src/editor/crop/geometry.ts`).
//! `EDP_WRITE_FIXTURES=1` ghi lại `tests/data/fit_crop_fixtures.json`; không có biến thì đọc tệp và so (sai số ≤ 1e-9).
use edp_core::geometry::{fit_crop, output_size, Crop, Geometry};
use serde_json::{json, Value};

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/fit_crop_fixtures.json");

fn g(rotate90: u8, angle: f64, crop: Option<(f64, f64, f64, f64)>) -> Geometry {
    Geometry { rotate90, angle, crop: crop.map(|(cx, cy, w, h)| Crop { cx, cy, w, h }) }
}

/// Các ca: (hình học vào, rộng, cao). Gồm khung vừa sẵn, khung lòi, tâm lòi, nghiêng, rotate90 và ảnh dọc/ngang.
fn cases() -> Vec<(Geometry, u32, u32)> {
    let mut v = Vec::new();
    let shapes = [
        g(0, 0.0, None),
        g(0, 0.0, Some((0.5, 0.5, 0.5, 0.5))),
        g(0, 0.0, Some((0.5, 0.5, 1.0, 1.0))),
        g(0, 0.0, Some((0.1, 0.9, 0.5, 0.5))),
        g(0, 0.0, Some((0.25, 0.5, 0.5, 0.5))),
        g(0, 3.0, None),
        g(0, -3.0, None),
        g(0, 30.0, None),
        g(0, -30.0, None),
        g(0, 45.0, None),
        g(0, -45.0, Some((0.3, 0.7, 0.4, 0.2))),
        g(0, 3.0, Some((0.5, 0.5, 0.6, 0.6))),
        g(0, 20.0, Some((0.05, 0.95, 0.9, 0.9))),
        g(0, 0.5, Some((0.5, 0.5, 0.9, 0.3))),
        g(0, 45.0, Some((0.5, 0.5, 0.01, 0.01))),
        g(0, 1.0, Some((0.5, 0.5, 0.97, 0.97))),
        g(1, 3.0, None),
        g(1, 30.0, Some((0.5, 0.5, 0.8, 0.8))),
        g(1, -40.0, Some((0.05, 0.95, 0.9, 0.9))),
        g(1, 5.0, None),
        g(2, -10.0, Some((0.2, 0.3, 0.7, 0.5))),
        g(2, 45.0, Some((0.5, 0.5, 1.0, 1.0))),
        g(3, 12.0, Some((0.5, 0.5, 1.0, 0.5))),
        g(3, 0.0, Some((0.9, 0.1, 0.5, 0.5))),
        g(3, -3.0, Some((0.5, 0.5, 0.8, 0.8))),
    ];
    for s in shapes {
        v.push((s.clone(), 600, 400));
    }
    // ảnh dọc và kích thước lớn
    v.push((g(0, 3.0, Some((0.5, 0.5, 0.8, 0.8))), 400, 600));
    v.push((g(1, 20.0, Some((0.3, 0.6, 0.5, 0.5))), 400, 600));
    v.push((g(0, 3.0, Some((0.5, 0.5, 1.0, 1.0))), 6000, 4000));
    v.push((g(3, -3.0, Some((0.5, 0.5, 0.8, 0.8))), 4000, 6000));
    v
}

fn fixture_case(geo: &Geometry, w: u32, h: u32) -> Value {
    let fitted = fit_crop(geo, w, h);
    let (ow, oh) = output_size(geo, w, h);
    json!({
        "geometry_in": geo,
        "width": w,
        "height": h,
        "geometry_out": fitted,
        "output_size": [ow, oh],
    })
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9
}

#[test]
fn fit_crop_fixtures_match_the_saved_table() {
    if std::env::var("EDP_WRITE_FIXTURES").as_deref() == Ok("1") {
        let all: Vec<Value> = cases().iter().map(|(g, w, h)| fixture_case(g, *w, *h)).collect();
        assert!(all.len() >= 20, "cần ≥ 20 ca");
        std::fs::create_dir_all(std::path::Path::new(PATH).parent().unwrap()).unwrap();
        std::fs::write(PATH, serde_json::to_string_pretty(&all).unwrap()).unwrap();
        eprintln!("đã ghi {} ca vào {PATH}", all.len());
        return;
    }
    let text = std::fs::read_to_string(PATH).unwrap_or_else(|_| panic!("thiếu {PATH}: chạy với EDP_WRITE_FIXTURES=1"));
    let saved: Vec<Value> = serde_json::from_str(&text).unwrap();
    assert!(saved.len() >= 20, "tệp chỉ có {} ca", saved.len());
    for (i, (case, (g, w, h))) in saved.iter().zip(cases()).enumerate() {
        let want: Geometry = serde_json::from_value(case["geometry_out"].clone()).unwrap();
        let got = fit_crop(&g, w, h);
        assert_eq!(got.rotate90, want.rotate90, "ca {i}");
        assert!(close(got.angle, want.angle), "ca {i}: angle");
        match (got.crop, want.crop) {
            (None, None) => {}
            (Some(a), Some(b)) => {
                assert!(close(a.cx, b.cx) && close(a.cy, b.cy) && close(a.w, b.w) && close(a.h, b.h), "ca {i}: crop {a:?} vs {b:?}");
            }
            _ => panic!("ca {i}: crop có/không khác nhau"),
        }
        let (ow, oh) = output_size(&g, w, h);
        let want_size: Vec<u64> = case["output_size"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
        assert_eq!(vec![u64::from(ow), u64::from(oh)], want_size, "ca {i}: output_size");
        assert!(got.fits(w, h), "ca {i}: khung sau fit vẫn lòi");
    }
}
