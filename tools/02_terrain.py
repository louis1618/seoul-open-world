"""지형: Copernicus 30 m 지표 모델에서 건물을 걷어 내고, 물가를 정확한 윤곽에 맞춘 16 m 격자를 만든다."""
import time, os, numpy as np, rasterio, shapely
from rasterio.merge import merge
from rasterio.warp import reproject, Resampling
from rasterio.transform import from_origin
from rasterio.features import rasterize
from scipy import ndimage as nd
from common import *
os.makedirs(OUT, exist_ok=True); t0 = time.time()
def log(*a): print(f"[{time.time()-t0:5.1f}s]", *a, flush=True)
src = [rasterio.open(f"{RAW}cop_N37_E{e}.tif") for e in (126, 127)]
dem, dt = merge(src); dem = dem[0]
tr = from_origin(X0-CELL/2, -(Z0-CELL/2), CELL, CELL)
h = np.zeros((NZ, NX), np.float32)
reproject(dem, h, src_transform=dt, src_crs="EPSG:4326", dst_transform=tr, dst_crs=PROJ, resampling=Resampling.bilinear)
raw = h.copy(); log("dem", h.shape, h.min(), h.max())
def flip(gs): return shapely.transform(gs, lambda a: a*[1, -1])
def mask(gs, res=CELL, grow=False):
    n = CELL//res; shp = ((NZ-1)*n+1, (NX-1)*n+1)
    return rasterize([(g, 1) for g in flip(gs) if not g.is_empty], out_shape=shp, transform=from_origin(X0-res/2, -(Z0-res/2), res, res), dtype=np.uint8, all_touched=grow)
