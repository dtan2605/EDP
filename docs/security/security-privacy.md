# Bảo mật và riêng tư — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp. Đây là bản phân tích rủi ro và biện pháp đề xuất, **không phải** chứng nhận tuân thủ pháp luật. Các yêu cầu pháp lý (bảo vệ dữ liệu cá nhân) cần được tư vấn pháp lý xác nhận.

## 1. Tài sản cần bảo vệ

| Tài sản | Mức nhạy cảm |
|---|---|
| Ảnh RAW gốc của người dùng | Cao: có thể chứa khuôn mặt, địa điểm (EXIF GPS), ảnh khách hàng của studio |
| Ảnh đã chỉnh, mask, bản xuất | Cao |
| Tài khoản, phiên đăng nhập | Cao |
| Model ONNX, Theme/LUT | Trung bình (tài sản trí tuệ) |
| Khóa ký URL, secret | Cao |

## 2. Mối đe dọa chính (tóm tắt)

| # | Mối đe dọa | Hướng giảm thiểu |
|---|---|---|
| T1 | Tệp tải lên độc hại khai thác lỗi bộ phân tích RAW (LibRaw là mã C/C++) | Decode trong subprocess bị giới hạn (mục 3.2); kiểm tra định dạng; fuzz; cập nhật LibRaw thường xuyên |
| T2 | Truy cập trái phép ảnh người khác (IDOR) | Kiểm tra quyền sở hữu ở mọi endpoint; id không đoán được; test phân quyền |
| T3 | Rò rỉ qua liên kết tải | **GĐ1d5d: không có URL ký hay liên kết dùng chung**; tải bằng cookie phiên (HttpOnly, SameSite=Strict) của chủ gói, người khác 404, tệp hết hạn sau 7 ngày (410); `Cache-Control: private, no-store`; id gói UUID v4 không đoán được |
| T4 | Từ chối dịch vụ bằng tệp rất lớn hoặc nhiều job | Giới hạn kích thước, quota, giới hạn hàng đợi, rate limit |
| T5 | Chiếm phiên | HTTPS bắt buộc, cookie/token an toàn, hết hạn, thu hồi |
| T6 | XSS/CSRF ở giao diện | CSP, escape đầu ra, bảo vệ CSRF nếu dùng cookie |
| T7 | Chuỗi cung ứng (thư viện, model) | Khóa phiên bản, quét lỗ hổng/giấy phép, ghim băm model |
| T8 | Lộ metadata nhạy cảm khi chia sẻ ảnh xuất | Tùy chọn xóa GPS/metadata; mặc định xem mục 4.2 |
| T9 | Dữ liệu còn sót sau khi xóa | Xóa cứng, gồm cache và export; ghi nhận hoàn tất |

## 3. Biện pháp kỹ thuật

### 3.1 Xác thực và phân quyền
- Cơ chế xác thực: tài khoản cục bộ do quản trị tạo (DEC-017). Chưa xác định: vai trò khác ngoài người dùng thường và phạm vi nhìn thấy ảnh (Q-021). Cần có: băm mật khẩu bằng thuật toán chuyên dụng (ví dụ argon2), giới hạn số lần đăng nhập sai, đổi mật khẩu, thu hồi phiên.
- **Đã cài ở GĐ1d5a (2026-11-15, `docs/gd1/GD1d5a-results.md`):** băm argon2id (tham số mặc định của thư viện, chưa hiệu chuẩn), mật khẩu 10 đến 128 ký tự (đề xuất của trợ lý), khóa tạm 5 lần sai trong 15 phút thì khóa 15 phút (FR-002, theo tài khoản, không theo IP), phiên là mã ngẫu nhiên 256 bit trong cookie `edp_session` (`HttpOnly`, `SameSite=Strict`, `Secure` theo `EDP_COOKIE_SECURE`) và chỉ bản băm SHA-256 nằm trong cơ sở dữ liệu, hết hạn sau 8 giờ không hoạt động, thu hồi được; mọi yêu cầu thay đổi dữ liệu bắt buộc tiêu đề `X-EDP-Request: 1`; mọi thất bại đăng nhập trả cùng một lỗi và tốn thời gian băm như nhau; không log mật khẩu, băm hay mã phiên. **Chưa có HTTPS** (chủ dự án chốt chỉ HTTP ở d5a, cấp HTTPS ở d6): cho đến lúc đó chỉ dùng trên localhost, không mở ra mạng. Chưa có pentest.
- Mặc định từ chối: mọi endpoint yêu cầu danh tính; mỗi tài nguyên (`image`, `mask`, `export`) gắn `user_id` và kiểm tra ở lớp truy cập dữ liệu, không chỉ ở tầng route.
- Ma trận quyền chi tiết nằm trong SRS mục 5 (đang để `TBD`).

