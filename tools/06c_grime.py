"""ambientCG(CC0) 물때·얼룩 스캔 석 장을 한 장의 때 지도로 묶는다 → assets/textures/g16_c.jpg (R 흘러내린 때, G 가는 물줄기, B 긁힘과 얼룩)"""
import numpy as np, sys
from PIL import Image
D = "/home/user/geo-raw/acg/"; O = "/home/user/seoul-open-world/assets/textures/"
def g(p, s=(1024, 1024)): return np.asarray(Image.open(D+p).convert("L").resize(s, 3), float)/255
r = g("Leaking003/Leaking003_1K-JPG_Opacity.jpg")
a = g("Leaking012A/Leaking012A_1K-JPG_Roughness.jpg"); a = np.clip(1-a/np.percentile(a, 60), 0, 1); a = np.clip(a/np.percentile(a, 97), 0, 1)
b = g("SurfaceImperfections013/SurfaceImperfections013_1K-JPG_Opacity.jpg"); b = np.clip((b-np.percentile(b, 55))/np.percentile(b, 98), 0, 1)
m = np.stack([r, a, b], -1); print(m.mean((0, 1)))
Image.fromarray((m**(1/2.2)*255).astype(np.uint8)).save(O+"g16_c.jpg", quality=92, subsampling=0)
Image.fromarray(np.full((1024, 1024, 3), (128, 128, 200), np.uint8)).save(O+"g16_n.jpg", quality=80)
