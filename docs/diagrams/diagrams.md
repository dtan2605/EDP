# Diagrams — EDP (công cụ auto-edit ảnh RAW)

| Field | Value |
|---|---|
| Project | EDP — công cụ auto-edit ảnh RAW theo chủ đề tone màu |
| Document type | Diagrams |
| Document version | 0.16 |
| Status | DRAFT - NOT APPROVED |
| Current phase | Phase 6 — Thay đổi theo CR-009 |
| Last gate passed | G5 (v0.15) |
| Related documents | docs/brd/brd.md, docs/srs/srs.md |
| Domain | Not confirmed |
| Language | vi |
| Skill version | srs-analysis 2.1.0 |

### Revision History

| Version | Date | Author (role) | Changes |
|---|---|---|---|
| 0.1 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Khởi tạo sơ đồ ngữ cảnh |
| 0.2 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Đồng bộ phiên bản; cập nhật nhãn câu hỏi trong sơ đồ ngữ cảnh |
| 0.3 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Qua G0; bỏ dịch vụ hiểu lệnh ngoài (DEC-016) |
| 0.4 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Đồng bộ phiên bản với BRD và SRS |
| 0.5 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Qua G1; thêm DIA-002 đến DIA-006: use case, quy trình, trạng thái ảnh, trạng thái job, mô hình dữ liệu |
| 0.6 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Qua G2 (DEC-025); DIA-001 đến DIA-006 chuyển Confirmed |
| 0.7 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Đồng bộ phiên bản với BRD và SRS |
| 0.8 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | DIA-002: thêm UC-013 cấu hình ổ lưu trữ và sao lưu |
| 0.9 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Đồng bộ phiên bản với BRD và SRS |
| 0.9 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-031): Status APPROVED; DIA chuyển Approved |
| 0.10 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Đồng bộ phiên bản với BRD và SRS theo CR-001; không đổi sơ đồ nào (DIA-001 vẫn đúng: model AI chưa chọn, RISK-006) |
| 0.10 | 2026-11-08 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-033): Status APPROVED |
| 0.11 | 2026-11-20 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Đồng bộ phiên bản với BRD và SRS theo CR-002; DIA-002: đổi nhãn UC-008 thành "Lưu hoặc tạo Theme cá nhân (kể cả từ mô tả)"; DIA-001 và các sơ đồ khác không đổi (mô hình chạy trong máy chủ, không thêm tác nhân bên ngoài) |
| 0.11 | 2026-11-20 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-035): Status APPROVED |
| 0.12 | 2026-11-25 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-004 (DEC-037): DIA-002 bỏ UC-004, UC-003 còn một ảnh; DIA-003 bỏ danh sách ảnh đã chỉnh và xuất cả lô. CR-005 (DEC-038): DIA-003 thêm bước xóa vật thể (FR-040) trong tinh chỉnh; Status DRAFT — NOT APPROVED, chờ G5 |
| 0.12 | 2026-11-25 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-039, SRC-021): Status APPROVED |
| 0.13 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-006 (DEC-040): DIA-002 UC-003 cho một hoặc nhiều ảnh và câu yêu cầu; DIA-003 thêm nhánh nhiều ảnh xử lý riêng từng ảnh và danh sách kết quả lô (FR-041, FR-042, FR-043); Status DRAFT — NOT APPROVED, chờ G5 |
| 0.13 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-041, SRC-023): Status APPROVED; DIA-002, DIA-003 theo CR-006 giữ nguyên |
| 0.14 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-007 (DEC-042): DIA-003 thêm Thư viện hai khu (Tiếp tục chỉnh sửa, Ảnh mới) và bước cắt/xoay (FR-044, FR-045); Status DRAFT — NOT APPROVED, chờ G5 |
| 0.14 | 2026-11-26 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-043, SRC-025): Status APPROVED; DIA-003 giữ nguyên |
| 0.15 | 2026-12-02 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-008 (SRC-026): DIA-001 thêm máy chủ SMTP; DIA-002 ghi MFA ở UC-001 và lời mời ở UC-011; DIA-003 thêm bước MFA khi đăng nhập; DIA-006 thêm INVITE và REFRESH_TOKEN; thêm DIA-007 luồng lời mời; Status DRAFT — NOT APPROVED, chờ G5 |
| 0.15 | 2026-12-02 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phê duyệt G5 (DEC-047, SRC-026): Status APPROVED; DIA-001 đến DIA-007 giữ nguyên |
| 0.16 | 2026-12-04 | Trợ lý phân tích (Claude), theo yêu cầu của người dùng | Phase 6, CR-009 (DEC-048, SRC-027): DIA-003 ghi Thư viện hai tab, gộp ảnh theo lô và đường quay lại danh sách ảnh của lô; Status DRAFT - NOT APPROVED, chờ G5 |

