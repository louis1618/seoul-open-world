"""지하차도와 낮은 고가: 지도에 적힌 위아래(layers.py)대로 엇갈리는 두 길을 벌린다.

03_roads는 얕은 지하차도를 땅 위의 길로 펴 두었고, 층이 같게 적힌 고가는 들어 올리지 않았다. 그래서 두 길이 같은 높이로 서로를 뚫고 지나갔다.
여기서 아랫길은 땅 밑으로 내려 양옆이 트인 길(옹벽)과 덮인 상자로 만들고, 윗길이 다리인 곳은 윗길을 올린다."""
import pickle, numpy as np, shapely, scipy.sparse as sp
from collections import defaultdict, Counter
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
from common import *
NEED, ROOF, RAISE = 5.6, 4.9, 5.4   # 아랫길 노면에서 윗길 노면까지, 상자 천장의 높이, 고가를 올릴 때 벌릴 높이
GMIN = np.array([.045, .05, .055, .06, .07, .085, .10, .12]); GMAX = np.array([.09, .10, .12, .13, .14, .15, .17, .18]); GUP = np.array([.045, .05, .06, .07, .09, .11, .16, .20])
L = None
def book():
    global L
    if L is None:
        L = pickle.load(open(OUT+"layers.pkl", "rb")); E0 = pickle.load(open(OUT+"roads.pkl", "rb"))["E"]; L["line"] = [np.c_[e["x"], e["z"]].astype(float) if e["k"] <= 8 else None for e in E0]
        c = L["cross"]; a = np.array([(min(i, j), max(i, j), u if i < j else -u) for i, j, u, _, _ in c]); L["xy"] = np.array([(x, z) for *_, x, z in c]); k = a[:, 0]*10_000_000+a[:, 1]; o = np.argsort(k, kind="stable"); L["key"], L["sgn"], L["at"] = k[o], a[o, 2], L["xy"][o]
    return L
def order(sa, sb, x, z):
    """줄마다 (a가 위 1, 아래 -1, 모름 0)과 그 엇갈림까지의 거리. 두 길이 여러 번 엇갈리면 가까운 것을 본다"""
    B = book(); sa, sb = np.asarray(sa, np.int64), np.asarray(sb, np.int64); k = np.minimum(sa, sb)*10_000_000+np.maximum(sa, sb); p = np.searchsorted(B["key"], k); q = np.searchsorted(B["key"], k, "right"); s = np.zeros(len(k), int); d = np.full(len(k), np.inf)
    for w in range(int((q-p).max()) if len(k) else 0):
        i = np.minimum(p+w, len(B["key"])-1); r = np.hypot(B["at"][i, 0]-x, B["at"][i, 1]-z); m = (p+w < q) & (r < d); s = np.where(m, B["sgn"][i], s); d = np.where(m, r, d)
    return np.where(sa < sb, s, -s)*(sa != sb), d
def kinds(e):
    """점마다 지도에 적힌 종류 (0 땅, 1 다리, 2 굴). 길을 옮기고 나누었어도 본디 선에 비추어 읽는다"""
    B = book(); i = e.get("src", -1)
    if i < 0 or B["line"][i] is None: return np.zeros(len(e["x"]), int)
    t = np.asarray(B["lay"][i][1]); p = B["line"][i]
    if (t == t[0]).all(): return np.full(len(e["x"]), int(t[0]))
    c = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; s = shapely.line_locate_point(shapely.linestrings(p), shapely.points(np.c_[e["x"], e["z"]].astype(float))); j = np.clip(np.searchsorted(c, s, "right")-1, 0, len(c)-2); return np.maximum(t[j], t[j+1])*((t[j] == t[j+1]) | (np.minimum(s-c[j], c[j+1]-s) < .5)).astype(int)
