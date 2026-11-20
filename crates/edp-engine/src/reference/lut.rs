//! LUT 3D: đọc tệp .cube và nội suy tetrahedral (bản tham chiếu f64).
//! Quy ước (docs/specs/recipe-theme.md mục 6): .cube 3D, miền [0,1], R chạy nhanh nhất, nội suy tetrahedral.

#[derive(Clone, Debug)]
pub struct Lut3D {
    pub size: usize,
    /// Độ dài size^3 * 3; chỉ số ((b * size + g) * size + r) * 3.
    pub data: Vec<f64>,
}

impl Lut3D {
    /// Đọc văn bản .cube. Chỉ hỗ trợ LUT_3D_SIZE và miền mặc định 0..1; mọi thứ khác là lỗi, không đoán.
    pub fn parse_cube(text: &str) -> Result<Lut3D, String> {
        let mut size: Option<usize> = None;
        let mut data: Vec<f64> = Vec::new();
        for (ln, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("TITLE") {
                continue;
            }
            let mut it = line.split_whitespace();
            let first = it.next().unwrap();
            match first {
                "LUT_3D_SIZE" => {
                    let n: usize = it
                        .next()
                        .ok_or_else(|| format!("dòng {}: thiếu giá trị LUT_3D_SIZE", ln + 1))?
                        .parse()
                        .map_err(|_| format!("dòng {}: LUT_3D_SIZE không phải số nguyên", ln + 1))?;
                    if !(2..=256).contains(&n) {
                        return Err(format!("LUT_3D_SIZE {n} ngoài [2, 256]"));
                    }
                    size = Some(n);
                }
                "LUT_1D_SIZE" => return Err("LUT 1D trong .cube chưa được hỗ trợ".into()),
                "DOMAIN_MIN" | "DOMAIN_MAX" => {
                    let want = if first == "DOMAIN_MIN" { 0.0 } else { 1.0 };
                    for _ in 0..3 {
                        let v: f64 = it
                            .next()
                            .ok_or_else(|| format!("dòng {}: thiếu giá trị {first}", ln + 1))?
                            .parse()
                            .map_err(|_| format!("dòng {}: {first} không phải số", ln + 1))?;
                        if (v - want).abs() > 1e-12 {
                            return Err(format!("{first} khác {want} chưa được hỗ trợ"));
                        }
                    }
                }
                _ => {
                    let r: f64 = first.parse().map_err(|_| format!("dòng {}: không hiểu '{}'", ln + 1, first))?;
                    let g: f64 = it.next().ok_or_else(|| format!("dòng {}: thiếu kênh g", ln + 1))?.parse().map_err(|_| format!("dòng {}: g không phải số", ln + 1))?;
                    let b: f64 = it.next().ok_or_else(|| format!("dòng {}: thiếu kênh b", ln + 1))?.parse().map_err(|_| format!("dòng {}: b không phải số", ln + 1))?;
                    data.extend_from_slice(&[r, g, b]);
                }
            }
        }
        let size = size.ok_or("thiếu LUT_3D_SIZE")?;
        if data.len() != size * size * size * 3 {
            return Err(format!("số dòng dữ liệu {} khác kỳ vọng {}", data.len() / 3, size * size * size));
        }
        Ok(Lut3D { size, data })
    }

