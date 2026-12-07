# GĐ1d19 — Chỉnh hàng loạt xử lý riêng từng ảnh: thiết kế

Ngày: 2026-11-26. Nguồn: CR-006 (SRC-022, DEC-040), FR-041, FR-042 (v0.13 nháp). Chủ dự án (trích): "quy trình điều chỉnh hàng loạt ảnh, trong đó cho phép nhập promt để chỉnh ảnh theo yêu cầu (phải thật sự là đọc ảnh sau đó phân tích tình trạng từng ảnh và xử lý trên từng ảnh … chứ không phải là chỉ đọc 1 ảnh rồi đưa ra thông số sau đó áp cho toàn bộ)". Lát ba của CR-006; dùng GĐ1d17 (chủ đề thích ứng) và GĐ1d18 (AI hiểu ảnh, `ai_apply`, vòng kiểm). Thực thi theo chỉ dẫn tự chủ và lời dặn "tự duyệt".

## 1. Nguyên tắc
Mỗi ảnh trong lô đi **toàn bộ đường xử lý của riêng nó**: giải mã lại RAW, phân tích, chủ đề thích ứng (GĐ1d17), hiểu ảnh (mô tả của chính ảnh đó), câu yêu cầu được mô hình đọc **cùng số đo và mô tả của ảnh đó**, đổi thành Recipe, render thử và kiểm. Không có bước nào dùng thông số tính từ ảnh khác.

## 2. Luồng của một lô
Một job `batch` chạy tuần tự trong hàng đợi hiện có (chiếm một chỗ giải mã; GPU dùng cho mô hình), ba pha để mỗi mô hình chỉ nạp một lần trên VRAM 4 GB:
1. **Pha chủ đề** (mỗi ảnh): giải mã lại RAW (`decode_isolated_cancellable`), mặt nạ (`SkinModel`), `auto_edit_adaptive` của chủ đề đã chọn → Recipe A. Không chọn chủ đề: Recipe A = Recipe đã lưu của ảnh (nếu có), không thì Recipe "Trước" (phơi sáng chuẩn hóa). Lưu proxy-render nhỏ để pha 2.
2. **Pha hiểu ảnh** (chỉ khi có câu yêu cầu và có mô hình thị giác): mô tả từng ảnh (đệm của GĐ1d18).
3. **Pha câu yêu cầu** (chỉ khi có câu): mỗi ảnh: `PhotoReport` đo trên **ảnh đã áp Recipe A** + mô tả + câu → mô hình ngôn ngữ (prompt v7) → `ai_apply` → vòng kiểm → Recipe B.
4. Lưu Recipe cuối thành **revision mới** nhãn `batch:<id>` (không ghi đè lịch sử; khôi phục được), tạo lại thumbnail.
Lỗi một ảnh: ghi `failed` kèm mã lỗi, lô đi tiếp (BR-010). Hủy: dừng sau bước hiện tại; ảnh đã xong giữ kết quả. Máy chủ khởi động lại: job `batch` tiếp tục từ ảnh chưa xong.

## 3. Dữ liệu (migration mới)
- `batch(id, user_id, theme_id NULL, theme_version NULL, command NULL, status queued|running|done|cancelled|failed, total, done, failed, created_at, finished_at)`.
- `batch_item(batch_id, image_id, position, status queued|running|done|failed|skipped, revision NULL, report_json NULL, error_code NULL, error_detail NULL, started_at, finished_at)`.
- `report_json` mỗi ảnh: `theme` (luật, `adapt`: số đo trước/sau, đã chỉnh gì), `vision` (mô tả), `ai` (understood, đề xuất đã áp, `checks`), `attention` (danh sách lý do cần xem: kỳ vọng `fail`, số đo chủ đề ngoài khoảng, cảnh báo vùng ngoài, lỗi một phần như không có mô hình thị giác).