### 3.1b Xác thực v2 (GĐ1d23, CR-008)

- **Lời mời một lần (FR-046):** chỉ quản trị phát được; mỗi lời mời gắn email, hạn 7 ngày, tối đa 20 lời mời chờ cho một quản trị (Q-029); mã 256 bit chỉ nằm trong liên kết, cơ sở dữ liệu chỉ giữ SHA-256; dùng lại, hết hạn hoặc đã thu hồi đều trả cùng một lỗi `INVITE_INVALID` (không tiết lộ trạng thái). Liên kết dựng từ `EDP_PUBLIC_BASE_URL`, **không** từ tiêu đề `Host`. Không có đăng ký công khai (BR-004). Mã lời mời nằm trong `location.hash` của giao diện nên không lên máy chủ dưới dạng truy vấn và không vào log truy cập.
- **MFA TOTP (FR-047):** TOTP SHA-1, 6 chữ số, bước 30 giây, chấp nhận lệch ±1 bước; bước phải tăng đơn điệu so với `mfa_last_step` nên mã cũ không dùng lại được. Secret mã hóa bằng `EDP_MFA_KEY` (chacha20poly1305) và không bao giờ trả ra ngoài sau bước bật. 10 mã khôi phục dạng `XXXXX-XXXXX` (bỏ ký tự dễ nhầm `0O1I`), mỗi mã dùng một lần, chỉ lưu băm. **Bắt buộc với quản trị** (lần đăng nhập đầu phải bật mới vào được), tùy chọn với người dùng thường (D3). 5 lần nhập sai trong 15 phút thì khóa MFA 15 phút (`MFA_LOCKED`). Quản trị đặt lại MFA của người khác được, **không** tự đặt lại của mình (`CANNOT_RESET_SELF_MFA`). Vé tạm sau bước mật khẩu sống 300 giây, dùng một lần, chỉ lưu băm, và nằm trong `sessionStorage` của trình duyệt (không lên URL).
- **JWT cho client ngoài (FR-048, D2):** HS256, access 15 phút, refresh 30 ngày xoay vòng; refresh token đục, chỉ lưu SHA-256, xoay theo họ — **dùng lại refresh token đã dùng thì thu hồi cả họ** và tăng `token_version` (`TOKEN_REUSED`). Access token mang `ver` so với `user.token_version`; đổi/đặt lại mật khẩu, khóa tài khoản, tắt/đặt lại MFA và thu hồi token đều tăng `token_version` nên mọi access token cũ mất hiệu lực ngay. Giao diện web **vẫn dùng cookie** `edp_session`; JWT chỉ cho client ngoài. Bearer hợp lệ được miễn tiêu đề `X-EDP-Request` (không phải cookie nên không có CSRF); Bearer sai/hết hạn/sai `typ` trả 401 `TOKEN_INVALID`.
- **Cổng giao thông an toàn:** chưa có HTTPS, nên MFA và JWT chỉ bật được khi bind loopback; bind ra mạng trả 503 `AUTH_INSECURE_TRANSPORT` và quản trị không bị ép MFA (spec 12.1). Gỡ khi có HTTPS (d6d).
- **Rate limit (Q-028):** cửa sổ cố định 60 giây trong bộ nhớ, bốn lớp — `auth` 20/phút **theo IP** (đăng nhập, đăng ký, MFA, token, quản trị, lời mời), `write` 50/phút theo người dùng (không đếm `PUT /v1/images/{id}/recipe`, vốn là tự lưu của Editor), `ai` 10/phút, `export` 6/phút. Vượt trần trả 429 kèm `Retry-After`; mỗi khóa/cửa sổ chỉ ghi **một** dòng `rate_limited` vào nhật ký. Bộ đếm mất khi khởi động lại (một tiến trình, khoảng 10 người dùng nội bộ).
- **Nhật ký:** `audit_log` thêm `request_id`, `result` và các action `invite_*`, `mfa_*`, `token_*`, `rate_limited`; **không** ghi IP hay user-agent (Q-032), không ghi mã lời mời, mã khôi phục, OTP, secret, refresh token hay mật khẩu. Thất bại đăng nhập vẫn trả cùng một lỗi và tốn thời gian băm như nhau; đăng nhập hỏng, MFA sai và rate limit đều ghi nhật ký để điều tra.


