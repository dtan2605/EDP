# Triển khai và vận hành — EDP

Phiên bản 0.1 · 2026-11-08 · Trạng thái: nháp. Phần cứng, tên miền, nhà cung cấp hạ tầng chưa được xác định (câu hỏi mở trong SRS). Các con số kích thước là **Đề xuất** để kiểm chứng ở GĐ0.

## 1. Môi trường

| Môi trường | Mục đích | Ghi chú |
|---|---|---|
| dev | Lập trình viên | Docker Compose, có thể không GPU (CPU fallback) |
| ci | Build + test | Cần runner có GPU hoặc chạy CPU fallback cho golden image |
| prod | Một máy chủ có GPU | Phục vụ 1–20 user |

Không có môi trường staging riêng ở MVP; nếu có thể, dùng một bản prod thứ hai cấu hình thấp hơn để thử nâng cấp LibRaw/model.

## 2. Thành phần chạy

| Dịch vụ | Mô tả | Cổng |
|---|---|---|
| `edp-api` | Rust, axum; chứa worker (job queue) | 8080 (nội bộ) |
| `web` | Tệp tĩnh (bundle React, `edp-engine.wasm`, shader) qua reverse proxy | 443 |
| Reverse proxy | TLS, nén, giới hạn kích thước upload, WebSocket | 443 |
| Lưu trữ | Thư mục dữ liệu trên đĩa (volume) hoặc S3 tương thích | — |
| DB | SQLite trong volume | — |

Tất cả có thể chạy bằng một `docker compose`. Reverse proxy: lựa chọn chưa chốt (ví dụ Caddy hoặc nginx); phải cấu hình HTTPS vì WebGPU yêu cầu bối cảnh bảo mật (secure context).

## 3. GPU trong container

| Mục | Cấu hình |
|---|---|
| Driver | NVIDIA driver trên host; NVIDIA Container Toolkit |
| Quyền | Biến môi trường `NVIDIA_DRIVER_CAPABILITIES` phải bao gồm khả năng đồ họa/tính toán để wgpu thấy Vulkan |
| Vulkan | ICD của NVIDIA được mount bởi toolkit; kiểm tra bằng công cụ liệt kê thiết bị Vulkan trong container |
| Backend wgpu | Chọn Vulkan (Linux); cho phép ép bằng biến môi trường để gỡ lỗi |
| CPU fallback | Cài Mesa Vulkan trình điều khiển phần mềm (lavapipe); engine tự chuyển khi không tìm thấy thiết bị GPU, ghi cảnh báo. (Áp dụng cho phương án Linux/Docker; trên Windows native theo ADR-009 dùng WARP, Microsoft Basic Render Driver.) |
| ONNX Runtime | Bản có CUDA Execution Provider phù hợp phiên bản CUDA/driver; kiểm tra tương thích trước khi chốt |

Các chi tiết cấu hình (tên biến, gói) phải được kiểm tra thực tế ở spike S-2; không coi là đã đúng khi chưa chạy.

## 3A. Máy hiện có của dự án (Windows) — thay thế một phần mục 2 và 3

Cấu hình đã cung cấp (SRC-005): AMD Ryzen 5 5600H, RAM 24GB, GPU NVIDIA RTX 3050 Laptop 4GB cùng GPU tích hợp AMD Radeon, Windows 64-bit, ổ trong 238GB đã dùng 204GB, thêm ổ ngoài hơn 250GB. Đây là máy xách tay; có dùng làm máy chủ vận hành hay chỉ để phát triển là Q-018.

