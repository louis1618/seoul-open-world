"""찻길과 스스로 그리는 노선의 땅 위 선로가 부딪히지 않게 한다. 03b_shape가 부른다.
floor: 선로 위층으로 지나는 다리(청담대교, 영종대교 따위)의 가장 낮은 노면 높이. nudge: 가운데로 선로가 올라오는 길을 양옆으로 길게 비켜 준다."""
import json, zlib, heapq, os, numpy as np, shapely
from collections import defaultdict
HALF, UP, DOWN = 2.95, 6.6, 5.2   # 선로 가운데에서 열차가 닿지 않는 곳까지, 선로 위로 지나는 노면, 선로 밑으로 지나는 차의 높이
def segs():
    f = "/home/user/seoul-open-world/assets/world/metro.json.z"
    if not os.path.exists(f): return None
    A, B, YA, YB, N = [], [], [], [], []
    for l in json.loads(zlib.decompress(open(f, "rb").read()))["lines"]:
        if not l.get("own"): continue
        for t in l["tracks"]:
            p = np.cumsum(np.c_[t["x"], t["z"]].astype(float), 0)*.01; y = np.cumsum(np.array(t["y"], float))*.01; k = np.array([int(c) for c in t["t"]]); n = len(p); j = np.arange(n if l["loop"] else n-1); j = j[k[j] != 2]
            A.append(p[j]); B.append(p[(j+1) % n]); YA.append(y[j]); YB.append(y[(j+1) % n]); N += [l["name"]]*len(j)
    A, B, YA, YB = map(np.concatenate, (A, B, YA, YB)); return dict(a=A, b=B, ya=YA, yb=YB, n=np.array(N, object), t=shapely.STRtree(shapely.linestrings(np.stack([A, B], 1))))
R = segs()
def meet(p, tan, y, hw, more=0.):
    """길 점마다 가까운 선로 토막: (점, 옆으로 떨어진 거리(오른쪽 +), 선로 높이, 나란한 정도, 노선)"""
    a, b = R["t"].query(shapely.points(p), "dwithin", distance=hw+HALF+more)
    if not len(a): return (np.zeros(0, int),)+(np.zeros(0),)*3+(np.zeros(0, object),)
    d = R["b"][b]-R["a"][b]; t = np.clip(((p[a]-R["a"][b])*d).sum(1)/np.maximum((d**2).sum(1), 1e-9), 0, 1); q = R["a"][b]+d*t[:, None]-p[a]; ry = R["ya"][b]*(1-t)+R["yb"][b]*t; u = d/np.maximum(np.hypot(*d.T), 1e-6)[:, None]
    return a, q[:, 0]*-tan[a, 1]+q[:, 1]*tan[a, 0], ry, np.abs((u*tan[a]).sum(1)), R["n"][b]
def above(k, br, y, ry, par, line, p):
    """이 자리에서 길이 선로 위층인지"""
    box = (line == "7호선") & (p[:, 0] > 12140) & (p[:, 0] < 12660) & (p[:, 1] > -800) & (p[:, 1] < 430) & (k <= 1)   # 청담대교와 북단의 갈라지는 고가
    return box & (y > ry-3) | (line == "공항철도") & (k == 0) & br & (y > ry-3.5) & (par > .7) | (par < .7) & br & (y > ry-2)
def tang(p, first, last):
    a, b = np.where(first, np.arange(len(p)), np.arange(len(p))-1), np.where(last, np.arange(len(p)), np.arange(len(p))+1); d = p[b]-p[a]; return d/np.maximum(np.hypot(*d.T), 1e-6)[:, None]
def floor(p, tan, y, hw, k, br):
    """점마다 넘어야 하는 가장 낮은 노면 높이 (-inf면 상관없음)"""
    o = np.full(len(p), -np.inf)
    if R is None or not len(p): return o
    a, x, ry, par, line = meet(p, tan, y, hw, .4)
    if len(a): m = above(k[a], br[a], y[a], ry, par, line, p[a]); np.maximum.at(o, a[m], ry[m]+UP)
    return o