### 3.2 Xử lý tệp tải lên

**Đã cài ở GĐ1d5b (2026-11-15, `docs/gd1/GD1d5b-results.md`):** truyền dòng vào `tmp/` và dừng ngay khi vượt 200 MiB hoặc hạn mức (điểm 1); lọc đầu tệp họ TIFF và CR3, không tin phần mở rộng (điểm 2; giải mã thật ở job là phép thử cuối); tên lưu ngẫu nhiên 128 bit, tên gốc chỉ trong cơ sở dữ liệu và đã làm sạch (điểm 3); giải mã trong tiến trình con có giới hạn thời gian và bộ nhớ bằng Job Object, đầu ra nằm trong thư mục tạm riêng của job (điểm 4); tiến trình chính không phân tích định dạng RAW (điểm 5); hạn mức dung lượng và xóa cứng khi người dùng xóa; ảnh của người khác trả 404 (DEC-022); tên tệp, đường dẫn và thông tin cá nhân không vào log. **Bổ sung GĐ1d5c (`docs/gd1/GD1d5c-results.md`):** auto-edit và Recipe chỉ chạy trên ảnh của chính người gọi (ảnh người khác trả 404, DEC-022); ảnh không rời máy, mô hình mặt nạ chạy cục bộ và kiểm SHA-256 lúc nạp (NFR-011); Recipe do người dùng gửi qua `PUT` bị kẹp và kiểm schema trước khi ghi; thông điệp lỗi job không chứa đường dẫn hay tên tệp RAW. **Bổ sung GĐ1d5d (`docs/gd1/GD1d5d-results.md`):** xuất chạy trong tiến trình con `edp-auto render` có Job Object (hết giờ 900 giây, bộ nhớ 12 GiB, hủy được, kill cả cây tiến trình); thông điệp lỗi của mục xuất cố định theo mã, không chứa đường dẫn hay tên tệp (đã kiểm: chi tiết lỗi của tiến trình con không lọt ra API); tên tệp trong gói được làm sạch (ký tự cấm thành `_`) và đường dẫn dựng từ id do hệ thống sinh; GPS chỉ ở TIFF (FR-030, do `edp-export`); xóa ảnh xóa mọi gói xuất chứa ảnh đó, kể cả job đang chạy (FR-032); tệp xuất và nhật ký không chứa mật khẩu (log máy chủ 1386 dòng, 0 bí mật, 0 tên RAW). **Chưa có:** sandbox hệ điều hành mạnh hơn Job Object (chặn mạng, quyền ghi ngoài thư mục tạm), kiểm kích thước ảnh giải mã bất thường (điểm 6, ngoài giới hạn bộ nhớ và thời gian), pentest, HTTPS.
1. Kiểm tra kích thước trước khi nhận hết (giới hạn ở reverse proxy và ứng dụng).
2. Kiểm tra magic number/định dạng; không tin phần mở rộng tệp.
3. Lưu tệp bằng tên sinh ngẫu nhiên, không dùng tên người dùng làm đường dẫn (chống path traversal); tên gốc chỉ lưu ở metadata.
4. Decode trong **subprocess riêng** với: giới hạn bộ nhớ, thời gian, không có quyền ghi ngoài thư mục tạm, không có truy cập mạng; ưu tiên sandbox hệ điều hành (seccomp/namespaces trên Linux) nếu có thể.
5. Kết quả decode là dữ liệu nội bộ; tiến trình chính không phân tích định dạng RAW.
6. Từ chối tệp có kích thước ảnh giải mã bất thường (chống bom giải nén).