    /// LUT identity kích thước `size` (R chạy nhanh nhất).
    pub fn identity(size: usize) -> Lut3D {
        let mut data = Vec::with_capacity(size * size * size * 3);
        let s = (size - 1) as f64;
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    data.extend_from_slice(&[r as f64 / s, g as f64 / s, b as f64 / s]);
                }
            }
        }
        Lut3D { size, data }
    }

    /// Văn bản .cube (R chạy nhanh nhất, miền 0..1), 10 chữ số thập phân để khứ hồi gần như chính xác.
    pub fn to_cube_text(&self, title: &str) -> String {
        let mut s = format!("TITLE \"{title}\"
LUT_3D_SIZE {}
DOMAIN_MIN 0.0 0.0 0.0
DOMAIN_MAX 1.0 1.0 1.0
", self.size);
        for p in self.data.chunks(3) {
            s.push_str(&format!("{:.10} {:.10} {:.10}
", p[0], p[1], p[2]));
        }
        s
    }

    fn at(&self, r: usize, g: usize, b: usize) -> [f64; 3] {
        let i = ((b * self.size + g) * self.size + r) * 3;
        [self.data[i], self.data[i + 1], self.data[i + 2]]
    }

    /// Nội suy tetrahedral. Đầu vào được cắt về [0,1].
    pub fn sample_tetra(&self, rgb: [f64; 3]) -> [f64; 3] {
        let n = self.size;
        let mut idx = [0usize; 3];
        let mut f = [0.0f64; 3];
        for c in 0..3 {
            let s = rgb[c].clamp(0.0, 1.0) * (n - 1) as f64;
            idx[c] = (s.floor() as usize).min(n - 2);
            f[c] = s - idx[c] as f64;
        }
        let (r, g, b) = (idx[0], idx[1], idx[2]);
        let c000 = self.at(r, g, b);
        let c100 = self.at(r + 1, g, b);
        let c010 = self.at(r, g + 1, b);
        let c001 = self.at(r, g, b + 1);
        let c110 = self.at(r + 1, g + 1, b);
        let c101 = self.at(r + 1, g, b + 1);
        let c011 = self.at(r, g + 1, b + 1);
        let c111 = self.at(r + 1, g + 1, b + 1);
        let (fr, fg, fb) = (f[0], f[1], f[2]);
        // (c_a, w_a), (c_b, w_b), (c_c, w_c): c000 + wa*(ca-c000?)... viết tường minh từng nhánh
        let mut out = [0.0; 3];
        for ch in 0..3 {
            out[ch] = if fr >= fg {
                if fg >= fb {
                    c000[ch] + fr * (c100[ch] - c000[ch]) + fg * (c110[ch] - c100[ch]) + fb * (c111[ch] - c110[ch])
                } else if fr >= fb {
                    c000[ch] + fr * (c100[ch] - c000[ch]) + fb * (c101[ch] - c100[ch]) + fg * (c111[ch] - c101[ch])
                } else {
                    c000[ch] + fb * (c001[ch] - c000[ch]) + fr * (c101[ch] - c001[ch]) + fg * (c111[ch] - c101[ch])
                }
            } else if fr >= fb {
                c000[ch] + fg * (c010[ch] - c000[ch]) + fr * (c110[ch] - c010[ch]) + fb * (c111[ch] - c110[ch])
            } else if fg >= fb {
                c000[ch] + fg * (c010[ch] - c000[ch]) + fb * (c011[ch] - c010[ch]) + fr * (c111[ch] - c011[ch])
            } else {
                c000[ch] + fb * (c001[ch] - c000[ch]) + fg * (c011[ch] - c001[ch]) + fr * (c111[ch] - c011[ch])
            };
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg(seed: &mut u64) -> f64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*seed >> 11) as f64) / ((1u64 << 53) as f64)
    }

    #[test]
    fn identity_lut_returns_input() {
        let lut = Lut3D::identity(33);
        let mut seed = 1;
        for _ in 0..2000 {
            let p = [lcg(&mut seed), lcg(&mut seed), lcg(&mut seed)];
            let o = lut.sample_tetra(p);
            for c in 0..3 {
                assert!((o[c] - p[c]).abs() < 1e-12, "{p:?} -> {o:?}");
            }
        }
    }

    #[test]
    fn exact_for_affine_lut_in_every_tetrahedron() {
        // Hàm affine: tetrahedral phải chính xác (trilinear cũng vậy); thử nhiều điểm để phủ cả 6 tứ diện.
        let size = 9;
        let mut lut = Lut3D::identity(size);
        let f = |p: [f64; 3]| [0.2 + 0.5 * p[0] - 0.1 * p[1] + 0.3 * p[2], 0.1 * p[0] + 0.8 * p[1], 0.9 - 0.4 * p[2] + 0.05 * p[0]];
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    let s = (size - 1) as f64;
                    let o = f([r as f64 / s, g as f64 / s, b as f64 / s]);
                    let i = ((b * size + g) * size + r) * 3;
                    lut.data[i..i + 3].copy_from_slice(&o);
                }
            }
        }
        let mut seed = 7;
        for _ in 0..5000 {
            let p = [lcg(&mut seed), lcg(&mut seed), lcg(&mut seed)];
            let (o, e) = (lut.sample_tetra(p), f(p));
            for c in 0..3 {
                assert!((o[c] - e[c]).abs() < 1e-12, "{p:?}: {o:?} vs {e:?}");
            }
        }
    }

    #[test]
    fn continuous_across_tetrahedron_boundaries() {
        // LUT phi tuyến: kiểm tra liên tục khi dịch một đoạn rất nhỏ qua các mặt fr=fg, fg=fb, fr=fb.
        let size = 5;
        let mut lut = Lut3D::identity(size);
        for (i, v) in lut.data.iter_mut().enumerate() {
            *v = ((i as f64 * 0.37).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        }
        let eps = 1e-9;
        for base in [[0.3, 0.3, 0.3], [0.41, 0.41, 0.2], [0.2, 0.55, 0.55], [0.6, 0.2, 0.6], [0.35, 0.35, 0.35]] {
            let a = lut.sample_tetra(base);
            for d in [[eps, 0.0, 0.0], [0.0, eps, 0.0], [0.0, 0.0, eps], [-eps, 0.0, 0.0]] {
                let p = [base[0] + d[0], base[1] + d[1], base[2] + d[2]];
                let b = lut.sample_tetra(p);
                for c in 0..3 {
                    assert!((a[c] - b[c]).abs() < 1e-6, "gián đoạn tại {base:?}");
                }
            }
        }
    }

    #[test]
    fn cube_text_roundtrip_is_near_exact() {
        let mut lut = Lut3D::identity(5);
        for (i, v) in lut.data.iter_mut().enumerate() {
            *v = ((i as f64 * 0.77).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        }
        let back = Lut3D::parse_cube(&lut.to_cube_text("t")).unwrap();
        assert_eq!(back.size, 5);
        for (a, b) in lut.data.iter().zip(back.data.iter()) {
            assert!((a - b).abs() < 1e-9);
        }
    }

    #[test]
    fn corners_are_exact_and_input_is_clamped() {
        let lut = Lut3D::identity(33);
        assert_eq!(lut.sample_tetra([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
        assert_eq!(lut.sample_tetra([1.0, 1.0, 1.0]), [1.0, 1.0, 1.0]);
        let o = lut.sample_tetra([2.0, -1.0, 0.5]);
        assert!((o[0] - 1.0).abs() < 1e-12 && o[1].abs() < 1e-12 && (o[2] - 0.5).abs() < 1e-12);
    }

    #[test]
    fn parse_cube_roundtrip_and_errors() {
        let id = Lut3D::identity(3);
        let mut text = String::from("TITLE \"t\"\n# nhận xét\nLUT_3D_SIZE 3\nDOMAIN_MIN 0.0 0.0 0.0\nDOMAIN_MAX 1.0 1.0 1.0\n");
        for p in id.data.chunks(3) {
            text.push_str(&format!("{:.6} {:.6} {:.6}\n", p[0], p[1], p[2]));
        }
        let parsed = Lut3D::parse_cube(&text).unwrap();
        assert_eq!(parsed.size, 3);
        for (a, b) in parsed.data.iter().zip(id.data.iter()) {
            assert!((a - b).abs() < 1e-6);
        }
        assert!(Lut3D::parse_cube("LUT_3D_SIZE 2\n0 0 0\n").is_err()); // thiếu dòng
        assert!(Lut3D::parse_cube("LUT_1D_SIZE 4\n").is_err());
        assert!(Lut3D::parse_cube("DOMAIN_MAX 2 2 2\nLUT_3D_SIZE 2\n").is_err());
        assert!(Lut3D::parse_cube("0 0 0\n").is_err()); // thiếu size
    }

    #[test]
    fn parses_the_s3_spike_cube_fixtures() {
        // Tệp thử do spike S-3 sinh ra (33^3), đã được Affinity 3.3.3 áp đúng; chép vào tests/fixtures.
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let id = Lut3D::parse_cube(&std::fs::read_to_string(base.join("identity_33.cube")).unwrap()).unwrap();
        assert_eq!(id.size, 33);
        let warm = Lut3D::parse_cube(&std::fs::read_to_string(base.join("warm_33.cube")).unwrap()).unwrap();
        assert_eq!(warm.size, 33);
        // warm_lut của spike: R nhân 1.06 (kẹp 1), B nhân 0.94. Kiểm tra tại điểm giữa.
        let o = warm.sample_tetra([0.5, 0.5, 0.5]);
        assert!((o[0] - 0.53).abs() < 1e-5 && (o[1] - 0.5).abs() < 1e-5 && (o[2] - 0.47).abs() < 1e-5, "{o:?}");
        let o = id.sample_tetra([0.3, 0.6, 0.9]);
        assert!((o[0] - 0.3).abs() < 1e-5 && (o[1] - 0.6).abs() < 1e-5 && (o[2] - 0.9).abs() < 1e-5, "{o:?}");
    }
}
