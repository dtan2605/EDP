# CR-012 — Object-segmentation mask theo prompt

> Trạng thái: `DRAFT - NOT APPROVED`. Tài liệu làm việc, chưa phải yêu cầu đã duyệt. Không sửa baseline v0.15 và không commit.

## 1. Mục tiêu

Bổ sung một lớp điều phối capability để AI nhận diện mục tiêu và công cụ phù hợp với prompt, tìm hoặc tạo đúng mask cho đối tượng đó, rồi ghi các thông số chỉnh ảnh lên lớp tương ứng. Prompt phải có thể dùng tối đa các công cụ đã có trong hệ thống, không chỉ object-segmentation. Khi thêm công cụ mới, việc mở rộng phải đi qua đăng ký capability và adapter nhỏ, không phải viết lại toàn bộ parser prompt hoặc prompt hệ thống.

Ví dụ: khi người dùng yêu cầu chỉnh “bằng tốt nghiệp”, hệ thống phải xử lý mục tiêu là bằng tốt nghiệp; không được tự chuyển thành chỉnh người, nền hoặc một hiệu ứng toàn ảnh. Khi người dùng yêu cầu crop, rotate, màu, hiệu ứng hoặc vùng, bộ điều phối phải chọn đúng công cụ tương ứng theo capability đã đăng ký.

## 2. Vấn đề hiện tại

CR-010 đã có cơ chế dò tên/ngữ nghĩa lớp và tái sử dụng các vùng mà pipeline hiện hỗ trợ. Tuy nhiên pipeline hiện chưa có đường sinh mask cho đối tượng tùy ý như bằng tốt nghiệp, đồng thời việc định tuyến prompt đang gắn với các nhánh công cụ cụ thể. Vì vậy lệnh tạo mask cho đối tượng không được phép rơi sang đường hiệu ứng hoặc gán nhầm mask gần giống; việc thêm capability mới cũng không được yêu cầu sửa nhiều nhánh không liên quan.

## 3. Phạm vi

### 3.1 Trong phạm vi

- Nhận diện ý định chỉnh theo một hoặc nhiều đối tượng được nêu trong prompt.
- Điều phối prompt tới capability phù hợp trong danh mục công cụ hiện có: toàn ảnh, vùng, layer/mask, crop/rotate, hiệu ứng, màu, theme và các công cụ khác đã được đăng ký.
- Cung cấp một capability registry/manifest dùng chung, trong đó mỗi công cụ khai báo tên, alias, phạm vi, đầu vào, đầu ra, điều kiện, mức ưu tiên và adapter thực thi.
- Cho phép capability mới được thêm bằng một đăng ký nhỏ và test contract; không nhân bản logic phân tích prompt cho từng công cụ.
- Tách ba bước: phân tích ý định, lập kế hoạch capability, thực thi/verify. Mỗi bước có hợp đồng ổn định để công cụ mới tái sử dụng.
- Chuẩn hóa mục tiêu prompt thành nhãn/ngữ nghĩa dùng cho việc dò lớp.
- Dò lớp hiện có theo mục tiêu, tên lớp và metadata ngữ nghĩa nếu hợp đồng hiện tại có trường đó.
- Nếu không có lớp phù hợp, gọi đường object-segmentation đã được chốt để sinh mask mới.
- Tạo lớp mới có tên dễ nhận biết theo mục tiêu prompt và liên kết mask mới với lớp đó.
- Tái sử dụng đúng lớp khi prompt sau nhắc lại cùng mục tiêu.
- Chỉ áp thông số mà prompt yêu cầu lên lớp mục tiêu; không áp hiệu ứng look thay thế cho mask.
- Truyền mask thực tế vào preview, `ai_verify`, Editor và luồng lưu Recipe.
- Trạng thái rõ ràng cho các trường hợp đang sinh, sinh thất bại, không tìm thấy mục tiêu hoặc vượt giới hạn lớp.
- Kiểm thử API, Rust, web, Playwright và kiểm tra không gửi ảnh người dùng ra ngoài máy.

### 3.2 Ngoài phạm vi

- Không thay đổi pipeline RAW, PNG/JPEG của CR-011.
- Không thay đổi crop, Before/After hoặc thư viện CR-009/CR-010 ngoài phần cần kết nối mask.
- Không tự chọn model, giấy phép, kích thước mask, ngưỡng chất lượng hoặc số liệu hiệu năng khi chưa có spike và quyết định của chủ dự án.
- Không hứa hỗ trợ một công cụ tương lai chỉ bằng prompt nếu capability đó chưa được đăng ký và có adapter thực thi.
- Không tạo mask bằng cách gán nhầm `subject`, `background`, `skin` hoặc `brush` cho một đối tượng không tương ứng.
- Không xóa hoặc sửa lớp cũ khi mask mới không sinh được.
- Không gửi ảnh, proxy hoặc mask của người dùng ra dịch vụ bên ngoài.

