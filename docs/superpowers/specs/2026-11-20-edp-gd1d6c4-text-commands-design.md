# GĐ1d6c4 — Lệnh câu chữ trong Editor (bộ từ khóa cục bộ)

Ngày: 2026-11-20. Trạng thái: **bản nháp, duyệt theo chỉ dẫn tự chủ của chủ dự án (2026-11-20)**. Dựa trên SRS (v0.10 APPROVED): **UC-007**, **FR-021** (AC-FR-021-01: "da đỏ quá" → giảm bão hòa các dải đỏ và cam trên lớp da; AC-FR-021-02: câu ngoài bộ từ khóa → hiển thị câu mẫu và không đổi Recipe), **FR-022** và **BR-008** (hiển thị mọi thay đổi đề xuất, chỉ áp sau khi xác nhận, cho hoàn tác), **DEC-016** và **NFR-011** (bộ từ khóa cục bộ, không gửi gì ra ngoài), **DEC-009** (tiếng Anh và tiếng Việt), `docs/ux/ui-ux.md` mục 4.1; spec d6c3c (chỉnh màu theo vùng, điều kiện để đạt AC-FR-021-01). Không đổi baseline BRD, SRS, Diagrams.

## 1. Mục tiêu và phạm vi

Người dùng gõ một câu (tiếng Anh hoặc tiếng Việt, có dấu hoặc không dấu) như "da đỏ quá", "nền sáng hơn và ít bão hòa hơn", "make the background brighter", "warmer"; hệ thống diễn giải bằng **bộ từ khóa cục bộ** thành **danh sách thay đổi đề xuất** trên vùng hoặc thanh tương ứng; người dùng xem, sửa từng giá trị, rồi **Apply** (một bước hoàn tác) hoặc Cancel. **Recipe không đổi cho đến khi bấm Apply.**

**Trong phạm vi:** bộ diễn giải thuần TypeScript trong trình duyệt (không máy chủ, không mạng); ô nhập lệnh và bảng đề xuất trong Editor; tài liệu bộ từ khóa; test và e2e.

**Ngoài phạm vi:** mô hình ngôn ngữ hay học máy; giọng nói; lệnh về xuất, chủ đề, lưu; hội thoại nhiều lượt ("thêm nữa"); lệnh trên thanh chưa hỗ trợ theo vùng (`contrast`, `highlights`, `shadows` cho một vùng: câu như vậy bị từ chối kèm giải thích); đổi Recipe, API, engine, schema.

## 2. Ngữ pháp và từ vựng

Chuẩn hóa: chữ thường, bỏ dấu tiếng Việt (Unicode NFD, `đ` → `d`), bỏ dấu câu, gộp khoảng trắng; so khớp **cụm từ** (từ khóa nhiều từ khớp trước). Tách **mệnh đề** ở "và", "and", dấu phẩy, "rồi", "then", "nhưng", "but" (mỗi mệnh đề cho ra tối đa vài thay đổi; vùng ở mệnh đề trước được kế thừa nếu mệnh đề sau không nêu vùng). Một mệnh đề gồm: **vùng** (tùy chọn), **thuộc tính hoặc màu**, **chiều**, **mức độ** (tùy chọn).

**Vùng:** `da`, `skin`, `mặt` → Skin; `nền`, `hậu cảnh`, `background`, `backdrop` → Background; `người`, `chủ thể`, `subject`, `person` → Person; `bầu trời`, `trời`, `sky` → Background (kèm hướng dải Blue); `cả ảnh`, `toàn ảnh`, `ảnh`, `whole photo`, `overall`, `the photo` hoặc không nêu vùng → toàn ảnh (thanh toàn cục) khi thuộc tính có thanh toàn cục.

**Thuộc tính và chiều:** sáng hơn, tăng sáng, `brighter`, `lighten` → Exposure +; tối hơn, `darker` → Exposure −; ấm hơn, `warmer` → Warmth (`temp`) +; lạnh hơn, mát hơn, `cooler` → Warmth −; bão hòa hơn, `more saturated` → Saturation +; ít bão hòa, bớt bão hòa, nhạt hơn, `less saturated`, `desaturate` → Saturation −; rực hơn, sống động hơn, `more vibrant` → Vibrance +; bớt rực → Vibrance −; tương phản hơn, `more contrast` → Contrast + (chỉ toàn ảnh); bớt tương phản, `less contrast` → Contrast −; làm sáng vùng sáng / dịu vùng sáng, `highlights` ±, `shadows` ± (chỉ toàn ảnh).

