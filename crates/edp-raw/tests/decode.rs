//! (c): giải mã 4 tệp thật ở chế độ `Clip`, so băm SHA-256 với bản rawpy (tiêu chí 2, 3 của (c); tiêu chí 2 của (c2): hồi quy),
//! thông tin LibRaw, số đo ghi nhận. Các test truyền chế độ vùng cháy rõ ràng, không dựa vào `DecodeOptions::default()`.
mod common;
use common::*;
use edp_raw::{decode_file, decode_params, DecodeOptions, HighlightMode};
use sha2::{Digest, Sha256};
use std::time::Instant;

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn clip() -> DecodeOptions {
    DecodeOptions::default().with_highlight(HighlightMode::Clip)
}

/// Băm hồi quy của CR3 với LibRaw 0.22.3: khác bản rawpy (LibRaw 0.22.2) ở 6 pixel trên 26183520, chênh tối đa 209 trên thang
/// 65535, hộp bao x 1596..1704, y 4621..4952 (đo ngày 2026-11-12, `tools/raw-bridge` so với tệp f32 của CLI). Chủ dự án chấp
/// nhận và yêu cầu ghi khai báo (hội thoại 2026-11-12, spec GĐ1c mục 5 tiêu chí 3). NEF, ARW, CR2 giống rawpy từng bit.
const CR3_EDP_RAW_0_22_3_SHA256: &str = "7c45bcf4048b547f98d92ae15667f9b021cc25d7a09c00f12d3bae89dd3ae4b3";

#[test]
fn libraw_version_is_the_verified_one() {
    let v = edp_raw::libraw_version();
    println!("LibRaw {v}");
    // băm hồi quy của CR3 chỉ đúng với bản này; đổi bản LibRaw thì đo lại và cập nhật
    assert!(v.starts_with("0.22.3"), "phiên bản LibRaw bất ngờ: {v}");
}

#[test]
fn unicode_file_names_open() {
    // bản LibRaw của MSYS2 không bật cờ UNICODEPATHS nhưng libraw_open_wfile vẫn dùng được; kiểm bằng tệp thật có tên Unicode
    let dir = scratch("unicode");
    let src = sample("nef");
    let dst = dir.join("ảnh thử nghiệm 原片 (Phạm).nef");
    std::fs::copy(&src, &dst).unwrap();
    let d = decode_file(&dst, &clip()).expect("tên Unicode phải mở được");
    let refe = reference_for("nef");
    assert_eq!((d.info.width, d.info.height), (refe.width, refe.height));
    let mut h = Sha256::new();
    h.update(bytemuck::cast_slice::<f32, u8>(&d.image.data));
    assert_eq!(hex(&h.finalize()), refe.sha256);
}

#[test]
fn four_samples_decode_and_match_the_rawpy_reference_bit_for_bit() {
    let r = reference();
    println!("tham chiếu: rawpy {} (LibRaw {}); edp-raw dùng LibRaw {}", r.rawpy, r.libraw, edp_raw::libraw_version());
    // hãng và model theo S-1 (docs/spikes/S-1-results.md)
    let expect = [("nef", "Nikon", "Z 30"), ("arw", "Sony", "ILCE-7M4"), ("cr2", "Canon", "EOS 5D Mark II"), ("cr3", "Canon", "EOS RP")];
    let mut mismatches = Vec::new();
    for (ext, make, model) in expect {
        let path = sample(ext);
        let t = Instant::now();
        let d = decode_file(&path, &clip()).unwrap_or_else(|e| panic!(".{ext}: {e}"));
        let secs = t.elapsed().as_secs_f64();
        let mp = (d.info.width as f64 * d.info.height as f64) / 1e6;
        println!(
            ".{ext}: {} {} | {}x{} | {:.2} MP | {:.3} s ({:.4} s/MP) | bão hòa {:.5} | decoder {} | LibRaw {}",
            d.info.make, d.info.model, d.info.width, d.info.height, mp, secs, secs / mp, d.info.saturated_fraction, d.info.decoder, d.info.libraw_version
        );
        assert!(d.info.make.to_lowercase().contains(&make.to_lowercase()), ".{ext}: hãng {:?}", d.info.make);
        assert!(d.info.model.contains(model), ".{ext}: model {:?}", d.info.model);
        assert_eq!(d.info.decode_params, decode_params(HighlightMode::Clip));
        assert_eq!((d.info.highlight_mode.as_str(), d.info.highlight_gain), ("clip", 1.0));
        assert!(d.image.data.iter().all(|&v| v <= 1.0), ".{ext}: chế độ Clip phải kẹp ở 1,0");
        let refe = reference_for(ext);
        assert_eq!((d.image.width, d.image.height), (refe.width, refe.height), ".{ext}: kích thước khác rawpy");
        assert_eq!((d.info.width, d.info.height), (refe.width, refe.height));
        let mut h = Sha256::new();
        h.update(bytemuck::cast_slice::<f32, u8>(&d.image.data));
        let got = hex(&h.finalize());
        // CR3: chủ dự án đã chấp nhận lệch 6 pixel so với rawpy (xem hằng số phía trên); giữ băm hồi quy của edp-raw
        let want = if ext == "cr3" { CR3_EDP_RAW_0_22_3_SHA256 } else { refe.sha256.as_str() };
        if got != want {
            mismatches.push(format!(".{ext}: băm {got} khác {want}"));
        }
    }
    assert!(mismatches.is_empty(), "băm khác (spec mục 5 tiêu chí 3: không nới dung sai, báo chủ dự án):\n{}", mismatches.join("\n"));
}
