# GĐ1d6c3b — Kết quả: cọ, vùng tự vẽ và tinh chỉnh mặt nạ (Feather, Expand, Invert)

Ngày: 2026-11-19. **Trạng thái: thực thi xong; chủ dự án đã duyệt bằng mắt ngày 2026-11-19 (tiêu chí 16 `PASS_CONDITIONAL`), kèm hai yêu cầu bổ sung mở sau (xem mục "Nhận xét của chủ dự án").** Spec: docs/superpowers/specs/2026-11-19-edp-gd1d6c3b-brush-design.md (đã duyệt 2026-11-19). Plan: docs/superpowers/plans/2026-11-19-edp-gd1d6c3b-brush.md và phụ lục `...-dispose-fix-addendum.md` (đã duyệt 2026-11-19; bảng băm 39 tệp ở `...-manifest.sha256`).

Máy: Windows 11 (10.0.26200), AMD Ryzen 5 5600H, RAM 24GB, NVIDIA RTX 3050 Laptop 4 GB. Node 24; Chrome 157 và Edge 157 bản đã cài. Mã do controller viết và kiểm chứng ở thư mục thử (`E:\tools\probe\gd1d6c3b`, bản chép của dự án sau GĐ1d6c3a); subagent Haiku 5.5 chép đúng tệp (băm SHA-256 khớp 39/39: `crates/` 13, `tools/` 1, `web/` 25), chạy lệnh theo plan; controller đọc lại báo cáo, log và chạy lại kiểm tra độc lập trên dự án (băm 39/39, `tsc`, i18n, Vitest, `report.json` của Playwright, log máy chủ).

Thư viện mới: **không có** (Rust và npm). Cấu hình mới: không. **Engine và shader không đổi.** Không có API, bảng, migration hay tệp mặt nạ mới. Đổi Rust: `edp-core` (`Stroke`, `StrokeMode`, `LayerMask.strokes`, giới hạn, `has_mask_edits`, khóa `layer:<id>`, `needs_ai_masks`, module `mask_resolve`), `edp-wasm::Editor` (`set_source_size`, `layer_mask`, `mask_grid`, đệm theo lớp; `render` giữ nguyên chữ ký), `edp-api` (`preview::masks_for`, `previews.rs`), `edp-auto render`; `edp-engine` và `edp-theme` chỉ thêm `strokes: Vec::new()` vào hai literal `LayerMask`.

## Tiêu chí ra (spec mục 7)

| # | Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|---|
| 1 | `Stroke` và kiểm biên | **PASS** | `cargo test -p edp-core`: **47 passed** (lib), gồm `strokes_roundtrip_default_empty_and_hardness_default`, `strokes_are_validated_against_the_limits` (radius 5…2500, `pts` chẵn và ≥ 2, ≤ 2000 giá trị, mỗi giá trị ≤ 10000, 200 nét, 1000 điểm một nét, đúng 20000 điểm đạt và 20001 vượt), `strokes_are_clamped_and_reported`, `has_mask_edits_needs_ai_and_the_model_gate`; JSON số thực hoặc âm hoặc `mode` lạ bị từ chối; `PUT` kẹp và báo `clamped`, 422 `RECIPE_INVALID` cho cấu trúc sai (test `edp-api`). Schema `recipe.schema.json` cập nhật và đọc được dạng JSON; **không có công cụ kiểm Recipe có nét theo schema** (chỉ các test Rust) |
| 2 | Dựng nét đúng định nghĩa | **PASS** | `cargo test -p edp-core --test brush_reference`: **1 passed**; so với tham chiếu numpy độc lập `tools/mask/brush_reference.py` (viết lại từ định nghĩa, f64) trên 4 ca nét (chấm, đường gấp khúc, Add, Erase, hardness 0, 50, 60, 80, 100, nét chồng, nền khác 0): lệch tối đa Rust so với numpy **3,28e-6** (ngưỡng test 2e-4) |
| 3 | Expand và Feather đúng định nghĩa | **PASS** | cùng test: 4 ca Expand (+40, −40, +25, −25) và 4 ca Feather (20, 40, 60, 100) khớp numpy trong lệch tối đa 3,28e-6; mọi ca đều đổi mặt nạ so với đầu vào; unit test: Expand 0 và ρ < 1 giữ nguyên, Feather 0 giữ nguyên, Feather giữ tổng, giá trị trong [0, 1] |
| 4 | `resolve_layer_masks` | **PASS** | 8 unit test của `mask_resolve` (lưới 1024 theo tỷ lệ, khóa `layer:<id>`, lớp không chỉnh sửa giữ khóa cũ và **bản sao đúng của `base`**, vùng tự vẽ gốc rỗng, lớp tắt không có khóa, tất định, `LAYER_MASK_MISSING`, `invert` để engine); `unedited_layers_keep_the_old_path_bit_for_bit` ở engine (3 backend) |
| 5 | Engine với mặt nạ cuối | **PASS** | `cargo test -p edp-engine --test brush_layers_parity`: **5 passed**; GPU so CPU f64 trên 3 backend native (6 ca × 2 ảnh): ΔE2000 tối đa **0,100581** (nvidia_vulkan), **0,100781** (nvidia_dx12), **0,100580** (warp); lệch 8-bit tối đa **1**; tile (37×23 và 100×7) giống từng bit render nguyên ảnh; `feather` và `expand` không còn bị từ chối, thiếu mặt nạ đã dựng báo `LAYER_MASK_MISSING` (CPU và GPU) |
| 6 | `edp-wasm` | **PASS** | build `wasm32` được; `edp_wasm_bg.wasm` **695085 byte** (d6c3a 655383, +39702 do thêm bộ dựng mặt nạ); `layer_mask`, `mask_grid`, `set_source_size` được e2e dùng (lớp phủ và vẽ). Chưa có `wasm-bindgen-test` (không so từng byte WASM với native) |
| 7 | Xem trước máy chủ và xuất file | **PASS có điều kiện khai báo** | `cargo test -p edp-api --test previews`: **19 passed**, gồm `a_brush_only_recipe_previews_without_the_model_but_an_ai_layer_still_needs_it` (vùng tự vẽ xem trước được khi không có mô hình; lớp AI vẫn 503), `strokes_feather_and_expand_change_the_server_preview`, `put_accepts_valid_strokes_clamps_ranges_and_rejects_structure_errors`; e2e: ảnh Editor (WASM) so ảnh xem trước máy chủ (Rust native) gộp khối 4×4 trung bình **0,709**, p95 2, tối đa 9. **Xuất file chỉ kiểm tải được JPEG hợp lệ (200, `image/jpeg`) từ Recipe có vùng tự vẽ; không so điểm ảnh xuất với Editor; chưa thử xuất Recipe chỉ có vùng tự vẽ khi không có mô hình** (ảnh thử là ảnh có người nên có lớp AI và có mô hình) |
| 8 | Hàm giao diện thuần | **PASS** | `tests/regions.test.ts` **29 passed** (13 mới): thêm, id không trùng, đủ 16 lớp, đích theo id và loại brush, đổi tên, Feather, Expand, Invert, `hasMaskEdits`, thêm nét, chuẩn hóa, giới hạn 200 nét và 20000 điểm, xóa nét, `needsAiMasks`, `pointToPt` (kẹp, hộp đã phóng thu), `sizeToRadius`, `ptDistance` |
| 9 | Thanh phạm vi và bảng vùng | **PASS** | `tests/brush.test.tsx` **30 passed**: New area (tạo `area-1`, chọn, Paint bật), đổi tên (Enter và rời ô, một bước Undo), chỉnh Exposure, Warmth, Opacity như vùng AI, Remove, vùng tự vẽ không khóa khi không có người, đủ 16 lớp tắt nút, mục Mask (Paint, Add, Erase, Size, Hardness, Feather, Expand, Invert, Clear), tiếng Việt; i18n 324 khóa (d6c3a 305: thêm 19) |
| 10 | Vẽ: nét, Undo, dịch ảnh, giới hạn | **PASS** | Vitest: một lần nhấn kéo thả là một nét một bước Undo, tọa độ phần mười nghìn, lọc điểm gần hơn bán kính/4, chấm một điểm, Erase, giữ Space và nút phải/giữa không vẽ, Before tự tắt, con trỏ đúng cỡ, phím `[` `]` `X` `Esc`, cài đặt nhớ ở `localStorage` và không vào Recipe, đủ 200 nét báo giới hạn và Clear một bước Undo; e2e thật (chuột thật): hai nét thêm rồi Undo hai lần, Redo, Space + kéo dịch ảnh không vẽ, nút giữa dịch ảnh, kéo chuột trái vẽ và ảnh đứng yên |
| 11 | Vẽ thật trên RAW thật | **PASS có điều kiện khai báo** | e2e (ảnh có người): vùng tự vẽ +1,5 EV: `changed` 29868, **0,19%** điểm ảnh đổi nằm ngoài vùng vẽ (ngưỡng 10% như d6c3a), độ sáng trong vùng **+38 bậc**; Erase trên Da giảm tỷ lệ phủ của vùng da dưới 90% mức cũ; `Clear strokes` đưa vùng da về như cũ; nét lưu đúng (`mode`, `radius` 300, `hardness` 50, `pts` số nguyên); tải lại trang dựng lại ảnh **giống hệt** (cùng băm). Chỉ một ảnh có người, một nét và một lượng chỉnh |
| 12 | Ảnh không có người | **PASS** | e2e (RAW thứ ba): vùng tự vẽ tạo và vẽ được, **không có yêu cầu `/masks` nào** cho đến khi chọn Skin; Exposure đổi đúng vùng vẽ (`changed` 32057, 0% ngoài vùng, +67,7 bậc); sau đó chọn Skin thì `?force=1` (200), lời nhắn, ba nút AI khóa, vùng tự vẽ vẫn dùng được |
| 13 | Vẽ mượt (ghi số đo) | **PASS** | `sizeSpreadPx` **0** ở mọi phép đo; vẽ một nét: 85 đến 95 lần vẽ trong 2,2 đến 2,8 s (mỗi khung 19 đến 24 ms); kéo Feather: mỗi khung 47 đến 62 ms; kéo Expand: mỗi khung 65 đến 96 ms (không có ngưỡng đặt sẵn; số thay đổi giữa các lần chạy và hai trình duyệt, xem mục Số đo) |
| 14 | Chrome, Edge, axe, mạng, CSP | **PASS** | Playwright `36 passed (31.8m)` (18 mỗi trình duyệt: d6a 7, d6b 3, d6c1 3, d6c2a 1, d6c3a 2, d6c3b 2); `report.json`: expected 36, unexpected 0, flaky 0, skipped 0; axe 0 serious/critical khi Paint bật, vùng tự vẽ được chọn (có lớp cọ) và ở ảnh không có người; không cuộn ngang ở 768, 1024, 1280, 1440 px; fixture mỗi test kiểm 0 yêu cầu mạng ra ngoài, 0 vi phạm CSP, 0 lỗi JavaScript |
| 15 | Test cũ vẫn đạt, đường AI không đổi | **PASS** | `cargo test --workspace -j 2 -- --test-threads=1`: **470 passed, 0 failed** (62 dòng `test result`; dự kiến 470 = 449 + 21 mới); Vitest cũ đạt (210 cũ + 48 mới = 258); e2e cũ đạt; lớp AI không chỉnh sửa dùng đường cũ **giống từng bit** (engine). `cargo test --workspace` chạy **trước** bản sửa giải phóng động cơ (chỉ đổi JavaScript, Rust không đổi: băm 14 tệp Rust giữ nguyên) |
| 16 | Duyệt bằng mắt của chủ dự án | **PASS có điều kiện khai báo** | chủ dự án chạy theo `GD1d6c3b-huong-dan-duyet-co.md` và nhận xét nguyên văn (xem dưới); biên bản không ghi đã xem từng mục |

