# GĐ1d24 — Thư viện hai tab và gộp ảnh theo lô: thiết kế

Ngày: 2026-12-04. Nguồn: CR-009 (SRC-027, DEC-048), FR-045 và FR-042 (baseline v0.16 nháp). Chủ dự án (nguyên văn): "thêm thanh tab trên cùng với 2 tab — tab 'chỉnh ảnh' giữ quy trình 4 bước nhưng chỉ hiện 5 ảnh đang chỉnh gần nhất; tab thứ hai liệt kê tất cả ảnh, chia 'đang chỉnh' và 'chưa chỉnh'", cùng năm câu trả lời làm rõ trong CR-009 mục Nguồn. Phạm vi: `crates/edp-api` (một endpoint đọc và một trường trong chi tiết ảnh) và `web/`; không đổi engine, Recipe, WASM, định dạng xuất, `edp-auto`, cơ sở dữ liệu.

## 1. Chẩn đoán

Thư viện hiện tại (GĐ1d21) là một trang phẳng: "Continue editing" (tối đa 8 thẻ rồi "Show all") và "New photos" cùng nằm trên một trang; mỗi ảnh trong lô là một thẻ riêng. Khi một lô 25 ảnh chạy xong, danh sách dài, ảnh đang chỉnh dở bị đẩy xuống, và không có chỗ quay lại danh sách ảnh của lô từ Editor.

## 2. Quyết định thiết kế

### 2.1 Hai tab là hai đường dẫn

- `/library` — tab **Chỉnh ảnh** (`Editing`): bàn làm việc.
- `/library/all` — tab **Tất cả ảnh** (`All photos`).

Hai đường dẫn cùng dựng `LibraryScreen`; thanh tab chỉ do `LibraryScreen` dựng nên không xuất hiện trong Editor, màn chọn chủ đề, màn kết quả hay màn xuất (đúng câu trả lời 4 của chủ dự án). Đường dẫn riêng giữ được nút Back của trình duyệt và liên kết chia sẻ trong nội bộ.

### 2.2 Gộp lô ở máy chủ, không gộp ở trình duyệt

`GET /v1/images` trả từng ảnh và phân trang theo ảnh, nên gộp ở trình duyệt sẽ sai khi một lô bị cắt qua hai trang (một nửa lô ở trang 1, nửa kia ở trang 2) và khi lô có 25 ảnh nhưng trang chỉ 50 ảnh. Vì vậy thêm endpoint đọc chỉ-đọc `GET /v1/library` trả **mục danh sách đã gộp** (ảnh lẻ hoặc lô), hai nhóm và con trỏ riêng. `GET /v1/images` giữ nguyên cho chọn nhiều ảnh để xuất, `BatchDialog` và các nơi khác đang dùng.

### 2.3 Quy tắc gộp (đề xuất kỹ thuật, đúng câu trả lời 2 và 5)

1. Mỗi ảnh thuộc **nhiều nhất một** mục: lô mới nhất chứa ảnh đó (`batch.created_at DESC, batch.rowid DESC`); không thuộc lô nào thì là mục ảnh lẻ.
2. Một lô chỉ hiện khi còn ít nhất một ảnh thành viên (`batch_item` xóa theo ảnh, nên lô rỗng tự biến mất). Lô hủy, đang chạy hay lỗi vẫn hiện.
3. Lô nằm ở nhóm **Đang chỉnh** khi có ít nhất một ảnh thành viên `revision ≥ 1`; ngược lại ở nhóm **Chưa chỉnh**. Cả lô nằm ở đúng một nhóm (kể cả các ảnh thành viên chưa chỉnh).
4. `image_ids` của mục lô là **tất cả** ảnh thành viên theo `batch_item.position` (dùng cho hộp chọn và xuất cả lô). Của mục ảnh lẻ là chính nó.
5. **Ảnh đại diện:** nhóm Đang chỉnh lấy ảnh thành viên có `edited_at` lớn nhất trong các ảnh `revision ≥ 1`; nhóm Chưa chỉnh lấy ảnh thành viên có `created_at` lớn nhất; hòa thì `id` giảm dần. Đây là đề xuất của trợ lý (CR-009 ghi rõ).
6. **Thứ tự:** nhóm Đang chỉnh theo `MAX(edited_at)` của các thành viên giảm dần; nhóm Chưa chỉnh theo `MAX(created_at)` giảm dần; hòa thì khóa mục (`b:<id>` hoặc `i:<id>`) giảm dần.
7. **Số ảnh:** `total_images` của nhóm là tổng số ảnh, `total_items` là số thẻ (để hiện "N ảnh" và "+").