**Màu (đối với vùng):** đỏ/`red`, cam/`orange`, vàng/`yellow`, xanh lá/`green`, xanh ngọc/`aqua`/`teal`, xanh dương/`blue`, tím/`purple`, hồng/magenta. Dạng "**\<vùng\> \<màu\> quá**" / "**too \<màu\>**" / "**\<vùng\> looks too \<màu\>**" = **giảm bão hòa các dải gần màu đó** (đỏ → Red và Orange; cam → Orange và Red; vàng → Yellow và Orange; xanh lá → Green; xanh ngọc → Aqua; xanh dương → Blue; tím → Purple và Magenta; hồng → Magenta và Red) trên **lớp của vùng** (AC-FR-021-01: "da đỏ quá" → Skin: Red saturation và Orange saturation giảm). Dạng "\<vùng\> \<màu\> hơn" / "more \<màu\>" = tăng bão hòa các dải đó; "bớt \<màu\>" / "less \<màu\>" = giảm. Màu không kèm vùng thì áp cho **toàn ảnh** (HSL toàn cục).

**Mức độ:** "hơi", "một chút", "chút", `slightly`, `a bit`, `a little` = ×0,5; không có = ×1; "nhiều", "rất", "khá nhiều", `much`, `very`, `a lot` = ×2. Hệ số đưa vào bước cơ bản.

**Bước cơ bản (đề xuất của trợ lý, hiệu chuẩn bằng duyệt bằng mắt):** Exposure ±0,3 EV; Warmth ±15; Saturation ±20; Vibrance ±20; mỗi dải HSL: Saturation ∓25; Contrast ±15; Highlights và Shadows ±20. Giá trị mới = giá trị hiện tại + bước × mức độ, **kẹp** vào khoảng của thanh; lệnh lặp lại **cộng dồn có kiểm soát** (mỗi lần một bước, không vượt biên).

**Câu không hiểu:** không đoán; hiện thông báo và **4 đến 6 câu mẫu** (theo ngôn ngữ giao diện; cả hai ngôn ngữ vẫn nhận); Recipe không đổi (AC-FR-021-02). Câu hiểu một phần: đề xuất phần hiểu được và nêu phần không hiểu ("Not understood: …").

Từ vựng đầy đủ (bảng từ đồng nghĩa) được ghi ở `docs/specs/text-commands.md` (tài liệu do trợ lý đề xuất, SRC-004) và là **dữ liệu** của bộ diễn giải (một bảng), để mở rộng không cần đổi mã.

## 3. Giao diện (`web/`)

- **Ô nhập lệnh** đặt ở đầu bảng điều khiển bên phải (trên bộ chọn phạm vi), nhãn "Command", gợi ý chữ mờ có ví dụ ("da đỏ quá", "make the background brighter"); Enter hoặc nút **Interpret** gửi; Esc xóa. Hoạt động ở mọi phạm vi và với Editor WebGPU; không có WebGPU (khóa thanh kéo) thì ô khóa như các thanh.
- **Bảng đề xuất** hiện ngay dưới ô nhập sau khi diễn giải: mỗi dòng là một thay đổi với hộp chọn (mặc định chọn), mô tả ("Skin: Orange saturation"), **giá trị cũ → giá trị mới** và **ô số sửa được**; dòng bị bỏ vì vùng không dùng được (không có người, đủ 16 lớp, thanh chưa hỗ trợ theo vùng) hiện mờ kèm lý do và gợi ý ("draw a new area"); nút **Apply** (đếm số dòng được chọn) và **Cancel**. Câu mẫu hiện khi không hiểu.
- **Apply** ghi các dòng được chọn vào Recipe bằng `setRegionValue` (vùng) hoặc `setControl` (toàn ảnh) trong **một thao tác `edit`** → một bước Undo, tự lưu như mọi chỉnh sửa; bảng đóng; vùng được chọn sau Apply giữ nguyên (không đổi phạm vi đang xem). Cancel hoặc gõ lệnh mới bỏ đề xuất; **Recipe không đổi trước Apply** (AC-FR-022-01); Undo sau Apply đưa Recipe về trước lệnh (AC-FR-022-02).
- Vùng AI phụ thuộc mặt nạ: tải mặt nạ **lười** như khi bấm nút vùng (có chỉ báo "Finding the region…"); ảnh không có người thì Skin, Person bị từ chối với thông báo có sẵn của d6c3a; Background cũng cần người trong mô hình nên cùng quy tắc.
- Văn bản EN và VI (khoảng 20 khóa), `check:i18n`; axe 0 vi phạm nghiêm trọng; phím tắt: không thêm; bàn phím: ô nhập, hộp chọn, ô số, hai nút đều Tab được; thông báo kết quả `role="status"`.
- **Không có yêu cầu mạng nào** khi diễn giải hay áp (kiểm bằng test).