## 1. Diagrams — Sơ đồ

Các sơ đồ dưới đây là mô hình Phase 2 để chủ dự án xác nhận ở G2. Chúng dựa trên các quyết định đã ghi (DEC-001 đến DEC-024) và các use case, quy tắc nghiệp vụ ở SRS. Các sơ đồ đã được chủ dự án xác nhận ở G2 (DEC-025) và phê duyệt ở G5 (DEC-031).

### DIA-001 — Context diagram
- **Type:** Context
- **Source:** SRC-001, SRC-003, SRC-026
- **Status:** Approved

```mermaid
flowchart LR
  U["Người dùng cuối (nhiếp ảnh gia, studio)"]
  T["Người thiết kế Theme (DEC-012)"]
  A["Quản trị hệ thống (ASM-008)"]
  SYS["EDP - công cụ auto-edit ảnh RAW"]
  PS["Affinity / Photoshop (phần mềm đích, DEC-008)"]
  M["Model AI tách vùng (nguồn chưa chọn, RISK-006)"]
  SMTP["Máy chủ SMTP (CR-008, RISK-014)"]

  U -->|"tải RAW, chọn chủ đề, chỉnh, xuất"| SYS
  SYS -->|"ảnh đã chỉnh, tệp xuất"| U
  T -->|"cung cấp chủ đề tone màu"| SYS
  A -->|"vận hành, sao lưu, cập nhật, tạo tài khoản, phát lời mời"| SYS
  SYS -.->|"tệp JPEG, PNG, WebP, TIFF, DNG, XMP, cube"| PS
  M -.->|"model tách vùng da, nền"| SYS
  SYS -.->|"email lời mời (địa chỉ và liên kết, không có ảnh)"| SMTP
  SMTP -.->|"thư mời"| U
```

### DIA-002 — Use case diagram
- **Type:** Use case
- **Source:** SRC-001, SRC-005, SRC-006, SRC-007, SRC-010, SRC-019, SRC-026, UC-001, UC-012, UC-013, CR-004, CR-005, CR-008
- **Status:** Approved

```mermaid
flowchart LR
  U["Người dùng cuối"]
  AD["Quản trị hệ thống"]
  subgraph SYS["EDP"]
    UC1["UC-001 Đăng nhập (có MFA khi đã bật)"]
    UC2["UC-002 Tải ảnh RAW"]
    UC3["UC-003 Auto edit theo chủ đề và/hoặc câu yêu cầu (một hoặc nhiều ảnh, riêng từng ảnh)"]
    UC5["UC-005 Tinh chỉnh bằng thanh kéo, xóa vật thể (FR-040), cắt và xoay (FR-044)"]
    UC6["UC-006 Chỉnh vùng (da, nền, chủ thể)"]
    UC7["UC-007 Chỉnh bằng lệnh câu chữ"]
    UC8["UC-008 Lưu hoặc tạo Theme cá nhân (kể cả từ mô tả)"]
    UC9["UC-009 Xuất ảnh"]
    UC10["UC-010 Xóa ảnh"]
    UC11["UC-011 Quản lý tài khoản (tạo, khóa, đặt lại mật khẩu, phát lời mời)"]
    UC12["UC-012 Quản lý chủ đề có sẵn"]
    UC13["UC-013 Cấu hình ổ lưu trữ và sao lưu"]
  end
  U --> UC1
  U --> UC2
  U --> UC3
  U --> UC5
  U --> UC6
  U --> UC7
  U --> UC8
  U --> UC9
  U --> UC10
  AD --> UC1
  AD --> UC11
  AD --> UC12
  AD --> UC13
  UC3 -.->|"include"| UC5
  UC5 -.->|"extend"| UC6
  UC6 -.->|"extend"| UC7
```

