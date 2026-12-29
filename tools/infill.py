"""지도 자료에 빠진 집을 메운다. 공개 자료에는 서울 주택가 건물이 절반 남짓만 있어 실제로는 빽빽한 블록이 공터로 남는다.
길을 따라 필지를 나누고, 둘레에 있는 실제 건물과 같은 종류와 높이로 집을 앉힌다. 공원, 학교, 아파트 단지, 공사장, 군사 시설, 궁궐과 광장은 그대로 비운다.
04_tiles.py가 부른다. 자리는 규칙으로 정한 것이라 실제 건물 하나하나와 같지는 않다."""
import hashlib, os, pickle, numpy as np, shapely
from multiprocessing import get_context
from rasterio.features import rasterize
from rasterio.transform import from_origin
from scipy.spatial import cKDTree
RES = 0.5; PAD = 40.0
G = {}

def ras(shapes, ox, oz, n, at=False):
    sh = [(shapely.transform(g, lambda a: a*[1, -1]), v) for g, v in shapes]
    return rasterize(sh, out_shape=(n, n), transform=from_origin(ox, -oz, RES, RES), fill=0, dtype=np.uint8, all_touched=at) if sh else np.zeros((n, n), np.uint8)

def tile(t):
    tx, tz = t; T = G["TILE"]; ox, oz = tx*T-PAD, tz*T-PAD; n = int((T+2*PAD)/RES); bx = shapely.box(ox, oz, ox+T+2*PAD, oz+T+2*PAD)
    rng = np.random.default_rng((tx+4096)*8192+tz+4096)
    ei = G["ET"].query(bx, predicate="intersects")
    if not len(ei): return t, []
    si = np.sort(G["ST"].query(bx, predicate="intersects")); lc = ras([(G["SG"][i], int(G["SV"][i])) for i in si], ox, oz, n)
    bad = (lc != 0) & (lc != 7)
    for tr, gg in ((G["XT"], G["XG"]), (G["RT"], G["RG"]), (G["WT"], G["WG"])):
        q = tr.query(bx, predicate="intersects")
        if len(q): bad |= ras([(gg[i], 1) for i in q], ox, oz, n) > 0
    B = [G["BP"][i] for i in G["BT"].query(bx, predicate="intersects")]
    if G["NT"] is not None: B += [G["NP"][i] for i in G["NT"].query(bx, predicate="intersects")]
    if B: bad |= ras([(p, 1) for p in shapely.buffer(np.array(B, object), 1.15, join_style="mitre")], ox, oz, n) > 0
    out = []
    def hit(P):
        """P: (..., 2) 세계 좌표 점들 가운데 막힌 것"""
        i = ((P[..., 0]-ox)/RES).astype(int); j = ((P[..., 1]-oz)/RES).astype(int); o = (i < 0) | (j < 0) | (i >= n) | (j >= n)
        return bad[np.clip(j, 0, n-1), np.clip(i, 0, n-1)] | o
    # 큰길부터 채워야 길가 줄이 반듯하다
    ei = sorted(ei, key=lambda i: (G["EK"][i], -G["EL"][i]))
    def pts_of(W, D):
        a, b = np.meshgrid(np.linspace(-W/2, W/2, int(W/1.1)+1), np.linspace(-D/2, D/2, int(D/1.1)+1)); return np.stack([a.ravel(), b.ravel()], -1)
    for size in range(3):
        for row in range(3):
            for e in ei:
                c = G["EC"][e]; k = int(G["EK"][e]); hw = float(G["EH"][e]); s_ = np.r_[0, np.cumsum(np.hypot(*np.diff(c, axis=0).T))]; L = s_[-1]
                if L < 7: continue
                for side in (1, -1):
                    big = k <= 4 and row == 0
                    W, D = [(rng.uniform(11.0, 14.5), rng.uniform(11.5, 15.0)), (rng.uniform(9.0, 11.0), rng.uniform(9.5, 12.0)), (rng.uniform(6.6, 8.4), rng.uniform(7.5, 9.5))][size]
                    if big and size == 0: W, D = W*1.15, D*1.15
                    g = rng.uniform(0.35, 1.7); off = hw+g+D/2+row*(D+rng.uniform(2.0, 3.6))
                    s = np.arange(W/2-1.0, L-W/2+1.0, 1.4)
                    if not len(s): s = np.array([L/2])
                    x = np.interp(s, s_, c[:, 0]); z = np.interp(s, s_, c[:, 1]); a, b = np.clip(s-3, 0, L), np.clip(s+3, 0, L)
                    d = np.stack([np.interp(b, s_, c[:, 0])-np.interp(a, s_, c[:, 0]), np.interp(b, s_, c[:, 1])-np.interp(a, s_, c[:, 1])], -1); d /= np.maximum(np.hypot(*d.T), 1e-6)[:, None]
                    m = np.stack([-d[:, 1], d[:, 0]], -1)*side; q = np.stack([x, z], -1)+m*off
                    ok = (q[:, 0] >= tx*T) & (q[:, 0] < tx*T+T) & (q[:, 1] >= tz*T) & (q[:, 1] < tz*T+T)
                    if not ok.any(): continue
                    for P in (np.array([[0, 0], [-W/2, -D/2], [W/2, -D/2], [W/2, D/2], [-W/2, D/2]]), pts_of(W, D)):
                        if ok.any(): ok[ok] = ~hit(q[ok][:, None, :]+d[ok][:, None, :]*P[None, :, :1]+m[ok][:, None, :]*P[None, :, 1:]).any(1)
                    last = -1e9
                    for i in np.nonzero(ok)[0]:
                        if s[i]-last < W+1.2: continue
                        if hit(q[i]+d[i]*P[:, :1]+m[i]*P[:, 1:]).any(): continue
                        near = G["LT"].query_ball_point(q[i], 85)
                        if len(near) < 7 or not free(q[i]): continue
                        w2, d2 = W/2-rng.uniform(0, 0.9), D/2-rng.uniform(0, 0.9); R = np.array([[-w2, -d2], [w2, -d2], [w2, d2], [-w2, d2]])
                        if rng.random() < 0.38 and size < 2:   # 한 모서리가 들어간 집
                            u, v = rng.uniform(1.8, 3.4), rng.uniform(2.0, 4.5); sx = rng.choice([-1, 1]); R = np.array([[-w2, -d2], [w2, -d2], [w2, d2-v], [w2-u, d2-v], [w2-u, d2], [-w2, d2]]); R = R*[sx, 1]
                        w = q[i]+d[i]*R[:, :1]+m[i]*R[:, 1:]; h = G["samp"](w[:, 0], w[:, 1])
                        if h.max()-h.min() > 4.2: continue
                        r = house(q[i], near, k, row, W*D, rng); pg = shapely.polygons(w)
                        if not pg.exterior.is_ccw: w = w[::-1]
                        out.append((w, *r)); last = s[i]
                        # 새 집 둘레 1.15 m까지 막는다 (모서리가 들어간 자리도 함께)
                        hw_, hd_ = w2+1.15, d2+1.15; ext = abs(d[i])*hw_+abs(m[i])*hd_; i0, j0 = ((q[i]-ext-(ox, oz))/RES).astype(int); i1, j1 = ((q[i]+ext-(ox, oz))/RES).astype(int)+2
                        i0, j0, i1, j1 = max(i0, 0), max(j0, 0), min(i1, n), min(j1, n); gx = ox+(np.arange(i0, i1)+.5)*RES-q[i][0]; gz = oz+(np.arange(j0, j1)+.5)*RES-q[i][1]
                        bad[j0:j1, i0:i1] |= (np.abs(gx[None, :]*d[i][0]+gz[:, None]*d[i][1]) < hw_) & (np.abs(gx[None, :]*m[i][0]+gz[:, None]*m[i][1]) < hd_)
    return t, out