## Nhận xét của chủ dự án (2026-11-19, nguyên văn)

"khá ổn tuy nhiên tôi muốn là khi bôi vùng nào thì sẽ tự dò bắt mask theo vật thể ở đó, ngoài ra khi phóng to thì không có thao tác nào giúp tôi di chuyển qua lại các vị trí của ảnh, tôi muốn phóng to thì khi đè chuột phải thì sẽ có thể di chuyển qua lại"

Hai yêu cầu bổ sung, **chưa làm** (mở GĐ1d6c3b2): (1) cọ tự bắt biên theo vật thể dưới nét bôi (cọ thông minh); (2) phóng to thì kéo bằng nút chuột phải để dịch ảnh (hiện khi đang vẽ chỉ dịch được bằng Space + kéo hoặc nút chuột giữa, vốn không được hướng dẫn rõ).

## Số đo

- **Rust:** `edp-core` lib 47 passed, `brush_reference` 1 passed (lệch tối đa 3,2782555e-6); `edp-engine brush_layers_parity` 5 passed (3 backend); `edp-api previews` 19 passed (16 cũ và 3 mới); **`cargo test --workspace` 470 passed 0 failed**.
- **Web (độc lập trên dự án):** `tsc` thoát 0; `check:i18n` **324** khóa; **Vitest 258 passed** (18 tệp: d6c3a 210, `regions.test.ts` thêm 13, `brush.test.tsx` 30, `engineDispose.test.ts` 5; Haiku 3 lần, controller chạy lại trên dự án); build: JS **399791** byte (d6c3a 386483), CSS **23503** (22530), WASM **695085** (655383); giấy phép npm chạy thật 11 gói (OFL-1.1 1, ISC 1, MIT 9), 0 ngoài nhóm thoáng; tương phản đạt.
- **Playwright thật** (Chrome và Edge, RAW thật, máy chủ thật, 1 job giải mã): lần chạy cuối **36 passed (31,8 phút)**. Số đo d6c3b (Chrome, Edge): `d6c3b local` và `d6c3b parity` giống hệt giữa hai trình duyệt (tất định): `local` `{"changed":29868,"outsideFractionOfChanged":0.0019,"insideMeanDelta":37.993,"insideFraction":0.0455}`; `parity` mean 0,709, p95 2, max 9; `local-noperson` `{"changed":32057,"outsideFractionOfChanged":0,"insideMeanDelta":67.729,"insideFraction":0.0479}`. Tốc độ (khác nhau từng lần): vẽ nét 88 (Chrome) và 95 (Edge) lần vẽ trong 2,2 và 2,8 s; Feather mỗi khung 52,5 và 49,9 ms; Expand mỗi khung 95,9 và 72,9 ms (ở thư mục thử: Feather 47 đến 62 ms, Expand 65 đến 94,7 ms). `d6c3a parity` 0,725, `d6c2a parity` blocks4 0,711, `d6c1 parity` blocks4 0,704 như cũ. Phát hiện không có người ở d6c3a: 14,1 đến 14,6 s ở lần cuối (24 đến 29 s ở các lần trước: phụ thuộc máy).
- **Log máy chủ** (`server.out` của lần chạy cuối, 1481 dòng): `mat-khau` 0, `argon2` 0, `edp_session=` 0, đuôi RAW 0, `RAW_DECODE_LIMIT` 0, 5xx 0; yêu cầu `/masks`, `/preview`, `theme-preview`: 127 dòng (200 × 123, 304 × 4).

