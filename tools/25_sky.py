"""하늘 재료: 이어 붙는 입체 잡음(구름 덩어리와 잔결)과 구름 자리 지도.
cloud_vol.bin  128x64x128 RGBA8  R 덩어리 G 굵은 잔결 B 가는 잔결 A 하늘거리는 결
cloud_map.bin  1024x1024   RGBA8  R 뭉게구름 자리(고르게 폄) G 키 B 새털구름 A 비늘구름
난수에서 만들어 외부 자료가 없다."""
import numpy as np
from scipy.spatial import cKDTree
from scipy.ndimage import map_coordinates, gaussian_filter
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
perlin = nm(np.clip(fft(sh, lambda *k: np.where(iso(*k) < 2.5, 0, 1) * np.maximum(iso(*k), 1) ** -2.7 * np.exp(-(iso(*k) / 40) ** 2)), -2.7, 2.7))
w = [worley(sh, sz, c) for c in (5, 10, 20, 40)]
# 덩어리의 자리를 조금씩 비틀어 동그란 공처럼 보이지 않게 한다
g3 = np.stack(np.meshgrid(np.arange(128.), np.arange(64.), np.arange(128.), indexing='ij'))
tw = [fft(sh, lambda *k: np.maximum(iso(*k), 1) ** -2.4 * np.where(iso(*k) < 3, 0, 1) * np.exp(-(iso(*k) / 20) ** 2)) for _ in range(3)]
tilt = lambda a, k: map_coordinates(a, [g3[0] + tw[0] * k, g3[1] + tw[1] * k * 0.6, g3[2] + tw[2] * k], order=1, mode='grid-wrap')
lump = tilt(w[0] * 0.58 + w[1] * 0.28 + w[2] * 0.14, 2.6); r = lump + (1 - lump) * perlin; r = eq(r) * 0.5 + nm(r) * 0.5
g = nm(tilt(w[1] * 0.55 + w[2] * 0.30 + w[3] * 0.15, 2.2)); b = nm(tilt(perlin, 4.0))
rid = fft(sh, lambda *k: np.maximum(iso(*k), 1) ** -2.35 * np.where(iso(*k) < 6, 0, 1) * np.exp(-(iso(*k) / 46) ** 2)); wisp = nm(tilt(1 - np.abs(np.clip(rid, -2.4, 2.4)), 3.2))
vol = np.stack([r, g, b, wisp], -1)
(vol * 255).round().astype(np.uint8).tofile(OUT / 'cloud_vol.bin')

# 자리 지도: 크고 작은 구름이 섞인 무리. 바람 쪽으로 조금 늘이고, 자리를 두 번 비틀어 가장자리를 찢는다
n = 1024; s2 = (1.0, 1.0); rad = lambda y, x: np.hypot(y, x); yy, xx = np.mgrid[:n, :n].astype(float)
lean = lambda y, x: np.hypot((x * 0.86 + y * 0.51) * 1.35, -x * 0.51 + y * 0.86)
lowp = lambda c, p: lambda y, x: np.maximum(rad(y, x), 1) ** -p * np.exp(-(rad(y, x) / c) ** 2)
sway = lambda a, f, k: map_coordinates(a, [yy + f[0] * k, xx + f[1] * k], order=1, mode='grid-wrap')
clump = fft((n, n), lowp(4, 1.0)); cells = fft((n, n), lambda y, x: np.exp(-((lean(y, x) - 9.5) / 5.5) ** 2))
frac = fft((n, n), lambda y, x: np.where(lean(y, x) < 10, 0, 1) * np.maximum(lean(y, x), 1) ** -1.75 * np.exp(-(lean(y, x) / 300) ** 2))
field = clump * 0.62 + cells * 0.78 + frac * 0.86
field = sway(sway(field, (fft((n, n), lowp(16, 1.2)), fft((n, n), lowp(16, 1.2))), 15), (fft((n, n), lowp(70, 1.6)), fft((n, n), lowp(70, 1.6))), 7)
cov = eq(field); blur = gaussian_filter(field, 15, mode='wrap')
top = eq(blur / blur.std() + 0.38 * fft((n, n), lowp(26, 0.8)))  # 넓은 구름일수록 높이 솟는다
# 새털구름: 바람을 따라 길게 빗긴 가닥. 결을 따라 자리를 비틀어 휘게 한다
long_ = lambda y, x: np.exp(-(x / 7) ** 2) * np.maximum(np.abs(y), 3) ** -0.9 * np.exp(-(y / 120) ** 2)
st = fft((n, n), long_); wy = fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -2.2 * np.exp(-(rad(y, x) / 9) ** 2)); wx = fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -2.2 * np.exp(-(rad(y, x) / 9) ** 2))
fib = map_coordinates(st, [yy + wy * 34, xx + wx * 26], order=1, mode='grid-wrap')
patch = fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -1.8 * np.exp(-(rad(y, x) / 12) ** 2))
cir = np.clip(nm(np.clip(fib, -2.4, 2.4)) * 0.62 + nm(patch) * 0.62 - 0.50, 0, None); cir = cir / cir.max()
rip = worley((n, n), s2, 72) * 0.7 + worley((n, n), s2, 130) * 0.3; pat2 = nm(fft((n, n), lambda y, x: np.maximum(rad(y, x), 1) ** -1.8 * np.exp(-(rad(y, x) / 9) ** 2)))
mac = np.clip(nm(rip) * 0.8 + pat2 * 1.3 - 1.05, 0, None); mac = mac / mac.max()
m = np.stack([cov, top, cir, mac], -1)
(np.clip(m, 0, 1) * 255).round().astype(np.uint8).tofile(OUT / 'cloud_map.bin')
# 유리와 강물에 비칠 구름 자리 (재질 배열의 21번째 장)
from PIL import Image
wrap = np.asarray(Image.fromarray((np.clip(cov, 0, 1) * 255).astype(np.uint8)))
Image.fromarray(np.stack([wrap] * 3, -1)).save(OUT / 'g21_n.jpg', quality=93); Image.new('RGB', (1024, 1024), (128, 128, 128)).save(OUT / 'g21_c.jpg')
import sys
if len(sys.argv) > 1:
    from PIL import Image
    a = np.concatenate([m[..., i] for i in range(4)], 1); c = np.concatenate([np.tile(vol[:, 20, :, i], (4, 4)) for i in range(4)], 1)
    Image.fromarray((np.clip(np.concatenate([a, c]), 0, 1) * 255).astype(np.uint8)).save(sys.argv[1])
