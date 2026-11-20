# GĐ1d6b — Kết quả: giao diện chọn chủ đề, xem kết quả, xuất và tải

Ngày: 2026-11-16. Spec: docs/superpowers/specs/2026-11-16-edp-gd1d6b-theme-export-design.md (đã duyệt 2026-11-16; mục 3 điểm 6 là quyết định sau spike). Plan: docs/superpowers/plans/2026-11-16-edp-gd1d6b-theme-export.md (đã duyệt 2026-11-16; bảng băm 35 tệp ở `...-manifest.sha256`). Spike: [docs/spikes/S-9-results.md](../spikes/S-9-results.md).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop 4 GB. Rust 1.99.1 `x86_64-pc-windows-gnu`; Node 24; Chrome và Edge bản đã cài. Mã do controller viết và kiểm chứng ở thư mục thử (`E:\tools\probe\gd1d6b`); subagent Haiku 5.5 chép đúng tệp (kiểm băm SHA-256 khớp 7/7 tệp Rust và 28/28 tệp web), chạy lệnh theo plan; controller đọc lại log và `report.json` độc lập. **Hai điểm controller làm trực tiếp ngoài plan** (việc nhỏ): bổ sung kiểm tra cuộn ngang cho màn chọn chủ đề và kết quả cùng Tab thật tới nút Export vào `e2e/d6b.spec.ts` rồi chạy lại toàn bộ e2e (băm tệp trong bảng băm đã cập nhật); đo số warning của `edp-api` (Haiku báo chưa đo được vì log thiếu stderr).

Thư viện mới: **không có** (Rust và npm). Cấu hình mới: `EDP_MAX_PREVIEW_JOBS` (mặc định 2).