def down(E, J, of, C, P, G, Y, K, TY, real, inc, H_, log):
    """아랫길을 갈림길까지 이어 모아, 덮인 곳은 깊이 두고 갈림길에서는 땅 높이로 올라오게 한다. 뺄 토막을 돌려준다"""
    run = set(); st = [(h[0], 0.) for h in H_]; best = {}
    while st:
        q, far = st.pop()
        if best.get(q, 1e9) <= far: continue
        best[q] = far; run.add(q); e = E[J[q]]
        for end, v in ((0, e["a"]), (1, e["b"])):
            o = [(p, z) for p, z in inc[v] if p != q]; me = TY[of[q] if end == 0 else of[q+1]-1]; f = 0. if (TY[of[q]:of[q+1]] == 2).any() else far+C[q][-1]
            if f > 300: continue
            if len(o) > 1: o = [(p, z) for p, z in o if me == 2 and TY[of[p] if z == 0 else of[p+1]-1] == 2]
            st += [(p, f) for p, _ in o if not real[of[p]:of[p+1]].any()]
    # 짧은 골목과 진입로가 갈림길 사이에서 내려갈 수 없으면 그 굴은 뺀다 (건물 지하 주차장으로 드는 길)
    R = sorted(run); vid = np.full(len(P), -1); nid = {}; N = 0
    for q in R:
        e = E[J[q]]
        for p in range(of[q], of[q+1]):
            v = e["a"] if p == of[q] else e["b"] if p == of[q+1]-1 else None
            if v is None: vid[p] = N; N += 1
            else:
                if v not in nid: nid[v] = N; N += 1
                vid[p] = nid[v]
    own = np.nonzero(vid >= 0)[0]; Gv = np.full(N, np.inf); np.minimum.at(Gv, vid[own], G[own]); kv = np.full(N, 9); np.minimum.at(kv, vid[own], K[own]); ty = np.zeros(N, bool); np.logical_or.at(ty, vid[own], TY[own] == 2)
    s = np.concatenate([np.arange(of[q], of[q+1]-1) for q in R]); l = np.maximum(np.hypot(*(P[s+1]-P[s]).T), .05); u, v = vid[s], vid[s+1]; net = lambda w: sp.csr_matrix((np.r_[w, w], (np.r_[u, v], np.r_[v, u])), shape=(N, N)); A = net(l); inrun = np.zeros(len(J), bool); inrun[R] = True
    term = np.array([i for w, i in nid.items() if any(not inrun[p] for p, _ in inc[w])], int)
    pt = [(vid[p], vid[q], t, y_, l_) for l_, p, q, t, y_, _ in H_]
    def field(M, src, off):   # min(off + 거리), 그리고 어느 샘에서 왔는지
        if not len(src): return np.full(N, np.inf), np.full(N, -1)
        lo_ = off.min()-1; W = sp.bmat([[M, None], [sp.csr_matrix((off-lo_, (np.zeros(len(src), int), src)), shape=(1, N)), sp.csr_matrix((1, 1))]]).tocsr(); return dijkstra(W, directed=True, indices=N)[:N]+lo_, None
    sr = np.array([p for p, q, *_ in pt]+[q for p, q, *_ in pt]); ln_ = lambda p, q: float(np.hypot(*(P[own[np.nonzero(vid[own] == p)[0][0]]]-P[own[np.nonzero(vid[own] == q)[0][0]]])))
    cc = sp.csgraph.connected_components(A, directed=False)[1]; most = np.full(N, NEED); np.maximum.at(most, cc[sr], Gv[sr]-np.array([y_ for *_, y_, _ in pt]*2)); most = most[cc]   # 이어진 지하차도에서 가장 깊은 곳
    dt = dijkstra(A, indices=term, min_only=True) if len(term) else np.full(N, np.inf); src = np.unique(np.r_[np.nonzero(ty)[0], sr]); ds = dijkstra(A, indices=src, min_only=True); dt = np.where(np.isfinite(dt), dt, 1e4)
    # 갈림길마다 거기까지 남은 길이에 맞춘 비탈. 점은 가장 가까운 갈림길의 비탈을 따른다
    if len(term): _, _, who = dijkstra(A, indices=term, min_only=True, return_predecessors=True)
    room = np.full(N+1, 1e4); room[term] = ds[term]; gx = GMAX[np.minimum(kv, 7)]; gn = GMIN[np.minimum(kv, 7)]
    # 갈림길에 들어선 차가 다 돌아 나갈 때까지(가로지르는 길의 반폭과 모퉁이)는 평평하게 두고 그 뒤부터 내려간다. 길이가 모자라면 남는 만큼만
    lip = np.zeros(N+1); w_ = {i: w for w, i in nid.items()}
    for i in term: o = [E[J[p]] for p, _ in inc[w_[int(i)]] if not inrun[p]]; lip[i] = min((max(float(np.asarray(e["wv"] if "wv" in e else e["w"]).max()) for e in o)/2+5. if len(inc[w_[int(i)]]) > 2 else 2.), 16.); lip[i] = np.clip(room[i]-4-most[i]/gx[i]*1.02, 0, lip[i])
    at_ = np.where(who >= 0, who, N) if len(term) else np.full(N, N); far = room[at_]-lip[at_]; gr = np.clip(most/np.maximum(far-6, 1), gn, gx)
    if len(term): dt = np.maximum(np.minimum(dt, field(A, term, -lip[term])[0]), 0)
    F, _ = field(net(l*(gr[u]+gr[v])/2), sr, np.array([y_ for *_, y_, _ in pt]*2))   # 엇갈림에서 올라오는 선
    dep = np.minimum(np.clip(NEED-gr*ds, 0, NEED), gx*dt); yv = np.minimum(Gv-dep, F); left = Gv[term]-yv[term]
    bad = {t for t, r_ in zip(term.tolist(), left) if r_ > .6}
    dead = np.array([i for w, i in nid.items() if len(inc[w]) == 1], int); stuck = {int(i) for i in dead if Gv[i]-yv[i] > .6}
    # 작은 길: 끝이 땅속이거나 갈림길이 너무 가까우면 뺀다
    drop = set()
    for h in H_:
        q = h[0]
        if K[of[q]] < 6: continue
        seen, st = {q}, [q]
        while st:
            c = st.pop(); e = E[J[c]]
            for w in (e["a"], e["b"]):
                o = [p for p, _ in inc[w] if p != c and inrun[p]]
                if len(inc[w]) == 2 and o and o[0] not in seen and K[of[o[0]]] >= 6: seen.add(o[0]); st.append(o[0])
        ends = {nid[w] for c in seen for w in (E[J[c]]["a"], E[J[c]]["b"])}
        if ends & (bad | stuck): drop |= {c for c in seen if (Gv[vid[of[c]:of[c+1]]]-yv[vid[of[c]:of[c+1]]] > 1.).any()}
    km = 0.; ug = 0; low = Counter()
    for q in R:
        e = E[J[q]]
        if q in drop: continue
        w = vid[of[q]:of[q+1]]; d_ = G[of[q]:of[q+1]]-yv[w]; m = d_ > .02
        if not m.any(): continue
        ny = np.where(m, np.minimum(yv[w], Y[of[q]:of[q+1]]), Y[of[q]:of[q+1]]); m = m | (np.asarray(e["tun"]).astype(bool) if e.get("ug") else False); e["y"] = ny.astype("f4"); e["tun"] = m.copy(); e["br"] = np.asarray(e["br"]).astype(bool) & ~m; e["ug"] = True; e["flat"] = e["low"] = False; ug += 1; c = C[q]; km += float(np.diff(c)[m[1:] & m[:-1]].sum())/1000; low[e["k"]] += 1
    # 갈림길이 가까워 다 올라오지 못한 자리: 그 갈림길에 닿은 다른 길도 조금 낮춘다
    lefts = {w: yv[i] for w, i in nid.items() if i in bad}; q_ = list(lefts); more = 0
    for w in q_:
        for p, z in inc[w]:
            if inrun[p] and p not in drop: continue
            e = E[J[p]]; r_ = Gv[nid[w]]-lefts[w]; c = C[p] if z == 0 else C[p][-1]-C[p]; d_ = np.clip(r_-GMAX[min(e["k"], 7)]*c, 0, None); m = d_ > .02
            if p in drop or not m.any(): continue
            yy = np.where(m, np.minimum(np.where(np.isfinite(e["y"]), e["y"], G[of[p]:of[p+1]]), G[of[p]:of[p+1]]-d_), e["y"]); e["y"] = yy.astype("f4"); e["flat"] = e["low"] = False; more += 1
    log("지하차도로 내린 길", ug, "%.1f km" % km, dict(sorted(low.items())), "뺀 작은 굴길", len(drop), "갈림길까지 낮아진 곳", len(bad), "그 옆길", more)
    return drop
