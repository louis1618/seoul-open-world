"""나뭇잎과 바닥·벽 재질 묶음을 만든다 → assets/textures"""
import numpy as np, colorsys, math, random
from PIL import Image, ImageDraw, ImageFont, ImageFilter
D = "/home/user/geo-raw/tex/"; O = "/home/user/seoul-open-world/assets/textures/"; F = "/home/user/geo-raw/font/package/dist/public/static/alternative/Pretendard-"
R = random.Random(11)
def ft(w, s): return ImageFont.truetype(F+w+".ttf", s)
# --- 바닥 재질: 평균을 회색으로 맞춘 색(실제 색은 셰이더가 정함) + 법선·거칠기 ---
L = ["clean_asphalt", "concrete_pavers", "leafy_grass", "forest_leaves_03", "coast_sand_01", "brushed_concrete", "red_brick_03", "concrete_floor_02", "long_white_tiles", "@granite", "concrete_wall_007", "leather_white", "rough_linen", "dirty_carpet", "snow_02", "asphalt_02"]
def granite():
    """물갈기한 화강석: 흰 장석 사이에 검은 운모와 회색 석영 알갱이"""
    from scipy.ndimage import gaussian_filter as gf
    q = np.random.default_rng(5); N = 1024; f = lambda s: (lambda a: (a-a.mean())/a.std())(gf(q.normal(size=(N, N)), s, mode="wrap")); a, b, c = f(2.2), f(1.6), f(3.4)
    v = 0.235+0.035*f(1.2)+0.03*c; v[a > 1.05] = 0.075+0.02*np.abs(b[a > 1.05]); v[(a < -1.1)] = 0.33; v *= 1+0.05*f(40); k = np.clip(v, .03, .5); Image.fromarray((np.repeat((k/k.mean()*0.22)[..., None], 3, 2)**(1/2.2)*255).astype(np.uint8)).save(f"{O}g{i}_c.jpg", quality=90)
    nm = np.full((N, N, 3), 128, np.uint8); nm[..., 2] = np.clip(255*(0.30+0.18*(a > 1.05)+0.03*b), 0, 255); Image.fromarray(nm).save(f"{O}g{i}_n.jpg", quality=92, subsampling=0)
for i, n in enumerate(L):
    if n == "@granite": granite(); continue
    c = (np.asarray(Image.open(D+n+"_c.jpg").convert("RGB").resize((1024, 1024)), float)/255)**2.2; a = np.asarray(Image.open(D+n+"_a.jpg").convert("L").resize(c.shape[:2]), float)/255
    c *= (0.45+0.55*a)[..., None]; low = np.stack([np.asarray(Image.fromarray(c[..., k].astype(np.float32)).resize((8, 8), 4).resize(c.shape[:2], 3)) for k in range(3)], -1)
    c = c/np.maximum(low*0.6+c.mean((0, 1))*0.4, 1e-3)*0.22; Image.fromarray((np.clip(c, 0, 1)**(1/2.2)*255).astype(np.uint8)).save(f"{O}g{i}_c.jpg", quality=88)
    nm = np.asarray(Image.open(D+n+"_n.jpg").convert("RGB").resize((1024, 1024))).copy(); nm[..., 2] = np.asarray(Image.open(D+n+"_r.jpg").convert("L").resize(nm.shape[:2])); Image.fromarray(nm).save(f"{O}g{i}_n.jpg", quality=90, subsampling=0)
