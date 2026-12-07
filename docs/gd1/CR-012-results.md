# CR-012 — Kết quả thực thi

> Trạng thái: `DRAFT - NOT APPROVED`; chưa commit; kết quả duyệt bằng mắt là `PENDING_OWNER`.

## Đã thực hiện

- Capability registry nhận diện yêu cầu tạo object mask và giữ guard không rơi sang look/effect toàn ảnh.
- Recipe hỗ trợ `mask.type = "object"`, `mask.semantic` và `mask.ref`.
- Worker SAM3 local và cầu nối Rust đã chạy được trên CUDA; checkpoint nằm ngoài repository tại `E:\tools\sam3-checkpoints\sam3.pt`.
- Cache sidecar tách theo user, image, revision, semantic và checkpoint.
- Planner tạo hoặc tái sử dụng lớp object theo semantic, truyền mask vào server preview và `ai_verify`.
- Editor có endpoint riêng `/v1/images/{id}/object-masks?semantic=...` và WASM `set_object_mask` để nạp nhiều semantic độc lập.
- Lỗi worker/cache trả trạng thái không áp dụng, không ghi Recipe dở dang.
- Câu tiếng Việt được dịch sang cụm đối tượng tiếng Anh bằng `llama-server` cục bộ (`object_prompt.rs`, prompt/schema v1) trước khi gọi SAM 3.

## Kiểm tra đã chạy

- `cargo check -p edp-api`: PASS.
- `cargo test -p edp-api --lib`: PASS, 99/99 (sau khi thêm dịch cụm đối tượng: `cargo test -j 1 -p edp-api --lib` 102/102).
- `cargo test -p edp-core -p edp-engine -p edp-api --lib`: PASS; edp-core 85 passed/1 ignored, edp-engine 153 passed.
- `sam3::tests::cache_round_trip_preserves_mask_metadata`: PASS, 1/1.
- `npm run typecheck`: PASS.
- `npx vitest run --reporter=dot`: PASS, 51 files / 845 tests.
- `npx vitest run tests/ai_edit.test.tsx --reporter=dot`: PASS, 17/17; bao gồm sinh, tái sử dụng và thất bại của object mask.
- `npx playwright test --list --grep "[cr12]"`: PASS, 1 file / 2 tests (Chrome và Edge); chưa phải chạy e2e.
- Đã build lại `edp-api` sau khi nạp `E:\tools\edp-env.ps1`: PASS.
- Lần thử đầu bị chặn ở job `auto-edit` với mã `RAW_UNSUPPORTED`; corrective CR-011 đã xử lý đường này.
- Sau corrective CR-011, chạy lại đã qua Theme → Editor và auto-edit ghi `revision=1`. Prompt object tới SAM3 nhưng worker thất bại vì GPU RTX 3050 Laptop 4 GiB hết VRAM (`CUDA out of memory`); chưa có mask để kiểm tra trạng thái/preview/Axe: `BLOCKED`.
- SAM3 smoke test local trên CUDA với ảnh tổng hợp 320×240 và prompt `red rectangle`: 1 mask, score `0.80859375`.

## Sửa lỗi chạy CPU của worker SAM 3 (2026-12-06)

Triệu chứng chủ dự án gặp trong Editor: `Object mask was not applied: WORKER_ERROR: RuntimeError: Expected all tensors to be on the same device, but found at least two devices, cuda:0 and cpu!`

Nguyên nhân (mã thư viện `sam3` tại `E:\tools\sam3-src`, không sửa thư viện):

- `sam3/model/position_encoding.py:55`, `sam3/model/decoder.py:303` tạo cache vị trí và cache tọa độ box RPB bằng `device="cuda"` cứng; `sam3/model/decoder.py:1099` và `sam3/sam/transformer.py:287` lấy `torch.device("cuda")` khi máy có GPU cho `freqs_cis` của RoPE. Đây là thuộc tính thường, không phải buffer, nên `MODEL.to("cpu")` không kéo chúng về CPU. Máy này có CUDA nên các cache nằm trên `cuda:0` trong khi model và ảnh ở CPU.
- `sam3/perflib/fused.py` ép MLP của ViT sang `bfloat16`, nên trên CPU vẫn phải giữ autocast bf16; bỏ autocast thì lỗi `mat1 and mat2 must have the same dtype, but got BFloat16 and Float`.
- Nạp checkpoint bằng `torch.load` thường đọc cả tệp 3,45 GB vào RAM rồi mới chép vào trọng số; máy 24 GB còn ít bộ nhớ ảo nên tiến trình chết với `DefaultCPUAllocator: not enough memory` (đỉnh khoảng 7,8 GB).

