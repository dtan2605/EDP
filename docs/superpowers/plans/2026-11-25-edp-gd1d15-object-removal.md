# GĐ1d15 — Xóa vật thể và bù nền: plan

> Thực thi theo task, mỗi task giao subagent Haiku (Agent, `model: "haiku"`), mô hình chính duyệt và tự chạy lại test sau mỗi task.

**Spec:** [2026-11-25-edp-gd1d15-object-removal-design.md](../specs/2026-11-25-edp-gd1d15-object-removal-design.md) (nguồn sự thật; các con số dùng đúng như spec). Spike: [S-15-results.md](../../spikes/S-15-results.md).

## Ràng buộc chung
- Không đổi engine (`edp-engine`), WGSL, `edp-wasm`: xóa áp lên ảnh nguồn trước mọi chỉnh sửa.
- Crate mới `crates/edp-inpaint` **chỉ native** (không vào wasm32), phụ thuộc `edp-core`, `tract-onnx` (workspace), `sha2` như `edp-mask`.
- Mô hình `lama_fp32.onnx` (SHA-256 `1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6`) đặt ở thư mục mô hình, **không vào kho**: thêm `models/lama_fp32.onnx` vào `.gitignore`; `models/MODEL.md` ghi nguồn `https://huggingface.co/Carve/LaMa-ONNX/resolve/main/lama_fp32.onnx`, giấy phép Apache-2.0 (model card), băm, cỡ.
- Test cần mô hình hoặc ảnh thật đọc đường dẫn từ biến môi trường và **bỏ qua có in lý do** khi thiếu: `EDP_INPAINT_MODEL` (tệp .onnx), `EDP_S15_PARITY_DIR` (thư mục `target\review\s15\parity` có `<tên>.img.f32`, `<tên>.mask.f32`, `<tên>.ort.f32`).
- Windows PowerShell 5.1: `. E:\tools\edp-env.ps1`; `-j 1`; test GPU/mô hình `--test-threads=1`; Edit/Write, không Set-Content/Out-File; không git commit.

## Task 1 — `edp-core` HealOp + crate `edp-inpaint`
- `edp-core`: `HealMethod {Lama, Smooth}` (JSON `lama`, `smooth`), `HealOp {id, enabled (mặc định true), method, strokes: Vec<Stroke>}`, `Recipe.heal: Vec<HealOp>` (`skip_serializing_if` rỗng), kiểm: tối đa 50 op, id hợp lệ và duy nhất, 1–50 nét mỗi op, chỉ `mode: add`, giới hạn điểm chung; `Recipe::has_heal()`; schema `docs/specs/recipe.schema.json`.
- `edp-inpaint`: `LamaModel::load(path)` (kiểm SHA-256, tract, đầu vào cố định `[1,3,512,512]`, `[1,1,512,512]` f32), `LamaModel::run(img01: &[f32] /*3×512×512 NCHW*/, mask: &[f32]) -> Vec<f32> /*0..255*/`; `harmonic_fill(rgb: &mut [f32], w, h, hole: &[bool])` (SOR, ω 1,9, dừng khi đổi lớn nhất < 1e-4 hoặc 5000 vòng); `choose_method(img: &ImageBuf, strokes, ev) -> HealMethod`; `heal_image(img: &mut ImageBuf, ops: &[HealOp], ev: f64, model: Option<&LamaModel>) -> Result<HealReport, String>` theo spec mục 3 (mặt nạ bằng `edp_core::mask_resolve::apply_stroke` trên lưới W×H, lỗ, vùng cắt 512 / thu phóng, mã hóa `k`, vá, giải mã, dán chỉ trong `alpha > 0`). Op `lama` khi `model` là `None` → lỗi `INPAINT_MODEL_UNAVAILABLE`.
- Test: (a) JSON và kiểm hợp lệ; (b) **ngoài `alpha > 0` không đổi từng bit** (ảnh tổng hợp, op `smooth`); (c) `harmonic_fill` khớp `tools/inpaint/harmonic_reference.py` (numpy, viết trong task này) ≤ 1e-4; (d) có mô hình: `LamaModel::run` trên 5 vùng của `EDP_S15_PARITY_DIR` khớp `<tên>.ort.f32` (lệch tuyệt đối tối đa ≤ 0,01 thang 0..255); (e) `choose_method` trên ảnh tổng hợp phẳng → Smooth, có vân sọc → Lama; (f) không có op thì `heal_image` không đổi ảnh.

## Task 2 — `edp-api` và `edp-auto render`
- `edp-api`: nạp `LamaModel` lúc `serve` từ `EDP_MODEL_DIR/lama_fp32.onnx` (thiếu tệp: cảnh báo, tính năng báo 503 `INPAINT_MODEL_UNAVAILABLE`, phần khác chạy); `POST /v1/images/{id}/heal/method` `{strokes}` → `{method}`; `GET /v1/images/{id}/proxy?heal=1` (đệm `cache/heal-<băm>.f16` theo băm nối tiếp op, `ETag`, semaphore xem trước); `GET /preview` và `/masks` dùng proxy đã xóa khi Recipe có `heal`. Test tích hợp (có mô hình thì thật, không thì chỉ `smooth`).
- `edp-auto render`: sau giải mã, trước mặt nạ: `heal_image` trên ảnh nguyên độ phân giải (`mask_ev`), nạp `lama_fp32.onnx` từ `--models` khi có op `lama`; `report.json` thêm `heal_s`; mã lỗi `EXPORT_INPAINT`.
- Tài liệu: `docs/api/openapi.yaml`, `docs/ops/deployment.md` (tệp mô hình mới).

## Task 3 — Web
- Công cụ Remove ở thẻ Adjust (nhóm "Retouch"), danh sách "Removed objects", gọi `heal/method`, thêm op (một bước Undo), tự lưu, tải `proxy?heal=1`, `set_image`; trạng thái chờ; bật/tắt, xóa, đổi phương pháp; i18n EN/VI; Vitest; e2e `[d15]`.

## Task 4 — Kiểm chứng và tài liệu (mô hình chính)
- Chạy lại test Rust, Vitest, e2e thật; ảnh của chủ dự án qua đường thật (con ruồi, một chỗ tóc); `docs/gd1/GD1d15-results.md`, ADR-013 (LaMa qua tract cho vá ảnh) trong `docs/architecture/architecture.md`, CLAUDE.md, bộ nhớ.