## Lệch so với plan, lỗi và bài học

1. **Lần chạy Playwright đầu (Haiku): 35 passed, 1 failed** (`d6c1.spec.ts`, chỉ Chrome: `.zoom-level` báo 55% thay vì 40% sau Fit). Controller chạy lại riêng và gặp **ba kiểu hỏng khác nhau** của cùng test d6c1 (mức Fit đọc ngay sau khi đổi cỡ cửa sổ; chiều cao ảnh 660 so với 481 đọc ngay sau khi đổi cỡ cửa sổ; và một **lỗi thật**: `attempted to take ownership of Rust value while it was borrowed`). Đo trực tiếp (Playwright, Chrome): Editor khi rảnh yên (0 thay đổi DOM, 0 tác vụ dài, 0 lần vẽ trong 3 giây) và bố cục cập nhật sau khi đổi cỡ cửa sổ trong khoảng 0,5 ms, nên **không phải vòng lặp hay chậm do mã cọ**. Hai kiểu đầu là test đọc kích thước đúng lúc trang còn bận bước trước; kiểu thứ ba là lỗi có từ d6c1: `wasm-bindgen` giữ mượn đối tượng Rust suốt hàm async `render(&self)` nên `free()` trong `dispose` ném lỗi khi rời Editor lúc đang vẽ. **Sửa:** `web/src/editor/engine.tsx`: `wrapEditor`: `dispose` chờ mọi lần render đang chạy xong rồi mới giải phóng, `render` sau `dispose` bị từ chối `ENGINE_DISPOSED` (5 test mới ở `engineDispose.test.ts`); `web/e2e/d6c1.spec.ts`: chờ bố cục ổn định trước khi đọc mức Fit, và phần kiểm "ảnh vừa khung, khung không tràn đáy màn hình" chờ tối đa 10 giây thay vì đọc một lần (vẫn kiểm đúng cùng tính chất). Chạy lại: d6c1 đạt Chrome và Edge ở thư mục thử, rồi toàn bộ 36 test đạt ở dự án.
2. **Haiku bị cắt giữa chừng ở lần chạy lại do lỗi mạng tới máy chủ API** (không phải lỗi mã); controller kiểm trạng thái (băm 39/39, không có `edp-api`, không có tiến trình thừa) rồi cho chạy tiếp từ bước Vitest.
3. **Sai kỳ vọng của controller trong test:** `edp-api` trả 422 (không phải 400) cho `RECIPE_INVALID` (đã sửa test); alpha lớp phủ làm tròn 8-bit (115 thay cho 114,75) nên phép kiểm tổng Invert lệch 0,2% (đã đổi sang dung sai tương đối 1%); `check_licenses.cjs` không chạy được ở thư mục thử (junction `node_modules`), chỉ chạy ở dự án.
4. Test GPU mới của engine dùng khóa tuần tự (`Mutex`) vì nhiều test cùng tạo adapter song song thì có lúc không tìm thấy adapter khớp.