Bản vá nằm trong `tools/sam3/sam3_worker.py` (mã của dự án), nhánh CPU:

- `cpu_only_factories()`: trong lúc dựng model, mọi yêu cầu `device="cuda"` ở các hàm cấp phát tensor của `torch` được đổi sang CPU, nên cache vị trí, cache tọa độ và `freqs_cis` sinh ra trên CPU.
- `_load_checkpoint_mmap()`: thay loader của `sam3.model_builder` bằng `torch.load(..., mmap=True)` trong lúc dựng model, để phần dữ liệu checkpoint nằm ngoài bộ nhớ ảo và `load_state_dict` chép thẳng vào trọng số; in cảnh báo thiếu khóa ra stderr để không làm hỏng giao thức JSON trên stdout.
- Giữ `torch.autocast(device_type="cpu", dtype=torch.bfloat16)` khi suy luận; nhánh CUDA không đổi.

Kiểm chứng trên ảnh tổng hợp `E:\tools\sam3-checkpoints\cr012-smoke.png` (320×240, hình chữ nhật đỏ; không phải ảnh người dùng), `EDP_SAM3_DEVICE=cpu`:

- Gọi trực tiếp `segment()`: `ok=True`, 1 mask, score `0,8125`, box `[80,3, 50,0, 240,7, 200,7]` khớp hình chữ nhật.
- Giao thức stdin/stdout thật (một dòng JSON vào, đúng một dòng JSON ra): `ok=true`, 1 mask, score `0,8125`, `png_len=464`; tổng `372,3` giây.
- Qua đúng cầu nối Rust `edp_api::sam3::segment` (`cargo run -p edp-api --example sam3_probe`): `masks=1`, score `0,734375`, box `[80,3, 50,1, 240,8, 200,8]`, mask `320×240`; tổng `432,7` giây. Lần này ảnh được mã hóa JPEG 92 trước khi đưa vào worker như đường thật của máy chủ, nên score khác lần gọi trực tiếp (đầu vào đã nén), vẫn đúng vùng.
- Tách thời gian trong cùng một tiến trình: lần đầu `413,1` giây (nạp checkpoint ≈ `124` giây + suy luận ≈ `289` giây), lần hai `288,7` giây. Suy luận CPU là phần lớn, nên giữ worker thường trú không giải quyết được độ trễ.

Kết luận về tốc độ: **CPU chạy đúng nhưng khoảng 5 phút mỗi prompt sau khi đã nạp model, khoảng 7 phút cho yêu cầu đầu** (mỗi yêu cầu là một tiến trình mới). Đây là giới hạn của suy luận CPU, không phải lỗi cấu hình; cần chủ dự án quyết định giữa CPU (chậm, không rủi ro VRAM) và thử CUDA bf16 (nhanh, nhưng checkpoint 3,45 GB fp32 gần đầy 4 GiB VRAM của RTX 3050 Laptop).

Hai bảo vệ thêm trong `crates/edp-api/src/sam3.rs` (đề xuất của trợ lý, 2026-12-06):

- `SAM3_SLOT`: semaphore một chỗ chạy. Trước đó hai yêu cầu object-mask cùng lúc sẽ nạp hai checkpoint (≈ 9 GB RAM) và làm chết máy.
- `EDP_SAM3_TIMEOUT_SECONDS` (mặc định 900): vòng `try_wait` có hạn, đọc stdout và stderr song song (trước đó `wait_with_output` chờ vô hạn nên worker treo sẽ giữ chỗ chạy mãi); quá hạn thì giết tiến trình và báo lỗi kèm 800 ký tự cuối stderr.


## Chuyển sang CUDA bf16 (chủ dự án chọn 2026-12-06)