### 3.3 Vận chuyển và lưu trữ
- TLS bắt buộc cho mọi truy cập (WebGPU cũng đòi hỏi secure context). **Hiện trạng (GĐ1d6a): chưa có HTTPS** (làm ở d6d); chỉ chạy qua `127.0.0.1` trong máy, nơi trình duyệt vẫn coi là bối cảnh an toàn; cookie phiên có cờ `Secure` bằng `EDP_COOKIE_SECURE=true` khi có HTTPS.
- Mã hóa dữ liệu lúc nghỉ ở mức đĩa/volume (mã hóa toàn đĩa của nền tảng); mã hóa ở mức ứng dụng không nằm trong MVP.
- Secret lấy từ kho secret của nền tảng; không để trong mã hoặc image.

### 3.4 Giao diện
- CSP chặt; WASM yêu cầu cho phép biên dịch WASM (chỉ dùng chỉ thị cần thiết, không mở `unsafe-eval` rộng). **GĐ1d6a đã cài** (`crates/edp-api/src/web.rs`): mọi phản hồi của phần giao diện có `Content-Security-Policy: default-src 'self'; img-src 'self' data: blob:; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; font-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`; không có chỉ thị `unsafe-inline` hay `'unsafe-eval'`. **GĐ1d6c1** thêm đúng một từ khóa `'wasm-unsafe-eval'` vào `script-src` để trình duyệt biên dịch `edp-wasm` (Editor); từ khóa này chỉ cho biên dịch WebAssembly, không cho `eval()` hay `new Function()` của JavaScript (test `crates/edp-api/tests/web.rs` kiểm đúng `script-src 'self' 'wasm-unsafe-eval';` và không có `'unsafe-eval'`). Mô-đun WASM do chính `edp-api` phục vụ cùng nguồn gốc (`/assets/*`), không tải từ ngoài; ảnh proxy và mặt nạ chỉ đi từ máy chủ đến trình duyệt của đúng người sở hữu ảnh (`GET .../proxy` và `GET .../masks` kiểm quyền sở hữu như mọi API ảnh). Phông và tệp tĩnh đều tự phục vụ (không CDN, không phông ngoài). Test Playwright kiểm mỗi trang: **không có yêu cầu mạng ra nguồn gốc khác, không vi phạm CSP, không lỗi JavaScript** (NFR-011). Đường dẫn ngoài `/v1`, `/healthz`, `/readyz` luôn trả `index.html` hoặc tệp trong thư mục giao diện, không đọc được tệp ngoài thư mục đó (đã thử đường dẫn `..`); `/v1/*` không khớp trả JSON 404 chứ không trả `index.html`.
- CORS chỉ cho phép nguồn gốc ứng dụng.
- Rate limit trên upload, tạo job, và đăng nhập; **GĐ1d23** đã cài bốn lớp `auth`/`write`/`ai`/`export` theo Q-028 (mục 3.1b).
- **Bộ nhớ đệm xem trước (GĐ1d6b):** ảnh JPEG xem trước (từ proxy, đã chỉnh màu, sRGB, JPEG 85 bằng bộ mã hóa không ghi hãng, model, GPS hay số seri) nằm ở `data/users/<user>/images/<image>/cache/`; cùng quyền truy cập với dữ liệu ảnh (chỉ chủ ảnh, 404 với người khác, cần phiên đăng nhập, `Cache-Control: private`), xóa cùng thư mục ảnh khi xóa ảnh, **không tính hạn mức** và chưa dọn theo tuổi. Hai endpoint xem trước chạy CPU nặng nên giới hạn song song bằng `EDP_MAX_PREVIEW_JOBS`; chưa kiểm tải hay lạm dụng (một người dùng có thể giữ nhiều lõi CPU bằng nhiều yêu cầu xem trước, tối đa số chỗ đã đặt).

### 3.5 Phụ thuộc và model
- Khóa phiên bản (`Cargo.lock`, `package-lock`), quét lỗ hổng/giấy phép định kỳ.
- Model ONNX ghim băm, kiểm tra khi khởi động; không tải model từ nguồn không tin cậy lúc chạy.
- LibRaw, dnglab: tuân thủ điều khoản giấy phép (link động, giữ thông báo bản quyền).

