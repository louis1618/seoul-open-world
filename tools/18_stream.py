"""청계천: 실제 물길과 양쪽 청계천로의 자리에서 옹벽 선, 물 너비, 다리 구간을 뽑는다 (Overture Maps, ODbL). 결과: assets/world/stream.json"""
import duckdb, json, pickle, sys, numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
from common import ll
from shapely import wkb
from shapely.geometry import LineString, Point, Polygon
from shapely.ops import linemerge, unary_union
RAW = "/home/user/geo-raw/"; STEP = 6.0; END = 4010.0
c = duckdb.connect()
def rows(f, w): return c.sql(f"select geometry, bbox.xmin as x0 from '{RAW}{f}.parquet' where {w}").fetchall()
pts = lambda g: [tuple(map(float, ll(x, y))) for x, y in g.coords]
G = [wkb.loads(bytes(r[0])) for r in rows("water", "names.primary='청계천' and bbox.xmin<127.03 and bbox.xmax>126.97 and bbox.ymin<37.58 and bbox.ymax>37.55")]
line = linemerge([LineString(pts(g)) for g in G if g.geom_type == "LineString"])
L = line if line.geom_type == "LineString" else max((g for g in line.geoms), key=lambda g: -min(p[0] for p in g.coords))
if L.coords[0][0] > L.coords[-1][0]: L = LineString(L.coords[::-1])
wet = unary_union([Polygon(pts(q.exterior)).buffer(0) for g in G if "Polygon" in g.geom_type for q in getattr(g, "geoms", [g])])
road = unary_union([LineString(pts(wkb.loads(bytes(r[0])))) for r in rows("segment", "names.primary='청계천로' and bbox.xmin<127.05 and bbox.xmax>126.97 and bbox.ymin<37.58 and bbox.ymax>37.55")])
n = int(min(END, L.length) / STEP)
P = np.array([L.interpolate(i * STEP).coords[0] for i in range(n + 1)])
# 꺾인 선을 둥글게 편다
for _ in range(3): P[1:-1] = P[:-2] * .25 + P[1:-1] * .5 + P[2:] * .25
D = np.gradient(P, axis=0); D /= np.linalg.norm(D, axis=1)[:, None]; N = np.stack([-D[:, 1], D[:, 0]], 1)  # N = 오른쪽(남쪽)
W = np.full((n + 1, 2), np.nan); A = np.full((n + 1, 2), np.nan)
for i, (p, m) in enumerate(zip(P, N)):
    for s, sg in enumerate((-1, 1)):
        ray = LineString([p, p + m * sg * 45]); x = ray.intersection(road)
        if not x.is_empty: W[i, s] = Point(p).distance(x) - 3.6 - 2.6
        a = ray.intersection(wet)
        if a.length > .5: A[i, s] = min(a.length, 14)
def fill(v): k = np.arange(len(v)); g = ~np.isnan(v); return np.interp(k, k[g], v[g])
def soft(v, r, low=False):
    q = np.pad(v, r, mode="edge"); w = np.lib.stride_tricks.sliding_window_view(q, 2 * r + 1); v = np.median(w, 1) if not low else np.quantile(w, .25, axis=1)
    k = np.hanning(2 * r + 3)[1:-1]; k /= k.sum(); return np.convolve(np.pad(v, r, mode="edge"), k, "valid")
for s in (0, 1):
    A[:, s] = np.clip(soft(fill(A[:, s]), 5), 2.4, 9); W[:, s] = np.maximum(soft(fill(W[:, s]), 6, True).clip(5.5, 22), A[:, s] + 2.8)
# 다리: 물길을 가로지르는 길 (땅속 제외)
E = pickle.load(open("/home/user/geo-work/roads.pkl", "rb"))["E"]
C = LineString(P); S = []
rim = [LineString(P + N * sg * W[:, [s]]) for s, sg in enumerate((-1, 1))]
bx = C.bounds
for e in E:
    q = np.stack([e["x"], e["z"]], 1)
    if q[:, 0].max() < bx[0] or q[:, 0].min() > bx[2] or q[:, 1].max() < bx[1] - 30 or q[:, 1].min() > bx[3] + 30 or e["k"] == 8: continue
    g = LineString(q); x = g.intersection(C)
    if x.is_empty or np.any(e["tun"]): continue
    ss = [C.project(Point(r)) for r in ([x.coords[0]] if x.geom_type == "Point" else [y.coords[0] for y in getattr(x, "geoms", [x])])]
    for l in rim:
        y = g.intersection(l); ss += [C.project(Point(y.coords[0]))] if y.geom_type == "Point" else []
    if max(ss) - min(ss) < 40: S.append((min(ss), max(ss), e["w"] / 2 + (.3 if e["k"] == 9 else 2.4), e["k"], e.get("nm")))
print(len(S), "건너는 길")
S.sort(); T = []
for a, b, h, k, nm in S:
    a, b = a - h, b + h
    if T and a < T[-1][1] + 6: T[-1][1] = max(b, T[-1][1]); T[-1][2] = min(T[-1][2], k)
    else: T.append([a, b, k])
for t in T: print([round(float(v), 1) for v in t], P[int(t[0] / STEP)].round())
json.dump(dict(step=STEP, p=[[round(float(v), 2) for v in p] for p in P], w=[[round(float(v), 2) for v in p] for p in W], a=[[round(float(v), 2) for v in p] for p in A],
               spans=[[round(float(a), 1), round(float(b), 1), int(k)] for a, b, k in T]), open("assets/world/stream.json", "w"), separators=(",", ":"))
print(n, "점", W[::60].round(1).tolist())