| Vấn đề | Đề xuất | Cần kiểm chứng |
|---|---|---|
| Docker + GPU | **Chạy native trên Windows**, không đóng gói GPU worker vào Docker. Docker Desktop chạy container Linux trong WSL2; việc cho wgpu thấy GPU qua Vulkan trong WSL2 không chắc hoạt động tốt | Spike S-2 |
| Backend wgpu | DirectX 12 trên Windows (hoặc Vulkan). Phải chọn đúng GPU NVIDIA, không phải GPU tích hợp AMD: yêu cầu adapter hiệu năng cao và kiểm tra tên thiết bị khi khởi động, ghi vào log | S-2 (máy có hai GPU, chế độ lai) |
| ONNX Runtime | Trên Windows có hai hướng: CUDA (cần đúng phiên bản CUDA và cuDNN) hoặc DirectML (chạy trên mọi GPU DX12). Chọn sau khi đo | S-4 |
| VRAM 4GB | Ảnh 26MP f16 3 kênh ≈ 156MB mỗi buffer; vài buffer trung gian vẫn còn dư; vẫn dùng tile để an toàn và để chạy được ảnh lớn hơn sau này. Mask AI và engine không chạy cùng lúc trên GPU | S-2, S-5 |
| Máy xách tay làm máy chủ | Cắm điện, tắt chế độ ngủ, làm mát đủ; mất điện hay đóng nắp là dừng dịch vụ. Nên dùng một máy cố định khi có 10 người dùng hằng ngày | Q-018 |
| Hàng đợi | Một job GPU tại một thời điểm; decode RAW (CPU) song song | Đo ở GĐ1 |
| Reverse proxy, HTTPS | Cần HTTPS thật cho WebGPU ở máy khác trong mạng; chứng chỉ nội bộ hoặc tên miền riêng; `localhost` được xem là bối cảnh an toàn nên chạy thử trên chính máy này không cần HTTPS | GĐ2 |

### Kế hoạch đĩa

Ổ trong còn trống khoảng 34GB (238 − 204). Ước lượng nhanh cho ảnh 26MP (Đề xuất):

| Dữ liệu | Kích thước mỗi ảnh | Ghi chú |
|---|---|---|
| RAW gốc | Khoảng 25 đến 40MB | Lưu trên ổ ngoài |
| Linear f16 đầy đủ | Khoảng 156MB | Chỉ cache theo LRU, có thể tạo lại; không lưu cho mọi ảnh |
| Proxy 2MP f16 | Khoảng 12MB | Lưu cho mọi ảnh đang chỉnh |
| Thumbnail | Rất nhỏ | |

Một trăm ảnh với linear đầy đủ ≈ 15,6GB, gần một nửa chỗ trống trên ổ trong. Vì vậy: RAW gốc trên ổ ngoài; cache linear có hạn mức cứng (ví dụ 10GB, Đề xuất) và dọn theo LRU; chỉ giữ proxy lâu dài. Tốc độ ổ ngoài (HDD hay SSD) chưa biết; ổ HDD sẽ làm chậm đọc RAW lúc decode.

## 4. Kích thước phần cứng (Đề xuất, xem mục 3A cho máy hiện có)

| Tài nguyên | Điểm xuất phát | Lý do |
|---|---|---|
| VRAM | Từ 8GB | Ảnh 100MP f16 3 kênh ≈ 600MB, cộng buffer trung gian và mask; tile giúp giảm nhu cầu |
| RAM | Từ 32GB | Decode RAW lớn + nhiều job |
| Đĩa | NVMe; dung lượng theo hạn mức user × số user + cache | RAW 100MP thường có kích thước lớn; tile linear f16 lớn hơn RAW gốc |
| CPU | Nhiều nhân | Decode RAW chạy song song với GPU |

Số liệu thật sau GĐ0; không cam kết đến lúc đó.

## 5. Cấu hình (biến môi trường)

