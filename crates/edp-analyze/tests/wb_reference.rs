//! GĐ2c: so `estimate_wb` với tham chiếu numpy độc lập trên ảnh thật (spec mục 3.8 điểm 2).
//! Đọc `nef/arw/cr2/cr3/r6/white .f32` cùng `.json` và `wb_reference.json` (do `tools/analyze/wb_reference.py` sinh) trong thư mục ở biến môi trường
//! `EDP_EXPOSURE_F32`. Thiếu biến hoặc thiếu tệp thì test HỎNG (không bỏ qua im lặng). Chỉ đọc và so số, không ghi ảnh.
use edp_analyze::{estimate_wb, WbReason};
use edp_core::ImageBuf;
use std::path::{Path, PathBuf};

const NAMES: [&str; 6] = ["nef", "arw", "cr2", "cr3", "r6", "white"];
const EVS: [f64; 3] = [-1.0, 0.0, 1.5];

fn read_f32(path: &Path) -> ImageBuf {
    let meta: serde_json::Value = serde_json::from_slice(&std::fs::read(path.with_extension("json")).unwrap_or_else(|e| panic!("thiếu .json cùng tên với {}: {e}", path.display()))).unwrap();
    let (w, h) = (meta["width"].as_u64().unwrap() as u32, meta["height"].as_u64().unwrap() as u32);
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("không đọc được {}: {e}", path.display()));
    let data: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    ImageBuf::new(w, h, data).unwrap()
}

fn reason_name(r: WbReason) -> &'static str {
    match r {
        WbReason::Applied => "Applied",
        WbReason::TooFewNeutrals => "TooFewNeutrals",
        WbReason::WithinDeadZone => "WithinDeadZone",
        WbReason::SolveFailed => "SolveFailed",
    }
}

#[test]
fn estimate_wb_matches_the_numpy_reference_on_real_samples() {
    let dir = PathBuf::from(std::env::var("EDP_EXPOSURE_F32").expect("đặt EDP_EXPOSURE_F32 = thư mục có nef.f32 ... white.f32 và wb_reference.json (tools/analyze/wb_reference.py)"));
    let reference: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("wb_reference.json")).expect("thiếu wb_reference.json: chạy tools/analyze/wb_reference.py")).unwrap();
    let mut worst = (0f64, 0f64, 0f64, 0f64);
    for name in NAMES {
        let img = read_f32(&dir.join(format!("{name}.f32")));
        for ev in EVS {
            let e = estimate_wb(&img, ev).unwrap();
            let r = &reference[name][format!("ev_{ev:?}")];
            let f = |k: &str| r[k].as_f64().unwrap();
            println!("{name} / ev {ev:+.1}: {} điểm ({:.4}), {}, kelvin {:.3} ({:.3}), tint {:.4} ({:.4}), cast {:+.4} ({:+.4})", e.neutral_count, e.neutral_fraction, reason_name(e.reason), e.raw_kelvin, f("raw_kelvin"), e.raw_tint, f("raw_tint"), e.cast_mired, f("cast_mired"));
            assert_eq!(e.neutral_count, r["count"].as_u64().unwrap(), "{name}/{ev}: số điểm trung tính");
            assert_eq!(reason_name(e.reason), r["reason"].as_str().unwrap(), "{name}/{ev}: lý do");
            assert_eq!((e.applied, e.clamped), (r["applied"].as_bool().unwrap(), r["clamped"].as_bool().unwrap()), "{name}/{ev}: applied, clamped");
            let (d_frac, d_raw_k, d_tint, d_cast) = (
                (e.neutral_fraction - f("fraction")).abs(),
                // kelvin so theo mired (kelvin lớn thì sai số tuyệt đối lớn hơn nhưng mired ổn định)
                (1e6 / e.raw_kelvin - 1e6 / f("raw_kelvin")).abs(),
                (e.raw_tint - f("raw_tint")).abs().max((e.tint - f("tint")).abs()),
                (e.cast_mired - f("cast_mired")).abs().max((1e6 / e.kelvin - 1e6 / f("kelvin")).abs()),
            );
            worst = (worst.0.max(d_frac), worst.1.max(d_raw_k), worst.2.max(d_tint), worst.3.max(d_cast));
            assert!(d_frac <= 1e-12, "{name}/{ev}: tỷ lệ điểm {} khác {}", e.neutral_fraction, f("fraction"));
            assert!(d_raw_k <= 1e-6, "{name}/{ev}: mired {} khác {}", 1e6 / e.raw_kelvin, 1e6 / f("raw_kelvin"));
            assert!(d_tint <= 1e-6, "{name}/{ev}: tint {} khác {}", e.raw_tint, f("raw_tint"));
            assert!(d_cast <= 1e-6, "{name}/{ev}: cast_mired {} khác {}", e.cast_mired, f("cast_mired"));
        }
    }
    println!("chênh tối đa so với numpy: tỷ lệ điểm {:.3e}, mired {:.3e}, tint {:.3e}, cast_mired {:.3e}", worst.0, worst.1, worst.2, worst.3);
}
