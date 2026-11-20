//! Test thuần của `edp-auto`: định dạng, không gian màu, tên tệp, va chạm tên (spec GĐ2e mục 3.6 điểm 1).
use edp_auto::*;
use edp_export::{Chroma, ColorSpace, Format};
use std::path::PathBuf;

#[test]
fn default_format_list_is_jpeg_92_444_progressive() {
    let f = parse_formats("jpeg", 92, 90).unwrap();
    assert_eq!(f, vec![Format::Jpeg { quality: 92, chroma: Chroma::C444, progressive: true }]);
    assert_eq!(format_name(&f[0]), "jpeg");
    assert_eq!(extension(&f[0]), "jpg");
}

#[test]
fn several_formats_keep_order_and_qualities() {
    let f = parse_formats("jpeg, webp ,tiff16,png16", 80, 70).unwrap();
    let names: Vec<&str> = f.iter().map(format_name).collect();
    assert_eq!(names, ["jpeg", "webp", "tiff16", "png16"]);
    assert_eq!(f[0], Format::Jpeg { quality: 80, chroma: Chroma::C444, progressive: true });
    assert_eq!(f[1], Format::Webp { quality: 70 });
    let exts: Vec<&str> = f.iter().map(extension).collect();
    assert_eq!(exts, ["jpg", "webp", "tif", "png"]);
    assert_eq!(format_name(&parse_formats("png8", 92, 90).unwrap()[0]), "png8");
}

#[test]
fn bad_format_lists_are_rejected_with_a_reason() {
    for (list, want) in [("", "rỗng"), ("jpeg,,webp", "rỗng"), ("gif", "gif"), ("jpeg,jpeg", "hai lần"), ("png8,png16", ".png"), ("png16,png8", ".png")] {
        let e = parse_formats(list, 92, 90).unwrap_err();
        assert!(e.contains(want), "{list:?}: {e}");
    }
    assert!(parse_formats("jpeg", 0, 90).unwrap_err().contains("--jpeg-quality"));
    assert!(parse_formats("jpeg", 92, 101).unwrap_err().contains("--webp-quality"));
    assert!(parse_formats("jpeg", 1, 100).is_ok());
}

#[test]
fn color_spaces_parse_and_combinations_are_checked() {
    for (s, want) in [("srgb", ColorSpace::Srgb), ("p3", ColorSpace::DisplayP3), ("display-p3", ColorSpace::DisplayP3), ("adobergb", ColorSpace::AdobeRgb), ("prophoto", ColorSpace::ProPhoto), ("rec2020", ColorSpace::Rec2020)] {
        assert_eq!(parse_space(s).unwrap(), want, "{s}");
    }
    assert!(parse_space("xyz").unwrap_err().contains("xyz"));
    let jpeg_webp = parse_formats("jpeg,webp", 92, 90).unwrap();
    let sixteen = parse_formats("tiff16,png16", 92, 90).unwrap();
    assert!(check_combo(&jpeg_webp, ColorSpace::DisplayP3).is_ok());
    assert!(check_combo(&jpeg_webp, ColorSpace::ProPhoto).unwrap_err().contains("jpeg"));
    assert!(check_combo(&sixteen, ColorSpace::ProPhoto).is_ok() && check_combo(&sixteen, ColorSpace::Rec2020).is_ok());
    assert!(check_combo(&parse_formats("png8", 92, 90).unwrap(), ColorSpace::Rec2020).is_err());
    assert!(check_combo(&parse_formats("jpeg,tiff16", 92, 90).unwrap(), ColorSpace::Rec2020).is_err(), "một định dạng không hợp lệ là đủ để từ chối");
}

#[test]
fn stems_output_paths_and_collisions() {
    assert_eq!(stem_of(std::path::Path::new("x/DSC 0995.NEF")), "DSC 0995");
    assert_eq!(output_path(std::path::Path::new("out"), "a b", "neutral-muse", "preview.jpg"), PathBuf::from("out").join("a b.neutral-muse.preview.jpg"));
    let v = [PathBuf::from("a/X.arw"), PathBuf::from("b/x.ARW"), PathBuf::from("c/y.nef"), PathBuf::from("d/Y.cr2")];
    assert_eq!(stem_collisions(&v), vec![1, 3]);
    assert!(stem_collisions(&[PathBuf::from("a/x.arw"), PathBuf::from("a/y.arw")]).is_empty());
}
