"""스캔 재질(Poly Haven, CC0) → assets/textures/g23~g26: 나뭇결, 정으로 쪼은 돌, 칠한 철판의 긁힘, 얼룩진 콘크리트.
색은 평균 0.22로 맞춰 어떤 칠에도 곱해 쓰고, 법선 xy + 거칠기를 함께 둔다. 원본은 geo-raw/tex에 {이름}_{c,n,r,a}.jpg"""
import numpy as np
from PIL import Image
D = "/home/user/geo-raw/tex/"; O = "/home/user/seoul-open-world/assets/textures/"; N = 1024; L = np.array([.2126, .7152, .0722])
def im(p, m, box=None):
    a = Image.open(p).convert(m)
    if box: w, h = a.size; a = a.crop((int(box[0]*w), int(box[1]*h), int(box[2]*w), int(box[3]*h)))
    return np.asarray(a.resize((N, N), Image.LANCZOS), float)/255
def seam(a, e=160):
    """잘라 낸 조각의 가장자리를 반 칸 밀어 겹쳐 이음매 없이 되풀이되게 한다"""
    for ax in (0, 1):
        b = np.roll(a, N//2, ax); t = np.abs(np.arange(N)-N/2)/(N/2); k = np.clip((t-(1-2*e/N))/(2*e/N), 0, 1); k = k*k*(3-2*k); k = k.reshape((-1, 1) if ax == 0 else (1, -1)); k = k[..., None] if a.ndim == 3 else k
        a = a*(1-k)+b*k
    return a
#       이름, 채도, 큰 얼룩을 펴는 정도, AO, 법선 세기, 자르는 네모
for i, (n, sat, flat, ao, amp, box) in enumerate([("fine_grained_wood", .25, .6, .5, 5.0, None), ("quarry_wall", .30, .75, .7, 1.0, None), ("blue_metal_plate", .0, .35, .2, 4.0, (.31, .10, .76, .55)), ("grey_plaster", .75, .25, .6, 3.0, None)]):
    c = im(D+n+"_c.jpg", "RGB", box)**2.2; a = im(D+n+"_a.jpg", "L", box); g = (c@L)[..., None]; c = g+(c-g)*sat; c *= (1-ao+ao*a)[..., None]
    low = np.stack([np.asarray(Image.fromarray(c[..., k].astype(np.float32)).resize((6, 6), 4).resize((N, N), 3)) for k in range(3)], -1); c = c/np.maximum(low*flat+c.mean((0, 1))*(1-flat), 1e-3)
    nm = im(D+n+"_n.jpg", "RGB", box); r = im(D+n+"_r.jpg", "L", box); r = np.clip((r-r.mean())*1.3+.55, 0, 1)
    if box: c, nm, r = seam(c), seam(nm), seam(r)
    c = c/c.mean((0, 1))*.22; Image.fromarray((np.clip(c, 0, 1)**(1/2.2)*255).astype(np.uint8)).save(f"{O}g{23+i}_c.jpg", quality=88)
    xy = (nm[..., :2]-nm[..., :2].mean((0, 1)))*amp; Image.fromarray((np.clip(np.dstack([xy+.5, r]), 0, 1)*255).astype(np.uint8)).save(f"{O}g{23+i}_n.jpg", quality=90, subsampling=0); print(n, c.std((0, 1)).round(3), xy.std((0, 1)).round(3))