def dip(E, ground, log):
    """겹겹이 지나는 곳(땅 위, 지하 1층, 지하 2층)은 위에서부터 차례로 내린다"""
    for turn in range(4):
        E, n = dip_(E, ground, log, turn)
        if not n: break
    return E
def dip_(E, ground, log, turn):
    J = [i for i, e in enumerate(E) if e["k"] <= 8 and len(e["x"]) > 1]; n = np.array([len(E[i]["x"]) for i in J]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([np.asarray(E[i][k]) for i in J]); P = np.c_[cat("x"), cat("z")].astype(float); y = cat("y").astype(float); G = ground(P[:, 0], P[:, 1])+.05; Y = np.where(np.isfinite(y), y, G); K = np.repeat([E[i]["k"] for i in J], n); TY = np.concatenate([kinds(E[i]) for i in J]); ugp = np.repeat([bool(E[i].get("ug")) for i in J], n); real = cat("tun").astype(bool) & ~ugp; BR = cat("br").astype(bool)
    inc = defaultdict(list)
    for q, i in enumerate(J):
        if E[i]["k"] <= 7: inc[E[i]["a"]].append((q, 0)); inc[E[i]["b"]].append((q, 1))
    C = [np.r_[0, np.cumsum(np.hypot(*np.diff(P[of[q]:of[q+1]], axis=0).T))] for q in range(len(J))]
    # 지금 자리에서 엇갈리는 곳
    g = np.array([shapely.linestrings(P[of[q]:of[q+1]]) for q in range(len(J))], object); a, b = shapely.STRtree(g).query(g, "intersects"); m = (a < b) & (K[of[a]]+K[of[b]] < 16); a, b = a[m], b[m]; X = shapely.intersection(g[a], g[b]); X, r = shapely.get_parts(X, return_index=True); ok = ~shapely.is_empty(X); X, r = X[ok], r[ok]; X = np.where(shapely.get_type_id(X) == 0, X, shapely.get_point(X, 0)); a, b = a[r], b[r]; xy = shapely.get_coordinates(X); SR = np.array([E[i].get("src", -1) for i in J])
    sg, d = order(SR[a], SR[b], xy[:, 0], xy[:, 1]); m = (sg != 0) & (d < 45); a, b, xy, sg, X = a[m], b[m], xy[m], sg[m], X[m]; hi, lo = np.where(sg > 0, a, b), np.where(sg > 0, b, a); sh, sl = shapely.line_locate_point(g[hi], X), shapely.line_locate_point(g[lo], X)
    def near(q, s): j = int(np.clip(np.searchsorted(C[q], s), 1, len(C[q])-1)); return of[q]+j-1, of[q]+j, float(np.clip((s-C[q][j-1])/max(C[q][j]-C[q][j-1], 1e-6), 0, 1))
    H_, S_, cnt = [], [], Counter()   # 내릴 자리 (아랫길, 앞뒤 점, 비율, 목표 높이), 올릴 자리
    for h, l, u, v in zip(hi, lo, sh, sl):
        p, q, t = near(h, u); yh = Y[p]*(1-t)+Y[q]*t; p2, q2, t2 = near(l, v); yl = Y[p2]*(1-t2)+Y[q2]*t2; under = max(TY[p2], TY[q2]) == 2 and K[p2] <= 7; rail = .4 if K[p] == 8 else 0.
        # 철길과 엇갈리는 자리는 높이를 푸는 동안에도 지킬 한도로 적어 둔다 (철길은 그 풀이에 들어 있지 않다): (x, z, 가장 낮은 노면, 가장 높은 노면)
        if K[p] == 8 and K[p2] <= 7 and under and not (real[p2] or real[q2]): E[J[l]].setdefault("lims", []).append((*(P[p2]*(1-t2)+P[q2]*t2), -np.inf, yh-NEED-rail))
        if K[p2] == 8 and K[p] <= 7 and TY[p2] != 2 and TY[q2] != 2: E[J[h]].setdefault("lims", []).append((*(P[p]*(1-t)+P[q]*t), yl+6.4, np.inf))
        if real[p2] or real[q2] or yh-yl > (NEED+rail if under else 5.0)-.35: cnt["이미 벌어짐"] += 1; continue
        if under: H_.append((l, p2, q2, t2, yh-NEED-rail, v)); cnt["밑으로"] += 1
        elif K[p] <= 7: S_.append((h, p, q, t, yl+(6.6 if K[p2] == 8 else RAISE))); cnt["위로"] += 1
        else: cnt["철길 밑 땅길"] += 1
    log("위아래로 벌릴 자리", dict(cnt))
    if not H_ and (not S_ or turn > 1): return E, 0
    drop = set()
    if H_: drop = down(E, J, of, C, P, G, Y, K, TY, real, inc, H_, log)
    # --- 위로: 온 길그물에 비탈로 퍼뜨린다 ---
    if S_:
        un = np.arange(len(P)); nd_ = {}
        for q, i in enumerate(J):
            if E[i]["k"] > 7: continue
            for w, p in ((E[i]["a"], of[q]), (E[i]["b"], of[q+1]-1)): un[p] = nd_.setdefault(w, un[p])
        s = np.setdiff1d(np.arange(len(P)-1), of[1:-1]-1); s = s[K[s] <= 7]; w = np.maximum(np.hypot(*(P[s+1]-P[s]).T), .05)*GUP[K[s]]; top = defaultdict(lambda: -1e9)
        for h, p, q, t, y_ in S_:
            for z in (p, q): top[un[z]] = max(top[un[z]], y_)
        i = np.array(list(top)); v = np.array([top[z] for z in i]); t0 = v.max()+1; M = sp.csr_matrix((np.r_[w, w, t0-v], (np.r_[un[s], un[s+1], np.full(len(i), len(P))], np.r_[un[s+1], un[s], i])), shape=(len(P)+1, len(P)+1)); U = (t0-dijkstra(M, directed=True, indices=len(P), limit=float(t0-v.min()+9))[:len(P)])[un]; U = np.where(np.isfinite(U), U, -1e9); c = 0
        for q, i in enumerate(J):
            e = E[i]; m = U[of[q]:of[q+1]] > np.maximum(np.where(np.isfinite(e["y"]), e["y"], G[of[q]:of[q+1]]), G[of[q]:of[q+1]])+.1
            if e["k"] > 7 or not m.any() or e.get("ug"): continue
            yy = np.where(np.isfinite(e["y"]), e["y"], G[of[q]:of[q+1]]); e["y"] = np.where(m, U[of[q]:of[q+1]], yy).astype("f4"); e["flat"] = e["low"] = False; c += 1
        log("고가로 올린 길", c, "자리", len(S_))
    dd = {J[q] for q in drop}
    return [e for i, e in enumerate(E) if i not in dd], len(H_)+len(S_)
def ribs(e):
    p = np.c_[e["x"], e["z"]].astype(float); t = np.gradient(p, axis=0) if len(p) > 1 else np.zeros_like(p); t /= np.maximum(np.hypot(*t.T), 1e-6)[:, None]; return p, t, np.c_[-t[:, 1], t[:, 0]]   # 자리, 앞쪽, 오른쪽
def turns(E, ground, add):
    """셋 넘게 만나는 땅 위 교차로마다 차가 도는 둥근 자리: 가운데, 반지름, 높이, 급, 다리인지"""
    D = {}
    for e in E:
        if e["k"] > 7 or len(e["x"]) < 2: continue
        t = np.asarray(e["tun"]).astype(bool); w = np.asarray(e["wv"], float)/2; b = np.asarray(e["br"]).astype(bool)
        for v, q in ((e["a"], 0), (e["b"], -1)):
            y = float(e["y"][q]) if np.isfinite(e["y"][q]) else float(ground(np.array([float(e["x"][q])]), np.array([float(e["z"][q])]))[0])+.05
            n = D.setdefault(v, [0, 0., 0., 0., 9, -1e9, False]); n[0] += 1; n[1], n[2] = float(e["x"][q]), float(e["z"][q]); n[3] = max(n[3], w[q]); n[4] = min(n[4], e["k"]); n[5] = max(n[5], y); n[6] |= bool(b[q])
    v = [n for n in D.values() if n[0] >= 3 and n[4] <= 6]; return np.array([[n[1], n[2]] for n in v]), np.array([n[3]+add for n in v]), np.array([n[5] for n in v]), np.array([n[4] for n in v]), np.array([n[6] for n in v])
def pits(E, ground, log):
    """높이를 다 푼 뒤: 지하차도마다 하늘이 트인 곳과 덮인 곳을 나누고, 곁의 지하차도와 벽 없이 붙은 쪽을 적는다"""
    U = [i for i, e in enumerate(E) if e.get("ug")]
    if not U: return
    import os; probe = [float(v) for v in os.environ["PROBE"].split(",")] if "PROBE" in os.environ else None
    A, B, HA, KS, YS, BR = [], [], [], [], [], []
    for e in E:
        if e["k"] > 9 or len(e["x"]) < 2: continue
        p = np.c_[e["x"], e["z"]].astype(float); y = np.where(np.isfinite(e["y"]), e["y"], ground(p[:, 0], p[:, 1])+.05); t = np.asarray(e["tun"]).astype(bool) if not e.get("ug") else np.zeros(len(p), bool); ok = ~(t[1:] | t[:-1]); w = np.asarray(e["wv"])/2 if "wv" in e else np.full(len(p), e["w"]/2)
        A.append(p[:-1][ok]); B.append(p[1:][ok]); HA.append(np.maximum(w[1:], w[:-1])[ok]); KS.append(np.full(ok.sum(), e["k"])); YS.append(np.minimum(y[1:], y[:-1])[ok]); b_ = np.asarray(e["br"]).astype(bool); BR.append((b_[1:] | b_[:-1])[ok])
    c_, r_, y_, k_, b_ = turns(E, ground, 2.0); A.append(c_); B.append(c_+[.01, 0.]); HA.append(r_); KS.append(k_); YS.append(y_); BR.append(b_); ND = sum(map(len, A))-len(c_)   # 모퉁이를 도는 자리도 위쪽 길이다
    A, B, HA, KS, YS, BR = map(np.concatenate, (A, B, HA, KS, YS, BR)); d = B-A; d /= np.maximum(np.hypot(*d.T), 1e-6)[:, None]; T = shapely.STRtree(shapely.linestrings(np.stack([A, B], 1))); km = [0., 0.]; thin = 0; shal = 0; Q = {}
    for i in U:
        e = E[i]; e["y"] = np.where(np.isfinite(e["y"]), e["y"], ground(e["x"].astype(float), e["z"].astype(float))+.05).astype("f4"); p, t, nr = ribs(e); c = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; s = np.linspace(0, c[-1], max(int(c[-1]), 1)+1); f = lambda v: np.interp(s, c, np.asarray(v, float)); q = np.c_[f(p[:, 0]), f(p[:, 1])]; y = f(e["y"]); G = ground(q[:, 0], q[:, 1])+.05; dep = G-y; h = f(e["wv"])/2; n = np.c_[f(nr[:, 0]), f(nr[:, 1])]; tn = np.c_[f(t[:, 0]), f(t[:, 1])]; must, want, big, slab, hard = (np.zeros(len(s), bool) for _ in range(5))
        for o in (-1., -.5, 0., .5, 1.):   # 비스듬히 지나는 자리에서는 벽의 바깥 모서리까지 덮는다
            z = q+n*((h+(.6 if abs(o) == 1 else 0.))*o)[:, None]; a, b = T.query(shapely.points(z), "dwithin", distance=17.); r = shapely.distance(shapely.points(z[a]), T.geometries[b])-HA[b]; par = (np.abs((tn[a]*d[b]).sum(1)) > .9) & (b < ND); k = KS[b]; up = (YS[b] > y[a]+2.7) & (~BR[b] | (YS[b] < G[a]+3.7)); m = up & (~par | (abs(o) < .6)); must[a[m & (r < .4)]] = True; hard[a[m & (r < .4) & ~BR[b]]] = True; big[a[m & (r < .4) & (k <= 4) & (b < ND)]] = True; want[a[m & (r < np.where((k >= 1) & (k <= 5) & (b < ND), 5.2, 1.8))]] = True   # 땅에서 높이 뜬 고가 밑은 덮지 않는다
        ty = kinds({**e, "x": q[:, 0], "z": q[:, 1]}) == 2; cov = must | (want | ty) & (dep > 5.0); g = np.nonzero(cov)[0]
        for u, v in zip(g[:-1], g[1:]):   # 덮인 곳 사이의 짧은 틈은 마저 덮는다
            if 1 < v-u < 26 and dep[u:v].min() > 4.6: cov[u:v] = True
            elif 1 < v-u < 48 and dep[u:v].min() > 4.6 and big[max(u-9, 0):u+1].any() and big[v:v+10].any(): cov[u:v] = True; slab[u:v] = True   # 교차로 한가운데: 뚫린 채 두지 않고 위에 차도를 깐다
        
        if probe and np.hypot(q[:, 0]-probe[0], q[:, 1]-probe[1]).min() < 12: log("살핌", i, e["nm"], "깊이", dep[::4].round(1), "꼭", must[::4].astype(int), "덮음", cov[::4].astype(int), "k", e["k"])
        pit = dep > .12; pit[1:-1] |= pit[:-2] & pit[2:]; cov &= pit; shal += int((must & (dep < 4.4)).sum()); cut = np.nonzero(np.diff(cov.astype(int)) != 0)[0]; ends = np.nonzero(np.diff(pit.astype(int)) != 0)[0]; mo = np.r_[2.5:15:2.5]; mo = np.r_[mo, c[-1]-mo]; mo = mo[(mo > 1) & (mo < c[-1]-1)]; mo = mo[np.interp(mo, s, dep) < 2.]; new = np.r_[s[cut]+.5*(s[1]-s[0]), s[ends]+.5*(s[1]-s[0]), mo]; new = new[np.abs(new[:, None]-c[None]).min(1) > .25] if len(new) else new; new = np.sort(new); new = new[np.r_[True, np.diff(new) > .25]] if len(new) else new
        ss = np.sort(np.r_[c, new]); jj = np.clip(np.searchsorted(c, ss, "right")-1, 0, len(c)-2); br = np.asarray(e["br"]).astype(bool); fl = lambda v: np.interp(ss, c, np.asarray(v, float)).astype("f4"); e.update(x=fl(e["x"]), z=fl(e["z"]), y=fl(e["y"]), wv=fl(e["wv"]), br=br[jj])
        mid = np.r_[(ss[1:]+ss[:-1])/2, ss[-1]]; near = lambda v: v[np.clip(np.rint(np.interp(mid, s, np.arange(len(s)))).astype(int), 0, len(s)-1)]; sp_, sc, sl = near(pit), near(cov), near(slab); sp_[-1] = sp_[-2]; sc[-1] = sc[-2]; sl[-1] = sl[-2]   # 토막마다: 파였는지, 덮였는지
        tun = sp_.copy(); tun[1:] |= sp_[:-1]; e["tun"] = tun; e["open"] = sp_ & ~sc; e["slab"] = sp_ & sl; e["keep"] = near(must) & sp_; e["hard"] = near(hard) & sp_; e["br"] = e["br"] & ~tun; e["jl"] = np.zeros(len(ss), bool); e["jr"] = np.zeros(len(ss), bool); L_ = np.diff(ss); km[0] += float(L_[(sp_ & ~sc)[:-1]].sum()); km[1] += float(L_[(sp_ & sc)[:-1]].sum())
        if not tun.any(): e["open"][:] = False
    jn = joins(E, U)
    log("지하차도 트인 곳 %.1f km, 덮인 곳 %.1f km" % (km[0]/1000, km[1]/1000), "천장이 낮은 m", shal, "맞붙은 토막", jn)
def joins(E, U):
    """나란한 두 지하차도가 1.5 m 안에서 맞붙은 쪽을 적는다(jl, jr). 돌려주는 값: 맞붙은 토막 수"""
    for i in U: E[i]["jl"][:] = False; E[i]["jr"][:] = False
    A, B, HA, YA, YB, ID = [], [], [], [], [], []
    for i in U:
        e = E[i]; p = np.c_[e["x"], e["z"]].astype(float); ok = e["open"][:-1]; A.append(p[:-1][ok]); B.append(p[1:][ok]); HA.append((np.maximum(e["wv"][1:], e["wv"][:-1])/2)[ok]); YA.append(e["y"][:-1][ok]); YB.append(e["y"][1:][ok]); ID.append(np.full(ok.sum(), i))
    A, B, HA, YA, YB, ID = map(np.concatenate, (A, B, HA, YA, YB, ID)); jn = 0
    if len(A):
        T = shapely.STRtree(shapely.linestrings(np.stack([A, B], 1)))
        for i in U:
            e = E[i]; ok = np.nonzero(e["open"][:-1])[0]
            if not len(ok): continue
            p = np.c_[e["x"], e["z"]].astype(float); m = (p[ok]+p[ok+1])/2; u = p[ok+1]-p[ok]; u /= np.maximum(np.hypot(*u.T), 1e-6)[:, None]; r = np.c_[-u[:, 1], u[:, 0]]; h = (e["wv"][ok]+e["wv"][ok+1])/4; y = (e["y"][ok]+e["y"][ok+1])/2
            for key, sd in (("jl", -1), ("jr", 1)):
                z = m+r*((h+.1)*sd)[:, None]; a, b = T.query(shapely.points(z), "dwithin", distance=14.); g = shapely.distance(shapely.points(z[a]), T.geometries[b])-HA[b]; w = B[b]-A[b]; l2 = np.maximum((w**2).sum(1), 1e-6); tt = ((z[a]-A[b])*w).sum(1)/l2; yy = YA[b]+(YB[b]-YA[b])*np.clip(tt, 0, 1); k = (ID[b] != i) & (g < 2.4) & (np.abs(yy-y[a]) < 1.5) & (tt > -.05) & (tt < 1.05); e[key][ok[np.unique(a[k])]] = True; jn += len(np.unique(a[k]))
    return jn
def sides(E, ground, log):
    """옹벽을 세우면 안 되는 쪽을 적는다(wl, wr): 갈라지고 합쳐지는 자리에서 옆 노면이 거의 같은 높이로 겹쳐 있으면 벽이 그 차도 한가운데에 선다"""
    A, B, HA, YA, YB, ID = [], [], [], [], [], []; U = [i for i, e in enumerate(E) if e.get("ug") and "open" in e]
    for i in U: E[i]["wl"] = np.zeros(len(E[i]["x"]), bool); E[i]["wr"] = np.zeros(len(E[i]["x"]), bool)
    if not U: return
    thin = bald = 0; bm = 0.; land = Land()
    for i in U:   # 두 파인 곳 사이의 얕은 토막이 덮인 상자로 남지 않게
        e = E[i]; p = np.c_[e["x"], e["z"]].astype(float); d = ground(p[:, 0], p[:, 1])+.05-e["y"]; t = np.asarray(e["tun"]).astype(bool); no = np.zeros(len(t), bool); m = no.copy(); ok = t[1:] & t[:-1] & ~e["open"][:-1]; m[:-1] = ok & ~e.pop("keep", no)[:-1] & (np.maximum(d[1:], d[:-1]) < 2.6); thin += int(m.sum()); ok &= ~e.pop("hard", no)[:-1]   # 다리는 제 상판이 있어 밑이 트여도 된다
        if ok.any():   # 위로 지나는 길이 없고 옆 땅이 천장보다 낮은 토막: 덮어 두면 흰 콘크리트 상자가 길가에 드러난다 (roads.rs의 bald와 같은 식)
            u = np.gradient(p, axis=0); u /= np.maximum(np.hypot(*u.T), 1e-6)[:, None]; r = np.c_[-u[:, 1], u[:, 0]]*(np.asarray(e["wv"])/2+.4)[:, None]; D = land(p[:, 0], p[:, 1])-e["y"]; side = np.minimum(land(*(p+r).T), land(*(p-r).T))-e["y"]; b_ = (D > 2.7) & (D < 8.5) & (side < np.minimum(np.minimum(4.9, D-.5)-.2, 3.2)); b_ = ok & (b_[1:] | b_[:-1]); l_ = np.hypot(*np.diff(p, axis=0).T); o = e["open"][:-1] | m[:-1] | b_
            g = np.nonzero(np.diff(np.r_[False, ok & ~o, False].astype(int)))[0]
            for a, b in zip(g[::2], g[1::2]):   # 새로 트인 곳 옆에 남은 짧은 덮개도 걷는다
                if l_[a:b].sum() < 6 and (a > 0 and o[a-1] or b < len(o) and o[b]) and (a > 0 and b_[a-1] or b < len(b_) and b_[b]): b_[a:b] = True
            m[:-1] |= b_; bald += int(b_.sum()); bm += float(l_[b_].sum())
        e["open"] = e["open"] | m
    log("얕은데 덮였던 토막", thin, "옆이 드러나 덮개를 걷은 토막", bald, "%.2f km" % (bm/1000), "맞붙은 토막", joins(E, U)); T0 = shapely.STRtree(shapely.box(*np.array([[E[i]["x"].min()-20, E[i]["z"].min()-20, E[i]["x"].max()+20, E[i]["z"].max()+20] for i in U]).T)); J = [i for i, e in enumerate(E) if e["k"] <= 7 and len(e["x"]) > 1]; J = [J[q] for q in np.unique(T0.query(shapely.linestrings(np.concatenate([np.c_[E[i]["x"], E[i]["z"]] for i in J]).astype(float), indices=np.repeat(np.arange(len(J)), [len(E[i]["x"]) for i in J])), "intersects")[0])]
    for i in J:
        e = E[i]; p = np.c_[e["x"], e["z"]].astype(float); y = np.where(np.isfinite(e["y"]), e["y"], ground(p[:, 0], p[:, 1])+.05); w = np.asarray(e["wv"])/2; A.append(p[:-1]); B.append(p[1:]); HA.append((w[1:]+w[:-1])/2); YA.append(y[:-1]); YB.append(y[1:]); ID.append(np.full(len(p)-1, i))
    c_, r_, y_, _, _ = turns(E, ground, 1.5); C0, R0 = c_, r_; A.append(c_); B.append(c_+[.01, 0.]); HA.append(r_); YA.append(y_); YB.append(y_); ID.append(np.full(len(c_), -1))   # 어귀의 낮은 벽이 교차로를 도는 자리를 막지 않게
    A, B, HA, YA, YB, ID = map(np.concatenate, (A, B, HA, YA, YB, ID)); T = shapely.STRtree(shapely.linestrings(np.stack([A, B], 1))); c = 0; m_ = 0.; CT = cKDTree(C0) if len(C0) else None
    for i in U:
        e = E[i]; ok = np.nonzero(e["open"][:-1])[0]
        if not len(ok): continue
        p = np.c_[e["x"], e["z"]].astype(float); u = p[ok+1]-p[ok]; L = np.hypot(*u.T); u /= np.maximum(L, 1e-6)[:, None]; r = np.c_[-u[:, 1], u[:, 0]]
        CN = np.atleast_2d(CT.query(p, k=min(3, len(C0)))[1].reshape(len(p), -1)) if len(C0) else None
        for key, sd in (("wl", -1), ("wr", 1)):
            hit = np.zeros(len(ok), int)
            for f in (.2, .5, .8):
                m = p[ok]*(1-f)+p[ok+1]*f; h = (e["wv"][ok]*(1-f)+e["wv"][ok+1]*f)/2; y = e["y"][ok]*(1-f)+e["y"][ok+1]*f; z = m+r*((h+.25)*sd)[:, None]; a, b = T.query(shapely.points(z), "dwithin", distance=14.); g = shapely.distance(shapely.points(z[a]), T.geometries[b])-HA[b]; w = B[b]-A[b]; tt = np.clip(((z[a]-A[b])*w).sum(1)/np.maximum((w**2).sum(1), 1e-6), 0, 1); yy = YA[b]+(YB[b]-YA[b])*tt
                k = (ID[b] != i) & (g < 0) & (np.abs(yy-y[a]) < 1.0); hit[np.unique(a[k])] += 1
                if len(C0): sh = ground(z[:, 0], z[:, 1])+.05-y < .55; hit[sh & (((z[:, None]-C0[CN[ok]])**2).sum(2) < (R0[CN[ok]]+4.5)**2).any(1)] += 1   # 교차로 바로 앞의 무릎 아래 벽은 도는 차를 막기만 한다
            e[key][ok[hit >= 2]] = True; c += int((hit >= 2).sum()); m_ += float(L[hit >= 2].sum())
    log("옹벽을 세우지 않을 쪽", c, "%.2f km" % (m_/1000))
def tidy(E, log):
    """앞뒤가 비어 있는데 혼자 남은 8 m 안짝의 가운데 턱이나 옹벽 토막은 차도에 놓인 덩어리로 보인다. 벽 없는 쪽으로 돌린다 (04_tiles가 부른다)"""
    n = 0
    for e in E:
        o = e.get("open")
        if o is None or not np.any(o) or len(e["x"]) < 4: continue
        s = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"].astype(float)), np.diff(e["z"].astype(float))))]; m = len(s)-1; o = np.asarray(o, bool)[:m]
        for jk, wk in (("jl", "wl"), ("jr", "wr")):
            for mid in (True, False):   # 먼저 가운데 턱, 그다음 옹벽
                j, w = np.asarray(e[jk], bool)[:m], np.asarray(e[wk], bool)[:m]; v = o & ~w & (j if mid else ~j); i = 0
                while i < m:
                    if not v[i]: i += 1; continue
                    q = i
                    while q < m and v[q]: q += 1
                    side = lambda t: 0 <= t < m and o[t] and (w[t] if not mid else True)   # 앞뒤가 트인 채 이어지는 자리만
                    if i > 0 and q < m and s[q]-s[i] < 8. and side(i-1) and side(q): e[jk][i:q] = False; e[wk][i:q] = w[i-1] | w[q]; n += int(w[i-1] | w[q])
                    i = q
    log("혼자 남은 지하차도 벽 토막", n)
def dodge(E, ground, log):
    """그래도 옹벽이 위쪽 차도의 가장자리를 파고드는 자리는 그 차도를 파고든 만큼 좁힌다. 차로 하나에 2.6 m는 남긴다"""
    A, B, H, Y0, Y1, I, J = [], [], [], [], [], [], []
    for i, e in enumerate(E):
        if e["k"] > 7 or len(e["x"]) < 2: continue
        p = np.c_[e["x"], e["z"]].astype(float); y = np.where(np.isfinite(e["y"]), e["y"], ground(p[:, 0], p[:, 1])+.05); t = np.asarray(e["tun"]).astype(bool); ok = np.nonzero(~(t[1:] & t[:-1]))[0]; w = np.asarray(e["wv"])/2
        A.append(p[ok]); B.append(p[ok+1]); H.append(np.minimum(w[ok+1], w[ok])); Y0.append(y[ok]); Y1.append(y[ok+1]); I.append(np.full(len(ok), i)); J.append(ok)
    A, B, H, Y0, Y1, I, J = map(np.concatenate, (A, B, H, Y0, Y1, I, J)); T = shapely.STRtree(shapely.linestrings(np.stack([A, B], 1))); Z, TY, N = [], [], []
    for i, e in enumerate(E):
        if not e.get("ug") or "open" not in e: continue
        p = np.c_[e["x"], e["z"]].astype(float); d = np.diff(p, axis=0); l = np.maximum(np.hypot(*d.T), 1e-6); n = np.c_[-d[:, 1], d[:, 0]]/l[:, None]
        for wk, jk, sd in (("wl", "jl", -1), ("wr", "jr", 1)):
            j = np.nonzero(np.asarray(e["open"][:-1]) & ~np.asarray(e[wk][:-1]) & ~np.asarray(e[jk][:-1]))[0]
            for f in (.1, .35, .65, .9): h = (e["wv"][j]*(1-f)+e["wv"][j+1]*f)/2+.4; Z.append(p[j]+d[j]*f+n[j]*(sd*h)[:, None]); TY.append(e["y"][j]*(1-f)+e["y"][j+1]*f); N.append(np.full(len(j), i))
    if not Z: return
    Z, TY, N = map(np.concatenate, (Z, TY, N)); G = ground(Z[:, 0], Z[:, 1])+.05; a, b = T.query(shapely.points(Z), "dwithin", distance=12.); q = shapely.distance(shapely.points(Z[a]), T.geometries[b]); w = B[b]-A[b]; t = ((Z[a]-A[b])*w).sum(1)/np.maximum((w**2).sum(1), 1e-6); yy = Y0[b]+(Y1[b]-Y0[b])*np.clip(t, 0, 1)
    m = (q < H[b]+.1) & (q > 1.) & (N[a] != I[b]) & (t > -.05) & (t < 1.05) & (yy > TY[a]+.3) & (yy < G[a]+1.); cut = {}
    for i, j, c in zip(I[b[m]], J[b[m]], q[m]-.1):
        for v in (j, j+1): cut[(i, v)] = min(cut.get((i, v), 99.), c)
    n_ = 0; mx = 0.
    for (i, v), c in cut.items():
        e = E[i]; lo = max(2.6*max(int(e["nl"] or 0) & 127, 1), 2.4); was = float(e["wv"][v]); new = max(2*c, min(lo, was), was*.62)
        if new < was-.02: e["wv"][v] = new; n_ += 1; mx = max(mx, was-new)
    log("옹벽을 비켜 좁힌 점", n_, "가장 많이 %.1f m" % mx)
def ramps(E, ground, log):
    """이웃한 길과 이어지는 마디에서 벼랑이 된 토막: 두 끝의 높이를 지키면서 급마다의 한도로 고르게 오르내리게 한다. 땅 밑으로 들어가면 지하차도로 적는다"""
    c0 = c1 = 0
    for e in E:
        if e["k"] > 7 or len(e["x"]) < 2: continue
        d = np.hypot(np.diff(e["x"].astype(float)), np.diff(e["z"].astype(float))); G = ground(e["x"].astype(float), e["z"].astype(float))+.05; y = np.where(np.isfinite(e["y"]), e["y"], G).astype(float); h = np.abs(np.diff(y))
        if not ((h > .4) & (h > .42*np.maximum(d, .5))).any(): continue
        s = np.r_[0, np.cumsum(d)]; t = np.unique(np.r_[s, np.arange(0, s[-1], 3.)]); f = lambda v: np.interp(t, s, np.asarray(v, float)); g = max({0: .06, 1: .08, 2: .10, 3: .12, 4: .16, 5: .18}.get(e["k"], .22), abs(y[-1]-y[0])/max(s[-1], 1)*1.02); v = f(y)
        lo, hi = np.maximum(y[0]-g*t, y[-1]-g*(t[-1]-t)), np.minimum(y[0]+g*t, y[-1]+g*(t[-1]-t)); v = np.clip(v, lo, hi)
        for _ in range(2):   # 가운데의 벼랑도 한도 안으로
            for i in range(1, len(v)): v[i] = min(v[i], v[i-1]+g*(t[i]-t[i-1]))
            for i in range(len(v)-2, -1, -1): v[i] = min(v[i], v[i+1]+g*(t[i+1]-t[i]))
            v = np.maximum(v, lo)
        gt = f(e["x"]); up = lambda a: np.interp(t, s, np.asarray(a).astype(float)) > .5; e.update(x=f(e["x"]).astype("f4"), z=f(e["z"]).astype("f4"), wv=f(e["wv"]).astype("f4"), y=v.astype("f4"), tun=up(e["tun"]), br=up(e["br"])); G = ground(e["x"].astype(float), e["z"].astype(float))+.05; c0 += 1
        if (G-v).max() > 1.2 and not (np.asarray(e["tun"]).any() and not e.get("ug")): e["ug"] = True; e["tun"] = G-v > .02; e["br"] = np.asarray(e["br"]) & ~e["tun"]; e["flat"] = e["low"] = False; c1 += 1
    log("벼랑을 편 길", c0, "그 가운데 파인 길로 바꾼 것", c1)
def shafts(E, log):
    """굴이나 지하차도 한가운데의 마디에 붙은 땅 위의 작은 길(비상구, 관리용 진입로)은 뺀다. 두면 큰길이 그 길을 만나러 솟는다"""
    inc = defaultdict(list)
    for i, e in enumerate(E):
        if e["k"] <= 7 and len(e["x"]) > 1: inc[e["a"]].append((i, 0)); inc[e["b"]].append((i, -1))
    ty = {}; low = lambda i, s: ty.setdefault(i, kinds(E[i]))[s] == 2; out = set()
    for v, q in inc.items():
        big = [(i, s) for i, s in q if E[i]["k"] <= 4]; wee = [i for i, s in q if E[i]["k"] >= 6 and not low(i, s)]
        if len(big) > 1 and wee and all(low(i, s) for i, s in big): out |= set(wee)
    log("굴 한가운데에 붙은 작은 길을 뺌", len(out)); return [e for i, e in enumerate(E) if i not in out]