CPU chạy đúng nhưng khoảng 5–7 phút mỗi prompt nên chủ dự án chọn thử CUDA bf16. Số đo trên ảnh tổng hợp `cr012-smoke.png`, RTX 3050 Laptop 4,00 GiB:

| | fp32 (đường cũ) | bf16 (đường mới) |
|---|---|---|
| Trọng số trên VRAM | 3,21 GiB | 1,69 GiB |
| VRAM đỉnh khi suy luận | hết bộ nhớ (`CUDA out of memory`) | 2,15 GiB |
| Suy luận | — | 1,3 giây |
| Cả một yêu cầu worker (nạp + suy luận) | — | 15,9 giây (CPU: 372,3 giây) |
| Kết quả | — | 1 mask, score `0,8086`, box `[80,3, 50,0, 240,4, 200,7]` |

Cách làm trong `tools/sam3/sam3_worker.py` (nhánh CUDA, `EDP_SAM3_DTYPE=bf16`; vẫn giữ `fp32` để quay lại):

- Dựng model trên CPU (dùng lại `cpu_only_factories` và `_load_checkpoint_mmap`), rồi ép trọng số sang bf16 và chuyển sang GPU. Không dựng thẳng trên GPU vì nạp fp32 vào 4 GiB đã hết bộ nhớ.
- `cast_weights_bf16()`: ép `parameter` và buffer **thực** sang bf16, **giữ nguyên buffer phức**. `model.to(torch.bfloat16)` ép cả `freqs_cis` (complex64 của RoPE) và làm mất phần ảo; lần đo đầu tiên vì thế trả `items=0` dù không báo lỗi (chỉ có cảnh báo `Casting complex values to real discards the imaginary part`).
- `cast_caches()`: 35 cache dựng sẵn (`cache` của position encoding, `compilable_cord_cache`, `freqs_cis`, ...) là thuộc tính thường nên `.to()` không chuyển; phải ép sang `(cuda, bf16)` thủ công.
- `patch_ffn_dtype()`: `sam3/model/decoder.py:76` chạy `forward_ffn` với `autocast(enabled=False)`, nên đầu vào phải đúng dtype trọng số, trong khi LayerNorm dưới autocast trả fp32 → lỗi `mat1 and mat2 must have the same dtype, but got Float and BFloat16`. Vá tại chỗ gọi (6 lớp decoder), không sửa thư viện.

Ràng buộc VRAM dùng chung: `llama-server` (Qwen3-4B) chạy sẵn chiếm phần lớn 4 GiB còn lại, nên `ai_plan` gọi `llm::stop_resident` trước khi chạy SAM3 (cùng cơ chế với job export, `queue.rs:210`); nếu mask đã có trong cache thì không dừng mô hình ngôn ngữ. Nhánh object mask chỉ gọi mô hình ngôn ngữ khi cần dịch câu tiếng Việt (mục dưới); dịch xong mới dừng `llama-server`, nên hai mô hình không cùng chạy.

Bf16 làm số đo lệch nhẹ so với fp32 (box lệch dưới 0,5 điểm ảnh, score `0,8086` so với `0,8086` trên ảnh tổng hợp); chưa đo chất lượng segmentation trên ảnh thật.

Qua đúng cầu nối Rust `edp_api::sam3::segment` (`cargo run -p edp-api --example sam3_probe`, ảnh được nén JPEG 92 như đường thật của máy chủ): `masks=1`, score `0,742`, box `[80,3, 50,1, 240,4, 200,7]`, tổng **`20,6` giây** (CPU: `432,7` giây).

## Lỗi thứ hai: câu prompt, không phải thiết bị

Sau khi sửa thiết bị, chạy toàn tuyến máy chủ thật (đăng nhập quản trị → tải `cr012-smoke.png` → auto-edit `neutral-muse` → `POST /v1/images/{id}/ai-plan`) thì SAM 3 chạy xong nhưng trả **0 mask**, máy chủ báo `SAM3 không tạo được mask phù hợp với prompt`. Đo trực tiếp worker trên cùng ảnh, cùng model:

| Prompt gửi vào SAM 3 | Số mask | Score |
|---|---|---|
| `add a mask for the red rectangle` (cả câu lệnh, đường cũ) | 0 | — |
| `red rectangle` | 1 | 0,8086 |
| `red_rectangle` | 1 | 0,8516 |
| `hinh chu nhat do` (tiếng Việt đã bỏ dấu) | 0 | — |
| `cho hinh chu nhat do` | 0 | — |
| `tao mask cho hinh chu nhat do` | 0 | — |

Nguyên nhân: SAM 3 dùng tokenizer CLIP (`sam3/model/tokenizer_ve.py`, vocab 49.408) và text encoder huấn luyện tiếng Anh; nó nhận **cụm danh từ** chứ không nhận câu lệnh, và không hiểu tiếng Việt.

Cách sửa (không đổi worker, không đổi schema):

- `crates/edp-api/src/ai_plan.rs` gửi cụm đã lọc từ khoá (`object_semantic`, bỏ "add/mask/for/the…") với gạch dưới đổi thành khoảng trắng, thay vì cả câu lệnh.
- Câu không phải tiếng Anh được dịch trước bằng mô hình ngôn ngữ cục bộ (mục dưới).
- Thông báo lỗi nêu đúng cụm đã tìm: `SAM3 không tìm thấy "blue cup" trong ảnh; thử tên đối tượng bằng tiếng Anh, ví dụ "red car"`.

## Dịch cụm đối tượng sang tiếng Anh (2026-12-06, theo yêu cầu chủ dự án)

SAM 3 không hiểu tiếng Việt, nên câu lệnh tiếng Việt được dịch trước bằng chính `llama-server` cục bộ (Qwen3-4B) rồi mới đưa vào SAM 3.

- `crates/edp-api/src/object_prompt.rs`: `needs_translation` chỉ dịch khi câu có ký tự ngoài ASCII (thường là dấu tiếng Việt) hoặc có từ tiếng Việt đã bỏ dấu; câu tiếng Anh đi thẳng, không tốn thêm thời gian.
- `resources/object_prompt_v1.txt` + `object_prompt_schema_v1.json`: mô hình chỉ trả `{"object": "<cụm>"}`; mã dự án chuẩn hóa (ASCII, tối đa 5 từ và 40 ký tự, bỏ từ "mask/layer/photo…") và bỏ kết quả không dùng được để quay về cụm từ khoá.
- Đệm kết quả dịch trong bộ nhớ theo câu đã bỏ dấu (tối đa 128 câu): câu lặp lại không gọi mô hình lần nữa.
- Giới hạn 45 giây cho bước dịch; quá hạn hoặc mô hình chưa cấu hình thì dùng cụm từ khoá như trước, không chặn tính năng.
- Thứ tự VRAM: dịch (mô hình ngôn ngữ) → dừng `llama-server` → SAM 3, nên hai mô hình không cùng chiếm 4 GiB.
- Tắt bằng `EDP_SAM3_TRANSLATE=false` (mặc định bật). Đề xuất của trợ lý.

Số đo trên máy chủ thật, ảnh tổng hợp, bản build `target\d12`:

| Câu lệnh | Dịch | `ai-plan` lần 1 | `ai-plan` lần 2 |
|---|---|---|---|
| `add a mask for the red rectangle` (tiếng Anh) | không dịch | 21,2 giây (`mask_ms` 20,9) | 0,8 giây, `cache_hit=1` |
| `tạo mask cho hình chữ nhật đỏ` | 6,4 giây → `red rectangle` | 27,4 giây (`mask_ms` 20,3) | 0,8 giây, `cache_hit=1` |
| `tạo mask cho chiếc cốc màu xanh` (không có trong ảnh) | → `blue cup` | 200 với `unsupported` nêu đúng `"blue cup"` | — |

`mask_ms` của SAM 3 dao động 15,7–24,7 giây giữa các lần đo trên cùng máy (tải máy khác nhau); phần dịch thêm 6–10 giây cho lần đầu mỗi câu.

## Kiểm tra toàn tuyến máy chủ (2026-12-06)

Máy chủ thật, dữ liệu riêng (`target\review\cr12-check`, cổng 18196), ảnh tổng hợp 320×240, `py -3 target\review\cr12_api_check.py`:

| Câu lệnh | Kết quả |
|---|---|
| `add a mask for the red rectangle` (tiếng Anh) | **15/15 đạt**; lần 1 22,4 giây (`mask_ms` 22,1), lần 2 0,8 giây, `cache_hit` 0 → 1 |
| `tạo mask cho hình chữ nhật đỏ` (đặt `CR12_PROMPT`/`CR12_EXPECT`) | **17/17 đạt**; lớp có `semantic=red_rectangle`, `translate_ms` 6.333, lần 1 27,6 giây (`mask_ms` 20,5), lần 2 0,8 giây |

Hai lần chạy trên là bản build cuối cùng (SHA-256 `246A41B17A8E9D9011DCD10DB43718C4CA2398C124AA3AB6909DF0A8E95235C8`, chép vào `target\debug\edp-api.exe`); lần đo trước trên cùng bản dịch cho 21,2 và 27,4 giây.

Cả hai đường đều qua đăng nhập quản trị (MFA tự bật), tải PNG, auto-edit `neutral-muse` (4,1 giây), rồi `ai-plan`; Recipe có đúng 1 lớp `mask.type=object`, `unsupported` rỗng.

Phần sinh mask đi qua `preview::resolve_masks` + `add_cached_object_masks` + render tham chiếu CPU, nên lớp object đã dùng được ở đường xem trước/xuất chứ không chỉ nằm trong Recipe.

Câu tiếng Việt cho đối tượng **không có** trong ảnh (`tạo mask cho chiếc cốc màu xanh` → `blue cup`) kiểm bằng `target\review\cr12_negative.py`: máy chủ trả **200** với `unsupported` nêu đúng `SAM3 không tìm thấy "blue cup" trong ảnh…`, `layers_after` 0, không có 500 và không ghi lớp dở dang.

## Lỗi chủ dự án báo 2026-12-06: "area layers could not be loaded" và ảnh không vẽ được

Hiện tượng (DSC_4220.NEF, câu `tạo mask cho bó hoa`): sau khi lệnh tạo mask thành công và Editor tự lưu Recipe, giao diện báo *"The area layers could not be loaded…"* và *"The preview could not be drawn…"*, ảnh không hiển thị.

Nguyên nhân: đệm object mask của SAM 3 được đặt tên theo **revision** của Recipe lúc sinh mask (`object-r<revision>-…`), nhưng Editor tự lưu sau mỗi thao tác nên revision tăng ngay sau đó. `GET /object-masks` và đường xem trước đọc theo revision **mới nhất** nên không thấy đệm (409 `OBJECT_MASK_NOT_READY`), Editor đánh dấu mặt nạ lỗi, và lần render sau báo thiếu mask (`LAYER_MASK_MISSING`). Mask không phụ thuộc revision: nó chỉ phụ thuộc pixel proxy, cụm đối tượng và checkpoint.

Cách sửa (2026-12-06):

- `crates/edp-api/src/sam3.rs`: khóa đệm = ảnh + semantic + checkpoint + dấu vân tay proxy (độ dài và giờ sửa), **không có revision**; đệm cũ `object-r<revision>-…` được đổi tên sang khóa mới khi đọc (không phải chạy lại SAM 3).
- `crates/edp-api/src/{ai_plan,preview,previews}.rs`: bỏ tham số revision khỏi `cached_mask`, `segment_cached`, `add_cached_object_masks`.
- `web/src/editor/useEditorSession.ts` + `EditorWorkspace.tsx`: `masks.loadObjects` tải object mask của lớp `object` mới thêm giữa phiên (áp lệnh AI) vào WASM; thử lại tối đa 6 lần cách 1 giây vì Editor có thể chưa lưu revision mới nhất khi yêu cầu đầu tiên tới máy chủ.

Bằng chứng:

| Kiểm tra | Kết quả |
|---|---|
| `cargo test -j 1 -p edp-api --lib` (có test `object_cache_ignores_revision_and_migrates_legacy`) | **103 đạt, 0 hỏng** |
| Vitest `tests/d6c3a.test.tsx` + `tests/brush.test.tsx` (có 2 test mới cho `loadObjects`: tải, epoch, không tải lại; 404 tạm thời thì thử lại) | **58 đạt** |
| Máy chủ thật 18196, tiếng Anh, `cr12_api_check.py` có thêm bước **PUT Recipe (như Editor tự lưu) → object-masks → preview** | **19/19 đạt**: lưu 200, revision tăng, `object-masks red_rectangle` **200**, `preview` **200 JPEG** |
| Máy chủ thật 18196, tiếng Việt (`CR12_PROMPT`/`CR12_EXPECT`) | **21/21 đạt**: `translate_ms` 6.851, `semantic=red_rectangle`, lưu 200, `object-masks` **200**, `preview` **200 JPEG** |