## 4. API
- `POST /v1/batches` `{image_ids: [1..25], theme_id?, command? (≤ 300 ký tự)}`; cần ít nhất một trong `theme_id`, `command`; mọi ảnh phải của người dùng và `ready` (ngược lại 422, không tạo gì); câu bị chặn tiêm lệnh thì 422. Trả 202 `{batch_id, job_id}`. Giới hạn 25 ảnh do chủ dự án chốt (DEC-041).
- `GET /v1/batches` (của người dùng, mới nhất trước), `GET /v1/batches/{id}` (lô + từng ảnh + `report_json`), `POST /v1/batches/{id}/cancel`, `POST /v1/batches/{id}/items/{image_id}/retry` (chạy lại một ảnh như một lô một ảnh, cùng chủ đề và câu).
- Xuất cả lô dùng `POST /v1/exports` sẵn có với danh sách ảnh của lô.
- Xóa ảnh: mục của ảnh đó trong lô bị xóa theo.

## 5. Giao diện
- **Thư viện:** chọn nhiều ảnh (đã có cho xuất) → nút **Edit selected (N)** → hộp thoại: chọn chủ đề (có sẵn + My themes, có "Không đổi chủ đề"), ô **câu yêu cầu** (tùy chọn, ví dụ "làm da sáng và ấm hơn, nền tối nhẹ"), dòng thời gian ước tính ("khoảng 40 giây mỗi ảnh"), cảnh báo khi có ảnh đã chỉnh tay ("sẽ tạo phiên bản mới, khôi phục được ở History"), nút **Start**.
- **Trang lô** `/batches/{id}`: thanh tiến độ (n/N, pha hiện tại), lưới ảnh: thumbnail sau, nhãn trạng thái; mỗi ảnh mở rộng được: "AI thấy" (mô tả), "Đã làm" (tóm tắt thay đổi chủ đề + đề xuất AI), kết quả kiểm (đạt / đã sửa / chưa đạt), dấu **Cần xem** khi có `attention`; nút **Open** (vào Editor), **Re-run**. Đầu trang: **Export all**, **Cancel**. Danh sách các lô gần đây ở Thư viện.
- Hai ngôn ngữ EN/VI; theo các quy tắc giao diện của GĐ1d16 (dòng gọn, mở rộng từng mục).

## 6. Tiêu chí
1. Test API: tạo lô (hợp lệ, sai chủ sở hữu, quá 25, không theme và không câu, câu tiêm lệnh), xem, hủy, chạy lại một ảnh, khởi động lại máy chủ giữa lô, xóa ảnh giữa lô.
2. **AC-FR-041-01:** lô 6 ảnh nhiều tình trạng (tối, sáng, ám ấm, ám lạnh, ngược sáng, không người) một chủ đề: 6 Recipe khác nhau từng đôi; số đo ảnh kết quả trong khoảng đích (hoặc có lý do ghi trong `attention`).
3. **AC-FR-041-02:** lô có câu "làm da sáng hơn": ảnh có người có L trung vị vùng da tăng ≥ 0,01; ảnh không người báo "không áp dụng được phần da" và không bị chỉnh toàn ảnh.
4. **AC-FR-041-03/04, FR-042:** e2e Playwright thật (Chrome): chọn 3 ảnh, nhập câu, theo dõi tiến độ tới xong, mở một ảnh vào Editor (Recipe là revision của lô), chạy lại một ảnh, Export all ra ZIP; axe 0 serious/critical ở hộp thoại và trang lô.
5. Thời gian thật mỗi ảnh (bản release, có và không có câu): đo và ghi.
6. Chủ dự án duyệt bằng mắt (`PENDING_OWNER`).

## 7. Rủi ro
- Lô dài (25 ảnh × khoảng 40 s ≈ 17 phút); chỉ một lô chạy một lúc mỗi máy chủ (hàng đợi); xem trước và Editor vẫn dùng được nhưng chậm hơn khi lô chạy.
- Chất lượng hiểu câu của mô hình 4B; vòng kiểm chỉ sửa biên độ.
