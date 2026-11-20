import json
import re
from pathlib import Path

OUT_JSON = Path(__file__).resolve().parents[2] / "docs" / "spikes" / "S-4-mediapipe-probe.json"

REQUIRED_KEYS = {
    "model_url", "file_size_bytes", "sha256", "input", "output", "metadata_found",
    "metadata_text_or_unknown", "runtime_package_and_version", "cpu_latency_ms_median",
    "python", "date",
}


def test_probe_json_has_required_keys_and_valid_sha256():
    assert OUT_JSON.exists()
    data = json.loads(OUT_JSON.read_text(encoding="utf-8"))
    assert REQUIRED_KEYS <= set(data.keys())
    assert re.fullmatch(r"[0-9a-f]{64}", data["sha256"])
