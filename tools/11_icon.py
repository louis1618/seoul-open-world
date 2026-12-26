"""실행 파일 아이콘: 노을 진 남산과 서울타워, 그 위를 나는 경비행기."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
N = 1024
t = np.linspace(0, 1, N)[:, None]
stops = [(0, (16, 30, 66)), (.42, (70, 66, 120)), (.68, (226, 112, 84)), (.86, (255, 188, 112)), (1, (255, 206, 140))]
sky = np.stack([np.interp(t[:, 0], [a for a, _ in stops], [c[i] for _, c in stops]) for i in range(3)], -1)
im = Image.fromarray(np.repeat(sky[:, None], N, 1).astype(np.uint8)); d = ImageDraw.Draw(im)
sun = Image.new("L", (N, N)); ImageDraw.Draw(sun).ellipse([560, 560, 820, 820], fill=255); im.paste((255, 226, 170), mask=sun.filter(ImageFilter.GaussianBlur(5)))
d.polygon([(0, 800), (180, 700), (330, 640), (420, 632), (520, 680), (700, 760), (1024, 810), (1024, 1024), (0, 1024)], fill=(38, 40, 78))
x = 385                                                     # 서울타워
d.polygon([(x-14, 640), (x-9, 420), (x+9, 420), (x+14, 640)], fill=(30, 30, 62)); d.rounded_rectangle([x-46, 372, x+46, 428], 14, fill=(30, 30, 62)); d.rectangle([x-30, 340, x+30, 380], fill=(30, 30, 62)); d.polygon([(x-7, 345), (x-2, 190), (x+2, 190), (x+7, 345)], fill=(30, 30, 62))
rng = np.random.default_rng(4); q = 0
while q < N:                                                # 한강변 건물
    w, h = int(rng.integers(46, 92)), int(rng.integers(60, 190)); d.rectangle([q, 880-h, q+w-8, 960], fill=(20, 24, 52))
    for a in range(q+10, q+w-20, 18):
        for b in range(890-h, 868, 22):
            if rng.random() < .42: d.rectangle([a, b, a+8, b+9], fill=(255, 208, 120))
    q += w
d.rectangle([0, 880, N, N], fill=(26, 40, 80))
for k in range(26):
    a, b = int(rng.integers(0, N)), int(rng.integers(890, 1016)); d.rounded_rectangle([a, b, a+int(rng.integers(30, 130)), b+5], 2, fill=(196, 128, 104))
pl = Image.new("RGBA", (N, N)); p = ImageDraw.Draw(pl); W = (250, 250, 250, 255)   # 비행기 (뒤에서 비스듬히)
p.polygon([(440, 300), (980, 236), (992, 262), (452, 338)], fill=W); p.ellipse([660, 240, 772, 372], fill=W); p.polygon([(612, 356), (822, 332), (828, 350), (618, 378)], fill=W); p.polygon([(706, 250), (728, 150), (744, 150), (738, 262)], fill=(232, 92, 60, 255)); p.polygon([(440, 300), (506, 292), (516, 330), (452, 338)], fill=(232, 92, 60, 255)); p.polygon([(920, 243), (980, 236), (992, 262), (930, 271)], fill=(232, 92, 60, 255))
pl = pl.rotate(8, center=(716, 300), resample=Image.BICUBIC); im.paste(pl, mask=pl)
m = Image.new("L", (N, N)); ImageDraw.Draw(m).rounded_rectangle([20, 20, N-20, N-20], 210, fill=255); im.putalpha(m)
im.resize((256, 256), Image.LANCZOS).save("crates/game/win/icon.png")
im.save("crates/game/win/seoul.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
