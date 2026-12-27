"""나무껍질 스캔(Poly Haven, CC0) → assets/textures/g17~g20: 느티나무, 벚나무, 은행·참나무, 소나무.
바닥 재질과 같은 꼴(평균 0.22인 색, 법선 xy + 거칠기)로 맞춘다. 원본은 geo-raw/tex에 {이름}_{c,n,r,a}.jpg"""
import numpy as np
from PIL import Image
D = "/home/user/geo-raw/tex/"; O = "/home/user/seoul-open-world/assets/textures/"; N = 1024; L = np.array([.2126, .7152, .0722])
def im(p, m): return np.asarray(Image.open(p).convert(m).resize((N, N), Image.LANCZOS), float)/255
for i, (n, sat, flat) in enumerate([("japanese_zelkova_bark", .85, .35), ("sakura_bark", .8, .35), ("bark_brown_02", .22, .75), ("pine_bark", .9, .3)]):
    c = im(D+n+"_c.jpg", "RGB")**2.2; a = im(D+n+"_a.jpg", "L"); g = (c@L)[..., None]; c = g+(c-g)*sat; c *= (.35+.65*a)[..., None]
    low = np.stack([np.asarray(Image.fromarray(c[..., k].astype(np.float32)).resize((6, 6), 4).resize((N, N), 3)) for k in range(3)], -1); c = c/np.maximum(low*flat+c.mean((0, 1))*(1-flat), 1e-3)
    c = c/c.mean((0, 1))*.22; Image.fromarray((np.clip(c, 0, 1)**(1/2.2)*255).astype(np.uint8)).save(f"{O}g{17+i}_c.jpg", quality=88)
    nm = (im(D+n+"_n.jpg", "RGB")*255).astype(np.uint8); nm[..., 2] = im(D+n+"_r.jpg", "L")*255; Image.fromarray(nm).save(f"{O}g{17+i}_n.jpg", quality=90, subsampling=0); print(n, c.mean((0, 1)).round(3))