## 4. Kiểm chứng và tiêu chí nghiệm thu

1. **Bộ diễn giải (Vitest thuần, bảng câu có đáp án):** ít nhất **60 câu** (30 tiếng Anh, 30 tiếng Việt, một nửa không dấu) về vùng, thuộc tính, màu, mức độ, phủ định, nhiều mệnh đề; gồm đúng AC-FR-021-01 ("da đỏ quá" → Skin: Red và Orange saturation giảm) và các câu ví dụ của `ui-ux.md` mục 4.1; câu ngoài bộ từ khóa trả về rỗng và câu mẫu (AC-FR-021-02); mức độ ×0,5, ×1, ×2; kẹp biên; cộng dồn; vùng kế thừa giữa các mệnh đề.
2. **Giao diện (Vitest với Editor giả):** diễn giải không đổi Recipe (AC-FR-022-01), Apply ghi đúng đường Recipe trong **một** bước Undo (AC-FR-022-02), sửa giá trị trong bảng trước khi Apply, bỏ chọn một dòng, Cancel, câu không hiểu hiện câu mẫu, vùng không dùng được hiện lý do, **không có `fetch` hay mạng** trong cả luồng.
3. **e2e thật** (Chrome và Edge, RAW thật có người; `run_e2e_web.ps1 -RawCount 3`): gõ "da đỏ quá" → bảng đề xuất đúng dòng, Recipe đã lưu **không đổi** trước Apply; Apply → Recipe có `auto-skin` với `hsl.red.sat` và `hsl.orange.sat` âm, ảnh đổi **chỉ trong vùng Da** (≥ 99% điểm ảnh đổi nằm trong vùng); Undo đưa Recipe về trước lệnh; "nền sáng hơn và ít bão hòa hơn" (hai thay đổi, một bước Undo); "warmer" (toàn ảnh); câu vô nghĩa hiện câu mẫu; Editor khớp xem trước máy chủ (`blocks4` mean ≤ 1, p95 ≤ 3); tải lại trang giữ nguyên; axe 0 serious; 0 yêu cầu mạng ra ngoài; mọi test d6c1 đến d6c3c vẫn đạt.
4. **Hồi quy:** Vitest, `tsc`, i18n, build, giấy phép (không thêm gói), tương phản; Rust không đổi (không chạy lại workspace).
5. **Duyệt bằng mắt của chủ dự án** (câu nào hiểu đúng, câu nào chưa, bước cơ bản có hợp, chữ tiếng Việt).

## 5. Giới hạn và rủi ro (khai báo trước)

- Bộ từ khóa **hữu hạn**: nhiều cách nói tự nhiên sẽ không hiểu (RISK-009 trong SRS); thiết kế an toàn: không đoán, luôn hiện đề xuất để xác nhận.
- Bước cơ bản, bảng từ đồng nghĩa, ánh xạ màu → dải HSL ("đỏ quá" giảm Red và Orange), cách kế thừa vùng giữa mệnh đề là **đề xuất của trợ lý**; chưa kiểm với người dùng thật.
- Chỉ chạy được với các thanh hiện có; `contrast`, `highlights`, `shadows` chỉ ở toàn ảnh (d6c3c2 chưa làm).
- Tiếng Việt không dấu và có dấu đều nhận; viết tắt, lỗi chính tả, thổ ngữ không nhận.
- Không HTTPS; không đổi chính sách riêng tư (không gửi gì ra ngoài).

## 6. Kế hoạch triển khai (tóm tắt; chi tiết ở plan)

Controller viết và kiểm chứng ở thư mục thử `E:\tools\probe\gd1d6c4` (bản chép của thư mục thử d6c3c), Haiku 5.5 chép theo bảng băm và chạy lệnh theo plan, controller kiểm lại độc lập. Thứ tự: (1) `commands/lexicon.ts`, `commands/interpret.ts` + Vitest bảng câu; (2) `CommandBox.tsx`, nối vào `EditorWorkspace`, i18n + Vitest giao diện; (3) e2e + đo; (4) `docs/specs/text-commands.md`, ui-ux, kết quả, hướng dẫn duyệt.