## Tiêu chí ra (spec mục 5)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `GET /v1/images/{id}/preview` đúng hợp đồng (JPEG, kích thước, đệm, `base=1`, lỗi, cách ly người dùng) | **PASS** | `cargo test -p edp-api --test previews`: 9 passed (kích thước và tỷ lệ đúng, không phóng to quá proxy, đệm và 304, revision mới đổi khóa và ảnh, `base=1` không cần Recipe còn bản đã lưu thì 409 `NO_RECIPE`, `size` sai 422, người khác 404, chưa đăng nhập 401, ảnh chưa xong 409, Recipe không lớp không cần mô hình) |
| 2 | `GET .../theme-preview/{theme_id}` đúng hợp đồng và không lưu gì | **PASS** | cùng bộ test: 5 chủ đề đều ra JPEG khác nhau; sau đó không có revision nào, không có `thumb.webp`, `revision` của ảnh vẫn 0; chủ đề lạ 404 `THEME_NOT_FOUND`; thiếu mô hình 503; xóa ảnh xóa `cache/`; `EDP_MAX_PREVIEW_JOBS` giới hạn song song và yêu cầu bị hủy không giữ chỗ; mặc định và kiểm tra cấu hình |
| 3 | Số đo tốc độ công bố (spike) | **PASS** | S-9: render CPU đầy đủ Recipe 9285 ms ở 640 px và 37409 ms ở 1280 px (trung vị 30 ca); phân tích chủ đề trên proxy 390 ms; khử nhiễu khoảng 92% thời gian; chủ dự án chốt giữ đầy đủ Recipe, chấp nhận chậm |
| 4 | Số đo độ lệch công bố (spike) | **PASS** | S-9: phân tích trên proxy lệch trung vị 0,02 bậc 8-bit (tối đa 3,44; EV giống hệt 30/30 ca); so với ảnh đầy đủ thật (3 ảnh): 1,64 (640 px) và 1,69 (1280 px) bậc với đầy đủ Recipe; không đặt ngưỡng đạt hay hỏng (Q-009) |
| 5 | Bước ②: 5 thẻ xem trước trên ảnh người dùng, chọn và áp, tiến độ job, sang ③ | **PASS** | e2e (RAW thật, Chrome và Edge): 5 bản xem trước thật cạnh dài đúng 640 px, nhóm radio, Apply khóa đến khi chọn, áp bằng bàn phím, sang ③; Vitest: thẻ chờ có chữ rồi đổi sau 20 giây, lỗi có Thử lại đổi địa chỉ, chọn sẵn chủ đề đang áp và nhãn "Applied", ảnh chưa xong hoặc không có về Thư viện |
| 6 | Xử lý 409 (`RECIPE_HAS_MANUAL_EDITS` có xác nhận và `force`, `AUTO_EDIT_IN_PROGRESS`), lỗi job | **PASS** | Vitest: hộp xác nhận (nút mặc định Hủy; Hủy không gửi lại; Replace gửi lại với `force: true`), thông báo theo mã khi đang auto-edit, job thất bại hiện mã và mở khóa; phần máy chủ đã có test ở d5c. **Chưa có e2e** cho các nhánh lỗi này (cần dựng chỉnh sửa tay hay job hỏng thật) |
| 7 | Bước ③: ảnh lớn, Trước/Sau, chủ đề, version, revision; đổi chủ đề tăng revision | **PASS** | e2e: ảnh lớn thật cạnh dài đúng 1280 px, Trước/Sau (`aria-pressed`, `base=1`), chủ đề "Elegant" và revision hiện; Vitest: thumbnail làm ảnh tạm, chữ chờ, lỗi và Thử lại, chưa có Recipe thì chuyển sang ②; áp chủ đề khác cho ảnh thứ hai trong e2e |
| 8 | Bước ④: tùy chọn đúng quy tắc; xuất một ảnh và nhiều ảnh (ZIP) bằng giao diện, tải về, kiểm tệp; `.cube`; ảnh chưa có Recipe bị loại kèm lý do | **PASS** | Vitest: quy tắc định dạng ↔ không gian màu ↔ chất lượng, kiểm tra giá trị, thân yêu cầu đúng, tiến độ và liên kết tải, xuất một phần, lỗi GPU 503, gói thất bại, danh sách bị loại; e2e: xuất JPEG tải về (200, `image/jpeg`, > 50 KB, đúng đầu `FFD8`); ảnh chưa có chủ đề bị loại kèm "No theme applied yet" và liên kết "Choose theme"; xuất cả hai (TIFF 16-bit, ProPhoto, `.cube`) thành ZIP (`application/zip`, đầu `PK`, có `.tif`, `.cube`, `export_report.json`) |
| 9 | Thanh quy trình bật theo điều kiện; Thư viện có Open, nhãn chủ đề, Export (N) | **PASS** | Vitest và e2e: ②③④ mờ kèm lý do "Open a photo first" hoặc "Apply a theme first", thành liên kết khi đủ điều kiện (mã ảnh được mã hóa trong địa chỉ), Open đúng đích (chưa Recipe sang ②, có Recipe sang ③), Export (N) đúng địa chỉ |
| 10 | i18n: hai tệp cùng khóa, không chữ viết cứng | **PASS** | `npm run check:i18n`: 199 khóa, `en` và `vi` khớp (d6a: 95); e2e: hai màn hình mới ở tiếng Việt |
| 11 | Khả năng tiếp cận: axe 0 serious/critical ở màn hình mới; bàn phím trọn luồng áp chủ đề và xuất; tương phản | **PASS có điều kiện khai báo** | axe 0 `serious` hoặc `critical` ở Chọn chủ đề, Xem kết quả, Xuất, Xuất rỗng (hai trình duyệt); bàn phím: Space chọn radio (sau `focus()` vào radio), **Tab** tới nút Apply theme và Enter, **Tab** từ đầu trang tới nút Export qua các ô tùy chọn và Enter; tương phản không đổi (`check_contrast.cjs`: mọi cặp đạt, `--border-strong` ≥ 3,58:1). **Chưa thử:** trình đọc màn hình thật, Tab tới từng radio (radio được `focus()`), tiếng Việt chỉ axe ở trang xuất rỗng |
| 12 | Chrome và Edge; không thanh cuộn ngang ở 768, 1024, 1280, 1440 px; không yêu cầu mạng ra ngoài, không vi phạm CSP | **PASS** | Playwright `chrome` và `msedge`: 20 passed; bố cục `scrollWidth - clientWidth ≤ 0` ở 4 độ rộng cho Chọn chủ đề, Xem kết quả (có ảnh thật), Xuất (có ảnh) và `/export` rỗng; fixture `guard`: 0 yêu cầu ra nguồn gốc khác, 0 vi phạm CSP, 0 lỗi JavaScript |
| 13 | Hồi quy | **PASS** | 60 binary, **442 passed**, 0 failed (d6a 433 + 9); `edp-api` lib 7, `api` 21, `web` 6 đạt; warning của `edp-api` khi biên dịch lại (có stderr): 0; wasm **1827930 byte** (không đổi), `cargo tree -p edp-wasm` không có `edp-api`, `axum`, `tokio`, `tower`, `tract`, `zip`...; `run_e2e_ingest.ps1` bốn luồng thoát 0: ingest 22/22, auth 24/24, autoedit 22/22, export 23/23; 10 test d6a vẫn đạt trên cả hai trình duyệt; giấy phép: 368 gói Rust bên thứ ba (như d6a), 0 ngoài nhóm thoáng, gói npm chạy thật 11 (MIT, ISC, OFL-1.1), 4 gói dev MPL-2.0 như d6a; log máy chủ 513 dòng: 0 bí mật, 0 đuôi RAW, 0 `RAW_DECODE_LIMIT`; baseline `brd.md`, `srs.md`, `diagrams.md` giống hệt `*-v0.10.md` |
| 14 | Tài liệu | **PASS** | `openapi.yaml` (hai endpoint; **đổi đường dẫn WebSocket dự phòng từ `/preview` sang `/preview/ws`** vì trùng), `ui-ux.md` (2.2, 2.3, 2.4), `deployment.md` (`EDP_MAX_PREVIEW_JOBS`), `architecture.md`, `security-privacy.md` (đệm xem trước), `data-model.md` (`cache/`), `S-9-results.md`, tài liệu này và `GD1d6b-huong-dan-duyet-giao-dien.md` |
| 15 | Duyệt bằng mắt của chủ dự án | **PASS có điều kiện khai báo** | chủ dự án chốt ngày 2026-11-16, nguyên văn: "ổn tốt rồi đấy chứ, tôi muốn chỉnh chi tiết thêm về phần auto edit nhưng để mở sau" (sau hướng dẫn `GD1d6b-huong-dan-duyet-giao-dien.md`). Biên bản chỉ ghi nhận xét chung: không ghi đã xem từng mục (xem trước 5 chủ đề, Trước/Sau, xuất, xuất nhiều ảnh), không nhận xét riêng về thời gian chờ xem trước (9 giây mỗi thẻ, nửa phút ảnh lớn), bản dịch tiếng Việt hay màu; các giá trị đề xuất giữ nguyên. **Việc mở: chủ dự án muốn chỉnh chi tiết thêm phần auto-edit (chưa nêu cụ thể, để sau)** |

