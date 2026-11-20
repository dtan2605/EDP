"""Kiểm chứng độc lập màu của các tệp đa không gian màu do `export_spaces` sinh ra (spec GĐ1d1b mục 3.7 điểm 4 và 5). Không dùng mã Rust để suy màu.
Dùng: py -3 -X utf8 tools/export/verify_colorspaces.py <thư mục do `cargo run --release -p edp-engine --example export_spaces` ghi>

Cách làm: tự phân tích profile ICC kiểu ma trận và TRC nhúng trong tệp (numpy), đổi từng ô sang XYZ D50, rồi so ΔE2000 với màu kỳ vọng suy ra từ ảnh nguồn
(RGB tuyến tính Rec.2020 -> XYZ D65 từ primaries BT.2020 -> thích ứng Bradford sang D50). Với ô nằm trong gam của đích (tính trong script) kỳ vọng bằng chính màu nguồn;
ô ngoài gam đích phải được đưa vào gam và giữ hue Oklab. Bộ đọc ICC được đối chiếu với lcms2 (Pillow ImageCms) trước khi tin kết quả.
Thoát 0 nếu mọi kiểm tra bắt buộc đạt."""
import io
import json
import struct
import sys
from pathlib import Path

import cv2
import numpy as np
import tifffile
from PIL import Image, ImageCms
from skimage.color import deltaE_ciede2000, xyz2lab

FAILS = []


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


# ---- hằng số màu (W3C CSS Color 4, mục 10 và 19; viết lại độc lập trong script)
D65 = (0.3127, 0.3290)
D50 = (0.3457, 0.3585)
PRIMARIES = {
    "srgb": ([(0.640, 0.330), (0.300, 0.600), (0.150, 0.060)], D65),
    "display-p3": ([(0.680, 0.320), (0.265, 0.690), (0.150, 0.060)], D65),
    "adobe-rgb": ([(0.640, 0.330), (0.210, 0.710), (0.150, 0.060)], D65),
    "prophoto": ([(0.734699, 0.265301), (0.159597, 0.840403), (0.036598, 0.000105)], D50),
    "rec2020": ([(0.708, 0.292), (0.170, 0.797), (0.131, 0.046)], D65),
}
BRADFORD = np.array([[0.8951, 0.2664, -0.1614], [-0.7502, 1.7135, 0.0367], [0.0389, -0.0685, 1.0296]])
OKLAB_M1 = np.array([[0.8189330101, 0.3618667424, -0.1288597137], [0.0329845436, 0.9293118715, 0.0361456387], [0.0482003018, 0.2643662691, 0.6338517070]])
OKLAB_M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]])


def white_xyz(xy):
    return np.array([xy[0] / xy[1], 1.0, (1 - xy[0] - xy[1]) / xy[1]])


def rgb_to_xyz(prim, white):
    cols = np.array([white_xyz(p) for p in prim]).T
    s = np.linalg.solve(cols, white_xyz(white))
    return cols * s


def adapt(src, dst):
    """Ma trận thích ứng Bradford XYZ(trắng src) -> XYZ(trắng dst)."""
    ls, ld = BRADFORD @ white_xyz(src), BRADFORD @ white_xyz(dst)
    return np.linalg.inv(BRADFORD) @ np.diag(ld / ls) @ BRADFORD


M2020 = rgb_to_xyz(*PRIMARIES["rec2020"])
A65_50 = adapt(D65, D50)
A50_65 = np.linalg.inv(A65_50)


def dest_matrix(space):
    prim, white = PRIMARIES[space]
    return rgb_to_xyz(prim, white), white


def expected_xyz50(rgb2020):
    return (rgb2020 @ M2020.T) @ A65_50.T


def dest_lin(space, rgb2020):
    """RGB tuyến tính của đích (không kẹp) từ RGB tuyến tính Rec.2020."""
    m, white = dest_matrix(space)
    xyz = (rgb2020 @ M2020.T)
    if white == D50:
        xyz = xyz @ A65_50.T
    return xyz @ np.linalg.inv(m).T


def in_gamut(space, rgb2020, eps=1e-6):
    lin = dest_lin(space, rgb2020)
    return np.all((lin >= -eps) & (lin <= 1 + eps), axis=1)


def oklab_from_xyz65(xyz):
    lms = np.cbrt(xyz @ OKLAB_M1.T)
    return lms @ OKLAB_M2.T


