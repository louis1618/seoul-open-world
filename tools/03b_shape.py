"""길 다듬기 (03_roads 다음, 04_tiles 앞): 꺾인 선을 둥근 굽이로, 겹친 상·하행을 나란히, 골목 폭을 건물 사이에 맞게,
폭이 바뀌는 곳은 서서히, 오르내림은 부드럽게, 옆길에 닿고도 끊긴 끝은 잇는다 → roads2.pkl (간선마다 점별 포장 폭 "wv")"""
import os; os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import time, pickle, json, sys, numpy as np, shapely
from collections import Counter, defaultdict
from multiprocessing import get_context
from scipy import ndimage as nd; from scipy.spatial import cKDTree
sys.path.insert(0, __file__.rsplit("/", 1)[0])
from common import *
import rails, under
t0 = time.time()
QUIETLOG = []
def log(*a):
    if not QUIETLOG: print(f"[{time.time()-t0:5.1f}s]", *a, flush=True)
H = np.load(OUT+("height_base.npy" if os.path.exists(OUT+"height_base.npy") else "height.npy")); CUT = False   # 03_roads가 만든 본디 땅. 길에 맞춘 땅은 height.npy에 다시 적는다
from runways import runways
RWY = [(np.asarray(r["a"], float), np.asarray(r["b"], float), r["w"]/2) for r in runways()]
def off_strip(P):
    """활주로 가장자리에서 떨어진 거리 (안쪽은 0보다 작다)"""
    o = np.full(len(P), 1e9)
    for a, b, h in RWY: u = b-a; t = np.clip(((P-a)@u)/(u@u), 0, 1); o = np.minimum(o, np.hypot(*(P-a-u*t[:, None]).T)-h)
    return o
def strips(H):
    """활주로와 그 둘레는 판판하다: 연못 둑이나 길에 맞춰 깎은 자국을 고른다"""
    H = H.copy()
    for a, b, h in RWY:
        lo, hi = np.minimum(a, b)-h-60, np.maximum(a, b)+h+60; i0, j0 = int((lo[0]-X0)//CELL), int((lo[1]-Z0)//CELL); i1, j1 = int((hi[0]-X0)//CELL)+2, int((hi[1]-Z0)//CELL)+2; x, z = np.meshgrid(X0+np.arange(i0, i1)*CELL, Z0+np.arange(j0, j1)*CELL); q = np.c_[x.ravel(), z.ravel()]; u = b-a; t = np.clip(((q-a)@u)/(u@u), 0, 1); o = (np.hypot(*(q-a-u*t[:, None]).T)-h).reshape(x.shape)
        sub = H[j0:j1, i0:i1]; lv = float(np.median(sub[o < 0])); k = np.clip((52-o)/38, 0, 1); k = k*k*(3-2*k); sub[:] = sub*(1-k)+lv*k
    return H
H = strips(H)
def ground(x, z):
    """게임과 같은 이차 B-스플라인 지형 (terrain.rs)"""
    u = np.clip((np.asarray(x, float)-X0)/CELL, 1, NX-2.001); v = np.clip((np.asarray(z, float)-Z0)/CELL, 1, NZ-2.001); i, j = np.rint(u).astype(int), np.rint(v).astype(int); k = lambda t: (.5*(.5-t)**2, .75-t*t, .5*(.5+t)**2); a, b = k(u-i), k(v-j)
    return sum(H[j+q-1, i+p-1]*a[p]*b[q] for p in range(3) for q in range(3))
US = 4.0   # 재는 간격
DEV = [3.0, 3.0, 2.0, 2.0, 1.5, 1.5, .9, .9]; RAD = [400, 260, 90, 70, 40, 35, 14, 12]; ZS = [16, 16, 11, 10, 8, 7, 5, 4]
HMIN = lambda k, n: n*2.75/2+.3 if k <= 5 else 1.45

def cum(p): return np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]

def link_ends(E, XY):
    """다른 길의 포장 위에서 끝나면서도 이어지지 않은 끝을 그 길에 잇는다"""
    D = [i for i, e in enumerate(E) if e["k"] <= 7]; deg = Counter(n for i in D for n in (E[i]["a"], E[i]["b"]))
    L = np.array([shapely.linestrings(np.c_[E[i]["x"], E[i]["z"]]) for i in D], object); hw = np.array([E[i]["w"]/2 for i in D]); T = shapely.STRtree(L)
    ends = [(i, q) for i in D for q in (0, 1) if deg[E[i]["a" if q == 0 else "b"]] == 1]
    P = shapely.points([[E[i]["x"][-q], E[i]["z"][-q]] for i, q in ends]); a, b = T.query(P, predicate="dwithin", distance=12.0); d = shapely.distance(P[a], L[b]); best = {}
    Y = lambda e, s: float(np.interp(s, cum(np.c_[e["x"], e["z"]]), np.where(np.isfinite(e["y"]), e["y"], ground(e["x"], e["z"]))))
    for q in np.argsort(d):
        i, end = ends[a[q]]; j = D[b[q]]
        if i == j or a[q] in best or d[q] > hw[b[q]]+1.2: continue
        e, f = E[i], E[j]; s = float(shapely.line_locate_point(L[b[q]], P[a[q]])); ye = Y(e, 0 if end == 0 else 1e9)
        if abs(Y(f, s)-ye) > 1.3: continue
        n0 = f["a"] if s < 3 else f["b"] if s > L[b[q]].length-3 else None
        if n0 is not None and n0 in (e["a"], e["b"]) or n0 is None and len({e["a"], e["b"]} & {f["a"], f["b"]}) and np.hypot(e["x"][0]-e["x"][-1], e["z"][0]-e["z"][-1]) < 4: continue
        best[a[q]] = (j, s)
    cut = defaultdict(list); merged = 0; same = {}
    for q, (j, s) in best.items():
        i, end = ends[q]; e, f = E[i], E[j]; key = "a" if end == 0 else "b"; pj = np.c_[f["x"], f["z"]]; c = cum(pj); near = f["a"] if s < 3 else f["b"] if s > c[-1]-3 else None
        if near is not None: at = pj[0] if s < 3 else pj[-1]; yy = f["y"][0] if s < 3 else f["y"][-1]; e[key] = near; merged += 1
        else:
            at = np.array([np.interp(s, c, pj[:, 0]), np.interp(s, c, pj[:, 1])]); m = int(np.clip(np.searchsorted(c, s), 1, len(c)-1)); yy = np.nan if np.isnan(f["y"][m]) or np.isnan(f["y"][m-1]) else np.interp(s, c, f["y"])
            XY[e[key]] = at; cut[j].append((s, e[key], at, yy))
        if np.hypot(e["x"][-end]-at[0], e["z"][-end]-at[1]) > .2:
            put = (lambda v, w: np.r_[w, v]) if end == 0 else (lambda v, w: np.r_[v, w]); e["x"], e["z"], e["y"] = (put(e[k], v).astype("f4") for k, v in zip("xzy", (at[0], at[1], yy))); e["tun"], e["br"] = put(e["tun"], e["tun"][-end]), put(e["br"], e["br"][-end])
    out = []
    for i, e in enumerate(E):
        if i not in cut: out.append(e); continue
        c = cum(np.c_[e["x"], e["z"]]); pa = e["a"]; prev = None; rows = sorted(cut[i], key=lambda q: q[0]); used = []
        for s, n, at, yy in rows:
            if used and s-used[-1][0] < 1.0:   # 마주 보는 두 끝이 한 자리에 닿는다: 한 마디로 합친다
                same[n] = used[-1][1]; continue
            used.append((s, n, at, yy))
        last = 0
        for s, n, at, yy in used+[(None, e["b"], None, None)]:
            m = (c > (last+.05 if prev is not None else -1)) & (c < s-.05 if s is not None else True); h = lambda v, u: np.r_[[] if prev is None else [prev[u]], v[m], [] if s is None else [(at[0], at[1], yy)[u]]]
            tt = lambda v: np.r_[[] if prev is None else [v[max(np.searchsorted(c, last)-1, 0)]], v[m], [] if s is None else [v[min(np.searchsorted(c, s), len(v)-1)]]].astype(bool)
            g = {**e, "a": pa, "b": n, "x": h(e["x"], 0).astype("f4"), "z": h(e["z"], 1).astype("f4"), "y": h(e["y"], 2).astype("f4"), "tun": tt(e["tun"]), "br": tt(e["br"])}
            if len(g["x"]) > 1: out.append(g)
            if s is not None: pa = n; prev = (at[0], at[1], yy); last = s
    for e in out:
        for key in "ab": e[key] = same.get(e[key], e[key])
    log("이어 준 끝", len(best), "한 자리로 합친 끝", len(same), "가까운 마디에 붙임", merged, "길을 나눔", len(out)-len(E)); return out

