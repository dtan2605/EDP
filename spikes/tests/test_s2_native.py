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