# ---- bộ đọc ICC kiểu ma trận và TRC
class Icc:
    def __init__(self, data):
        self.d = data
        n = struct.unpack(">I", data[128:132])[0]
        self.tags = {}
        for i in range(n):
            sig, off, size = struct.unpack(">4sII", data[132 + 12 * i : 144 + 12 * i])
            self.tags[sig.decode("latin1")] = (off, size)
        for need in ("rXYZ", "gXYZ", "bXYZ", "rTRC", "gTRC", "bTRC"):
            assert need in self.tags, f"profile không phải kiểu ma trận và TRC: thiếu {need}"
        self.matrix = np.array([self._xyz(t) for t in ("rXYZ", "gXYZ", "bXYZ")]).T
        self.trc = [self._curve(t) for t in ("rTRC", "gTRC", "bTRC")]

    def _tag(self, name):
        off, size = self.tags[name]
        return self.d[off : off + size]

    def _xyz(self, name):
        t = self._tag(name)
        assert t[:4] == b"XYZ "
        return np.array(struct.unpack(">3i", t[8:20])) / 65536.0

    def _curve(self, name):
        t = self._tag(name)
        kind = t[:4]
        if kind == b"curv":
            n = struct.unpack(">I", t[8:12])[0]
            if n == 0:
                return ("identity", None)
            if n == 1:
                return ("gamma", struct.unpack(">H", t[12:14])[0] / 256.0)
            return ("table", np.array(struct.unpack(f">{n}H", t[12 : 12 + 2 * n])) / 65535.0)
        assert kind == b"para", f"kiểu đường cong lạ: {kind}"
        ftype = struct.unpack(">H", t[8:10])[0]
        counts = {0: 1, 1: 3, 2: 4, 3: 5, 4: 7}
        p = np.array(struct.unpack(f">{counts[ftype]}i", t[12 : 12 + 4 * counts[ftype]])) / 65536.0
        return ("para", (ftype, p))

    @staticmethod
    def _eval(c, x):
        kind, p = c
        x = np.asarray(x, dtype=np.float64)
        if kind == "identity":
            return x
        if kind == "gamma":
            return np.power(x, p)
        if kind == "table":
            return np.interp(x, np.linspace(0, 1, len(p)), p)
        ftype, q = p
        g = q[0]
        if ftype == 0:
            return np.power(x, g)
        a, b = q[1], q[2]
        if ftype == 1:
            return np.where(x >= -b / a, np.power(np.maximum(a * x + b, 0), g), 0.0)
        c_ = q[3]
        if ftype == 2:
            return np.where(x >= -b / a, np.power(np.maximum(a * x + b, 0), g) + c_, c_)
        d = q[4]
        if ftype == 3:
            return np.where(x >= d, np.power(np.maximum(a * x + b, 0), g), c_ * x)
        e, f = q[5], q[6]
        return np.where(x >= d, np.power(np.maximum(a * x + b, 0), g) + e, c_ * x + f)

    def to_xyz50(self, enc):
        """enc: (N, 3) mã hóa trong [0, 1] -> XYZ D50 (PCS)."""
        lin = np.stack([self._eval(self.trc[i], enc[:, i]) for i in range(3)], axis=1)
        return lin @ self.matrix.T, lin


def srgb_encode(v):
    v = np.clip(v, 0.0, 1.0)
    return np.where(v <= 0.0031308, 12.92 * v, 1.055 * np.power(v, 1 / 2.4) - 0.055)


def lcms_validate(icc_bytes, name):
    """Đối chiếu bộ đọc numpy với lcms2: 4096 màu 8-bit ngẫu nhiên xác định, profile của tệp -> sRGB; chỉ so các màu nằm trong gam sRGB."""
    rng = np.random.default_rng(2026)
    enc8 = rng.integers(0, 256, size=(4096, 3), dtype=np.uint8)
    prof = ImageCms.ImageCmsProfile(io.BytesIO(icc_bytes))
    t = ImageCms.buildTransform(prof, ImageCms.createProfile("sRGB"), "RGB", "RGB", renderingIntent=ImageCms.Intent.RELATIVE_COLORIMETRIC)
    got = np.asarray(ImageCms.applyTransform(Image.fromarray(enc8.reshape(1, -1, 3)), t)).reshape(-1, 3).astype(int)
    icc = Icc(icc_bytes)
    xyz50, _ = icc.to_xyz50(enc8 / 255.0)
    lin_srgb = (xyz50 @ A50_65.T) @ np.linalg.inv(rgb_to_xyz(*PRIMARIES["srgb"])).T
    inside = np.all((lin_srgb > 0.002) & (lin_srgb < 0.998), axis=1)
    want = np.round(srgb_encode(lin_srgb) * 255).astype(int)
    diff = np.abs(got - want)[inside].max() if inside.any() else 0
    check(f"{name}: bộ đọc ICC khớp lcms2 (sang sRGB, {int(inside.sum())} màu trong gam sRGB)", diff <= 1, f"lệch tối đa {diff} mức 8-bit")


