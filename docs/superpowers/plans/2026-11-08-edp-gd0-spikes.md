# EDP GĐ0 — Spike kiểm chứng kỹ thuật: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Chạy 5 spike S-1 đến S-5 của giai đoạn 0 để trả lời bằng bằng chứng các câu hỏi kỹ thuật chưa kiểm chứng, và thu số đo nền cho chỉ tiêu hiệu năng đang hoãn (Q-009).

**Architecture:** Mỗi spike là một bộ script Python ném đi (không giữ làm mã sản phẩm) trong `spikes/`, mỗi spike ghi một tệp kết quả `docs/spikes/S-n.json` (kết quả máy đọc được) và một báo cáo Markdown. Kết quả là câu trả lời có bằng chứng, không phải mã sản phẩm. Lõi engine Rust/wgpu thật làm ở GĐ1, không thuộc plan này.

**Tech Stack:** Python 3.14.7 (`py -3`), venv `spikes\.venv`; `rawpy` 0.28.0 (đóng gói LibRaw 0.22.2), `tifffile` 2026.10.15, `scikit-image` 0.26.0, `wgpu` 0.33.0 (wgpu-py, dùng wgpu-native), `onnxruntime-directml` 1.24.4, `playwright` 1.64.1, `numpy` 2.5.2, `pytest` 9.1.1, `pillow` 12.3.0; Chrome 156 và Edge 157 đã cài trên máy.

**Spec:** [docs/superpowers/specs/2026-11-08-edp-auto-edit-design.md](../specs/2026-11-08-edp-auto-edit-design.md) (mục 8, GĐ0). Tiêu chí đạt/không đạt của từng spike lấy nguyên văn từ [docs/qa/test-plan.md](../../qa/test-plan.md) mục 10. Baseline yêu cầu đã phê duyệt: [docs/srs/srs.md](../../srs/srs.md), [docs/brd/brd.md](../../brd/brd.md) v0.9 (APPROVED).

## Global Constraints

Mỗi task ngầm bao gồm các ràng buộc này. Chúng lấy từ tài liệu đã duyệt hoặc từ các phép đo đã thực hiện trên máy này ngày 2026-11-08.

- **Không bịa.** Mọi con số, tên model, giấy phép, hành vi phần mềm trong kết quả phải đến từ lệnh đã chạy hoặc từ nguồn chính thức có URL và ngày. Thiếu đầu vào (file mẫu, nguồn giấy phép) thì dừng và báo `BLOCKED`, không tự tạo dữ liệu thay thế rồi báo đạt.
- **Không tuyên bố ĐẠT khi thiếu bằng chứng.** Kết quả chỉ có 4 giá trị: `PASS`, `FAIL`, `BLOCKED`, `PENDING_OWNER` (chờ chủ dự án làm bước thủ công hoặc xác nhận bằng lời). Dán nguyên văn đầu ra lệnh vào báo cáo.
- **Baseline đã duyệt không sửa trực tiếp.** `docs/brd`, `docs/srs`, `docs/diagrams` ở v0.9 APPROVED; mọi thay đổi đi qua Change Request (SRS Phase 6, `change-control.md` của skill `srs-analysis`). Plan này chỉ được *đề xuất* CR trong `docs/spikes/GD0-summary.md`, không tự sửa SRS.
- **Không `git init` và không commit** trừ khi chủ dự án yêu cầu (thư mục dự án chưa phải git repo). Vì vậy plan không có bước commit.
- **Phần cứng thật (SRC-005, DEC-015):** AMD Ryzen 5 5600H, RAM 24GB, NVIDIA GeForce RTX 3050 Laptop 4GB VRAM (driver 610.60) và AMD Radeon tích hợp, Windows. Phải chọn đúng GPU NVIDIA (ADR-009: "ép chọn GPU NVIDIA và ghi tên thiết bị vào log"). Đã đo: GPU AMD Vulkan hết bộ nhớ khi cấp phát buffer 312MB.
- **Dung sai nhất quán (color-pipeline.md mục 8):** "ΔE2000 tối đa nhỏ hơn 1 trên toàn ảnh chuẩn; sai khác từng kênh 8-bit tối đa 1 bậc".
- **Demosaic (color-pipeline.md mục 3):** không dùng thuật toán trong gói GPL3 của LibRaw (như AMAZE). Dùng `AHD`.
- **Phần mềm đích (DEC-008, DEC-030):** Affinity 3.3 là đích chính; Photoshop ưu tiên thấp, chủ dự án chưa dùng.
- **Dữ liệu mẫu:** ảnh người dùng làm mẫu cần có sự đồng ý (test-plan.md mục 2, mask-ai.md mục 5). Không đưa ảnh mẫu ra khỏi máy.
- **Giấy phép model (NFR-016):** "Mọi thư viện và model bên thứ ba phải có giấy phép cho phép dùng trong hoạt động kinh doanh của doanh nghiệp, kể cả khi chỉ dùng nội bộ." Không rõ thì coi là không dùng được (mask-ai.md mục 4).
- **Windows PowerShell 5.1:** không dùng `Set-Content -Encoding utf8` hoặc `Out-File` để ghi tệp `.py`, `.wgsl`, `.csv`, `.md`; lệnh này chèn BOM và đã gây lỗi cú pháp WGSL khi thử. Dùng công cụ Write hoặc Python với `encoding="utf-8"`. Khi đọc tệp do người dùng cung cấp, dùng `encoding="utf-8-sig"`.
- **In tiếng Việt ra console:** console Windows mặc định dùng cp1252 nên `print` tiếng Việt có thể ném `UnicodeEncodeError` (phát hiện khi thực thi Task 2). Mọi script trong `spikes/` có `print` tiếng Việt phải gọi `sys.stdout.reconfigure(encoding="utf-8")` ở đầu hàm `main()` (và `import sys`).
- **Thực thi:** theo thỏa thuận với chủ dự án, phần viết code giao cho subagent Haiku 5.5; mô hình chính duyệt kết quả. Subagent phải đọc mục "Global Constraints" này và tài liệu nguồn của task trước khi làm.

## Việc cần từ chủ dự án (chặn một số task)

| # | Cần gì | Chặn task | Nguồn yêu cầu |
|---|---|---|---|
| 1 | File RAW thật cho từng model: Canon 5D Mark II, 450D, RP; Nikon D750, Z30; Sony (các máy đang dùng). Đặt vào `spikes\samples\<hãng>\` và điền `spikes\samples\manifest.csv` | Task 5 (S-1) | ASM-011, raw-support-matrix.md mục 3 |
| 2 | Chạy Affinity 3.3, mở các tệp do Task 6 sinh ra và xuất lại theo `docs/spikes/S-3-protocol.md` | Task 6 (S-3) | DEC-030, test-plan.md mục 10 |
| 3 | Khoảng 10 ảnh chân dung có sự đồng ý, kèm mask chủ thể gán tay, kèm nhóm màu da | Task 7 (S-4) | mask-ai.md mục 5 |
| 4 | Bảng màu 24 patch chuẩn (nếu có) cho hiệu chuẩn sau này | Không chặn GĐ0 | ASM-010 |

## Cấu trúc tệp

```
spikes/                              (mã ném đi, nhãn: throwaway)
  pytest.ini
  requirements.txt
  common/__init__.py
  common/color.py                    chuyển sRGB<->linear, ΔE2000, ma trận Rec.2020->sRGB
  common/report.py                   ghi báo cáo .md và kết quả .json
  env_inventory.py                   Task 1
  s5_f16_banding.py                  Task 2
  s2_gpu_parity/
    kernel.wgsl                      một nguồn shader dùng cho native và trình duyệt
    gpu_native.py                    KernelRunner, chọn adapter
    make_input.py
    run_native.py                    Task 3
    compare.py
    page.html
    serve_and_run.py                 Task 4
  s1_raw_decode.py                   Task 5
  s3_linear_dng/
    chart.py  dng.py  cube.py
    make_files.py  compare_affinity.py   Task 6
  s4_mask_model/
    metrics.py  run_onnx.py          Task 7
  summarize.py                       Task 8
  tests/                             pytest cho các hàm thuần
  samples/                           do chủ dự án cung cấp (không do plan tạo)
  out/                               kết quả trung gian (không đưa vào tài liệu)
docs/spikes/
  00-environment.md  S-1.json ... S-5.json  S-n-results.md  S-3-protocol.md
  S-4-candidates.md  GD0-summary.md
```

---

### Task 1: Môi trường, hàm dùng chung và kiểm kê máy

**Files:**
- Create: `spikes/requirements.txt`, `spikes/pytest.ini`
- Create: `spikes/common/__init__.py`, `spikes/common/color.py`, `spikes/common/report.py`
- Create: `spikes/env_inventory.py`
- Test: `spikes/tests/test_color.py`, `spikes/tests/test_report.py`, `spikes/tests/test_env.py`
- Output: `docs/spikes/00-environment.md`

**Interfaces:**
- Produces (dùng ở mọi task sau):
  - `common.color.srgb_to_linear(x) -> ndarray`, `linear_to_srgb(x) -> ndarray`, `delta_e2000_srgb(a, b) -> ndarray` (a, b: mảng `(...,3)` sRGB mã hóa trong [0,1]), `REC2020_TO_SRGB: ndarray (3,3)`.
  - `common.report.write_report(path, spike_id, title, body_md)`, `common.report.write_json_result(path, spike, verdict, evidence, numbers)` với `verdict` thuộc `("PASS","FAIL","BLOCKED","PENDING_OWNER")`.

- [ ] **Step 1: Tạo venv và cài đặt gói đã ghim**

Tạo `spikes/requirements.txt`:

```
numpy==2.5.2
rawpy==0.28.0
tifffile==2026.10.15
scikit-image==0.26.0
wgpu==0.33.0
onnxruntime-directml==1.24.4
playwright==1.64.1
pytest==9.1.1
pillow==12.3.0
```

Tạo `spikes/pytest.ini`:

```
[pytest]
pythonpath = .
testpaths = tests
```

Chạy (PowerShell, thư mục `E:\Project\EDP\spikes`):

```powershell
py -3 -m venv .venv
.\.venv\Scripts\python.exe -m pip install --disable-pip-version-check -r requirements.txt
```

Expected: cài xong không lỗi. Nếu một gói không có bản cho Python 3.14, dừng và báo lỗi nguyên văn (không tự đổi phiên bản Python).

- [ ] **Step 2: Viết test cho hàm màu**

Tạo `spikes/tests/test_color.py`:

```python
import numpy as np
from common.color import srgb_to_linear, linear_to_srgb, delta_e2000_srgb, REC2020_TO_SRGB


def test_srgb_roundtrip():
    x = np.linspace(0, 1, 101)
    assert np.allclose(linear_to_srgb(srgb_to_linear(x)), x, atol=1e-9)


def test_known_points():
    assert abs(float(srgb_to_linear(0.5)) - 0.21404114) < 1e-6
    assert abs(float(linear_to_srgb(1.0)) - 1.0) < 1e-12


def test_delta_e_zero_for_identical_and_works_on_n_by_3():
    a = np.random.default_rng(1).random((1000, 3))
    d = delta_e2000_srgb(a, a)
    assert d.shape == (1000,)
    assert float(d.max()) == 0.0


def test_delta_e_positive_for_different():
    assert float(delta_e2000_srgb(np.array([0.5, 0.5, 0.5]), np.array([0.55, 0.5, 0.5]))) > 0.5


def test_rec2020_white_maps_to_srgb_white():
    assert np.allclose(REC2020_TO_SRGB @ np.ones(3), 1.0, atol=1e-3)
```

- [ ] **Step 3: Viết test cho báo cáo**

Tạo `spikes/tests/test_report.py`:

```python
import json
import pytest
from common.report import write_report, write_json_result


def test_write_report_has_versions_and_body(tmp_path):
    p = tmp_path / "sub" / "r.md"
    write_report(p, "S-X", "Thử", "## Kết quả\n\nnội dung")
    t = p.read_text(encoding="utf-8")
    assert t.startswith("# S-X — Thử")
    assert "| numpy |" in t and "nội dung" in t


def test_write_json_result_roundtrip(tmp_path):
    p = tmp_path / "r.json"
    write_json_result(p, "S-X", "PASS", ["file.md"], {"a": 1})
    d = json.loads(p.read_text(encoding="utf-8"))
    assert d["spike"] == "S-X" and d["verdict"] == "PASS" and d["numbers"] == {"a": 1}


def test_write_json_result_rejects_unknown_verdict(tmp_path):
    with pytest.raises(ValueError):
        write_json_result(tmp_path / "r.json", "S-X", "MAYBE", [], {})
```

- [ ] **Step 4: Viết test cho môi trường**

Tạo `spikes/tests/test_env.py`:

```python
import wgpu


def test_machine_has_nvidia_discrete_gpu_as_high_performance_adapter():
    a = wgpu.gpu.request_adapter_sync(power_preference="high-performance")
    assert a.info["adapter_type"] == "DiscreteGPU"
    assert "NVIDIA" in a.info["device"]
