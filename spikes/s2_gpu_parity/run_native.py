import json
import statistics
import sys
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
    sys.stdout.reconfigure(encoding="utf-8")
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