## 4. Nguyên tắc xử lý

1. Prompt quyết định mục tiêu; báo cáo ảnh chỉ hỗ trợ hiểu ngữ cảnh.
2. Prompt toàn ảnh không tự tạo object mask.
3. Prompt chỉ rõ đối tượng phải được phân biệt với vùng người, da, nền và vùng cọ thủ công.
4. Lớp phù hợp được ưu tiên theo ngữ nghĩa mục tiêu; chỉ trùng `mask.type` là chưa đủ để tái sử dụng.
5. Không có lớp phù hợp thì sinh mask mới bằng đúng đường object-segmentation đã được chốt.
6. Nếu đường sinh mask không hỗ trợ mục tiêu hoặc không đạt điều kiện an toàn, trả trạng thái `PENDING_OWNER`/lỗi rõ ràng và không áp chỉnh sai vùng.
7. Tên lớp mới phải giữ được mục tiêu chính của prompt; không dùng tên chung cho mọi đối tượng.
8. Một prompt có nhiều đối tượng phải tạo/dò từng mục tiêu độc lập; một mục tiêu lỗi không được làm thay đổi sai các mục tiêu còn lại.
9. Mask phải dùng cùng hệ tọa độ, cache, `mask_ev`, preview và verify với các mask hiện có.
10. Prompt không gọi trực tiếp một implementation cụ thể; prompt đi qua capability registry và kế hoạch đã kiểm tra.
11. Capability mới phải tự mô tả điều kiện áp dụng, dữ liệu cần có, thay đổi Recipe và cách verify; capability thiếu adapter hoặc schema không được chọn.
12. Khi nhiều capability cùng khớp, bộ điều phối phải dùng quy tắc ưu tiên đã đăng ký và hiển thị công cụ được chọn; không chọn ngẫu nhiên.
13. Capability không được hỗ trợ phải trả trạng thái rõ ràng; không dùng capability gần nghĩa để giả vờ hoàn thành.

## 5. Kiến trúc mở rộng prompt/capability

### 5.1 Capability registry

Mỗi capability đăng ký tối thiểu:

- `id` ổn định và tên hiển thị;
- alias/ý định mà capability nhận;
- loại mục tiêu và phạm vi áp dụng;
- schema đầu vào và đầu ra;
- điều kiện trước khi chạy;
- adapter lập kế hoạch, adapter thực thi và adapter verify;
- khả năng hoàn tác, tạo revision và trạng thái lỗi;
- thứ tự ưu tiên khi trùng capability.

Danh mục này phải được dùng cho prompt, UI trạng thái, kiểm tra API và test contract. Không đặt danh sách capability riêng rẽ trong nhiều file nếu có thể dùng manifest chung.

### 5.2 Luồng xử lý

1. Prompt parser chuẩn hóa câu lệnh và tạo một hoặc nhiều intent trung gian.
2. Capability resolver đối chiếu intent với registry và loại các capability không thỏa điều kiện.
3. Planner tạo kế hoạch gồm capability, mục tiêu, dữ liệu đầu vào và thay đổi dự kiến.
4. Executor gọi adapter của capability; adapter không tự ý áp thay đổi ngoài kế hoạch.
5. Verifier đo kết quả theo capability và mask thực tế.
6. UI hiển thị capability/lớp/mask đã chọn, trạng thái và phần không áp dụng.

Khi thêm công cụ mới, đường thay đổi chuẩn là: thêm manifest entry, adapter, ánh xạ intent cần thiết và test contract. Prompt hệ thống, UI chung và executor chung chỉ sửa khi hợp đồng nền tảng thay đổi.

## 6. Hợp đồng dự kiến

### 6.1 Mục tiêu ngữ nghĩa

Đường phân tích prompt cần trả về mục tiêu gồm tối thiểu:

- tên hiển thị của mục tiêu;
- khóa/ngữ nghĩa ổn định để dò lớp;
- loại đường sinh mask cần dùng;
- phần thông số chỉnh ảnh áp lên mục tiêu;
- trạng thái nếu mục tiêu không thể phân tích hoặc không được hỗ trợ.

Tên trường và kiểu dữ liệu chính thức chỉ được chốt sau spike; không mở rộng API công khai trước khi có quyết định.

### 6.2 Capability và kế hoạch

Kế hoạch AI phải trả được capability đã chọn và mục tiêu tương ứng. Tên trường và kiểu dữ liệu chính thức chỉ được chốt sau spike; không mở rộng API công khai trước khi có quyết định.

Kế hoạch phải cho phép một prompt có nhiều capability, nhưng mỗi capability phải có đầu vào/đầu ra và trạng thái độc lập. Capability không hợp lệ không được làm mất kế hoạch hợp lệ của capability khác.

### 6.3 Recipe/lớp

Recipe phải giữ tương thích với các lớp hiện có. Nếu cần thêm metadata semantic hoặc loại mask mới, phải cập nhật working schema và tài liệu liên quan trong CR-012 trước khi code; không sửa snapshot `*-v0.15.md`.