```

- [ ] **Step 5: Chạy test, xác nhận thất bại vì thiếu module**

Run: `.\.venv\Scripts\python.exe -m pytest -v`
Expected: `test_color.py` và `test_report.py` lỗi `ModuleNotFoundError: No module named 'common'`; `test_env.py` PASS.

- [ ] **Step 6: Cài đặt hàm dùng chung**

Tạo `spikes/common/__init__.py` (rỗng).

Tạo `spikes/common/color.py`:

```python
import numpy as np
from skimage import color as skcolor

REC2020_TO_XYZ = np.array([[0.636958, 0.144617, 0.168881],
                           [0.262700, 0.677998, 0.059302],
                           [0.000000, 0.028073, 1.060985]])
XYZ_TO_SRGB = np.array([[3.240970, -1.537383, -0.498611],
                        [-0.969244, 1.875968, 0.041555],
                        [0.055630, -0.203977, 1.056972]])
REC2020_TO_SRGB = XYZ_TO_SRGB @ REC2020_TO_XYZ


def srgb_to_linear(x):
    x = np.asarray(x, dtype=np.float64)
    return np.where(x <= 0.04045, x / 12.92, ((x + 0.055) / 1.055) ** 2.4)


def linear_to_srgb(x):
    x = np.clip(np.asarray(x, dtype=np.float64), 0.0, 1.0)
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * x ** (1 / 2.4) - 0.055)


def delta_e2000_srgb(a, b):
    """a, b: arrays (...,3) of sRGB-encoded values in [0,1]. Returns ΔE2000 array (...)."""
    la = skcolor.rgb2lab(np.clip(np.asarray(a, dtype=np.float64), 0, 1))
    lb = skcolor.rgb2lab(np.clip(np.asarray(b, dtype=np.float64), 0, 1))
    return skcolor.deltaE_ciede2000(la, lb)
```

Tạo `spikes/common/report.py`:

```python
import datetime
import importlib.metadata as md
import json
import platform
import sys
from pathlib import Path

PKGS = ["numpy", "rawpy", "tifffile", "scikit-image", "wgpu", "onnxruntime-directml", "playwright", "pillow"]
VERDICTS = ("PASS", "FAIL", "BLOCKED", "PENDING_OWNER")


def versions():
    out = {"python": sys.version.split()[0], "os": platform.platform()}
    for p in PKGS:
        try:
            out[p] = md.version(p)
        except md.PackageNotFoundError:
            out[p] = "not installed"
    return out


def header(spike_id, title):
    v = versions()
    lines = [f"# {spike_id} — {title}", "", f"Ngày chạy: {datetime.date.today().isoformat()}", "",
             "| Thành phần | Phiên bản |", "|---|---|"]
    lines += [f"| {k} | {v[k]} |" for k in v]
    return "\n".join(lines) + "\n"


def write_report(path, spike_id, title, body_md):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(header(spike_id, title) + "\n" + body_md.rstrip() + "\n")


def write_json_result(path, spike, verdict, evidence, numbers):
    if verdict not in VERDICTS:
        raise ValueError(f"verdict must be one of {VERDICTS}")
    doc = {"spike": spike, "verdict": verdict, "date": datetime.date.today().isoformat(),
           "evidence": list(evidence), "numbers": numbers}
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(doc, f, ensure_ascii=False, indent=2)
```

- [ ] **Step 7: Chạy test, xác nhận đạt**

Run: `.\.venv\Scripts\python.exe -m pytest -v`
Expected: tất cả PASS (khoảng 9 test).

- [ ] **Step 8: Viết script kiểm kê môi trường và chạy**

Tạo `spikes/env_inventory.py`:

```python
import subprocess
from pathlib import Path

import wgpu

from common.report import write_report

ROOT = Path(__file__).resolve().parents[1]
BROWSERS = {
    "Chrome": r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    "Edge": r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
}


