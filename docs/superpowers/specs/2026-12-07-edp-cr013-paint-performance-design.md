# CR-013 — Tối ưu hiệu năng Paint trong tab Regions

> Trạng thái: `DRAFT - NOT APPROVED`. Đây là working document; chưa phải baseline đã duyệt. Không sửa baseline v0.15 và không commit.

## 1. Mục tiêu

Giảm cảm giác giật khi người dùng vẽ mask bằng Paint trong tab Regions, đặc biệt trên ảnh có độ phân giải lớn hoặc có nhiều lớp vùng/hiệu ứng đang hoạt động.

Trong lúc kéo, preview được phép dùng biểu diễn thô hơn để phản hồi mượt, nhưng vẫn phải đủ nét để người dùng nhận biết vùng cọ và đường biên chính. Khi thả chuột, hệ thống phải dựng lại mask đầy đủ để kết quả cuối không thay đổi chất lượng.

## 2. Bối cảnh và vấn đề

Pipeline hiện tại đã dùng ảnh tạm và lưới mask 256 khi kéo, đồng thời cache mask hiệu ứng. Tuy nhiên mỗi thay đổi của stroke vẫn có thể đi qua React state, serialize Recipe và vòng render WASM. Các pointer event liên tiếp có thể tạo nhiều yêu cầu render trong khi một yêu cầu trước đó chưa hoàn tất.

Các điểm cần kiểm tra trong CR-013:

- `web/src/editor/BrushLayer.tsx`: tần suất phát stroke khi pointer move;
- `web/src/editor/EditorWorkspace.tsx`: cập nhật Recipe trong lúc vẽ;
- `web/src/editor/useRenderLoop.ts`: gom yêu cầu, bỏ kết quả cũ và serialize Recipe;
- `crates/edp-wasm/src/editor.rs`: dựng mask tạm, cọ thường, cọ thông minh và render;
- `crates/edp-core/src/mask_resolve.rs`: chi phí dựng mask theo lưới và cache.

## 3. Phạm vi

### 3.1 Trong phạm vi

- Gom pointer event theo nhịp render của trình duyệt.
- Giảm số lần cập nhật Recipe React trong một stroke.
- Bỏ qua công việc trung gian đã lỗi thời khi có dữ liệu stroke mới hơn.
- Giữ preview khi kéo ở lưới thô có đủ chi tiết nhận biết vùng cọ.
- Dựng mask đầy đủ sau khi thả chuột hoặc kết thúc stroke.
- Giữ riêng đường xử lý cọ thông minh; không làm mất bước snap theo biên ở kết quả cuối.
- Giữ kết quả đã lưu, Undo/Redo, Add/Erase, hardness, size, invert, Feather và Expand đúng như trước.
- Đo riêng các đoạn pointer, state/serialization, dựng mask và render canvas.
- Bổ sung test hồi quy cho cọ thường, cọ thông minh và render khi có hiệu ứng vùng.

### 3.2 Ngoài phạm vi

- Không thay đổi ý nghĩa Recipe hoặc định dạng mask đã có.
- Không thay đổi chất lượng mask đầy đủ sau khi commit.
- Không thay đổi hành vi server preview/export.
- Không thay đổi crop, rotate, object mask SAM3 hoặc AI prompt ngoài phần cần bảo đảm Editor không hồi quy.
- Không đặt ngưỡng thời gian hoặc số liệu hiệu năng chưa được đo và chủ dự án chấp thuận.
- Không gửi ảnh người dùng ra ngoài máy.

## 4. Quy tắc xử lý

