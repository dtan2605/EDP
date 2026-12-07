# CR-012 — Implementation Plan

> Tài liệu thực thi working, `DRAFT - NOT APPROVED`. Không commit. Không sửa baseline v0.15. CR-011 tạm chờ.

**Goal:** Bổ sung capability registry và đường object-segmentation mask theo mục tiêu trong prompt, để AI điều phối được các công cụ hiện có và có thể mở rộng công cụ mới bằng thay đổi nhỏ trong code, thay vì rơi sang hiệu ứng hoặc gán nhầm vùng.

**Spec:** `docs/superpowers/specs/2026-12-05-edp-cr012-object-segmentation-masks-design.md`

## Task 1 — Rà soát capability và spike đường sinh mask

- [x] Đọc `docs/ml/mask-ai.md`, Recipe schema, `edp-mask`, `preview`, `ai_plan`, `ai_apply`, `ai_verify`, Editor và các test mask hiện có.
- [x] Lập danh mục capability hiện có: intent, tool, input, output, điều kiện, Recipe impact, verify và undo.
- [x] Xác định phần parser/prompt nào đang bị hard-code theo từng công cụ và đề xuất điểm mở rộng chung.
- [x] Lập bảng các đường mask hiện có, giới hạn mục tiêu, tọa độ, cache và nơi gọi.
- [x] Đánh giá các phương án object-segmentation local đã có trong môi trường dự án; không tải ảnh người dùng ra ngoài.
- [x] Ghi rõ model/giấy phép/checksum/chi phí tài nguyên chỉ khi có bằng chứng từ spike hoặc nguồn chính thức.
- [x] Kết luận ứng viên: SAM 3 được chủ dự án chốt làm adapter object-segmentation local; SAM 2 không phải đường chính.

**Kết quả spike:** `docs/spikes/CR-012-object-segmentation-spike-results.md`. SAM 3 là đường được chốt cho text prompt; checkpoint/runtime thật đang chờ xác thực Hugging Face.

**Cập nhật quyết định:** `DEC-CR012-01` được cập nhật về SAM 3; trạng thái checkpoint/runtime sẽ được xác định bằng kiểm tra môi trường thật.

## Task 2 — Capability registry và hợp đồng kế hoạch

- [x] Thiết kế registry/manifest dùng chung cho capability và adapter contract (`crates/edp-api/src/capabilities.rs` và worker contract local).
- [x] Thiết kế luồng intent → resolver → planner → executor → verifier.
- [ ] Đảm bảo tool mới chỉ cần đăng ký capability, adapter và test contract nhỏ trong đường chuẩn.
- [ ] Định nghĩa quy tắc ưu tiên, xung đột và nhiều capability trong một prompt.
- [x] Kiểm tra registry không làm mất các capability hiện có và không tạo đường bypass guard (unit test và guard trong `ai_plan`).

## Task 3 — Chốt hợp đồng mục tiêu và Recipe

- [ ] Viết bộ chuyển prompt → mục tiêu semantic, hỗ trợ một và nhiều mục tiêu.
- [ ] Thiết kế khóa semantic, tên hiển thị và quy tắc alias để dò lớp ổn định.
- [x] Xác định cần thêm `mask.type = "object"`, `mask.semantic` và `mask.ref` trong Recipe; không thay đổi các loại mask cũ.
- [x] Cập nhật working schema/core đồng bộ; không sửa snapshot v0.15.
- [x] Chốt trạng thái lỗi, giới hạn lớp và hành vi không áp dụng.

## Task 4 — Implement object-segmentation và cache

- [x] Thêm worker adapter local cho SAM 3 text prompt → instance mask (`tools/sam3/sam3_worker.py`) và cầu nối Rust (`crates/edp-api/src/sam3.rs`); planner đã gọi qua adapter.
- [x] Chuẩn hóa kích thước, hệ tọa độ, alpha/độ mềm và `mask_ev` theo pipeline hiện có.
- [x] Thêm cache sidecar theo ảnh, revision, phiên bản checkpoint và mục tiêu semantic; không dùng nhầm mask giữa ảnh hoặc giữa mục tiêu.
- [x] Bảo đảm lỗi decoder/model không làm hỏng Recipe hoặc tiến trình máy chủ.
- [x] Đo runtime bằng smoke test thật; chưa coi kết quả đó là đánh giá chất lượng ảnh người dùng.

## Task 5 — Kết nối AI plan/apply/verify