| Biến | Ý nghĩa |
|---|---|
| `EDP_DATA_DIR` | Thư mục dữ liệu mặc định (**mặc định `data` tương đối theo thư mục chạy: nên đặt đường dẫn tuyệt đối khi vận hành**, nếu không sẽ tạo `data\` ở thư mục hiện tại). Quản trị đổi được nơi lưu RAW gốc, bộ nhớ đệm và nơi sao lưu trong giao diện quản trị (UC-013, DEC-026); các giá trị đó lưu trong cơ sở dữ liệu, biến này chỉ là giá trị khởi đầu |
| `EDP_BACKUP_DIR` | Nơi sao lưu mặc định khi chưa cấu hình; sao lưu hằng ngày (Đề xuất, ASM-013) |
| `EDP_SESSION_IDLE_SECONDS` | Hết hạn phiên khi không hoạt động; mặc định 28800 (8 giờ, DEC-029) |
| `EDP_AUDIT_RETENTION_DAYS` | Thời hạn giữ nhật ký hoạt động; mặc định 90 (DEC-029) |
| `EDP_DB_PATH` | Đường dẫn SQLite |
| `EDP_MAX_UPLOAD_BYTES` | Giới hạn kích thước một tệp RAW; mặc định 209715200 (200 MiB, chủ dự án chốt ở GĐ1d5b) |
| `EDP_USER_QUOTA_BYTES` | Hạn mức RAW gốc mặc định mỗi người dùng thường; mặc định 5368709120 (5 GiB, chủ dự án chốt); tài khoản quản trị không giới hạn; `user.quota_bytes` riêng ưu tiên |
| `EDP_MAX_DECODE_JOBS` | Số job giải mã RAW (CPU; `ingest` và `auto_edit` cộng lại) chạy song song; mặc định 2 (đề xuất của trợ lý). **Đổi tên từ `EDP_MAX_INGEST_JOBS` ở GĐ1d5c; tên cũ không còn được đọc.** **Máy thiếu bộ nhớ ảo thì đặt 1**: đã thấy `RAW_DECODE_LIMIT` khi bộ nhớ ảo trống dưới khoảng 3 GB (GĐ1d5b, điểm lệch 8). Mỗi giải mã chiếm đỉnh khoảng 1,4 GiB |
| `EDP_RAW_CLI` | Đường dẫn `edp-raw-cli.exe`; mặc định nằm cạnh tệp chạy `edp-api`; `edp-api serve` thoát mã 2 nếu không thấy (GĐ1d5b) |
| `EDP_EXPORT_TTL_SECONDS` | Hạn tệp xuất tính bằng giây; mặc định 604800 (7 ngày, FR-031). Tác vụ nền dọn gói quá hạn khi khởi động rồi mỗi giờ (xóa thư mục `exports/<id>/`, đặt `expired`); quá hạn thì tải trả 410 (GĐ1d5d) |
| `EDP_MAX_GPU_JOBS` | Số job `export` chạy cùng lúc; mặc định 1 (GPU 4 GB). Mỗi job `export` còn chiếm một chỗ của `EDP_MAX_DECODE_JOBS` (GĐ1d5d) |
| `EDP_AUTO_CLI` | Đường dẫn `edp-auto.exe` (bản **release**; chế độ `render` và `probe`); mặc định nằm cạnh tệp chạy `edp-api`; `edp-api serve` thoát mã 2 nếu không thấy (kiểm sau khi nạp mô hình; GĐ1d5d) |
| `EDP_EXPORT_TIMEOUT_SECONDS` | Giới hạn thời gian một job xuất; mặc định 900 (đề xuất của trợ lý; đo thật 10 đến 40 giây mỗi ảnh) |
| `EDP_EXPORT_MEM_LIMIT_BYTES` | Giới hạn bộ nhớ cam kết của tiến trình `edp-auto` bằng Job Object; mặc định 12884901888 (12 GiB; đo thật đỉnh 2,8 GiB, Vulkan chạy được dưới giới hạn này) |
| `EDP_DECODE_TIMEOUT_SECONDS`, `EDP_DECODE_MEM_LIMIT_BYTES` | Giới hạn subprocess decode; mặc định 600 giây và 12884901888 (12 GiB), lấy từ `edp-auto` (GĐ2e) |
| `EDP_MODEL_DIR` | Thư mục model ONNX; mặc định `models` cạnh tệp chạy `edp-api`; cần `selfie_multiclass_256x256.onnx` (kiểm SHA-256 trong `SkinModel::load`). `edp-api serve` nạp model trước khi mở cơ sở dữ liệu và **thoát mã 2** nếu thiếu hoặc sai băm (GĐ1d5c) |
| `EDP_LOG_LEVEL` | Mức log (mặc định `info`) |
| `EDP_BIND` | Địa chỉ:cổng `edp-api` nghe (GĐ1d5a); mặc định `127.0.0.1:8080` (chỉ trong máy); muốn nhóm vào từ máy khác phải đặt `0.0.0.0:<cổng>` rõ ràng và **phải có HTTPS trước** (HTTPS chốt ở d6) |
| `EDP_COOKIE_SECURE` | `true` bật cờ `Secure` của cookie phiên khi có HTTPS (GĐ1d5a); mặc định `false` |
| ~~`EDP_URL_SIGNING_KEY`~~ | **Bỏ ở GĐ1d5d:** tệp xuất tải bằng cookie phiên của chủ gói, không có URL ký |
| `EDP_WEB_DIR` | Thư mục giao diện đã build mà `edp-api` phục vụ cùng nguồn gốc (GĐ1d6a); mặc định `web/dist` (tương đối theo thư mục chạy: nên đặt đường dẫn tuyệt đối khi vận hành). Không có `index.html` trong đó thì `edp-api` chỉ chạy API (không báo lỗi) |
| `EDP_MAX_PREVIEW_JOBS` | Số lần render xem trước (CPU) chạy cùng lúc (GĐ1d6b; `GET /v1/images/{id}/preview` và `.../theme-preview/{theme_id}`); mặc định 2 (đề xuất của trợ lý, chưa hiệu chuẩn), tối thiểu 1; yêu cầu thừa chờ chỗ và bị bỏ nếu trình duyệt ngắt. Mỗi lần render dùng một lõi CPU khoảng 9 giây ở 640 px và 37 giây ở 1280 px (S-9), nên đặt thấp nếu máy còn phải giải mã RAW song song |

Secret lấy từ cơ chế secret của nền tảng, không đóng gói vào image hay commit vào kho.

**Build và kiểm giao diện (GĐ1d6a).** Cần Node 24 và npm. Từ gốc dự án: `cd web`, `npm ci` (cache npm đặt `npm_config_cache` ở ổ E nếu ổ C hẹp), `npm run build` (gồm kiểm kiểu; sinh `web\dist`), `npm test` (Vitest). **Từ GĐ1d6c1** giao diện nhúng `edp-wasm`: `npm run build` tự chạy trước đó `npm run build:wasm` (`web/scripts/build-wasm.mjs`: `cargo build -p edp-wasm --target wasm32-unknown-unknown --release` rồi `wasm-bindgen --target web --out-dir web/src/wasm/pkg`; cần target `wasm32-unknown-unknown` và `wasm-bindgen-cli` đúng bản 0.2.130 trong PATH, sau `. E:	ools\edp-env.ps1`). Thư mục `web/src/wasm/pkg` là **đầu ra sinh ra**, không nằm trong kho: **phải có trước khi chạy typecheck hoặc `npm test`** (mã import nó), nên trên bản chép mới hãy chạy `npm run build:wasm` trước; `edp-api` phục vụ `.wasm` trong `web/dist/assets`. Editor cần trình duyệt có WebGPU (Chrome, Edge); không có thì giao diện dùng ảnh do máy chủ render và khóa thanh kéo. Chạy `edp-api serve` với `EDP_WEB_DIR` trỏ tới `web\dist` rồi mở `http://127.0.0.1:8080/`. Kiểm trên máy chủ thật bằng Chrome và Edge đã cài: `powershell -NoProfile -File tools\web\run_e2e_web.ps1 [-RawCount N]` (dựng, mở máy chủ cổng 18090, chạy Playwright; kết quả ở `target\review\g1d6a\e2e\`). Kiểm giấy phép gói npm: `node tools\web\check_licenses.cjs`; kiểm tương phản: `node tools\web\check_contrast.cjs`. **HTTPS chưa có** (chốt ở d6d): chỉ chạy `EDP_BIND=127.0.0.1:...` trong máy (chủ dự án xác nhận ngày 2026-11-16 chỉ cần thử trên máy này; `localhost` là bối cảnh an toàn của trình duyệt); mở ra máy khác phải có HTTPS trước, cách cấp chứng chỉ (proxy ngược hay TLS trong `edp-api`; CA nội bộ hay tên miền) chưa chốt.

## 6. CI/CD

1. `cargo fmt`, `cargo clippy`, `cargo test` (đơn vị + golden image trên CPU backend).
2. Build `edp-wasm` bằng `wasm-bindgen`; chạy golden image trong trình duyệt headless có WebGPU nếu runner cho phép.
3. Build frontend, chạy Playwright E2E.
4. Quét phụ thuộc: lỗ hổng và giấy phép (ví dụ `cargo audit`, `cargo deny`).
5. Build image Docker; gắn tag theo phiên bản; ghi phiên bản engine, LibRaw, model ONNX vào nhãn image.
6. Triển khai thủ công có xác nhận ở MVP; tự động hóa khi quy trình ổn định.

## 7. Sao lưu và khôi phục

| Dữ liệu | Sao lưu | Khôi phục |
|---|---|---|
| SQLite | Backup an toàn định kỳ (backup API hoặc `VACUUM INTO`) | Thay file DB, chạy migration |
| RAW gốc | Sao chép định kỳ sang vị trí khác/ngoại vi | Khôi phục tệp, tạo lại cache khi cần |
| Cache (linear, proxy) | Không sao lưu | Tạo lại từ RAW gốc |

Chu kỳ, nơi lưu và thời gian giữ bản sao lưu chưa quyết định. Phải thử khôi phục thật ít nhất một lần trước khi coi sao lưu là đáng tin.

## 8. Giám sát

- `/healthz` (sống), `/readyz` (DB, lưu trữ, backend GPU).
- Log JSON; không ghi nội dung ảnh hay thông tin cá nhân.
- Số liệu: độ dài hàng đợi, thời gian job, VRAM, tỷ lệ job lỗi theo mã, dung lượng đĩa còn lại.
- Cảnh báo tối thiểu: đĩa gần đầy, GPU không khả dụng (đã rơi về CPU), hàng đợi tồn đọng, tỷ lệ lỗi decode tăng.

## 9. Runbook ngắn

### 9.1 Nâng cấp LibRaw
1. Tạo nhánh, cập nhật phiên bản LibRaw, build.
2. Chạy bộ test decode và so sánh ΔE với bản cũ (xem `raw-support-matrix.md` mục 6).
3. Triển khai vào môi trường thử nếu có; sau đó prod trong khung giờ ít người dùng.
4. Nếu lỗi: quay về image trước (giữ tối thiểu hai image gần nhất).

### 9.2 Đĩa đầy
1. Xóa cache `linear/` và `proxy` theo LRU (có thể tạo lại).
2. Xóa export hết hạn.
3. Kiểm tra người dùng vượt hạn mức.

### 9.3 GPU không khả dụng
1. Kiểm tra `/readyz`, log engine.
2. Kiểm tra driver, toolkit, thiết bị trong container.
3. Dịch vụ vẫn chạy với CPU fallback nhưng chậm hơn; thông báo cho người dùng nếu kéo dài.

### 9.4 Ảnh không decode được
1. Lấy `make/model` từ log và bản ghi `image`.
2. Kiểm tra trong `raw-support-matrix.md`; thử LibRaw mới hơn trên nhánh riêng.
3. Báo người dùng tình trạng hỗ trợ.

## 10. Rủi ro vận hành

1. Một máy duy nhất: hỏng máy là dừng dịch vụ. Chấp nhận ở MVP; sao lưu là đường khôi phục.
2. Cập nhật driver GPU có thể làm đổi kết quả số học nhỏ giữa các lần; chạy lại golden image sau mỗi lần nâng driver.
3. WebGPU khác nhau giữa trình duyệt/hệ điều hành: ghi rõ trình duyệt được hỗ trợ và kiểm thử.
