# GĐ1d10e — tự đánh giá chân dung và sửa lỗi hiệu ứng: kết quả

Ngày: 2026-11-25. Yêu cầu của chủ dự án: "chủ động thực hiện test, xem xét ảnh so với các photographer chân dung trên internet và đánh giá duyệt ổn hay không, tiếp tục tuần tự, chỉ hỏi khi có vấn đề critical". Đây **không** phải duyệt của chủ dự án: là đánh giá của trợ lý, chủ dự án vẫn là người duyệt cuối (các tiêu chí `PENDING_OWNER` của d10a, d10b, d10d giữ nguyên).

## Phương pháp và giới hạn (đọc trước khi tin kết luận)

- **Tiêu chí lấy từ hướng dẫn công khai (chỉ gửi văn bản tìm kiếm, không gửi ảnh nào ra ngoài):** da giữ kết cấu, không làm mịn quá tay; tông da nhất quán, không ngả cam; Vibrance nhẹ hơn Saturation với da; không cháy vùng sáng; chỉnh nhẹ ("nếu phân vân thì đừng làm"); chú ý tông giữa bị đục. Nguồn: [Digital Camera World](https://www.digitalcameraworld.com/tutorials/portrait-photographers-watch-out-how-to-retouch-skin-so-it-looks-natural-using-frequency-separation), [Fstoppers: lỗi chỉnh chân dung thường gặp](https://fstoppers.com/education/dont-make-these-common-portrait-retouching-mistakes-photoshop-and-lightroom-538615), [Fstoppers: chỉnh màu da trong Lightroom](https://fstoppers.com/education/how-edit-portrait-skin-tones-lightroom-902830), [Fstoppers: color grade tự nhiên](https://fstoppers.com/lightroom/achieving-natural-look-lightroom-color-grading-tips-677287), [DIY Photography: cinematic không làm da cam](https://www.diyphotography.net/?p=312750).
- **Không có tiêu chuẩn số hay ảnh của nhiếp ảnh gia cụ thể để đối chiếu từng điểm ảnh** (kết quả tìm kiếm là bài hướng dẫn, không phải chuẩn của hiệp hội nào, không có mục tiêu màu da bằng số). Đánh giá "so với nhiếp ảnh gia chân dung" ở đây là so với **các nguyên tắc chung họ và người hướng dẫn nêu**, không phải so ảnh với ảnh.
- Người xem ảnh là **mô hình (trợ lý)**, không phải mắt người chuyên nghiệp; chỉ 3 ảnh RAW (2 chân dung một người, 1 ảnh hai người chụp flash trong nhà), chỉ ảnh người châu Á; không chấm theo tông da khác.

## Bộ ảnh đã chạy

`edp-auto` (bản release, RTX 3050) cho 3 RAW × 5 chủ đề = 15 ảnh, 15/15 `ok` (đầu ra `target\review\g1d10e\portrait`); 11 hiệu ứng ở preset hiện tại trên 2 ảnh chân dung (`target\review\g1d10b\portrait_v2`, `arw_v2`).

## Kết quả theo tiêu chí

Số đo từ ảnh xem trước JPEG (`py` + numpy; tỷ lệ cháy = điểm có kênh lớn nhất ≥ 253; bít tối = ≤ 3):

| Ảnh | Chủ đề | Y trung bình | Y p1 | Y p99 | Cháy sáng % | Bít tối % |
|---|---|---|---|---|---|---|
| NEF (flash trong nhà, 2 người) | neutral-muse / elegant / warm-film / dreamy-muse / studio-pro | 81,9 / 61,2 / 78,6 / 92,0 / 83,6 | 28,4 / 10,1 / 29,3 / 36,5 / 26,6 | 253,0 / 245,8 / 251,4 / 253,6 / 253,4 | 4,95 / 2,81 / 3,02 / 5,83 / 5,34 | 0 |
| ARW (ngoài trời) | cùng thứ tự | 125,5 / 105,7 / 117,9 / 139,4 / 129,5 | 33,5 / 13,9 / 33,9 / 41,6 / 31,8 | 234,1 / 212,4 / 213,0 / 251,5 / 240,4 | 0,92 / 0 / 0 / 4,02 / 1,51 | 0 đến 0,03 |
| CR3 (studio, áo trắng) | cùng thứ tự | 124,9 / 110,7 / 116,4 / 132,7 / 123,7 | 25,1 / 7,9 / 26,5 / 32,9 / 23,8 | 245,7 / 218,7 / 219,7 / 252,0 / 239,7 | 1,34 / 0,01 / 0,03 / 2,51 / 1,03 | 0 đến 0,01 |

1. **Tông da tự nhiên, nhất quán giữa năm chủ đề: ĐẠT.** Tỷ lệ R/G của điểm da gần như không đổi giữa các chủ đề trên cùng ảnh (NEF 1,245 đến 1,289; ARW 1,095 đến 1,107; CR3 1,147 đến 1,171); bằng mắt không thấy da ngả cam, đỏ hay xanh ở chủ đề nào.
2. **Kết cấu da được giữ: ĐẠT, nhưng là do hệ thống không làm mịn da** (tàn nhang thấy rõ ở CR3). Hệ thống không có bước làm mịn da; nếu muốn "retouch" kiểu thương mại thì là việc chưa làm.
3. **Không cháy vùng sáng, không bít tối: ĐẠT với cảnh thường.** Áo trắng CR3 còn nếp vải ở mọi chủ đề; cháy sáng 0 đến 2,5% (trừ NEF flash 2,8 đến 5,8%, do ảnh gốc có vùng ren trắng và da dưới đèn flash, đã được GĐ2f xử lý ở mức EV). `dreamy-muse` nâng đen có chủ đích (p1 33 đến 42), đúng phong cách mờ nhạt.
4. **Khác biệt giữa các chủ đề: nhẹ.** `elegant` tối và tương phản hơn (Y trung bình thấp hơn `neutral-muse` 13 đến 20); `dreamy-muse` sáng hơn và nâng đen; `warm-film` phẳng hơn (độ lệch chuẩn Y thấp nhất); `studio-pro` sạch và sáng. Không chủ đề nào có "dấu ấn" mạnh như cách grade cinematic (cam–teal) hay phong cách riêng của một nhiếp ảnh gia: đây là **nền sạch dùng được**, không phải một "look" đặc trưng.
5. **Điểm yếu nhìn thấy:**
   - Ảnh flash trong nhà (NEF) phẳng và nền nâu bẹt: do ánh sáng gốc, chủ đề không cứu được; `elegant` làm tối cả hai khuôn mặt và áo đen mất chi tiết.
   - `warm-film` hơi đục ở tông giữa (đúng loại lỗi bài hướng dẫn cảnh báo): chủ dự án nên xem.
   - Hiệu ứng Blue hour làm da ngả tím hồng khi phủ cả mặt (hiệu ứng sáng tạo, không bảo vệ da); Light rays gần như không thấy trên ảnh nhiều mây; Chromatic aberration ở 40 khá mạnh. Đây là lựa chọn của chủ dự án khi chỉnh, không sửa.

## Lỗi thật tìm được khi xem ảnh bằng mắt (đã sửa)

| # | Lỗi | Nguyên nhân | Sửa | Bằng chứng |
|---|---|---|---|---|
| 1 | **Background blur có viền sáng** quanh tay, tóc, vai (màu da và áo lem sang nền khi mờ) | làm mờ cả ảnh rồi mới trộn theo mặt nạ nên điểm ảnh của người đóng góp vào nền | làm mờ chuẩn hóa theo mặt nạ `blur(ảnh·m) / blur(m)` ở CPU (`reference/spatial.rs`, `NORM_EPS` 1e-6) và GPU (`spatial_gpu.rs`: lượt `premul` mới, `PREMUL`, `MASKFN`; blur 4 kênh, alpha giữ tổng trọng số; compose chia theo alpha) | `edp-engine --lib spatial` 12/12 (có test mới `blur_does_not_bleed_...`: nền sát chủ thể vẫn 0,2 trong 1e-9); `spatial_parity` 3/3 trên 3 backend (nvidia_vulkan, nvidia_dx12, warp): `blur_background` ΔE2000 tối đa 0,126 (noise) và 0,141 (gradient), lệch 8-bit 1, tile giống từng bit; so ảnh trước/sau: viền biến mất; e2e Chrome và Edge: "Background blur chỉ đổi ngoài người" đạt (92,5% điểm đổi nằm ngoài người) |
| 2 | **Halation để lại vệt hồng hình đốm trên áo trắng** | trích vùng sáng ngưỡng 70 trên nếp áo sáng thành đốm, cộng màu đỏ | preset Halation: intensity 50 → 30, radius 30 → 40, threshold 70 → 80 (`web/src/editor/effectsEdit.ts`; test `web/tests/d10b.test.tsx`) | so ảnh: đốm gần như hết; Vitest 84 đạt (d10b, effects, hybrid) |

Hằng số mới (30, 40, 80) là **đề xuất của trợ lý**, chọn bằng mắt trên một ảnh áo trắng (3 phương án thử: 50/70 cũ, 30/80, 35/85 bán kính 45).

## Hồi quy

- `cargo test -p edp-engine --lib spatial`: 12 đạt. `cargo test -p edp-engine --test spatial_parity -- --test-threads=1`: 3 đạt (`all_six` ΔE2000 tối đa 0,318 ≤ 0,35, lệch 8-bit 1, tile giống từng bit, cường độ 0 giống từng bit).
- Playwright thật (Chrome và Edge, RAW thật, `-RawCount 3`) nhóm `d10`: **24/24 đạt** (Rim, Sunlight, Vignette, Grain, vùng Spotlight, axe, tải lại, kéo núm, 5 hiệu ứng không gian, Background blur, Editor GPU khớp xem trước máy chủ CPU gộp khối 4×4).
- **`cargo test --workspace -j 1 --no-fail-fast -- --test-threads=1` (có mô hình thật, RAW thật, GPU): 639 đạt, 0 hỏng, 1 bỏ qua, mã thoát 0.** Tìm được một bài test lỗi thời, không phải lỗi sản phẩm: `crates/edp-api/tests/generate_real.rs` vẫn khẳng định "không còn llama-server sau mỗi yêu cầu" (đúng trước d10d); với mô hình chạy sẵn, mỗi `AppState` mới giữ một `llama-server` riêng (tổng 2 tiến trình, mỗi cái ~3 GB trên GPU 4 GB đang dùng chung với ứng dụng khác) nên bài chậm và treo; đã sửa bằng `stop_resident` sau mỗi yêu cầu. Lần chạy đầu bị dừng ở bài này (lưu `target\review\ws_test_run1.log`).
- wasm 802032 byte (d10b: 775641; tăng do lượt `premul`); `npm run build:wasm` và `npm run build` chạy sạch.

## Kết luận của trợ lý (không thay cho duyệt của chủ dự án)

- **Auto-edit 5 chủ đề: đủ tốt để dùng làm nền chân dung** (da tự nhiên, không cháy, không bít, nhất quán); chưa phải "look" mang dấu ấn. Nếu mục tiêu là sát ảnh nhiếp ảnh gia nổi tiếng thì phải thêm chủ đề có grade rõ (ví dụ cam–teal có bảo vệ da) hoặc làm mịn da có kiểm soát: cần quyết định của chủ dự án, chưa làm.
- **Hiệu ứng:** sau hai bản sửa, không còn lỗi hình ảnh rõ trên hai ảnh chân dung thử. Light rays yếu trên cảnh nhiều mây.
- Việc mở: `warm-film` đục tông giữa; Blue hour ngả tím da (có thể thêm "bảo vệ da" cho hiệu ứng màu phủ rộng); mặt nạ Người 256×256 thô nên viền mờ nền vẫn chỉ ở mức "ổn", chưa sắc như chế độ chân dung của máy ảnh.