- [x] Khi prompt chỉ rõ đối tượng, dò lớp phù hợp trước khi sinh mask mới.
- [x] Tạo lớp mới có tên theo prompt khi đường sinh thành công; áp thông số đúng lớp.
- [ ] Hỗ trợ nhiều mục tiêu độc lập và giữ nguyên lớp cũ khi một mục tiêu thất bại.
- [x] Không tạo mask cho prompt toàn ảnh.
- [x] Truyền mask thật vào preview và `ai_verify`; không để AI rơi sang hiệu ứng thay thế.
- [x] Giữ guard rõ ràng cho mục tiêu chưa hỗ trợ.
- [ ] Cho phép các capability hiện có đi qua planner chung; không tạo nhánh xử lý riêng không đăng ký.

## Task 6 — UI và trải nghiệm lỗi

- [x] Hiển thị trạng thái phân tích/sinh/tái sử dụng/tạo mới/thất bại; trạng thái object mask có `data-testid="object-mask-status"`.
- [x] Hiển thị tên mục tiêu và lớp được chọn trong kết quả AI.
- [x] Bổ sung đường tải object mask trong Editor session và i18n trạng thái riêng.
- [ ] Không làm thay đổi thao tác thủ công của các lớp `skin`, `subject`, `background`, `clothes`, `brush`.
- [ ] Hiển thị capability được chọn và trạng thái từng mục tiêu khi một prompt dùng nhiều capability.

## Task 7 — Kiểm thử

- [x] Rust/unit: cache, Recipe object, planner guard và đường render; test lỗi end-to-end còn `PENDING_OWNER`.
- [x] API: endpoint object mask theo semantic, lớp cũ/lớp mới và mục tiêu không có cache; test nhiều mục tiêu còn `PENDING_OWNER`.
- [ ] Contract test: thêm một capability mới bằng manifest/adapter/test mà không sửa các capability cũ.
- [x] Vitest/typecheck: đường Editor engine/session không làm hỏng hồi quy hiện có.
- [ ] Playwright Chrome/Edge: đã thêm `web/e2e/cr12.spec.ts` và kiểm tra danh sách 2 project; đã thử Chrome, ingest JPEG đạt `ready` nhưng đường `auto-edit` khi áp theme trả `RAW_UNSUPPORTED`, nên chưa tới Editor và còn `PENDING_OWNER`.
- [ ] Axe: đã tích hợp vào luồng Playwright mới; chưa chạy được vì ingest không đưa ảnh sang `ready`.
- [ ] Kiểm tra network để xác nhận ảnh/mask không rời máy.

## Task 8 — Tài liệu và bàn giao

- [ ] Cập nhật `docs/ml/mask-ai.md`, `docs/specs/recipe.schema.json`, OpenAPI/data-model nếu hợp đồng thay đổi.
- [ ] Cập nhật `CLAUDE.md` sau khi code khớp spec.
- [x] Ghi kết quả thật của UI/Vitest/typecheck/Playwright list vào `docs/gd1/CR-012-results.md`; e2e/Axe trên ảnh người dùng vẫn `PENDING_OWNER`.
- [ ] Viết hướng dẫn duyệt bằng mắt với ảnh thử local, không đưa ảnh người dùng ra ngoài.
- [ ] Chạy validator tài liệu, typecheck, Vitest, build, test Rust và e2e theo môi trường cho phép.
- [ ] Chạy `git diff --check`, xác nhận không chạm baseline/snapshot và không commit.

## Thứ tự thực hiện

1. Task 1 và chốt các điểm `PENDING_OWNER`.
2. Task 2 sau khi hợp đồng capability được duyệt.
3. Task 3 sau khi đường sinh mask được duyệt.
4. Task 4 và Task 5.
5. Task 6 và Task 7.
6. Task 8.

## Trạng thái

- Spec: `DRAFT - NOT APPROVED`, đã chốt hướng SAM 3.
- Plan: `DRAFT - NOT APPROVED`, đang triển khai.
- Đã hoàn tất spike Task 1; registry, worker SAM 3, cầu nối Rust, cache, Recipe object, planner và server preview/verify đã có.
- Editor transport/WASM đã có endpoint riêng và `set_object_mask`; UI trạng thái và test harness đã có; e2e/Axe thật và kiểm thử ảnh người dùng vẫn `PENDING_OWNER`.
- CR-011: tạm chờ.

### Cập nhật quyết định 2026-12-06

- `DEC-CR012-01` được cập nhật: dùng **SAM 3** làm adapter object-segmentation local cho text prompt.
- SAM 3 không được gọi trực tiếp từ parser prompt; capability registry gọi qua adapter/worker local.
- Giữ adapter contract độc lập với model để sau này có thể thay SAM 3 bằng model khác mà không đổi planner hoặc parser.
- Việc dùng SAM 3 phải tuân theo SAM License, quyền checkpoint và runtime local; ảnh chỉ xử lý local.
- Model/runtime cụ thể chỉ ghi sau khi chạy kiểm tra thật.