def nudge(E, XY, NP, ground, log):
    if R is None: return
    want = {}   # 간선 → 점마다 비킬 벡터
    def cut(e, i):   # 비킬 간선은 8 m마다 점을 둔다
        c = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"].astype(float)), np.diff(e["z"].astype(float))))]; t = np.unique(np.concatenate([np.linspace(c[j], c[j+1], int(np.ceil((c[j+1]-c[j])/8.))+1) for j in range(len(c)-1)]))
        if len(t) == len(c): return
        j = np.clip(np.searchsorted(c, t, "right")-1, 0, len(c)-2); f = np.clip((t-c[j])/np.maximum(c[j+1]-c[j], 1e-6), 0, 1); g = lambda v: v[j]*(1-f)+v[j+1]*f; near = np.where(f < .5, j, j+1); y = e["y"].astype(float); x_, z_ = g(e["x"].astype(float)), g(e["z"].astype(float)); a_, b_ = np.isfinite(y[j]), np.isfinite(y[j+1]); h = np.where(np.isfinite(y), y, ground(e["x"], e["z"])+.05)
        e.update(x=x_.astype("f4"), z=z_.astype("f4"), y=np.where(a_ & b_ | (f < 1e-9) & a_ | (f > 1-1e-9) & b_, g(h), np.nan).astype("f4"), wv=g(e["wv"].astype(float)).astype("f4"), tun=np.asarray(e["tun"])[near], br=np.asarray(e["br"])[near])
    n_ = far = 0
    for i, e in enumerate(E):
        if e["k"] > 6 or len(e["x"]) < 2 or not len(R["t"].query(shapely.LineString(np.c_[e["x"], e["z"]]), "dwithin", distance=float(e["wv"].max())/2+HALF)): continue
        cut(e, i); p = np.c_[e["x"], e["z"]].astype(float); f = np.zeros(len(p), bool); l = f.copy(); f[0] = l[-1] = True; tan = tang(p, f, l); y = np.where(np.isfinite(e["y"]), e["y"], ground(p[:, 0], p[:, 1])+.05); hw = e["wv"].astype(float)/2
        a, x, ry, par, line = meet(p, tan, y, hw)
        if not len(a): continue
        m = (par > .7) & (ry-y[a] < DOWN) & (ry-y[a] > -UP+.6) & ~np.asarray(e["tun"]).astype(bool)[a] & ~above(np.full(len(a), e["k"]), np.asarray(e["br"]).astype(bool)[a], y[a], ry, par, line, p[a])
        if m.sum() < 2: continue
        a, x = a[m], x[m]; c = hw[a]+HALF
        # 일방통행이면 가운데(왼쪽)의 선로를 피해 오른쪽으로. 선로가 뚜렷이 오른쪽에 있을 때만 왼쪽으로
        right = (x > hw[a]*.6).mean() < .8 if e["ow"] else x.mean() < 0
        s = np.zeros(len(p)); np.maximum.at(s, a, np.clip(x+c if right else c-x, 0, 12.)); s *= 1 if right else -1; want[i] = np.c_[-tan[:, 1], tan[:, 0]]*s[:, None]; n_ += 1; far = max(far, np.abs(s).max())
    if not want: return
    # 비킨 자리에서 길을 따라 서서히 제자리로: 멀어질수록 덜 비킨다. 마디를 함께 쓰는 길은 함께 옮긴다
    inc = defaultdict(list)
    for i, e in enumerate(E):
        if e["k"] <= 7 and len(e["x"]) > 1: inc[e["a"]].append((i, 0)); inc[e["b"]].append((i, -1))
    rate = lambda e: 1/14 if e["link"] else [1/25, 1/25, 1/18, 1/16, 1/10, 1/9, 1/6, 1/5][e["k"]]
    best = {}; Q = []; seen = set(want)
    for i, v in want.items():
        for j in np.nonzero(np.abs(v).sum(1) > 0)[0]: d = float(np.hypot(*v[j])); heapq.heappush(Q, (-d, i, int(j), tuple(v[j]/d)))
    while Q:
        d, i, j, u = heapq.heappop(Q); d = -d
        if best.get((i, j), (0,))[0] >= d: continue
        if i not in seen: cut(E[i], i); seen.add(i); j = 0 if j == 0 else len(E[i]["x"])-1
        best[i, j] = (d, u); e = E[i]; n = len(e["x"])
        for q in (j-1, j+1):
            if 0 <= q < n:
                w = d-rate(e)*float(np.hypot(e["x"][q]-e["x"][j], e["z"][q]-e["z"][j]))
                if w > .03 and best.get((i, q), (0,))[0] < w: heapq.heappush(Q, (-w, i, q, u))
        if j in (0, n-1):
            for i2, end in inc[e["a"] if j == 0 else e["b"]]:
                q = 0 if end == 0 else len(E[i2]["x"])-1
                if (i2, q) != (i, j) and best.get((i2, q), (0,))[0] < d: heapq.heappush(Q, (-d, i2, q, u))
    per = defaultdict(dict)
    for (i, j), (d, u) in best.items(): per[i][j] = (d, u)
    km = 0.
    for i, w in per.items():
        e = E[i]; n = len(e["x"]); v = np.zeros((n, 2))
        for j, (d, u) in w.items(): v[j] = d*np.array(u)
        # 꺾임을 녹인다 (끝점은 마디와 함께이므로 그대로)
        for _ in range(6):
            if n > 2: v[1:-1] = v[1:-1]*.5+(v[:-2]+v[2:])*.25
        if i in want:   # 녹이면서 모자라게 된 만큼은 되돌린다
            t = np.hypot(*want[i].T); s = np.hypot(*v.T); m = t > s; v[m] = want[i][m]
        e["x"] = (e["x"]+v[:, 0]).astype("f4"); e["z"] = (e["z"]+v[:, 1]).astype("f4"); km += .001*float(np.hypot(np.diff(e["x"]), np.diff(e["z"])).sum())
        for q, n_id in ((0, e["a"]), (-1, e["b"])):
            XY[n_id] = [e["x"][q], e["z"][q]]
            if n_id in NP: NP[n_id] = (np.array([e["x"][q], e["z"][q]], float),)+tuple(NP[n_id][1:])
    log("선로를 비킨 길", n_, "함께 옮긴 간선", len(per), "%.1f km" % km, "가장 멀리 %.1f m" % far)
