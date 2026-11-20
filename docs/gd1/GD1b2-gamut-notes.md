# GĐ1b2 — Ghi chú gamut mapping (Ottosson, đích sRGB)

Ngày: 2026-11-09. Spec mục 3.8; plan Task 2 và Task 4. Kết quả đầy đủ: [GD1b2-results.md](GD1b2-results.md).

## Nguồn và giấy phép

- Tác giả: Björn Ottosson, "sRGB gamut clipping". URL: https://bottosson.github.io/posts/gamutclipping/ . Ngày đăng 25 tháng 1 năm 2021 (theo mục "Nguồn số liệu mới" của plan; không đối chiếu lại trong Task 8).
- Giấy phép: MIT. Dòng ghi giấy phép nằm trong chú thích đầu tệp `crates/edp-engine/src/reference/gamut.rs`, giữ nguyên nội dung giấy phép.
- Cách đọc nguồn: trang được đọc qua công cụ đọc web, không tải tệp gốc. Mã trên trang bị mất xuống dòng và thụt lề nên được dựng lại bằng tay. Vì vậy mã trong dự án là bản dựng lại và được kiểm bằng test, không phải bản sao nguyên văn.

## Ba điểm lệch so với mã tác giả

1. **Hướng (a, b) luôn là vector đơn vị** (hướng (1, 0) khi chroma bằng 0). Mã tác giả chia cho max(eps, C). Lý do theo plan: với pixel gần xám bị cháy sáng, mã gốc cho độ bão hòa tối đa vô nghĩa. Số đo cụ thể (t = 1e30, đầu ra cỡ 1e89 với rgb = (-0.2, -0.2, -0.2)) do controller đo ở workspace thử `E:\tools\probe\gd1b2` trước khi lập plan và **chưa được chạy lại** trong Task 1 đến 8 (mã gốc của tác giả không còn trong dự án), nên không ghi như số đo của lần thực thi.
2. **Cusp dùng 2 bước Halley** (`CUSP_STEPS = 2`); tác giả dùng 1 bước. Số đo đã chạy (Task 2, Bước 3): sai khác Halley so với chia đôi tối đa 2.489040e-5 trên 875 pixel ngoài gam, tại [0.1, -0.2, 6.0]. Số 6.2e-3 cho 1 bước do controller đo ở workspace thử (đặt `CUSP_STEPS = 1`), **chưa được chạy lại** trong thực thi.
3. **Ngưỡng trong gam 1e-6:** pixel có mọi kênh sRGB tuyến tính trong [-1e-6, 1 + 1e-6] được giữ nguyên, để tránh nhánh khác nhau giữa CPU và GPU do làm tròn. Đầu ra liên tục qua ngưỡng: bước nhảy lớn nhất qua biên gam 3.500000e-5 (test `continuous_across_the_gamut_boundary`, ngưỡng 5e-3).

Ngoài ba điểm trên, ma trận Oklab-sRGB của tác giả lệch ma trận suy ra từ M1 và primaries của dự án tối đa 3.021683e-4 (test `author_srgb_matrix_matches_project_derivation_within_declared_error`, ngưỡng 5e-4). Dự án giữ ma trận của tác giả để gamut mapping tự nhất quán (điểm 5 của bảng khai báo trong plan).

## Cách kiểm độc lập

Các số dưới đây là đầu ra của `cargo test -p edp-engine --lib gamut -- --nocapture --test-threads=1` (Task 2, Bước 3):

- Độ bão hòa tối đa tìm bằng Halley so với tham chiếu chia đôi, quét 720 hue: sai lệch tối đa 8.606850e-5, tại hue 264 độ (ngưỡng 2e-4; test `max_saturation_matches_brute_force_over_all_hues`).
- 875 pixel ngoài gam: sai khác Halley so với chia đôi tối đa 2.489040e-5 (ngưỡng 1e-4; test `halley_agrees_with_bisect_reference`).
- Bước nhảy qua biên gam: 3.500000e-5 (ngưỡng 5e-3).
- Ma trận sRGB sang LMS: lệch 3.021683e-4 (ngưỡng 5e-4).
- Test nghịch đảo Oklab, gồm cả màu ngoài gam: `oklab_roundtrip_including_out_of_gamut` (test có sẵn của dự án).

Tham chiếu chia đôi là bản CPU độc lập với Halley. Kết quả của Task 2 đạt toàn bộ 9 test trong `reference::gamut::tests` (bộ lọc `gamut` còn gồm 2 test có sẵn, tổng 11 đạt).

## Hạn chế

- Chỉ kiểm đích sRGB. Đích khác (Rec.2020, Display P3) chưa được kiểm.
- Công thức `L0` (adaptive L0 = 0,5, alpha = 0,05) dùng chung giữa tham chiếu CPU và mã tác giả. Lỗi ở công thức này không được kiểm chéo.
- Mã tác giả đọc qua công cụ web và được dựng lại; chưa đối chiếu với tệp gốc.
- Các số trên là số kiểm tra và tính chất toán học. Chưa có đánh giá thị giác trên ảnh RAW thật; gói ảnh tổng hợp chờ chủ dự án duyệt (tiêu chí 6, PENDING_OWNER).

## Cập nhật GĐ1b3b

- Shader không còn dùng đa thức cusp và bước Halley. Giao điểm với biên gam được tìm bằng quét 256 bước rồi chia đôi 20 lần, cùng định nghĩa với `clip_bisect` (`GAMUT_SCAN_STEPS`, `GAMUT_BISECT_STEPS` trong `reference/gamut.rs`).
- Lý do: lệch GPU so với CPU tới 46,5 bậc 8-bit ở dải hue 263,5° đến 266,5° (cusp xanh dương sRGB) với màu ngoài gam; quét thô 0,5° của (b2) không thấy lỗi này. Test `gamut_parity` (quét xanh dương 7200 màu) hỏng trước khi sửa (ΔE2000 tối đa 4,98649, lệch 47 bậc) và đạt sau (0,022648, lệch 1 bậc), xem `docs/gd1/GD1b3b-results.md`.
- `clip_halley` và `CUSP_STEPS` còn ở `reference/gamut.rs` chỉ để chẩn đoán, không dùng trong đường chính.
- Golden được sinh lại (304 trên 386 tệp đổi, ΔE2000 tối đa 0,1192, lệch 8-bit tối đa 1 so với golden trước). Chi phí tính của gamut mapping tăng ở pixel ngoài gam; số đo ở `docs/gd1/GD1b3b-results.md`.
- Kết quả đầy đủ và trạng thái: [GD1b3b-results.md](GD1b3b-results.md).