## Giới hạn

1. **Tốc độ chưa có ngưỡng đặt sẵn:** vẽ một nét ở 20 đến 24 ms mỗi khung; kéo Feather khoảng 47 đến 62 ms và Expand khoảng 65 đến 96 ms mỗi khung (Expand dựng lại cả lớp ở lưới 1024 mỗi lần đổi). Nếu chủ dự án thấy giật, cách xử lý (cần quyết định riêng): bản tạm khi kéo dựng ở lưới 256.
2. Mặt nạ AI 256×256 thô (S-7); lưới mặt nạ cuối 1024 nội suy song tuyến tính nên biên cọ ở ảnh xuất nguyên độ phân giải mềm hơn một chút.
3. **Chưa so từng byte mặt nạ giữa WASM và native** (không có `wasm-bindgen-test`); kiểm gián tiếp bằng độ khớp ảnh Editor với ảnh xem trước máy chủ (trung bình 0,709).
4. **Xuất file chỉ kiểm tải được JPEG hợp lệ**, không so điểm ảnh với Editor; chưa xuất Recipe chỉ có vùng tự vẽ khi không có mô hình; chỉ một ảnh có người và một ảnh không có người; một nét, một lượng chỉnh.
5. Công thức Expand và Feather (5% cạnh dài ở toàn thang, đĩa, ba lượt box blur), giới hạn nét (200, 1000, 20000), mặc định Size 3% và Hardness 50, lọc điểm cách `radius / 4`, phím `[` `]` `X` `Esc`, màu hổ phách của vùng tự vẽ, bản dịch tiếng Việt, bước thanh là đề xuất của trợ lý.
6. Recipe phình theo số nét (đến khoảng 120 KB) và mỗi lần lưu là một revision chứa cả Recipe; chưa dọn revision cũ.
7. Cọ cần chuột (chưa bàn phím, cảm ứng, bút áp lực, trình đọc màn hình); chưa Firefox; không HTTPS; schema Recipe chưa có công cụ kiểm Recipe có nét theo schema.
8. Test d6c1 cũ đã được làm chắc hơn (chờ bố cục ổn định); `dispose` của vỏ bọc động cơ đổi hành vi (chờ render xong): tác động có từ d6c1 nay không còn lỗi mượn khi rời Editor lúc đang vẽ.

## Việc còn mở

**Duyệt bằng mắt (tiêu chí 16).** Sau đó: d6c3c (các thanh khác cho lớp: contrast, vibrance, saturation, HSL; mở rộng engine và golden), d6c2b (Color grading, Đường cong), LUT (hoãn), lệnh câu chữ, chủ đề cá nhân, d6d (HTTPS), dọn revision cũ, chỉnh chi tiết auto-edit, WebSocket dự phòng, cảnh báo kích thước ZIP, auto-edit hàng loạt, quản trị, d4 hoãn.

## Tối ưu tốc độ khung tạm khi kéo (2026-12-06, yêu cầu của chủ dự án)

Chủ dự án báo kéo cọ rất giật. Đo trước khi sửa (Playwright thật, Chrome, RAW thật): vẽ một nét 22,5 ms mỗi khung; sau khi sửa **8,2 ms** (độ trễ từ sự kiện chuột đến lần vẽ: **4,3 ms**, p95 7 ms).

Đã sửa (đều nằm trong khung tạm khi đang kéo; khung cuối sau khi thả vẫn đầy đủ chất lượng):