Bản build kiểm lần này SHA-256 `B25056C315E5EA85A7F21EEA9716E99FF911ECE05B772DCA82C3D79B56B5917A`; máy chủ thử của chủ dự án (`http://127.0.0.1:18195`) đã chạy lại bản này và giao diện mới (`web/dist` dựng lại).

## Object mask hiện trong Regions (2026-12-06, phản hồi chủ dự án)

Chủ dự án tạo mask `stone` cho DSC_3025.NEF: kế hoạch báo *"Created object mask for Stone"* nhưng thẻ **Regions** không có gì, vì trước đó giao diện Regions chỉ biết vùng AI cố định (Da, Nền, Người, Quần áo) và vùng tự vẽ `brush`; lớp `object` không có chỗ nào để xem hay chỉnh. Dòng *"Reused object mask: stone, subject_clothing"* cũng liệt kê **mọi** lớp object của Recipe chứ không phải cụm vừa dùng.

Cách sửa:

- `web/src/editor/regions.ts`: `areasOf` gồm cả lớp `object` (thêm `AreaInfo.object`); phạm vi vùng nhận lớp `brush` hoặc `object`, nên `findRegionLayer`, chỉnh Exposure/Warmth/Opacity/Saturation/Vibrance/HSL, Feather, Expand, Invert, nét cọ, Bật/Tắt, Xóa, Đổi tên đều dùng được trên object mask.
- `web/src/editor/ScopeBar.tsx`: object mask hiện như một vùng tên (ví dụ "Stone") với biểu tượng `Scan`.
- `web/src/editor/EditorWorkspace.tsx`: "Hiện vùng" của lớp object đọc mặt nạ cuối từ WASM (nền SAM 3 + nét cọ), không cần nét cọ mới có lớp phủ; biểu ngữ lỗi render tạm thời bị ẩn khi object mask đang tải (`objectsPending`), hết nháy lỗi khoảng 3 giây lúc vừa áp lệnh.
- `crates/edp-api/src/ai_plan.rs` + `web/src/editor/AiPlanView.tsx`: trường `object_mask` trong phản hồi `ai-plan` nêu đúng cụm của câu lệnh (không còn "stone, subject_clothing").

Số đo: `tsc --noEmit` sạch; Vitest **849 đạt** (51 tệp; thêm test object layer trong bộ chọn phạm vi và test vùng object); `cargo test -j 1 -p edp-api --lib` **103 đạt, 0 hỏng**; `web/dist` dựng lại và máy chủ 18195 đã chạy bản mới (SHA-256 `1CECED37558A98F6698BA51A174148FA39DC2576C9594DBEF875A3C8BCDA5F6C`).

## Lỗi sau khi xóa vật thể: "The preview could not be drawn" (2026-12-06)

Chủ dự án dùng cọ xóa vật thể (Remove objects): sau thao tác Editor báo *"The preview could not be drawn. Try changing a value or reload the page."* và phải tải lại trang.

Nguyên nhân: sau khi xóa, proxy đổi nên `useHealedProxy` tải lại mặt nạ AI (`reloadMasks`). `edp-wasm::Editor::set_masks` thay cả bảng mặt nạ bằng bảng mới chỉ có bốn mặt nạ built-in, **xóa object mask `object:<cụm>` đã nạp**; lần render sau lớp object thiếu mask (`LAYER_MASK_MISSING`) và ảnh không vẽ được. Tải lại trang thì phiên mới nạp lại object mask nên hết lỗi.

Cách sửa:

- `crates/edp-core/src/layers.rs`: `set_builtin_masks` chỉ ghi bốn khóa built-in (`skin`, `person`, `background`, `clothes`), giữ mọi khóa khác (object mask của CR-012).
- `crates/edp-wasm/src/editor.rs`: `set_masks` dùng hàm đó thay vì thay cả bảng.
- WASM và `web/dist` dựng lại; máy chủ không cần khởi động lại.

