import wgpu


def test_machine_has_nvidia_discrete_gpu_as_high_performance_adapter():
    a = wgpu.gpu.request_adapter_sync(power_preference="high-performance")
    assert a.info["adapter_type"] == "DiscreteGPU"
    assert "NVIDIA" in a.info["device"]
