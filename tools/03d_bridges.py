"""한강을 건너는 다리의 상판을 곧게 편다: 지도 높이의 오차로 물 위에서 가운데가 처진 다리를, 양 끝 높이는 그대로 두고 위로 볼록한 선까지 들어 올린다.
위로 다른 길이 지나는 다리와 물가를 따라 달리는 고가는 건드리지 않는다. 여러 번 돌려도 결과가 같다. 03c 뒤, 04 앞에 돌린다.
뒤쪽은 산자락의 나무 데크 길을 땅 가까이 앉힌다."""
import pickle, sys, numpy as np, shapely
P = "/home/user/geo-work/roads2.pkl"; D = pickle.load(open(P, "rb")); E = D["E"]
SKIP = ("강변북로", "올림픽대로", "노들로", "잠수교", "내부순환로", "북부간선도로", "김포한강로", "고속도로")
def hull(s, y):
    h = [0]
    for i in range(1, len(s)):
        while len(h) > 1 and (y[h[-1]]-y[h[-2]])*(s[i]-s[h[-2]]) <= (y[i]-y[h[-2]])*(s[h[-1]]-s[h[-2]]): h.pop()
        h.append(i)
    return np.interp(s, s[h], y[h])
wm = np.load("/home/user/geo-work/wmask.npy").astype(np.float32)
sys.path.insert(0, "/home/user/seoul-open-world/tools")
from common import X0, Z0, CELL, NX, NZ
wm = wm.reshape(NZ, NX) if wm.ndim == 1 else wm
wet = lambda x, z: wm[np.clip(np.rint((z-Z0)/CELL).astype(int), 0, NZ-1), np.clip(np.rint((x-X0)/CELL).astype(int), 0, NX-1)] > .5
big = [i for i, e in enumerate(E) if e["k"] < 9 and len(e["x"]) > 1]; L = [shapely.linestrings(np.c_[E[i]["x"], E[i]["z"]]) for i in big]; T = shapely.STRtree(L); n = 0
for i, e in enumerate(E):
    if e["k"] > 3 or len(e["x"]) < 6 or np.asarray(e["br"], float).mean() < .8 or (e["nm"] or "").endswith(SKIP): continue
    x, z = np.asarray(e["x"], float), np.asarray(e["z"], float); s = np.r_[0, np.hypot(np.diff(x), np.diff(z)).cumsum()]
    if s[-1] < 250 or not (-9000 < x.mean() < 27000 and -13000 < z.mean() < 4000): continue
    g = np.arange(0, s[-1], 10.); w = wet(np.interp(g, s, x), np.interp(g, s, z)).sum()*10
    if w < 200 or w < .35*s[-1]: continue
    y = np.asarray(e["y"], float); up = hull(s, y)-y
    if not up.max() > .4: continue
    me = shapely.linestrings(np.c_[x, z]); hit = 0
    for j in T.query(me, "crosses"):
        q = E[big[j]]; c = shapely.intersection(me, L[j])
        for c in getattr(c, "geoms", [c]):
            if c.geom_type != "Point": continue
            f = me.project(c); t = L[j].project(c); qs = np.r_[0, np.hypot(np.diff(q["x"]), np.diff(q["z"])).cumsum()]
            if np.interp(t, qs, q["y"]) > np.interp(f, s, y)+2. and np.interp(f, s, up) > .1: hit += 1
    if hit: print("위로 길이 지남", e["nm"], hit); continue
    # 꺾이지 않게 든 높이를 앞뒤 30 m로 고른다
    f = np.linspace(0, s[-1], max(8, int(s[-1]/4))); u = np.interp(f, s, up); m = int(30/(f[1]-f[0])); pad = np.r_[-u[1:m+1][::-1], u, -u[-m-1:-1][::-1]]; k = np.hanning(2*m+1); u = np.convolve(pad, k/k.sum(), "valid"); up = np.maximum(np.interp(s, f, u), 0); up[0] = up[-1] = 0
    if not np.isfinite(up).all(): print("건너뜀", e["nm"]); continue
    e["y"] = type(e["y"])(y+up) if isinstance(e["y"], list) else (y+up).astype(np.asarray(e["y"]).dtype); n += 1; print(i, e["k"], e["nm"], round(s[-1]), "m, 가장 많이 든 곳", round(up.max(), 1), "m")
print("편 다리", n)

