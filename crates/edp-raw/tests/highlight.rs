//! (c2): phục hồi vùng cháy. So băm với rawpy ở chế độ rebuild 3, 5, 7, 9 trên 5 tệp (tiêu chí 3), hệ số chia lại khớp thang đo được của
//! LibRaw (tiêu chí 4), tính chất ảnh ra và metadata. Thiếu mẫu thì test HỎNG.
mod common;
use common::*;
use edp_raw::{decode_file, highlight_gain, DecodeOptions, HighlightMode};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn rebuild(n: u8) -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::rebuild(n).unwrap())
}

fn clip() -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::Clip)
}

/// (khóa tham chiếu, đường dẫn) của 5 tệp mẫu.
fn five() -> Vec<(&'static str, PathBuf)> {
    vec![("nef", sample("nef")), ("arw", sample("arw")), ("cr2", sample("cr2")), ("cr3", sample("cr3")), ("r6", highlight_sample())]
}

#[test]
fn rebuild_matches_the_rawpy_reference_bit_for_bit() {
    let doc = highlight_reference();
    println!("tham chiếu: rawpy {} (LibRaw {}); edp-raw dùng LibRaw {}", doc.rawpy, doc.libraw, edp_raw::libraw_version());
    let mut mismatches = Vec::new();
    for (key, path) in five() {
        let refile = doc.files.iter().find(|f| f.key == key).unwrap_or_else(|| panic!("không có băm tham chiếu cho {key}"));
        for n in [3u8, 5, 7, 9] {
            let t = std::time::Instant::now();
            let d = decode_file(&path, &rebuild(n)).unwrap_or_else(|e| panic!("{key} rebuild{n}: {e}"));
            let secs = t.elapsed().as_secs_f64();
            let mp = d.image.width as f64 * d.image.height as f64 / 1e6;
            println!("{key} rebuild{n}: {secs:.3} s ({:.4} s/MP), {mp:.2} MP", secs / mp);
            assert_eq!((d.image.width, d.image.height), (refile.width, refile.height), "{key}: kích thước khác rawpy");
            let want = &refile.modes[&n.to_string()];
            assert_eq!(d.info.highlight_gain, want.gain, "{key} rebuild{n}: gain khác rawpy");
            let mut h = Sha256::new();
            h.update(bytemuck::cast_slice::<f32, u8>(&d.image.data));
            let got = hex(&h.finalize());
            println!("{key} rebuild{n}: {}", if got == want.sha256 { "giống từng bit" } else { "KHÁC" });
            if got != want.sha256 {
                mismatches.push(format!("{key} rebuild{n}: băm {got} khác {}", want.sha256));
            }
        }
    }
    assert!(mismatches.is_empty(), "băm khác rawpy (spec GĐ1c2 tiêu chí 3: không nới dung sai, báo chủ dự án):\n{}", mismatches.join("\n"));
}

/// Trung vị của (rebuild9 / clip) trên các pixel ở vùng giữa (kênh lớn nhất của clip trong (0,03; 0,6)), lấy mẫu mỗi 7 pixel.
/// Vì ảnh rebuild đã nhân `gain`, trung vị phải bằng 1 nếu thang của LibRaw đúng bằng 1/gain (spec GĐ1c2 mục 3.2).
fn median_ratio(clip_img: &[f32], reb: &[f32]) -> f64 {
    let mut v: Vec<f64> = Vec::new();
    for i in (0..clip_img.len() / 3).step_by(7) {
        let c = &clip_img[i * 3..i * 3 + 3];
        let m = c[0].max(c[1]).max(c[2]);
        if m > 0.03 && m < 0.6 {
            let r = &reb[i * 3..i * 3 + 3];
            for k in 0..3 {
                if c[k] > 0.0 {
                    v.push(r[k] as f64 / c[k] as f64);
                }
            }
        }
    }
    assert!(v.len() > 1000, "quá ít pixel vùng giữa: {}", v.len());
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

#[test]
fn gain_matches_the_measured_libraw_scale_within_1e_3() {
    for (key, path) in five() {
        let c = decode_file(&path, &clip()).unwrap();
        let r = decode_file(&path, &rebuild(9)).unwrap();
        let med = median_ratio(&c.image.data, &r.image.data);
        println!("{key}: gain {} ; trung vị (rebuild9 đã nhân gain / clip) ở vùng giữa = {med:.5}", r.info.highlight_gain);
        assert!((med - 1.0).abs() < 1e-3, "{key}: thang đo được lệch gain quá 1e-3: {med}");
        assert_eq!(highlight_gain(r.info.wb_camera_mul, HighlightMode::rebuild(9).unwrap()), Some(r.info.highlight_gain));
    }
}

#[test]
fn rebuild_on_the_highlight_sample_keeps_values_above_one_and_records_the_mode() {
    let path = highlight_sample();
    let c = decode_file(&path, &clip()).unwrap();
    let r = decode_file(&path, &rebuild(9)).unwrap();
    let n = (c.image.width as usize) * (c.image.height as usize);
    let at_one = c.image.data.chunks_exact(3).filter(|p| p[0].max(p[1]).max(p[2]) >= 0.9999).count();
    let over_one = r.image.data.chunks_exact(3).filter(|p| p[0].max(p[1]).max(p[2]) > 1.0).count();
    let max = r.image.data.iter().cloned().fold(0.0f32, f32::max);
    println!(
        "R6 {} {}: clip chạm 1,0 ở {:.5} pixel; rebuild9 vượt 1,0 ở {:.5} pixel; giá trị lớn nhất {max:.4}; gain {}",
        r.info.make, r.info.model, at_one as f64 / n as f64, over_one as f64 / n as f64, r.info.highlight_gain
    );
    assert!(c.image.data.iter().all(|&v| v <= 1.0));
    assert!(over_one as f64 >= 0.99 * at_one as f64, "mọi pixel bị kẹp phải còn ≥ 1,0 sau phục hồi: {over_one} so với {at_one}");
    assert!(at_one > 0 && max > 1.0, "mẫu vùng cháy phải có pixel vượt 1,0 sau phục hồi");
    assert!(max <= r.info.highlight_gain * (1.0 + 1e-6), "không được vượt trần gain: {max}");
    assert_eq!(r.info.highlight_mode, "rebuild9");
    assert!(r.info.decode_params.contains("highlight=rebuild9"), "{}", r.info.decode_params);
    assert!(r.info.highlight_gain > 1.0);
    assert_eq!(c.info.highlight_mode, "clip");
    assert_eq!(c.info.highlight_gain, 1.0);
}
