"""지하철 역과 선로를 게임이 읽는 꼴로 낸다 → assets/world/metro.json.z
선로의 자리와 역 순서, 출구 자리는 지도 그대로다. 땅속 역의 내부 도면은 공개된 자료가 없어, 흔한 서울 지하철역의 꼴
(대합실 한 층 아래 승강장, 상대식·섬식)을 실제 선로 간격과 출구 자리에 맞춰 짠다."""
import sys, os, json, zlib, pickle, re, collections, numpy as np, shapely, shapely.ops
from scipy.ndimage import gaussian_filter1d
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(__file__)); from common import *
import importlib; M29 = importlib.import_module("29_metro")
ground, clean, EN, REF = M29.ground, M29.clean, M29.en, M29.ref; SPts = [(clean(p[1]), p[3] or {}, M29.back(p[4]).centroid) for p in M29.P if p[0] in ("subway_station", "railway_station") and p[1]]
STEP = 6.0      # 선로 점 사이
EDGE = 1.62     # 선로 가운데에서 승강장 끝까지
PLAT = 1.10     # 레일에서 승강장 바닥까지
WIDE = 4.6      # 상대식 승강장 폭
BAY = 3.3       # 벽 뒤 계단칸 폭
# 지선이 갈라지는 역: 지선 승강장을 본선 아래층, 갈라진 쪽으로 조금 비켜 놓는다
DEEP = {("5m", "강동"): 9.5, ("2b", "신도림"): 4.0}; AWAY = {("5m", "강동"): -200, ("2b", "신도림"): 190}
def arc(p): return np.r_[0, np.cumsum(np.hypot(*np.diff(p[:, :2], axis=0).T))]
def unfold(tr):
    """지도의 선로가 갔다가 되돌아오는 자리(측선과 이어진 곳)를 잘라 낸다"""
    xy, ty, D = np.asarray(tr[0], float), np.asarray(tr[1]), tr[4]; s = arc(xy); n = max(int(s[-1]/3), 2); q = np.linspace(0, s[-1], n+1); p = np.c_[np.interp(q, s, xy[:, 0]), np.interp(q, s, xy[:, 1])]; T_ = cKDTree(p); keep = np.ones(n+1, bool); i = 0; h = tangent(p)
    while i <= n:
        j = [k for k in T_.query_ball_point(p[i], 7.0) if 20 < k-i < 270 and h[k]@h[i] > .3 or 12 < k-i < 270 and h[k]@h[i] < -.8]
        if j: k = max(j); keep[i+1:k] = False; i = k
        else: i += 1
    if keep.all(): return tr
    K = np.nonzero(keep)[0]; ny = np.interp(q, s, D["y"])[K]; ty_ = ty[np.clip(np.searchsorted(s, q[K]), 0, len(ty)-1)]; N_ = cKDTree(p[K]); stops = [(int(N_.query(xy[i])[1]), nm) for i, nm in tr[3]]
    return (p[K], ty_, tr[2], stops, dict(D, y=ny))
def smooth(tr, loop, need=0.0):
    """지도의 꺾은선을 기차가 부드럽게 달릴 곡선으로"""
    if not loop: tr = unfold(tr)
    xy, ty, D = np.asarray(tr[0]), np.asarray(tr[1]), tr[4]; s = arc(xy); n = max(int(s[-1]/STEP), 4); q = np.linspace(0, s[-1], n+1); c = np.c_[np.interp(q, s, xy[:, 0]), np.interp(q, s, xy[:, 1]), np.interp(q, s, D["y"])]
    t = ty[np.clip(np.searchsorted(s, q), 0, len(ty)-1)]; mode = "wrap" if loop else "nearest"
    if loop: c = c[:-1]; t = t[:-1]
    d = c[:, :2]-gaussian_filter1d(c[:, :2], 2.6, axis=0, mode=mode); g = c-np.c_[d-gaussian_filter1d(d, 2.6, axis=0, mode=mode), np.zeros(len(c))]   # 두 번 걸러 굽은 곳이 안쪽으로 줄지 않는다
    g[:, 2] = gaussian_filter1d(c[:, 2], 3.0, mode=mode)
    if not loop: g[0], g[-1] = c[0], c[-1]
    S = [q[np.clip(np.searchsorted(q, s[i]-STEP/2), 0, len(g)-1)] for i, _ in tr[3]]
    if not loop and S:   # 종점: 열차가 다 들어설 만큼 선로를 곧게 잇는다
        for e in (0, 1):
            k = int(np.ceil(max(need-(S[0] if e == 0 else q[-1]-S[-1]), 0)/STEP))
            if not k: continue
            d = (g[0]-g[5] if e == 0 else g[-1]-g[-6]); d = np.r_[d[:2]/np.hypot(*d[:2])*STEP, 0.0]; o = (g[0] if e == 0 else g[-1])+d*np.arange(1, k+1)[:, None]
            if e == 0: g = np.r_[o[::-1], g]; t = np.r_[np.full(k, t[0]), t]; S = [s_+k*STEP for s_ in S]; q = np.r_[q, q[-1]+k*STEP]
            else: g = np.r_[g, o]; t = np.r_[t, np.full(k, t[-1])]
    return g, t, [(float(a), n) for a, (_, n) in zip(S, tr[3])]
