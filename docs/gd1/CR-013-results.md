# CR-013 — Kết quả thực thi

> Trạng thái: `DRAFT - NOT APPROVED`. Chưa commit.

## Đã thực hiện

- `web/src/editor/BrushLayer.tsx`: gom preview stroke theo `requestAnimationFrame`; pointer up/cancel vẫn flush điểm cuối và giữ một bước Undo cho mỗi nét.
- Giữ nguyên coalesced pointer events, lọc điểm, Add/Erase, Smart và snap ở kết quả cuối.
- `web/src/editor/useRenderLoop.ts`: bỏ bản full đã lỗi thời nhưng vẫn vẽ bản preview half khi kéo để không làm trống canvas/mất mask hiện có.
- `web/src/editor/BrushLayer.tsx`: vị trí con trỏ cập nhật trực tiếp trên DOM, không dùng React state cho từng pointer move.
- `web/src/editor/BrushLayer.tsx`: thêm native SVG cursor để vị trí con trỏ do browser compositor xử lý, không phụ thuộc render WASM.
- `web/src/editor/BrushLayer.tsx` và `EditorWorkspace.tsx`: thêm canvas preview tạm vẽ các stroke đã có và stroke đang kéo; đây là preview, không thay đổi Recipe/server mask.

## Kiểm tra

- `npm test -- --run tests/brush.test.tsx --pool=threads --maxWorkers=1`: **33/33 đạt**.
- `npm test -- --run tests/brush.test.tsx tests/beforeStall.test.tsx --pool=threads --maxWorkers=1`: **39/39 đạt**.
- Sau khi thêm canvas preview: `brush.test.tsx` **33/33 đạt**.
- `npm run typecheck`: **đạt**.
- `npm test -- --pool=threads --maxWorkers=1`: **51 files, 850 tests đạt**.

## Chưa đo/chưa xác nhận

- Chưa đo trực tiếp pointer → state → WASM → canvas trên ảnh chủ dự án.
- Chưa kiểm tra bằng mắt với ảnh có Halo và nhiều lớp Regions.
- Chưa tách lớp preview mask độc lập khỏi render WASM; cần xác nhận sau khi kiểm tra bản build mới.
- Chưa xác nhận bằng mắt độ trễ con trỏ và mask realtime trên ảnh chủ dự án.
- Chưa đánh dấu CR-013 hoàn tất; các mục này vẫn `PENDING_OWNER`.