Số đo: `cargo test -j 1 -p edp-core --lib builtin_masks` **1 đạt** (thêm test: object mask còn sau khi đặt mặt nạ built-in, `background` = 1 − `person`); `cargo test -j 1 -p edp-api --lib` vẫn **103 đạt**.

**Giới hạn:** object mask được giữ là mask tính trên ảnh *trước* khi xóa vật thể (không chạy lại SAM 3 sau mỗi nét xóa), nên vùng mask quanh chỗ đã xóa có thể lệch nhẹ.

## Vẽ trên mask đối tượng hoặc mask Quần áo trong Regions bị giật (2026-12-07)

Chủ dự án báo: *"tôi vẽ nét ở tab regions sử dụng paint trong một mask của tab regions ấy thì cực kì lag"*. Đây không phải chuyện SAM 3 chạy lại (vẽ cọ không gọi model) mà là chi phí dựng mặt nạ mỗi khung: lớp nào có nét cọ thông minh (`snap > 0`) bị ép dựng ở lưới **1024**, kể cả trong khung tạm khi kéo. Recipe thật có lớp `auto-clothes` 16 nét/354 điểm (snap 50) nên mỗi khung tốn **61,5 ms** riêng lớp đó, cộng hiệu ứng halo (đang bật) khoảng 228 ms ở lưới đầy đủ.

Đã sửa (chỉ `edp-core` và `edp-wasm`): khung tạm khi kéo vẽ nét thông minh như cọ thường (`Layer::without_snap()`), lưới thô 256; khung cuối sau khi thả vẫn cắt theo biên ở lưới 1024. Chi tiết và số đo ở [GD1d6c3b-results.md](GD1d6c3b-results.md) mục "Lớp đã có nét cọ thông minh khi kéo (2026-12-07)": lớp Quần áo thật **61,54 → 7,20 ms** mỗi khung; e2e `d6c3b` **2/2** trên Chrome và Edge, nét vẽ thêm trên lớp đã có nét snap **12,1 / 15,7 ms** mỗi khung (độ trễ 9,2 / 9,7 ms).

Không đổi API, không đổi Recipe schema, không chạy lại SAM 3. WASM và `web/dist` đã dựng lại; máy chủ thử chỉ cần Ctrl+F5.

Sau đó chủ dự án báo vẽ mask trong Regions thấy **hai lớp phủ** (mặt nạ thật và một lớp hổ phách nhạt hơn): lớp thứ hai là dấu cọ tạm `brush-preview-mask` của `BrushLayer` vẽ lại mọi nét cũ, trùng với `RegionOverlay` đã cập nhật theo Recipe. Đã bỏ cho vùng Regions (`strokePreview={false}`), chỉ giữ cho công cụ Remove; chi tiết ở [GD1d6c3b-results.md](GD1d6c3b-results.md) mục "Một lớp phủ thay vì hai (2026-12-07)".

Tiếp đó chủ dự án báo **"vẫn giật lag quá"** và **"ảnh bị mờ khi vẽ"**. Phần mờ là do khung tạm khi kéo render ảnh thu nhỏ **1/4** (450 px) rồi bị kéo lên khung xem khoảng 890 px. Đã đổi sang ảnh thu **nửa (900 px)**: e2e `d6c3b` đo nét đầu **13,8–14,2 ms**, nét trên lớp đã có snap **14,9–16,8 ms** mỗi khung trên Chrome/Edge (một lượt Chrome thứ hai đo 17,3/20,4 ms do tải máy; bản 1/4 trước đó 12,1–15,7 ms, tức tăng nhẹ 1–4 ms), độ trễ chuột → khung vẽ 6,4–8,9 ms; **còn giật cục bộ** (p95 nét 2 74–92 ms, nghi thu gom rác do mỗi khung cấp ảnh 2,1 MB). Lưới mặt nạ thô giữ 256 (lưới 512 tốn 25,3 ms cho lớp Quần áo thật); khung tạm ở 1800 px đo 44,6 ms nên không dùng. Chi tiết ở [GD1d6c3b-results.md](GD1d6c3b-results.md) mục "Ảnh vẽ tạm 1/2 thay vì 1/4 (2026-12-07)". WASM và `web/dist` dựng lại; máy chủ thử chỉ cần Ctrl+F5. Nếu vừa phóng 100% vừa vẽ vẫn thấy mờ thì bước sau là render đúng vùng đang thấy ở độ phân giải gốc (chưa làm).