- `crates/edp-wasm/src/editor.rs`: mặt nạ khi kéo dựng ở lưới **256** cạnh dài thay vì 1024 (`mask_dims`); đệm mặt nạ cuối phân biệt theo lưới. Đo chi phí dựng mặt nạ (`crates/edp-core/examples/mask_bench.rs`): nét 100 điểm 3,39 → **0,20 ms**; Feather 60 (100 điểm) 40,0 → **1,92 ms**; Expand 40 (100 điểm) 118,0 → **1,80 ms**; **hiệu ứng halo** (mask Người, feather 37, follow 69) 178,64 → **8,15 ms** (hiệu ứng cũng dựng ở lưới thô khi kéo).
- `crates/edp-core/src/mask_resolve.rs`: nét thường không còn tính bảng khoảng cách `dist` (chỉ cọ thông minh cần) - cùng kết quả, ít việc hơn.
- `crates/edp-wasm/src/editor.rs`: ảnh tạm khi kéo thu nhỏ **1/4** mỗi chiều (thay vì 1/2), nên GPU và chuyển ảnh về canvas ít hơn 4 lần; `image_sizes` trả kích thước bản tạm mới, giao diện không đổi hợp đồng. (**Đổi lại thành 1/2 ngày 2026-12-07** vì ảnh bị mờ khi vẽ, xem mục "Ảnh vẽ tạm 1/2 thay vì 1/4" bên dưới.)
- `web/src/editor/{engine.tsx, EditorWorkspace.tsx}`: `layerMask`/`maskGrid` nhận cờ `fast` để lớp phủ vùng dùng cùng lưới thô với render khi đang kéo (không làm thêm việc đầy đủ trên luồng giao diện).
- `web/src/editor/useRenderLoop.ts`: `withoutDetail` trả ngay khi Recipe không có `"detail"` (bớt một lần parse + stringify mỗi khung).

Số sau khi sửa (cùng phép đo, Chrome): kéo Feather 43,2 ms mỗi khung, kéo Expand 67,9 ms (trước đây 47–62 và 65–96 ms trong lần chạy của d6c3b). Như vậy vẽ cọ đã nhanh rõ rệt còn kéo Feather/Expand gần như không đổi: phần còn lại của hai thao tác này **chưa xác định được nguồn** (chi phí dựng mặt nạ đã xuống dưới 2 ms, nên không phải mặt nạ); cần đo sâu hơn nếu muốn mượt cả hai.

Test: Vitest **850 đạt** (thêm test "đang kéo thanh: lớp phủ và render dựng mặt nạ ở lưới thô"); e2e `d6c3b` chạy lại đạt các bước chức năng còn lại; `sizeSpreadPx` 0 ở mọi phép đo.

## Lớp đã có nét cọ thông minh khi kéo (2026-12-07, chủ dự án báo "cực kì lag")

Chủ dự án báo vẽ nét ở thẻ Regions trên một mask có sẵn (ví dụ vùng Quần áo) **"cực kì lag"**, trong khi vẽ trên vùng mới tạo thì đã đỡ. Nguyên nhân: `Editor::resolved_mask` ép **lưới 1024** cho mọi lớp có ít nhất một nét `snap > 0` (vì nét thông minh cần `Guide`). Recipe thật của chủ dự án có lớp `auto-clothes` 16 nét (13 nét snap 50, 2 nét snap 5, 354 điểm, feather 15) nên mỗi khung kéo phải cắt lại cả lớp ở lưới 1024: đo **61,5 ms** mỗi khung chỉ riêng lớp đó, cộng lớp `area-1` (nét snap 100) và hiệu ứng halo đang bật.

Cách sửa: khung tạm khi kéo coi nét thông minh như **cọ thường** (`snap` = 0, không cần `Guide`), đúng như `BrushLayer` chỉ gắn `snap` lúc thả chuột; khung cuối sau khi thả vẫn cắt theo biên ở lưới 1024.

- `crates/edp-core/src/layers.rs`: `Layer::without_snap()` (bản sao cho khung tạm), test `without_snap_keeps_everything_else_for_the_drag_frame`.
- `crates/edp-wasm/src/editor.rs`: `resolved_mask` dùng `without_snap()` khi `fast`; khóa đệm đã có lưới nên khung thô và khung đầy đủ không lẫn nhau; `effects_cache` xóa khi `set_image` xong.

Số đo (`crates/edp-core/examples/mask_bench.rs`, release): lớp Quần áo thật (16 nét, 354 điểm, feather 15) **61,54 → 7,20 ms** mỗi khung; halo (mask Người, feather 37, follow 69) ở lưới 256 khoảng **9,8–11,3 ms** (ở lưới 1024 khoảng 228 ms).