1. Stroke đang kéo được giữ ở trạng thái tạm và chỉ dùng để vẽ preview.
2. Pointer event trong cùng một frame được gom lại; không bắt buộc mỗi event phải tạo một lần render.
3. Preview tạm phải thể hiện được hình dạng, vị trí, Add/Erase và kích thước tương đối của cọ.
4. Preview tạm có thể dùng lưới thô hơn lưới cuối, nhưng không được thay đổi Recipe đã lưu.
5. Khi thả chuột, stroke hoàn chỉnh được ghi vào Recipe đúng một lần và dựng lại mask đầy đủ.
6. Cọ thông minh chỉ áp dụng snap theo biên cho kết quả cuối; preview tạm không được làm treo thao tác kéo.
7. Khi có yêu cầu mới hơn, kết quả preview cũ không được ghi đè lên trạng thái mới.
8. Hiệu ứng vùng đang hoạt động không được dựng lại toàn bộ nếu dữ liệu của hiệu ứng không thay đổi; nếu phải dựng lại trong preview thì dùng cùng chính sách lưới tạm.
9. Kết quả sau khi thả chuột phải nhất quán với kết quả trước CR-013 ở cùng Recipe.

## 5. Hợp đồng kỹ thuật dự kiến

### 5.1 Brush input

`BrushLayer` tiếp tục phát các điểm đã lọc và giữ coalesced pointer events. Việc gom theo frame phải bảo toàn thứ tự điểm, điểm cuối stroke và thao tác pointer cancel.

### 5.2 Editor state

Trạng thái stroke tạm không được tạo thêm bước Undo. Chỉ commit sau khi pointer up hoặc pointer cancel theo quy ước hiện có.

### 5.3 WASM render

Đường preview dùng `fast=true` và đường kết quả dùng `fast=false`. Nếu cần thêm API nội bộ cho stroke tạm, API đó phải không làm thay đổi Recipe schema hoặc server contract.

### 5.4 Quan sát hiệu năng

Các phép đo phải ghi rõ cấu hình ảnh, Recipe, lưới, loại cọ, số điểm và kết quả. Không điền số liệu giả vào tài liệu.

## 6. Tiêu chí chấp nhận

- AC-CR013-01: Kéo một nét cọ thường dài không tạo cảm giác dừng hình do mỗi pointer event phải chờ render riêng.
- AC-CR013-02: Preview trong lúc kéo vẫn nhìn rõ vùng cọ và đường đi chính của nét.
- AC-CR013-03: Sau khi thả chuột, mask đầy đủ được dựng lại và kết quả cuối giữ đúng hành vi Add/Erase, hardness, size, Feather, Expand và Invert.
- AC-CR013-04: Cọ thông minh không chạy snap đầy đủ trên từng frame kéo, nhưng vẫn snap đúng ở kết quả cuối.
- AC-CR013-05: Một stroke tạo đúng một bước Undo như trước.
- AC-CR013-06: Các render cũ không ghi đè preview mới hơn.
- AC-CR013-07: Hiệu ứng Halo hoặc hiệu ứng vùng đang bật không làm mất tối ưu preview cọ.
- AC-CR013-08: Test hiện có không hồi quy; có test mới cho đường Paint và render khi có hiệu ứng.
- AC-CR013-09: Không có ảnh hoặc mask người dùng rời máy.

## 7. Rủi ro và cách kiểm soát

- Preview quá thô: kiểm tra bằng ảnh thật được chủ dự án cho phép; nếu không đủ nhận biết, tăng chất lượng preview ở đúng đoạn đó thay vì đổi lưới cuối.
- Stroke bị mất điểm: kiểm tra pointer coalescing, pointer up/cancel và giới hạn số điểm.
- Kết quả cuối khác preview: luôn chạy full resolve sau commit và so sánh với test trước thay đổi.
- Render cũ ghi đè render mới: thêm sequence/version cho yêu cầu preview hoặc chỉ nhận kết quả tương ứng với trạng thái mới nhất.
- Thay đổi kéo dài sang các control khác: giới hạn code ở đường Paint và các hàm render được dùng chung; đo hồi quy các thanh Feather/Expand.

## 8. Quyết định cần ghi nhận

- `DEC-CR013-01`: Preview khi kéo được phép thô hơn nhưng phải đủ nét để nhận biết vùng cọ; kết quả sau khi thả chuột dùng mask đầy đủ.
- `DEC-CR013-02`: Chưa đặt ngưỡng thời gian cứng; số liệu chỉ ghi sau khi đo thực tế.
