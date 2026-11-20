"""Kiểm hệ số thang của chế độ rebuild so với clip (GĐ1c2): thang đo được ở vùng giữa phải bằng 1/(hệ số WB lớn nhất / nhỏ nhất);
độ giống nhau ở vùng không cháy sau khi chia lại; thống kê pixel vượt 1.0. Chỉ in số, không ghi ảnh.
Dùng (bằng venv của spikes): spikes\\.venv\\Scripts\\python.exe -X utf8 tools\\raw-bridge\\highlight_scale_check.py <thư mục có đúng một tệp> [<thư mục khác> ...]
Mỗi thư mục chứa đúng một tệp RAW (nhận thư mục để tránh lỗi mã hóa tên tệp Unicode)."""
import sys
from pathlib import Path

import numpy as np
import rawpy

sys.stdout.reconfigure(encoding="utf-8")
HM = rawpy.HighlightMode
KW = dict(use_camera_wb=True, no_auto_bright=True, output_bps=16, output_color=rawpy.ColorSpace.Rec2020, gamma=(1, 1), user_flip=0)
for folder in sys.argv[1:]:
    files = sorted(p for p in Path(folder).iterdir() if p.is_file())
    if len(files) != 1:
        raise SystemExit(f"cần đúng một tệp trong {folder}, thấy {len(files)}")
    path = files[0]
    with rawpy.imread(str(path)) as raw:
        wb = np.array(raw.camera_whitebalance[:3], dtype=np.float64)
        wbn = wb / wb[1]
        clip = raw.postprocess(highlight_mode=HM.Clip, **KW).astype(np.float32) / 65535.0
        reb = raw.postprocess(highlight_mode=HM.Reconstruct(9), **KW).astype(np.float32) / 65535.0
    mid = (clip.max(axis=2) > 0.03) & (clip.max(axis=2) < 0.6)
    s_med = float(np.median(reb[mid] / np.maximum(clip[mid], 1e-6)))
    print(f"== {path.suffix}: hệ số WB chuẩn hóa (G=1) = {np.round(wbn, 4)}; max/min = {wbn.max() / wbn.min():.4f}; 1/(max/min) = {wbn.min() / wbn.max():.4f}")
    print(f"   thang đo được (rebuild9 / clip, vùng giữa) trung vị = {s_med:.4f}")
    rescaled = reb / s_med
    d = np.abs(rescaled[mid] - clip[mid]) * 65535.0
    print(f"   vùng không cháy sau chia lại: chênh tuyệt đối TB {float(d.mean()):.2f} mức 16-bit, lớn nhất {float(d.max()):.1f}, trung vị {float(np.median(d)):.2f}")
    clip_px = clip.max(axis=2) >= 0.9999
    print(f"   pixel chạm 1.0 ở chế độ clip: {clip_px.mean():.5f}; sau rebuild9 và chia lại: pixel > 1.0 là {(rescaled.max(axis=2) > 1.0).mean():.5f}, giá trị lớn nhất {float(rescaled.max()):.3f}")
    if clip_px.any():
        r, g, b = (rescaled[..., i][clip_px] for i in range(3))
        print(f"   trên pixel đó: trung vị R={float(np.median(r)):.3f} G={float(np.median(g)):.3f} B={float(np.median(b)):.3f}; R/G {float(np.median(r / np.maximum(g, 1e-6))):.3f}, B/G {float(np.median(b / np.maximum(g, 1e-6))):.3f}")
        print(f"   phân vị 50/90/99/99.9 của max kênh trong vùng đó: {np.round(np.percentile(rescaled.max(axis=2)[clip_px], [50, 90, 99, 99.9]), 3)}")