UG = np.load(OUT+"ug.npy").astype(float) if os.path.exists(OUT+"ug.npy") else np.zeros((0, 4))   # 지하차도 (29_metro.py)
def beneath(c, r=70.):
    """이 둘레에 지하차도가 지나면 대합실 바닥이 있을 수 있는 가장 높은 자리"""
    m = np.hypot(UG[:, 0]-c[0], UG[:, 1]-c[1]) < r+UG[:, 3]; return [float(UG[m, 2].min())-3.9] if m.any() else []
def roof(c, ex):
    """땅속 역의 선로가 이보다 높으면 대합실이 땅이나 출구 계단 위로 솟는다"""
    lid = float(ground(np.array([c[0]]), np.array([c[1]]))[0]); near = [float(ground(e[1], e[2])) for e in ex if e[5] and np.hypot(e[1]-c[0], e[2]-c[1]) < 450]; return min([lid-4.4]+beneath(c)+[g-3.135 for g in near if g > lid-7])-PLAT-3.75
def tangent(p, loop=False):
    d = np.roll(p, -1, 0)-np.roll(p, 1, 0) if loop else np.gradient(p, axis=0); return d/np.maximum(np.hypot(*d.T), 1e-6)[:, None]
right = lambda d: np.stack([-d[..., 1], d[..., 0]], -1)   # z가 남쪽: 앞이 북이면 오른쪽은 동
def main():
    L = pickle.load(open(OUT+"metro/deep.pkl", "rb")); exits = collections.defaultdict(list)
    for l in open(OUT+"metro/exits.tsv", encoding="utf8"):
        q = l.split("\t"); exits[q[0]].append((q[1], float(q[2]), float(q[3]), float(q[4]), float(q[5]), q[6] == "1"))
    lines, sites = [], []
    for li, l in enumerate(L):
        loop = bool(l["tr"][0][4]["loop"]); T = [smooth(t, loop, l["cars"]*CLEN.get(l["id"], 20.0)/2+26) for t in l["tr"]]; own = l["id"] in M29.OWN
        # 나란한 두 줄의 사이를 고르게: 역에서는 승강장 꼴에 맞추고, 그 밖에서도 열차가 스치지 않게
        P = [t[0].copy() for t in T]; K = [cKDTree(t[0][:, :2]) for t in T]; near = []
        for a in (0, 1):
            d, j = K[1-a].query(P[a][:, :2]); near.append((d, j))
        st = []
        for s0, n in T[0][2]:
            m = [q for q in T[1][2] if q[1] == n]; sa = arc(P[0]); i = int(np.searchsorted(sa, s0).clip(0, len(P[0])-1))
            if m:   # 반대쪽 정차 위치가 멀면 둘 다 열차 머리 자리다: 가운데가 역의 가운데
                sb = arc(P[1]); jb = int(np.searchsorted(sb, m[0][0]).clip(0, len(P[1])-1)); k = int(K[0].query(P[1][jb, :2])[1]); ds = sa[k]-sa[i]
                if loop and abs(ds) > sa[-1]/2: ds -= np.sign(ds)*sa[-1]
                if 25 < abs(ds) < 260 and np.hypot(*(P[0][k, :2]-P[1][jb, :2])) < 40: i = int(np.searchsorted(sa, (sa[i]+ds/2) % sa[-1] if loop else sa[i]+ds/2).clip(0, len(P[0])-1))
            if (l["id"], n) in AWAY: i = int(np.searchsorted(sa, sa[i]+AWAY[l["id"], n]).clip(0, len(P[0])-1))
            st.append((i, n))
        gap = near[0][0].copy(); pair = gap < 26; half = np.full(len(P[0]), np.nan); form = {}
        for i, n in st:
            c = float(np.median(gap[np.clip(np.arange(i-8, i+9), 0, len(gap)-1)])); f = "side" if c < 9.5 or c > 40 else "island"; form[n, i] = (f, c)
        if own:
            sa = arc(P[0]); want = np.clip(gap/2, 2.0, None); w = np.zeros(len(sa)); v = np.zeros(len(sa))
            for i, n in st:
                f, c = form[n, i]
                if c > 26: continue
                h = 2.12 if f == "side" else max(c/2, 6.0); ds = np.abs(sa-sa[i]); ds = np.minimum(ds, sa[-1]-ds) if loop else ds; L_ = l["cars"]*10+14; k = 1-np.clip((ds-L_)/90, 0, 1); k = k*k*(3-2*k); m = k > w; w[m] = k[m]; v[m] = h
            tgt = want*(1-w)+v*w; tgt = gaussian_filter1d(tgt, 2.0, mode="wrap" if loop else "nearest"); j = near[0][1]; mid = (P[0][:, :2]+P[1][j, :2])/2; r0 = right(tangent(P[0][:, :2], loop)); sg = np.sign(((P[1][j, :2]-P[0][:, :2])*r0).sum(1)); ok = pair & (sg != 0); u = np.where(ok, 1.0, 0.0); u = gaussian_filter1d(u, 4.0)*u
            new = mid-r0*(sg*tgt)[:, None]; P[0][:, :2] += (new-P[0][:, :2])*u[:, None]
            jj = near[1][1]; dd = near[1][0] < 26; r1 = right(tangent(P[1][:, :2], loop)); mid1 = (T[1][0][:, :2]+T[0][0][jj, :2])/2; s1 = np.sign(((T[0][0][jj, :2]-T[1][0][:, :2])*r1).sum(1)); ok = dd & (s1 != 0); u = np.where(ok, 1.0, 0.0); u = gaussian_filter1d(u, 4.0)*u
            new = mid1-r1*(s1*tgt[jj])[:, None]; P[1][:, :2] += (new-P[1][:, :2])*u[:, None]
            for a in (0, 1): P[a][:, :2] = gaussian_filter1d(P[a][:, :2], 1.2, axis=0, mode="wrap" if loop else "nearest") if loop else np.r_[P[a][:1, :2], gaussian_filter1d(P[a][:, :2], 1.2, axis=0, mode="nearest")[1:-1], P[a][-1:, :2]]
        if own:   # 역 구간의 선로는 수평이다: 두 선로를 같은 높이로 펴고 150 m에 걸쳐 제 기울기로 돌아간다
            Z = [p[:, 2].copy() for p in P]; W = [np.zeros(len(p)) for p in P]; V = [np.zeros(len(p)) for p in P]; KK = [cKDTree(p[:, :2]) for p in P]
            for i, n in st:
                at_ = [i, int(KK[1].query(P[0][i, :2])[1])]; both = KK[1].query(P[0][i, :2])[0] < 60; q_ = []
                for a in (0, 1) if both else (0,):
                    sa = arc(P[a]); ds = np.abs(sa-sa[at_[a]]); ds = np.minimum(ds, sa[-1]-ds) if loop else ds; q_.append(ds)
                L_ = l["cars"]*CLEN.get(l["id"], 20.0)/2+12; y_ = float(np.mean([Z[a][ds < L_].mean() for a, ds in enumerate(q_)])); top = roof(P[0][i, :2], exits.get(n, [])) if T[0][1][i] == 2 else 1e9; y_ > top+.5 and print("낮춤", l["id"], n, round(y_-top, 1)); far_ = 150+26*max(y_-top, DEEP.get((l["id"], n), 0), 0); y_ = min(y_, top)-DEEP.get((l["id"], n), 0)
                for a, ds in enumerate(q_): k = 1-np.clip((ds-L_)/far_, 0, 1); k = k*k*(3-2*k); m = k > W[a]; W[a][m] = k[m]; V[a][m] = y_
            for a in (0, 1): P[a][:, 2] = Z[a]*(1-W[a])+V[a]*W[a]
        K = [cKDTree(p[:, :2]) for p in P]; tracks = []
        for a in (0, 1): tracks.append(dict(p=P[a], t=T[a][1], s=arc(P[a]), stops=[]))
        for i, n in st:
            p0 = P[0][i, :2]; f, c = form[n, i]; near_b = K[1].query(p0); jb = int(near_b[1]) if near_b[0] < 60 else None
            for a, k in ((0, i), (1, jb)):
                if k is None: continue
                t = tracks[a]; d = tangent(t["p"][:, :2], loop)[k]; o = P[1-a][K[1-a].query(t["p"][k, :2])[1], :2]-t["p"][k, :2]; toward = float(o@right(d)); side = (1 if toward > 0 else -1)*(1 if f == "island" else -1); t["stops"].append([round(float(t["s"][k]), 1), n, side])
            sites.append(dict(line=li, name=n, i=i, j=jb, form=f, gap=round(c, 1), type=int(T[0][1][i]), own=own))
        for t in tracks: t["stops"].sort()
        lines.append(dict(id=l["id"], name=l["name"], en=l["en"], color=list(l["color"]), cars=l["cars"], own=own, loop=loop, tracks=tracks))
    return lines, sites, exits