def lanes(E):
    """한쪽 방향 길에 양쪽을 합친 차로 수가 적힌 곳이 많다 (강남대로 8, 통일로 8). 맞은편 차도까지의 거리로 한쪽의 차로 수를 되찾는다"""
    J = [i for i, e in enumerate(E) if e["k"] <= 3 and e["ow"] and not e["link"] and len(e["x"]) > 1]; g = np.array([shapely.linestrings(np.c_[E[i]["x"], E[i]["z"]].astype(float)) for i in J], object); T = shapely.STRtree(g); L = shapely.length(g)
    d = np.array([[E[i]["x"][-1]-E[i]["x"][0], E[i]["z"][-1]-E[i]["z"][0]] for i in J], float); d /= np.maximum(np.hypot(*d.T), 1e-6)[:, None]; q = np.repeat(np.arange(len(J)), 5); p = shapely.line_interpolate_point(g[q], np.tile(np.linspace(.1, .9, 5), len(J))*L[q])
    a, b = T.query(p, predicate="dwithin", distance=45); m = (d[b]*d[q[a]]).sum(1) < -.9; a, b = a[m], b[m]; s = np.full(len(p), np.nan); D = shapely.distance(p[a], g[b]); o = np.argsort(-D); s[a[o]] = D[o]; s = s.reshape(-1, 5); ok = np.isfinite(s).sum(1) >= 3; sep = np.full(len(J), np.nan); sep[ok] = np.nanmedian(s[ok], 1)
    C = shapely.get_coordinates(shapely.line_interpolate_point(g, L/2)); K = cKDTree(C); n = 0; new = []
    for j, i in enumerate(J):   # 한 길에서 차로 수가 토막마다 바뀌지 않게 둘레 250 m의 같은 길을 함께 본다
        e = E[i]; w = [v for v in K.query_ball_point(C[j], 250) if E[J[v]]["nm"] == e["nm"] and E[J[v]]["k"] == e["k"] and np.isfinite(sep[v]) and (d[v]*d[j]).sum() > .5] if e["nm"] else [j]
        u = float(np.nanmedian(sep[w])) if w and np.isfinite(sep[w]).any() else np.nan; u = min(u, sep[j]*1.25) if np.isfinite(sep[j]) else u; new.append(None)
        if not np.isfinite(u) or u > e["w"]-.5 or e["n"] < 2: continue
        most = max(1, int((u-.4)/2.75)); new[-1] = min(e["n"], most if e["n"] < 6 else min(max(int((u-1)/3.2), -(-e["n"]//2)), max(most, 2)))
    for i, v in zip(J, new):
        if v and v < E[i]["n"]: lw = [3.5, 3.4, 3.2, 3.1][E[i]["k"]]; E[i]["n"] = v; E[i]["w"] = v*lw+(1.6 if E[i]["k"] <= 1 else 1.0)+(1.6 if v == 1 else 0); n += 1
    log("양쪽을 합쳐 적힌 차로 수를 바로잡은 길", n)

def leash(E, XY):
    """03_roads는 비탈 한도를 맞추려고 언덕길의 노면을 들어 올려 두었다. 다리와 굴, 다른 길 위를 지나는 자리에서 이어지는 오르막만 남기고 나머지는 땅으로 돌려보낸다.
    땅에 붙은 큰길은 그 뒤에 언덕을 깎고 낮은 곳을 돋우며 지나간다 (level, grade)"""
    import scipy.sparse as sp; from scipy.sparse.csgraph import dijkstra
    J = [e for e in E if e["k"] <= 7 and len(e["x"]) > 1]; n = np.array([len(e["x"]) for e in J]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([np.asarray(e[k]) for e in J]); P = np.c_[cat("x"), cat("z")].astype(float); y = cat("y").astype(float); G = ground(P[:, 0], P[:, 1])+.05; br, tn = cat("br").astype(bool), cat("tun").astype(bool); K = np.repeat([e["k"] for e in J], n); id_ = np.repeat(np.arange(len(J)), n); up = np.isfinite(y); Y = np.where(up, y, G)
    nid = {}; un = np.arange(len(P))
    for q, e in enumerate(J):
        for v, p in ((e["a"], of[q]), (e["b"], of[q+1]-1)): un[p] = nid.setdefault(v, un[p])
    s = np.nonzero(id_[1:] == id_[:-1])[0]; l = np.maximum(np.hypot(*(P[s+1]-P[s]).T), .05); hot = up & ~br & ~tn & (Y > G+1.5); u = s[hot[s] | hot[s+1]]
    # 굴도 다리도 아닌데 다른 길 위를 넘는 자리도 까닭이 있는 자리다
    geo = shapely.linestrings(np.stack([P[s], P[s+1]], 1)); T = shapely.STRtree(geo); q = shapely.linestrings(np.stack([P[u], P[u+1]], 1)); a, b = T.query(q, predicate="intersects"); m = (id_[u[a]] != id_[s[b]]) & ~tn[s[b]] & (np.minimum(Y[u[a]], Y[u[a]+1])-np.maximum(Y[s[b]], Y[s[b]+1]) > 3.4); src = br & up; src[u[a[m]]] = src[u[a[m]]+1] = True
    GR = np.array([.045, .05, .06, .07, .09, .11, .16, .20])[K]*.9; w = l*np.maximum(GR[s], GR[s+1]); N = len(P); A = sp.coo_matrix((np.r_[w, w], (np.r_[un[s], un[s+1]], np.r_[un[s+1], un[s]])), shape=(N, N)).tocsr()
    def cone(v):   # 까닭이 있는 자리의 높이에서 비탈로 내려가는 원뿔
        q = np.full(N, -1e9); np.maximum.at(q, un[src], v[src]); i = np.nonzero(q > -1e8)[0]; top = q[i].max()+1; M = sp.bmat([[A, None], [sp.coo_matrix((top-q[i], (np.zeros(len(i), int), i)), shape=(1, N)), sp.csr_matrix((1, 1))]]).tocsr(); return top-dijkstra(M, directed=True, indices=N)[:N][un]
    c = np.minimum(cone(Y), G+cone(Y-G)); fl = up & ~br & ~tn & ~src & (Y > G+.25) & (Y > c+.25); new = np.where(fl, np.maximum(c, G), Y); gone = up & ~br & ~tn & ~src & (new < G+.3) & (Y > G-.6); y2 = np.where(gone, np.nan, np.where(fl, new, y)); kk = [int((gone & (K == k)).sum()) for k in range(8)]; L_ = np.zeros(N); L_[s] = l
    for q, e in enumerate(J): e["y"] = y2[of[q]:of[q+1]].astype("f4")
    log("까닭 없이 뜬 노면: 점", int(fl.sum()), "땅으로 %.1f km" % (L_[gone].sum()/1000), "낮춤 %.1f km" % (L_[fl & ~gone].sum()/1000), "급마다", kk, "1 m 넘게 떠 있던 %.1f km" % (L_[fl & (Y > G+1)].sum()/1000))

def trim_drives(E, XY):
    """건물 속으로 들어가는 진입로는 벽 앞에서 멈춘다"""
    I = [i for i, e in enumerate(E) if e["k"] == 7 and not e["tun"].any()]; L = np.array([shapely.linestrings(np.c_[E[i]["x"], E[i]["z"]]) for i in I], object); a, b = BT.query(L, predicate="intersects"); hit = defaultdict(list)
    for p, q in zip(a, b):
        if q >= NBG or not E[I[p]]["br"].any(): hit[p].append(q)   # 다리로 적힌 길은 이름난 건물 속으로 드는 것만 끊는다 (고속터미널의 버스 램프)
    drop = set(); new = []; n = 0
    for p, q in hit.items():
        e = E[I[p]]; g = L[p]; r = shapely.line_merge(g.difference(shapely.union_all(shapely.buffer(BG[q], .25, quad_segs=1)))); parts = [k for k in shapely.get_parts(r) if k.length > 5]
        if r.length > g.length-1.2: continue   # 모서리만 스친다: 건물을 다듬는다
        if r.length < 5: drop.add(I[p]); n += 1; continue   # 통째로 건물 속에 있다
        drop.add(I[p]); n += 1; c = cum(np.c_[e["x"], e["z"]]); y = np.where(np.isfinite(e["y"]), e["y"], ground(e["x"], e["z"]))
        for k in parts:
            xy = shapely.get_coordinates(k); s_ = shapely.line_locate_point(g, shapely.points(xy)); s_, xy = (s_, xy) if s_[-1] >= s_[0] else (s_[::-1], xy[::-1]); ids = []
            for t, old in ((s_[0], e["a"]), (s_[-1], e["b"])):
                if abs(t-(0 if old == e["a"] and t == s_[0] else c[-1])) < .05: ids.append(old)
                else: ids.append(len(XY)+len(EXTRA)); EXTRA.append(xy[0] if t == s_[0] else xy[-1])
            m = len(xy); up_ = np.interp(s_, c, np.isfinite(e["y"]).astype(float)) > .99; new.append({**e, "a": ids[0], "b": ids[1], "x": xy[:, 0].astype("f4"), "z": xy[:, 1].astype("f4"), "y": np.where(up_, np.interp(s_, c, y), np.nan).astype("f4"), "tun": np.zeros(m, bool), "br": np.zeros(m, bool)})
    log("건물에 막힌 진입로", n, "남긴 토막", len(new)); return [e for i, e in enumerate(E) if i not in drop]+new

def sever(E, XY):
    """고속화도로를 이음 없이 같은 높이로 가로지르는 작은 길은 길섶에서 끝낸다. 굴이나 다리로 지나는 길은 그대로 둔다"""
    A, B, I, J = [], [], [], []
    for i, e in enumerate(E):
        if e["k"] <= 7 and len(e["x"]) > 1: n = len(e["x"])-1; A.append(np.c_[e["x"][:-1], e["z"][:-1]]); B.append(np.c_[e["x"][1:], e["z"][1:]]); I.append(np.full(n, i)); J.append(np.arange(n))
    A, B, I, J = map(np.concatenate, (A, B, I, J)); g = shapely.linestrings(np.stack([A, B], 1).astype(float)); k = np.array([e["k"] for e in E]); lk = np.array([bool(e["link"]) for e in E]); big = np.nonzero((k[I] <= 1) & ~lk[I])[0]; low = np.nonzero(k[I] >= 4)[0]
    a, b = shapely.STRtree(g[low]).query(g[big], "crosses"); a, b = big[a], low[b]; cut = defaultdict(list); ht = lambda q: (lambda e, j: np.where(np.isfinite(e["y"][j:j+2]), e["y"][j:j+2], ground(e["x"][j:j+2], e["z"][j:j+2])+.05).mean())(E[I[q]], J[q])
    for p, q in zip(a, b):
        m, e = E[I[p]], E[I[q]]
        if {m["a"], m["b"]} & {e["a"], e["b"]} or e["tun"][J[q]:J[q]+2].any() or e["br"][J[q]:J[q]+2].any() or m["tun"][J[p]:J[p]+2].any() or m["br"][J[p]:J[p]+2].any() or abs(ht(p)-ht(q)) > 1.6: continue
        cut[I[q]].append(shapely.buffer(g[p], float(m["wv"][J[p]])/2+1.0, cap_style="flat")); u = B[p]-A[p]; v = B[q]-A[q]   # 비스듬히 지나면 더 길게 끊는다
        cut[I[q]].append(shapely.LineString([A[p]-u/np.hypot(*u)*25, B[p]+u/np.hypot(*u)*25]).buffer(float(m["wv"][J[p]])/2+1.0, cap_style="flat"))
    new = []; cnt = 0
    for i, G_ in cut.items():
        e = E[i]; l = shapely.linestrings(np.c_[e["x"], e["z"]].astype(float)); c = cum(np.c_[e["x"], e["z"]]); y = np.where(np.isfinite(e["y"]), e["y"], ground(e["x"], e["z"])+.05); cnt += 1
        for part in shapely.get_parts(shapely.line_merge(l.difference(shapely.union_all(G_)))):
            if part.length < 6: continue
            xy = shapely.get_coordinates(part); s_ = shapely.line_locate_point(l, shapely.points(xy)); s_, xy = (s_, xy) if s_[-1] >= s_[0] else (s_[::-1], xy[::-1]); ids = []
            for t, end, old, w in ((s_[0], 0., e["a"], xy[0]), (s_[-1], c[-1], e["b"], xy[-1])):
                if abs(t-end) < .05: ids.append(old)
                else: ids.append(len(XY)+len(EXTRA)); EXTRA.append(w)
            f = lambda v: np.interp(s_, c, np.asarray(v, float)); new.append({**e, "a": ids[0], "b": ids[1], "x": xy[:, 0].astype("f4"), "z": xy[:, 1].astype("f4"), "y": np.where(f(np.isfinite(e["y"])) > .99, f(y), np.nan).astype("f4"), "wv": f(e["wv"]).astype("f4"), "tun": f(e["tun"]) > .5, "br": f(e["br"]) > .5})
    log("고속화도로 앞에서 끝낸 작은 길", cnt, "남긴 토막", len(new)); return [e for i, e in enumerate(E) if i not in cut]+new

def chains(E):
    """곧게 이어지는 간선끼리 묶는다: 한 줄은 하나의 매끈한 곡선이 된다"""
    inc = defaultdict(list); od = {}
    for i, e in enumerate(E):
        if e["k"] > 7: continue
        p = np.c_[e["x"], e["z"]].astype(float); c = cum(p); r = min(9.0, c[-1])
        for q, n in ((0, e["a"]), (1, e["b"])):
            v = np.array([np.interp(r if q == 0 else c[-1]-r, c, p[:, u]) for u in (0, 1)])-p[-q]; od[i, q] = v/max(np.hypot(*v), 1e-6); inc[n].append((i, q))
    mate = {}
    for n, L in inc.items():
        if len(L) == 1: continue
        C = []
        for a in range(len(L)):
            for b in range(a):
                (i, p), (j, q) = L[a], L[b]
                if i == j: continue
                e, f = E[i], E[j]; bend = np.degrees(np.arccos(np.clip(-od[i, p]@od[j, q], -1, 1)))
                if len(L) == 2: ok = bend < 115
                else: ok = bend < 38 and (e["k"] <= 5) == (f["k"] <= 5) and abs(e["k"]-f["k"]) <= 1 and e["link"] == f["link"] and not (e["ow"] and f["ow"] and p == q)
                if ok: C.append((bend+8*(e["k"] != f["k"])+6*(e["nm"] != f["nm"])+10*(e["ow"] != f["ow"]), L[a], L[b]))
        used = set()
        for _, a, b in sorted(C, key=lambda c: c[0]):
            if a in used or b in used: continue
            used |= {a, b}; mate[a] = b; mate[b] = a
    seen = set(); out = []
    for i, e in enumerate(E):
        if e["k"] > 7 or i in seen: continue
        cur = (i, 0); guard = {i}
        while (m := mate.get(cur)) and m[0] not in guard: guard.add(m[0]); cur = (m[0], 1-m[1])
        ch = []; j, q = cur; start = j
        while True:
            ch.append((j, q == 0)); seen.add(j); m = mate.get((j, 1-q))
            if not m or m[0] in seen: break
            j, q = m
        out.append(ch)
    return out, inc

def curve(ch):
    """한 줄의 점들을 이어 붙이고 모퉁이마다 접선 원호를 넣는다"""
    X, Y, T, B, br, own = [], [], [], [], [0], []
    for i, f in ch:
        e = E[i]; o = slice(None) if f else slice(None, None, -1); p = np.c_[e["x"], e["z"]].astype(float)[o]; s = 0 if not X else 1
        X.append(p[s:]); Y.append(e["y"][o][s:]); T.append(e["tun"][o][s:]); B.append(e["br"][o][s:]); br.append(br[-1]+len(p)-1); own += [i]*(len(p)-1)
    P = np.concatenate(X); y = np.concatenate(Y).astype(float); tu = np.concatenate(T); bg = np.concatenate(B); s = cum(P); own = np.array(own); keep = np.r_[True, np.diff(s) > .02]; keep[-1] = True
    k = min(E[i]["k"] for i, _ in ch); calm = QUIET.query(shapely.linestrings(P), predicate="intersects").size > 0
    tol = .10 if calm else .25 if k >= 6 else .35
    c = shapely.get_coordinates(shapely.simplify(shapely.linestrings(P[keep]), tol, preserve_topology=False)); so = np.empty(len(c)); m = 0; idx = np.nonzero(keep)[0]
    for q in range(len(c)):   # 남은 꼭짓점의 원래 자리
        while m < len(idx)-1 and (P[idx[m], 0] != c[q, 0] or P[idx[m], 1] != c[q, 1]): m += 1
        so[q] = s[idx[m]]
    so[-1] = s[-1]; F = [c[:1]]; S = [so[:1]]
    if len(c) > 2:
        d = np.diff(c, axis=0); L = np.hypot(*d.T); d /= np.maximum(L, 1e-9)[:, None]; th = np.abs(np.arctan2(d[:-1, 0]*d[1:, 1]-d[:-1, 1]*d[1:, 0], (d[:-1]*d[1:]).sum(1)))
        kk = np.array([E[own[min(np.searchsorted(s, v), len(own)-1)]]["k"] for v in so[1:-1]]); D_ = np.array(DEV)[kk]*(.2 if calm else 1); R_ = np.array(RAD)[kk]
        t = np.minimum(np.minimum(.5*L[:-1], .5*L[1:]), np.minimum(R_*np.tan(np.minimum(th, 3.0)/2), D_/np.tan(np.maximum(th, .01)/4)))
        for q in range(len(th)):
            if th[q] < .012: F.append(c[q+1:q+2]); S.append(so[q+1:q+2]); continue
            n = int(np.ceil(th[q]/.10))+1; u = np.linspace(0, 1, n+1)[:, None]; a, m_, b = c[q+1]-d[q]*t[q], c[q+1], c[q+1]+d[q+1]*t[q]
            # 원호에 가까운 유리 이차곡선
            w = np.cos(th[q]/2); den = (1-u)**2+2*w*u*(1-u)+u**2; F.append(((1-u)**2*a+2*w*u*(1-u)*m_+u**2*b)/den); r0, r1 = (so[q+1]-so[q])/max(L[q], 1e-9), (so[q+2]-so[q+1])/max(L[q+1], 1e-9); S.append(np.where(u[:, 0] < .5, so[q+1]-(1-2*u[:, 0])*t[q]*r0, so[q+1]+(2*u[:, 0]-1)*t[q]*r1))
    F.append(c[-1:]); S.append(so[-1:]); F = np.concatenate(F); S = np.concatenate(S); g = cum(F); ok = np.r_[True, np.diff(g) > .04]; ok[-1] = True
    if ok.sum() > 2 and g[-1]-g[ok][-2] < .04: ok[np.nonzero(ok)[0][-2]] = False
    F, S = F[ok], np.maximum.accumulate(S[ok]); g = cum(F); n = max(int(np.ceil(g[-1]/US)), 2); u = np.linspace(0, g[-1], n+1); q = np.c_[np.interp(u, g, F[:, 0]), np.interp(u, g, F[:, 1])]; su = np.interp(u, g, S)
    d = np.gradient(q, axis=0); d /= np.maximum(np.hypot(*d.T), 1e-9)[:, None]; nr = np.c_[-d[:, 1], d[:, 0]]
    e_ = own[np.clip(np.searchsorted(s, su, side="right")-1, 0, len(own)-1)]; yo = np.where(np.isfinite(y), y, ground(P[:, 0], P[:, 1])); ex = np.interp(su, s, np.isfinite(y).astype(float)) > 0; zg = ground(q[:, 0], q[:, 1])
    z = np.where(ex, np.interp(su, s, yo), zg); tn = np.interp(su, s, tu.astype(float)) > .5; gb = np.interp(s[br], S, g)
    return dict(F=F, g=g, u=u, q=q, nr=nr, z=z, ex=ex, tn=tn, bg=np.interp(su, s, bg.astype(float)) > .5, e=e_, gb=gb, su=su, calm=calm)

def rays(lo_hi):
    lo, hi = lo_hi; Q, N, K, Hh, Z, G, C, D, LK = (v[lo:hi] for v in (UQ, UN, UK, UH, UZ, UG, UC, UD, UL)); n = hi-lo; out = np.full((n, 6), 99.0)   # 왼쪽·오른쪽 건물까지, 왼쪽·오른쪽 길까지, 왼쪽·오른쪽 랜드마크까지
    free = ~UT[lo:hi] & (Z-G < 4.0)
    for side, sg in ((0, -1), (1, 1)):
        m = np.nonzero(free & (PASS == 1))[0]; r = shapely.linestrings(np.stack([Q[m], Q[m]+N[m]*sg*(Hh[m]+4.5)[:, None]], 1)); a, b = BT.query(r, predicate="intersects"); p = shapely.points(Q[m][a])
        inn = shapely.contains(BG[b], p) if len(b) else np.zeros(0, bool); a, b, p = a[~inn], b[~inn], p[~inn]; d = shapely.distance(p, shapely.intersection(r[a], BG[b])); np.minimum.at(out[:, side], m[a], d); l_ = b >= NBG; np.minimum.at(out[:, 4+side], m[a][l_], d[l_])
        m = np.nonzero(LK & (K <= 5) if PASS == 2 else ~LK)[0]; r = shapely.linestrings(np.stack([Q[m]-N[m]*sg*.01, Q[m]+N[m]*sg*(Hh[m]+16)[:, None]], 1)); a, b = NT.query(r, predicate="intersects"); a = m[a]; j = NS[b]
        cs = np.abs((D[a]*UD[j]).sum(1)); same = (C[a] == UC[j]) & (np.abs(US*(a+lo-j)) < 90); ok = (cs > .93) & (np.abs(Z[a]-UZ[j]) < 4.6) & ~same; a, j = a[ok], j[ok]
        d = np.abs(((UQ[j]-Q[a])*UN[j]).sum(1))/np.maximum(np.abs((N[a]*UN[j]).sum(1)), .5); like = (np.abs(K[a]-UK[j]) <= 1) & (K[a] <= 5) & (UK[j] <= 5)
        v = np.where(LK[a], np.where(d > .35*UH[j], d-UH[j]-.15, 99.0), np.where(like, d*Hh[a]/(Hh[a]+UH[j])-.10, np.where(K[a] > UK[j], d-UH[j]-.2, 99.0))); np.minimum.at(out[:, 2+side], a, np.maximum(v, 0))   # 진출입로는 본선 바깥으로 비킨다
    return out

def cone(h, s, rate, stops):
    out = h.copy()
    for a, b in zip([0]+stops, stops+[len(h)]):
        if b-a > 1: v, t = h[a:b], s[a:b]*rate; out[a:b] = np.maximum(np.maximum.accumulate(v+t)-t, np.maximum.accumulate((v-t)[::-1])[::-1]+t)
    return out

def settle(ci):
    """폭과 옆으로 비킬 거리, 높이를 정해 매끈한 선 위에 얹는다"""
    ch, c = CH[ci], CV[ci]; lo, hi = OFF[ci], OFF[ci+1]; r = RY[lo:hi]; u = c["u"]; h0 = UH[lo:hi]; k = UK[lo:hi]; nl = np.array([E[i]["n"] for i in c["e"]])
    mg = np.where(k >= 6, .35, .9); L, R = np.minimum(r[:, 0]-mg, r[:, 2]), np.minimum(r[:, 1]-mg, r[:, 3]); tot = L+R; hm = np.where(k <= 5, nl*2.75/2+.3, 1.45); hm = np.minimum(hm, h0)
    h = np.minimum(h0, np.maximum(np.minimum(L, R), .9*h0)); h = np.maximum(np.minimum(h, tot/2), hm); a, b = h-L, R-h; s0 = c.get("s0", 0.); al, bl = h-r[:, 4]+1.1, r[:, 5]-1.1-h; mid_ = (R-L)/2; mid_ = np.where((bl < mid_) & (al < bl), bl, np.where((al > mid_) & (al < bl), al, mid_)); sh = s0+np.where(a <= b, np.clip(0, a, b), mid_);   # 자리가 모자라면 랜드마크 쪽에서 비킨다 (다른 건물은 04에서 길만큼 깎인다)
    lim = .5 if c["calm"] else np.minimum(h0, 6.5); sh = np.clip(sh, -lim, lim); wl_ = np.clip(s0+np.where(a <= b, a, mid_), -lim, lim); wh_ = np.clip(s0+np.where(a <= b, b, mid_), -lim, lim)
    sg = 1.1 if k.min() >= 6 else 1.8; ra = nd.gaussian_filter1d(nd.minimum_filter1d(h/h0, 3, mode="nearest"), sg, mode="nearest"); h = np.maximum(h0*ra, hm); raw = sh; sh = nd.gaussian_filter1d(sh, sg*1.2, mode="nearest")
    if len(sh) > 3 and (np.maximum(wl_-sh, sh-wh_) > .15).any():   # 고르게 다듬다가 모퉁이 탑처럼 짧게 튀어나온 것에 다시 닿으면, 닿지 않는 범위 안에서만 다듬는다
        d1, d2 = nd.maximum_filter1d(wl_, 3, mode="nearest"), nd.minimum_filter1d(wh_, 3, mode="nearest"); md = (d1+d2)/2; d1, d2 = np.where(d1 > d2, md, d1), np.where(d1 > d2, md, d2)
        for _ in range(14): sh = np.clip(nd.gaussian_filter1d(sh, sg*1.2, mode="nearest"), d1, d2)
        sh = nd.gaussian_filter1d(sh, .8, mode="nearest")
    if len(sh) > 3 and (r[:, 4:] < 99).any():   # 랜드마크는 반드시 비킨다: 앞뒤로 서서히 휘어 돌아간다
        up_ = -cone(-np.where(r[:, 5] < 99, s0+bl, 99.), u, .16, []); lo_ = cone(np.where(r[:, 4] < 99, s0+al, -99.), u, .16, []); md = (lo_+up_)/2
        if (np.maximum(lo_-sh, sh-up_) > .05).any(): sh = nd.gaussian_filter1d(np.clip(sh, np.minimum(lo_, md), np.maximum(up_, md)) if (lo_ > up_).any() else np.clip(sh, lo_, up_), sg, mode="nearest"); sh = np.clip(sh, s0-9, s0+9)
    # 폭이 바뀌는 자리는 서서히: 큰길이 갈리는 교차로에서는 끊는다
    stops = [int(np.searchsorted(u, g)) for g, n in zip(c["gb"][1:-1], INNER[ci]) if n in CROSS] if k.min() <= 5 else []
    pv = cone(h, u, .06 if k.min() <= 3 else .09 if k.min() <= 5 else .22, sorted({q for q in stops if 0 < q < len(u)})); pv = np.minimum(pv, np.maximum(h, np.minimum(np.minimum(r[:, 0], r[:, 2]+.3)+sh-s0, np.minimum(r[:, 1], r[:, 3]+.3)-sh+s0)-.3)); pv = np.minimum(pv, nd.gaussian_filter1d(nd.minimum_filter1d(pv, 3, mode="nearest"), 1.4, mode="nearest")) if len(pv) > 4 and k.min() <= 5 and not stops else pv
    # 오르내림: 다리와 비탈이 닿는 곳을 둥글게
    z, ex, g = c["z"], c["ex"], ground(*(c["q"]+c["nr"]*sh[:, None]).T); z = np.where(ex, z, g); st = u[1]-u[0]; zs = z.copy(); ne = ex.copy()
    if ex.any():
        s_ = ZS[int(k.min())]/st; near = nd.binary_dilation(ex, iterations=int(np.ceil(3*s_))); zs = np.where(near, nd.gaussian_filter1d(z, s_, mode="nearest"), z); e0 = np.minimum(u, u[-1]-u)/12.0; w = np.clip(e0, 0, 1); zs = z*(1-w)+zs*w
        zs = np.where(c["tn"], zs, np.maximum(zs, g)); ne = near & (c["tn"] | c["bg"] | (zs-g > .06)); ne = nd.binary_closing(ne, iterations=2) | ne
    return h, sh, pv, zs, ne

def lay(ci):
    """끝을 마디에 맞추고 간선으로 다시 나눈다"""
    ch, c = CH[ci], CV[ci]; h, sh, pv, zs, ne = ST[ci]; F, g, u = c["F"], c["g"], c["u"]; G_ = g[-1]
    gb = c["gb"]; t = np.unique(np.round(np.r_[g, gb, np.arange(0, G_, 8.0)], 3)); hold = np.isin(t, np.round(np.r_[gb, g], 3)); w = [0]
    for q in range(1, len(t)):   # 너무 붙은 점은 뺀다 (마디는 지킨다)
        if t[q]-t[w[-1]] < .45 and q < len(t)-1 and not np.abs(gb-t[q]).min() < .002: continue
        if t[q]-t[w[-1]] < .45 and not np.abs(gb-t[w[-1]]).min() < .002: w[-1] = q; continue
        w.append(q)
    t = t[w]; P = np.c_[np.interp(t, g, F[:, 0]), np.interp(t, g, F[:, 1])]; N_ = np.c_[np.interp(t, u, c["nr"][:, 0]), np.interp(t, u, c["nr"][:, 1])]; P = P+N_*np.interp(t, u, sh)[:, None]; z = np.interp(t, u, zs); x = np.interp(t, u, ne.astype(float)) > .01; wv = 2*np.interp(t, u, pv)
    f = min(14.0, G_*.5)
    for end, n in ((0, NODE[ci][0]), (1, NODE[ci][1])):
        if n in NP:
            q = np.clip(1-(t if end == 0 else G_-t)/f, 0, 1)**2*(3-2*np.clip(1-(t if end == 0 else G_-t)/f, 0, 1)); P = P+q[:, None]*(NP[n][0]-XY[n]); dz = NP[n][1]-(z[-end]); y0 = x[-end] or NP[n][2]
            if y0 and abs(dz) > .01: z = z+q*dz; x = x | (q > 0) & (np.abs(q*dz) > .04) | (np.arange(len(t)) == (0 if end == 0 else len(t)-1))
    tn = np.interp(t, u, c["tn"].astype(float)) > .5; bg = np.interp(t, u, c["bg"].astype(float)) > .5; out = []
    for q, (i, fw) in enumerate(ch):
        a, b = np.abs(t-gb[q]).argmin(), np.abs(t-gb[q+1]).argmin()
        if b <= a: b = min(a+1, len(t)-1); a = b-1
        s = np.arange(a, b+1); s = s if fw else s[::-1]; e = E[i]; mid = h[(u >= gb[q]) & (u <= gb[q+1])]; wn = 2*float(np.percentile(mid, 90)) if len(mid) else e["w"]
        v = dict(x=P[s, 0], z=P[s, 1], y=np.where(x[s], z[s], np.nan), wv=wv[s], tun=tn[s], br=bg[s]); out.append((i, wn, v))
    return out
def thin(v, big=False):
    """곧고 고른 곳의 점을 솎는다. 큰길(big)은 언덕마루와 골이 꺾여 보이지 않게 높이를 더 촘촘히 남긴다"""
    n = len(v["x"]); keep = np.ones(n, bool)
    A = np.c_[v["x"]/.05, v["z"]/.05, np.nan_to_num(v["y"], nan=-1e3)/(.012 if big else .03), v["wv"]/.10, v["tun"]*100., v["br"]*100.]; P = np.c_[v["x"], v["z"]]
    for _ in range(4):
        i = np.nonzero(keep)[0]
        if len(i) < 3: break
        m = np.arange(1, len(i)-1, 2); a, b, c = i[m-1], i[m], i[m+1]; la, lb = np.hypot(*(P[b]-P[a]).T), np.hypot(*(P[c]-P[b]).T); t = (la/np.maximum(la+lb, 1e-6))[:, None]; err = np.abs(A[b]-(A[a]*(1-t)+A[c]*t)).max(1); drop = (err < 1) & (la+lb < (26 if big else 44))
        if not drop.any(): break
        keep[b[drop]] = False
    return keep

MT = []
def bites(x, z, w):
    """길이 이름난 건물을 침범한 넓이"""
    if not MT:
        M = json.load(open("/home/user/seoul-open-world/assets/world/monuments.json")); M = M if isinstance(M, list) else M["monuments"]; g = np.array([shapely.make_valid(shapely.polygons(b[0])) for m in M for b in m.get("blocks", []) if len(b[0]) > 2 and b[1] < 4], object); MT.extend([g, shapely.STRtree(g)])
    p = np.c_[x, z].astype(float); q = shapely.linestrings(p); k = MT[1].query(q.buffer(float(np.max(w))/2, cap_style="flat"))
    return sum(q.buffer(float(np.max(w))/2, cap_style="flat").intersection(MT[0][i]).area for i in k)

def apart(E, least=.5):
    """높이가 다른 채로 나란히 붙어 겹친 두 길(고가와 옆길, 진입 램프와 본선)은 급이 낮은 쪽을 옆으로 비킨다"""
    I = [i for i, e in enumerate(E) if e["k"] <= 7 and len(e["x"]) > 1]; n = np.array([len(E[i]["x"]) for i in I]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([E[i][k] for i in I]); rep = lambda f: np.repeat(np.array([f(E[i]) for i in I]), n)
    for it in range(2):
        P = np.c_[cat("x"), cat("z")].astype(float); y = cat("y").astype(float); hw = cat("wv")/2.; ug = rep(lambda e: bool(e.get("ug"))); tn = cat("tun").astype(bool) & ~ug; id_ = np.repeat(np.arange(len(I)), n); G = ground(P[:, 0], P[:, 1])+.05; up = np.isfinite(y); Y = np.where(up, y, G); rk = (rep(lambda e: e["k"])*2+rep(lambda e: int(bool(e["link"])))*3)*1_000_000+id_
        s = np.nonzero(id_[1:] == id_[:-1])[0]; l = np.maximum(np.hypot(*(P[s+1]-P[s]).T), .05); D = (P[s+1]-P[s])/l[:, None]; T_ = np.zeros_like(P); np.add.at(T_, s, D); np.add.at(T_, s+1, D); T_ /= np.maximum(np.hypot(*T_.T), 1e-6)[:, None]
        u = up[s] | up[s+1]; TA, TB = (shapely.STRtree(shapely.linestrings(np.stack([P[q], P[q+1]], 1))) for q in (s, s[u])); iu, ig = np.nonzero(up)[0], np.nonzero(~up)[0]
        a, b = TA.query(shapely.points(P[iu]), "dwithin", distance=hw[iu]+13); a2, b2 = TB.query(shapely.points(P[ig]), "dwithin", distance=hw[ig]+13); a, b = np.r_[iu[a], ig[a2]], np.r_[b, np.nonzero(u)[0][b2]]; j = s[b]; m = (id_[a] != id_[j]) & (rk[a] > rk[j]); a, b, j = a[m], b[m], j[m]
        r = ((P[a]-P[j])*D[b]).sum(1)/l[b]; m = (r >= -.02) & (r <= 1.02); a, b, j, t = a[m], b[m], j[m], np.clip(r[m], 0, 1); F = P[j]+(P[j+1]-P[j])*t[:, None]; v = P[a]-F; d = np.hypot(*v.T); lap = hw[a]+hw[j]*(1-t)+hw[j+1]*t-d; dy = np.abs(Y[j]*(1-t)+Y[j+1]*t-Y[a]); cs = np.abs((T_[a]*D[b]).sum(1))
        m = (lap > -.25) & (lap < np.where(dy > 1.6, 9.5, 5.)) & (dy > least) & (dy < np.where(ug[a] | ug[j], 8., 4.7)) & (cs > .9) & (tn[a] == tn[j]); a, b, v, d, lap = a[m], b[m], v[m], d[m], lap[m]; N_ = np.c_[-T_[a][:, 1], T_[a][:, 0]]; sg = np.sign((v*N_).sum(1)); sg[sg == 0] = 1; want = sg*(lap+.35); W_ = np.zeros(len(P)); o = np.argsort(np.abs(want)); W_[a[o]] = want[o]; mv = 0
        for q in np.unique(id_[a]):
            e = E[I[q]]; w = W_[of[q]:of[q+1]]; c = cum(np.c_[e["x"], e["z"]]); L = c[-1]
            if L < 12: continue
            g = np.linspace(0, L, max(int(L/2), 6)+1); z = np.interp(g, c, w); k = max(3, int(round(10/(g[1]-g[0])))); hi, lo = nd.maximum_filter1d(np.maximum(z, 0), k), nd.minimum_filter1d(np.minimum(z, 0), k); z = np.where(hi > -lo, hi, lo); z = nd.gaussian_filter1d(z, 6/(g[1]-g[0]), mode="nearest"); f = min(16., L*.45); tp = np.clip(np.minimum(g, L-g)/f, 0, 1); z = np.clip(z, -7, 7)*tp*tp*(3-2*tp); h = np.interp(c, g, z); t_ = T_[of[q]:of[q+1]]
            for f_ in (1., .6, .3, 0.):   # 이름난 건물 쪽으로는 비키지 않는다
                x_, z_ = (e["x"]-t_[:, 1]*h*f_).astype("f4"), (e["z"]+t_[:, 0]*h*f_).astype("f4")
                if f_ == 0. or bites(x_, z_, e["wv"]) <= bites(e["x"], e["z"], e["wv"])+.5: break
            e["x"], e["z"] = x_, z_; mv += f_ > 0
        log("높이가 다른 나란한 길 비키기", len(np.unique(a)), "간선", mv)

def squeeze(E):
    """그래도 높이가 다른 채 겹쳐 남은 나란한 두 길은 겹친 만큼 서로 폭을 줄여 가장자리에서 갈라지게 한다 (차로마다 2.6 m는 지킨다)"""
    I = [i for i, e in enumerate(E) if e["k"] <= 7 and len(e["x"]) > 1]; n = np.array([len(E[i]["x"]) for i in I]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([E[i][k] for i in I]); rep = lambda f: np.repeat(np.array([f(E[i]) for i in I]), n)
    P = np.c_[cat("x"), cat("z")].astype(float); y = cat("y").astype(float); hw = cat("wv")/2.; ug = rep(lambda e: bool(e.get("ug"))); tn = cat("tun").astype(bool) & ~ug; id_ = np.repeat(np.arange(len(I)), n); G = ground(P[:, 0], P[:, 1])+.05; up = np.isfinite(y); Y = np.where(up, y, G); low = np.minimum(np.maximum(rep(lambda e: e["n"])*1.3, rep(lambda e: 1.5 if e["k"] >= 6 else 1.9 if e["link"] and e["n"] <= 1 else 2.6)), hw); h0 = hw.copy()
    s = np.nonzero(id_[1:] == id_[:-1])[0]; l = np.maximum(np.hypot(*(P[s+1]-P[s]).T), .05); D = (P[s+1]-P[s])/l[:, None]; T_ = np.zeros_like(P); np.add.at(T_, s, D); np.add.at(T_, s+1, D); T_ /= np.maximum(np.hypot(*T_.T), 1e-6)[:, None]; T = shapely.STRtree(shapely.linestrings(np.stack([P[s], P[s+1]], 1)))
    out = []
    for lo in range(0, len(P), 250000):   # 한꺼번에 물으면 짝이 억 개를 넘어 메모리가 모자란다
        a, b = T.query(shapely.points(P[lo:lo+250000]), "dwithin", distance=hw[lo:lo+250000]+13); a += lo; j = s[b]; m = (id_[a] != id_[j]) & (up[a] | up[j] | up[j+1]); a, b, j = a[m], b[m], j[m]; r = ((P[a]-P[j])*D[b]).sum(1)/l[b]; m = (r >= -.02) & (r <= 1.02); a, b, j, t = a[m], b[m], j[m], np.clip(r[m], 0, 1); F = P[j]+(P[j+1]-P[j])*t[:, None]; d = np.hypot(*(P[a]-F).T); dy = np.abs(Y[j]*(1-t)+Y[j+1]*t-Y[a]); cs = np.abs((T_[a]*D[b]).sum(1)); m = (dy > .22) & (dy < np.where(ug[a] | ug[j], 8., 4.7)) & (cs > .93) & (tn[a] == tn[j]) & (hw[a]+hw[j]*(1-t)+hw[j+1]*t-d > .05); out.append((a[m], j[m], t[m], d[m]))
    a, j, t, d = (np.concatenate(q) for q in zip(*out))
    for _ in range(3):
        lap = hw[a]+hw[j]*(1-t)+hw[j+1]*t-d+.1; cut = np.zeros(len(P)); ra, rj = hw[a]-low[a], np.minimum(hw[j]-low[j], hw[j+1]-low[j+1]); w = np.clip(lap, 0, None)*ra/np.maximum(ra+rj, 1e-6); np.maximum.at(cut, a, w); hw = np.maximum(hw-cut, low)
    lap = hw[a]+hw[j]*(1-t)+hw[j+1]*t-d; mv = 0
    for q in np.unique(id_[hw < h0-.02]):
        e = E[I[q]]; c = cum(np.c_[e["x"], e["z"]]); f = (hw/h0)[of[q]:of[q+1]]; g = np.linspace(0, c[-1], max(int(c[-1]/2), 2)+1); z = np.interp(g, c, f); st = g[1]-g[0]; z = nd.gaussian_filter1d(nd.minimum_filter1d(z, 2*int(np.ceil(6/st))+1, mode="nearest"), 5/st, mode="nearest"); e["wv"] = (e["wv"]*np.interp(c, g, z)).astype("f4"); mv += 1
    log("높이가 다른 채 겹친 자리", len(a), "간선", mv, "남은 겹침 0.5 m 넘게", int((lap > .5).sum()))

def dense(E):
    """다른 길과 겹치기 시작하는 토막은 잘게 나눈다: 길 가장자리에서 높이가 꺾일 수 있어야 한다"""
    I = [i for i, e in enumerate(E) if e["k"] <= 7 and len(e["x"]) > 1]; n = np.array([len(E[i]["x"]) for i in I]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([E[i][k] for i in I]); P = np.c_[cat("x"), cat("z")].astype(float); hw = cat("wv")/2.; up = np.isfinite(cat("y")); id_ = np.repeat(np.arange(len(I)), n); s = np.nonzero(id_[1:] == id_[:-1])[0]; u = up[s] | up[s+1]
    geo = shapely.linestrings(np.stack([P[s], P[s+1]], 1)); L = shapely.length(geo); hs = np.maximum(hw[s], hw[s+1]); T = shapely.STRtree(geo); a, b = T.query(geo, "dwithin", distance=hs+13); m = (id_[s[a]] != id_[s[b]]) & (u[a] | u[b]); a, b = a[m], b[m]; m = shapely.distance(geo[a], geo[b]) < hs[a]+hs[b]; hot = np.zeros(len(s), bool); hot[a[m]] = True; hot &= L > 3.2; step = np.full(len(s), 2.5); fine = np.array([E[i]["k"] <= 3 for i in I])[id_[s]] & (u | CUT) & (L > 9.5) & ~hot; step[fine] = 8.; hot |= fine; cut = defaultdict(list)
    for q in np.nonzero(hot)[0]: cut[id_[s[q]]].append((s[q]-of[id_[s[q]]], step[q]))
    for q, js in cut.items():
        e = E[I[q]]; c = cum(np.c_[e["x"], e["z"]]); t = np.unique(np.r_[c, np.concatenate([np.linspace(c[j], c[j+1], int(np.ceil((c[j+1]-c[j])/g_))+1)[1:-1] for j, g_ in js])]); j = np.clip(np.searchsorted(c, t, "right")-1, 0, len(c)-2); f = np.clip((t-c[j])/np.maximum(c[j+1]-c[j], 1e-6), 0, 1); g = lambda v: v[j]*(1-f)+v[j+1]*f
        x, z, y = g(e["x"].astype(float)), g(e["z"].astype(float)), e["y"].astype(float); G = ground(x, z)+.05; w = np.where(np.isfinite(y), y, ground(e["x"], e["z"])+.05); yy = np.where(np.isfinite(y[j]) & np.isfinite(y[j+1]) | (f < 1e-9) & np.isfinite(y[j]) | (f > 1-1e-9) & np.isfinite(y[j+1]), g(w), np.where(np.isfinite(y[j]) | np.isfinite(y[j+1]), G+(w[j]-ground(e["x"], e["z"])[j]-.05)*(1-f)+(w[j+1]-ground(e["x"], e["z"])[j+1]-.05)*f, np.nan)); near = np.where(f < .5, j, j+1)
        e.update(x=x.astype("f4"), z=z.astype("f4"), y=yy.astype("f4"), wv=g(e["wv"].astype(float)).astype("f4"), tun=np.asarray(e["tun"])[near], br=np.asarray(e["br"])[near])
    log("겹치는 토막 나누기", int(hot.sum()), "점", len(P), "→", sum(len(E[i]["x"]) for i in I))

# 위아래로 지나는지 눈으로 보고 정한 자리: (x, z, 반지름, 이름, 그 길이 위면 1 아래면 -1)
SPOT = [(13375, 4340, 26, "양재대로", -1), (2790, 1312, 42, "노들로", 1)]
def blend(p, dir_, name, reach, on):
    """맞은편 차도 사이의 높이 차는 길을 따라 천천히 바뀐다: 고른 자리(on)의 값을 같은 길 앞뒤 reach m 안에서 고르게 편다"""
    from scipy.sparse import csr_matrix
    k = np.nonzero(on)[0]
    if not len(k): return lambda v: v
    q = cKDTree(p[k]).query_pairs(float(reach[k].max())*1.6, output_type="ndarray"); u, v = q[:, 0], q[:, 1]; m = (name[k[u]] == name[k[v]]) & ((dir_[k[u]]*dir_[k[v]]).sum(1) > .8); u, v = u[m], v[m]; d = np.hypot(*(p[k[u]]-p[k[v]]).T)
    side = np.abs((p[k[u]]-p[k[v]])[:, 0]*-dir_[k[u], 1]+(p[k[u]]-p[k[v]])[:, 1]*dir_[k[u], 0]); m = side < 6+d*.35; u, v, d = u[m], v[m], d[m]; w = np.exp(-(d/(reach[k[u]]*.62))**2)
    A = csr_matrix((np.r_[w, w, np.ones(len(k))], (np.r_[u, v, np.arange(len(k))], np.r_[v, u, np.arange(len(k))])), (len(k), len(k))); t = np.asarray(A.sum(1)).ravel()
    def f(c): c = c.copy(); c[k] = A@c[k]/t; return c
    return f
CAMBER = np.array([.060, .070, .090, .110, .160, .180, .300, .350])   # roads.rs의 CAMBER와 같다
def couple(ea, ej, F, da, db, slant, join, dy, bra, brj, owa, owj, na, nj):
    """짝을 이룬 상·하행은 함께 넘거나 함께 밑으로 지난다. 하나는 위로, 하나는 밑으로 지나면 그 사이가 벼랑 같은 비탈이 된다.
    쌍마다 (위아래로 꼭 벌릴지, 앞의 길이 위인지)를 돌려준다"""
    n = len(ea); up_ = dy < 0; force = np.zeros(n, bool); gr = defaultdict(list)
    for r in np.nonzero(slant & ~join)[0]:
        if owj[r]: gr[int(ea[r]), int(nj[r])].append((r, 1, db[r]*0+da[r]))   # 넘는 길, 짝의 이름
        if owa[r]: gr[int(ej[r]), int(na[r])].append((r, -1, db[r]))
    k = 0
    for L_ in gr.values():
        if len(L_) < 2: continue
        for x in range(len(L_)):
            for y in range(x+1, len(L_)):
                (p, sp, tp), (q, sq, tq) = L_[x], L_[y]
                if np.hypot(*(F[p]-F[q])) > 75 or tp@tq > -.75 or max(abs(dy[p]), abs(dy[q])) < 2.5: continue
                # 넘는 길이 위라고 말하는 힘: 벌어진 높이와, 어느 쪽이 다리로 적혔는지
                w = sum((np.clip(-dy[r]*s_, -6, 6)+(3. if (bra if s_ > 0 else brj)[r] else 0)-(3. if (brj if s_ > 0 else bra)[r] else 0)) for r, s_ in ((p, sp), (q, sq))); top = w > 0
                for r, s_ in ((p, sp), (q, sq)): k += up_[r] != (top if s_ > 0 else not top); force[r] = True; up_[r] = top if s_ > 0 else not top
    if k: log("상·하행의 위아래를 맞춘 곳", k)
    return force, up_

def holds(I, of, c_, on, P, tn, Lo, Hi, free):
    """철길 밑으로 지나는 지하차도와 철길 위로 지나는 고가의 높이 한도(under.dip이 적은 것)를 변수에 옮긴다. 한도의 세기를 돌려준다"""
    WL = np.full(len(Lo), 60.); LIVE = globals()["LIMS"]
    for q, i in enumerate(I):
        for x, z, lo, hi in LIVE.get(i, ()):
            p = np.arange(of[q], of[q+1]); d = np.hypot(P[p, 0]-x, P[p, 1]-z); k = p[d <= max(d.min()+.5, 6.)]
            for v in c_[k[on[k]]]:
                if np.isfinite(hi): Hi[v] = min(Hi[v], hi) if not free[v] or WL[v] > 100 else hi; Lo[v] = Lo[v] if WL[v] > 100 and np.isfinite(Lo[v]) and not free[v] else -1e3; free[v] = False; WL[v] = 900.
                elif not (WL[v] > 100): Lo[v] = max(Lo[v], lo) if not free[v] else lo; Hi[v] = 1e3; free[v] = False; WL[v] = 900.
                else: Lo[v] = max(Lo[v], lo)
    return WL
def level(E, rounds=8, inner=25):
    """겹쳐 있는 노면의 높이를 하나로. 모든 길의 높이를 한꺼번에 푼다: 본디 높이에서 되도록 덜 벗어나고, 비탈은 급의 한도를 지키고,
    세로로 부드럽게 이어지면서, 만나는 길끼리는 노면이 같고 위아래로 엇갈리는 길은 차가 지날 만큼 벌어진다"""
    from scipy.sparse import csr_matrix, diags; from scipy.sparse.linalg import splu
    globals()["LIMS"] = {i: e["lims"] for i, e in enumerate(E) if e.get("lims")}
    I = [i for i, e in enumerate(E) if e["k"] <= 7 and len(e["x"]) > 1]; n = np.array([len(E[i]["x"]) for i in I]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([E[i][k] for i in I]); rep = lambda f: np.repeat(np.array([f(E[i]) for i in I]), n)
    P = np.c_[cat("x"), cat("z")].astype(float); y = cat("y").astype(float); hw = cat("wv")/2.; tn, br = cat("tun").astype(bool), cat("br").astype(bool); eid = np.repeat(np.arange(len(I)), n); K = rep(lambda e: e["k"]); LK = rep(lambda e: int(bool(e["link"]))); UG = rep(lambda e: bool(e.get("ug"))); SRC = rep(lambda e: e.get("src", -1)); rk = (K*2+LK*3)*1_000_000+eid; G = ground(P[:, 0], P[:, 1])+.05; up = np.isfinite(y); Y0 = np.where(up, y, G); LOW = rep(lambda e: bool(e.get("low", False))); FLAT = rep(lambda e: bool(e.get("flat", False))); cut0 = up & (Y0 < G-.5) & ~LOW; HELD = rep(lambda e: bool(e.get("held", False))); SLK = np.where(LK > 0, .3, np.array([.9, .9, .9, .9, .6, .5, .15, .10])[K])   # 이만큼은 땅보다 낮아도 된다 (그림과 바닥에서 옆 땅을 깎는다)
    rw_ = (off_strip(P) < 9) & ~tn & ~br   # 활주로를 가로지르는 길은 활주로에 꼭 맞춘다
    if rw_.any(): Y0 = np.where(rw_, G, Y0); HELD = HELD | rw_
    if CUT:   # 큰길은 땅을 조금 깎거나 돋워 매끈하게 지난다. 굴 어귀는 더 깊이 판다
        SLK = np.where(LK > 0, np.where(K <= 5, 1.8, .06), np.array([5., 4.5, 3.5, 3., 1.6, 1.4, .06, .06])[K]); SLK = np.where(FLAT & ~LK.astype(bool), np.array([13., 13., 13., 11., 7., 6., 3.5, 3.])[K], SLK)
        if (tn & up).any(): d_ = cKDTree(P[tn & up]).query(P, distance_upper_bound=95.)[0]; SLK = np.where((d_ < 95) & (K <= 5), np.maximum(SLK, 7.*np.clip(1.25-np.minimum(d_, 95.)/95., 0, 1)), SLK)
    last = np.zeros(len(P), bool); last[of[1:]-1] = True; first = np.zeros(len(P), bool); first[of[:-1]] = True; S_ = np.nonzero(~last)[0]; sl = np.maximum(np.hypot(*(P[S_+1]-P[S_]).T), .05); SD = (P[S_+1]-P[S_])/sl[:, None]
    # 마디는 여러 간선이 함께 쓰는 하나의 미지수
    nid = {}; un = np.arange(len(P)); inc = defaultdict(list)
    for q, i in enumerate(I):
        for v, p, r in ((E[i]["a"], of[q], of[q]+1), (E[i]["b"], of[q+1]-1, of[q+1]-2)): un[p] = nid.setdefault(v, un[p]); inc[v].append((p, r))
    pu = up | (CUT & FLAT & (K <= 5)); su = pu[S_] | pu[S_+1]; geo = shapely.linestrings(np.stack([P[S_], P[S_+1]], 1)); PT = shapely.points(P); TA, TB = shapely.STRtree(geo), shapely.STRtree(geo[su]); JB = np.nonzero(su)[0]; mw = 13.0
    a, b = TA.query(PT[pu], "dwithin", distance=hw[pu]+mw); a1 = np.nonzero(pu)[0][a]; a, b2 = TB.query(PT[~pu], "dwithin", distance=hw[~pu]+mw); a = np.r_[a1, np.nonzero(~pu)[0][a]]; b = np.r_[b, JB[b2]]
    j = S_[b]; m = eid[a] != eid[j]; a, b, j = a[m], b[m], j[m]; r = ((P[a]-P[j])*SD[b]).sum(1); t = r/sl[b]; m = ~((t < 0) & first[j] | (t > 1) & last[j+1]); a, b, j, t = a[m], b[m], j[m], np.clip(t[m], 0, 1); foot = P[j]+(P[j+1]-P[j])*t[:, None]; d = np.hypot(*(P[a]-foot).T); lap = hw[a]+hw[j]*(1-t)+hw[j+1]*t-d
    # 맞은편 차도: 가운데 틈이 4 m 안인 상·하행은 한 장의 노면이다. 땅의 높이를 저마다 따르면 가운데에 옹벽 같은 턱이 생긴다
    OW = rep(lambda e: bool(e["ow"]) and not e["link"] and e["k"] <= 5); NM = rep(lambda e: hash(e["nm"] or "") if e["nm"] else -e["k"]-1); tan = np.zeros((len(P), 2)); np.add.at(tan, S_, SD); np.add.at(tan, S_+1, SD); tan /= np.maximum(np.hypot(*tan.T), 1e-6)[:, None]
    twin = (lap <= .12) & (lap > -4.) & OW[a] & OW[j] & (NM[a] == NM[j]) & (UG[a] == UG[j]) & (UG[a] | ~tn[a] & ~tn[j] & ~tn[j+1]) & ((SD[b]*tan[a]).sum(1) < -.94)
    if not ((lap > .12) | twin).any(): return 0, 0, 0, 0, 0.
    m = (lap > .12) | twin; a, b, j, t, d, lap, foot, twin = (v[m] for v in (a, b, j, t, d, lap, foot, twin)); gf = ground(foot[:, 0], foot[:, 1])+.05; T_ = np.zeros((len(P), 2)); np.add.at(T_, S_, SD); np.add.at(T_, S_+1, SD); T_ /= np.maximum(np.hypot(*T_.T), 1e-6)[:, None]; cs = np.abs((SD[b]*T_[a]).sum(1))
    # 나란한 두 길은 곧 만나는 사이일 때만 높이를 맞춘다. 고가 옆의 아랫길까지 끌어 올리지 않는다
    N1 = defaultdict(set)
    for i in I:
        e = E[i]; N1[e["a"]].add(e["a"]); N1[e["b"]].add(e["b"])
        if np.hypot(np.diff(e["x"]), np.diff(e["z"])).sum() < 45: N1[e["a"]].add(e["b"]); N1[e["b"]].add(e["a"])
    memo = {}
    def meets(p, q):
        if (p, q) not in memo: x, y_ = E[I[p]], E[I[q]]; memo[p, q] = bool((N1[x["a"]] | N1[x["b"]]) & (N1[y_["a"]] | N1[y_["b"]]))
        return memo[p, q]
    join = np.array([meets(p, q) for p, q in zip(eid[a].tolist(), eid[j].tolist())], bool) if len(a) else np.zeros(0, bool)
    ss = lambda p, q, v: (lambda u: u*u*(3-2*u))(np.clip((v-p)/(q-p), 0, 1)); tl = np.minimum(CAMBER[K[j]], np.where(br[j], .045, 1.))*d
    def other(Y):   # 겹친 자리에서 상대 노면의 높이 (땅에 붙은 길은 땅의 기울기를 따른다)
        yj = Y[j]*(1-t)+Y[j+1]*t; h_ = yj-gf; fl = np.where(h_ > 0, ss(.3, 3.2, h_), ss(.2, 1.6, -h_)); return np.clip((G[a]-gf)*(1-fl), -tl, tl)
    co = other(Y0); dy = Y0[j]*(1-t)+Y0[j+1]*t+co-Y0[a]; ad = np.abs(dy); same = tn[a] == tn[j]
    # 엇갈리는 두 길은 한 덩이로 본다: 한가운데에서 떨어진 만큼으로 만나는 교차로인지 위아래로 지나는지를 정한다
    lo_, hi_ = np.minimum(eid[a], eid[j]), np.maximum(eid[a], eid[j]); key = lo_*len(I)+hi_
    o = np.lexsort((d-np.where(cs < .9, 100., 0.), key)); kf = np.r_[True, key[o][1:] != key[o][:-1]]; g_ = np.cumsum(kf)-1; c0 = o[kf]; mid = np.empty(len(a), int); mid[o] = c0[g_]; adc = ad[mid]; c0 = np.sort(c0); c0_ = c0   # c0: 쌍마다 한가운데의 줄
    near_ = join & (d < hw[a]*.6+hw[j]*.8); slant = cs < .9; force, upc = couple(eid[a[c0]], eid[j[c0]], foot[c0], SD[b[c0]], tan[a[c0]], slant[c0], join[c0], dy[c0], br[a[c0]], br[j[c0]] | br[j[c0]+1], OW[a[c0]], OW[j[c0]], NM[a[c0]], NM[j[c0]]); force = force[np.searchsorted(c0_, mid)] if len(c0) else np.zeros(0, bool); upc = upc[np.searchsorted(c0_, mid)]; upc = np.where(eid[a] == eid[a[mid]], upc, ~upc); apart_ = slant[mid] & (adc > 1.6); cross = (slant & (adc > np.where(join, 1.6, 1.4)) | ~slant & ~join & (ad > 2.6) & (lap > 1.)) & (d < hw[a]+hw[j]*.8); cross |= force & (slant | ~join & (lap > 1.)) & (d < hw[a]+hw[j]*.8); over = np.where(cross, upc, dy < 0)
    match = ~cross & (np.where(slant, ad < 1.6, (ad < .35) | (ad < .75) & (lap > .8) | (ad < 1.3) & (lap > 2.5) & (cs > .95) | join & (ad < 1.5) & ~apart_ | near_ & (ad < 3.2) & ~apart_)) & (same | (ad < .5))
    cross &= ~twin; match = np.where(twin, ad < np.where(br[a] | br[j], 3., 8.), match)
    # 지도에 위아래가 적힌 엇갈림: 높이가 얼마로 적혔든 그 차례대로 벌린다
    sg, dc = under.order(SRC[a], SRC[j], foot[:, 0], foot[:, 1]); kn = (sg != 0) & (lap > .3) & (d < hw[a]+hw[j]*.9) & np.where(join, (dc < 26) & slant, dc < 400)
    if kn.any():   # 그 길에 이어진 토막도 같은 차례를 따른다 (넓은 교차로에서 옆 토막 밑까지 뻗은 자리)
        KT = cKDTree(foot[kn]); ku = np.nonzero(kn)[0]; uk = np.nonzero(~kn & ~join & (lap > .3) & (sg == 0) & (d < hw[a]+hw[j]*.9))[0]; ends_ = [{E[i]["a"], E[i]["b"]} for i in I]; adj = lambda p, q: bool(ends_[p] & ends_[q])
        for r_, w_ in zip(uk, KT.query_ball_point(foot[uk], 24)):
            p_, q_ = int(eid[a[r_]]), int(eid[j[r_]]); v = 0
            for t_ in w_:
                t_ = ku[t_]; hi__, lo__ = (int(eid[a[t_]]), int(eid[j[t_]])) if sg[t_] > 0 else (int(eid[j[t_]]), int(eid[a[t_]]))
                if p_ == hi__ and adj(q_, lo__) or q_ == lo__ and adj(p_, hi__): v += 1
                elif q_ == hi__ and adj(p_, lo__) or p_ == lo__ and adj(q_, hi__): v -= 1
            if v: sg[r_] = 1 if v > 0 else -1
        kn |= (sg != 0) & ~join & (lap > .3) & (d < hw[a]+hw[j]*.9) & (dc > 1e9)
        cross |= kn; match &= ~kn; over = np.where(kn, sg > 0, over); log("지도의 차례대로 벌릴 짝", int(kn.sum()), "지금 거꾸로", int((kn & (np.where(sg > 0, dy, -dy) > .5)).sum()))
    match &= ~((UG[a] != UG[j]) & ~join & (ad > .5))
    for x_, z_, r_, nm_, up_ in SPOT:   # 지도의 높이로는 가릴 수 없는 자리
        m = np.hypot(foot[:, 0]-x_, foot[:, 1]-z_) < r_
        if not m.any(): continue
        on_ = np.array([E[i]["nm"] == nm_ and not E[i]["link"] for i in I]); pa, pj = on_[eid[a]], on_[eid[j]]; m &= pa != pj; cross |= m; match &= ~m; over = np.where(m, pa == (up_ > 0), over)
    need = np.where(np.where(over, tn[j], tn[a]), np.where(np.where(over, UG[j], UG[a]), under.NEED, 6.7), np.where((LK[a] > 0) | (LK[j] > 0), 4.6, 5.0)); cross &= (ad < need) | kn & (ad < need+4); own = rk[j] < rk[a]; match &= own | (cs < .7); log("겹친 노면 짝", len(a), "맞은편 차도", int((twin & match).sum()), "맞출", int(match.sum()), "벌릴", int(cross.sum()))
    # 풀 범위: 손댈 자리에서 몇 간선 안
    ed = np.zeros(len(I), bool); w = match & (ad > .02) | cross; ed[eid[a[w]]] = ed[eid[j[w]]] = True; ed[eid[up]] = True; ed |= CUT & np.array([E[i]["k"] <= 3 for i in I]); na = np.array([nid[E[i]["a"]] for i in I]); nb = np.array([nid[E[i]["b"]] for i in I])
    for _ in range(3):
        hot = np.zeros(len(P), bool); hot[na[ed]] = hot[nb[ed]] = True; ed |= hot[na] | hot[nb]
    on = ed[eid]; w = on[a] & on[j]; kn = kn[w]; a, j, t, co, match, cross, over, need, gfw, tl, twin, lap = a[w], j[w], t[w], co[w], match[w], cross[w], over[w], need[w], gf[w], tl[w], twin[w], lap[w]; gf = gfw; soft = blend(P[a], tan[a], NM[a], np.where(K[a] <= 1, 45., 30.), twin & match); ids, col = np.unique(un[on], return_inverse=True); c_ = np.full(len(P), -1); c_[on] = col; N = len(ids); D0 = Y0[ids]; lw_ = np.ones(N, bool); np.logical_and.at(lw_, c_[on], (LOW & ~HELD)[on]); D0 = np.where(lw_, G[ids], D0); Gi, free, Si = G[ids], np.zeros(N, bool), np.full(N, 99.); np.minimum.at(Si, c_[on], SLK[on]); Ui = np.full(N, 0.); np.maximum.at(Ui, c_[on], np.where(FLAT, np.where(K <= 3, 1.2, .8) if CUT else .6, 999.)[on]); np.logical_or.at(free, c_[on], (tn | cut0)[on])
    stiff = np.array([10., 8., 5., 3.5, 2.2, 2.0, 1.0, .8])[K]*np.where(LK > 0, .35, 1.); seg = np.nonzero(on[S_])[0]; p, q, l = c_[S_[seg]], c_[S_[seg]+1], sl[seg]; sf = stiff[S_[seg]]; L = 45.0
    s0 = (D0[q]-D0[p])/l; Ks, Ls = K[S_[seg]], LK[S_[seg]] > 0; cap = np.where(Ls, np.where(Ks <= 1, .125, np.where(Ks <= 3, .135, .30)), np.array([.065, .075, .10, .135, .18, .22, .30, .30])[Ks])   # 큰길은 거친 지도 높이가 가팔라도 급의 한도를 지킨다
    lim = np.maximum(np.where(Ls, np.where(Ks <= 3, .105, .09), np.array([.06, .07, .08, .09, .13, .13, .17, .20])[Ks]), np.minimum(np.abs(s0)+.01, np.where(LOW[S_[seg]], .60, np.where(FLAT[S_[seg]] & (Ks <= 3), np.minimum(cap, .10), cap))))
    lim = np.where(UG[S_[seg]], np.maximum(lim, under.GMAX[np.minimum(Ks, 7)]), lim)   # 지하차도의 오르내림은 짧고 가파르다
    # 세로 굽이: 이어지는 세 점의 비탈이 갑자기 바뀌지 않게
    i3 = np.nonzero(on & ~first & ~last & (up | (K <= 3)))[0]; t3 = [np.c_[i3-1, i3, i3+1]]; x3 = []
    for v, k in inc.items():
        if len(k) < 2 or not on[k[0][0]] or not any(up[p_] or K[p_] <= 3 for p_, _ in k): continue
        u_ = np.array([P[r_]-P[p_] for p_, r_ in k]); u_ /= np.maximum(np.hypot(*u_.T), 1e-6)[:, None]; g_ = u_@u_.T; o_ = sorted(range(len(k)), key=lambda c: rk[k[c][0]])
        for c in o_:
            f = int(np.argmin(g_[c]))
            if g_[c][f] < -.9 and on[k[c][1]] and on[k[f][1]] and (f > c or int(np.argmin(g_[f])) != c): x3.append((k[c][1], k[c][0], k[f][1]))
    if x3: t3.append(np.array(x3))
    t3 = np.concatenate(t3); l1, l2 = np.maximum(np.hypot(*(P[t3[:, 1]]-P[t3[:, 0]]).T), .3), np.maximum(np.hypot(*(P[t3[:, 2]]-P[t3[:, 1]]).T), .3); w3 = np.where(FLAT[t3[:, 1]] & (K[t3[:, 1]] <= 5), 5., 1.)*stiff[t3[:, 1]]*np.where(UG[t3[:, 1]], 12., np.where(LK[t3[:, 1]] > 0, 34., np.array([62., 54., 32., 21., 13., 10., 8., 9.])[K[t3[:, 1]]]))**2/((l1+l2)/2); C3 = c_[t3]; k3 = np.c_[1/l1, -1/l1-1/l2, 1/l2]
    rows = lambda C, V: csr_matrix((V.ravel(), C.ravel(), np.arange(0, C.size+1, C.shape[1])), (len(C), N)); U = D0.copy(); W, WX = 400.0, 60.0; Lo, Hi = Gi-Si, Gi+Ui; fl_ = rails.floor(P[on], T_[on], Y0[on], hw[on], K[on], br[on]); np.maximum.at(Lo, c_[on], fl_); Hi = np.maximum(Hi, Lo); free &= ~(Lo > Gi+3); WL = holds(I, of, c_, on, P, tn, Lo, Hi, free); mass = np.zeros(N); np.add.at(mass, c_[on & HELD], 2e4); Lq = np.where(LOW[S_[seg]], 14., np.where(FLAT[S_[seg]] & (K[S_[seg]] <= 3) & CUT, 110., L)); np.add.at(mass, p, sf*l/2/Lq**2); np.add.at(mass, q, sf*l/2/Lq**2); Bd = rows(np.c_[p, q], np.c_[-np.sqrt(sf/l), np.sqrt(sf/l)]); base = (Bd.T@Bd+diags(mass)).tocsr(); rhs0 = base@D0; B3 = rows(C3, k3*np.sqrt(w3)[:, None])
    # 제한 속도로 달려도 차가 뜨지 않는 언덕마루: 굽이가 한도를 넘는 자리는 바깥 단계마다 더 뻣뻣하게 한다
    B0, bend, hard = rows(C3, k3/((l1+l2)/2)[:, None]), np.where(UG[t3[:, 1]], 2.2, 1.)*np.where(LK[t3[:, 1]] > 0, np.where(K[t3[:, 1]] <= 3, .0070, .03), np.array([.0013, .0024, .0050, .0080, .014, .016, .05, .06])[K[t3[:, 1]]]), np.ones(len(t3))
    M_ = np.nonzero(match)[0]; X_ = np.nonzero(cross)[0]; KX = (kn & (UG[a] | UG[j]))[X_]; WX = np.where(KX, 500., WX); Bs = lambda k: rows(np.c_[c_[a[k]], c_[j[k]], c_[j[k]+1]], np.c_[np.ones(len(k)), t[k]-1, -t[k]]); BM, BX = Bs(M_), Bs(X_); sx = np.where(over[X_], 1., -1.)
    # 비탈 한도와 벌어질 높이는 '넘지 않으면 자유'인 조건이라, 보조 변수를 두고 번갈아 푼다 (ADMM). 행렬은 바깥 단계마다 한 번만 분해한다
    gs = np.sqrt(np.maximum(l, 1.))/l; Bg = rows(np.c_[p, q], np.c_[-gs, gs]); gl = gs*l; RG, RX, RL, CG = 60., 60., 20., 300.; top = np.where((Ks <= 5) & ~LOW[S_[seg]], lim*1.3, np.minimum(lim*1.6, np.maximum(lim, .22))); fix = np.where(free, 0., RL); ug, ux, ul = np.zeros(len(p)), np.zeros(len(X_)), np.zeros(N); vg = Bg@U
    for it in range(rounds+1):
        Yf = Y0.copy(); Yf[on] = U[c_[on]]; yj = Yf[j]*(1-t)+Yf[j+1]*t; h_ = yj-gf; fl = np.where(h_ > 0, ss(.3, 3.2, h_), ss(.2, 1.6, -h_)); co = soft(np.clip((G[a]-gf)*(1-fl), -tl, tl)); gap = Yf[a]-yj-co
        st = np.abs(U[q]-U[p])/l; e_ = np.abs(gap[M_]); short = np.maximum(need[X_]-sx*gap[X_], 0); z = X_[short > .02]; log(f"  높이 {it}: 5 cm 넘음 {(e_ > .05).sum()} 30 cm 넘음 {(e_ > .3).sum()} 덜 벌어짐 {len(z)} 한도 넘는 비탈 {(l[st > top+.01]).sum()/1000:.2f} km 가장 가파름 {st.max():.2f} 굽은 점 {(np.abs(B0@U) > bend*1.3).sum()}")
        if it == rounds: break
        # 서로 어긋나는 요구가 남으면, 끝내 맞지 않는 쪽을 놓아 준다
        vm = W/(1+(e_/.45)**2)**2 if it >= 3 else np.full(len(M_), W); vm = np.where(twin[M_], vm*.4*np.clip((4+lap[M_])/1.5, .05, 1), vm); wx = np.where(KX, WX, WX/(1+(short/1.2)**2)**2) if it >= 3 else WX
        if it: v = np.abs(B0@U)/bend; hard = np.clip(hard*np.where(v > 1, np.minimum(v, 4.)**1.6, .8), 1, 400)
        F = splu((base+B3.T@diags(hard)@B3+BM.T@diags(vm)@BM+RG*(Bg.T@Bg)+RX*(BX.T@BX)+diags(fix)).tocsc(), permc_spec="MMD_AT_PLUS_A", diag_pivot_thresh=0., options=dict(SymmetricMode=True)); r0 = rhs0+BM.T@(vm*co[M_]); cx = co[X_]
        for _ in range(inner if it < rounds-1 else inner*3):
            w = Bg@U+ug; s_ = np.abs(w)/gl; vg = np.sign(w)*np.minimum(np.where(s_ > lim, (RG*s_+CG*lim)/(RG+CG), s_), top)*gl; ug = w-vg
            w = sx*(BX@U-cx)+ux; vx = np.where(w < need[X_], (RX*w+wx*need[X_])/(RX+wx), w); ux = w-vx
            w = U+ul; vl = np.where(w < Lo, (RL*w+WL*Lo)/(RL+WL), np.where(w > Hi, (RL*w+WL*Hi)/(RL+WL), w)); ul = np.where(free, 0., w-vl)
            U = F.solve(r0+RG*(Bg.T@(vg-ug))+RX*(BX.T@(sx*(vx-ux)+cx))+fix*(vl-ul))
    Y = Y0.copy(); Y[on] = U[c_[on]]; Y = np.where(tn | cut0 | br, Y, np.maximum(Y, G-SLK-.06)); ex = tn & up | br & up | (np.abs(Y-G) > .03)
    if BOX:
        for q_ in M_[np.argsort(-e_)[:14]]: print("   남음", P[a[q_]].round(1), "차이", gap[q_].round(2), "k", K[a[q_]], K[j[q_]], "y", Y[a[q_]].round(2), "땅", G[a[q_]].round(2), "본디", Y0[a[q_]].round(2), Y0[j[q_]].round(2))
    # 이어진 점 사이가 땅과 뜬 높이로 갈리지 않게 한 점씩 넓힌다
    e2 = ex.copy(); e2[S_] |= ex[S_+1]; e2[S_+1] |= ex[S_]
    for q in range(len(I)):   # 높이를 적은 두 자리 사이의 짧은 틈도 적는다: 적었다 말았다 하면 그 끝마다 턱이 생긴다
        m = e2[of[q]:of[q+1]]
        if m.all() or not m.any(): continue
        h_ = np.flatnonzero(m); w = P[of[q]:of[q+1]]
        for u, v in zip(h_[:-1], h_[1:]):
            if v-u > 1 and np.hypot(*np.diff(w[u:v+1], axis=0).T).sum() < 60: m[u:v] = True
    Y = np.where(e2, Y, np.nan).astype("f4")
    for q, i in enumerate(I): E[i]["y"] = Y[of[q]:of[q+1]]
    log("높이 맞춤 끝", int(up.sum()), "→", int(e2.sum()), "가장 많이 움직임", np.abs(U-D0).max().round(1), "1 m 넘게", int((np.abs(U-D0) > 1).sum()))
    return len(e_), int((e_ > .05).sum()), int((e_ > .3).sum()), len(z), float(l[st > top+.01].sum())/1000

CS, HALO = 4000., 400.
def region(c):
    """한 칸에 속한 간선과 그 둘레를 함께 풀고, 이 칸의 간선만 돌려준다. 먼저 푼 이웃 칸의 간선은 그 높이로 붙들어 두어 칸 사이에서 어긋나지 않는다"""
    M_ = HOME == c[0]*1000+c[1]
    if not M_.any(): return []
    x0, z0 = BB[M_, :2].min(0)-HALO; x1, z1 = BB[M_, 2:].max(0)+HALO; J = np.nonzero((BB[:, 0] < x1) & (BB[:, 2] > x0) & (BB[:, 1] < z1) & (BB[:, 3] > z0))[0]; mine = M_[J]
    F_ = [dict(E[i]) for i in J]; QUIETLOG.append(1); [e.__setitem__("held", bool(DONE[i])) for e, i in zip(F_, J)]; dense(F_); st = level(F_); return [st, [(int(J[q]), {k: F_[q][k] for k in ("x", "z", "y", "wv", "tun", "br")}) for q in np.nonzero(mine)[0]]]

def walkways(E):
    """차도 위로 올라앉은 나무 길: 나란하면 길 밖으로 비키고, 가로지르면 땅으로 내린다"""
    I = [i for i, e in enumerate(E) if e["k"] == 9 and np.isfinite(e["y"]).any()]; J = [e for e in E if e["k"] <= 7]
    if not I: return
    p0 = np.concatenate([np.c_[e["x"][:-1], e["z"][:-1]] for e in J]); p1 = np.concatenate([np.c_[e["x"][1:], e["z"][1:]] for e in J]); hw = np.concatenate([(e["wv"][1:]+e["wv"][:-1])/4 for e in J]); yy = np.concatenate([np.where(np.isfinite(e["y"]), e["y"], ground(e["x"], e["z"]))[:-1] for e in J]); T = shapely.STRtree(shapely.linestrings(np.stack([p0, p1], 1))); n = [0, 0]
    for i in I:
        e = E[i]; m = len(e["x"]); c = cum(np.c_[e["x"], e["z"]]); t = np.unique(np.r_[c, np.arange(0, c[-1], 3.)]); P = np.c_[np.interp(t, c, e["x"]), np.interp(t, c, e["z"])]; g = ground(P[:, 0], P[:, 1]); y = np.interp(t, c, np.where(np.isfinite(e["y"]), e["y"], ground(e["x"], e["z"]))); up = np.interp(t, c, np.isfinite(e["y"]).astype(float)) > .5; w = float(np.median(e["wv"]))/2; hit = False
        a, b = T.query(shapely.points(P), "dwithin", distance=13.); D = np.gradient(P, axis=0); D /= np.maximum(np.hypot(*D.T), 1e-6)[:, None]; Q = P.copy()
        for q, k in zip(a, b):
            if not up[q] or abs(yy[k]-y[q]) > 2.2: continue
            s = p1[k]-p0[k]; l = max(np.hypot(*s), .1); u = np.clip(((P[q]-p0[k])*s).sum()/l**2, 0, 1); r = P[q]-(p0[k]+s*u); d = np.hypot(*r); need = hw[k]+w+.35
            if d >= need: continue
            if abs((D[q]*s).sum()/l) < .7: up[q] = False; n[0] += 1
            else: o = np.array([-s[1], s[0]])/l; o = o if (r*o).sum() >= 0 else -o; v = o*(need-(r*o).sum()); Q[q] = np.where(np.abs(v) > np.abs(Q[q]-P[q]), P[q]+v, Q[q]); n[1] += 1
            hit = True
        if not hit: continue
        mv = nd.gaussian_filter1d(Q-P, 1.2, axis=0, mode="nearest"); mv[0] = mv[-1] = 0; mv = np.where(np.abs(Q-P) > np.abs(mv), Q-P, mv); P = P+mv; f = lambda v: np.interp(t, c, v.astype(float)) > .5
        e.update(x=P[:, 0].astype("f4"), z=P[:, 1].astype("f4"), y=np.where(up, y, np.nan).astype("f4"), wv=np.full(len(t), w*2, "f4"), tun=f(e["tun"]), br=f(e["br"]) & up)
    log("차도에 얹힌 나무 길: 내린 점", n[0], "비킨 점", n[1])

def slim(i): e = E[i]; m = thin({k: e[k] for k in ("x", "z", "y", "wv", "tun", "br")}, e["k"] <= 3); return {k: e[k][m] for k in ("x", "z", "y", "wv", "tun", "br")}
def slimmed(E_):
    global E; E = E_
    for i, v in zip(range(len(E)), pool_map(slim, range(len(E)), 2000)): E[i].update(v)
def grade(E):
    """땅을 길에 맞춘다: 땅에 붙은 길의 매끈한 높이를 따라 16 m 격자를 깎고 돋운다. 물과, 길에서 먼 땅은 그대로 둔다"""
    global H
    from scipy.sparse import csr_matrix, diags, vstack; from scipy.sparse.linalg import cg
    WM = np.load(OUT+"wmask.npy").astype(bool); P_, D_, W_ = [], [], []; tp = [np.c_[e["x"], e["z"]][e["tun"].astype(bool) & ~(e["y"] < ground(e["x"].astype(float), e["z"].astype(float))-13.)] for e in E if e["k"] <= 7 and e["tun"].any() and not e.get("ug")]; TT = cKDTree(np.concatenate(tp)) if tp else None
    for e in E:
        if e["k"] > 7 or len(e["x"]) < 2: continue
        p = np.c_[e["x"], e["z"]].astype(float); c = cum(p)
        if c[-1] < 1: continue
        t = np.linspace(0, c[-1], int(c[-1]/4)+2); f = lambda v: np.interp(t, c, np.asarray(v, float)); q = np.c_[f(p[:, 0]), f(p[:, 1])]; g = ground(p[:, 0], p[:, 1])+.05; fin = np.isfinite(e["y"]); y = np.where(fin, e["y"], g); up_ = f(fin) > 0; ok = (f(e["tun"]) < .01) & (f(e["br"]) < .01)
        d = f(y)-ground(q[:, 0], q[:, 1])-.05; d = np.where(up_, d, 0.); n = np.gradient(q, axis=0); n = np.c_[-n[:, 1], n[:, 0]]/np.maximum(np.hypot(*n.T), 1e-6)[:, None]; h = f(e["wv"])/2
        for s_ in ((-1., 0., 1.) if e["k"] <= 5 else (0.,)):
            r_ = q+n*(h*s_)[:, None]; dd = d+ground(q[:, 0], q[:, 1])-ground(r_[:, 0], r_[:, 1]) if e["k"] <= 5 else d; dd = np.where(up_ | (e["k"] <= 3), dd, 0.)   # 큰길은 가로로도 고르게
            hi = 6. if e.get("flat") else .6; m = ok & (d < hi) & (d > -14.); P_.append(r_[m]); D_.append(np.clip(dd[m], -14., hi*2)); W_.append(np.full(m.sum(), (1. if e["k"] <= 3 else .5 if e["k"] <= 5 else .35)*(1. if s_ == 0 else .45)))
    for e in E:   # 땅에 깔린 철길은 그 자리의 땅을 붙든다: 곁의 지하차도와 내려간 교차로를 따라 선로가 꺼지지 않게
        if e["k"] != 8 or len(e["x"]) < 2 or np.asarray(e["tun"]).any() and np.asarray(e["tun"]).all(): continue
        p = np.c_[e["x"], e["z"]].astype(float); c = cum(p); t = np.linspace(0, c[-1], int(c[-1]/6)+2); f = lambda v: np.interp(t, c, np.asarray(v, float)); m = (f(e["tun"]) < .01) & (f(e["br"]) < .01); P_.append(np.c_[f(p[:, 0]), f(p[:, 1])][m]); D_.append(np.zeros(int(m.sum()))); W_.append(np.full(int(m.sum()), 2.5))
    P, D, W = np.concatenate(P_), np.concatenate(D_), np.concatenate(W_); u = np.clip((P[:, 0]-X0)/CELL, 1, NX-2.001); v = np.clip((P[:, 1]-Z0)/CELL, 1, NZ-2.001); i, j = np.rint(u).astype(int), np.rint(v).astype(int); k = lambda t: (.5*(.5-t)**2, .75-t*t, .5*(.5+t)**2); a, b = k(u-i), k(v-j)
    near = np.zeros(H.shape, bool); m = np.abs(D) > .04; near[j[m], i[m]] = True; near = nd.binary_dilation(near, iterations=3) & ~nd.binary_dilation(WM, iterations=1); idn = np.full(H.shape, -1); idn[near] = np.arange(near.sum()); N = int(near.sum())
    R_, C_, V_ = [], [], []
    for p in range(3):
        for q in range(3): c = idn[j+q-1, i+p-1]; m = c >= 0; R_.append(np.nonzero(m)[0]); C_.append(c[m]); V_.append((a[p]*b[q])[m])
    A = csr_matrix((np.concatenate(V_), (np.concatenate(R_), np.concatenate(C_))), shape=(len(P), N)); G_ = []
    for ax in (0, 1):
        x, y = (idn[1:], idn[:-1]) if ax == 0 else (idn[:, 1:], idn[:, :-1]); m = (x >= 0) & (y >= 0); n = int(m.sum()); G_.append(csr_matrix((np.r_[np.ones(n), -np.ones(n)], (np.r_[np.arange(n), np.arange(n)], np.r_[x[m], y[m]])), shape=(n, N)))
    Gd = vstack(G_); M = A.T@diags(W)@A+Gd.T@Gd*.06+diags(np.full(N, .015)); dj = 1/M.diagonal(); x, info = cg(M, A.T@(W*D), rtol=1e-5, maxiter=600, M=diags(dj)); res = A@x-D
    H = H.copy(); H[near] += x.astype(H.dtype); H = strips(H).astype(H.dtype); np.save(OUT+("height_test.npy" if BOX else "height.npy"), H); big = np.abs(D) > .1
    log("땅 다듬기: 격자", N, "깎은 가장 깊은 곳 %.1f 돋운 곳 %.1f" % (x.min(), x.max()), "0.5 m 넘게 바뀐 격자", int((np.abs(x) > .5).sum()), "길과 어긋남 전 %.2f 후 %.2f (90%%)" % (np.percentile(np.abs(D[big]), 90), np.percentile(np.abs(res[big]), 90)), "cg", info)
    for e in E:   # 새 땅에 붙은 곳은 다시 땅을 따라간다
        if e["k"] > 7: continue
        y = e["y"].astype(float); g = ground(e["x"], e["z"])+.05; m = np.isfinite(y) & ~e["tun"].astype(bool) & ~e["br"].astype(bool); lo = g-(.9 if e["k"] <= 5 else .15); e["y"] = np.where(m & (y < lo), lo, y).astype("f4")

def solve(E_):
    """높이 맞춤을 4 km 칸마다 나누어, 이웃하지 않는 칸끼리 네 번에 걸쳐 푼다"""
    global E, BB, HOME, DONE; E = E_
    BB = np.array([(e["x"].min(), e["z"].min(), e["x"].max(), e["z"].max()) for e in E]); HOME = np.array([int(e["x"][len(e["x"])//2]//CS)*1000+int(e["z"][len(e["x"])//2]//CS) if e["k"] <= 7 and len(e["x"]) > 1 else 10**9 for e in E]); DONE = np.zeros(len(E), bool)
    cells = [divmod(int(v)+500, 1000) for v in np.unique(HOME[HOME < 10**9])]; cells = [(a, b-500) for a, b in cells]; n_ = {c: int((HOME == c[0]*1000+c[1]).sum()) for c in cells}; log("칸", len(cells)); tot = np.zeros(5)
    for ph in ((0, 0), (1, 1), (0, 1), (1, 0)):
        part_ = sorted([c for c in cells if (c[0] % 2, c[1] % 2) == ph], key=lambda c: -n_[c])
        for st, L_ in [r for r in pool_map(region, part_, 1) if r]:
            tot += st
            for i, v in L_: E[i].update(v)
        DONE |= np.isin(HOME, [c[0]*1000+c[1] for c in part_])
    nd_ = defaultdict(list); gap = []   # 그래도 남은 마디의 작은 차이는 60 m에 걸쳐 녹인다
    for e in E:
        if e["k"] <= 7 and len(e["x"]) > 1: nd_[e["a"]].append((e, 0)); nd_[e["b"]].append((e, -1))
    for L_ in nd_.values():
        v = [float(e["y"][q]) for e, q in L_ if np.isfinite(e["y"][q])]
        if len(v) > 1 and max(v)-min(v) > .002:
            m = sum(v)/len(v); gap.append(max(v)-min(v))
            for e, q in L_:
                if not np.isfinite(e["y"][q]): continue
                d_ = m-float(e["y"][q]); c = cum(np.c_[e["x"], e["z"]]); c = c if q == 0 else c[-1]-c; R_ = min(60., float(c.max())); u = np.clip(1-c/R_, 0, 1); f = u*u*(3-2*u); f = np.where(c >= R_-1e-6, 0., f); e["y"] = np.where(np.isfinite(e["y"]), e["y"]+d_*f, e["y"]).astype("f4")
    log("칸 사이에서 어긋난 마디", len(gap), "가장 크게 %.2f" % max(gap+[0]), "10 cm 넘게", sum(g > .1 for g in gap))
    log("높이 맞춤: 자리 %d, 5 cm 넘음 %d, 30 cm 넘음 %d, 덜 벌어짐 %d, 한도 넘는 비탈 %.1f km" % tuple(tot))

def overpass(E):
    """다리 표시는 없지만 다른 차도나 철길 위를 지나는 토막은 다리로 적는다: 그대로 두면 노면 밑의 옹벽이 아랫길을 막는다"""
    J = [i for i, e in enumerate(E) if e["k"] <= 8 and len(e["x"]) > 1]; n = np.array([len(E[i]["x"]) for i in J]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([np.asarray(E[i][k]) for i in J]); P = np.c_[cat("x"), cat("z")].astype(float); y = cat("y").astype(float); hw = cat("wv")/2.; G = ground(P[:, 0], P[:, 1])+.05; up = np.isfinite(y); Y = np.where(up, y, G); tn, br = cat("tun").astype(bool), cat("br").astype(bool); id_ = np.repeat(np.arange(len(J)), n); K = np.repeat([E[i]["k"] for i in J], n); s = np.nonzero((id_[1:] == id_[:-1]) & ~tn[1:] & ~tn[:-1])[0]
    q = np.nonzero(up & ~br & ~tn & (K <= 7) & (Y > G+1.2))[0]; a, b = shapely.STRtree(shapely.linestrings(np.stack([P[s], P[s+1]], 1))).query(shapely.points(P[q]), "dwithin", distance=hw[q]+13); a, j = q[a], s[b]; m = id_[a] != id_[j]; a, j = a[m], j[m]; u = P[j+1]-P[j]; t = np.clip(((P[a]-P[j])*u).sum(1)/np.maximum((u**2).sum(1), 1e-6), 0, 1); d = np.hypot(*(P[a]-P[j]-u*t[:, None]).T); dy = Y[a]-Y[j]*(1-t)-Y[j+1]*t
    m = (d < hw[a]+hw[j]*(1-t)+hw[j+1]*t+.5) & (dy > 3.2) & (dy < 25); hot = np.zeros(len(P), bool); hot[a[m]] = True; c = 0
    for q, i in enumerate(J):
        h = hot[of[q]:of[q+1]]
        if h.any(): e = E[i]; e["span"] = not np.asarray(e["br"]).astype(bool).any(); e["br"] = np.asarray(e["br"]).astype(bool) | h; c += 1
    log("다른 길 위를 지나 다리로 적은 길", c, "점", int(hot.sum()))

def sidelong(E):
    """옆으로 많이 기운 땅에 그대로 놓인 길은 높이를 적어 둔다. 그래야 노면이 급마다 정한 기울기까지만 눕고, 산 쪽은 깎이고 골짜기 쪽은 돋워진다"""
    km = 0.
    for e in E:
        k = e["k"]
        if k > 7 or len(e["x"]) < 2: continue
        x, z = e["x"].astype(float), e["z"].astype(float); tx, tz = np.gradient(x), np.gradient(z); l = np.hypot(tx, tz)+1e-6; nx, nz = -tz/l, tx/l; h = np.maximum(e["wv"], 3.)/2
        s = np.abs(ground(x+nx*h, z+nz*h)-ground(x-nx*h, z-nz*h))/(2*h); m = (s > CAMBER[k]*1.05) & ~np.isfinite(e["y"]) & ~e["tun"].astype(bool)
        if not m.any(): continue
        w = m.copy(); w[1:] |= m[:-1]; w[:-1] |= m[1:]; w &= ~np.isfinite(e["y"]) & ~e["tun"].astype(bool)
        e["y"] = np.where(w, ground(x, z)+.05, e["y"]).astype("f4"); km += np.hypot(np.diff(x), np.diff(z))[w[1:]].sum()/1000
    log("옆으로 기운 땅의 길을 눕힘 %.1f km" % km)
def iron(E):
    """세로로 뾰족하게 꺾인 자리를 편다. 마디는 그대로 두고, 앞뒤 14 m 안에서만 판판하게 다시 놓는다"""
    from scipy.linalg import solveh_banded
    n = 0; far = 0.
    for e in E:
        if e["k"] > 6 or len(e["x"]) < 4: continue
        y = e["y"].astype(float); up = np.isfinite(y)
        if up.sum() < 3: continue
        s = cum(np.c_[e["x"], e["z"]].astype(float)); y0 = np.where(up, y, ground(e["x"].astype(float), e["z"].astype(float))+.05); lim = .06 if e["k"] <= 3 else .10
        a, b = np.interp(np.maximum(s-4, 0), s, y0), np.interp(np.minimum(s+4, s[-1]), s, y0); la, lb = np.minimum(4, s), np.minimum(4, s[-1]-s); d = np.abs(y0-(a*lb+b*la)/np.maximum(la+lb, .1)); hot = (d > lim) & (la+lb > 5)
        if not hot.any(): continue
        near = np.abs(s[:, None]-s[hot][None]).min(1); w = np.where(up, 1/(1+np.exp((14-near)*.9))+4e-4, 1e4); w[0] = w[-1] = 1e6; h = np.maximum(np.diff(s), .25); m = len(s); Q = np.zeros((3, m)); Q[2] = w
        for i in range(1, m-1):   # 굽이(두 번 미분)를 줄인다
            c = np.array([1/h[i-1], -1/h[i-1]-1/h[i], 1/h[i]])*2/(h[i-1]+h[i])*np.sqrt((h[i-1]+h[i])/2)*3.
            for p in range(3):
                for q in range(p, 3): Q[2-(q-p), i-1+q] += c[p]*c[q]
        v = solveh_banded(Q, w*y0); e["y"] = np.where(up, v, y).astype("f4"); n += 1; far = max(far, np.abs(v-y0)[up].max())
    log("세로로 꺾인 자리를 편 길", n, "가장 크게 %.2f m" % far)
def mouths(E):
    """교차로 어귀: 옆길은 큰길의 폭 안에서 큰길의 노면과 한 장으로 눕고, 그 밖에서 제 비탈로 갈아탄다. 마디에서 바로 오르내리면 모퉁이에서 노면이 어긋난다"""
    import tilt
    T = tilt.nodes_tilt(E, lambda x, z: ground(np.asarray(x, float), np.asarray(z, float))); inc = defaultdict(list); n = 0; far = 0.; left = 0
    for i, e in enumerate(E):
        if e["k"] <= 7 and len(e["x"]) > 1 and e["a"] != e["b"]: inc[e["a"]].append((i, 0)); inc[e["b"]].append((i, -1))
    for nd_, G in T.items():
        L = inc[nd_]
        if len(L) < 3: continue
        q = []
        for i, end in L:
            e = E[i]; x, z = (np.asarray(e[k], float)[::-1 if end else 1] for k in ("x", "z")); s = cum(np.c_[x, z]); f = min(12., s[-1]); d = np.array([np.interp(f, s, x)-x[0], np.interp(f, s, z)-z[0]]); q.append((i, end, d/max(np.hypot(*d), 1e-3), float(e["wv"][end])/2, e["k"]+3*bool(e["link"])))
        m = max(q, key=lambda a: (a[3]*(1.3 if a[4] <= 2 else 1), -a[4]))
        for i, end, d, h, k in q:
            si = abs(d[0]*m[2][1]-d[1]*m[2][0])
            if i == m[0] or si < .45 or k < m[4] or E[i].get("ug"): continue
            e = E[i]; st = -1 if end else 1; x, z, y, w = (np.asarray(e[c], float)[::st] for c in ("x", "z", "y", "wv")); tn, br = (np.asarray(e[c]).astype(bool)[::st] for c in ("tun", "br")); s = cum(np.c_[x, z]); up = np.isfinite(y); r = int(np.argmin(up)) if not up.all() else len(up)
            edge = m[3]/si+1.2
            if r < 2 or tn[:r].any() or s[r-1] < edge+3: continue
            pl = lambda px, pz: y[0]+G[0]*(px-x[0])+G[1]*(pz-z[0]); ye = np.interp(edge, s, y); g = ye-pl(np.interp(edge, s, x), np.interp(edge, s, z))
            if abs(g) < .10: continue
            room = s[r-1]-edge-(0 if r < len(s) else min(8., .3*(s[r-1]-edge))); R = min(max(8., abs(g)*1.6/(.07 if e["k"] <= 3 else .09)), room); top = .16*R/1.6   # 다른 쪽 마디까지 다 못 풀 만큼은 남긴다
            g1 = np.clip(g, -top, top); left += abs(g) > top+.05
            t = np.unique(np.r_[s, [v for v in (edge*.33, edge*.66, edge) if np.abs(s-v).min() > .4], [v for v in edge+R*np.arange(1, 6)/6 if np.abs(s-v).min() > .8], edge+R]); t = t[np.r_[True, np.diff(t) > .25]]; t[-1] = s[-1]
            f = lambda v: np.interp(t, s, v); X, Z = f(x), f(z); u = np.clip((t-edge)/R, 0, 1); cut = 1-u*u*(3-2*u); base = np.interp(t, s[:r], y[:r]); near = np.minimum(t/edge, 1); goal = pl(X, Z)+(g-g1)*near; Y = np.where(t <= edge, goal, base-g1*cut); o = np.minimum(np.searchsorted(s, t+1e-6)-1, len(s)-1); Y = np.where(t <= s[r-1]+1e-6, Y, np.nan); Y = np.where(t > s[r-1]+1e-6, np.where(np.isfinite(y)[o], y[o], np.nan), Y)
            old = {c: np.asarray(e[c]) for c in e if isinstance(e[c], np.ndarray) and len(e[c]) == len(s)}
            for c, v in old.items():
                v_ = v[::st]; e[c] = (np.interp(t, s, v_.astype(float)).astype(v.dtype) if v.dtype.kind == "f" else v_[o])[::st]
            e["x"], e["z"], e["y"] = X[::st].astype("f4"), Z[::st].astype("f4"), Y[::st].astype("f4"); n += 1; far = max(far, abs(g1))
    log("교차로 어귀를 큰길 노면에 맞춘 길", n, "가장 크게 %.2f m" % far, "다 못 맞춘 곳", left)
def taper(E):
    """마디를 지나 이어지는 큰길의 폭이 짧은 사이에 튀지 않게 한다: 좁은 자리에서 앞뒤로 1 m에 6 cm씩만 넓어진다. 넓은 쪽을 깎으므로 건물이나 옆길에 새로 닿지 않는다"""
    import scipy.sparse as sp; from scipy.sparse.csgraph import dijkstra
    J = [e for e in E if e["k"] <= 5 and len(e["x"]) > 1]; n = np.array([len(e["x"]) for e in J]); of = np.r_[0, np.cumsum(n)]; w = np.concatenate([np.asarray(e["wv"], float) for e in J])/2; un = np.arange(len(w)); inc = defaultdict(list)
    for q, e in enumerate(J):
        for v, p, p2 in ((e["a"], of[q], of[q]+1), (e["b"], of[q+1]-1, of[q+1]-2)): inc[v].append((p, p2, e["k"], q))
    for v, l in inc.items():   # 곧게 이어지는 두 갈래만 잇는다. 셋 넘게 모이면 폭이 비슷하고 가장 곧은 짝만
        if len(l) < 2: continue
        d = []
        for p, p2, k, q in l: e = J[q]; a, b = p-of[q], p2-of[q]; t = np.array([e["x"][b]-e["x"][a], e["z"][b]-e["z"][a]], float); d.append(t/max(np.hypot(*t), 1e-6))
        c = [(float(d[i]@d[j]), i, j) for i in range(len(l)) for j in range(i) if abs(l[i][2]-l[j][2]) <= 1 and bool(J[l[i][3]]["ow"]) == bool(J[l[j][3]]["ow"]) and abs(w[l[i][0]]-w[l[j][0]]) < 3.6]   # 왕복 길이 두 일방 길로 갈리는 자리는 잇지 않는다
        if not c: continue
        m, i, j = min(c)
        if m < -.88 and (len(l) == 2 or abs(w[l[i][0]]-w[l[j][0]]) < 1.2): un[l[i][0]] = un[l[j][0]] = min(un[l[i][0]], un[l[j][0]])
    s = np.concatenate([np.arange(of[q], of[q+1]-1) for q in range(len(J))]); X, Z = (np.concatenate([np.asarray(e[c], float) for e in J]) for c in ("x", "z")); K = np.repeat([e["k"] for e in J], n); l = np.maximum(np.hypot(X[s+1]-X[s], Z[s+1]-Z[s]), .01); g = l*np.where(K[s] <= 3, .06, .09); N = len(w)
    A = sp.coo_matrix((np.r_[g, g], (np.r_[un[s], un[s+1]], np.r_[un[s+1], un[s]])), shape=(N, N)).tocsr(); lo = np.full(N, 1e9); np.minimum.at(lo, un, w); i = np.nonzero(lo < 1e8)[0]
    M = sp.bmat([[A, None], [sp.coo_matrix((lo[i]+1e-9, (np.zeros(len(i), int), i)), shape=(1, N)), sp.csr_matrix((1, 1))]]).tocsr(); v = dijkstra(M, directed=True, indices=N)[:N][un]; v = np.maximum(np.minimum(v, w), w-2.2); sl = np.abs(np.diff(w))[s]/l; big = l > .8
    for q, e in enumerate(J): e["wv"] = (2*v[of[q]:of[q+1]]).astype("f4")
    log("폭이 튀던 큰길: 점", int((v < w-.05).sum()), "가장 많이 %.2f m" % (w-v).max(), "1 m에 10 cm 넘게 변하던 토막", int((sl[big] > .1).sum()), "→", int((np.abs(np.diff(v))[s][big]/l[big] > .1).sum()))

def finish():
    under.ramps(E, ground, log); iron(E); mouths(E); overpass(E); sidelong(E); slimmed(E); taper(E)
    for n, v in NP.items(): XY[n] = v[0]
    rails.sag(E, log); walkways(E); under.pits(E, ground, log); under.pits(E, ground, log); under.sides(E, ground, log); under.dodge(E, ground, log)
    log("점", n0, "→", sum(len(e["x"]) for e in E), "옮긴 마디", len(NP)); w = np.concatenate([e["wv"] for e in E if e["k"] in (6, 7)]); log("골목 폭 10/50/90%", np.percentile(w, [10, 50, 90]).round(1))
    pickle.dump(dict(E=E, nodes=XY, ny=NY), open(OUT+("roads2_test.pkl" if BOX else "roads2.pkl"), "wb")); log("적음")
def pool_map(f, items, chunk):
    with get_context("fork").Pool(PROC) as p: return p.map(f, items, chunksize=chunk)
if __name__ == "__main__":
    PROC = int(sys.argv[1]) if len(sys.argv) > 1 else 4
    if "mid" in sys.argv:   # 땅까지 다듬은 뒤부터 이어서
        BOX = None; H = np.load(OUT+"height.npy"); q = pickle.load(open(OUT+"roads2_mid.pkl", "rb")); E, XY, NP, NY, n0 = (q[k] for k in ("E", "XY", "NP", "ny", "n0")); CUT = False; apart(E, .3); squeeze(E); solve(E); slimmed(E); squeeze(E); finish(); sys.exit()
    if "mouth" in sys.argv:   # 이미 만든 길에 교차로 어귀와 지하차도 덮개만 다시
        BOX = None; H = np.load(OUT+"height.npy"); R = pickle.load(open(OUT+"roads2.pkl", "rb")); E = R["E"]; mouths(E); rails.sag(E, log); under.pits(E, ground, log); under.sides(E, ground, log); under.dodge(E, ground, log); pickle.dump(R, open(OUT+"roads2.pkl", "wb")); log("적음"); sys.exit()
    if "taper" in sys.argv:   # 이미 만든 길에 폭만 다시
        BOX = None; H = np.load(OUT+"height.npy"); R = pickle.load(open(OUT+"roads2.pkl", "rb")); taper(R["E"]); pickle.dump(R, open(OUT+"roads2.pkl", "wb")); log("적음"); sys.exit()
    if "side" in sys.argv:   # 이미 만든 길에 옆 기울기만 고친다
        BOX = None; H = np.load(OUT+"height.npy"); R = pickle.load(open(OUT+"roads2.pkl", "rb")); sidelong(R["E"]); pickle.dump(R, open(OUT+"roads2.pkl", "wb")); log("적음"); sys.exit()
    if "again" in sys.argv:   # 이미 만든 길에 높이 맞춤만 한 번 더
        BOX = None; EXTRA = []; R = pickle.load(open(OUT+"roads2.pkl", "rb")); XY = np.array(R["nodes"], float); E = R["E"] = sever(R["E"], XY); R["nodes"] = np.vstack([XY, EXTRA]) if EXTRA else XY; CUT = True; solve(E); grade(E); CUT = False; solve(E); squeeze(E); slimmed(E); pickle.dump(R, open(OUT+"roads2.pkl", "wb")); log("적음"); sys.exit()
    R = pickle.load(open(OUT+"roads.pkl", "rb")); NY = R["ny"]; E = R["E"]; XY = np.array(R["nodes"], float);
    rails.lift(E); leash(E, XY)
    for i, e in enumerate(E): e["src"] = i
    for e in E: e["flat"] = bool(e["k"] <= 7 and not np.isfinite(np.asarray(e["y"], float)).any())   # 본디 땅에 붙은 길: 언덕은 깎고 낮은 곳은 돋운다
    for e in E: e["low"] = bool(e["k"] >= 4 and not e["link"] and not np.isfinite(np.asarray(e["y"], float)).any())   # 본디 땅에 붙은 작은 길: 비탈이 가팔라도 땅을 따른다
    for e in E:   # 지도에 차로 수가 본선만큼 잘못 적힌 진출입로
        if e["link"] and e["k"] <= 7 and e["w"] > 10.6: e["w"] = 10.6; e["n"] = min(e["n"], 3)
    lanes(E)
    BOX = [float(v) for v in os.environ["BOX"].split(",")] if "BOX" in os.environ else None   # 시험: 한 구역만
    if BOX: E = [e for e in E if BOX[0] < e["x"].mean() < BOX[1] and BOX[2] < e["z"].mean() < BOX[3] or e["k"] == 8 and ((BOX[0] < e["x"]) & (e["x"] < BOX[1]) & (BOX[2] < e["z"]) & (e["z"] < BOX[3])).any()]
    E = link_ends(E, XY)
    ba, bg = load("building", "coalesce(is_underground,false)=false and coalesce(min_height,0)<4.3", "class"); bg = shapely.make_valid(bg); ok = (shapely.area(bg) > 9) & ~np.isin(np.array([c or "" for c in ba["class"]], object), ["roof", "carport"]); bg = bg[ok]; bg = bg[shapely.intersects(bg, shapely.box(BOX[0], BOX[2], BOX[1], BOX[3]))] if BOX else bg
    M = json.load(open("/home/user/seoul-open-world/assets/world/monuments.json")); M = M if isinstance(M, list) else M["monuments"]; mb = [shapely.make_valid(shapely.polygons(b[0])) for m in M for b in m.get("blocks", []) if len(b[0]) > 2 and b[1] < 4]; NBG = len(bg); BG = np.r_[bg, np.array(mb, object)]; BT = shapely.STRtree(BG); log("건물", len(bg), "랜드마크 덩이", len(mb))
    EXTRA = []; E = trim_drives(E, XY); XY = np.vstack([XY, EXTRA]) if EXTRA else XY
    S = json.load(open("/home/user/seoul-open-world/assets/world/stream.json")); pts = np.array(S["p"], float)
    QUIET = shapely.STRtree([shapely.linestrings(pts).buffer(26)]); log("청계천 둘레는 가만히", np.round(shapely.bounds(QUIET.geometries[0])))
    CH, inc = chains(E); log("줄", len(CH), "간선", sum(map(len, CH)))
    CV = pool_map(curve, CH, 400); log("굽이")
    OFF = np.r_[0, np.cumsum([len(c["u"]) for c in CV])]; cat = lambda k: np.concatenate([c[k] for c in CV]); UQ, UN, UZ, UT, UE = cat("q"), cat("nr"), cat("z"), cat("tn"), cat("e"); UD = np.c_[UN[:, 1], -UN[:, 0]]
    ek, ew, el = np.array([e["k"] for e in E]), np.array([e["w"]/2 for e in E]), np.array([bool(e["link"]) for e in E]); UK, UH, UL = ek[UE], ew[UE], el[UE]; UC = np.repeat(np.arange(len(CV)), np.diff(OFF)); UG = ground(UQ[:, 0], UQ[:, 1])
    NS = np.nonzero((UK <= 5) & ~UL & np.r_[UC[1:] == UC[:-1], False])[0]; NT = shapely.STRtree(shapely.linestrings(np.stack([UQ[NS], UQ[NS+1]], 1)))
    PASS = 1; st = 60000; RY = np.concatenate(pool_map(rays, [(a, min(a+st, len(UQ))) for a in range(0, len(UQ), st)], 1)); log("둘레 재기", "좁은 자리", (np.minimum(RY[:, 0], RY[:, 1]) < UH).mean().round(3), "나란히 겹친 자리", (np.minimum(RY[:, 2], RY[:, 3]) < UH-.1)[UK <= 5].mean().round(3))
    ends = lambda i, f: (E[i]["a"], E[i]["b"]) if f else (E[i]["b"], E[i]["a"]); NODE = [(ends(*c[0])[0], ends(*c[-1])[1]) for c in CH]; INNER = [[ends(*q)[1] for q in c[:-1]] for c in CH]
    CROSS = {n for n, L in inc.items() if len(L) >= 3 and sum(E[i]["k"] <= 5 and not E[i]["link"] for i, _ in L) >= 3}
    ST = pool_map(settle, range(len(CH)), 400); log("폭과 높이"); spans = [(a, min(a+st, len(UQ))) for a in range(0, len(UQ), st)]; Q0, H0 = UQ, UH; lk = [c for c in range(len(CH)) if UL[OFF[c]:OFF[c+1]].any()]
    def moved(): sh_, pv_ = (np.concatenate([q[k] for q in ST]) for k in (1, 2)); return Q0+UN*sh_[:, None], pv_
    def resettle(ids, tag):
        for c in ids: CV[c]["s0"] = ST[c][1]
        for c, v in zip(ids, pool_map(settle, ids, 200)): ST[c] = v
        log(tag, len(ids))
    # 옆길이 비켜난 자리를 다시 재서 한 번 더 나눈다
    UQ = moved()[0]; NT = shapely.STRtree(shapely.linestrings(np.stack([UQ[NS], UQ[NS+1]], 1))); RY = np.concatenate(pool_map(rays, spans, 1)); resettle([c for c in range(len(CH)) if UK[OFF[c]] <= 5], "한 번 더 나누기")
    # 본선이 자리를 잡은 뒤에 진출입로를 그 바깥으로 비킨다
    PASS = 2
    for _ in range(2):
        q_, p_ = moved(); UQ, UH = q_, np.where(UL, H0, p_); NT = shapely.STRtree(shapely.linestrings(np.stack([UQ[NS], UQ[NS+1]], 1))); r2 = np.concatenate(pool_map(rays, spans, 1)); RY[UL, 2:4] = r2[UL, 2:4]; UH = H0; resettle(lk, "진출입로 비키기")
    NP = {}
    for ci in sorted(range(len(CH)), key=lambda c: -min(E[i]["k"] for i, _ in CH[c])):   # 큰길이 나중에 덮어쓴다
        if not INNER[ci]: continue
        c = CV[ci]; h, sh, pv, zs, ne = ST[ci]; t = c["gb"][1:-1]; p = np.c_[np.interp(t, c["g"], c["F"][:, 0]), np.interp(t, c["g"], c["F"][:, 1])]+np.c_[np.interp(t, c["u"], c["nr"][:, 0]), np.interp(t, c["u"], c["nr"][:, 1])]*np.interp(t, c["u"], sh)[:, None]; z = np.interp(t, c["u"], zs); x = np.interp(t, c["u"], ne.astype(float)) > .01
        for q, n in enumerate(INNER[ci]): NP[n] = (p[q], z[q], x[q])
    RES = pool_map(lay, range(len(CH)), 400); n0 = sum(len(e["x"]) for e in E); mv = []
    for r in RES:
        for i, w, v in r:
            e = E[i]; e["w"] = w; e.update(x=v["x"].astype("f4"), z=v["z"].astype("f4"), y=v["y"].astype("f4"), wv=v["wv"].astype("f4"), tun=v["tun"], br=v["br"])
    for e in E:
        if "wv" not in e: e["wv"] = np.full(len(e["x"]), e["w"], "f4")
        e.pop("idx", None)
    if BOX: pickle.dump(dict(E=[dict(e) for e in E], nodes=XY, ny=R["ny"]), open(OUT+"roads2_pre.pkl", "wb"))
    # 여기부터 쓰지 않는 큰 자료를 비운다: 높이를 푸는 일꾼들과 함께 메모리에 들어가야 한다
    KEEP = {"E", "XY", "NP", "NY", "R", "H", "MT", "n0"}
    for v in [k for k, q in globals().items() if k not in KEEP and (isinstance(q, np.ndarray) and q.nbytes > 1e6 or isinstance(q, (list, dict)) and len(q) > 3000 or isinstance(q, shapely.STRtree))]: del globals()[v]
    import gc, ctypes; gc.collect(); ctypes.CDLL("libc.so.6").malloc_trim(0); gc.freeze(); log("메모리 비움", int(open("/proc/self/statm").read().split()[1])*4//1024, "MB")
    MID = OUT+"roads2_mid.pkl"
    E = under.dip(under.shafts(E, log), ground, log); apart(E); rails.nudge(E, XY, NP, ground, log)
    EXTRA = []; E = sever(E, XY); XY = np.vstack([XY, EXTRA]) if EXTRA else XY
    if BOX: dense(E); CUT = True; level(E); slimmed(E); grade(E); CUT = False; dense(E); level(E); slimmed(E)
    else:
        CUT = True; solve(E); slimmed(E); grade(E); pickle.dump(dict(E=E, XY=XY, NP=NP, ny=R["ny"], n0=n0), open(MID, "wb")); log("중간 저장"); CUT = False; solve(E); slimmed(E); pickle.dump(dict(E=E, XY=XY, NP=NP, ny=R["ny"], n0=n0), open(MID, "wb")); log("중간 저장", sum(len(e["x"]) for e in E))
    apart(E, .3); squeeze(E)
    if not BOX: solve(E); slimmed(E); squeeze(E)   # 비킨 자리에 맞춰 높이를 한 번 더 맞춘다
    finish()
