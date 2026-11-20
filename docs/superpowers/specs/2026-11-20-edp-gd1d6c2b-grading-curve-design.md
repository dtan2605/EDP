# GĐ1d6c2b — Color grading và Đường cong trong Editor

Ngày: 2026-11-20. Trạng thái: **bản nháp, duyệt theo chỉ dẫn tự chủ của chủ dự án (2026-11-20)**; chủ dự án đọc lại khi duyệt bằng mắt. Dựa trên: spec d6c2a ([2026-11-17-edp-gd1d6c2a-detail-hsl-design.md](2026-11-17-edp-gd1d6c2a-detail-hsl-design.md)), `docs/ux/ui-ux.md` mục 3, `docs/specs/recipe-theme.md`, `crates/edp-engine/src/reference/{coloradj.rs, curve.rs}`. Không đổi baseline BRD, SRS, Diagrams (v0.10 APPROVED): d6c2b là phần còn lại của FR-014 (chỉnh tay đầy đủ) mà d6c1 và d6c2a chưa làm.

## 1. Mục tiêu và phạm vi

**Chọn việc này vì:** engine, Recipe schema và API **đã hỗ trợ** `color.grade` (3 bánh xe theo vùng sáng, `blending`, `balance`; GĐ1b2) và `tone.curve` (monotone cubic Fritsch-Carlson, 2 đến 32 điểm; GĐ1a), nhưng Editor chưa có điều khiển (d6c1, d6c2a ghi rõ "d6c2b"). Chỉ làm phần `web/`: **không đổi Rust, shader, API, schema, `edp-wasm`**. Các việc mở khác (d6c3c cần đổi engine và golden; lệnh câu chữ, chủ đề cá nhân, HTTPS, "chỉnh chi tiết auto-edit" chủ dự án chưa nêu cụ thể) để sau.

**Trong phạm vi:**
1. Nhóm mới **Color grading** (thu gọn được như HSL, Detail): ba bánh xe **Shadows, Midtones, Highlights** (mỗi bánh: đĩa chọn màu + ba thanh Hue, Saturation, Luminance) và hai thanh **Blending**, **Balance**.
2. **Đường cong** trong nhóm **Tone**: khung vẽ kéo điểm trực tiếp (thêm, kéo, xóa điểm; bàn phím), nút Reset.
3. Tài liệu, test, e2e.

**Ngoài phạm vi:** LUT (hoãn), chỉnh grading hoặc đường cong **theo vùng** (lớp vùng không có `curve`, `grade`: `recipe-theme.md` mục 3), đường cong riêng từng kênh RGB, histogram, đổi engine hoặc công thức grading.

## 2. Dữ liệu và điều khiển (`recipeEdit.ts`)

Recipe giữ nguyên định dạng: `color.grade.{shadows,midtones,highlights}.{hue,sat,lum}`, `color.grade.blending`, `color.grade.balance`, `tone.curve.points` (mảng `[x, y]`).

| Điều khiển | Đường trong Recipe | Khoảng | Bước | Mặc định |
|---|---|---|---|---|
| `grade-<bánh>-hue` | `color.grade.<bánh>.hue` | 0…360 | 1 | 0 |
| `grade-<bánh>-sat` | `color.grade.<bánh>.sat` | 0…100 | 1 | 0 |
| `grade-<bánh>-lum` | `color.grade.<bánh>.lum` | −100…+100 | 1 | 0 |
| `gradeBlending` | `color.grade.blending` | 0…100 | 1 | 50 |
| `gradeBalance` | `color.grade.balance` | −100…+100 | 1 | 0 |

(Khoảng theo `crates/edp-core/src/recipe.rs`.) Mở rộng `ControlId`, `CONTROLS`, `ControlGroup` (thêm `'grade'`), `groupModified` (dấu chấm "có thay đổi") và `setControl`/`resetControl` bằng cùng cơ chế đã dùng cho HSL ở d6c2a (đặt về mặc định **ghi giá trị mặc định**, không xóa khóa; Recipe có giá trị mặc định cho cùng ảnh). Thêm `setControls(r, [[mã, giá trị], ...])` (một thao tác đổi nhiều giá trị: đĩa màu đặt hue và saturation cùng lúc, Reset), `resetWheel`, `resetGrading`.

