"""하늘 재료: 이어 붙는 입체 잡음(구름 덩어리와 잔결)과 구름 자리 지도.
cloud_vol.bin  128x64x128 RGBA8  R 덩어리 G 굵은 잔결 B 가는 잔결 A 하늘거리는 결
cloud_map.bin  512x512   RGBA8  R 뭉게구름 자리(고르게 폄) G 키 B 새털구름 A 비늘구름
난수에서 만들어 외부 자료가 없다."""
import numpy as np
from scipy.spatial import cKDTree
from scipy.ndimage import map_coordinates
from pathlib import Path
OUT = Path(__file__).resolve().parent.parent / 'assets/textures'
rng = np.random.default_rng(37)
eq = lambda a: (np.argsort(np.argsort(a, axis=None, kind='stable')) / (a.size - 1)).reshape(a.shape)
nm = lambda a: (a - a.min()) / (a.max() - a.min())

def fft(shape, f):
    """이어 붙는 잡음: 주파수마다의 세기를 f가 정한다."""
    k = np.meshgrid(*[np.fft.fftfreq(n) * n for n in shape], indexing='ij')
    a = np.fft.fftn(rng.standard_normal(shape)) * f(*k); a.flat[0] = 0
    r = np.fft.ifftn(a).real; return r / r.std()
def worley(shape, size, cells):
    """가장 가까운 점까지의 거리. 1이 점의 한가운데."""
    n = np.maximum((np.array(size) * cells).astype(int), 1); g = np.stack(np.meshgrid(*[np.arange(m) for m in n], indexing='ij'), -1).reshape(-1, len(n))
    p = (g + rng.random(g.shape)) / n * size
    q = np.stack(np.meshgrid(*[(np.arange(m) + 0.5) / m * s for m, s in zip(shape, size)], indexing='ij'), -1).reshape(-1, len(n))
    d = cKDTree(p % size, boxsize=size).query(q, workers=-1)[0].reshape(shape) * cells
    return 1 - np.clip(d / 0.95, 0, 1)

# 입체 잡음. 축 순서는 z, y, x이고 세로 주기는 가로의 반이다
sh, sz = (128, 64, 128), (1.0, 0.5, 1.0)
iso = lambda z, y, x: np.sqrt(z * z + 4 * y * y + x * x)
perlin = nm(np.clip(fft(sh, lambda *k: np.where(iso(*k) < 2.5, 0, 1) * np.maximum(iso(*k), 1) ** -2.6 * np.exp(-(iso(*k) / 34) ** 2)), -2.6, 2.6))
w = [worley(sh, sz, c) for c in (6, 12, 24, 44)]
lump = w[0] * 0.625 + w[1] * 0.25 + w[2] * 0.125
r = np.clip((perlin - (lump - 1) * -0.0) , 0, 1); r = lump + (1 - lump) * perlin  # 덩어리 사이를 부드럽게 잇는다
r = eq(r) * 0.55 + nm(r) * 0.45
g = nm(w[1] * 0.6 + w[2] * 0.28 + w[3] * 0.12); b = nm(w[2] * 0.65 + w[3] * 0.35)
wisp = nm(1 - np.abs(np.clip(fft(sh, lambda *k: np.maximum(iso(*k), 1) ** -2.2 * np.where(iso(*k) < 5, 0, 1) * np.exp(-(iso(*k) / 40) ** 2)), -2.5, 2.5)))
vol = np.stack([r, g, b, wisp], -1)
(vol * 255).round().astype(np.uint8).tofile(OUT / 'cloud_vol.bin')

n = 512; s2 = (1.0, 1.0); rad = lambda y, x: np.hypot(y, x)
big = fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -1.4 * np.exp(-(rad(y, x) / 7) ** 2))
cell = worley((n, n), s2, 15) * 0.62 + worley((n, n), s2, 31) * 0.26 + worley((n, n), s2, 64) * 0.12
fine = fft((n, n), lambda y, x: np.maximum(rad(y, x), 6) ** -1.7 * np.exp(-(rad(y, x) / 110) ** 2))
field = nm(cell) * 2.0 + big * 0.33 + fine * 0.10
cov = eq(field)
top = eq(nm(cell) + 0.35 * nm(big) + 0.1 * nm(fine))
# 새털구름: 바람을 따라 길게 빗긴 가닥. 결을 따라 자리를 비틀어 휘게 한다
long_ = lambda y, x: np.exp(-(x / 7) ** 2) * np.maximum(np.abs(y), 3) ** -0.9 * np.exp(-(y / 120) ** 2)
st = fft((n, n), long_); wy = fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -2.2 * np.exp(-(rad(y, x) / 9) ** 2)); wx = fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -2.2 * np.exp(-(rad(y, x) / 9) ** 2))
yy, xx = np.mgrid[:n, :n].astype(float); fib = map_coordinates(st, [yy + wy * 17 + xx * 0.0, xx + wx * 13], order=1, mode='grid-wrap')
patch = fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -1.8 * np.exp(-(rad(y, x) / 12) ** 2))
cir = np.clip(nm(np.clip(fib, -2.4, 2.4)) * 0.62 + nm(patch) * 0.62 - 0.50, 0, None); cir = cir / cir.max()
rip = worley((n, n), s2, 72) * 0.7 + worley((n, n), s2, 130) * 0.3; pat2 = nm(fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -1.8 * np.exp(-(rad(y, x) / 9) ** 2)))
mac = np.clip(nm(rip) * 0.8 + pat2 * 1.3 - 1.05, 0, None); mac = mac / mac.max()
m = np.stack([cov, top, cir, mac], -1)
(np.clip(m, 0, 1) * 255).round().astype(np.uint8).tofile(OUT / 'cloud_map.bin')
# 유리와 강물에 비칠 구름 자리 (재질 배열의 21번째 장)
from PIL import Image
wrap = np.asarray(Image.fromarray(np.tile((np.clip(cov, 0, 1) * 255).astype(np.uint8), (3, 3))).resize((3072, 3072), Image.BICUBIC))[1024:2048, 1024:2048]
Image.fromarray(np.stack([wrap] * 3, -1)).save(OUT / 'g21_n.jpg', quality=93); Image.new('RGB', (1024, 1024), (128, 128, 128)).save(OUT / 'g21_c.jpg')
import sys
if len(sys.argv) > 1:
    from PIL import Image
    a = np.concatenate([m[..., i] for i in range(4)], 1); c = np.concatenate([np.tile(vol[:, 20, :, i], (4, 4)) for i in range(4)], 1)
    Image.fromarray((np.clip(np.concatenate([a, c]), 0, 1) * 255).astype(np.uint8)).save(sys.argv[1])