## 4. Riêng tư

### 4.1 Nguyên tắc
- Thu thập tối thiểu: không có phân tích hành vi hay chia sẻ ảnh với bên thứ ba ở MVP. Ảnh người dùng **không** được gửi ra dịch vụ ngoài (không có API AI từ xa trong thiết kế hiện tại).
- Ảnh có khuôn mặt là dữ liệu cá nhân; ảnh của studio có thể là ảnh của khách hàng của họ. Cần xác định rõ ai là bên kiểm soát dữ liệu giữa nhà vận hành và studio.
- Dữ liệu huấn luyện/đánh giá: chỉ dùng ảnh có sự đồng ý rõ ràng (`docs/ml/mask-ai.md` mục 5). Không dùng ảnh người dùng để huấn luyện.

### 4.2 Metadata
- Đã chốt (DEC-019): **giữ GPS** ở DNG và TIFF; **xóa GPS** ở JPEG, PNG, WebP. Người dùng vẫn có tùy chọn đổi cho từng lần xuất.
- Hiển thị cho người dùng thông tin GPS trong ảnh khi tải lên (cảnh báo nhẹ).

### 4.3 Lưu giữ và xóa
- RAW gốc giữ đến khi người dùng tự xóa (DEC-020). Mỗi người chỉ thấy ảnh của mình (DEC-022). Tệp xuất tự xóa sau 7 ngày và hạn mức dung lượng: giả định chờ xác nhận (ASM-009). Nơi lưu sao lưu: chưa quyết định; xem `docs/data/data-model.md` mục 5–6.
- Người dùng xóa ảnh → xóa cứng tệp gốc, dữ liệu dẫn xuất, bản ghi liên quan; sao lưu cũ hết hạn theo vòng đời sao lưu (ghi rõ cho người dùng).
- Có chức năng xóa toàn bộ dữ liệu của một tài khoản.

### 4.4 Pháp lý
- Việt Nam có quy định về bảo vệ dữ liệu cá nhân (ví dụ Nghị định 13/2023/NĐ-CP). Đây là gợi ý để người chịu trách nhiệm tìm hiểu; **chưa** đánh giá mức áp dụng. Cần tư vấn pháp lý nếu phục vụ khách hàng ngoài nội bộ hoặc ở quốc gia khác.
- Nếu dự án có người dùng ngoài Việt Nam, cần xem thêm quy định nơi họ cư trú.

## 5. Nhật ký và giám sát bảo mật

- Ghi log: đăng nhập, tải lên, xóa, xuất, lỗi quyền, đủ để điều tra; không ghi nội dung ảnh, token, secret.
- Nhật ký hoạt động (đăng nhập, tải lên, xuất, xóa; không ghi nội dung ảnh) giữ 90 ngày, chỉ quản trị xem (DEC-029, FR-035). Phiên đăng nhập hết hạn sau 8 giờ không hoạt động (FR-036).
- Khi một người rời nhóm: khóa tài khoản; xóa dữ liệu khi chủ dự án yêu cầu, quản trị không xem nội dung ảnh (DEC-028, FR-037).
- Cảnh báo cho: nhiều lỗi quyền liên tiếp, đột biến upload, tiến trình decode bị kill.

## 6. Ứng phó sự cố (tối thiểu)

1. Phát hiện và ghi nhận (thời điểm, phạm vi).
2. Cô lập (vô hiệu hóa tài khoản, thu hồi khóa, ngắt dịch vụ nếu cần).
3. Đánh giá dữ liệu bị ảnh hưởng.
4. Thông báo người bị ảnh hưởng và cơ quan có thẩm quyền khi pháp luật yêu cầu.
5. Khắc phục và rút kinh nghiệm.

## 7. Kiểm thử bảo mật

Xem `docs/qa/test-plan.md` mục 8. Trước khi mở cho người dùng thật: kiểm tra phân quyền toàn bộ endpoint, fuzz đường decode, thử tải xấu, rà soát cấu hình proxy và CSP.

## 8. Câu hỏi còn mở

Các câu hỏi về xác thực, vai trò, thời hạn lưu, vị trí đặt máy chủ và chính sách xóa được ghi trong SRS (mục Open Questions).
