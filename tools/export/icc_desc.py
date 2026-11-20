import io
import sys

from PIL import Image, ImageCms

for p in sys.argv[1:]:
    im = Image.open(p)
    icc = im.info.get("icc_profile")
    if icc is None:
        print(p, "KHÔNG có ICC")
        continue
    prof = ImageCms.ImageCmsProfile(io.BytesIO(icc))
    print(p, len(icc), "byte,", ImageCms.getProfileDescription(prof).strip())
