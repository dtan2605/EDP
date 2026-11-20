//! Profile ICC của từng đích màu do `moxcms` tạo (spec GĐ1d1b mục 3.5). sRGB đo ngày 2026-11-12: 616 byte, ICC v4.3, mô tả "sRGB IEC61966-2.1".
use crate::ExportError;
use edp_core::OutputSpace;
use moxcms::ColorProfile;

/// Ngày giờ cố định ghi vào tiêu đề ICC (byte 24 đến 35, kiểu `dateTimeNumber`: năm, tháng, ngày, giờ, phút, giây, mỗi số 2 byte big-endian).
/// `moxcms` ghi thời điểm hiện tại, làm tệp xuất khác nhau giữa các lần chạy (phát hiện ở GĐ1d1, Task 3); Profile ID của các profile này bằng 0
/// (không tính MD5; test `profile_id_is_zero_for_every_space` kiểm) nên đổi ngày không làm hỏng chữ ký.
const FIXED_DATE: [u16; 6] = [2026, 11, 12, 0, 0, 0];

/// Profile ICC của đích `space`, đã mã hóa và đặt ngày cố định.
pub(crate) fn icc_for(space: OutputSpace) -> Result<Vec<u8>, ExportError> {
    let profile = match space {
        OutputSpace::Srgb => ColorProfile::new_srgb(),
        OutputSpace::DisplayP3 => ColorProfile::new_display_p3(),
        OutputSpace::AdobeRgb => ColorProfile::new_adobe_rgb(),
        OutputSpace::ProPhoto => ColorProfile::new_pro_photo_rgb(),
        OutputSpace::Rec2020 => ColorProfile::new_bt2020(),
    };
    let mut b = profile.encode().map_err(|e| ExportError::Encode(format!("ICC {}: {e:?}", space.name())))?;
    if b.len() < 128 {
        return Err(ExportError::Encode(format!("ICC {}: tiêu đề ngắn hơn 128 byte", space.name())));
    }
    for (i, v) in FIXED_DATE.iter().enumerate() {
        b[24 + 2 * i..26 + 2 * i].copy_from_slice(&v.to_be_bytes());
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_is_stable_and_well_formed() {
        for space in OutputSpace::ALL {
            let a = icc_for(space).unwrap();
            assert_eq!(a, icc_for(space).unwrap(), "{}", space.name());
            assert_eq!(a.len() as u32, u32::from_be_bytes([a[0], a[1], a[2], a[3]]), "{}: kích thước ghi trong tiêu đề phải bằng độ dài thật", space.name());
            assert_eq!(&a[12..16], b"mntr", "{}", space.name());
            assert_eq!(&a[16..20], b"RGB ", "{}", space.name());
            assert_eq!(&a[20..24], b"XYZ ", "{}", space.name());
            assert_eq!(&a[36..40], b"acsp", "{}", space.name());
        }
    }

    #[test]
    fn creation_date_is_fixed_so_exports_are_reproducible() {
        for space in OutputSpace::ALL {
            let a = icc_for(space).unwrap();
            assert_eq!(&a[24..36], &[0x07, 0xEA, 0, 11, 0, 12, 0, 0, 0, 0, 0, 0], "{}", space.name());
        }
    }

    #[test]
    fn profile_id_is_zero_for_every_space() {
        // Profile ID (byte 84 đến 99) bằng 0: đổi ngày không làm sai chữ ký MD5
        for space in OutputSpace::ALL {
            assert_eq!(&icc_for(space).unwrap()[84..100], &[0u8; 16], "{}", space.name());
        }
    }

    #[test]
    fn profiles_of_different_spaces_differ() {
        let all: Vec<Vec<u8>> = OutputSpace::ALL.iter().map(|s| icc_for(*s).unwrap()).collect();
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i], all[j], "{} và {} cho cùng profile", OutputSpace::ALL[i].name(), OutputSpace::ALL[j].name());
            }
        }
    }
}