### DIA-003 — Workflow diagram (luồng chính)
- **Type:** Process
- **Source:** SRC-001, SRC-002, SRC-005, SRC-019, SRC-026, SRC-027, UC-002, UC-003, UC-005, UC-009, CR-004, CR-005, CR-008, CR-009
- **Status:** Approved

```mermaid
flowchart TD
  S(["Bắt đầu"]) --> L["Đăng nhập (UC-001)"]
  L --> MFA{"Tài khoản đã bật MFA?"}
  MFA -->|"Có"| MC["Nhập mã TOTP (FR-047)"]
  MFA -->|"Không"| LB
  MC --> LB["Thư viện, tab Chỉnh ảnh: dải tải lên và 5 mục đang chỉnh gần nhất; tab Tất cả ảnh: Đang chỉnh / Chưa chỉnh, ảnh cùng lô gộp một thẻ (FR-045)"]
  LB --> UP["Tải một hoặc nhiều ảnh RAW (UC-002) hoặc mở mục đang chỉnh (ảnh lẻ hoặc thẻ lô)"]
  UP --> IN{"Đọc RAW thành công?"}
  IN -->|"Không"| ER["Hiện lỗi cho ảnh đó, các ảnh khác vẫn xử lý"]
  IN -->|"Có"| TH["Chọn chủ đề (có sẵn hoặc cá nhân) và/hoặc nhập câu yêu cầu"]
  ER --> TH
  TH --> NB{"Một ảnh hay nhiều ảnh?"}
  NB -->|"Một"| AE["Auto edit một ảnh (UC-003): phân tích ảnh, chủ đề như đích, câu yêu cầu (FR-043)"]
  NB -->|"Nhiều"| BT["Lô (FR-041): từng ảnh phân tích và xử lý riêng"]
  BT --> BL["Danh sách kết quả lô (FR-042)"]
  BL --> CH
  AE --> CH{"Cần tinh chỉnh?"}
  CH -->|"Quay lại danh sách ảnh của lô (FR-042)"| BL
  CH -->|"Có"| RF["Tinh chỉnh: thanh kéo (UC-005), vùng (UC-006), lệnh câu chữ (UC-007), xóa vật thể (FR-040)"]
  RF --> SV{"Lưu thành Theme cá nhân?"}
  SV -->|"Có"| TS["Lưu Theme (UC-008)"]
  SV -->|"Không"| CH
  TS --> CH
  CH -->|"Không"| EX["Xuất một ảnh hoặc nhiều ảnh đã chọn trong Thư viện (UC-009)"]
  EX --> E(["Kết thúc"])
```

### DIA-004 — State transition diagram (vòng đời ảnh)
- **Type:** State
- **Source:** SRC-002, SRC-007, UC-002, UC-010
- **Status:** Approved

```mermaid
stateDiagram-v2
  [*] --> Queued: tải lên (UC-002)
  Queued --> Processing: worker nhận
  Processing --> Ready: đọc RAW thành công
  Processing --> Failed: lỗi đọc hoặc vượt giới hạn
  Failed --> Queued: thử lại
  Ready --> Ready: lưu revision mới của Recipe
  Ready --> Deleted: người dùng xóa (UC-010)
  Failed --> Deleted: người dùng xóa (UC-010)
  Deleted --> [*]
```

### DIA-005 — State transition diagram (vòng đời job và tệp xuất)
- **Type:** State
- **Source:** SRC-003, SRC-007, UC-003, UC-009
- **Status:** Approved

