# GĐ1d20 đến GĐ1d22 — Hướng dẫn duyệt bằng mắt

Dành cho chủ dự án. Máy chủ thử: **http://127.0.0.1:18195** (dữ liệu `target\review\g1d11\manual`). Nếu cần dựng lại: dừng mọi `edp-api.exe`, rồi `. E:\tools\edp-env.ps1; tools\api\start_review_server.ps1 -Port 18195 -Name g1d11\manual`. Ảnh không rời máy.

## 1. Ba chủ đề (Studio, Dreamy, Neutral)
Bước ② chọn từng chủ đề cho 3–4 ảnh khác nhau (tối, sáng, ngược sáng, chân dung). Xem bảng so sánh sẵn: `target\review\g1d20\compare\*.jpg` (trái cũ, phải mới) và `target\review\g1d20\sheets1\*.jpg`.
- **Studio:** đã đủ sáng và rõ nét chưa?
- **Dreamy:** có "thơ mộng nhẹ" chưa (ánh sáng mịn, tông pastel) hay vẫn mờ? Vầng sáng ở vùng sáng mạnh vừa hay quá tay? (chỉnh được: `intensity` của `theme-glow` trong `themes/dreamy-muse/theme.json`.)
- **Neutral:** đã có bản sắc riêng chưa (bóng đổ hơi xanh lam-lục, vùng sáng ấm)?

## 2. AI làm "da trắng sáng"
Editor → Ask AI, ảnh có người rõ: "làm da người trắng sáng lên", "da trắng hồng tự nhiên", "make her skin brighter". Kiểm: thay đổi nằm ở **vùng da** (dòng "skin" trong danh sách), kết quả kiểm ✓, ảnh sáng lên ở da; không còn báo "không áp được cho da" (nếu còn, ghi lại nguyên câu và ảnh). Ảnh chụp xa (người nhỏ) có thể không đo được da.

## 3. Thư viện mới
Mở Thư viện: khu **Continue editing** (ảnh đã áp chủ đề, mới chỉnh nằm đầu, có chủ đề và "Edited … · Auto/By hand/Batch") và khu **New photos** (Choose theme). Thử: chọn vài ảnh (thanh thao tác hiện ở đầu trang), Edit selected, Export, Delete; kéo thả tệp vào dải trên cùng; thu nhỏ cửa sổ. Có dễ hiểu hơn không? Bố cục còn gì chưa hợp lý?

## 4. Cắt và xoay ảnh
Editor → thẻ **Crop** (giữa Adjust và Regions): chọn 4:5 hoặc 1:1, kéo khung, xoay trái/phải 90°, kéo **Straighten** (hoặc `[` `]`), Reset, Undo. Ở các thẻ khác khung hiện mờ. Chuyển sang bước ③ Result (hoặc Export JPEG) để xem ảnh **đã cắt/xoay thật**; tải lại trang: khung còn nguyên.
- **Lưu ý/giới hạn:** trong Editor ảnh **không xoay** khi chỉnh nghiêng (khung vẽ nghiêng); xoay thật thấy ở Result và khi xuất. Thấy chấp nhận được không?
- Ảnh thu nhỏ ở Thư viện và xem trước của thẻ chọn chủ đề chưa cắt.

Cho trợ lý biết: phần nào ổn, phần nào chưa; tỷ lệ cắt nào cần thêm; có cần ảnh xoay thật trong Editor.