_, wood = load("land", "subtype in ('forest') or class in ('scrub','bare_rock')")
_, lc = load("land_cover", "subtype='forest'")
_, park = load("land_use", "subtype in ('park','protected') and class<>'playground'")
m = np.maximum(mask(wood), mask(lc)).astype(np.float32)
big = [p for p in park if p.area > 60000]
steep = nd.gaussian_gradient_magnitude(raw, 4)/CELL > 0.10
m = np.maximum(m, mask(big)*steep)
wf = np.clip(nd.gaussian_filter(m, 2.5)*1.6-0.2, 0, 1)
disc = np.hypot(*np.mgrid[-8:9, -8:9]) <= 8.3
op = nd.grey_opening(nd.median_filter(raw, 3), footprint=disc)
urban = nd.gaussian_filter(op, 4)
natural = nd.gaussian_filter(raw, 0.9)-2.0
h = urban*(1-wf)+natural*wf; log("bare earth")
# --- 물 ---
wa, wg = load("water", "geometry is not null and class not in ('stream','swimming_pool','wastewater','salt_pond')", "subtype,class,names.primary nm")
box = shapely.box(X0-200, Z0-200, X1+200, Z1+200)
polys, levels, still = [], [], []
def sample(g):
    q = rasterize([(flip([g])[0], 1)], out_shape=h.shape, transform=tr, dtype=np.uint8, all_touched=True) if g.area > 4e6 else None
    if q is not None: return raw[q > 0]
    x0, z0, x1, z1 = g.bounds; i0, i1 = int((x0-X0)//CELL), int((x1-X0)//CELL)+2; j0, j1 = int((z0-Z0)//CELL), int((z1-Z0)//CELL)+2
    s = raw[max(j0, 0):j1, max(i0, 0):i1]
    return s if s.size else np.array([0.])
parts = shapely.get_parts(shapely.intersection(shapely.make_valid(wg[shapely.area(wg) > 0]), box), return_index=True)
cls = [c for c, a in zip(wa["class"], shapely.area(wg)) if a > 0]
for g, i in zip(*parts):
    if g.geom_type != "Polygon" or g.area < 1500 or shapely.minimum_rotated_rectangle(g).area == 0: continue
    if g.area/(g.length/2) < 9: continue
    lv = 0.0 if cls[i] in ("ocean", "strait") else float(np.percentile(sample(g), 12))
    polys.append(g); levels.append(lv); still.append(cls[i] not in ('river', 'canal', 'stream', 'drain', 'ditch') and g.area/shapely.minimum_rotated_rectangle(g).area > .25)
polys = np.array(polys, object); levels = np.array(levels)
o = np.argsort(-shapely.area(polys)); polys, levels, still = polys[o], levels[o], np.array(still)[o]
log("water polys", len(polys), [(round(p.area/1e6, 1), round(l, 1), [round(v/1000, 1) for v in p.bounds]) for p, l in zip(polys[:14], levels[:14])])
np.save(OUT+"raw.npy", raw); np.save(OUT+"bare.npy", h)
import pickle; pickle.dump((polys, levels), open(OUT+"water.pkl", "wb"))
# --- 수면 높이장과 물가 맞춤 ---
from scipy.spatial import cKDTree
lvl = np.full(h.shape, np.nan, np.float32); hill = np.zeros(h.shape, bool)
low = nd.gaussian_filter(nd.minimum_filter(raw, 5), 3)
flat = []
for k, (p, l) in enumerate(zip(polys, levels)):
    x0, z0, x1, z1 = p.bounds
    s = sample(p); sloped = (np.percentile(s, 88)-np.percentile(s, 12) > 5) and p.area < 6e6 and l > 3 and not still[k]
    if x1 < -10600 and l < 9 and p.area > 1.5e6: l = min(l, 1.5)
    levels[k] = l; flat.append(not sloped)
    i0, i1, j0, j1 = max(int((x0-X0)//CELL)-4, 0), min(int((x1-X0)//CELL)+6, NX), max(int((z0-Z0)//CELL)-4, 0), min(int((z1-Z0)//CELL)+6, NZ)
    if i1 <= i0 or j1 <= j0: continue
    q = rasterize([(flip([p])[0], 1)], out_shape=(j1-j0, i1-i0), transform=from_origin(X0+i0*CELL-8, -(Z0+j0*CELL-8), CELL, CELL), dtype=np.uint8, all_touched=True) > 0
    q = nd.binary_dilation(q, iterations=3)
    sub = lvl[j0:j1, i0:i1]; v = low[j0:j1, i0:i1] if sloped else np.full(sub.shape, l, np.float32)
    if sloped: hill[j0:j1, i0:i1] |= q & np.isnan(sub)
    sub[q & np.isnan(sub)] = v[q & np.isnan(sub)]
wmask = rasterize([(g, 1) for g in flip(polys)], out_shape=h.shape, transform=tr, dtype=np.uint8) > 0
pts = np.concatenate([shapely.get_coordinates(shapely.segmentize(p.boundary, 5)) for p in polys])
near = nd.binary_dilation(wmask, iterations=4) & ~nd.binary_erosion(wmask, iterations=4, border_value=1)
jj, ii = np.nonzero(near); d = cKDTree(pts).query(np.column_stack([X0+ii*CELL, Z0+jj*CELL]), workers=-1)[0]
sd = np.where(wmask, -99., 99.).astype(np.float32); sd[jj, ii] = np.where(wmask[jj, ii], -d, d)
L = np.nan_to_num(lvl, nan=-50)
h = np.where(wmask, L-np.clip(-sd*0.22, 0.25, np.where(hill, 0.4, 5)), h)
land = ~wmask & (sd < 60)
h = np.where(land, np.maximum(h, L+np.clip(sd*0.22, 0.25, 2.6)), h)
h = np.where(~wmask, np.maximum(h, 0.8), h)
sm = nd.gaussian_filter(h, 0.7); far_shore = np.abs(sd) > 40
h = np.where(far_shore, sm, h).astype(np.float32)
# --- 공항 평탄화 ---
from runways import runways
_, ad = load("infrastructure", "class in ('airport','international_airport') and names.primary in ('인천국제공항','김포국제공항')")
zones = [(p, 160.) for p in shapely.get_parts(shapely.make_valid(ad)) if p.area > 1e6]+[(shapely.linestrings([r["a"], r["b"]]).buffer(70), 70.) for r in runways() if "여의도" in r["ap"]]
for p, bl in zones:
    x0, z0, x1, z1 = p.buffer(bl+40).bounds; i0, i1, j0, j1 = max(int((x0-X0)//CELL), 0), int((x1-X0)//CELL)+1, max(int((z0-Z0)//CELL), 0), int((z1-Z0)//CELL)+1
    q = rasterize([(flip([p])[0], 1)], out_shape=(j1-j0, i1-i0), transform=from_origin(X0+i0*CELL-8, -(Z0+j0*CELL-8), CELL, CELL), dtype=np.uint8) > 0
    sub = h[j0:j1, i0:i1]; wm = wmask[j0:j1, i0:i1]; lv = float(np.median(sub[q & ~wm])); k = np.clip(1-nd.distance_transform_edt(~q)*CELL/bl, 0, 1); k = k*k*(3-2*k)*(~wm)
    sub[:] = sub*(1-k)+lv*k; log("flat", round(lv, 2), q.sum())
np.save(OUT+"height0.npy", h); np.save(OUT+"height.npy", h); np.save(OUT+"level.npy", lvl); np.save(OUT+"wmask.npy", wmask); np.save(OUT+"forest.npy", wf.astype(np.float32))
pickle.dump((polys, levels, flat), open(OUT+"water.pkl", "wb"))
log("shore", len(pts), "sloped", len(flat)-sum(flat), h.min(), h.max())
# --- 확인용 음영도 ---
from PIL import Image
def shade(a, m, s):
    gy, gx = np.gradient(a, s); n = 1/np.sqrt(gx*gx*9+gy*gy*9+1); v = np.clip((gx*3*0.6+gy*3*0.6+0.7)*n, 0, 1)
    c = np.dstack([v*225, v*220, v*200]).astype(np.uint8); c[m] = (90, 130, 180); return c
s = np.s_[600:1800, 1700:4641]
Image.fromarray(shade(h, wmask, CELL)[s]).resize((1960, 800)).save(OUT+"terrain.png")
b = np.s_[(-3000-Z0)//16:(3000-Z0)//16, (-4000-X0)//16:(4000-X0)//16]
Image.fromarray(np.vstack([shade(raw, wmask*0 > 0, CELL)[b], shade(h, wmask, CELL)[b]])).save(OUT+"yeouido.png")