## Kết quả đo

- **Rust:** `edp-api --test previews` 9 passed (khoảng 10 giây); toàn workspace 60 binary, 442 passed; wasm 1827930 byte.
- **Web:** `tsc --noEmit` thoát 0; `check:i18n` 199 khóa; **Vitest 82 passed ở 3 lần chạy liên tiếp** (9 tệp test; d6a 48: thêm `d6b.test.tsx` 17, `exportOptions.test.ts` 8, `usePolled.test.tsx` 5, và 4 test mới ở `components.test.tsx`); build: JS 332540 byte (d6a 298827), CSS 16662 byte (d6a 13346), phông 218512 byte.
- **Playwright thật:** **20 passed** (8,7 phút, lần chạy cuối; lần đầu 8,9 phút cũng 20/20), 0 hỏng, 0 flaky. Test quy trình trọn vẹn d6b (RAW thật, 2 ảnh): khoảng 213 đến 216 giây mỗi trình duyệt (gồm tải và nhập ảnh, 5 bản xem trước, áp chủ đề, ảnh lớn, xuất JPEG, áp chủ đề thứ hai, xuất ZIP TIFF 16-bit ProPhoto kèm `.cube`); các test còn lại 0,9 đến 26 giây.
- **Xem trước qua HTTP trong e2e:** 25 yêu cầu `preview` và `theme-preview` trong log, tất cả `200`.
- **Giấy phép, tương phản:** như d6a (không thêm gói, không đổi màu).

## Khai báo giới hạn và điểm lệch