### 2.4 Hợp đồng `GET /v1/library`

- Xác thực như mọi endpoint đọc: cookie `edp_session` hoặc Bearer; lọc `user_id` của phiên (DEC-022); không có phiên → 401. Không thuộc lớp rate limit `write`/`ai`/`export`.
- Tham số: `limit` (mặc định 50, kẹp 1…100, áp cho **mỗi** nhóm), `edited_cursor`, `fresh_cursor` (tùy chọn). Con trỏ dạng `<sort_key>_<group_key>`; `sort_key` là ISO-8601 giây `YYYY-MM-DDTHH:MM:SSZ` (không có `_`), `group_key` là `b:<uuid>` hoặc `i:<uuid>` (uuid không có `_`). Con trỏ sai → 422 `BAD_QUERY` (bản nháp đầu ghi 400; đổi cho khớp quy ước API hiện có: `ApiError::bad_request`, `GET /v1/images?cursor=` và `openapi.yaml` đều dùng 422 cho `BAD_QUERY`).
- Trả 200:

```json
{
  "edited": {
    "total_images": 12,
    "total_items": 7,
    "items": [
      {
        "kind": "batch",
        "image": { "id": "…", "status": "ready", "filename": "…", "width": 6000, "height": 4000,
                   "revision": 3, "theme": { "id": "warm-film", "version": 5 },
                   "edited_at": "…", "edit_label": "batch:…" },
        "image_ids": ["…", "…"],
        "batch": { "id": "…", "total": 12, "done": 12, "failed": 0, "status": "done", "created_at": "…" }
      },
      { "kind": "image", "image": { "…": "cùng dạng `image_json` hiện tại" }, "image_ids": ["…"], "batch": null }
    ],
    "next_cursor": "2026-12-04T09:12:00Z_b:…"
  },
  "fresh": { "total_images": 3, "total_items": 3, "items": [], "next_cursor": null }
}
```

- `image` dùng đúng các trường `image_json` hiện có (thêm `error` khi `status = failed`); mục lô dùng ảnh đại diện.
- `batch.total`, `done`, `failed` đếm lại từ `batch_item` **hiện có** (không dùng cột `total`/`done`/`failed` đã lưu, vì xóa ảnh làm lệch); `status`, `created_at` lấy từ bảng `batch`.
- Không trả `stored_name`, `sha256`, `user_id` (như `image_json` hiện tại).

Cài đặt đề xuất: một CTE trong `store_images.rs` (hoặc tệp mới `store_library.rs`): `member` (ảnh + `revision` + `edited_at` + `group_key`), `grp` (gom theo `group_key`, tính `edited`, `sort_edited`, `sort_fresh`, `n_images`), rồi chọn ảnh đại diện bằng `ROW_NUMBER() OVER (PARTITION BY group_key ORDER BY …)`; hai truy vấn song song cho hai nhóm. Chỉ số hiện có `batch_item(image_id)` và `batch(user_id, created_at DESC)` đủ dùng; không thêm migration.

### 2.5 Chi tiết ảnh có lô

`GET /v1/images/{id}` thêm trường `"batch": {"id": "…", "total": 12, "status": "done"} | null` (lô mới nhất chứa ảnh, `total` đếm lại). Dùng cho liên kết quay lại lô. Không đổi `GET /v1/images` (danh sách).

## 3. Giao diện

### 3.1 Thanh tab (`LibraryTabs`)

- `<nav aria-label="Library sections">` hai liên kết dạng tab: **Editing** → `/library`, **All photos** → `/library/all`; tab đang mở có `aria-current="page"`, gạch chân và màu chữ chính; tab kia màu chữ phụ.
- Bàn phím: Tab tới từng liên kết, Enter mở; không cần roving tabindex (đây là liên kết điều hướng, không phải tabpanel).
- Không hiện đếm trên nhãn tab (tránh tải hai lần); số đếm nằm trong trang.

### 3.2 Tab Chỉnh ảnh (`/library`)

Từ trên xuống:

1. Đầu trang: "Your photos" + đếm `total_images` của cả hai nhóm (kèm `+` khi còn trang).
2. Dải tải lên thu gọn như hiện tại + danh sách tải lên.
3. **Dòng báo ảnh mới:** khi phiên này đã tải lên ít nhất một tệp được nhận (202), hiện `banner` thông tin: "N new photos added · See all photos" (liên kết `/library/all`), nút đóng. Dòng báo chỉ ở tab 1, không chặn thao tác. (Đề xuất: hiện ngay khi nhận tệp, không chờ xử lý xong; nếu ảnh lỗi thì tab 2 vẫn hiện thẻ lỗi.)
4. **Continue editing:** tối đa **5 thẻ** lấy từ `edited.items` (đã gộp lô). Mỗi thẻ như mục 3.4. Trạng thái trống giữ câu hiện tại (`continue.empty`).
5. Liên kết lớn "All photos (N)" → `/library/all`, N là `edited.total_items + fresh.total_items`.
6. `RecentBatches` giữ ở cuối tab 1 (đề xuất: đây là nơi theo dõi lô đang chạy; tab 2 đã có thẻ lô nên bỏ khỏi tab 2).

### 3.3 Tab Tất cả ảnh (`/library/all`)

1. Hai khu, mỗi khu một lưới thẻ đã gộp:
   - **In progress** (`Đang chỉnh`) — nhóm `edited`.
   - **Not edited yet** (`Chưa chỉnh`) — nhóm `fresh`.
2. Mỗi khu có nút "Select all in this section" (chọn các id đang tải), "Load more" khi `next_cursor` khác null; tải thêm chỉ nạp thêm cho khu đó (gọi lại endpoint với con trỏ của khu, bỏ qua nhóm kia).
3. Khu trống: câu ngắn ("Nothing in progress yet." / "No new photos."). Cả hai trống: `EmptyState` hiện có.
4. Thanh chọn nhiều dính đầu trang như hiện tại (Edit selected, Export, Delete, Clear); `BatchDialog` và luồng xuất không đổi. Hộp chọn trên thẻ lô chọn **tất cả** `image_ids`; `checked` khi đủ, `indeterminate` khi một phần.
5. Bỏ giới hạn 8 thẻ và nút "Show all" của `ContinueSection` cũ ở tab 2.

### 3.4 Hai loại thẻ

**Thẻ ảnh lẻ** — giữ nguyên thẻ hiện tại (Continue/`ImageCard`): thumbnail, tên tệp, nhãn chủ đề, dòng "Edited …", nút Open (→ `/images/:id/result`) và Change theme (→ `/images/:id/theme`); ảnh chưa chỉnh có Choose theme, ảnh lỗi có Retry/Delete.

**Thẻ lô** (mới, `BatchCard`):
- Ảnh đại diện làm thumbnail (đổi khi `revision` của ảnh đại diện đổi), huy hiệu **"{n} photos"**, tên lô theo ngày ("Batch · 4 Dec 2026") hoặc tên chủ đề của ảnh đại diện.
- Dòng trạng thái nhỏ (đề xuất, câu hỏi P2 của CR-009): `Queued` / `Processing 3/12` / `Finished` / `Finished · 1 failed` / `Cancelled`. Chỉ hiện `failed` khi lớn hơn 0.
- Một liên kết phủ toàn thẻ (stretched link) tới `/batches/:id`, tên truy cập "Open batch of {n} photos"; hộp chọn nằm trên lớp phủ (z-index) và không kích hoạt liên kết. `data-status` của thẻ lấy theo trạng thái ảnh đại diện để e2e cũ vẫn tìm được; thêm `data-kind="batch"` và `data-batch-id`.
- Không có nút Delete trên thẻ lô (xóa cả lô là thao tác khác, ngoài phạm vi CR-009); muốn xóa thì mở lô và xóa từng ảnh. (Đề xuất, ghi ở mục 6.)

### 3.5 Quay lại lô từ màn chi tiết ảnh

- `ResultScreen`/`EditorWorkspace` và bản không WebGPU (`ServerPreview`) hiện liên kết **"Back to batch (N)"** ở vùng đầu trang khi `image.batch` khác null, trỏ `/batches/:id`; cùng chỗ với liên kết "Change theme".
- `ThemeScreen` không thêm (CR chỉ nêu Editor và màn kết quả).
- `BatchScreen` đã có liên kết mở từng ảnh; không đổi.

## 4. Giữ nguyên để không phá e2e và truy cập