**Đường cong:** hàm mới trong `web/src/editor/curve.ts`: `evalCurve(points, x)` (cài lại đúng thuật toán Fritsch-Carlson của `crates/edp-engine/src/reference/curve.rs`; ngoài [x đầu, x cuối] giữ hằng), `isIdentity(points)` (đúng 2 điểm `[0,0]` và `[1,1]`), `addPoint`, `movePoint`, `removePoint`, `setCurve` (ghi `tone.curve.points` làm tròn 4 chữ số thập phân; đường chéo thì **xóa khóa `curve`** để Recipe không đổi). Quy tắc điểm: tối thiểu 2, tối đa 32; hai điểm đầu và cuối **khóa x** (chỉ đổi y); điểm giữa có x cách hàng xóm tối thiểu **0,01** và y trong [0, 1]; mọi điểm kẹp trong [0, 1]. Recipe nạp từ chủ đề có thể có điểm đầu hoặc cuối với x ≠ 0 hay 1: giữ nguyên x hiện có.

## 3. Giao diện

### 3.1 Nhóm Color grading
- Tiêu đề nhóm **Color grading**, thu gọn như HSL và Detail (đóng sẵn, nhớ trong `localStorage` khóa `edp.editor.groups`, chấm "has changes" khi có giá trị khác mặc định); đặt sau HSL, trước Detail.
- Mỗi **bánh xe** là một thẻ có tên (Shadows, Midtones, Highlights), **đĩa chọn màu** (SVG vuông 128 px: góc = hue, bán kính = saturation; tâm là 0; chấm đánh dấu tại vị trí hiện tại; **kéo chuột trên đĩa** đặt hue và saturation cùng lúc, đi qua đường kéo như thanh trượt: kéo là bản tạm, thả là lưu một bước Undo), ba thanh **Hue**, **Saturation**, **Luminance**, và nút **Reset** của bánh (đặt cả ba về 0). **Nhấp đúp** lên đĩa = đặt hue và saturation về 0.
- Đĩa **chỉ là phần bổ sung bằng chuột**; mọi giá trị đều chỉnh được bằng ba thanh (có nhãn, nhập số, mũi tên): đĩa `aria-hidden`. Màu đĩa tô theo **cùng quy ước hue của engine** (góc Oklab: `a = cos`, `b = sin`; `apply_grade` ở `coloradj.rs`) với L = 0,75, độ rực tối đa tại viền; màu ngoài gam sRGB bị kẹp (chỉ là minh họa, nên khai báo "gần đúng").
- Hai thanh toàn nhóm **Blending** (0…100, mặc định 50) và **Balance** (−100…+100) ở dưới ba bánh; nút **Reset grading** đặt cả nhóm về mặc định.
- Kéo bất kỳ điều khiển grading đi qua đường kéo chung (khung tạm 900 px **bỏ phần chi tiết** như thanh ngoài Detail; thả thì render đầy đủ).

### 3.2 Đường cong (trong nhóm Tone, dưới năm thanh)
- Khối **Curve**: khung SVG vuông 240 px (lưới 4 × 4, đường chéo nhạt, **đường cong** vẽ bằng `evalCurve` lấy mẫu 64 điểm, các **điểm** là chấm tròn 14 px).
- **Nhấn vào chỗ trống** thêm điểm tại đó (đến 32 điểm; hết chỗ thì báo "The curve has the maximum of 32 points."); **kéo điểm** đổi vị trí (có ràng buộc ở mục 2); **nhấp đúp điểm** hoặc **Delete/Backspace khi điểm đang chọn** xóa điểm giữa (điểm đầu, cuối không xóa được).
- Mỗi điểm là nút có thể focus (`role="slider"`, `aria-label` "Curve point N of M", `aria-valuetext` "input 0.50, output 0.62"): **phím mũi tên** di chuyển 0,01 (Shift: 0,05; điểm đầu, cuối chỉ lên xuống); Delete xóa. Ô số **Input** và **Output** của điểm đang chọn (0…1, hai chữ số thập phân) để nhập chính xác.
- Nút **Reset curve** xóa khóa `curve` (về đường chéo). Tiêu đề nhóm Tone có chấm "has changes" khi có đường cong khác đường chéo.
- Kéo điểm đi qua đường kéo chung (bản tạm khi kéo, một bước Undo khi thả).

### 3.3 Chung
- EN và VI (khoảng 25 khóa mới), `check:i18n` khớp; axe 0 vi phạm nghiêm trọng; không tràn ngang ở 768, 1024, 1280, 1440 px; bảng thanh kéo vẫn cuộn trong khung như d6c2a.
- Không đổi lệnh gọi WASM (`render`, `layerMask`), không đổi Recipe khi không chỉnh.

