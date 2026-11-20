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