- `/library` vẫn là đường dẫn mặc định sau đăng nhập và sau khi xóa ảnh; giữ `.card`, `data-status`, `data-testid="file-input"`, tên truy cập `Open ` + tên tệp của thẻ ảnh lẻ, vùng `region` tên "Continue editing" ở tab 1.
- Nút "Choose theme", "Change theme", "Open" giữ tên truy cập chứa chữ hiển thị (axe `label-content-name-mismatch`).
- Ảnh tải lên trong phiên vẫn được đưa vào danh sách ngay (`addImage`) như hiện tại; với tab 1, ảnh mới chỉ hiện qua dòng báo + tab 2.
- Thẻ lô dùng `data-kind="batch"`; e2e cũ đếm `.card` ở `/library` phải chuyển sang `/library/all` khi cần thấy ảnh chưa chỉnh (ghi rõ trong plan).
- Không cuộn ngang ở 768/1024/1280/1440 px; thanh tab không che thanh hành động dính.

## 5. Tiêu chí

1. Máy chủ: test mới `crates/edp-api/tests/library.rs` cho: gộp lô (một thẻ, `total`, `image_ids` theo thứ tự), nhóm theo `revision` (lô có một ảnh đã chỉnh nằm ở `edited` cùng các ảnh chưa chỉnh), ảnh đại diện đúng quy tắc, thứ tự, con trỏ từng nhóm (không lặp, không sót khi lô cắt qua trang), ảnh thuộc nhiều lô lấy lô mới nhất, xóa ảnh làm giảm `total`/biến mất lô rỗng, lọc theo người dùng (người khác 401/không thấy), `GET /v1/images/{id}` có `batch` đúng; `cargo test -p edp-api --test library` và `--lib` đạt.
2. `docs/api/openapi.yaml` thêm `GET /v1/library` và trường `batch` của `GET /v1/images/{id}`; `docs/data/data-model.md` ghi chú không đổi bảng, chỉ thêm truy vấn đọc.
3. Web: Vitest cho `LibraryTabs` (hai liên kết, `aria-current`), tab 1 tối đa 5 thẻ + dòng báo + liên kết "All photos", tab 2 hai khu và "Load more" riêng, thẻ lô (số ảnh, trạng thái, liên kết), hộp chọn lô (đủ/một phần), liên kết "Back to batch"; toàn bộ Vitest đạt.
4. Playwright thật (Chrome và Edge, RAW thật): bài mới `d24.spec.ts` tạo lô bằng luồng hiện có, kiểm tab 2 chỉ có **một** thẻ lô kèm đúng số ảnh, mở lô, mở một ảnh, "Back to batch" quay lại đúng lô, tab 1 hiện tối đa 5 thẻ và liên kết sang tab 2; các bài cũ đã cập nhật đường dẫn; axe 0 serious/critical ở hai tab và thẻ lô.
5. Trợ lý chụp 1440×900 hai tab (có ít nhất một lô) và ghi nhận xét vào tài liệu kết quả; chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 6. Câu hỏi cho chủ dự án (không chặn thực thi)

1. (P2) Thẻ lô có hiện trạng thái lô và số ảnh lỗi không? Đề xuất: có, một dòng nhỏ (mục 3.4).
2. (P2) Hộp chọn trên thẻ lô chọn cả lô để xuất/tạo lô mới? Đề xuất: có (mục 3.3).
3. (P3) Có giữ khối "Recent batch edits" ở tab 1 không? Đề xuất: giữ ở tab 1, bỏ ở tab 2 (mục 3.2).

## 7. Giới hạn

- Gộp lô là gộp theo **lô mới nhất**; ảnh đã chỉnh tay sau khi chạy lô vẫn nằm dưới thẻ lô (đúng lựa chọn của chủ dự án, CR-009 mục Rủi ro).
- `GET /v1/library` tính toán bằng truy vấn gộp; chưa đo thời gian trên thư viện rất lớn (hàng chục nghìn ảnh). Với quy mô khoảng 10 người (DEC-004) dự kiến đủ nhanh; nếu chậm sẽ thêm bảng đệm ở lát sau.
- Thẻ lô không tự cập nhật ảnh đại diện khi chỉ một ảnh thành viên đổi Recipe mà ảnh đó không phải ảnh đại diện; lần tải lại danh sách sẽ tính lại.
- Không có nhập/xuất bố cục tab; không có tùy chọn số thẻ ở tab 1 (cố định 5).
