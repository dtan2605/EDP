"""Duyệt GĐ1d15 trên ảnh JPG thật bằng đường Rust của sản phẩm (`edp_inpaint::heal_image`, ví dụ `heal_review`).
Bước: (1) JPG → f32 tuyến tính Rec.2020 (tools/analyze/jpg_to_f32.py); (2) dựng ops.json: mỗi điểm một nét ngắn bán kính r px (tọa độ ảnh gốc);
(3) chạy ví dụ Rust; (4) đổi kết quả về sRGB, cắt vùng quanh từng điểm, ghép bảng [gốc | đã xóa] và đo: điểm ngoài vùng ảnh hưởng không đổi.
Dùng: py -3 -X utf8 tools/inpaint/heal_review.py <ảnh.jpg> <thư mục ra> <mô hình.onnx>"""
import json, os, subprocess, sys
import numpy as np
from PIL import Image

POINTS = {  # (x, y, bán kính px) trên ảnh 5568x3712 của chủ dự án; fly là vật thể thật, còn lại là chỗ khó còn nguyên (xem cách vá)
    "fly": (4258, 3391, 38), "hair_R": (3183, 1150, 35), "finger_R": (3253, 1195, 35), "lip": (3002, 1056, 30), "cheek": (2947, 890, 35),
}

def main(jpg, out, model):
    os.makedirs(out, exist_ok=True)
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    subprocess.run([sys.executable, "-X", "utf8", os.path.join(root, "tools", "analyze", "jpg_to_f32.py"), jpg, out, "src"], check=True)
    meta = json.load(open(os.path.join(out, "src.json")))
    W, H = meta["width"], meta["height"]
    L = max(W, H)
    ops = []
    for i, (name, (x, y, r)) in enumerate(POINTS.items()):
        pts = [round(x / W * 10000), round(y / H * 10000), round((x + 6) / W * 10000), round((y + 4) / H * 10000)]
        ops.append({"id": f"h{i+1}", "name": name, "strokes": [{"mode": "add", "radius": round(r / L * 10000), "hardness": 80, "pts": pts}]})
    json.dump(ops, open(os.path.join(out, "ops.json"), "w"))
    exe = os.path.join(root, "target", "release", "examples", "heal_review.exe")
    res = subprocess.run([exe, os.path.join(out, "src.f32"), str(W), str(H), os.path.join(out, "ops.json"), model, os.path.join(out, "healed.f32"), "0"],
                         capture_output=True, text=True, encoding="utf-8")
    print(res.stdout, res.stderr[-2000:])
    a = np.fromfile(os.path.join(out, "src.f32"), dtype="<f4").reshape(H, W, 3)
    b = np.fromfile(os.path.join(out, "healed.f32"), dtype="<f4").reshape(H, W, 3)
    diff = np.abs(a - b).max(axis=2)
    far = np.ones((H, W), bool)
    yy, xx = np.ogrid[:H, :W]
    for (x, y, r) in POINTS.values():
        far &= (xx - x) ** 2 + (yy - y) ** 2 > (3 * r + 40) ** 2
    print("điểm đổi ngoài vùng ảnh hưởng (xa hơn 3r+40 px):", int((diff[far] > 0).sum()), "trên", int(far.sum()))
    def to8(img):
        # đảo jpg_to_f32: Rec.2020 tuyến tính → sRGB tuyến tính → mã hóa
        from_2020 = np.linalg.solve(np.array(SRGB_TO_2020()), np.eye(3))
        lin = np.clip(img @ from_2020.T, 0, 1)
        enc = np.where(lin <= 0.0031308, lin * 12.92, 1.055 * np.power(lin, 1 / 2.4) - 0.055)
        return (enc * 255 + 0.5).astype(np.uint8)
    tiles = []
    for name, (x, y, r) in POINTS.items():
        h = int(r * 2.6)
        ca, cb = to8(a[y - h:y + h, x - h:x + h]), to8(b[y - h:y + h, x - h:x + h])
        z = 3
        row = np.hstack([np.kron(ca, np.ones((z, z, 1), np.uint8)), np.full((2 * h * z, 6, 3), 20, np.uint8), np.kron(cb, np.ones((z, z, 1), np.uint8))])
        tiles.append(row)
    w = max(t.shape[1] for t in tiles)
    sheet = np.vstack([np.pad(t, ((0, 6), (0, w - t.shape[1]), (0, 0)), constant_values=20) for t in tiles])
    Image.fromarray(sheet).save(os.path.join(out, "heal_review_sheet.jpg"), quality=90)
    print("bảng:", os.path.join(out, "heal_review_sheet.jpg"))

def SRGB_TO_2020():
    def rgb_to_xyz(prim, white):
        (xr, yr), (xg, yg), (xb, yb) = prim
        m = np.array([[xr / yr, xg / yg, xb / yb], [1, 1, 1], [(1 - xr - yr) / yr, (1 - xg - yg) / yg, (1 - xb - yb) / yb]])
        w = np.array([white[0] / white[1], 1.0, (1 - white[0] - white[1]) / white[1]])
        return m * np.linalg.solve(m, w)
    d65 = (0.3127, 0.3290)
    return np.linalg.solve(rgb_to_xyz([(0.708, 0.292), (0.170, 0.797), (0.131, 0.046)], d65), rgb_to_xyz([(0.64, 0.33), (0.30, 0.60), (0.15, 0.06)], d65))

if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
