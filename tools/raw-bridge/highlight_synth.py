"""Bài thử có đối chứng cho phục hồi vùng cháy (GĐ1c2): lấy ảnh RAW KHÔNG cháy, giả lập phơi dư 1 EV và 2 EV ngay trên dữ liệu thô
(nhân tuyến tính rồi cắt ở mức trắng), chạy từng chế độ vùng cháy của LibRaw (qua rawpy) và so với "đáp án thật" (ảnh gốc nhân cùng hệ số).
Chỉ in số, không ghi ảnh. half_size=True (nhanh, tránh sai khác demosaic), user_flip=0 (giữ hướng thô).
Dùng (bằng venv của spikes): spikes\\.venv\\Scripts\\python.exe -X utf8 tools\\raw-bridge\\highlight_synth.py <thư mục chứa đúng một tệp .ARW không cháy>
Ghi chú: pixel mà chính ảnh gốc đã chạm 0.995 bị loại khỏi vùng đánh giá (đáp án không đáng tin). Thang riêng của chế độ (>= 1) được suy ra từ vùng giữa."""
import sys
from pathlib import Path

import numpy as np
import rawpy

sys.stdout.reconfigure(encoding="utf-8")
files = sorted(p for p in Path(sys.argv[1]).iterdir() if p.suffix.lower() == ".arw")
if len(files) != 1:
    raise SystemExit(f"cần đúng một tệp .arw trong {sys.argv[1]}, thấy {len(files)}")
path = files[0]
HM = rawpy.HighlightMode
KW = dict(use_camera_wb=True, no_auto_bright=True, output_bps=16, output_color=rawpy.ColorSpace.Rec2020, gamma=(1, 1), half_size=True, user_flip=0)
modes = [("clip", HM.Clip), ("unclip", HM.Ignore), ("blend", HM.Blend), ("rebuild3", HM.Reconstruct(3)), ("rebuild5", HM.Reconstruct(5)),
         ("rebuild7", HM.Reconstruct(7)), ("rebuild9", HM.Reconstruct(9))]


def decode(raw, mode):
    return raw.postprocess(highlight_mode=mode, **KW).astype(np.float32) / 65535.0


raw = rawpy.imread(str(path))
orig = raw.raw_image.copy()
black = float(np.mean(raw.black_level_per_channel))
white = float(raw.white_level)
span = white - black
print(f"{path.suffix}: white={white} black={black} max_in_data={int(orig.max())}")
truth = decode(raw, HM.Clip)
print(f"truth: pixel == 1.0 {(truth.max(axis=2) >= 0.9999).mean():.6f}, trung vị {float(np.median(truth)):.4f}")
for ev in (1.0, 2.0):
    g = 2.0 ** ev
    lin = (orig.astype(np.float32) - black).clip(min=0) * g
    clipped_raw = lin >= span
    raw.raw_image[:] = (np.minimum(lin, span) + black).astype(orig.dtype)
    h, w = (orig.shape[0] // 2) * 2, (orig.shape[1] // 2) * 2
    blk = clipped_raw[:h, :w].reshape(h // 2, 2, w // 2, 2).any(axis=(1, 3))
    results = {name: decode(raw, mode) for name, mode in modes}
    th, tw = truth.shape[:2]
    blk = blk[:th, :tw] & (truth.max(axis=2) < 0.995)
    tr = truth * g
    ref_clip = results["clip"]
    mid = (ref_clip.max(axis=2) > 0.03) & (ref_clip.max(axis=2) < 0.5) & ~blk
    print(f"== phơi dư {ev:g} EV: pixel bị cắt {blk.mean():.5f}  (đáp án thật > 1.0 ở {(tr.max(axis=2) > 1.0)[blk].mean():.3f} số đó)")
    for name, _ in modes:
        c = results[name]
        s = float(np.median(c[mid] / np.maximum(ref_clip[mid], 1e-6)))
        cn = c / s
        err = np.abs(cn - tr)[blk]
        rel = err / np.maximum(tr[blk], 1e-3)
        r, gc, b = (cn[..., i][blk] for i in range(3))
        rt, gt, bt = (tr[..., i][blk] for i in range(3))
        cast = float(np.median(r / np.maximum(gc, 1e-6))) / float(np.median(rt / np.maximum(gt, 1e-6)))
        print(f"   {name:9s} thang={s:.3f}  sai số tuyệt đối TB {float(err.mean()):.4f}  sai số tương đối trung vị {float(np.median(rel)):.3f}  "
              f"pixel trong 10% đáp án {float((rel < 0.1).mean()):.3f}  lệch R/G so với thật {cast:.3f}  max giá trị {float(cn.max()):.2f}")
raw.close()
