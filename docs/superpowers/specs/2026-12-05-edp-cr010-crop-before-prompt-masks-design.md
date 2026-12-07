# CR-010 — Crop, Before/After và mask theo prompt AI: thiết kế

Ngày: 2026-12-05  
Trạng thái: **DRAFT - NOT APPROVED**  
Nguồn: yêu cầu trực tiếp của chủ dự án ngày 2026-12-05.  
Baseline tham chiếu: v0.15 `APPROVED`; working docs hiện tại v0.16 `DRAFT - NOT APPROVED` của CR-009. Tài liệu này chưa sửa baseline và chưa thêm FR/DEC/Q mới.

## 1. Mục tiêu và phạm vi

CR-010 sửa ba điểm liên quan trong Editor:

1. Cử chỉ Crop phân biệt kéo góc và kéo cạnh. Kéo góc giữ tỷ lệ/khung hình đang chọn; kéo cạnh chuyển sang khung tự do (`Free`). Sau khi người dùng dừng kéo khoảng 2 giây, khung được áp vào ảnh đang xem và phần ngoài khung không còn hiển thị.
2. Ảnh Before dùng cùng hình học Crop với ảnh After, cùng kích thước đầu ra và cùng cách đặt ảnh; không kéo dãn riêng theo chiều ngang.
3. AI xác định vùng chỉnh từ nội dung prompt. AI trước hết dò các mask/lớp hiện có xem có mask phù hợp với prompt hay chưa; nếu chưa có thì tạo một mask/lớp hoàn toàn mới và đặt tên phù hợp với prompt, rồi ghi thông số lên mask/lớp đó. AI không mặc định mọi yêu cầu là chỉnh da.

Không đổi RAW gốc. Không đổi định dạng Recipe ngoài việc dùng các trường `geometry` và `layers[].mask` hiện có, trừ khi kiểm tra code cho thấy cần mở rộng hợp đồng; khi đó phải bổ sung Change Request trong tài liệu trước khi code.

## 2. Tài liệu và mã hiện có phải giữ nhất quán

- Crop/rotate hiện có trong `docs/superpowers/specs/2026-11-26-edp-gd1d22-crop-rotate-design.md`, với `Recipe.geometry` và phép áp geometry sau render.
- Before/After hiện có trong `docs/superpowers/specs/2026-11-16-edp-gd1d6c1-editor-basic-design.md` và phụ lục `docs/superpowers/plans/2026-11-19-edp-gd1d6c2a-before-fix-addendum.md`.
- Vùng và mask hiện có trong các spec GĐ1d6c3a, GĐ1d6c3b, GĐ1d9a, GĐ1d9b và `docs/ml/mask-ai.md`.
- AI đã có phạm vi `whole`, `skin`, `background`, `subject` trong `ai_edit`; CR-010 phải mở rộng/chuẩn hóa ánh xạ theo prompt mà không làm mất các phạm vi và lớp hiện có.

## 3. Quy tắc Crop

### 3.1 Kéo góc

- Khi con trỏ bắt đầu trên một trong tám góc, cử chỉ là `corner-resize`.
- Cử chỉ giữ tỷ lệ của khung đang chọn tại thời điểm bắt đầu kéo. Nếu đang chọn `Free`, tỷ lệ được giữ theo tỷ lệ hiện tại của khung trong suốt cử chỉ; không tự đổi sang tỷ lệ khác.
- Cạnh đối diện là điểm neo; khung vẫn phải nằm trong ảnh đã xoay theo quy tắc `fit_crop` hiện có.

### 3.2 Kéo cạnh

- Khi con trỏ bắt đầu trên một trong bốn cạnh, cử chỉ là `edge-resize`.
- Ngay khi bắt đầu kéo cạnh, khung chuyển sang `Free`; không tiếp tục khóa tỷ lệ đang chọn.
- Chỉ cạnh tương ứng thay đổi; tâm và cạnh đối diện được giữ theo quy tắc hiện tại của Crop.
- Quy tắc giới hạn khung trong ảnh, Escape hoàn tác cử chỉ, Undo/Redo và lịch sử vẫn giữ nguyên.

### 3.3 Áp Crop sau khi dừng

- Mỗi lần kết thúc kéo, bộ hẹn giờ 2 giây được đặt lại. Nếu người dùng kéo tiếp, bộ hẹn giờ cũ bị hủy.
- Sau khoảng 2 giây không có cử chỉ Crop mới, geometry hiện tại được áp vào ảnh đang hiển thị; vùng ngoài khung không được vẽ.
- Ảnh Before và After cùng dùng khung đó. Không được dùng phép kéo dãn để lấp khung.
- Việc áp geometry phải đi qua cùng đường render hiện có của `Recipe.geometry`, không cắt dữ liệu RAW gốc.
- Tự lưu và một bước Undo phải tuân theo quy tắc tự lưu/Undo hiện có của Editor; không tạo thêm revision cho từng khung hình trung gian khi người dùng vẫn đang kéo.

## 4. Quy tắc Before/After sau Crop

- Before là ảnh gốc theo nghĩa chỉnh sửa tone/effect, nhưng giữ `geometry` Crop/rotate hiện tại để so sánh cùng bố cục.
- Canvas/ảnh Before phải có cùng `width`, `height`, `object-fit` và hệ tọa độ hiển thị với After.
- Khi `w/h` của Crop không bằng tỷ lệ ảnh gốc, phần ngoài khung bị loại bỏ ở cả Before và After; không được fit Before theo chiều ngang độc lập.
- Khi đổi Crop, đổi rotate90 hoặc straighten, Before phải render lại với geometry mới.
- Các quy tắc hiện có về nút Before, phím `\\`, tự tắt Before khi chỉnh và nhãn trạng thái vẫn giữ nguyên.