## 4. Kiểm chứng và tiêu chí nghiệm thu

Số liệu chỉ lấy từ lệnh đã chạy; tiêu chí duyệt bằng mắt là của chủ dự án.

1. **Dữ liệu:** thanh grading đặt đúng đường Recipe, kẹp về khoảng, Reset đặt về mặc định (Blending 50); điểm cong đúng quy tắc mục 2; đường chéo thì không có khóa `curve` (Vitest thuần).
2. **`evalCurve` khớp Rust:** giá trị đối chiếu **lấy từ lệnh chạy** `eval_curve` của Rust cho bộ điểm cố định (kể cả đường cong S, đoạn phẳng, đoạn dốc, điểm đầu cuối khác 0 và 1) và so với `evalCurve` TypeScript trong Vitest: lệch tối đa ≤ 1e-9.
3. **Đĩa:** chuyển điểm trỏ ↔ (hue, saturation) đúng (kể cả tâm, viền, ngoài viền kẹp; góc 0, 90, 180, 270) (Vitest thuần); kéo đĩa phát ra `drag` rồi `commit` đúng một bước Undo (Vitest với Editor giả).
4. **Đường cong tương tác:** thêm, kéo, xóa điểm, khóa x của hai đầu, khoảng cách 0,01, tối đa 32, bàn phím, Reset, đường chéo thì không có khóa `curve` (Vitest).
5. **Hồi quy:** Vitest cũ vẫn đạt (264 cộng test mới), `tsc`, `check:i18n`, `vite build`, kiểm giấy phép (không thêm gói), kiểm tương phản; **Rust không đổi** nên `cargo test --workspace` chỉ cần chạy lại trước khi đóng (không đổi kết quả).
6. **e2e thật** (Chrome và Edge, RAW thật, `run_e2e_web.ps1 -RawCount 3`): đặt grading qua thanh và qua đĩa, Recipe lưu đúng đường, ảnh đổi (độ sáng và màu vùng bóng đổi theo hướng đã chọn), kéo điểm đường cong đổi độ sáng đúng chiều, Editor (WASM) **khớp xem trước máy chủ** (`blocks4` trung bình ≤ 1, p95 ≤ 3), Undo từng bước, tải lại trang giống hệt, xuất JPEG; kéo liên tục `sizeSpreadPx` 0; axe 0 serious; không mạng ra ngoài; log máy chủ sạch. Mọi test d6c1 đến d6c3b2 vẫn đạt.
7. **Tốc độ:** ghi nhận số lần vẽ trong khi kéo đĩa và điểm cong (không ngưỡng đặt trước).
8. **Duyệt bằng mắt của chủ dự án** theo hướng dẫn riêng.

## 5. Giới hạn và rủi ro (khai báo trước)

- Màu đĩa là minh họa gần đúng (kẹp gam sRGB); ảnh mới là chuẩn.
- `evalCurve` là bản TypeScript cài lại (đối chiếu số với Rust như tiêu chí 2); engine vẫn dựng bảng 1024 và nội suy tuyến tính trên bảng, nên đường vẽ và ảnh có thể lệch rất nhỏ (không nhìn thấy).
- Khoảng cách điểm 0,01, kích thước đĩa 128 px và khung cong 240 px, bước phím 0,01 và 0,05, màu đĩa là đề xuất của trợ lý.
- Đường cong chỉ một đường cho độ sáng (đúng engine); chưa có đường cong theo kênh.
- Chưa thử cảm ứng, trình đọc màn hình thật; không HTTPS.
- Nhóm Tone dài hơn: bảng thanh kéo cuộn.

## 6. Kế hoạch triển khai (tóm tắt; chi tiết ở plan)

Controller viết và kiểm chứng mã ở thư mục thử `E:\tools\probe\gd1d6c2b` (bản chép của dự án sau d6c3b2), Haiku 5.5 chép theo bảng băm và chạy lệnh theo plan, controller kiểm lại độc lập. Thứ tự: (1) `curve.ts`, mở rộng `recipeEdit.ts` + Vitest thuần (kèm lấy giá trị đối chiếu Rust); (2) `GradeWheel`, `GradingGroup`, `CurveEditor` và nối vào `EditorWorkspace` + i18n + Vitest giao diện; (3) e2e + đo; (4) tài liệu, kết quả, hướng dẫn duyệt.