### 6.4 Trạng thái

Giao diện phải phân biệt được:

- đang phân tích mục tiêu;
- đang sinh mask;
- đã tìm thấy và tái sử dụng lớp;
- đã tạo lớp mới;
- không hỗ trợ mục tiêu;
- sinh mask thất bại;
- không áp dụng thay đổi.

## 7. Tiêu chí chấp nhận dự kiến

- AC-CR012-01: Prompt chỉ rõ một đối tượng không bị chuyển thành hiệu ứng toàn ảnh.
- AC-CR012-02: Khi đã có lớp đúng mục tiêu, hệ thống tái sử dụng đúng lớp đó.
- AC-CR012-03: Khi chưa có lớp đúng mục tiêu và đường sinh hỗ trợ, hệ thống tạo mask/lớp mới có tên theo mục tiêu.
- AC-CR012-04: Prompt nhắc lại mục tiêu dùng lại lớp semantic tương ứng, không tạo lớp trùng ngoài chủ ý.
- AC-CR012-05: Prompt có nhiều đối tượng xử lý độc lập và hiển thị trạng thái từng mục tiêu.
- AC-CR012-06: Khi không sinh được mask, Recipe không bị áp chỉnh sai và người dùng thấy lý do rõ ràng.
- AC-CR012-07: `ai_verify` đo trên mask thực tế đã áp; cảnh báo ngoài vùng phản ánh đúng mask đó.
- AC-CR012-08: Mask và ảnh chỉ được xử lý local; không có yêu cầu mạng ngoài máy chủ ứng dụng.
- AC-CR012-09: Có test hồi quy cho vùng `skin`, `subject`, `background`, `clothes`, `brush` và prompt toàn ảnh.
- AC-CR012-10: Có kiểm thử UI và xác nhận bằng mắt cho ít nhất một mục tiêu object-segmentation sau khi dữ liệu kiểm thử hợp lệ được chốt.
- AC-CR012-11: Prompt có thể chọn đúng capability trong danh mục công cụ hiện có mà không cần nhánh parser riêng cho từng công cụ.
- AC-CR012-12: Thêm một capability thử nghiệm bằng manifest entry, adapter và test contract nhỏ; các luồng capability cũ không bị sửa sai.
- AC-CR012-13: Khi nhiều capability cùng khớp, kết quả hiển thị capability được chọn và lý do/điều kiện liên quan.
- AC-CR012-14: Capability chưa đăng ký hoặc thiếu adapter trả trạng thái không hỗ trợ, không áp thay đổi gần nghĩa.

## 8. Quyết định đã chốt

- `DEC-CR012-01`: dùng SAM 3 làm adapter object-segmentation local cho prompt chữ.
- SAM 3 không được gọi trực tiếp từ parser prompt; capability registry gọi qua adapter/worker local.
- `edp-mask` giữ vai trò abstraction, chuẩn hóa, cache và chuyển mask về hệ tọa độ pipeline.
- `edp-inpaint` chỉ nhận mask đã có từ `edp-mask`; không dùng inpaint để sinh mask.
- SAM 2 không phải đường chính của CR-012; chỉ xem xét sau nếu cần adapter point/box hoặc tinh chỉnh mask.
- Việc dùng SAM 3 phải tuân theo SAM License, quyền checkpoint và runtime local đã được chốt; không gửi ảnh ra ngoài máy.

## 9. Điểm cần chủ dự án chốt

- Chính sách giấy phép, checksum và nơi lưu model SAM 3.
- Danh sách loại đối tượng hoặc cơ chế mở theo prompt.
- Tiêu chí chất lượng tối thiểu và cách xử lý khi mask không đạt.
- Có cho phép một lớp chứa nhiều alias prompt hay phải tạo khóa semantic riêng.
- Tên API/Recipe chính thức nếu metadata semantic cần mở rộng hợp đồng.
- Phạm vi capability phải hỗ trợ ngay trong CR-012 và capability nào chỉ cần để lại extension point.
- Có cho phép một prompt thực thi nhiều capability trong một kế hoạch hay phải tách thành nhiều lượt Apply.
- Cách hiển thị capability đã chọn trong UI và phần giải thích khi có xung đột.

Các điểm trên là `PENDING_OWNER`; không tự điền bằng giả định.

## 10. Trạng thái

- Spec: `DRAFT - NOT APPROVED`.
- Đã triển khai phần nền SAM 3 local, cache, Recipe object và server preview/verify; UI transport, API/e2e và duyệt bằng mắt vẫn `PENDING_OWNER`.
- CR-011: tạm chờ, không triển khai trong CR-012.
- Spec/plan đã được chủ dự án chốt để triển khai với SAM 3; các thông số runtime/checkpoint cụ thể chỉ ghi sau khi kiểm tra môi trường thật.