## 5. Chọn mask theo prompt AI

### 5.1 Phân tích mục tiêu và dò mask hiện có

AI phải đọc prompt, xác định một hoặc nhiều mục tiêu ngữ nghĩa và dò các mask/lớp đang có trước khi tạo mới. Việc dò không chỉ so sánh `mask.type`: phải xét tên lớp, mục tiêu vùng và ngữ nghĩa prompt đã được lưu theo lớp nếu hợp đồng hiện tại có trường đó. Phạm vi không được hard-code thành `skin` chỉ vì prompt là yêu cầu chỉnh màu. Các loại vùng hiện có là:

| Ý prompt | Mask/lớp cần dùng |
|---|---|
| Da, mặt, làn da, skin | `skin` |
| Người, nhân vật, chủ thể là người | `subject` |
| Nền, hậu cảnh, background | `background` |
| Tóc, hair | `hair` |
| Quần áo, áo, clothing | `clothes` |
| Không chỉ vùng hoặc nói toàn ảnh | `whole`, không tạo mask vùng |

Các từ trong bảng chỉ giúp xác định mục tiêu vùng; chúng không có nghĩa là luôn tái sử dụng một lớp có cùng `mask.type`. Từ đồng nghĩa phải nằm trong bộ phân tích prompt hiện có hoặc được bổ sung trong plan bằng test, không tự mở rộng danh sách không có căn cứ.

### 5.2 Tái sử dụng hoặc tạo mask/lớp mới

- Nếu dò thấy một mask/lớp hiện có phù hợp cả về mục tiêu và ngữ nghĩa, AI tái sử dụng đúng lớp đó và cập nhật các thông số được prompt yêu cầu.
- Nếu không dò thấy mask/lớp phù hợp, AI phải tạo một mask/lớp mới hoàn toàn cho mục tiêu đó; không gắn thông số vào một lớp gần giống chỉ để tránh tạo mới.
- Mask/lớp mới phải có tên phù hợp với nội dung prompt, đủ để người dùng nhận biết sau này; tên không được luôn là tên loại chung như `Skin` nếu prompt mô tả mục tiêu cụ thể hơn.
- Việc sinh mask mới dùng đường model/mask hiện có nếu đường đó hỗ trợ mục tiêu. Nếu mục tiêu chưa có đường sinh mask tương ứng, phải bổ sung đường sinh mask trong implementation hoặc ghi rõ `PENDING_OWNER`; không âm thầm dùng sai vùng.
- Nếu prompt nói nhiều vùng, mỗi vùng có mask/lớp riêng; từng lớp được dò độc lập, có thể một lớp được tái sử dụng và lớp khác được tạo mới.
- Nếu prompt không chỉ vùng, AI chỉnh `base`/toàn ảnh và không tự sinh mask.
- Nếu không tạo được mask mới cho mục tiêu, hệ thống phải trả trạng thái/lời giải thích rõ ràng và không giả vờ đã áp chỉnh; không xóa mask/lớp cũ.
- Mask sinh từ prompt phải dùng cùng model, cache, `mask_ev` và đường render/verify đang có; không tạo một loại mask riêng chỉ cho AI.
- `ai_verify` phải đo đúng vùng mà prompt đã chọn; cảnh báo thay đổi ngoài vùng phải dùng lớp/mask thực tế được áp.

### 5.3 Không làm thay đổi hành vi ngoài phạm vi

- Prompt toàn ảnh vẫn dùng đường `whole` hiện tại.
- Các thao tác chọn vùng thủ công, cọ, lớp `auto-skin`, `auto-background`, `auto-clothes`, `auto-hair` hiện có vẫn giữ nguyên.
- Không tự sinh mask chỉ vì ảnh có người; chỉ dò/tạo mask khi prompt yêu cầu vùng cần mask.

## 6. Tiêu chí chấp nhận

1. Kéo góc giữ tỷ lệ đang chọn; kéo cạnh chuyển `Free` và cho phép thay đổi tự do.
2. Dừng kéo Crop khoảng 2 giây làm phần ngoài khung biến mất; kéo tiếp trước hạn không áp khung trung gian.
3. Before sau Crop không bị kéo dãn ngang và có cùng kích thước/bố cục Crop với After.
4. Before/After vẫn hoạt động đúng sau rotate90, straighten, Undo, Redo và tải lại Recipe.
5. Prompt được dò với các mask/lớp đang có; nếu phù hợp thì tái sử dụng đúng lớp, nếu không phù hợp thì tạo mask/lớp mới có tên phù hợp với prompt.
6. Prompt nhiều vùng tạo/dò từng mask độc lập; prompt toàn ảnh không tạo mask vùng.
7. Khi mask mới không sinh được, trả lỗi/trạng thái rõ và không lưu chỉnh sai vùng.
8. Test thuần, test API/AI, Vitest, Playwright Chrome và Edge; axe không có lỗi serious/critical ở thẻ Crop và luồng AI vùng.
9. Không gửi ảnh người dùng ra ngoài máy, không đổi baseline v0.15, không commit.

## 7. Điểm cần xác nhận trong quá trình plan

- Cần dùng đúng model/cache hiện có cho từng loại mask; không tự thêm model mới.
- Cần ghi số đo thời gian sinh mask thật khi chạy test; không đặt số kỳ vọng trước nếu chưa có dữ liệu.
- Trạng thái tài liệu sau triển khai vẫn là `DRAFT - NOT APPROVED` cho tới khi chủ dự án duyệt bằng mắt và G5 xử lý thay đổi yêu cầu nếu cần.