| # | Điểm | Lý do | Ảnh hưởng |
|---|---|---|---|
| 1 | Xem trước chạy **đầy đủ Recipe, kể cả khử nhiễu**: 9,3 s ở 640 px và 37,4 s ở 1280 px (S-9) | chủ dự án chọn "giữ đầy đủ Recipe, chấp nhận chậm" (2026-11-16) | giao diện có trạng thái chờ dài; bỏ khử nhiễu sẽ còn 0,8 s và 3,3 s và gần ảnh cuối hơn (không chọn); đổi sau không cần đổi API |
| 2 | Xem trước chủ đề là xấp xỉ (phân tích trên proxy 1800 px) | spec mục 6 | lệch nhỏ (S-9); giao diện ghi "Preview" |
| 3 | Bộ nhớ đệm xem trước không tính hạn mức, chưa dọn theo tuổi | spec mục 4.2 | có thể đầy ổ nếu rất nhiều ảnh |
| 4 | `EDP_MAX_PREVIEW_JOBS` mặc định 2, kích thước 640 và 1280 px, mặc định xuất JPEG sRGB, bản dịch tiếng Việt cho chuỗi mới là đề xuất của trợ lý | quy tắc 1 | chủ dự án đổi được; chưa hiệu chuẩn |
| 5 | Xuất cần GPU NVIDIA (503 `GPU_UNAVAILABLE` nếu thiếu); xem trước, chọn chủ đề, auto-edit không cần GPU | d5d | |
| 6 | Không HTTPS | chủ dự án chốt chỉ thử trên máy này | như d6a |
| 7 | e2e dùng 1 job giải mã và 2 ảnh RAW cho luồng d6b | bộ nhớ ảo có lúc dưới 4 GB | thời gian lâu hơn |
| 8 | Chưa có e2e cho nhánh lỗi 409 (chỉnh tay, đang áp), job hỏng, GPU hỏng thật; chưa kiểm tải, nhiều người xem trước cùng lúc, hủy yêu cầu khi rời trang trong trình duyệt thật (chỉ test semaphore ở Rust), trình đọc màn hình thật | ngoài phạm vi hoặc cần dựng lỗi thật | |
| 9 | Chưa có Editor, WASM, chủ đề cá nhân, auto-edit hàng loạt, chế độ xuất xấp xỉ, Linear DNG, DNG kèm XMP, tùy chọn xóa GPS | d6c, d6d, hoãn | |
| 10 | Haiku báo chưa đo được số warning của workspace (log chỉ có stdout) | lỗi cách ghi log của lệnh | controller đo lại `edp-api`: 0; số warning của crate khác không đo lại |

## Phát hiện

- **Khử nhiễu non-local means chiếm khoảng 92% thời gian render CPU** (S-9): quyết định chủ yếu bởi bước này chứ không phải kích thước ảnh gốc; và bỏ nó ở xem trước vừa nhanh hơn khoảng 12 lần vừa gần ảnh cuối hơn (3 ảnh).
- **Trùng đường dẫn tài liệu:** `openapi.yaml` và `architecture.md` đã dành `GET /v1/images/{id}/preview` cho WebSocket dự phòng (chưa cài); khi cài endpoint JPEG phát hiện trùng nên WebSocket đổi thành `/preview/ws` (tài liệu kỹ thuật là đề xuất của trợ lý, không phải baseline).
- **ZIP xuất nhiều ảnh nguyên độ phân giải rất lớn:** hai ảnh TIFF 16-bit ProPhoto kèm ảnh nền tạo ZIP lớn hơn khoảng 512 MiB (Node không đổi nổi sang chuỗi); phép kiểm ZIP của e2e quét bộ đệm thay vì chuỗi. Người dùng nên biết kích thước khi chọn TIFF cho nhiều ảnh (giao diện chưa cảnh báo trước kích thước).
- **Máy chủ thử quên tắt chặn build:** tiến trình `edp-api` của lần duyệt d6a còn chạy khóa `edp-api.exe`; hướng dẫn duyệt d6b nhấn mạnh phải dừng máy chủ và xóa dữ liệu thử (plan cũng nêu: build bị `Access is denied` thì dừng và báo).

## Việc còn mở sau GĐ1d6b

**Chỉnh chi tiết phần auto-edit** (chủ dự án nêu 2026-11-16 khi duyệt, chưa nêu cụ thể, "để mở sau": cần brainstorm, spec và plan riêng khi chủ dự án muốn làm); d6c (Editor: xem trước realtime bằng WASM, thanh kéo, Recipe, lịch sử, chỉnh vùng); d6d (HTTPS và đóng gói); cảnh báo kích thước ZIP trước khi xuất; đo lại tốc độ xem trước nếu muốn đổi cách render (bỏ khử nhiễu hoặc GPU); auto-edit hàng loạt, chủ đề cá nhân, giao diện quản trị; d4 hoãn.