def free(p):
    d, i = G["AT"].query(p, 60)   # 아파트: 홀로 선 것은 12 m, 단지는 45 m를 비운다
    near = d[np.isfinite(d)]
    if len(near) and near[0] < (45 if (near < 150).sum() > 60*0.55 or len(near) >= 45 else 13): return False
    return all((p[0]-x)**2+(p[1]-z)**2 > r*r for x, z, r in G["CLEAR"])

def house(p, near, k, row, area, rng):
    """둘레 건물 하나를 본떠 종류, 층수, 높이를 정한다"""
    K, F, HH = G["LK"][near], G["LF"][near], G["LH"][near]; tall = HH > 5.4
    if rng.random() < (K == 9).mean()*1.15 and area < 190 and k > 4: return 9, 1, 2.9, 0.0, 0, int(rng.integers(0, 256))   # 한옥 동네의 빈자리에는 한옥
    if tall.sum() > 3: K, F, HH = K[tall], F[tall], HH[tall]
    w = 1/(20+np.hypot(*(G["LC"][near][tall if tall.sum() > 3 else slice(None)]-p).T)); i = rng.choice(len(K), p=w/w.sum()); kind, f = int(K[i]), int(F[i])
    if kind == 9: kind, f = 2, 2
    shop = len(G["PT"].query_ball_point(p, 10)) > 0
    if shop: kind = 0
    elif k <= 4 and row == 0: kind = 0 if rng.random() < 0.72 else kind
    elif kind == 0 and rng.random() < 0.72: kind = 1 if f > 2 else 2
    f = int(np.clip(f+(rng.random() < 0.12)-(rng.random() < 0.12), 1 if area < 75 else 2, 6 if area < 90 else 9))
    if kind == 2 and f > 3: kind = 1
    if kind == 1 and f < 3: f = 3 if rng.random() < 0.6 else f; kind = 1 if f > 2 else 2
    return kind, f, f*3.05+0.9+rng.uniform(0, 0.5), 0.0, 0, int(rng.integers(0, 256))