def run(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    return (r.stdout or r.stderr).strip()


def adapter_rows():
    rows = ["| Thiết bị | Backend | Loại | shader-f16 | Max storage buffer binding (bytes) |", "|---|---|---|---|---|"]
    for a in wgpu.gpu.enumerate_adapters_sync():
        i = a.info
        f16 = "có" if "shader-f16" in a.features else "không"
        rows.append(f"| {i['device']} | {i['backend_type']} | {i['adapter_type']} | {f16} | {a.limits.get('max-storage-buffer-binding-size')} |")
    return rows


def browser_rows():
    rows = ["| Trình duyệt | Phiên bản |", "|---|---|"]
    for name, path in BROWSERS.items():
        if Path(path).exists():
            v = run(["powershell", "-NoProfile", "-Command", f"(Get-Item '{path}').VersionInfo.ProductVersion"])
        else:
            v = "không tìm thấy"
        rows.append(f"| {name} | {v} |")
    return rows


def main():
    nv = run(["nvidia-smi", "--query-gpu=name,driver_version,memory.total", "--format=csv"])
    body = ("## GPU (wgpu)\n\n" + "\n".join(adapter_rows()) +
            "\n\n## nvidia-smi\n\n~~~\n" + nv + "\n~~~\n\n## Trình duyệt\n\n" + "\n".join(browser_rows()))
    out = ROOT / "docs" / "spikes" / "00-environment.md"
    write_report(out, "ENV", "Môi trường chạy spike GĐ0", body)
    print("wrote", out)


if __name__ == "__main__":
    main()
```

Run: `.\.venv\Scripts\python.exe env_inventory.py`
Expected: in `wrote ...\docs\spikes\00-environment.md`; tệp liệt kê RTX 3050 qua Vulkan và D3D12, Radeon tích hợp, một adapter loại CPU, Chrome 156 và Edge 157.

- [ ] **Step 9: Báo cáo**

Dán vào báo cáo task: đầu ra `pytest`, nội dung `00-environment.md`. Không tạo `S-n.json` ở task này.

---

### Task 2: S-5 — Banding của float16 ở vùng tối sau chỉnh mạnh

**Files:**
- Create: `spikes/s5_f16_banding.py`
- Test: `spikes/tests/test_banding.py`
- Output: `docs/spikes/S-5.json`, `docs/spikes/S-5-results.md`, `spikes/out/s5/*.png`

**Interfaces:**
- Consumes: `common.color.linear_to_srgb`, `common.report.write_report`, `write_json_result` (Task 1).
- Produces: `pipeline(x, dtype, gain) -> ndarray(float64)`, `to_srgb8(linear) -> ndarray(int32)`.

**Tiêu chí (test-plan.md mục 10):** S-5 "f16 có gây banding ở vùng tối sau chỉnh mạnh?" Đạt khi "Không thấy bậc sau dither trong gradient thử". Không đạt thì "Chuyển f32 cho tích lũy hoặc toàn bộ". Ngưỡng số lấy từ color-pipeline.md mục 8: sai khác 8-bit tối đa 1 bậc.

**Giới hạn đã biết (ghi vào báo cáo):** spike này mô phỏng lưu trữ float16 bằng numpy trên CPU. Nó không chứng minh hành vi số học float16 của shader trên GPU.

- [ ] **Step 1: Viết test**

Tạo `spikes/tests/test_banding.py`:

```python
import numpy as np
from s5_f16_banding import pipeline, to_srgb8


def test_f32_pipeline_matches_f64_reference():
    x = np.linspace(0.0, 0.05, 2048)
    assert np.abs(pipeline(x, np.float64, 8.0) - pipeline(x, np.float32, 8.0)).max() < 1e-5


def test_to_srgb8_endpoints():
    assert to_srgb8(np.array([0.0, 1.0])).tolist() == [0, 255]


def test_pipeline_output_never_exceeds_one():
    assert pipeline(np.array([0.5, 1.0]), np.float32, 8.0).max() <= 1.0
```

- [ ] **Step 2: Chạy, xác nhận thất bại**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_banding.py -v`
Expected: FAIL `ModuleNotFoundError: No module named 's5_f16_banding'`.

- [ ] **Step 3: Cài đặt**

Tạo `spikes/s5_f16_banding.py`:

```python
from pathlib import Path

import numpy as np
from PIL import Image

from common.color import linear_to_srgb
from common.report import write_report, write_json_result

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "spikes" / "out" / "s5"
DOCS = ROOT / "docs" / "spikes"
VARIANTS = {"plus3ev": 8.0, "plus6ev": 64.0}  # gain trên dải tối tuyến tính 0..0.05
DARK_MAX = 0.05
MAX_LEVEL_DIFF = 1  # color-pipeline.md mục 8


def pipeline(x, dtype, gain):
    """Chuỗi giả lập: phơi sáng, kẹp, đường cong lũy thừa, hạ nhẹ. Mỗi bước ép về `dtype`."""
    x = np.asarray(x).astype(dtype)
    x = (x * dtype(gain)).astype(dtype)
    x = np.clip(x, dtype(0), dtype(1)).astype(dtype)
    x = (x ** dtype(0.6)).astype(dtype)
    x = (x * dtype(0.9)).astype(dtype)
    return x.astype(np.float64)


def to_srgb8(linear):
    return np.round(linear_to_srgb(linear) * 255.0).astype(np.int32)


def analyze(n=4096):
    x = np.linspace(0.0, DARK_MAX, n)
    rows, strips = [], {}
    for name, gain in VARIANTS.items():
        ref = to_srgb8(pipeline(x, np.float32, gain))
        f16 = to_srgb8(pipeline(x, np.float16, gain))
        diff = np.abs(ref - f16)
        rows.append({"variant": name, "gain": gain, "max_level_diff": int(diff.max()),
                     "mean_level_diff": float(diff.mean()),
                     "distinct_levels_f32": int(len(np.unique(ref))),
                     "distinct_levels_f16": int(len(np.unique(f16)))})
        strips[name] = (ref, f16)
    return rows, strips


def main():
    rows, strips = analyze()
    OUT.mkdir(parents=True, exist_ok=True)
    for name, (ref, f16) in strips.items():
        for tag, arr in (("f32", ref), ("f16", f16)):
            Image.fromarray(np.tile(arr.astype(np.uint8), (64, 1))).save(OUT / f"ramp_{tag}_{name}.png")
    ok = all(r["max_level_diff"] <= MAX_LEVEL_DIFF for r in rows)
    table = ["| Biến thể | Gain | Sai khác 8-bit tối đa | Sai khác trung bình | Số mức khác nhau (f32) | Số mức khác nhau (f16) |",
             "|---|---|---|---|---|---|"]
    for r in rows:
        table.append(f"| {r['variant']} | {r['gain']} | {r['max_level_diff']} | {r['mean_level_diff']:.4f} | "
                     f"{r['distinct_levels_f32']} | {r['distinct_levels_f16']} |")
    body = ("## Kết quả\n\n" + "\n".join(table) +
            f"\n\nNgưỡng: sai khác 8-bit tối đa {MAX_LEVEL_DIFF} bậc (color-pipeline.md mục 8). "
            f"Kết luận: **{'ĐẠT' if ok else 'KHÔNG ĐẠT'}**.\n\n"
            "Ảnh dải để mắt kiểm tra bậc nhìn thấy: `spikes/out/s5/ramp_*.png` (mỗi ảnh là một dải 4096 điểm lặp 64 hàng).\n\n"
            "## Giới hạn\n\nMô phỏng float16 bằng numpy trên CPU. Không chứng minh hành vi số học float16 trong shader trên GPU. "
            "Chưa áp dither; so sánh là lượng tử hóa trực tiếp, nên là phép thử khắt khe hơn trường hợp có dither.\n")
    write_report(DOCS / "S-5-results.md", "S-5", "Banding của float16 ở vùng tối", body)
    write_json_result(DOCS / "S-5.json", "S-5", "PASS" if ok else "FAIL", ["docs/spikes/S-5-results.md"],
                      {r["variant"]: r["max_level_diff"] for r in rows})
    print(body)


if __name__ == "__main__":
    main()
```

- [ ] **Step 4: Chạy test, xác nhận đạt**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_banding.py -v`
Expected: 3 PASS.

- [ ] **Step 5: Chạy spike và đọc kết quả**

Run: `.\.venv\Scripts\python.exe s5_f16_banding.py`
Expected: in bảng kết quả; tạo `docs/spikes/S-5.json` (verdict `PASS` hoặc `FAIL` do số đo quyết định) và 4 ảnh PNG. Báo cáo giữ nguyên số đo, không điều chỉnh ngưỡng hay chuỗi phép tính để "đạt".

---

### Task 3: S-2a — wgpu chạy headless trên GPU NVIDIA, đo nền hiệu năng

**Files:**
- Create: `spikes/s2_gpu_parity/kernel.wgsl`, `gpu_native.py`, `make_input.py`, `run_native.py`, `compare.py`
- Test: `spikes/tests/test_s2_native.py`, `spikes/tests/test_s2_compare.py`
- Output: `spikes/s2_gpu_parity/data/input.f32`, `data/params.json`, `data/out_native_*.f32`, `docs/spikes/S-2-native.json`

**Interfaces:**
- Produces:
  - `gpu_native.parity_adapters() -> list` (mọi adapter trừ OpenGL, gồm cả adapter loại CPU), `gpu_native.pick_nvidia_adapter(backend="Vulkan")`, `gpu_native.adapter_tag(adapter) -> str` (ví dụ `nvidia_vulkan`, `amd_d3d12`, `cpu_d3d12`), `gpu_native.KernelRunner(adapter, n)` với `.run(data: float32 ndarray, gain: float) -> float32 ndarray`.
  - `compare.compare(a, b) -> dict` với khóa `max_abs, max_level8, max_de2000, mean_de2000`; `compare.verdict(m) -> bool`.
  - Tệp `data/input.f32` (3·1024·1024 float32) và `data/params.json` (`{"gain": 1.7}`) dùng chung cho Task 4.

**Tiêu chí (test-plan.md mục 10):** S-2 "wgpu chạy headless trên server mục tiêu và khớp WASM/WebGPU?" Đạt khi "Ảnh render của hai backend nằm trong dung sai `color-pipeline.md` mục 8". Không đạt thì "Điều tra khác biệt; nếu không khắc phục được, xem lại ADR-003 (quay về render server)".

- [ ] **Step 1: Tạo shader dùng chung**

Dùng công cụ Write (không BOM) tạo `spikes/s2_gpu_parity/kernel.wgsl`:

```wgsl
struct Params { gain: f32, n: u32 };
@group(0) @binding(0) var<storage, read> src: array<f32>;
@group(0) @binding(1) var<storage, read_write> dst: array<f32>;
@group(0) @binding(2) var<uniform> p: Params;

fn oetf(x: f32) -> f32 {
    if (x <= 0.0031308) { return x * 12.92; }
    return 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let i = gid.x + gid.y * 4194240u;
    if (i < p.n) {
        dst[i] = oetf(clamp(src[i] * p.gain, 0.0, 1.0));
    }
}
```

(`4194240 = 65535 × 64`, độ rộng một hàng workgroup khi dispatch tối đa 65535 workgroup theo trục x.)

- [ ] **Step 2: Viết test cho dung sai so sánh**

Tạo `spikes/tests/test_s2_compare.py`:

```python
import numpy as np
from s2_gpu_parity.compare import compare, verdict


def test_identical_arrays_pass():
    a = np.random.default_rng(0).random(3000, dtype=np.float32)
    m = compare(a, a)
    assert m["max_abs"] == 0.0 and m["max_level8"] == 0 and m["max_de2000"] == 0.0
    assert verdict(m) is True


def test_two_level_offset_fails():
    a = np.full(300, 0.5, dtype=np.float32)
    b = a.copy()
    b[0] += 0.01  # 2.55 mức 8-bit
    assert verdict(compare(a, b)) is False
```

Tạo `spikes/s2_gpu_parity/__init__.py` (rỗng).

- [ ] **Step 3: Viết test cho adapter và kernel**

Tạo `spikes/tests/test_s2_native.py`:

```python
import numpy as np
from s2_gpu_parity.gpu_native import pick_nvidia_adapter, adapter_tag, KernelRunner


def reference(x, gain):
    y = np.clip(x.astype(np.float64) * gain, 0, 1)
    return np.where(y <= 0.0031308, y * 12.92, 1.055 * y ** (1 / 2.4) - 0.055)


def test_pick_nvidia_adapter_returns_discrete_nvidia():
    a = pick_nvidia_adapter("Vulkan")
    assert "NVIDIA" in a.info["device"] and a.info["adapter_type"] == "DiscreteGPU"
    assert adapter_tag(a) == "nvidia_vulkan"


def test_kernel_matches_numpy_reference_on_nvidia():
    a = pick_nvidia_adapter("Vulkan")
    n = 3 * 1000
    x = np.random.default_rng(3).random(n, dtype=np.float32)
    out = KernelRunner(a, n).run(x, 1.7)
    assert np.abs(out - reference(x, 1.7)).max() < 1e-5
```

- [ ] **Step 4: Chạy, xác nhận thất bại**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s2_compare.py tests/test_s2_native.py -v`
Expected: FAIL `ModuleNotFoundError` cho `s2_gpu_parity.compare` và `s2_gpu_parity.gpu_native`.

- [ ] **Step 5: Cài đặt so sánh**

Tạo `spikes/s2_gpu_parity/compare.py`:

```python
import numpy as np

from common.color import delta_e2000_srgb

MAX_DE2000 = 1.0   # color-pipeline.md mục 8
MAX_LEVEL8 = 1


def compare(a, b):
    """a, b: mảng float32 phẳng chứa giá trị sRGB mã hóa trong [0,1], độ dài chia hết cho 3."""
    assert a.shape == b.shape and a.size % 3 == 0
    a64, b64 = a.astype(np.float64), b.astype(np.float64)
    de = delta_e2000_srgb(a64.reshape(-1, 3), b64.reshape(-1, 3))
    return {"max_abs": float(np.abs(a64 - b64).max()),
            "max_level8": int(np.abs(np.round(a64 * 255) - np.round(b64 * 255)).max()),
            "max_de2000": float(de.max()), "mean_de2000": float(de.mean())}


def verdict(m):
    return m["max_de2000"] < MAX_DE2000 and m["max_level8"] <= MAX_LEVEL8
```

- [ ] **Step 6: Cài đặt chạy kernel native**

Tạo `spikes/s2_gpu_parity/gpu_native.py`:

```python
from pathlib import Path

import numpy as np
import wgpu

HERE = Path(__file__).resolve().parent
WGSL = (HERE / "kernel.wgsl").read_text(encoding="utf-8-sig")


def parity_adapters():
    """Mọi adapter trừ OpenGL (gồm adapter loại CPU, để so sánh)."""
    return [a for a in wgpu.gpu.enumerate_adapters_sync() if a.info["backend_type"] != "OpenGL"]


def pick_nvidia_adapter(backend="Vulkan"):
    for a in parity_adapters():
        i = a.info
        if "NVIDIA" in i["device"] and i["adapter_type"] == "DiscreteGPU" and i["backend_type"] == backend:
            return a
    raise RuntimeError(f"no NVIDIA discrete adapter with backend {backend}")


def adapter_tag(a):
    i = a.info
    if i["adapter_type"] == "CPU":
        who = "cpu"
    elif "NVIDIA" in i["device"]:
        who = "nvidia"
    elif "AMD" in i["device"]:
        who = "amd"
    else:
        who = "other"
    return f"{who}_{i['backend_type'].lower()}"


class KernelRunner:
    def __init__(self, adapter, n):
        self.n = n
        self.dev = adapter.request_device_sync()
        nbytes = n * 4
        self.src = self.dev.create_buffer(size=nbytes, usage=wgpu.BufferUsage.STORAGE | wgpu.BufferUsage.COPY_DST)
        self.dst = self.dev.create_buffer(size=nbytes, usage=wgpu.BufferUsage.STORAGE | wgpu.BufferUsage.COPY_SRC)
        self.params = self.dev.create_buffer(size=8, usage=wgpu.BufferUsage.UNIFORM | wgpu.BufferUsage.COPY_DST)
        mod = self.dev.create_shader_module(code=WGSL)
        self.pipe = self.dev.create_compute_pipeline(layout="auto", compute={"module": mod, "entry_point": "main"})
        self.bind = self.dev.create_bind_group(layout=self.pipe.get_bind_group_layout(0), entries=[
            {"binding": 0, "resource": {"buffer": self.src}},
            {"binding": 1, "resource": {"buffer": self.dst}},
            {"binding": 2, "resource": {"buffer": self.params}},
        ])

    def run(self, data, gain):
        assert data.dtype == np.float32 and data.size == self.n
        q = self.dev.queue
        q.write_buffer(self.src, 0, data)
        q.write_buffer(self.params, 0, np.array([gain], np.float32).tobytes() + np.array([self.n], np.uint32).tobytes())
        enc = self.dev.create_command_encoder()
        cp = enc.begin_compute_pass()
        cp.set_pipeline(self.pipe)
        cp.set_bind_group(0, self.bind)
        groups = (self.n + 63) // 64
        cp.dispatch_workgroups(min(groups, 65535), (groups + 65534) // 65535)
        cp.end()
        q.submit([enc.finish()])
        return np.frombuffer(q.read_buffer(self.dst), dtype=np.float32).copy()
```

- [ ] **Step 7: Chạy test, xác nhận đạt**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s2_compare.py tests/test_s2_native.py -v`
Expected: 4 PASS.

- [ ] **Step 8: Sinh dữ liệu đầu vào dùng chung**

Tạo `spikes/s2_gpu_parity/make_input.py`:

```python
import json
from pathlib import Path

import numpy as np

DATA = Path(__file__).resolve().parent / "data"
N = 3 * 1024 * 1024
GAIN = 1.7


def main():
    DATA.mkdir(exist_ok=True)
    np.random.default_rng(0).random(N, dtype=np.float32).tofile(DATA / "input.f32")
    (DATA / "params.json").write_text(json.dumps({"gain": GAIN}), encoding="utf-8")
    print("wrote", DATA / "input.f32", N * 4, "bytes")


if __name__ == "__main__":
    main()
```

Run: `.\.venv\Scripts\python.exe s2_gpu_parity\make_input.py`
Expected: `wrote ...input.f32 12582912 bytes`.

- [ ] **Step 9: Chạy kernel trên mọi adapter, so sánh chéo và đo thời gian ở 26 megapixel**

Tạo `spikes/s2_gpu_parity/run_native.py`:

```python
import json
import statistics
import time
from pathlib import Path

import numpy as np

from common.report import write_report
from s2_gpu_parity.compare import compare, verdict
from s2_gpu_parity.gpu_native import parity_adapters, pick_nvidia_adapter, adapter_tag, KernelRunner

HERE = Path(__file__).resolve().parent
DATA = HERE / "data"
ROOT = HERE.parents[1]
DOCS = ROOT / "docs" / "spikes"
MP26 = 26_000_000 * 3


def main():
    x = np.fromfile(DATA / "input.f32", dtype=np.float32)
    gain = json.loads((DATA / "params.json").read_text(encoding="utf-8"))["gain"]
    results, outs = {}, {}
    for a in parity_adapters():
        tag = adapter_tag(a)
        try:
            out = KernelRunner(a, x.size).run(x, gain)
            out.tofile(DATA / f"out_native_{tag}.f32")
            outs[tag] = out
            results[tag] = {"device": a.info["device"], "backend": a.info["backend_type"], "status": "ok"}
        except Exception as e:  # ghi nguyên nhân thật, không nuốt lỗi
            results[tag] = {"device": a.info["device"], "backend": a.info["backend_type"],
                            "status": "FAILED: " + str(e).strip().splitlines()[-1]}
    base = pick_nvidia_adapter("Vulkan")
    base_tag = adapter_tag(base)
    for tag, out in outs.items():
        results[tag]["vs_" + base_tag] = compare(outs[base_tag], out)
        results[tag]["parity_ok"] = verdict(results[tag]["vs_" + base_tag])
    # đo thời gian ở 26 MP (3 kênh), chỉ trên GPU rời NVIDIA, 1 lần khởi động + 5 lần đo
    big = np.random.default_rng(1).random(MP26, dtype=np.float32)
    timing = {}
    for backend in ("Vulkan", "D3D12"):
        a = pick_nvidia_adapter(backend)
        r = KernelRunner(a, MP26)
        r.run(big, gain)
        ts = []
        for _ in range(5):
            t = time.perf_counter()
            r.run(big, gain)
            ts.append(time.perf_counter() - t)
        timing[adapter_tag(a)] = {"median_ms": round(statistics.median(ts) * 1000, 2),
                                  "runs_ms": [round(v * 1000, 2) for v in ts]}
    (DOCS / "S-2-native.json").write_text(json.dumps({"results": results, "timing_26mp": timing},
                                                     ensure_ascii=False, indent=2), encoding="utf-8")
    lines = ["| Adapter | Backend | Trạng thái | Khớp với " + base_tag + " | ΔE2000 tối đa | Sai khác 8-bit tối đa |", "|---|---|---|---|---|---|"]
    for tag, r in results.items():
        m = r.get("vs_" + base_tag)
        lines.append(f"| {r['device']} | {r['backend']} | {r['status']} | "
                     f"{'có' if r.get('parity_ok') else ('không' if m else 'n/a')} | "
                     f"{m['max_de2000']:.4f} | {m['max_level8']} |" if m else
                     f"| {r['device']} | {r['backend']} | {r['status']} | n/a | n/a | n/a |")
    body = "## So sánh native giữa các adapter\n\n" + "\n".join(lines) + \
           "\n\n## Thời gian kernel 26 MP × 3 kênh float32 (gồm ghi và đọc lại buffer)\n\n" + \
           "\n".join(f"- {k}: trung vị {v['median_ms']} ms (các lần: {v['runs_ms']})" for k, v in timing.items()) + "\n"
    write_report(DOCS / "S-2-native-results.md", "S-2a", "wgpu native: parity giữa adapter và thời gian 26 MP", body)
    print(body)


if __name__ == "__main__":
    main()
```

Run: `.\.venv\Scripts\python.exe -m s2_gpu_parity.run_native`
Expected: bảng kết quả; tệp `data/out_native_*.f32`, `docs/spikes/S-2-native.json`, `S-2-native-results.md`. GPU AMD qua Vulkan có thể báo `FAILED: Not enough memory left` ở bước 26 MP không xảy ra vì bước 26 MP chỉ chạy trên NVIDIA; ở bước parity (3 triệu float) nó nên chạy được. Nếu một adapter lỗi, giữ nguyên thông báo lỗi trong báo cáo.

- [ ] **Step 10: Báo cáo**

Dán bảng và số đo. Chưa ghi `S-2.json` ở task này; Task 4 ghi sau khi có kết quả trình duyệt.

---

### Task 4: S-2b — Cùng shader chạy trong trình duyệt (WebGPU) và khớp native

**Files:**
- Create: `spikes/s2_gpu_parity/page.html`, `spikes/s2_gpu_parity/serve_and_run.py`
- Test: `spikes/tests/test_s2_server.py`
- Output: `spikes/s2_gpu_parity/data/out_browser_*.f32`, `docs/spikes/S-2.json`, `docs/spikes/S-2-results.md`

**Interfaces:**
- Consumes: `kernel.wgsl`, `data/input.f32`, `data/params.json`, `data/out_native_nvidia_vulkan.f32` (Task 3); `compare.compare/verdict`.
- Produces: `serve_and_run.safe_name(name) -> str` (chỉ cho phép `[a-z0-9_]`), `docs/spikes/S-2.json`.

Đã kiểm chứng trước: `navigator.gpu` có mặt và yêu cầu adapter hiệu năng cao trả về `vendor: nvidia, architecture: ampere, shader-f16: true` trong Chrome 156, cả chế độ headless.

- [ ] **Step 1: Viết test cho tên tệp kết quả**

Tạo `spikes/tests/test_s2_server.py`:

```python
import pytest
from s2_gpu_parity.serve_and_run import safe_name


def test_safe_name_accepts_simple_names():
    assert safe_name("chrome") == "chrome"
    assert safe_name("msedge_1") == "msedge_1"


@pytest.mark.parametrize("bad", ["../x", "a/b", "A", "", "a b", "a.b"])
def test_safe_name_rejects_path_tricks(bad):
    with pytest.raises(ValueError):
        safe_name(bad)
```

- [ ] **Step 2: Chạy, xác nhận thất bại**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s2_server.py -v`
Expected: FAIL `ModuleNotFoundError: ...serve_and_run`.

- [ ] **Step 3: Viết trang WebGPU**

Dùng công cụ Write tạo `spikes/s2_gpu_parity/page.html`:

```html
<!doctype html>
<html><head><meta charset="utf-8"><title>S-2 WebGPU parity</title></head>
<body>
<script>
window.__done = false; window.__error = null; window.__adapter = null;
async function main() {
  const adapter = await navigator.gpu.requestAdapter({powerPreference: 'high-performance'});
  if (!adapter) throw new Error('no WebGPU adapter');
  const info = adapter.info || {};
  window.__adapter = {vendor: info.vendor, architecture: info.architecture, f16: adapter.features.has('shader-f16')};
  const device = await adapter.requestDevice();
  const wgsl = await (await fetch('/kernel.wgsl')).text();
  const gain = (await (await fetch('/data/params.json')).json()).gain;
  const input = new Float32Array(await (await fetch('/data/input.f32')).arrayBuffer());
  const n = input.length, bytes = input.byteLength;

  const src = device.createBuffer({size: bytes, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_DST});
  const dst = device.createBuffer({size: bytes, usage: GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC});
  const read = device.createBuffer({size: bytes, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST});
  const ub = device.createBuffer({size: 8, usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST});
  device.queue.writeBuffer(src, 0, input);
  const params = new ArrayBuffer(8);
  new Float32Array(params, 0, 1)[0] = gain;
  new Uint32Array(params, 4, 1)[0] = n;
  device.queue.writeBuffer(ub, 0, params);

  const module = device.createShaderModule({code: wgsl});
  const pipeline = device.createComputePipeline({layout: 'auto', compute: {module, entryPoint: 'main'}});
  const bind = device.createBindGroup({layout: pipeline.getBindGroupLayout(0), entries: [
    {binding: 0, resource: {buffer: src}},
    {binding: 1, resource: {buffer: dst}},
    {binding: 2, resource: {buffer: ub}},
  ]});
  const enc = device.createCommandEncoder();
  const pass = enc.beginComputePass();
  pass.setPipeline(pipeline); pass.setBindGroup(0, bind);
  const groups = Math.ceil(n / 64);
  pass.dispatchWorkgroups(Math.min(groups, 65535), Math.ceil(groups / 65535));
  pass.end();
  enc.copyBufferToBuffer(dst, 0, read, 0, bytes);
  device.queue.submit([enc.finish()]);
  await read.mapAsync(GPUMapMode.READ);
  const out = new Float32Array(read.getMappedRange().slice(0));
  read.unmap();
  const name = new URLSearchParams(location.search).get('name');
  const r = await fetch('/result?name=' + name, {method: 'POST', body: out});
  if (!r.ok) throw new Error('POST failed ' + r.status);
  window.__done = true;
}
main().catch(e => { window.__error = String(e); });
</script>
</body></html>
```

- [ ] **Step 4: Cài đặt máy chủ nhỏ và bộ chạy**

Tạo `spikes/s2_gpu_parity/serve_and_run.py`:

```python
import http.server
import json
import re
import threading
from pathlib import Path

import numpy as np
from playwright.sync_api import sync_playwright

from common.report import write_report, write_json_result
from s2_gpu_parity.compare import compare, verdict

HERE = Path(__file__).resolve().parent
DATA = HERE / "data"
DOCS = HERE.parents[1] / "docs" / "spikes"
PORT = 8765
CHANNELS = {"chrome": "chrome", "msedge": "msedge"}
NAME_RE = re.compile(r"^[a-z0-9_]+$")


def safe_name(name):
    if not NAME_RE.match(name or ""):
        raise ValueError("unsafe name: " + repr(name))
    return name


class Handler(http.server.BaseHTTPRequestHandler):
    ROUTES = {"/kernel.wgsl": (HERE / "kernel.wgsl", "text/plain"),
              "/data/input.f32": (DATA / "input.f32", "application/octet-stream"),
              "/data/params.json": (DATA / "params.json", "application/json")}

    def do_GET(self):
        path = self.path.split("?")[0]
        if path == "/":
            f, ctype = HERE / "page.html", "text/html"
        else:
            f, ctype = self.ROUTES.get(path, (None, None))
        if f is None or not f.exists():
            self.send_response(404); self.end_headers(); return
        body = f.read_bytes()
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        if not self.path.startswith("/result?name="):
            self.send_response(404); self.end_headers(); return
        name = safe_name(self.path.split("name=", 1)[1])
        body = self.rfile.read(int(self.headers["Content-Length"]))
        (DATA / f"out_browser_{name}.f32").write_bytes(body)
        self.send_response(204); self.end_headers()

    def log_message(self, *a):
        pass


def main():
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    base = np.fromfile(DATA / "out_native_nvidia_vulkan.f32", dtype=np.float32)
    rows, all_ok = [], True
    with sync_playwright() as p:
        for name, channel in CHANNELS.items():
            row = {"browser": name}
            try:
                b = p.chromium.launch(channel=channel, headless=True)
                page = b.new_page()
                page.goto(f"http://127.0.0.1:{PORT}/?name={name}")
                page.wait_for_function("window.__done === true || window.__error !== null", timeout=120000)
                err = page.evaluate("window.__error")
                row["browser_version"] = b.version
                row["adapter"] = page.evaluate("window.__adapter")
                b.close()
                if err:
                    row["status"] = "FAILED: " + err
                else:
                    out = np.fromfile(DATA / f"out_browser_{name}.f32", dtype=np.float32)
                    m = compare(base, out)
                    row.update(status="ok", metrics=m, parity_ok=verdict(m))
            except Exception as e:
                row["status"] = "FAILED: " + repr(e)[:300]
            all_ok = all_ok and row.get("parity_ok", False)
            rows.append(row)
    srv.shutdown()
    native = json.loads((DOCS / "S-2-native.json").read_text(encoding="utf-8"))
    native_ok = all(r.get("parity_ok", True) for r in native["results"].values() if r["status"] == "ok")
    lines = ["| Trình duyệt | Phiên bản | Adapter | Trạng thái | ΔE2000 tối đa | Sai khác 8-bit tối đa | Khớp |", "|---|---|---|---|---|---|---|"]
    for r in rows:
        m = r.get("metrics")
        head = f"| {r['browser']} | {r.get('browser_version', 'n/a')} | {r.get('adapter')} | {r['status']} | "
        if m:
            lines.append(head + f"{m['max_de2000']:.4f} | {m['max_level8']} | {'có' if r['parity_ok'] else 'không'} |")
        else:
            lines.append(head + "n/a | n/a | không |")
    body = ("## Trình duyệt (WebGPU) so với native NVIDIA Vulkan\n\n" + "\n".join(lines) +
            "\n\nDung sai: ΔE2000 tối đa nhỏ hơn 1 và sai khác 8-bit tối đa 1 bậc (color-pipeline.md mục 8). "
            f"Native giữa các adapter: {'khớp' if native_ok else 'CÓ ADAPTER KHÔNG KHỚP, xem S-2-native-results.md'}.\n\n"
            "## Giới hạn\n\nKernel thử chỉ gồm nhân hệ số, kẹp và hàm truyền sRGB trên float32, chưa gồm HSL, đường cong, LUT. "
            "Chưa kiểm chứng: build Rust sang `wasm32` (Rust chưa cài trên máy, làm đầu GĐ1) và render theo tile.\n")
    write_report(DOCS / "S-2-results.md", "S-2", "wgpu native và WebGPU: parity", body)
    write_json_result(DOCS / "S-2.json", "S-2", "PASS" if (all_ok and native_ok) else "FAIL",
                      ["docs/spikes/S-2-results.md", "docs/spikes/S-2-native-results.md"],
                      {"browsers": {r["browser"]: r.get("metrics") for r in rows}, "timing_26mp": native["timing_26mp"]})
    print(body)


if __name__ == "__main__":
    main()
```

- [ ] **Step 5: Chạy test**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s2_server.py -v`
Expected: 7 PASS (1 test chấp nhận tên hợp lệ và 6 trường hợp tên bị từ chối).

- [ ] **Step 6: Chạy kiểm chứng trong trình duyệt**

Run: `.\.venv\Scripts\python.exe -m s2_gpu_parity.serve_and_run`
Expected: bảng 2 dòng (Chrome, Edge). `docs/spikes/S-2.json` có `verdict` `PASS` hoặc `FAIL` theo số đo. Nếu một trình duyệt báo lỗi (ví dụ không có WebGPU), giữ nguyên thông báo; không thử đổi cờ trình duyệt để "làm cho đạt" mà không ghi lại.

- [ ] **Step 7: Báo cáo**

Dán `S-2-results.md` và `S-2-native-results.md`.

---

### Task 5: S-1 — LibRaw đọc được RAW của từng hãng

**Files:**
- Create: `spikes/s1_raw_decode.py`
- Test: `spikes/tests/test_s1.py`
- Input (chủ dự án cung cấp): `spikes/samples/manifest.csv`, `spikes/samples/<hãng>/<file RAW>`
- Output: `docs/spikes/S-1.json`, `docs/spikes/S-1-results.md`, `spikes/out/s1/*.png`

**Interfaces:**
- Consumes: `common.color.linear_to_srgb`, `REC2020_TO_SRGB`; `common.report`.
- Produces: `load_manifest(path) -> list[dict]` (khóa `file, brand, model, notes`), `classify(exc) -> str`, `safe(fn) -> value | "n/a (lỗi)"`, `decode(path) -> dict`.

**Tiêu chí (test-plan.md mục 10):** S-1 "LibRaw decode được RAW mỗi hãng cần thiết?" Đạt khi "Mỗi hãng có ít nhất một file thật decode đúng (kiểm tra mắt + metadata)". Không đạt thì "Ghi mức D cho model/định dạng; xem xét thư viện khác hoặc loại khỏi phạm vi". Hãng cần thiết theo DEC-007: Canon, Nikon, Sony.

**Phạm vi:** rawpy 0.28.0 bọc LibRaw 0.22.2, là bản LibRaw mà dự án sẽ dùng khi ghi nhận kết quả (ghi phiên bản vào báo cáo).

- [ ] **Step 1: Mẫu manifest cho chủ dự án**

Tạo `spikes/samples/manifest.template.csv` (chủ dự án sao thành `manifest.csv` và điền; không phải dữ liệu thật):

```
file,brand,model,notes
canon/ten_file_cua_ban_1.CR3,Canon,EOS RP,
nikon/ten_file_cua_ban_2.NEF,Nikon,D750,
sony/ten_file_cua_ban_3.ARW,Sony,model Sony thực tế,
```

Cột `brand` phải đúng một trong `Canon`, `Nikon`, `Sony`, hoặc hãng khác nếu có. Cột `model` do chủ dự án điền vì plan không đoán model từ tệp.

- [ ] **Step 2: Viết test cho các hàm không cần file RAW**

Tạo `spikes/tests/test_s1.py`:

```python
import numpy as np
import pytest
from s1_raw_decode import load_manifest, classify, safe, brands_status


def test_load_manifest_parses_and_strips(tmp_path):
    p = tmp_path / "m.csv"
    p.write_text("file,brand,model,notes\ncanon/a.CR3, Canon ,EOS RP,\n,,,\n", encoding="utf-8")
    rows = load_manifest(p)
    assert rows == [{"file": "canon/a.CR3", "brand": "Canon", "model": "EOS RP", "notes": ""}]


def test_load_manifest_requires_columns(tmp_path):
    p = tmp_path / "m.csv"
    p.write_text("file,brand\na,b\n", encoding="utf-8")
    with pytest.raises(KeyError):
        load_manifest(p)


def test_classify_by_exception_name():
    class LibRawFileUnsupportedError(Exception): ...
    class LibRawDataError(Exception): ...
    assert classify(LibRawFileUnsupportedError()) == "UNSUPPORTED_FORMAT"
    assert classify(LibRawDataError()) == "DECODE_ERROR"
    assert classify(ValueError()) == "OTHER:ValueError"


def test_safe_returns_na_on_error():
    assert safe(lambda: 1 / 0).startswith("n/a")
    assert safe(lambda: 5) == 5


def test_brands_status_requires_one_ok_per_required_brand():
    rows = [{"brand": "Canon", "status": "ok"}, {"brand": "Nikon", "status": "UNSUPPORTED_FORMAT"}]
    st = brands_status(rows, ["Canon", "Nikon", "Sony"])
    assert st == {"Canon": "ok", "Nikon": "fail", "Sony": "no_sample"}
```

- [ ] **Step 3: Chạy, xác nhận thất bại**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s1.py -v`
Expected: FAIL `ModuleNotFoundError: No module named 's1_raw_decode'`.

- [ ] **Step 4: Cài đặt**

Tạo `spikes/s1_raw_decode.py`:

```python
import csv
import json
import statistics
import sys
import time
from pathlib import Path

import numpy as np
import rawpy
from PIL import Image

from common.color import linear_to_srgb, REC2020_TO_SRGB
from common.report import write_report, write_json_result

ROOT = Path(__file__).resolve().parents[1]
SAMPLES = ROOT / "spikes" / "samples"
OUT = ROOT / "spikes" / "out" / "s1"
DOCS = ROOT / "docs" / "spikes"
REQUIRED_BRANDS = ["Canon", "Nikon", "Sony"]  # DEC-007


def load_manifest(path):
    rows = []
    with open(path, encoding="utf-8-sig", newline="") as f:
        for r in csv.DictReader(f):
            if not (r["file"] or "").strip():
                continue
            rows.append({"file": r["file"].strip(), "brand": r["brand"].strip(),
                         "model": r["model"].strip(), "notes": (r.get("notes") or "").strip()})
    return rows


def classify(exc):
    name = type(exc).__name__
    if name == "LibRawFileUnsupportedError":
        return "UNSUPPORTED_FORMAT"
    if name in ("LibRawDataError", "LibRawIOError", "LibRawUnsufficientMemoryError"):
        return "DECODE_ERROR"
    return "OTHER:" + name


def safe(fn):
    try:
        return fn()
    except Exception as e:
        return f"n/a ({type(e).__name__})"


def brands_status(rows, required):
    out = {}
    for b in required:
        mine = [r for r in rows if r["brand"] == b]
        out[b] = "no_sample" if not mine else ("ok" if any(r["status"] == "ok" for r in mine) else "fail")
    return out


def decode(path):
    t0 = time.perf_counter()
    with rawpy.imread(str(path)) as raw:
        rgb = raw.postprocess(use_camera_wb=True, no_auto_bright=True, output_bps=16,
                              output_color=rawpy.ColorSpace.Rec2020, gamma=(1, 1),
                              demosaic_algorithm=rawpy.DemosaicAlgorithm.AHD)
        info = {
            "color_desc": safe(lambda: raw.color_desc.decode("ascii", "replace")),
            "raw_type": safe(lambda: str(raw.raw_type)),
            "sizes": safe(lambda: {k: int(getattr(raw.sizes, k)) for k in ("raw_width", "raw_height", "width", "height", "flip")}),
            "white_level": safe(lambda: int(raw.white_level)),
            "black_level_per_channel": safe(lambda: [int(v) for v in raw.black_level_per_channel]),
            "camera_whitebalance": safe(lambda: [float(v) for v in raw.camera_whitebalance]),
            "rgb_xyz_matrix_is_all_zero": safe(lambda: bool(np.allclose(raw.rgb_xyz_matrix, 0))),
        }
    seconds = time.perf_counter() - t0
    h, w, _ = rgb.shape
    clipped = float((rgb == 65535).any(axis=2).mean())
    return {"rgb": rgb, "seconds": seconds, "megapixels": h * w / 1e6, "clipped_fraction": clipped, "info": info}


def preview(rgb16, dest):
    lin = rgb16.astype(np.float32) / 65535.0
    srgb_lin = np.clip(lin @ REC2020_TO_SRGB.T.astype(np.float32), 0, 1)
    img8 = np.round(linear_to_srgb(srgb_lin) * 255).astype(np.uint8)
    im = Image.fromarray(img8)
    im.thumbnail((1600, 1600))
    dest.parent.mkdir(parents=True, exist_ok=True)
    im.save(dest)


def main():
    manifest = SAMPLES / "manifest.csv"
    if not manifest.exists():
        write_json_result(DOCS / "S-1.json", "S-1", "BLOCKED", [],
                          {"reason": "thiếu spikes/samples/manifest.csv; cần file RAW thật của chủ dự án (ASM-011)"})
        print("BLOCKED: thiếu spikes/samples/manifest.csv")
        return 0
    rows = []
    for m in load_manifest(manifest):
        path = SAMPLES / m["file"]
        row = dict(m, status="", seconds=None, megapixels=None, preview="", info={})
        if not path.exists():
            row["status"] = "FILE_MISSING"
        else:
            try:
                d = decode(path)
                row.update(status="ok", seconds=round(d["seconds"], 3), megapixels=round(d["megapixels"], 2),
                           clipped_fraction=round(d["clipped_fraction"], 5), info=d["info"])
                dest = OUT / (Path(m["file"]).stem + ".png")
                preview(d["rgb"], dest)
                row["preview"] = str(dest.relative_to(ROOT))
            except Exception as e:
                row["status"] = classify(e)
                row["error"] = str(e)[:300]
        rows.append(row)
    st = brands_status(rows, REQUIRED_BRANDS)
    all_brands_ok = all(v == "ok" for v in st.values())
    ok_rows = [r for r in rows if r["status"] == "ok"]
    per_mp = [r["seconds"] / r["megapixels"] for r in ok_rows]
    lines = ["| Hãng | Model | Tệp | Trạng thái | Giây | MP | Pixel bão hòa | Xem trước | Kiểm tra mắt |", "|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        lines.append(f"| {r['brand']} | {r['model']} | {r['file']} | {r['status']} | {r['seconds']} | {r['megapixels']} | "
                     f"{r.get('clipped_fraction','')} | {r['preview']} | (chủ dự án điền) |")
    body = ("## Kết quả từng tệp (rawpy, LibRaw, demosaic AHD, cân bằng trắng của máy, Rec.2020 tuyến tính 16-bit)\n\n" + "\n".join(lines) +
            f"\n\n## Theo hãng cần thiết\n\n" + "\n".join(f"- {b}: {v}" for b, v in st.items()) +
            (f"\n\n## Thời gian đọc\n\nTrung vị {statistics.median(per_mp):.3f} giây mỗi megapixel trên {len(per_mp)} tệp (máy hiện có, 1 lần đọc mỗi tệp; số này là một dữ liệu đầu vào cho Q-009, chưa phải chỉ tiêu).\n" if per_mp else "") +
            "\n## Còn lại\n\nTiêu chí cần cả kiểm tra mắt: chủ dự án xem ảnh trong `spikes/out/s1/` và xác nhận màu, hướng, không viền hay vệt. "
            "Đến khi xác nhận, kết quả là `PENDING_OWNER`. Đọc được không đồng nghĩa màu đúng: hiệu chuẩn màu là việc của GĐ4.\n")
    write_report(DOCS / "S-1-results.md", "S-1", "LibRaw đọc RAW từng hãng", body)
    verdict = "FAIL" if any(v == "fail" for v in st.values()) else ("BLOCKED" if any(v == "no_sample" for v in st.values()) else "PENDING_OWNER")
    write_json_result(DOCS / "S-1.json", "S-1", verdict, ["docs/spikes/S-1-results.md"],
                      {"brands": st, "files": [{k: r[k] for k in ("brand", "model", "file", "status", "seconds", "megapixels")} for r in rows]})
    print(body)
    return 0


if __name__ == "__main__":
    sys.exit(main())
```

- [ ] **Step 5: Chạy test, xác nhận đạt**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s1.py -v`
Expected: 5 PASS.

- [ ] **Step 6: Chạy spike**

Chỉ chạy khi chủ dự án đã đặt file RAW và `manifest.csv`.

Run: `.\.venv\Scripts\python.exe s1_raw_decode.py`
Expected: nếu chưa có manifest, in `BLOCKED: ...` và ghi `S-1.json` verdict `BLOCKED` (đây là kết quả hợp lệ, không phải lỗi). Nếu có, bảng kết quả và verdict `PENDING_OWNER` (đủ ba hãng đọc được) hoặc `FAIL`. Không bao giờ chuyển sang `PASS` trong task này.

- [ ] **Step 7: Xác nhận kiểm tra mắt (chỉ khi chủ dự án đã nói rõ)**

Khi chủ dự án xác nhận bằng lời rằng ảnh xem trước đúng, sửa `docs/spikes/S-1.json` đổi `verdict` thành `PASS` và ghi câu xác nhận của chủ dự án vào `S-1-results.md`. Subagent không tự xác nhận thay chủ dự án.

- [ ] **Step 8: Cập nhật ma trận hỗ trợ RAW từ bằng chứng**

Với mỗi model có dòng `ok` trong `S-1.json`, sửa đúng dòng đó trong `docs/specs/raw-support-matrix.md` mục "Model ưu tiên 1": cột Kiểm chứng đổi thành `Đọc được (rawpy 0.28.0, LibRaw 0.22.2, <ngày>); chờ kiểm tra mắt và hiệu chuẩn`. Dòng lỗi ghi mã lỗi thật (`UNSUPPORTED_FORMAT`...). Không đổi dòng không có file mẫu.

---

### Task 6: S-3 — Linear DNG, TIFF 16-bit và LUT mở đúng trong Affinity 3.3

**Files:**
- Create: `spikes/s3_linear_dng/__init__.py`, `chart.py`, `dng.py`, `cube.py`, `make_files.py`, `compare_affinity.py`
- Test: `spikes/tests/test_s3.py`
- Output: `spikes/out/s3/*` (tệp để mở trong Affinity), `docs/spikes/S-3-protocol.md`, `docs/spikes/S-3.json`

**Interfaces:**
- Consumes: `common.color`, `common.report`.
- Produces:
  - `chart.chart_values() -> (24,3)`, `chart.chart_image() -> (400,600,3)` sRGB mã hóa [0,1], `chart.patch_means(img) -> (24,3)`.
  - `dng.write_linear_dng(path, linear_srgb, tone_curve_identity=False)`, `dng.write_srgb_tiff16(path, srgb_encoded)`.
  - `cube.identity_lut(size)`, `cube.warm_lut(size)`, `cube.write_cube(path, lut, title)`, `cube.apply_lut(lut, rgb)`.
  - `compare_affinity.compare_patches(ref, got) -> dict`, `compare_affinity.update_s3_json(path, name, result)`.

**Tiêu chí (test-plan.md mục 10):** S-3 "Linear DNG mở đúng trong Affinity 3.3 (ưu tiên, DEC-030) và Photoshop/ACR (ưu tiên thấp)?" Đạt khi "Ảnh hiển thị khớp bản bake trong dung sai, hoặc có cách nhúng profile khiến khớp". Không đạt thì "Bỏ Linear DNG; TIFF 16-bit là chế độ chính xác duy nhất". Dung sai: ΔE2000 tối đa nhỏ hơn 1 (color-pipeline.md mục 8).

**Điều đã kiểm chứng:** `tifffile` ghi được Linear DNG 3 mẫu 16-bit (cần `planarconfig="contig"` và `metadata=None`), đọc lại đúng các tag DNG 50706, 50707, 50708, 50721, 50728, 50778; nhúng ICC sRGB (588 byte) đọc lại đúng. **Chưa kiểm chứng:** Affinity 3.3 xử lý các tệp này thế nào. Đó là điều spike này đo.

- [ ] **Step 1: Viết test**

Tạo `spikes/tests/test_s3.py`:

```python
import json
import numpy as np
import tifffile
from s3_linear_dng.chart import chart_values, chart_image, patch_means
from s3_linear_dng.dng import write_linear_dng, write_srgb_tiff16, SRGB_TO_XYZ_D50
from s3_linear_dng.cube import identity_lut, warm_lut, write_cube, apply_lut
from s3_linear_dng.compare_affinity import compare_patches, update_s3_json


def test_chart_has_24_distinct_patches_and_patch_means_recover_values():
    v = chart_values()
    assert v.shape == (24, 3) and len({tuple(r) for r in v.round(6)}) == 24
    assert np.allclose(patch_means(chart_image()), v, atol=1e-9)


def test_matrix_maps_white_to_d50():
    assert np.allclose(SRGB_TO_XYZ_D50 @ np.ones(3), [0.9642, 1.0, 0.8249], atol=1e-3)


def test_linear_dng_tags_and_roundtrip(tmp_path):
    lin = np.random.default_rng(0).random((48, 64, 3))
    p = tmp_path / "a.dng"
    write_linear_dng(p, lin)
    with tifffile.TiffFile(p) as tf:
        pg = tf.pages[0]
        assert len(tf.pages) == 1 and int(pg.photometric) == 34892 and pg.samplesperpixel == 3
        assert pg.tags[50706].value == b"\x01\x04\x00\x00" and pg.tags[50778].value == 23
        assert np.array_equal(tf.asarray(), np.round(lin * 65535).astype(np.uint16))


def test_linear_dng_tone_curve_variant_adds_profile_tags(tmp_path):
    p = tmp_path / "b.dng"
    write_linear_dng(p, np.zeros((8, 8, 3)), tone_curve_identity=True)
    with tifffile.TiffFile(p) as tf:
        tags = tf.pages[0].tags
        assert 50936 in tags and 50940 in tags


def test_tiff16_embeds_srgb_icc(tmp_path):
    p = tmp_path / "c.tif"
    write_srgb_tiff16(p, np.full((8, 8, 3), 0.5))
    with tifffile.TiffFile(p) as tf:
        pg = tf.pages[0]
        assert pg.dtype == np.uint16 and pg.shape == (8, 8, 3) and 34675 in pg.tags


def test_cube_file_layout_and_lut_math(tmp_path):
    lut = identity_lut(5)
    p = tmp_path / "x.cube"
    write_cube(p, lut, "t")
    lines = p.read_text(encoding="utf-8").splitlines()
    assert lines[1] == "LUT_3D_SIZE 5" and len(lines) == 4 + 5 ** 3
    assert lines[5] == "0.250000 0.000000 0.000000"  # R chạy nhanh nhất
    x = np.random.default_rng(2).random((20, 3))
    assert np.abs(apply_lut(identity_lut(33), x) - x).max() < 1e-12
    assert np.allclose(apply_lut(warm_lut(33), np.array([0.5, 0.5, 0.5])), [0.53, 0.5, 0.47], atol=1e-9)


def test_compare_patches_zero_for_identical_and_positive_when_shifted():
    ref = chart_values()
    assert compare_patches(ref, ref)["max_de2000"] == 0.0
    assert compare_patches(ref, np.clip(ref + 0.05, 0, 1))["max_de2000"] > 1.0


def test_update_s3_json_verdict_logic(tmp_path):
    p = tmp_path / "S-3.json"
    update_s3_json(p, "control", {"max_de2000": 0.2})
    assert json.loads(p.read_text(encoding="utf-8"))["verdict"] == "PENDING_OWNER"
    update_s3_json(p, "dng_a", {"max_de2000": 0.4})
    assert json.loads(p.read_text(encoding="utf-8"))["verdict"] == "PASS"
    update_s3_json(p, "dng_a", {"max_de2000": 7.0})
    assert json.loads(p.read_text(encoding="utf-8"))["verdict"] == "FAIL"
```

- [ ] **Step 2: Chạy, xác nhận thất bại**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s3.py -v`
Expected: FAIL `ModuleNotFoundError: No module named 's3_linear_dng'`.

- [ ] **Step 3: Cài đặt bảng màu tổng hợp**

Tạo `spikes/s3_linear_dng/__init__.py` (rỗng). Tạo `spikes/s3_linear_dng/chart.py`:

```python
import colorsys

import numpy as np

PATCH = 100
COLS, ROWS = 6, 4


def chart_values():
    """24 màu sRGB mã hóa trong [0,1], shape (24,3). Tổng hợp, KHÔNG phải ColorChecker."""
    vals = []
    for g in (0, 51, 102, 153, 204, 255):
        vals.append((g / 255,) * 3)
    for rgb in ((0.9, 0, 0), (0, 0.9, 0), (0, 0, 0.9), (0, 0.9, 0.9), (0.9, 0, 0.9), (0.9, 0.9, 0)):
        vals.append(rgb)
    for k in range(12):
        vals.append(colorsys.hsv_to_rgb(k / 12, 0.5, 0.7))
    return np.array(vals, dtype=np.float64)


def chart_image():
    vals = chart_values()
    img = np.zeros((ROWS * PATCH, COLS * PATCH, 3))
    for idx, v in enumerate(vals):
        r, c = divmod(idx, COLS)
        img[r * PATCH:(r + 1) * PATCH, c * PATCH:(c + 1) * PATCH] = v
    return img


def patch_means(img):
    """Trung bình 60% giữa của mỗi ô -> (24,3)."""
    m = PATCH // 5
    out = []
    for idx in range(COLS * ROWS):
        r, c = divmod(idx, COLS)
        block = img[r * PATCH + m:(r + 1) * PATCH - m, c * PATCH + m:(c + 1) * PATCH - m]
        out.append(block.reshape(-1, 3).mean(axis=0))
    return np.array(out)
```

- [ ] **Step 4: Cài đặt ghi DNG và TIFF**

Tạo `spikes/s3_linear_dng/dng.py`:

```python
import numpy as np
import tifffile
from PIL import ImageCms

SRGB_TO_XYZ_D50 = np.array([[0.4360747, 0.3850649, 0.1430804],
                            [0.2225045, 0.7168786, 0.0606169],
                            [0.0139322, 0.0971045, 0.7141733]])


def _srational(values, scale=10000):
    return [(int(round(v * scale)), scale) for v in np.asarray(values, dtype=np.float64).flatten()]


def write_linear_dng(path, linear_srgb, tone_curve_identity=False, model="EDP S-3 linear sRGB"):
    """Linear DNG 16-bit. Dữ liệu là sRGB tuyến tính; ColorMatrix1 ánh xạ XYZ(D50) sang chính không gian đó."""
    data = np.clip(np.round(np.asarray(linear_srgb) * 65535.0), 0, 65535).astype(np.uint16)
    extratags = [
        (50706, 1, 4, (1, 4, 0, 0), True),                           # DNGVersion
        (50707, 1, 4, (1, 1, 0, 0), True),                           # DNGBackwardVersion
        (50708, 2, 0, model, True),                                  # UniqueCameraModel
        (50721, 10, 9, _srational(np.linalg.inv(SRGB_TO_XYZ_D50)), True),  # ColorMatrix1
        (50728, 5, 3, [(1, 1), (1, 1), (1, 1)], True),               # AsShotNeutral
        (50778, 3, 1, 23, True),                                     # CalibrationIlluminant1 = D50
    ]
    if tone_curve_identity:
        extratags += [(50936, 2, 0, "EDP linear", True),             # ProfileName
                      (50940, 11, 4, (0.0, 0.0, 1.0, 1.0), True)]    # ProfileToneCurve (đường chéo)
    tifffile.imwrite(path, data, photometric=tifffile.PHOTOMETRIC.LINEAR_RAW, planarconfig="contig",
                     extratags=extratags, metadata=None)


def write_srgb_tiff16(path, srgb_encoded):
    data = np.clip(np.round(np.asarray(srgb_encoded) * 65535.0), 0, 65535).astype(np.uint16)
    icc = ImageCms.ImageCmsProfile(ImageCms.createProfile("sRGB")).tobytes()
    tifffile.imwrite(path, data, photometric="rgb", iccprofile=icc, metadata=None)
```

- [ ] **Step 5: Cài đặt LUT .cube**

Tạo `spikes/s3_linear_dng/cube.py`:

```python
import numpy as np


def identity_lut(size=33):
    """Shape (S,S,S,3) lập chỉ mục [b][g][r]; làm phẳng theo C-order cho R chạy nhanh nhất (đúng thứ tự .cube)."""
    g = np.linspace(0, 1, size)
    b, gg, r = np.meshgrid(g, g, g, indexing="ij")
    return np.stack([r, gg, b], axis=-1)


def warm_lut(size=33):
    lut = identity_lut(size)
    lut[..., 0] = np.clip(lut[..., 0] * 1.06, 0, 1)
    lut[..., 2] = lut[..., 2] * 0.94
    return lut


def write_cube(path, lut, title="EDP S-3"):
    size = lut.shape[0]
    lines = [f'TITLE "{title}"', f"LUT_3D_SIZE {size}", "DOMAIN_MIN 0.0 0.0 0.0", "DOMAIN_MAX 1.0 1.0 1.0"]
    lines += [f"{r:.6f} {g:.6f} {b:.6f}" for r, g, b in lut.reshape(-1, 3)]
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")


def apply_lut(lut, rgb):
    """Nội suy tam tuyến. rgb (...,3) trong [0,1]."""
    s = lut.shape[0]
    x = np.clip(np.asarray(rgb, dtype=np.float64), 0, 1) * (s - 1)
    i0 = np.minimum(np.floor(x).astype(int), s - 2)
    f = x - i0
    out = 0.0
    for db in (0, 1):
        for dg in (0, 1):
            for dr in (0, 1):
                wr = f[..., 0] if dr else 1 - f[..., 0]
                wg = f[..., 1] if dg else 1 - f[..., 1]
                wb = f[..., 2] if db else 1 - f[..., 2]
                corner = lut[i0[..., 2] + db, i0[..., 1] + dg, i0[..., 0] + dr]
                out = out + (wr * wg * wb)[..., None] * corner
    return out
```

- [ ] **Step 6: Cài đặt so sánh và cập nhật kết quả**

Tạo `spikes/s3_linear_dng/compare_affinity.py`:

```python
import argparse
import json
from pathlib import Path

import numpy as np
import tifffile

from common.color import delta_e2000_srgb
from common.report import write_json_result
from s3_linear_dng.chart import chart_values, patch_means
from s3_linear_dng.cube import apply_lut, warm_lut, identity_lut

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs" / "spikes"
MAX_DE2000 = 1.0  # color-pipeline.md mục 8


def compare_patches(ref, got):
    de = delta_e2000_srgb(np.asarray(ref), np.asarray(got))
    return {"max_de2000": float(de.max()), "mean_de2000": float(de.mean()), "per_patch": [round(float(v), 4) for v in de]}


def update_s3_json(path, name, result):
    path = Path(path)
    doc = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {"numbers": {}}
    numbers = doc.get("numbers", {})
    numbers[name] = {"max_de2000": result["max_de2000"]}
    control = numbers.get("control")
    dngs = [numbers[k]["max_de2000"] for k in ("dng_a", "dng_b") if k in numbers]
    if control is not None and dngs:
        ok = control["max_de2000"] < MAX_DE2000 and min(dngs) < MAX_DE2000
        verdict = "PASS" if ok else "FAIL"
    else:
        verdict = "PENDING_OWNER"
    write_json_result(path, "S-3", verdict, ["docs/spikes/S-3-protocol.md"], numbers)


def reference_for(name):
    base = chart_values()
    if name == "cube_warm":
        return apply_lut(warm_lut(33), base)
    return base  # control, dng_a, dng_b, cube_identity: đúng bằng bảng màu gốc


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--name", required=True, choices=["control", "dng_a", "dng_b", "cube_identity", "cube_warm"])
    ap.add_argument("--file", required=True, help="TIFF xuất từ Affinity 3.3, cùng kích thước 600x400")
    a = ap.parse_args()
    img = tifffile.imread(a.file)
    scale = 65535.0 if img.dtype == np.uint16 else 255.0
    img = img[..., :3].astype(np.float64) / scale
    if img.shape != (400, 600, 3):
        raise SystemExit(f"kích thước {img.shape} khác (400, 600, 3); xuất lại không đổi kích thước")
    res = compare_patches(reference_for(a.name), patch_means(img))
    print(json.dumps({"name": a.name, "max_de2000": res["max_de2000"], "mean_de2000": res["mean_de2000"]}, indent=2))
    update_s3_json(DOCS / "S-3.json", a.name, res)


if __name__ == "__main__":
    main()
```

- [ ] **Step 7: Chạy test, xác nhận đạt**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s3.py -v`
Expected: 8 PASS.

- [ ] **Step 8: Sinh các tệp để mở trong Affinity**

Tạo `spikes/s3_linear_dng/make_files.py`:

```python
from pathlib import Path

from common.color import srgb_to_linear
from s3_linear_dng.chart import chart_image
from s3_linear_dng.cube import identity_lut, warm_lut, write_cube
from s3_linear_dng.dng import write_linear_dng, write_srgb_tiff16

OUT = Path(__file__).resolve().parents[1] / "out" / "s3"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    img = chart_image()
    write_srgb_tiff16(OUT / "chart_srgb16.tif", img)
    write_linear_dng(OUT / "chart_linear_A.dng", srgb_to_linear(img))
    write_linear_dng(OUT / "chart_linear_B_tonecurve.dng", srgb_to_linear(img), tone_curve_identity=True)
    write_cube(OUT / "identity_33.cube", identity_lut(33), "EDP identity")
    write_cube(OUT / "warm_33.cube", warm_lut(33), "EDP warm")
    print("wrote files to", OUT)


if __name__ == "__main__":
    main()
```

Run: `.\.venv\Scripts\python.exe -m s3_linear_dng.make_files`
Expected: `wrote files to ...\spikes\out\s3`; thư mục chứa 5 tệp.

- [ ] **Step 9: Viết quy trình thủ công cho chủ dự án**

Dùng công cụ Write tạo `docs/spikes/S-3-protocol.md`:

````markdown
# S-3 — Quy trình thủ công với Affinity 3.3

Mục đích: đo xem Affinity 3.3 mở các tệp do hệ thống sinh ra có đúng màu không (test-plan.md mục 10, S-3). Đây là bước chỉ chủ dự án làm được. Ghi lại **đúng tên menu và tùy chọn thực tế** bạn dùng, vì plan không giả định giao diện của Affinity.

Tệp nằm trong `E:\Project\EDP\spikes\out\s3\` (do `make_files.py` sinh). Ảnh là bảng 24 màu tổng hợp, 600×400 px.

## A. Đối chứng (kiểm tra chuỗi đo)

1. Mở `chart_srgb16.tif` trong Affinity 3.3.
2. Xuất lại thành TIFF 16-bit, hồ sơ màu sRGB, **không đổi kích thước**. Lưu vào `spikes\out\s3\affinity_export\control.tif`.
3. Chạy (PowerShell, thư mục `spikes`):
   `.\.venv\Scripts\python.exe -m s3_linear_dng.compare_affinity --name control --file out\s3\affinity_export\control.tif`

Mục đích: nếu bước này lệch, nguyên nhân là cách xuất/hồ sơ màu, không phải DNG; sửa cách xuất trước khi đọc kết quả DNG.

## B. Linear DNG

Với từng tệp `chart_linear_A.dng` và `chart_linear_B_tonecurve.dng`:
1. Mở trong Affinity 3.3. Ghi lại: Affinity mở bằng giao diện nào (có phải giai đoạn "develop" cho RAW không), và các thiết lập mặc định hiển thị (đường cong tông, hồ sơ, phơi sáng, cân bằng trắng).
2. Không chỉnh gì thêm. Áp dụng/hoàn tất phần develop nếu cần, rồi xuất TIFF 16-bit sRGB không đổi kích thước vào `affinity_export\dng_a.tif` hoặc `dng_b.tif`.
3. Chạy `compare_affinity --name dng_a --file ...` hoặc `--name dng_b --file ...`.

## C. LUT (.cube)

1. Mở `chart_srgb16.tif`, thêm lớp điều chỉnh LUT trong Affinity 3.3 và nạp `identity_33.cube`. Xuất và chạy `--name cube_identity`.
2. Lặp lại với `warm_33.cube`, chạy `--name cube_warm`.
3. Ghi lại: Affinity có chấp nhận định dạng `.cube` 33³ không, có thông báo lỗi hay giới hạn nào không.

## D. Ghi lại

Điền vào `docs/spikes/S-3-results.md` (tạo mới): phiên bản Affinity chính xác (Trợ giúp, Giới thiệu), các thiết lập đã thấy, từng kết quả ΔE2000 in ra, ảnh chụp màn hình nếu muốn. Kết quả `docs/spikes/S-3.json` tự cập nhật sau mỗi lần chạy `compare_affinity`; verdict `PASS` chỉ khi đối chứng và ít nhất một bản DNG đều dưới ΔE2000 = 1.

Photoshop (ưu tiên thấp, DEC-030): chỉ thử nếu bạn cài được một bản; ghi kết quả vào `S-3-results.md`, không ảnh hưởng verdict.
````

- [ ] **Step 10: Ghi trạng thái ban đầu**

Run:

```powershell
.\.venv\Scripts\python.exe -c "from common.report import write_json_result; write_json_result('..\\docs\\spikes\\S-3.json','S-3','PENDING_OWNER',['docs/spikes/S-3-protocol.md'],{})"
```

Expected: tạo `docs/spikes/S-3.json` verdict `PENDING_OWNER`. Báo cáo Task 6 nêu rõ: chờ chủ dự án làm theo `S-3-protocol.md`. Không chạy `compare_affinity` với dữ liệu tự bịa.

---

### Task 7: S-4 — Model tách vùng: giấy phép thương mại và chất lượng sơ bộ

**Files:**
- Create: `docs/spikes/S-4-candidates.md`, `spikes/s4_mask_model/__init__.py`, `metrics.py`, `run_onnx.py`
- Test: `spikes/tests/test_s4_metrics.py`
- Input (chủ dự án cung cấp): `spikes/samples/masks_eval/images/<tên>.jpg`, `.../masks/<tên>.png` (mask chủ thể, trắng = chủ thể), `.../groups.csv` (`name,group`)
- Output: `docs/spikes/S-4.json`

**Interfaces:**
- Consumes: `common.report`.
- Produces: `metrics.iou(pred, gt) -> float`, `metrics.mean_iou_by_group(rows) -> dict`.

**Tiêu chí (test-plan.md mục 10):** S-4 "Có model segmentation dùng thương mại được và đạt ngưỡng sơ bộ?" Đạt khi "Ít nhất một ứng viên rõ ràng về giấy phép và đạt ngưỡng trên mẫu nhỏ". Không đạt thì "Dùng giải pháp không-AI cho MVP (chỉ cọ) hoặc đổi nguồn model". Ngưỡng sơ bộ: mIoU ≥ 0,90 cho `subject` (mask-ai.md mục 2, Đề xuất).

**Quy tắc chọn (mask-ai.md mục 4):** ghi nguồn, giấy phép mã, giấy phép trọng số, nguồn dữ liệu huấn luyện và điều khoản, ngày kiểm tra; ứng viên không rõ ràng thì coi là không dùng được cho đến khi có xác nhận bằng văn bản hoặc tư vấn pháp lý. Giấy phép phải lấy từ nguồn chính thức, không từ trí nhớ.

- [ ] **Step 1: Viết test cho số đo**

Tạo `spikes/tests/test_s4_metrics.py`:

```python
import numpy as np
from s4_mask_model.metrics import iou, mean_iou_by_group


def test_iou_known_values():
    a = np.zeros((4, 4), bool); a[:2] = True
    b = np.zeros((4, 4), bool); b[:, :2] = True
    assert abs(iou(a, b) - (4 / 12)) < 1e-12
    assert iou(a, a) == 1.0


def test_iou_empty_both_is_one():
    z = np.zeros((3, 3), bool)
    assert iou(z, z) == 1.0


def test_mean_iou_by_group():
    r = mean_iou_by_group([("sáng", 0.9), ("sáng", 0.7), ("tối", 0.5)])
    assert abs(r["sáng"] - 0.8) < 1e-12 and r["tối"] == 0.5 and abs(r["ALL"] - (2.1 / 3)) < 1e-12
```

- [ ] **Step 2: Chạy, xác nhận thất bại, rồi cài đặt**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_s4_metrics.py -v`
Expected: FAIL `ModuleNotFoundError`.

Tạo `spikes/s4_mask_model/__init__.py` (rỗng). Tạo `spikes/s4_mask_model/metrics.py`:

```python
import numpy as np


def iou(pred, gt):
    pred = np.asarray(pred, dtype=bool)
    gt = np.asarray(gt, dtype=bool)
    union = np.logical_or(pred, gt).sum()
    return 1.0 if union == 0 else float(np.logical_and(pred, gt).sum() / union)


def mean_iou_by_group(rows):
    """rows: list[(group, iou)]. Trả về trung bình theo nhóm và khóa 'ALL'."""
    groups = {}
    for g, v in rows:
        groups.setdefault(g, []).append(v)
    out = {g: float(np.mean(v)) for g, v in groups.items()}
    out["ALL"] = float(np.mean([v for _, v in rows]))
    return out
```

Run lại test. Expected: 3 PASS.

- [ ] **Step 3: Nghiên cứu giấy phép ứng viên từ nguồn chính thức**

Tạo `docs/spikes/S-4-candidates.md` với bảng sau và điền từ nguồn chính thức. Không điền từ trí nhớ; mỗi ô giấy phép phải kèm URL trang chính thức (kho mã, thẻ model, điều khoản) và ngày xem:

```markdown
# S-4 — Ứng viên model tách vùng

Quy tắc: mask-ai.md mục 4. Ứng viên không rõ ràng về giấy phép thương mại (kể cả dùng nội bộ trong doanh nghiệp, NFR-016) bị loại.

| Ứng viên | Việc | Nguồn (URL) | Giấy phép mã (URL) | Giấy phép trọng số (URL) | Dữ liệu huấn luyện và điều khoản (URL) | Có ONNX chính thức? | Ngày xem | Kết luận |
|---|---|---|---|---|---|---|---|---|
```

Gợi ý các họ cần xem xét (mask-ai.md mục 4, đã nêu là *cần xác minh*): SAM, U²-Net, MODNet, RMBG; thêm một model human/face parsing cho vùng da. Dùng agent `web-fetch` hoặc công cụ tra cứu để đọc trang chính thức. Giữ nguyên nội dung điều khoản quan trọng (trích dẫn ngắn). Nếu không tìm thấy điều khoản rõ ràng cho một thành phần, ghi `không rõ` và loại.

Chọn tối đa 3 ứng viên còn lại. Nếu không còn ứng viên nào, `S-4.json` verdict `FAIL` với lý do, dừng task (hệ quả: FR-018 phải qua CR, xem Task 8).

- [ ] **Step 4: Cài đặt bộ chạy ONNX**

Chỉ làm khi có ít nhất một ứng viên đạt Step 3 và đã có tệp ONNX từ nguồn chính thức, đặt trong thư mục riêng `spikes/models/<tên>/` (tệp tải về là dữ liệu không tin cậy: không chạy mã từ thư mục đó, chỉ truyền đường dẫn). Ghi giá trị tiền xử lý đúng như tài liệu chính thức của model vào `S-4-candidates.md` (kích thước vào, mean, std, có cần sigmoid).

Tạo `spikes/s4_mask_model/run_onnx.py`:

```python
import argparse
import csv
import json
import statistics
import subprocess
import time
from pathlib import Path

import numpy as np
import onnxruntime as ort
from PIL import Image

from s4_mask_model.metrics import iou, mean_iou_by_group

ROOT = Path(__file__).resolve().parents[2]


def vram_used_mib():
    r = subprocess.run(["nvidia-smi", "--query-gpu=memory.used", "--format=csv,noheader,nounits"], capture_output=True, text=True)
    return int(r.stdout.strip().splitlines()[0])


def preprocess(img, size, mean, std):
    x = np.asarray(img.convert("RGB").resize((size, size), Image.BILINEAR), dtype=np.float32) / 255.0
    x = (x - np.array(mean, np.float32)) / np.array(std, np.float32)
    return x.transpose(2, 0, 1)[None]


def postprocess(out, size_wh, sigmoid):
    m = np.squeeze(out).astype(np.float32)
    if sigmoid:
        m = 1.0 / (1.0 + np.exp(-m))
    m = (m - m.min()) / max(float(m.max() - m.min()), 1e-8)
    return np.asarray(Image.fromarray((m * 255).astype(np.uint8)).resize(size_wh, Image.BILINEAR)) > 127


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", required=True)
    ap.add_argument("--eval-dir", required=True, help="thư mục chứa images/, masks/, groups.csv")
    ap.add_argument("--size", type=int, required=True)
    ap.add_argument("--mean", type=float, nargs=3, required=True)
    ap.add_argument("--std", type=float, nargs=3, required=True)
    ap.add_argument("--sigmoid", action="store_true")
    ap.add_argument("--provider", choices=["dml", "cpu"], default="dml")
    ap.add_argument("--device-id", type=int, default=0)
    ap.add_argument("--out", required=True, help="tệp JSON kết quả")
    a = ap.parse_args()

    providers = ([("DmlExecutionProvider", {"device_id": a.device_id})] if a.provider == "dml" else []) + ["CPUExecutionProvider"]
    before = vram_used_mib()
    sess = ort.InferenceSession(a.model, providers=providers)
    name_in = sess.get_inputs()[0].name
    eval_dir = Path(a.eval_dir)
    groups = {r["name"]: r["group"] for r in csv.DictReader(open(eval_dir / "groups.csv", encoding="utf-8-sig"))}
    rows, lat = [], []
    for name, group in groups.items():
        img = Image.open(eval_dir / "images" / f"{name}.jpg")
        gt = np.asarray(Image.open(eval_dir / "masks" / f"{name}.png").convert("L")) > 127
        x = preprocess(img, a.size, a.mean, a.std)
        sess.run(None, {name_in: x})  # khởi động
        t = time.perf_counter()
        out = sess.run(None, {name_in: x})[0]
        lat.append(time.perf_counter() - t)
        rows.append((group, iou(postprocess(out, img.size, a.sigmoid), gt)))
    after = vram_used_mib()
    result = {"model": a.model, "providers_used": sess.get_providers(), "images": len(rows),
              "miou_by_group": mean_iou_by_group(rows), "latency_ms_median": round(statistics.median(lat) * 1000, 2),
              "vram_delta_mib_nvidia_smi": after - before}
    Path(a.out).write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
```

Lưu ý: `vram_delta_mib_nvidia_smi` chỉ có nghĩa nếu DirectML thực sự chạy trên GPU NVIDIA. Nếu `--device-id 0` chạy trên GPU tích hợp AMD thì số này gần 0. Thử `--device-id` 0, 1, 2 và ghi lại id nào làm VRAM NVIDIA tăng.

- [ ] **Step 5: Chạy trên mẫu nhỏ**

Chỉ chạy khi chủ dự án đã cung cấp `spikes/samples/masks_eval/` (khoảng 10 ảnh có đồng ý, mask gán tay, `groups.csv`).

Run (ví dụ; thay đường dẫn và tham số theo model đã chọn ở Step 4):

```powershell
.\.venv\Scripts\python.exe -m s4_mask_model.run_onnx --model models\<tên>\model.onnx --eval-dir samples\masks_eval --size <S> --mean <m1 m2 m3> --std <s1 s2 s3> --provider dml --device-id 0 --out out\s4\<tên>.json
```

Expected: JSON có `miou_by_group` (gồm `ALL`), độ trễ trung vị, `providers_used`. Báo cáo mIoU theo từng nhóm màu da (mask-ai.md mục 5), không chỉ trung bình.

- [ ] **Step 6: Ghi kết quả S-4**

Điền kết luận từng ứng viên vào `S-4-candidates.md`. Ghi `docs/spikes/S-4.json`:
- `PASS` nếu có ít nhất một ứng viên giấy phép rõ ràng và `miou_by_group["ALL"] >= 0.90` trên mẫu nhỏ (kèm số mẫu và cảnh báo mẫu nhỏ).
- `FAIL` nếu không còn ứng viên giấy phép rõ ràng, hoặc mọi ứng viên rõ ràng đều dưới 0,90.
- `BLOCKED` nếu thiếu bộ mẫu đánh giá của chủ dự án (kèm lý do).

Dùng `common.report.write_json_result` như ở Task 6 Step 10.

---

### Task 8: Tổng hợp GĐ0, đề xuất thay đổi và cập nhật tài liệu kỹ thuật

**Files:**
- Create: `spikes/summarize.py`, `docs/spikes/GD0-summary.md`
- Test: `spikes/tests/test_summarize.py`
- Modify (chỉ theo bằng chứng): `docs/architecture/architecture.md` (ADR-003, ADR-005, ADR-009), `docs/specs/raw-support-matrix.md`, `docs/specs/export-spec.md` mục 5 và 6, `docs/qa/test-plan.md` mục 10 (cột kết quả)

**Interfaces:**
- Consumes: `docs/spikes/S-1.json` ... `S-5.json` (mỗi tệp có `spike, verdict, date, evidence, numbers`).
- Produces: `summarize.load(doc_dir) -> list[tuple]`, `summarize.render(rows) -> str` (bảng Markdown).

- [ ] **Step 1: Viết test**

Tạo `spikes/tests/test_summarize.py`:

```python
import json
from summarize import load, render


def test_load_marks_missing_as_not_run_and_render_makes_table(tmp_path):
    (tmp_path / "S-1.json").write_text(json.dumps({"spike": "S-1", "verdict": "PASS", "date": "2026-11-08",
                                                   "evidence": ["a.md"], "numbers": {}}), encoding="utf-8")
    rows = load(tmp_path)
    assert rows[0] == ("S-1", "PASS", "2026-11-08", "a.md")
    assert [r[1] for r in rows[1:]] == ["NOT_RUN"] * 4
    t = render(rows)
    assert t.splitlines()[0].startswith("| Spike |") and "| S-5 | NOT_RUN |" in t
```

- [ ] **Step 2: Chạy, xác nhận thất bại, rồi cài đặt**

Run: `.\.venv\Scripts\python.exe -m pytest tests/test_summarize.py -v`
Expected: FAIL `ModuleNotFoundError: No module named 'summarize'`.

Tạo `spikes/summarize.py`:

```python
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
IDS = ["S-1", "S-2", "S-3", "S-4", "S-5"]


def load(doc_dir):
    rows = []
    for sid in IDS:
        p = Path(doc_dir) / f"{sid}.json"
        if p.exists():
            d = json.loads(p.read_text(encoding="utf-8"))
            rows.append((sid, d["verdict"], d["date"], ", ".join(d["evidence"])))
        else:
            rows.append((sid, "NOT_RUN", "", ""))
    return rows


def render(rows):
    lines = ["| Spike | Kết quả | Ngày | Bằng chứng |", "|---|---|---|---|"]
    lines += [f"| {a} | {b} | {c} | {d} |" for a, b, c, d in rows]
    return "\n".join(lines)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    print(render(load(ROOT / "docs" / "spikes")))
```

Run lại test. Expected: PASS.

- [ ] **Step 3: Sinh bảng tổng hợp**

Run: `.\.venv\Scripts\python.exe summarize.py`
Expected: bảng 5 dòng. Dòng chưa chạy là `NOT_RUN`, dòng chờ chủ dự án là `PENDING_OWNER` hoặc `BLOCKED`.

- [ ] **Step 4: Viết `docs/spikes/GD0-summary.md`**

Cấu trúc bắt buộc, mọi con số trích nguyên từ các tệp `S-n-results.md` và `S-n.json`:

```markdown
# Tổng hợp GĐ0

## Kết quả các spike
<dán bảng từ summarize.py>

## Số đo nền cho Q-009 (chỉ dữ liệu đầu vào, chưa phải chỉ tiêu)
| Số đo | Giá trị | Nguồn |
|---|---|---|
| Thời gian đọc RAW trung vị mỗi megapixel | <từ S-1-results.md> | S-1 |
| Thời gian kernel 26 MP trên NVIDIA Vulkan / D3D12 | <từ S-2-native-results.md> | S-2 |
| Độ trễ sinh mask trung vị | <từ S-4> | S-4 |
| VRAM tăng khi chạy model mask | <từ S-4> | S-4 |

## Ảnh hưởng đến quyết định đã duyệt
Với mỗi spike không PASS, nêu ADR/yêu cầu bị ảnh hưởng, theo hệ quả đã ghi trong test-plan.md mục 10:
- S-2 FAIL: xem lại ADR-003 (quay về render server).
- S-3 FAIL: bỏ FR-028 (Linear DNG); TIFF 16-bit là chế độ chính xác duy nhất.
- S-4 FAIL: FR-018 chỉ còn cọ (ảnh hưởng FR-018, FR-021 và UC-006).
- S-5 FAIL: chuyển lưu f32 (ảnh hưởng ADR-005).
- S-1 FAIL: model/định dạng bị loại khỏi phạm vi (ảnh hưởng FR-008).

## Đề xuất Change Request (chưa tạo; chờ chủ dự án quyết định)
Liệt kê từng thay đổi cần với SRS đã duyệt, mỗi mục gồm: yêu cầu bị ảnh hưởng, lý do kèm bằng chứng, phương án. Gồm cả đề xuất chỉ tiêu NFR-002 đến NFR-005 dựa trên số đo ở trên nếu chủ dự án muốn chốt Q-009.
```

Không ghi bất kỳ chỉ tiêu nào do bạn tự đặt; chỉ ghi số đo thật và đề xuất rõ ràng là "đề xuất".

- [ ] **Step 5: Cập nhật ADR và tài liệu kỹ thuật theo bằng chứng**

Chỉ sửa khi có spike tương ứng ở trạng thái `PASS` hoặc `FAIL` (không sửa khi `NOT_RUN`, `BLOCKED`, `PENDING_OWNER`):
- `architecture.md` ADR-003: ghi một dòng "Kiểm chứng GĐ0 (S-2, <ngày>): <kết quả>"; ADR-005: ghi kết quả S-5; ADR-009: ghi adapter đã chọn và kết quả S-2a.
- `export-spec.md` mục 5: ghi kết quả S-3 (Linear DNG), và cập nhật tiêu đề cảnh báo "chưa kiểm chứng" cho phần đã kiểm chứng.
- `test-plan.md` mục 10: thêm cột "Kết quả GĐ0" cho mỗi spike với verdict và ngày.
Không sửa `docs/brd`, `docs/srs`, `docs/diagrams` ở bất kỳ bước nào.

- [ ] **Step 6: Báo cáo cuối GĐ0**

Báo cáo gồm: bảng tổng hợp, danh sách spike còn `PENDING_OWNER`/`BLOCKED` và việc cần chủ dự án làm, danh sách tệp tài liệu đã sửa, danh sách đề xuất CR. Nêu rõ điều chưa kiểm chứng: build Rust sang `wasm32` (Rust chưa cài), render theo tile, chất lượng màu sau hiệu chuẩn, Photoshop.

---

## Self-Review

**1. Phủ spec.** Spec mục 8 GĐ0 và test-plan.md mục 10 yêu cầu: S-1 (Task 5), S-2 (Task 3 và 4), S-3 (Task 6), S-4 (Task 7), S-5 (Task 2); số đo nền cho Q-009 (Task 3, 5, 7, 8); môi trường và máy thật (Task 1); cập nhật ADR/ma trận RAW từ bằng chứng (Task 5 Step 8, Task 8 Step 5). Khoảng trống có chủ ý, ghi rõ trong Task 4 và Task 8: build Rust `wasm32`, render theo tile, hiệu chuẩn màu; những việc này thuộc GĐ1 trở đi.

**2. Không có placeholder.** Các chỗ có `<...>` đều là giá trị người thực thi phải điền từ nguồn thật (tên model, đường dẫn tệp mẫu, thông số tiền xử lý từ tài liệu model, số từ báo cáo), không phải mã thiếu. Tệp `manifest.template.csv` là mẫu cho chủ dự án điền, nêu rõ không phải dữ liệu thật.

**3. Nhất quán kiểu và tên.** `write_json_result(path, spike, verdict, evidence, numbers)` dùng nhất quán ở Task 1, 2, 4, 5, 6, 7; `verdict` luôn thuộc `PASS/FAIL/BLOCKED/PENDING_OWNER`. `compare.compare/verdict` (Task 3) được Task 4 dùng đúng tên. `KernelRunner(adapter, n).run(data, gain)` và `adapter_tag` khớp giữa Task 3 và 4; tệp `out_native_nvidia_vulkan.f32` do Task 3 tạo và Task 4 đọc. `common.color.REC2020_TO_SRGB` định nghĩa ở Task 1 và dùng ở Task 5. Tên `s3_linear_dng.compare_affinity.update_s3_json` khớp giữa test và cài đặt.

**Kiểm tra trước khi giao việc (2026-11-08):** toàn bộ khối code Python trong plan đã được biên dịch thử (`ast.parse`, 0 lỗi). Mã của plan được dựng vào một thư mục tạm (ngoài dự án) và chạy thật: 40 test pytest đạt; `s5_f16_banding.py`, `run_native.py` và `serve_and_run.py` (Chrome 156 và Edge 157) chạy từ đầu đến cuối. Việc này đã bắt được hai lỗi trong chính plan (so sánh số thực bằng `==`, f-string thiếu nhánh `else`) và một chỗ gộp hai tệp trên một dòng, đều đã sửa. Các lần chạy thử đó **không** ghi vào `docs/spikes/` và **không** phải kết quả chính thức của GĐ0; kết quả chính thức chỉ có khi thực thi plan này. Chưa chạy thử: `s1_raw_decode.py` với RAW thật (chưa có file mẫu), quy trình Affinity (thủ công) và `run_onnx.py` (chưa chọn model).
