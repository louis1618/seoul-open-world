"""옛 철길을 따라 난 띠 모양 공원(경의선숲길)의 가운데 산책로. 공원 모양의 뼈대를 따라 길을 내고 찻길과 만나는 곳은 끊는다."""
import numpy as np, shapely
from scipy import ndimage as nd
from skimage.graph import route_through_array
from skimage.morphology import skeletonize
from rasterio.features import rasterize
from rasterio.transform import from_origin

def lines(polys, roads, half):
    """polys: 공원 도형들, roads: 찻길 선들과 그 반폭 → [(n,2)]"""
    out = []; u = shapely.union_all(shapely.make_valid(polys)).buffer(1.5).buffer(-1.5); tr = shapely.STRtree(roads)
    for p in shapely.get_parts(u):
        if p.area < 1800: continue
        x0, z0, x1, z1 = p.bounds; x0 -= 3; z0 -= 3; w, h = int(x1-x0+4), int(z1-z0+4)
        m = rasterize([(shapely.transform(p, lambda a: a*[1, -1]), 1)], out_shape=(h, w), transform=from_origin(x0, -z0, 1, 1), fill=0, dtype=np.uint8) > 0
        sk = skeletonize(m); q = np.argwhere(sk)
        if len(q) < 40: continue
        # 뼈대에서 가장 먼 두 점을 잇는 길: 뼈대 위와 한가운데가 싸다
        d = nd.distance_transform_edt(m); cost = np.where(m, 1.0+14.0/(1.0+d)**1.5, 400.0); a = q[np.hypot(*(q-q.mean(0)).T).argmax()]; b = q[np.hypot(*(q-a).T).argmax()]
        path = np.array(route_through_array(cost, tuple(a), tuple(b), fully_connected=True, geometric=True)[0], float)
        c = np.column_stack([path[:, 1]+x0+.5, path[:, 0]+z0+.5]); c = np.column_stack([nd.gaussian_filter1d(c[:, k], 9, mode="nearest") for k in (0, 1)])
        s = np.r_[0, np.cumsum(np.hypot(*np.diff(c, axis=0).T))]; n = max(int(s[-1]/5), 2); t = np.linspace(4, s[-1]-4, n); c = np.column_stack([np.interp(t, s, c[:, 0]), np.interp(t, s, c[:, 1])])
        free = np.ones(len(c), bool)
        for i, v in enumerate(shapely.points(c)):
            j = tr.query(v, predicate="dwithin", distance=22); free[i] = d[min(int(c[i, 1]-z0), h-1), min(int(c[i, 0]-x0), w-1)] > 3.2 and all(shapely.distance(roads[k], v) > half[k]+4.6 for k in j)
        for run in np.split(np.arange(len(c)), np.nonzero(np.diff(free.astype(int)))[0]+1):
            if free[run[0]] and len(run) >= 4:
                for k in range(0, len(run)-1, 70): r = run[k:k+71]; out.append(c[r]) if len(r) >= 3 else None
    return out