# --- 숲길 데크 ---
# 산자락의 나무 데크는 지도에 다리로 적혀 있어 양 끝을 곧게 이으면 골짜기 위로 수십 m까지 뜬다. 숲을 지나는 데크는 땅에서 SIT m 안으로 앉힌다.
# 길이나 철길, 물을 건너는 자리와 그 둘레는 지금 높이를 지키고, 곧게 한 번에 건너는 다리(출렁다리)는 그대로 둔다
import scipy.ndimage as nd
from collections import defaultdict
SIT = 1.1; H = np.load("/home/user/geo-work/height.npy"); FO = np.load("/home/user/geo-work/forest.npy")
samp = lambda a, x, z: nd.map_coordinates(a, [(np.asarray(z)-Z0)/CELL, (np.asarray(x)-X0)/CELL], order=1, mode="nearest")
W9 = [i for i, e in enumerate(E) if e["k"] == 9 and np.any(e["br"]) and len(e["x"]) > 1 and np.isfinite(e["y"]).any()]; up_ = {i: i for i in W9}
def top(a):
    while up_[a] != a: up_[a] = up_[up_[a]]; a = up_[a]
    return a
at = defaultdict(list); grp = defaultdict(list); m = 0; hi = []
for i in W9: at[E[i]["a"]].append(i); at[E[i]["b"]].append(i)
for v in at.values():
    for q in v[1:]: up_[top(q)] = top(v[0])
for i in W9: grp[top(i)].append(i)
for g in grp.values():
    Q = np.concatenate([np.c_[E[i]["x"], E[i]["z"]].astype(float) for i in g]); Y = np.concatenate([np.asarray(E[i]["y"], float) for i in g]); up = Y-samp(H, *Q.T)
    if not np.nanmax(np.r_[-1, up]) > SIT+1.4 or samp(FO, *Q.T).mean() < .4: continue
    ln = [shapely.linestrings(np.c_[E[i]["x"], E[i]["z"]]) for i in g]; long = sum(shapely.length(l) for l in ln)
    if np.hypot(*np.ptp(Q, 0)) > .985*long and 30 < long < 320: continue
    hold = [(Q[k], up[k]) for k in np.nonzero(wet(*Q.T) & np.isfinite(up))[0]]
    for i, l in zip(g, ln):
        for j in T.query(l, "intersects"):
            if np.asarray(E[big[j]]["tun"]).all(): continue
            c = np.array(shapely.centroid(shapely.intersection(l, L[j])).coords[0]); k = np.hypot(*(Q-c).T).argmin(); hold.append((c, np.nan_to_num(up[k])))
    for i in g:
        e = E[i]; x, z = np.asarray(e["x"], float), np.asarray(e["z"], float); s = np.r_[0, np.hypot(np.diff(x), np.diff(z)).cumsum()]
        t = np.unique(np.r_[s, np.arange(0, s[-1], 5.)]); t = t[np.r_[True, np.diff(t) > .5]]; t[-1] = s[-1]; X, Z = np.interp(t, s, x), np.interp(t, s, z); y = np.interp(t, s, np.asarray(e["y"], float)); g0 = samp(H, X, Z)
        cap = np.full(len(t), SIT)
        for c, h in hold: cap = np.maximum(cap, h+.6-.10*np.maximum(np.hypot(X-c[0], Z-c[1])-15, 0))
        # 데크는 땅의 잔굴곡을 그대로 타지 않는다: 둘레 10 m의 높은 땅을 고른 선. 양 끝은 이웃과 맞게 그대로 둔다
        q = nd.gaussian_filter1d(nd.maximum_filter1d(g0, 3, mode="nearest"), 1.0, mode="nearest"); q = np.minimum(np.maximum(q, g0), g0+1.2); q[0], q[-1] = g0[0], g0[-1]; new = np.fmin(y, q+cap)
        if not np.nanmax(np.r_[0, y-new]) > .5: continue
        m += 1; hi.append((np.nanmax(y-new), s[-1])); f = lambda v: np.interp(t, s, np.asarray(v, float)) > .5
        e.update(x=X.astype("f4"), z=Z.astype("f4"), y=new.astype("f4"), wv=np.interp(t, s, e["wv"]).astype("f4"), tun=f(e["tun"]), br=f(e["br"]))
hi = np.array(hi).reshape(-1, 2); print("땅으로 앉힌 숲길 데크", m, "토막", round(hi[:, 1].sum()) if m else 0, "m, 가장 많이 내린 곳", round(hi[:, 0].max(), 1) if m else 0, "m"); n += m
if n and "--dry" not in sys.argv: pickle.dump(D, open(P, "wb"), protocol=4)