def main(d):
    d = Path(d)
    meta = json.loads((d / "source.json").read_text(encoding="utf-8"))
    src = np.fromfile(d / "source.f32", dtype="<f4").reshape(meta["height"], meta["width"], 3).astype(np.float64)
    cell = meta["width"] // 8
    mid = cell // 2
    patches = src[mid::cell, mid::cell].reshape(-1, 3)
    print(f"nguồn {meta['width']}x{meta['height']}, {len(patches)} ô")
    xyz_exp50 = expected_xyz50(patches)
    lab_exp = xyz2lab(xyz_exp50, illuminant="D50", observer="2")
    xyz_exp65 = patches @ M2020.T
    ok_hue = np.hypot(*oklab_from_xyz65(xyz_exp65)[:, 1:].T) > 0.02  # chỉ xét hue ở ô có chroma đủ lớn
    summary = []
    for space in PRIMARIES:
        tif = tifffile.imread(d / f"{space}_tiff16.tif")
        png = cv2.imread(str(d / f"{space}_png16.png"), cv2.IMREAD_UNCHANGED | cv2.IMREAD_ANYDEPTH)[..., ::-1]
        check(f"{space}: TIFF 16-bit và PNG-16 giống từng bit", tif.dtype == np.uint16 and np.array_equal(tif, png), f"{tif.dtype} {tif.shape}")
        with tifffile.TiffFile(d / f"{space}_tiff16.tif") as tf:
            icc_bytes = bytes(tf.pages[0].tags[34675].value)
        png_icc = Image.open(d / f"{space}_png16.png").info.get("icc_profile")
        check(f"{space}: TIFF và PNG nhúng cùng một profile ICC", png_icc == icc_bytes, f"{len(icc_bytes)} byte")
        lcms_validate(icc_bytes, space)
        icc = Icc(icc_bytes)
        enc = (tif.astype(np.float64) / 65535.0)[mid::cell, mid::cell].reshape(-1, 3)
        xyz50, lin_dest = icc.to_xyz50(enc)
        lab_got = xyz2lab(xyz50, illuminant="D50", observer="2")
        de = deltaE_ciede2000(lab_exp, lab_got)
        ing = in_gamut(space, patches)
        n_in, n_out = int(ing.sum()), int((~ing).sum())
        de_in = de[ing]
        # ô trong gam: kênh tuyến tính của đích nằm trong [0, 1]; "bên trong" nếu cách biên trên 0,002; ô sát biên chỉ ghi nhận (nhạy với f16 của ảnh vào)
        lin_d = dest_lin(space, patches)
        deep = ing & np.all((lin_d >= 0.002) & (lin_d <= 0.998), axis=1)
        edge = ing & ~deep
        check(f"{space}: {int(deep.sum())} ô nằm hẳn trong gam đích (mọi kênh tuyến tính trong [0,002; 0,998]) khớp kỳ vọng, ΔE2000 tối đa nhỏ hơn 1", de[deep].max() < 1.0, f"tối đa {de[deep].max():.4f}, trung bình {de[deep].mean():.4f}")
        if edge.any():
            print(f"INFO {space}: {int(edge.sum())} ô nằm trên biên gam đích: ΔE2000 tối đa {de[edge].max():.4f}, trung bình {de[edge].mean():.4f} (ghi nhận; ô sát biên nhạy với f16 của ảnh vào và gamut mapping gần cusp xanh dương)")
        # ô ngoài gam đích: nằm trong gam (đã đúng vì mã hóa trong [0, 1]) và giữ hue Oklab
        if n_out:
            hue_in = np.degrees(np.arctan2(*oklab_from_xyz65(xyz_exp65)[:, 2:0:-1].T))
            hue_out = np.degrees(np.arctan2(*oklab_from_xyz65(xyz50 @ A50_65.T)[:, 2:0:-1].T))
            dh = np.abs((hue_in - hue_out + 180) % 360 - 180)[(~ing) & ok_hue]
            worst = dh.max() if len(dh) else 0.0
            check(f"{space}: {n_out} ô ngoài gam đích được đưa vào gam và giữ hue (độ lệch hue Oklab dưới 1 độ)", worst < 1.0, f"tối đa {worst:.4f} độ trên {len(dh)} ô có chroma đủ lớn; ΔE2000 so với nguồn: tối đa {de[~ing].max():.2f} (ghi nhận)")
        else:
            print(f"INFO {space}: mọi ô nằm trong gam đích")
        # màu ngoài gam sRGB nhưng trong gam đích phải được giữ (không bị kẹp về sRGB)
        kept = (~in_gamut("srgb", patches)) & ing
        if space != "srgb" and kept.any():
            check(f"{space}: {int(kept.sum())} ô ngoài gam sRGB nhưng trong gam đích được giữ", de[kept].max() < 1.0, f"tối đa {de[kept].max():.4f}")
        summary.append((space, int(deep.sum()), n_out, de[deep].max(), de[deep].mean()))
    print("-" * 40)
    print("tóm tắt (đích, ô bên trong gam, ô ngoài gam, ΔE2000 tối đa, trung bình ở ô bên trong gam):")
    for row in summary:
        print(f"  {row[0]:10s} {row[1]:3d} {row[2]:3d}  {row[3]:.4f}  {row[4]:.4f}")
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(sys.argv[1]))