E2e thật (Playwright, Chrome và Edge, RAW thật, có trace): thêm bước **vẽ nét thứ hai khi lớp đã có nét snap 50** - nét thứ hai 12,1 / 15,7 ms mỗi khung, độ trễ từ sự kiện chuột đến lần vẽ 9,2 / 9,7 ms (p95 18,2 / 14,6), `sizeSpreadPx` 0; kéo Feather 9,3 / 10,0 ms, Expand 10,1 / 10,4 ms mỗi khung (lần đo 2026-12-06 ghi 43,2 và 67,9 ms; khác biệt này chưa quy được cho thay đổi cụ thể nào, ghi nhận nguyên số).

Test: `cargo test -j 1 -p edp-core --lib layers` **17 đạt**, `mask_resolve` **16 đạt**; Vitest **850 đạt**; `tsc --noEmit` sạch; e2e `d6c3b` **2/2** (Chrome + Edge, 7,2 phút). WASM 855713 byte; `web/dist` dựng lại; máy chủ không cần khởi động lại.

### Một lớp phủ thay vì hai (2026-12-07, chủ dự án báo sau khi thấy đã mượt)

Chủ dự án báo khi vẽ mask trong thẻ Regions thấy **hai lớp**: lớp mặt nạ thật (tông màu của vùng, sẽ áp thông số) và **một lớp màu hổ phách nhạt hơn nằm trên**. Lớp thứ hai là canvas `brush-preview-mask` của `BrushLayer`: nó vẽ lại **mọi nét đã có** của lớp bằng màu hổ phách với `mix-blend-mode: screen` (dấu cọ tạm để "giữ preview khi WASM bận" từ bản đầu). Từ 2026-12-06 khung tạm đã dựng mặt nạ ở lưới thô (~7 ms) và `RegionOverlay` cập nhật ngay theo `state.recipe` (reducer `drag` đặt `recipe`), nên canvas đó chỉ còn là lớp phủ trùng.

Đã sửa (chỉ `web/`): `BrushLayer` có prop `strokePreview` (mặc định bật); vùng Regions truyền `strokePreview={false}` nên chỉ còn `RegionOverlay` hiện mặt nạ thật. Dấu cọ tạm vẫn dùng cho công cụ **Remove** (chưa có lớp phủ vùng) và được **xóa khi thả chuột** để `HealOverlay` hiện nét đang chờ, không để nét hổ phách sót lại. Bỏ prop `previewStrokes` và effect vẽ lại nét cũ. E2e `d6c3b` thêm hai khẳng định: `[data-brush-layer] canvas.brush-preview-mask` có **0** phần tử khi Paint bật (trước và sau khi vẽ).

Test: Vitest **850 đạt**; `tsc --noEmit` sạch; `npx vite build` đạt; WASM không đổi (855713 byte); e2e `d6c3b` **2/2** (Chrome + Edge, RAW thật, 6,7 phút, RC 0): nét 2 trên lớp đã có snap **15,2 / 12,5 ms** mỗi khung, `sizeSpreadPx` 0, độ khớp ảnh máy chủ `blocks4` trung bình 0,676. Lượt chạy đầu tiên hỏng ở Edge vì **hộp canvas chưa ổn định** lúc đo: điểm đầu của nét rơi vào giữa đường (x ≈ 0,4875 thay vì 0,30), tức ảnh còn khớp khung sau khi `data-drawn` báo `full` nên điểm chuột quy đổi theo hộp cũ; đã thêm `stableCanvasBox` (đợi hai lần đo cách nhau 120 ms giống nhau) và chờ 60 ms sau khi nhấn chuột. Không phải lỗi sản phẩm; Chrome lượt đó vẫn đạt.

### Ảnh vẽ tạm 1/2 thay vì 1/4 (2026-12-07, chủ dự án báo "vẫn giật lag quá" và "ảnh bị mờ khi vẽ")

Nguyên nhân **mờ**: từ 2026-12-06 khung tạm khi kéo dùng ảnh thu nhỏ **1/4** mỗi chiều. Proxy là 1800 px cạnh dài nhưng Editor vừa khung hiển thị khoảng 890 px, nên bản 450 px bị **kéo lên gấp đôi** trong lúc vẽ (khung cuối sau khi thả vẫn 1800 px nên chỉ thấy mờ khi đang kéo).