def save(lines, sites, plans):
    q = lambda a, k=100: [int(round(float(v)*k)) for v in a]
    J = dict(lines=[dict(id=l["id"], name=l["name"], en=l["en"], color=l["color"], cars=l["cars"], own=l["own"], loop=l["loop"], tracks=[dict(x=q(np.diff(t["p"][:, 0], prepend=0)), z=q(np.diff(t["p"][:, 1], prepend=0)), y=q(np.diff(t["p"][:, 2], prepend=0)), t="".join(map(str, t["t"])), stops=t["stops"]) for t in l["tracks"]]) for l in lines], stations=plans)
    b = json.dumps(J, ensure_ascii=False, separators=(",", ":")).encode(); open(os.path.join(os.path.dirname(__file__), "../assets/world/metro.json.z"), "wb").write(zlib.compress(b, 9)); print("metro.json.z", len(b)//1024, "KB →", os.path.getsize(os.path.join(os.path.dirname(__file__), "../assets/world/metro.json.z"))//1024, "KB")
CLEN = {"UI": 14.2, "SL": 9.8, "GG": 17.6}      # 한 량의 길이 (그 밖은 20 m)
SLOPE = .60     # 계단 기울기
def strip(axis, u0, u1, v0, v1, n=None):
    """굽은 역의 축을 따라 놓은 띠 모양 다각형"""
    u = np.linspace(u0, u1, max(2, int(abs(u1-u0)/3)+1)) if n is None else np.linspace(u0, u1, n); a, b = axis(u, np.full(len(u), v0)), axis(u, np.full(len(u), v1)); return shapely.Polygon(np.r_[a, b[::-1]]).buffer(0)
def frame(l, s):
    """역 가운데를 0으로 하는 축: (u, v) → 자리. 레일 높이도 함께. 선로가 하나뿐인 역(6호선 응암순환)은 그 양옆이 승강장이다"""
    a, b = l["tracks"]; i = s["i"]; n = len(a["p"]); k = np.arange(i-34, i+35); k = k % n if l["loop"] else k[(k >= 0) & (k < n)]; q = a["p"][k]; T_ = cKDTree(b["p"][:, :2]); d, j = T_.query(q[:, :2]); o = b["p"][j]; ok = d < 40; m = np.where(ok[:, None], (q+o)/2, q); g = np.where(ok, d/2, 0.0); c = int(np.nonzero(k == (i % n))[0][0]); u = arc(m); u -= u[c]; dr = tangent(m[:, :2]); r = right(dr); flip_ = float((o[c, :2]-q[c, :2])@r[c]) > 0   # a가 왼쪽이면 참
    def axis(uu, vv): uu = np.atleast_1d(uu); x = np.interp(uu, u, m[:, 0])+np.interp(uu, u, r[:, 0])*vv; z = np.interp(uu, u, m[:, 1])+np.interp(uu, u, r[:, 1])*vv; return np.c_[x, z]
    return axis, u, m, dr, r, g, bool(flip_)
def fold(ax, v, hw, sg, rise, Lp, Uc, isl):
    """깊은 역의 에스컬레이터: 한 번에 못 오르면 두 줄을 번갈아 접어 오른다"""
    room = Lp*.62; n = int(np.ceil(rise/SLOPE/(room-6))); n += (n+1) % 2 if n > 1 else 0   # 홀수 번이면 위아래 끝이 서로 반대쪽이다
    leg = rise/n/SLOPE; u0 = min(Lp/2-6, leg/2+3); u1 = u0-leg; s_ = np.sign(v) if v else 1.0; lane = [v, v+s_*(2*hw+.5)] if not isl else [v, v]
    if isl and n > 1: return None
    if u1 < -Uc+13: return None
    legs = []; P = lambda u, k: ax(np.array([sg*u]), np.array([lane[k % 2]]))[0]
    for k in range(n): a, b = (P(u0, k), P(u1, k)) if k % 2 == 0 else (P(u1, k), P(u0, k)); legs.append((a, b, rise*k/n, rise*(k+1)/n))
    a, b, *_ = legs[-1]; d = (b-a)/np.hypot(*(b-a)); body = shapely.unary_union([shapely.LineString([a, b]).buffer(hw+.4, cap_style="flat") for a, b, *_ in legs]); return dict(legs=legs, body=body, hw=hw, bay=(sg*u0, sg*u1, v, hw), top=(b, d))
def dodge(a, goal, block, far=320):
    """막힌 곳을 돌아가는 통로: 1.5 m 칸에서 가장 짧은 길을 찾고 곧게 편다"""
    import rasterio.features, rasterio.transform; from skimage.graph import MCP_Geometric
    B = shapely.unary_union([goal, shapely.Point(a).buffer(5)]).bounds; pad = 45.0; g = 1.5; x0, z0 = B[0]-pad, B[1]-pad; nx, nz = int((B[2]-B[0]+2*pad)/g), int((B[3]-B[1]+2*pad)/g)
    if nx*nz > 1500000 or goal.is_empty: return None
    tf = rasterio.transform.Affine(g, 0, x0, 0, g, z0); bl = rasterio.features.rasterize([block], (nz, nx), transform=tf, all_touched=True) if not block.is_empty else np.zeros((nz, nx)); gl = rasterio.features.rasterize([goal], (nz, nx), transform=tf)
    cost = np.where(bl > 0, -1.0, 1.0); c = (int((a[1]-z0)/g), int((a[0]-x0)/g)); cost[c] = 1.0; ends = np.argwhere((gl > 0) & (cost > 0))
    if not len(ends): return None
    m = MCP_Geometric(cost); acc, _ = m.find_costs([c]); v = acc[ends[:, 0], ends[:, 1]]; k = int(v.argmin())
    if not np.isfinite(v[k]) or v[k] > far/1.5: return None
    q = np.array(m.traceback(tuple(ends[k])), float); pts = np.c_[x0+(q[:, 1]+.5)*g, z0+(q[:, 0]+.5)*g]; pts[0] = a; keep = [0]; i = 0; thin = block.buffer(-.4)
    while i < len(pts)-1:   # 눈에 보이는 가장 먼 점으로 바로 간다
        j = len(pts)-1
        while j > i+1 and shapely.LineString([pts[i], pts[j]]).intersects(thin): j -= 1
        keep.append(j); i = j
    return shapely.LineString(pts[keep]).buffer(1.9, join_style="mitre")
def plan(lines, group, exits, name, uf=1.0, ab=4.2):
    """이름이 같은 역 하나의 도면"""
    S_ = []; log = []
    for s in group:
        l = lines[s["line"]]; axis, u, m, dr, r, g, fl = frame(l, s); Lp = l["cars"]*CLEN.get(l["id"], 20.0)+4; w = np.abs(u) < Lp/2+2; yr = float(m[w, 2].mean()); h = float(np.median(g[np.abs(u) < Lp/3])); gy = ground(m[w, 0], m[w, 1])
        S_.append(dict(s=s, l=l, axis=axis, u=u, m=m, dr=dr, r=r, h=h, Lp=Lp, yr=yr, yp=yr+PLAT, gy=gy, fl=fl))
    kind = S_[0]["s"]["type"]; ex = [e for e in exits if any(np.hypot(e[1]-q["m"][len(q["u"])//2, 0], e[2]-q["m"][len(q["u"])//2, 1]) < 620 for q in S_)]
    if kind == 2:
        lid = min(float(q["gy"].min()) for q in S_); S_ = [q for q in S_ if q["s"]["type"] == 2]; need = max(q["yp"]+3.62 for q in S_); ye = [float(ground(e[1], e[2]))-3.135 for e in ex if e[5]]; y = max(need, min([lid-4.4]+ye+[v for q in S_ for v in beneath(q["m"][len(q["u"])//2])])-.05); H = 3.0
    elif kind == 1: S_ = [q for q in S_ if q["s"]["type"] == 1]; y = min(q["yr"] for q in S_)-5.7; H = 3.3
    else: S_ = [q for q in S_ if q["s"]["type"] == 0]; y = max(q["yr"] for q in S_)+6.4; H = 3.3
    halls, paid, holes, stairs, sites, gates, cols, busy, doors = [], [], [], [], [], [], [], [], []
    foot = [strip(q["axis"], -q["Lp"]/2-6, q["Lp"]/2+6, -(q["h"]+EDGE+WIDE+.8), q["h"]+EDGE+WIDE+.8) if q["s"]["form"] == "side" else strip(q["axis"], -q["Lp"]/2-6, q["Lp"]/2+6, -(q["h"]+2.6), q["h"]+2.6) for q in S_]
    for qi, q in enumerate(S_):
        ax, Lp, h, isl = q["axis"], q["Lp"], q["h"], q["s"]["form"] == "island"; rise = abs(y-q["yp"]); run = rise/SLOPE; Uc = float(np.clip(Lp*.36, 26, 70))*uf; vi = h+EDGE+WIDE; paidv = max(h+2.4, 6.2) if isl else (vi+BAY+.6 if kind != 1 else 9.0); side = 4.2 if kind == 2 else 0.0
        if kind != 2: Uc = min(Uc, 34.0)
        Lp0, Uc0 = Lp, Uc; was = [len(o) for o in (busy, stairs, holes)]; good = 0
        for more in range(5):   # 모든 승강장에 계단이 날 때까지 대합실과 승강장을 함께 늘려 본다
            if more == 4: more = good
            Uc = Uc0+13*more; Lp = q["Lp"] = Lp0+26*more; mine = []
            for o, k_ in zip((busy, stairs, holes), was): del o[k_:]
            lanes = [(0.0, 1.75)] if isl else [(-(vi+BAY/2+.05), BAY/2-.12), (vi+BAY/2+.05, BAY/2-.12)]
            for v, hw in lanes:
                for sg in (-1, 1):
                    # 아래는 승강장 끝 쪽, 위는 가운데 쪽. 다른 노선의 승강장과 겹치면 옮겨 본다
                    best = None
                    for top in np.r_[np.arange(Uc-19, 2.4, -2.0), [1.5]]:
                        ub = top+run
                        if ub+3.6 > Lp/2-1 or top < 1.4 or run < 1.0: continue
                        a, b = ax(np.array([sg*ub]), np.array([v]))[0], ax(np.array([sg*top]), np.array([v]))[0]; body = shapely.LineString([a, b]).buffer(hw+.4, cap_style="flat")
                        if any(body.intersects(foot[k]) for k in range(len(S_)) if k != qi and abs(S_[k]["yp"]-q["yp"]) > 2) or any(body.intersects(o) for o in busy): continue
                        best = (top, ub, a, b, body); break
                    if best is None and kind == 2 and sg*(1 if v >= 0 else -1) > 0 or best is None and isl and kind == 2 and sg > 0:
                        fold_ = fold(ax, v, hw, sg, rise, Lp, Uc, isl)
                        if fold_ and not any(o.intersects(fold_["body"]) for o in busy) and not any(fold_["body"].intersects(foot[k]) for k in range(len(S_)) if k != qi and abs(S_[k]["yp"]-q["yp"]) > 2):
                            busy.append(fold_["body"]); y0_ = q["yp"]
                            for a, b, h0, h1 in fold_["legs"]: L_ = float(np.hypot(*(b-a))); stairs.append(dict(a=a.tolist(), d=((b-a)/L_).tolist(), run=round(L_, 2), hw=round(fold_["hw"], 2), y0=round(y0_+h0, 2), y1=round(y0_+h1, 2), k=1))
                            mine.append([*[round(float(x), 2) for x in fold_["bay"]], 1]); b, d = fold_["top"]; holes.append(shapely.LineString([b-d*5.0, b]).buffer(fold_["hw"]+.02, cap_style="flat"))
                    if best is None: continue
                    top, ub, a, b, body = best; busy.append(body); d = (b-a)/np.hypot(*(b-a)); L_ = float(np.hypot(*(b-a))); mine.append([round(sg*ub, 2), round(sg*top, 2), round(v, 2), round(hw, 2)])
                    stairs.append(dict(a=a.tolist(), d=d.tolist(), run=round(L_, 2), hw=round(hw, 2), y0=round(q["yp"], 2), y1=round(y, 2), k=0)); open_ = min(L_, (2.55+.45)/SLOPE); holes.append(shapely.LineString([b-d*open_, b]).buffer(hw+.02, cap_style="flat") if kind == 2 or q["yp"] < y else shapely.LineString([a, a+d*open_]).buffer(hw+.02, cap_style="flat"))
            n_ = len({m_[2] for m_ in mine})
            if n_ == len(lanes): break
            if more and n_ > good_: good, good_ = more, n_
            elif not more: good_ = n_
        hall = strip(ax, -Uc, Uc, -(paidv+side), paidv+side); pz = strip(ax, -Uc+11, Uc-11, -paidv, paidv); halls.append(hall)
        if kind == 1:   # 고가역: 계단이 닿는 아래쪽 디딤판도 대합실 바닥이다
            for m_ in mine: s_ = np.sign(m_[0]); halls.append(strip(ax, s_*(abs(m_[1])-4.0), s_*(abs(m_[1])+.02), m_[2]-m_[3]-.12, m_[2]+m_[3]+.12)); e_ = ax(np.array([m_[1], m_[1]]), np.array([m_[2]-m_[3], m_[2]+m_[3]])); doors.append(shapely.LineString(e_))
        if not mine: log.append(f"{q['l']['id']} 계단 자리 없음 (높이 {rise:.0f} m)")
        paid.append(pz); sites.append(dict(line=q["s"]["line"], form=1 if isl else 0, h=round(h, 2), lp=round(Lp, 1), y=round(q["yr"], 2), uc=round(Uc, 1), pv=round(paidv, 2), bays=mine, u=[round(float(x), 2) for x in q["u"]], x=[round(float(x), 2) for x in q["m"][:, 0]], z=[round(float(x), 2) for x in q["m"][:, 1]], ry=[round(float(x), 2) for x in q["m"][:, 2]], a_left=q["fl"], code=next((c for c in REF.get(name, {}) if c), "")))
        for sg in (-1, 1):   # 개찰구는 유료 구역의 양 끝
            c, d = ax(np.array([sg*(Uc-11)]), np.array([0.0]))[0], np.array([np.interp(sg*(Uc-11), q["u"], q["dr"][:, 0]), np.interp(sg*(Uc-11), q["u"], q["dr"][:, 1])]); gates.append([*np.round(c, 2).tolist(), *np.round(d*sg, 4).tolist(), int(min(paidv*2-3.0, 13.0)//.9)])
        for uu in np.arange(-Uc+5.5, Uc-5, 8.0):   # 기둥: 승강장 계단칸과 레일 사이 벽 줄에 맞춘다
            for vv in ((-(h+EDGE+.9), h+EDGE+.9) if not isl else (-(paidv-1.0), paidv-1.0)):
                c = ax(np.array([uu]), np.array([vv]))[0]
                if not any(o.distance(shapely.Point(c)) < 1.2 for o in busy): cols.append([*np.round(c, 2).tolist(), .42])
    zone = shapely.unary_union(paid); hall = shapely.unary_union(halls); flights = []; used = []; body = hall
    # 출구: 계단 끝(땅에서 3.135 m 아래)에서 한 번 더 내려와 대합실까지 길을 낸다
    cut = []; ways = []
    for no, ex_, ez_, dx, dz, hole in ex:
        p, d = np.array([ex_, ez_]), np.array([dx, dz]); yg = float(ground(ex_, ez_))
        if kind == 2:
            if not hole: continue
            e1 = p+d*7.2; ye = yg-3.135; drop = ye-y
            if drop < -.6: log.append(f"{no}번 출구가 대합실보다 낮다 ({drop:.1f})"); continue
            L_ = max(drop, 0)/SLOPE; e2 = e1+d*L_; keep = shapely.LineString([p-d*3.6, e2]).buffer(1.75, cap_style="flat")
            if any(keep.intersects(c) for c in cut): log.append(f"{no}번 출구가 다른 출구 계단과 겹친다"); continue
            if keep.buffer(min(2.6, ab)).intersects(zone):   # 계단칸과 부딪히지 않으면 유료 구역을 그만큼 물린다
                away = keep.buffer(ab, join_style="mitre")
                if any(away.intersects(o.buffer(1.9)) for o in busy) or any(away.distance(shapely.Point(k[0], k[1])) < k[4]*.45+1.5 for k in gates): log.append(f"{no}번 출구가 개찰구 안쪽과 겹친다"); continue
                zone = zone.difference(away); zone = max(shapely.get_parts(zone), key=lambda g: g.area) if zone.geom_type != "Polygon" else zone
            if L_ > .2: flights.append([no, *np.round(e1, 2).tolist(), *np.round(d, 4).tolist(), round(float(L_), 2), round(ye, 2), round(y, 2)])
            else: flights.append([no, *np.round(e1, 2).tolist(), *np.round(d, 4).tolist(), 0.0, round(ye, 2), round(y, 2)])
            cut.append(keep.buffer(.15)); ways.append((no, e2, d)); doors.append(shapely.LineString([e2+right(d)*1.5, e2-right(d)*1.5]))
        else:
            # 고가역: 보도에서 선로와 나란히 올라 대합실 옆구리로 든다
            q = min(S_, key=lambda q: np.hypot(*(q["m"][:, :2]-p).T).min()); k = int(np.hypot(*(q["m"][:, :2]-p).T).argmin()); t_ = q["dr"][k]; uu = q["u"][k]; t_ = -t_ if uu > 0 else t_; L_ = max(abs(y-yg)/SLOPE+(1.6 if y > yg else 0), 1.6); off = float((p-q["m"][k, :2])@q["r"][k]); lim = sites[S_.index(q)]["pv"]+1.9
            if abs(off) < lim: p = p+q["r"][k]*(np.sign(off or 1)*lim-off)
            e2 = p+t_*L_; flights.append([no, *np.round(p, 2).tolist(), *np.round(t_, 4).tolist(), round(float(L_), 2), round(yg, 2), round(y, 2)]); keep = shapely.LineString([p, e2]).buffer(1.6, cap_style="flat"); cut.append(keep); ways.append((no, e2, t_)); doors.append(shapely.LineString([e2+right(t_)*1.5, e2-right(t_)*1.5]))
    if cut: hall = hall.difference(shapely.unary_union(cut))
    hall = shapely.unary_union([g for g in shapely.get_parts(hall) if g.area > 150]); free = hall.difference(zone.buffer(1.6)).buffer(-1.6); paths = []
    block = shapely.unary_union(cut+[zone]) if cut else zone
    # 떨어진 대합실은 환승 통로로 잇는다
    rest = sorted(shapely.get_parts(hall), key=lambda g: -g.area); net = free.intersection(rest[0].buffer(.1)); rest = rest[1:]
    while rest:
        rest.sort(key=lambda g: g.distance(net)); g = rest.pop(0); f = free.intersection(g.buffer(.1))
        if f.is_empty: continue
        a = np.array(shapely.ops.nearest_points(f, net)[0].coords[0]); got = dodge(a, net, block.buffer(2.6).difference(shapely.Point(a).buffer(3.5)), 700)
        if got is None: log.append("환승 통로를 못 냈다"); hall = hall.difference(g.buffer(.1)); continue
        got = got.buffer(.9, join_style="mitre"); paths.append(got); net = net.union(f).union(got.buffer(-1.7))
    free = net; order = sorted(ways, key=lambda w: shapely.Point(w[1]).distance(free)); ways = order
    for no, e2, d in ways:
        a = e2+d*2.4; P_ = shapely.Point(a)
        if hall.contains(P_): paths.append(shapely.LineString([e2-d*.01, a]).buffer(1.75, cap_style="flat").union(P_.buffer(1.75))); used.append(no); continue
        # 가장 가까운 곳부터, 막히지 않은 곧은 길을 찾는다
        ring = shapely.get_coordinates(shapely.segmentize(free.simplify(.2), 4.0)); ring = ring[np.argsort(np.hypot(*(ring-a).T))][::2][:40]; got = None
        for c in ring:
            w = shapely.LineString([a, c]).buffer(1.9)
            if not w.intersects(block.difference(shapely.Point(e2).buffer(2.6))): got = w; break
        if got is None: got = dodge(a, free, block.buffer(2.3).difference(P_.buffer(4.0)))
        if got is None: log.append(f"{no}번 출구 길 막힘"); continue
        paths.append(shapely.unary_union([shapely.LineString([e2-d*.01, a]).buffer(1.75, cap_style="flat"), P_.buffer(1.9), got])); used.append(no); free = free.union(got.buffer(-1.6))
    floor = shapely.unary_union([hall]+paths); floor = floor.simplify(.04)
    if floor.geom_type != "Polygon": log.append(f"대합실이 {len(floor.geoms)}조각으로 나뉘었다"); floor = max(shapely.get_parts(floor), key=lambda g: g.area)
    well = shapely.unary_union(holes) if holes else shapely.Polygon(); deck = floor.difference(well)
    if deck.geom_type != "Polygon": deck = max(shapely.get_parts(deck), key=lambda g: g.area)
    D = shapely.unary_union(doors).buffer(.35) if doors else shapely.Polygon(); rings = []
    outer = [floor.exterior, *floor.interiors]
    for g in outer:
        c = np.round(np.asarray(g.coords)[:-1], 2); m = (c+np.roll(c, -1, 0))/2; rings.append(dict(p=c.ravel().tolist(), open=[int(D.contains(shapely.Point(x))) for x in m]))
    wells = [np.round(np.asarray(g.exterior.coords)[:-1], 2).ravel().tolist() for g in shapely.get_parts(well)] if holes else []
    # 유료 구역 울타리: 개찰구 자리만 비운다
    zone = zone.intersection(floor); fence = []
    for g in shapely.get_parts(shapely.boundary(zone.difference(shapely.unary_union([shapely.LineString([np.array(k[:2])+right(np.array(k[2:4]))*k[4]*.45, np.array(k[:2])-right(np.array(k[2:4]))*k[4]*.45]).buffer(.5, cap_style="flat") for k in gates]) if gates else shapely.Polygon()))):
        c = np.round(np.asarray(shapely.simplify(g, .03).coords), 2); gg = [shapely.Point(k[0], k[1]) for k in gates]
        for a, b in zip(c[:-1], c[1:]):
            mid = (a+b)/2
            if any(abs((mid-np.array(k[:2]))@np.array(k[2:4])) < .7 and abs((mid-np.array(k[:2]))@right(np.array(k[2:4]))) < k[4]*.45+.1 for k in gates): continue
            if floor.exterior.distance(shapely.Point(mid)) > .3: fence.append([*a.tolist(), *b.tolist()])
    x, z = np.mean([q["m"][len(q["u"])//2, :2] for q in S_], axis=0)
    return dict(name=name, en=EN.get(name, ""), kind=kind, at=[round(float(x), 1), round(float(z), 1)], y=round(y, 2), h=H, rings=rings, wells=wells, fence=fence, gates=gates, cols=[c for c in cols if floor.buffer(-.6).contains(shapely.Point(c[:2]))], stairs=stairs, flights=[f for f in flights if f[0] in used], sites=sites), log
def main2():
    lines, sites, exits = main(); by = collections.defaultdict(list)
    for s in sites:
        if s["own"] and s["type"] == 2 or s["own"]: by[s["name"], s["type"]].append(s)
    out = []; bad = 0
    for (n, ty), g in by.items():
        try:
            p, log = plan(lines, g, exits.get(n, []), n); lost = lambda p, log: sum("출구" in o for o in log)+4*sum("계단 자리" in o or "환승" in o for o in log)
            if lost(p, log):   # 출구가 가장 많이 이어지는 대합실 꼴을 고른다
                for uf, ab in ((.8, 4.2), (.62, 4.2), (1, 2.9), (.8, 2.9), (.62, 2.9), (.45, 2.9), (1.25, 2.9)):
                    try: b, bl = plan(lines, g, exits.get(n, []), n, uf, ab)
                    except Exception: continue
                    if lost(b, bl) < lost(p, log): p, log = b, bl
                    if not lost(p, log): break
        except Exception as e: print("!!", n, ty, repr(e)[:160]); bad += 1; continue
        out.append(p); up = sum(len(f) > 0 for f in p["flights"]); print(n, "고가" if ty == 1 else "지상" if ty == 0 else "지하", "출구", f"{up}/{len(exits.get(n, []))}", "계단", len(p["stairs"]), f"대합실 {p['y']:.1f}", "|", "; ".join(log)[:200]) if log or "-v" in sys.argv else None
    pickle.dump((lines, sites), open(OUT+"metro/sites.pkl", "wb")); save(lines, sites, out); print("역", len(out), "실패", bad)
if __name__ == "__main__": main2()