def run(rec, E, up, SG, SV, wpoly, lg, lcls, places, clear, samp, TILE, X, log):
    """새 건물 목록을 (둘레, 종류, 층, 높이, 0, 0, 씨앗)으로 돌려준다"""
    # 같은 자료로 다시 부르면 지난 결과를 쓴다
    key = hashlib.md5(open(__file__, "rb").read()+np.concatenate([c[0].ravel() for c in rec]).tobytes()+str((len(E), len(SG), len(places), clear)).encode()).hexdigest(); keep = "/home/user/geo-work/infill.pkl"
    if os.path.exists(keep):
        k, new = pickle.load(open(keep, "rb"))
        if k in (key, "ok"): log("빈터 메우기: 지난 결과", len(new), "채"); return new
    P = np.array([shapely.polygons(c[0]) for c in rec]); C = np.array([c[0].mean(0) for c in rec]); K = np.array([c[1] for c in rec]); A = shapely.area(P); HH = np.array([c[3] for c in rec])
    low = np.isin(K, (0, 1, 2)) & (A < 700) & (HH < 32) & np.array([c[4] < 0.1 for c in rec]); apt = np.isin(K, (3, 10))
    ek = np.array([e["k"] for e in E]); ew = np.array([e["w"] for e in E]); ln = np.array([shapely.linestrings(np.column_stack([e["x"], e["z"]])) for e in E], object)
    walk = np.select([ek <= 2, ek == 3, (ek <= 5) & (ew > 5)], [4.9, 4.1, 3.1], 0.35); walk = np.where(ek >= 8, 1.0, walk); half = ew/2+walk
    use = np.isin(ek, (3, 4, 5, 6, 7)) & ~up; ui = np.nonzero(use)[0]; rg = shapely.buffer(ln, half, quad_segs=2)
    # 비워 둘 땅: 집이 들어설 수 있는 용도 말고는 모두
    xi = ~np.isin(lcls, ["residential", "commercial", "retail"]); xg = shapely.buffer(lg[xi], 2.0)
    palace = C[(K == 9)]; hot = [(x, z, 26.0) for x, z in palace]
    grid = {}
    for x, z, r in list(clear)+hot: grid.setdefault((int(x//400), int(z//400)), []).append((x, z, r))
    G.update(TILE=TILE, SG=SG, SV=SV, ST=shapely.STRtree(SG), XG=xg, XT=shapely.STRtree(xg), RG=rg, RT=shapely.STRtree(rg), WG=wpoly, WT=shapely.STRtree(wpoly), BP=P, BT=shapely.STRtree(P), NT=None, NP=None,
        ET=shapely.STRtree(ln[ui]), EC=[np.column_stack([E[i]["x"], E[i]["z"]]) for i in ui], EK=ek[ui], EH=half[ui], EL=shapely.length(ln[ui]), AT=cKDTree(C[apt]), LT=cKDTree(C[low]), LC=C[low], LK=K[low], LF=np.array([c[2] for c in rec])[low], LH=HH[low],
        PT=cKDTree(places), samp=samp, CLEAR=[])
    # 낮은 집이 모인 타일만
    cnt = {}
    for a in np.floor(C[low]/TILE).astype(int): cnt[tuple(a)] = cnt.get(tuple(a), 0)+1
    todo = sorted({(a+i, b+j) for (a, b), v in cnt.items() if v >= 5 for i in (-1, 0, 1) for j in (-1, 0, 1) if X[0] <= a+i < X[1] and X[2] <= b+j < X[3]}); new = []
    for color in range(4):
        part = [t for t in todo if (t[0] & 1)+2*(t[1] & 1) == color]; G["NP"] = np.array([shapely.polygons(c[0]) for c in new], object) if new else None; G["NT"] = shapely.STRtree(G["NP"]) if new else None
        with get_context("fork").Pool(4, initializer=ready, initargs=(grid,)) as pool: res = dict(pool.imap_unordered(job, part, chunksize=4))
        for t in part: new += res[t]
        log("빈터 메우기", color+1, "/ 4:", len(new), "채")
    pickle.dump((key, new), open(keep, "wb")); return new
GRID = {}
def ready(g): GRID.update(g)
def job(t):
    T = G["TILE"]; a, b = int(t[0]*T//400), int(t[1]*T//400); G["CLEAR"] = [q for i in range(-1, 4) for j in range(-1, 4) for q in GRID.get((a+i, b+j), [])]; return tile(t)