Đã sửa (chỉ `edp-wasm` và một dòng trong `useRenderLoop.ts`): `Images` giữ **ảnh đầy đủ và ảnh thu nửa (900 px)** thay cho ảnh 1/4; khung tạm khi kéo render bản nửa. Bản nửa đúng bằng cỡ khung xem lúc vừa khung nên **không còn bị kéo giãn**. Lưới mặt nạ thô khi kéo **giữ 256** (đo lại: lớp Quần áo thật 16 nét/354 điểm, feather 15 ở lưới 512 tốn **25,3 ms** mỗi khung — quá đắt; lưới 256 là **6,0 ms**). Khung cuối sau khi thả không đổi.

Số đo (e2e `d6c3b`, RAW thật; đơn vị ms mỗi khung vẽ; bản 1/2 chạy **hai lượt Chrome và một lượt Edge**, RC 0 cả ba):

| Phép đo | 1/4 (đo 2026-12-07, Chrome/Edge) | **1/2 Chrome lượt 1 / lượt 2** | **1/2 Edge** |
|---|---|---|---|
| Nét đầu (lớp mới) trung vị | 12,1–15,2 | **13,8 / 17,3** | **14,2** |
| Nét 2 (lớp đã có nét snap 50) trung vị | 12,1–15,7 | **14,9 / 20,4** | **16,8** |
| Nét 2 p95 | 14,6–18,2 | 78,5 / 91,9 | 74,4 |
| Độ trễ chuột → khung vẽ (trung vị) | — (không ghi lại) | 6,4 / 8,9 | 7,8 |
| Kéo Feather | — | 11,5 / 10,1 | 9,9 |
| Kéo Expand | — | — / 10,5 | 10,4 |

Như vậy **thời gian mỗi khung tăng nhẹ 1–4 ms** khi tăng gấp đôi độ phân giải ảnh vẽ tạm: phần lớn chi phí là cố định (dựng mặt nạ, React, chép ảnh về canvas), không phải số điểm ảnh. Hai lượt Chrome chênh nhau (13,8 so với 17,3 ms) là do tải máy lúc chạy, không phải do bản 1/2. Đối chứng: khung tạm render ở **kích thước đầy đủ 1800 px** đo **44,6 ms** mỗi khung (22 hình/giây) nên không dùng được; 900 px là điểm cân bằng. **Còn giật cục bộ:** p95 của nét 2 là 74–92 ms (nét đầu chỉ 25–30 ms) — khung dài thỉnh thoảng xuất hiện, nghi do thu gom rác vì mỗi khung cấp một ảnh 2,1 MB từ WASM; chưa xử lý (đề xuất: chép ảnh không qua cấp phát mới, hoặc chỉ render vùng đang thấy).

Đo độ nét (thêm vào `measure()` của `d6c3b.spec.ts`): trung bình |chênh kênh G| giữa hai điểm kề trong vùng giữa của **bitmap vừa vẽ**, gom theo bề rộng bitmap. Bản nửa cho **7,89** (nét 1) / **7,89** (nét 2) ở 900 px (Chrome và Edge giống nhau); kéo Feather/Expand 8,85–9,58. Bản 1/4 cũ chưa đo bằng thước này (thước thêm hôm nay) nên chênh lệch được lý giải bằng tỷ lệ hiển thị (1:1 so với kéo giãn 2 lần), không phải số đo trước/sau.

Test: Vitest **850 đạt**; `tsc --noEmit` sạch; WASM **855488 byte** (855713; bớt một lần thu nửa trong `set_image`); `web/dist` dựng lại (máy chủ thử chỉ cần Ctrl+F5); e2e `d6c3b` **Chrome 2/2 và Edge 1/1** (3,3–3,4 phút mỗi lượt, RC 0), số ở bảng trên; `sizeSpreadPx` 0 và độ khớp ảnh máy chủ `blocks4` trung bình 0,676 ở cả ba lượt.

**Giới hạn:** ở mức phóng **100%** (canvas hiện 1800 px) khung tạm 900 px vẫn bị kéo giãn 2 lần, tức còn mờ khi vừa phóng vừa vẽ; muốn hết phải render đúng vùng đang thấy ở độ phân giải gốc (đề xuất, chưa làm). Lớp phủ vùng khi kéo vẫn ở lưới thô 256 nên **mép màu vùng** mềm hơn khung cuối; không phải ảnh bị mờ.