## Còn lại

- UI trạng thái sinh/tái sử dụng/thất bại mask đã triển khai; kế hoạch chỉ có object mask nay có thể Apply và có test hồi quy.
- `web/e2e/cr12.spec.ts` đã có Chrome/Edge, Axe và chụp ảnh cục bộ; **chưa chạy thật** vì cần `EDP_CR12_IMAGE` do chủ dự án chỉ định. Phần máy chủ (đăng nhập → tải → auto-edit → `ai-plan` → cache) đã kiểm bằng script riêng, 15/15 đạt (tiếng Anh) và 17/17 (tiếng Việt).
- Playwright/Axe thật và duyệt bằng mắt vẫn `PENDING_OWNER`. Chặn VRAM đã gỡ (bf16, đỉnh 2,15/4,00 GiB); đường CPU vẫn dùng được nếu cần.
- **Giới hạn ngôn ngữ:** SAM 3 chỉ hiểu tên đối tượng **tiếng Anh** ("red car", "cup"); câu dài hoặc câu tiếng Việt chưa dịch trả 0 mask. Câu tiếng Việt nay được dịch trước bằng `llama-server` cục bộ (mục "Dịch cụm đối tượng sang tiếng Anh"); nếu mô hình chưa cấu hình hoặc quá 45 giây thì quay về cụm từ khoá và giao diện vẫn hiện gợi ý tiếng Anh.
- Chưa đánh giá chất lượng segmentation trên ảnh thật (mới đo trên ảnh tổng hợp 320×240).
- Đường `llama-server` chạy sẵn rồi bị dừng trước khi chạy SAM 3 đã đo được: dịch 6,3 giây, dừng mô hình, rồi SAM 3 chạy đủ VRAM (mask 20,5 giây). Chưa đo khi `llama-server` đang xử lý một yêu cầu khác cùng lúc (hàng đợi GPU dùng chung).
- Ảnh proxy 1800 px lớn hơn nhiều so với ảnh tổng hợp 320×240; chưa đo VRAM đỉnh và thời gian trên proxy thật.

## Hướng dẫn duyệt

Chạy `tools\api\start_review_server.ps1` (đặt sẵn `EDP_SAM3_DEVICE=cuda`, `EDP_SAM3_DTYPE=bf16`; đổi thành `cpu` nếu GPU bận). Dùng ảnh tổng hợp hoặc ảnh thử được chủ dự án cho phép; không đưa ảnh người dùng ra ngoài máy.

Trong Editor, thẻ **Ask AI**, gõ câu tạo mask bằng tiếng Anh (`add a mask for the cup`, `create a mask for the red car`) hoặc tiếng Việt (`tạo mask cho chiếc cốc`, `chọn hình chữ nhật đỏ`). Chờ khoảng 15–25 giây cho lần đầu (nạp model + suy luận; câu tiếng Việt thêm 6–10 giây dịch), kiểm tra Recipe có lớp `object`, ảnh xem trước đúng vùng, rồi gửi lại đúng câu đó để thấy cache dùng lại trong dưới 1 giây. Nếu câu tiếng Việt vẫn báo không tìm thấy đối tượng, xem thông báo: nó nêu cụm tiếng Anh đã dùng, để biết mô hình dịch đúng hay sai.

Sau khi áp lệnh, mở thẻ **Regions**: object mask hiện thành một vùng riêng mang tên đối tượng (ví dụ "Stone") cùng các vùng Da/Nền/Người/Quần áo. Chọn vùng đó để chỉnh Exposure, Warmth, Opacity, Saturation, Vibrance, HSL, Feather, Expand, Invert, bật/tắt hoặc xóa, và vẽ thêm/xóa bằng cọ; "Hiện vùng" tô đúng vùng mask. Đây là chỗ để đổi màu/độ sáng của riêng đối tượng vừa tách.