```mermaid
stateDiagram-v2
  [*] --> JobQueued: tạo job (auto edit, mask, xuất)
  JobQueued --> JobRunning: worker nhận
  JobRunning --> JobDone: hoàn tất
  JobRunning --> JobFailed: lỗi
  JobFailed --> JobQueued: thử lại
  JobDone --> ExportAvailable: chỉ với job xuất (UC-009)
  ExportAvailable --> ExportExpired: quá hạn lưu tệp xuất (ASM-009)
  ExportAvailable --> ExportRemoved: ảnh gốc bị xóa (UC-010)
  ExportExpired --> [*]
  ExportRemoved --> [*]
  JobDone --> [*]: job không phải xuất
  JobFailed --> [*]: bỏ cuộc sau số lần thử tối đa
```

### DIA-006 — Entity relationship diagram
- **Type:** Data model
- **Source:** SRC-003, SRC-007, BR-001, BR-007
- **Status:** Approved

```mermaid
erDiagram
  USER ||--o{ IMAGE : "sở hữu"
  USER ||--o{ THEME : "tạo Theme cá nhân"
  USER ||--o{ BATCH : "tạo"
  USER ||--o{ INVITE : "phát hoặc nhận"
  USER ||--o{ REFRESH_TOKEN : "sở hữu"
  IMAGE ||--o{ RECIPE_REVISION : "có lịch sử"
  IMAGE ||--o{ MASK : "có"
  IMAGE ||--o{ EXPORT : "có"
  IMAGE ||--o{ JOB : "kích hoạt"
  BATCH ||--o{ BATCH_ITEM : "gồm"
  IMAGE ||--o{ BATCH_ITEM : "thuộc"
  THEME ||--o{ RECIPE_REVISION : "sinh ra"
  JOB ||--o| EXPORT : "tạo ra"
  USER {
    string id
    string email
    boolean is_admin
    boolean mfa_enabled
    int token_version
  }
  IMAGE {
    string id
    string status
    string make
    string model
  }
  RECIPE_REVISION {
    string image_id
    int revision
    json recipe
  }
  THEME {
    string id
    string owner_id
    boolean is_builtin
    json definition
  }
  MASK {
    string id
    string type
  }
  BATCH {
    string id
    string theme_id
  }
  BATCH_ITEM {
    string batch_id
    string image_id
  }
  JOB {
    string id
    string kind
    string status
  }
  EXPORT {
    string id
    string format
    string mode
    datetime expires_at
  }
  INVITE {
    string id
    string email
    string created_by
    datetime expires_at
  }
  REFRESH_TOKEN {
    string id
    string user_id
    string family_id
    datetime expires_at
  }
```

### DIA-007 — Workflow diagram (lời mời và MFA)
- **Type:** Process
- **Source:** SRC-026, CR-008, FR-046, FR-047
- **Status:** Approved

```mermaid
flowchart TD
  A(["Quản trị đã đăng nhập"]) --> I["Phát lời mời theo email (FR-046)"]
  I --> E{"SMTP đã cấu hình?"}
  E -->|"Có"| S["Gửi email chứa liên kết"]
  E -->|"Không"| C["Trả liên kết để quản trị sao chép"]
  S --> R{"Gửi thành công?"}
  R -->|"Không"| C
  R -->|"Có"| C
  C --> N["Người nhận mở liên kết (mã ở phần #)"]
  N --> V{"Lời mời còn hạn, chưa dùng, chưa thu hồi?"}
  V -->|"Không"| X["Từ chối bằng thông báo chung"]
  V -->|"Có"| P["Đặt mật khẩu theo chính sách"]
  P --> AC["Tài khoản hoạt động (FR-003)"]
  AC --> L["Đăng nhập (UC-001)"]
  L --> M{"Tài khoản đã bật MFA?"}
  M -->|"Có"| T["Nhập mã TOTP hoặc mã khôi phục (FR-047)"]
  M -->|"Không"| OK["Mở phiên"]
  T --> OK
```
