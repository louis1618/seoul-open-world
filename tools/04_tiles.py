"""건물 분류, 지표 분류, 보도, 물, 시설물을 512 m 타일로 묶어 게임 자료를 만든다."""
import time, pickle, struct, zlib, json, os, re, sys, numpy as np, shapely
from multiprocessing import get_context
from rasterio.features import rasterize
from rasterio.transform import from_origin
from scipy import ndimage as nd
from scipy.spatial import cKDTree
from collections import defaultdict
from common import *
from runways import runways
DST = "/home/user/seoul-open-world/assets/world/"; os.makedirs(DST, exist_ok=True)
t0 = time.time()
def log(*a): print(f"[{time.time()-t0:5.1f}s]", *a, flush=True)
H = np.load(OUT+"height.npy"); LV = np.nan_to_num(np.load(OUT+"level.npy"), nan=0); WM = np.load(OUT+"wmask.npy")
def samp(a, x, z, order=1): return nd.map_coordinates(a, [(np.asarray(z)-Z0)/CELL, (np.asarray(x)-X0)/CELL], order=order, mode="nearest")
land = Land(); hills = Land(fine=False)   # 길을 놓을 때 본 땅은 hills, 길가를 고른 땅은 land
def inb(x, z): return (x > X0) & (x < X1) & (z > Z0) & (z < Z1)
R = pickle.load(open(OUT+"roads2.pkl", "rb")); E = R["E"]; nodes = R["nodes"].tolist()
def strip_poly(p, h, caps=False):
    """점마다 폭이 다른 길의 바닥 모양"""
    h = np.broadcast_to(np.asarray(h, float), len(p)); d = np.diff(p, axis=0); d /= np.maximum(np.hypot(*d.T), 1e-9)[:, None]; a = np.r_[d[:1], d]; b = np.r_[d, d[-1:]]; m = a+b; m /= np.maximum(np.hypot(*m.T), 1e-9)[:, None]; k = 1/np.maximum((m*a).sum(1), .55); n = np.c_[-m[:, 1], m[:, 0]]*(h*k)[:, None]
    if caps:   # 둥근 끝까지 한 번에 두른 외곽선
        t = np.linspace(0, np.pi, 7)[1:-1, None]; u0, u1 = d[0]*h[0], d[-1]*h[-1]
        out = np.r_[p-n, p[-1]-n[-1]*np.cos(t)+u1*np.sin(t), (p+n)[::-1], p[0]+n[0]*np.cos(t)-u0*np.sin(t)]
    else: out = np.r_[p-n, (p+n)[::-1]]
    g = shapely.polygons(out)
    if not shapely.is_valid(g):
        g = [shapely.make_valid(shapely.polygons([p[i]-n[i], p[i+1]-n[i+1], p[i+1]+n[i+1], p[i]+n[i]])) for i in range(len(p)-1)]+([shapely.buffer(shapely.points(p[q]), h[q], quad_segs=3) for q in (0, -1)] if caps else []); g = shapely.union_all(g)
    return g
# --- 긴 간선 나누기, 경계 밖 버리기 ---
PIT = ("open", "jl", "jr", "wl", "wr", "slab")   # 지하차도: 이 점에서 시작하는 토막의 하늘이 트였는지, 왼쪽·오른쪽이 맞은편과 붙었는지, 옆 노면과 이어져 벽이 없는지 (under.py)
for e in E:
    for a in PIT: e[a] = np.asarray(e.get(a) if e.get(a) is not None else np.zeros(len(e["x"]), bool), bool).copy()
import under; under.tidy(E, print)
def split_(e, cuts):
    """점 번호 cuts에서 나누고 그 자리에 새 마디를 둔다"""
    pa = e["a"]; o = []; m = len(e["x"])-1
    for p, q in zip(cuts[:-1], cuts[1:]):
        if q <= p: continue
        nb = e["b"] if q == m else len(nodes)
        if q != m: nodes.append([float(e["x"][q]), float(e["z"][q])])
        o.append({**e, "a": pa, "b": nb, **{k: e[k][p:q+1] for k in ("x", "z", "y", "tun", "br", "wv")+PIT}}); pa = nb
    return o
E2 = []
for e in E:   # 지하차도는 파인 토막만 따로 뗀다: 나머지 토막은 여느 길처럼 가로수와 정류장을 갖는다
    if not (e.get("ug") and np.any(e["tun"])): E2.append(e); continue
    t = np.asarray(e["tun"]).astype(bool); sp = t[1:] & t[:-1]; s = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"]), np.diff(e["z"])))]; cuts = [0]
    for q in np.nonzero(sp[1:] != sp[:-1])[0]+1:
        if s[q]-s[cuts[-1]] > 12 and s[-1]-s[q] > 12: cuts.append(int(q))
    for w in split_(e, cuts+[len(s)-1]):
        t = np.asarray(w["tun"]).astype(bool)
        if not (t[1:] & t[:-1]).any(): w["tun"] = np.zeros(len(t), bool); w["open"] = np.zeros(len(t), bool)
        E2.append(w)
log("지하차도 토막을 나눈 뒤", len(E), "→", len(E2)); E = E2; E2 = []
for e in E:
    s = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"]), np.diff(e["z"])))]
    if s[-1] <= 480: E2.append(e); continue
    # 부딪힘은 한가운데가 놓인 타일에서 250 m까지만 본다: 점이 드문 곧은 길도 고르게 나뉘게 점을 끼운다
    n = int(np.ceil(s[-1]/440)); u_ = np.array([s[-1]*q/n for q in range(1, n)]); u_ = u_[np.abs(s[None]-u_[:, None]).min(1) > 6]
    if len(u_):
        o_ = np.argsort(np.r_[s, u_], kind="stable"); j_ = np.searchsorted(s, u_, side="right")-1
        for a in ("x", "z", "y", "wv"): e[a] = np.r_[e[a], (np.interp(u_, s, e[a]) if a != "y" else e[a][j_]+(e[a][j_+1]-e[a][j_])*((u_-s[j_])/(s[j_+1]-s[j_])))][o_].astype("f4")
        for a in ("tun", "br"): e[a] = np.r_[e[a], e[a][j_] & e[a][j_+1]][o_]
        for a in PIT: e[a] = np.r_[e[a], e[a][j_]][o_]
        s = np.r_[s, u_][o_]
    E2 += split_(e, [0]+[int(np.abs(s-s[-1]*q/n).argmin()) for q in range(1, n)]+[len(s)-1])
E = [e for e in E2 if inb(e["x"][len(e["x"])//2], e["z"][len(e["z"])//2])]
# --- 경의선숲길: 띠 공원 가운데로 난 산책로 (n=14가 표시: road.wesl이 콘크리트 판, 잔돌 띠, 바닥에 박힌 철길을 그린다) ---
import greenway
ga_, gg_ = load("land_use", "class='park'", KO); gg_ = np.array([g for g, n in zip(gg_, ga_["nm"]) if n and re.search(r"경의선\s*숲길|경의선 선형", n)], object); near_ = [e for e in E if e["k"] <= 7 and not e["tun"].any()]
for c_ in greenway.lines(gg_, np.array([shapely.linestrings(np.column_stack([e["x"], e["z"]])) for e in near_], object), np.array([e["w"]/2 for e in near_])):
    i_ = len(nodes); nodes += [[float(v) for v in c_[0]], [float(v) for v in c_[-1]]]; f_ = np.zeros(len(c_), bool)
    E.append(dict(k=9, a=i_, b=i_+1, x=c_[:, 0].astype("f4"), z=c_[:, 1].astype("f4"), y=np.full(len(c_), np.nan, "f4"), ow=0, nl=0, link=False, nm="경의선숲길", sub="greenway", idx=np.zeros(len(c_), int), n=14, w=6.0, wv=np.full(len(c_), 6.0, "f4"), tun=f_, br=f_.copy(), **{a: f_.copy() for a in PIT}))
# 잠수교: 반포대교 아래층. 19_landmarks.banpo()의 아랫갑판 높이와 폭에 맞춘다
for e in E:
    if e["nm"] == "잠수교" and e["k"] == 9 and e["br"].any() and len(e["x"]) > 20:
        s_ = (e["x"]-6356.9)*.3576+(e["z"]-1189.6)*.9339; e["y"] = (5.03+4.2*np.exp(-((s_+20)/62)**4)).astype("f4"); e["w"] = 18.4; e["wv"] = np.full(len(e["x"]), 18.4, "f4")
assert all(len(e[a]) == len(e["x"]) for e in E for a in ("z", "y", "wv", "tun", "br")+PIT)
log("숲길", sum(e["sub"] == "greenway" for e in E)); nodes = np.array(nodes)
# --- 재현하지 않는 곳: 군사 시설과 이름난 보안 시설. 건물도 안쪽 길도 그리지 않고 둘레와 같은 땅으로 둔다 ---
la, lg = load("land_use", "true", f"class,{KO}"); lcls = np.array(la["class"], object)
lg = shapely.make_valid(lg); mil = lg[np.isin(lcls, ["military", "base", "barracks", "range", "training_area"])]
aa, ag = load("infrastructure", "class in ('military_airport','apron','parking','airport','international_airport')", f"class,{KO}")
ag = shapely.make_valid(ag); acl = np.array(aa["class"], object); mil = np.r_[mil, ag[acl == "military_airport"]]; mil = mil[shapely.area(mil) > 0]
mil = np.r_[mil, [shapely.Point(*ll(o, a)).buffer(r) for a, o, r in ((37.5866, 126.9748, 230), (37.5856, 126.9804, 60), (37.5398, 127.0073, 230))]]
SEC = re.compile(r"국방부|국방시설|국방컨벤션|합동참모|사령부|대통령 ?(관저|안가|경호|집무)|대통령실|대통령비서실|구치소|교도소|국가정보원|용유기지")
MILT = shapely.STRtree(mil)
inside = mil[shapely.area(mil) < 6e7]; IN = shapely.union_all(inside); shapely.prepare(IN); n0 = len(E)
def hidden(e):
    if e["k"] not in (5, 6, 7, 9): return False
    g = shapely.linestrings(np.column_stack([e["x"], e["z"]])); return shapely.intersects(IN, g) and g.intersection(IN).length > .5*g.length
E = [e for e in E if not hidden(e)]; log("군사·보안 구역 안 길 뺌", n0-len(E))
# --- 활주로·유도로 ---
RW = runways()
ta, tg = load("infrastructure", "class in ('taxiway','taxilane')", "class")
AIRB = [shapely.box(-47000, 2500, -38000, 13000), shapely.box(-12500, -4600, -8000, 500)]
def flatline(x, z, k, w, nm=None):
    global nodes
    i = len(nodes); nodes = np.vstack([nodes, [[x[0], z[0]], [x[-1], z[-1]]]]); m = len(x)
    return dict(k=k, a=i, b=i+1, x=np.float32(x), z=np.float32(z), y=np.full(m, np.nan, np.float32), tun=np.zeros(m, bool), br=np.zeros(m, bool), **{a: np.zeros(m, bool) for a in PIT}, ow=0, nl=0, n=0, link=False, nm=nm, w=w, wv=np.full(m, w, np.float32))
for g in shapely.get_parts(tg):
    if not any(b.intersects(g) for b in AIRB): continue
    p = shapely.get_coordinates(shapely.segmentize(shapely.simplify(g, 0.4), 40))
    for q in range(0, len(p)-1, 10):
        s = p[q:q+11]; E.append(flatline(s[:, 0], s[:, 1], 10, 23.0))
log("edges", len(E))
# --- 교차부 표시 생략 길이, 신호 ---
pa, pg = load("infrastructure", "class in ('bus_stop','traffic_signals','crossing','bicycle_rental','power_tower','bench','street_lamp','fountain','subway_station','toll_booth')", f"class,{KO}")
PT = {"bus_stop": 1, "traffic_signals": 2, "crossing": 3, "bicycle_rental": 4, "power_tower": 6, "bench": 7, "subway_station": 8, "street_lamp": 9, "fountain": 10, "toll_booth": 11}
pc = shapely.get_coordinates(shapely.centroid(pg)); pt = np.array([PT[c] for c in pa["class"]])
inc = {}
for i, e in enumerate(E):
    if e["k"] <= 7: inc.setdefault(e["a"], []).append((i, 0)); inc.setdefault(e["b"], []).append((i, 1))
sig = cKDTree(pc[pt == 2])
def outdir(e, end):
    a, b = (0, 1) if end == 0 else (-1, -2); v = np.array([e["x"][b]-e["x"][a], e["z"][b]-e["z"][a]]); return v/max(np.hypot(*v), 1e-6)
BUS = ('강남대로','양화로','신촌로','천호대로','도봉로','미아로','동소문로','통일로','의주로','수색로','성산로','경인로','시흥대로','동작대로','송파대로','한강대로','공항대로','종로','망우로','왕산로','헌릉로')
axis = np.zeros((len(E), 2), bool); LIT = {}; cross = cKDTree(pc[pt == 3])
trim = np.zeros((len(E), 2)); sg = np.zeros((len(E), 2), bool)
for n, L in inc.items():
    if len(L) < 2: continue
    ds = [outdir(E[i], q) for i, q in L]; major = [E[i]["k"] <= 5 for i, _ in L]
    for a_, (i, q) in enumerate(L):
        if E[i]["k"] > 5: continue
        t = 0
        for b_, (j, _) in enumerate(L):
            if a_ == b_ or not major[b_] or E[j]["link"] and E[i]["k"] <= 2: continue
            c = float(ds[a_]@ds[b_])
            if c < -0.9: continue
            t = max(t, min(float(E[j]["wv"][-L[b_][1]])/2/max(np.sqrt(1-min(c*c, 0.99)), 0.35)+2.5, 45))
        trim[i, q] = t
    if sum(major) < 3: continue
    if sig.query(nodes[n])[0] < 32: LIT[n] = True; continue
    # 원본에 신호등 표시가 빠진 곳: 큰길끼리 만나면 신호가 있다고 본다
    big = [(E[i], d) for (i, _), d in zip(L, ds) if E[i]["k"] in (2, 3, 4) and not E[i]["link"] and not E[i]["tun"].any()]
    if len(big) < 3: continue
    ref = big[int(np.argmax([e["w"] for e, _ in big]))][1]; mn = [e for e, d in big if abs(d@ref) >= .7]; sd = [e for e, d in big if abs(d@ref) < .7]
    if mn and sd and min(e["k"] for e in mn) <= 3 and max(e["w"] for e in sd) >= 6 and (max(e["w"] for e in sd) >= 9 or cross.query(nodes[n])[0] < 40): LIT[n] = False
# 중앙분리대가 있는 큰길은 한 교차로가 여러 점으로 나뉜다. 가까이 이어진 점들을 묶어 한 신호로 움직인다
par = {n: n for n in LIT}
def root(n):
    while par[n] != n: par[n] = par[par[n]]; n = par[n]
    return n
ln = np.array([np.hypot(np.diff(e["x"]), np.diff(e["z"])).sum() for e in E]); short = [i for i, e in enumerate(E) if e["k"] <= 5 and ln[i] < 58 and e["a"] in LIT and e["b"] in LIT and e["a"] != e["b"]]
for i in sorted(short, key=lambda i: ln[i]):
    a, b = root(E[i]["a"]), root(E[i]["b"])
    if a != b and np.hypot(*(nodes[a]-nodes[b])) < 75: par[a] = b
ids = np.array(list(LIT)); kd = cKDTree(nodes[ids])
for a, b in kd.query_pairs(20): par[root(ids[a])] = root(ids[b])
grp = {}
for n in LIT: grp.setdefault(root(n), []).append(n)
order = sorted(grp.values(), key=lambda g: (-any(LIT[n] for n in g), -len(g))); taken = []; tree = None; NID = np.arange(len(nodes), dtype=np.int64)+len(order); keepg = []
for g in order:
    c = nodes[g].mean(0)
    if not any(LIT[n] for n in g) and len(taken) and np.hypot(*(np.array(taken)-c).T).min() < 85: continue
    taken.append(c); keepg.append(g)
NID <<= 6; TURNED = []
for c, g in enumerate(keepg):
    assert len(g) < 64; mine = set(g); arms = [(i, q) for n in g for i, q in inc[n] if not (E[i]["a"] in mine and E[i]["b"] in mine and ln[i] < 75)]
    ref = outdir(*(lambda k: (E[k[0]], k[1]))(max(arms, key=lambda k: E[k[0]]["w"]*(1+.8*bool(E[k[0]]["ow"]))-E[k[0]]["k"]*.01-9*bool(E[k[0]]["link"]))))
    for i, q in arms: sg[i, q] = True; axis[i, q] = abs(float(outdir(E[i], q)@ref)) < 0.7
    # 네거리에 닿기 전에 큰길의 흐름에 먼저 합쳐지는 길은, 합쳐진 뒤에 달리는 쪽의 차례를 따른다 (가로지르는 차와 같은 초록을 받지 않게)
    for i, q in arms:
        if E[i]["ow"] and q == 0 or E[i]["k"] > 5: continue
        at, n, h = i, E[i]["b" if q else "a"], None
        for _ in range(6):
            outs = [(j, r) for j, r in inc[n] if j != at and E[j]["k"] <= 5 and not (E[j]["ow"] and r == 1) and not E[j]["link"]]
            if len(outs) != 1: break
            j, r = outs[0]; m = E[j]["a" if r else "b"]
            if m not in mine or ln[j] >= 75: h = None; break
            at, n = j, m; h = -outdir(E[j], 1-r)
        if h is not None:
            x = abs(float(h@ref)) < 0.7
            if x != axis[i, q]: axis[i, q] = x; TURNED.append((i, q))
    for m, n in enumerate(g): NID[n] = c << 6 | m
import tilt   # 마디의 기울기 (tilt.py)
_t = sorted((int(NID[n]), g) for n, g in tilt.nodes_tilt([{**e, "br": np.asarray(e["br"])} for e in E if e["k"] <= 7], hills).items()); _i = np.array([a for a, _ in _t], "<u4"); _g = np.clip(np.rint(np.array([g for _, g in _t])*32768), -32000, 32000).astype("<i2")
open(DST+"tilt.bin", "wb").write(zlib.compress(struct.pack("<I", len(_i))+_i.tobytes()+_g.tobytes(), 9)); log("기울기를 정한 마디", len(_i))
log("흐름을 따라 차례를 바꾼 길", len(TURNED)); log("신호 교차로", len(keepg), "원본 표시", sum(any(LIT[n] for n in g) for g in keepg), "묶인 점", sum(len(g) for g in keepg))
log("junctions")
# 활주로 안전 구역: 위성 판독이 활주로 표시를 건물로 잘못 읽은 것과 연못을 걷어 낸다
def strip(q, side, end):
    a, b = np.asarray(q["a"], float), np.asarray(q["b"], float); d = (b-a)/np.linalg.norm(b-a)
    return shapely.linestrings([a-d*end, b+d*end]).buffer(q["w"]/2+side, cap_style="flat")
RWC = shapely.union_all([strip(q, 12 if q["w"] < 40 else 45, 60 if q["w"] < 40 else 150) for q in RW]); shapely.prepare(RWC)
TWC = shapely.union_all(shapely.buffer(tg, 16)); shapely.prepare(TWC)
# 모노레일은 가는 빔 하나 위를 달린다
for e in E:
    if e["k"] == 8 and "모노레일" in (e["nm"] or ""): e["w"] = 1.3; e["wv"] = np.full(len(e["x"]), 1.3, "f4")
# --- 건물 ---
ba, bg = load("building", "coalesce(is_underground,false)=false", f"id,height,min_height mh,num_floors nf,class,{KO},has_parts hp,facade_color fc")
bg = shapely.make_valid(bg); ct = shapely.get_coordinates(shapely.centroid(bg)); area = shapely.area(bg)
N = len(bg); cl = np.array([c or "" for c in ba["class"]], object); nm = np.array([n or "" for n in ba["nm"]], object)
ht = np.array([h or 0 for h in ba["height"]], float); fl = np.array([f or 0 for f in ba["nf"]], float); mh = np.array([m or 0 for m in ba["mh"]], float); hp = np.array(ba["hp"], bool)
keep = inb(ct[:, 0], ct[:, 1]) & (area > 9); keep[MILT.query(bg, predicate="intersects")[0]] = False; keep &= ~np.array([bool(SEC.search(n)) for n in nm])
keep &= ~shapely.intersects(RWC, bg); keep &= ~((ba_unk := np.array([not c and not n for c, n in zip(ba["class"], ba["nm"])])) & shapely.intersects(TWC, bg))
log("buildings", N, "kept", keep.sum())
P3 = np.concatenate([np.column_stack([e["x"], e["z"]]) for e in E if e["k"] in (2, 3) and not e["tun"].any()]); P4 = np.concatenate([np.column_stack([e["x"], e["z"]]) for e in E if e["k"] in (4, 5)])
d3 = cKDTree(P3).query(ct, workers=3)[0]; d4 = cKDTree(P4).query(ct, workers=3)[0]
rng = np.random.default_rng(7); r = rng.random(N); r2 = rng.random(N)
apt = (cl == "apartments") | np.array([bool(re.fullmatch(r"(제)?\d{3,4}(동)?", n)) for n in nm])
known = (fl > 0) | (ht > 0); f0 = np.where(fl > 0, fl, ht/3.3)
tk = cKDTree(ct[known & ~apt]); dd, ii = tk.query(ct, k=8, distance_upper_bound=300, workers=3); kv = np.r_[f0[known & ~apt], np.nan][ii]
near = np.where(np.isfinite(dd).sum(1) >= 3, np.nanmean(np.where(np.isfinite(kv), kv, np.nan), 1), np.nan)
ta_ = cKDTree(ct[known & apt]); da, ia = ta_.query(ct, k=3, distance_upper_bound=250, workers=3); av = np.nanmedian(np.r_[f0[known & apt], np.nan][ia], 1)
maj = d3 < 45; mid = d4 < 28; zone = np.nan_to_num(near, nan=4.0); boost = np.clip(zone/5, 0.75, 2.6)
g = np.select([area < 45, area < 130, area < 380, area < 1000, area < 2600],
    [1+(r > .55), np.where(maj, 3+3*r, np.where(mid, 2.6+2.4*r, 2.0+2.6*r)), np.where(maj, (4+4*r)*boost**.5, np.where(mid, 3.4+2.4*r, 3+2.3*r)), np.where(maj, (5+7*r)*boost**.7, np.where(mid, 4+3*r, 3.5+2.2*r)), np.where(maj, (6+8*r)*boost**.8, 4+4*r)], 2+3*r)
rural = (np.nan_to_num(d3, nan=1e3) > 500) & ~known & (np.hypot(ct[:, 0]-3000, ct[:, 1]) > 17000); g = np.where(rural, np.minimum(g, 1+2*r), g)
g = np.where(cl == "industrial", 1+2.4*r, g); g = np.where(np.isin(cl, ["greenhouse", "roof", "garage", "shed", "guardhouse", "toilets", "kiosk"]), 1, g)
g = np.where(np.isin(cl, ["school", "university", "public", "hospital"]) , np.clip(3+2.5*r, 3, 6), g)
g = np.where(apt & ~known, np.where(np.isfinite(av), av, 14), g)
flr = np.where(fl > 0, fl, np.where(ht > 0, np.maximum(ht/np.where(apt, 2.9, 3.6), 1), np.floor(g))); flr = np.clip(np.round(flr), 1, 123)
fh = np.where(apt, 2.85, np.where(flr > 9, 3.7, 3.25)); hh = np.where(ht > 0, ht, flr*fh+np.where(flr > 5, 1.5, 0.8)); hh = np.where((ht > 0) & (fl > 4) & (ht < fl*2.2), fl*fh, hh)
hh = np.where((cl == "") & (ht <= 0) & (area > 3000) & (flr < 7), np.maximum(hh, 8), hh)
mbr = shapely.oriented_envelope(bg)
def near_ll(lat, lon, rad):
    x, z = ll(lon, lat); return np.hypot(ct[:, 0]-x, ct[:, 1]-z) < rad
# 지도에 높이가 없는 작은 집: 한옥이 모여 남은 가회동 31·11번지와 익선동은 거의 모두, 둘레의 북촌과 서촌은 절반쯤을 한옥으로 본다. 은평과 남산골 한옥마을은 모두 한옥이다
core = near_ll(37.5828, 126.9838, 130) | near_ll(37.5823, 126.9868, 110) | near_ll(37.5742, 126.9897, 115); wide = near_ll(37.5825, 126.9855, 420); west = near_ll(37.5800, 126.9700, 260)
vill = near_ll(37.6407, 126.9392, 190) | near_ll(37.5594, 126.9943, 105)
r3 = np.random.default_rng(31).random(N); share = np.select([vill, core, wide, west], [1.0, .95, .58, .45], 0.0); OFFICE = re.compile(r"사무소|빌딩|센터|전시관|양관|도서관|식당|주민|교육|박물관|문화원")
modern = np.isin(cl, ["church", "school", "kindergarten", "library", "roof", "greenhouse", "commercial", "retail", "shelter", "civic", "shed", "public", "government", "office"]) | np.array([bool(OFFICE.search(n)) for n in nm])
hanok = (((area < np.select([vill, core], [480, 330], 260)) & ~known & (r3 < share)) | ((area < 260) & (core | wide | west) & known & (flr <= 2))) & (~maj | vill) & ~apt & ~modern
palace = near_ll(37.5790, 126.9770, 330) | near_ll(37.5805, 126.9936, 340) | near_ll(37.5747, 126.9941, 260) | near_ll(37.5655, 126.9750, 150)
# 성균관, 운현궁, 동묘, 그리고 이름이 적힌 옛집과 절집
OLD = re.compile(r"국사당|국회한옥.*|글마루한옥어린이도서관|김승현 가옥|못골한옥어린이도서관|북촌한옥청|은평한옥마을 마을회관|(남산골한옥마을 )?천우각|내삼문|신삼문|동국대종각|명륜당|동재|서재|대성전|대웅전|극락전|명부전|봉은사 지장전|칠성각|칠사당|산신각|관음전|범종각|수직사|사랑채|안채|(수락산)?일주문|(동구릉 |삼릉공원 |연산군묘 |영휘원 )?재실|연화사 법당|원통사|옥인동 윤씨 가옥|원서동 고희동 가옥|채부동홍종문가옥|제기동 .*재실|삼각동 .*가옥|삼청동 .*가옥|관훈동 민씨 가옥|호위청 상서원")
aged = np.array([bool(n and OLD.fullmatch(n)) for n in nm]) & (flr <= 3) | (near_ll(37.5862, 126.9966, 85) | near_ll(37.57605, 126.9869, 60) | near_ll(37.5733, 127.0181, 45)) & ~known & ~modern
palace &= (d3 > 25) & ((flr <= 3) | ((fl <= 0) & (ht <= 0)))
palace |= aged & ~vill
flr = np.where((hanok | aged) & ~known, 1, flr)
# 공원의 정자와 쉼터: 정자는 기와를 얹은 네 기둥 집, 나머지는 지붕만 있는 쉼터. 길가의 정류장 쉼터는 정류장 자료가 따로 있어 뺀다
arbor = (np.array([bool(re.search(r"정자$|청류정$", n)) for n in nm]) | (cl == "pavilion")) & (area < 160) & (flr <= 3); shel = (cl == "shelter") | arbor
keep &= ~((cl == "shelter") & ~arbor & (np.minimum(d3, d4) < 16) & (area < 40)); cl = np.where(shel, "shelter", cl); flr = np.where(arbor, 2, np.where(shel, 1, flr)); hh = np.where(arbor, 2.7, np.where(shel, 2.9, hh))
print("한옥", int(hanok.sum()), "가운데 구역", int((hanok & core).sum()), "/", int(core.sum()), "마을", int((hanok & vill).sum()), "/", int(vill.sum()), "옛집", int(aged.sum()), "정자", int(arbor.sum()), "쉼터", int(shel.sum()))
kind = np.select([np.isin(cl, ["greenhouse"]), np.isin(cl, ["roof", "carport", "shelter"]), hanok | palace | np.isin(cl, ["temple", "shrine"]), apt & (flr > 34), apt & (flr >= 6), apt, cl == "industrial",
    np.isin(cl, ["school", "university", "public", "hospital", "kindergarten", "government", "civic", "college", "library"]), np.isin(cl, ["church", "cathedral", "chapel", "religious"]), cl == "house",
    np.isin(cl, ["office"]) | (flr >= 16), flr >= 8, np.isin(cl, ["retail", "commercial"]), cl == "residential"],
    [11, 12, 9, 10, 3, 1, 6, 7, 8, np.where(flr > 2, 1, 2), np.where((flr >= 12) & (r2 < .62), 4, 5), np.where(r2 < .22, 4, 5), 0, np.where(flr > 2, 1, 2)],
    np.where(maj | (mid & (r2 < .75)), 0, np.where((flr <= 2) & (area < 190), 2, np.where((area < 520) & (r2 < .86), 1, 0))))
WORKS = re.compile(r"공장|창고|물류|산업|정비|차고|기지|화물|집배|우편|변전|발전|펌프|처리장|수처리|자원회수|열병합|난방|검수|비축|제강|제철|레미콘|콘크리트|AR\d|서비스센터|도매|공판|저온|DHL|CJ대한|쿠팡|택배")
SHOP = re.compile(r"(?i)마트|마켓|mart|plus|플러스|백화점|아울렛|아웃렛|outlet|몰\b|mall|시장|상가|쇼핑|ikea|이케아|costco|코스트코|스타필드|트레이더스|플라자|스퀘어|쇼핑|다이소|올리브영")
big = (cl == "") & (area > 1400) & (flr < 5) & (kind != 9); named = np.array([bool(n) and not WORKS.search(n) for n in nm]); shop = np.array([bool(SHOP.search(n)) for n in nm])
kind = np.where(big & named, np.where(shop, 0, np.where(area > 9000, 4, 7)), kind); kind = np.where(big & ~maj & ~named, 6, kind); kind = np.where((cl == "") & (area > 400) & near_ll(37.51185, 126.9955, 125), 4, kind);   # 세빛섬은 유리 섬
kind = np.where(near_ll(37.5445, 127.0560, 900) & (cl == "") & (flr <= 5) & (r2 < .5), 1, kind)
hh = np.where(hanok & (kind == 9), 2.9, np.where(kind == 9, np.where((area > 350) & (np.array([min(np.hypot(*(q[1]-q[0])), np.hypot(*(q[2]-q[1]))) if len(q := shapely.get_coordinates(m)) > 3 else 0 for m in mbr]) > 11), 6.0, 4.0), hh)); label = np.array([int(m.group()) if (m := re.search(r"\d{1,4}", n)) and a else 0 for n, a in zip(nm, apt)]); label = np.where(apt & (label == 0), 101+(r*14).astype(int), label)
# --- 랜드마크: (번호, 위도, 경도, 지울 반경, 이름) ---
LM = [(1, 37.51985, 126.94025, 0, "63빌딩"), (2, 37.53185, 126.91420, 0, "국회의사당"), (3, 0, 0, 0, "파크원 타워1"), (4, 0, 0, 0, "NH금융타워(타워2)"), (6, 37.55127, 126.98822, 45, "N서울타워"), (7, 37.51255, 127.10255, 52, "롯데월드타워"),
      (8, 0, 0, 0, "동대문디자인플라자"), (9, 0, 0, 0, "근정전"), (10, 0, 0, 0, "광화문"), (11, 0, 0, 0, "숭례문"), (12, 0, 0, 0, "흥인지문"), (14, 37.56825, 126.89725, 120, "서울월드컵경기장"), (15, 37.51585, 127.07285, 135, "잠실종합운동장 주경기장")]
marks = []; lm = np.zeros(N, int)
for i, lat, lon, rad, name in LM:
    q = np.nonzero((nm == name) & keep)[0]
    if len(q): j = q[area[q].argmax()]; x, z = ct[j]; 
    else: j = None; x, z = map(float, ll(lon, lat))
    if name == "63빌딩" or (j is not None and rad == 0): ring = shapely.get_coordinates(mbr[j]); keep[j] = False; hp[j] = False; keep[near_ll(*to_ll(x, z)[::-1], 14)] = False
    else: ring = np.zeros((0, 2)); keep[near_ll(lat, lon, rad)] = False
    marks.append(dict(id=i, name=name, x=round(float(x), 2), z=round(float(z), 2), y=round(float(land([x], [z])[0]), 2), rect=[[round(float(a), 2), round(float(b), 2)] for a, b in ring[:4]]))
log("landmarks", [(m["name"], m["x"], m["z"], m["y"]) for m in marks])
# 부분 건물
qa, qg = load("building_part", "true", "building_id bid,height,min_height mh,num_floors nf")
pid = {b: i for i, b in enumerate(ba["id"]) if hp[i] and keep[i]}; qg = shapely.make_valid(qg); parts = []; hasp = set()
for i, b in enumerate(qa["bid"]):
    if b in pid and (qa["height"][i] or qa["nf"][i]): parts.append((i, pid[b])); hasp.add(pid[b])
for j in hasp: keep[j] = False
rec = []
def rings(g):
    g = shapely.simplify(g, 0.35)
    for p in shapely.get_parts(g):
        if p.geom_type == "Polygon" and p.area > 8:
            c = np.asarray(p.exterior.coords)[:-1]
            if len(c) > 240: c = np.asarray(p.simplify(2).exterior.coords)[:-1][:240]
            if len(c) >= 3:
                if not p.exterior.is_ccw: c = c[::-1]
                yield c
KI = np.nonzero(keep)[0]
for j in KI:
    for c in rings(bg[j]): rec.append((c, int(kind[j]), int(flr[j]), float(hh[j]), float(mh[j]), int(label[j]), int(r[j]*255)))
for i, j in parts:
    top = qa["height"][i] or qa["nf"][i]*3.6; lo = qa["mh"][i] or 0
    if top <= lo: continue
    for c in rings(qg[i]): rec.append((c, int(kind[j]), int(max(1, round(top/3.7))), float(top), float(lo), int(label[j]), int(r[j]*255)))
# 높이가 적힌 부분이 몸체의 일부뿐인 건물: 부분에 들지 않은 나머지 몸체를 채운다 (롯데월드, 용산역, 박물관들)
BODY = {"롯데월드": 34, "국립중앙박물관": 34, "서울역사박물관": 15, "국립민속박물관": 16, "영등포역": 30, "용산역": 34, "한국은행 화폐박물관": 15, "문화역서울284": 16, "국립현대미술관 과천관": 15}
byb = {}
for i, j in parts: byb.setdefault(j, []).append(i)
nrest = 0
for j, q in byb.items():
    base = [shapely.buffer(qg[i], .3) for i in q if (qa["mh"][i] or 0) < 4]; left = shapely.make_valid(bg[j]).difference(shapely.union_all(base)).buffer(-1).buffer(1) if base else bg[j]
    if left.area < 400 and left.area < area[j]*.12 or left.area < 60: continue
    top = max(qa["height"][i] or qa["nf"][i]*3.6 for i in q); h = BODY.get(nm[j]) or (min(hh[j], 18.0) if top > 28 and top >= hh[j]*.6 else hh[j])
    for g_ in shapely.get_parts(left):
        if g_.geom_type == "Polygon" and g_.area > 40:
            for c in rings(g_): rec.append((c, 7 if nm[j] in BODY else int(kind[j]), int(max(1, round(h/3.9))), float(h), 0.0, int(label[j]), int(r[j]*255))); nrest += 1
log("부분 건물의 나머지 몸체", nrest)
# 차로를 침범한 건물은 길 폭만큼 잘라 낸다. 거의 다 겹치면 길 위로 들어 올리거나(높은 건물) 뺀다
def pit_(e): o = e["open"].copy(); o[1:] |= e["open"][:-1]; return o   # 하늘이 트인 지하차도의 점
def open_air(e):
    if e.get("ug") and e["tun"].any(): return ~e["tun"].astype(bool) | pit_(e)
    g = land(e["x"], e["z"]); return ~(np.isfinite(e["y"]) & (np.nan_to_num(e["y"]) < g-5.4))   # 깊은 굴이 아닌 곳
Q_, QG_, QR_ = [], [], []
for i, e in enumerate(E):
    if e["k"] > 7: continue
    o = open_air(e) if e["tun"].any() else np.ones(len(e["x"]), bool)
    if not o.all(): o[1:] |= o[:-1].copy(); o[:-1] |= o[1:].copy()   # 굴 어귀는 한 점 더 안쪽까지
    q = np.nonzero(o)[0]
    for run in np.split(q, np.nonzero(np.diff(q) > 1)[0]+1):
        if len(run) > 1: Q_.append(i); QR_.append(run); QG_.append(shapely.linestrings(np.column_stack([e["x"][run], e["z"][run]])))
deg_ = {}
for e in E:
    if e["k"] <= 7: deg_[e["a"]] = deg_.get(e["a"], 0)+1; deg_[e["b"]] = deg_.get(e["b"], 0)+1
def strip_(i, g, r):
    """길이 지나는 자리. 다른 길과 이어지는 끝은 둥글게 둘러, 굽이마다 쐐기 모양으로 남는 틈을 없앤다"""
    e = E[i]; h = np.maximum(e["wv"][r]/2+(.45 if e["k"] <= 5 else .12), 1.62); o = [strip_poly(shapely.get_coordinates(g), h)]
    for end, q in ((0, e["a"]), (-1, e["b"])):
        if r[end] == (0 if end == 0 else len(e["x"])-1) and deg_[q] > 1: o.append(shapely.buffer(shapely.points(shapely.get_coordinates(g)[end]), h[end], quad_segs=4))
    return shapely.union_all(o)
QB = np.array([strip_(i, g, r) for i, g, r in zip(Q_, QG_, QR_)], object)
def corners_():
    """길모퉁이의 가각: 만나는 두 길 사이의 모서리를 둥글게 비워 차가 돌 자리를 낸다. 가장 큰 길의 자리에 더한다"""
    arm = {}
    for q, (i, r) in enumerate(zip(Q_, QR_)):
        e = E[i]
        if e["k"] > 6: continue
        for n, t, u in ((e["a"], r[0] == 0, (0, min(3, len(e["x"])-1))), (e["b"], r[-1] == len(e["x"])-1, (-1, -min(4, len(e["x"]))))):
            if t: v = np.array([e["x"][u[1]]-e["x"][u[0]], e["z"][u[1]]-e["z"][u[0]]], float); arm.setdefault(n, []).append((q, np.arctan2(v[1], v[0]), e["k"], (float(e["x"][u[0]]), float(e["z"][u[0]]))))
    N_ = [v for v in arm.values() if len(v) > 1 and (len(v) > 2 or abs(np.cos((v[0][1]-v[1][1])/2)) > .35)]; disc = shapely.buffer(shapely.points([v[0][3] for v in N_]), 15., quad_segs=4); at_ = np.repeat(np.arange(len(N_)), [len(v) for v in N_]); pc = shapely.intersection(QB[[a[0] for v in N_ for a in v]], disc[at_]); o = np.r_[0, np.cumsum([len(v) for v in N_])]; add_ = {}
    U = np.array([shapely.union_all(pc[a:b]) for a, b in zip(o[:-1], o[1:])], object); R = np.array([(4.2, 4.2, 4.2, 3.6, 2.8, 2.6, 2.2)[min(a[2] for a in v)] for v in N_]); F = shapely.difference(shapely.buffer(shapely.buffer(U, R, quad_segs=2), -R, quad_segs=2), shapely.buffer(U, .01)); F = shapely.intersection(F, shapely.buffer(disc, -2.5)); w = shapely.area(F) > .12
    for q in np.nonzero(w)[0]: add_.setdefault(min(N_[q], key=lambda a: a[2])[0], []).append(F[q])
    for q, v in add_.items(): QB[q] = shapely.union_all([QB[q], *[shapely.buffer(f, .03) for f in v]])
    log("가각을 비운 교차로", int(w.sum()), "/", len(N_))
corners_(); QT = shapely.STRtree(QB)
def yield_road(rec):
    """차로를 침범한 만큼 잘라 낸 건물 목록"""
    RP = np.array([shapely.polygons(c[0]) for c in rec]); RP = shapely.make_valid(RP); hits = {}
    for a_, b_ in zip(*QT.query(RP, predicate="intersects")): hits.setdefault(int(a_), []).append(int(b_))
    out_, cuts = [], [0, 0, 0]; nthru = 0
    for i, c in enumerate(rec):
        js = []; thru = False; off_g = 0.
        if i in hits:   # 게임이 1층 바닥으로 삼는 높이 (data.rs와 같은 식)
            r0 = c[0]; r1 = (r0+np.roll(r0, -1, 0))/2; gg = np.sort(np.r_[land(r0[:, 0], r0[:, 1]), land(r1[:, 0], r1[:, 1])]); low_ = float(land(r0[:, 0], r0[:, 1]).min()); g = float(np.clip(gg[len(gg)*7//10], low_, low_+4))+.12; g_lo = min(low_, g)
        for j in hits.get(i, []):
            # 겹친 바로 그 자리에서 길과 건물의 위아래를 견준다
            e = E[Q_[j]]; cut_ = QG_[j].intersection(shapely.buffer(RP[i], .3, quad_segs=1)); at_ = cut_.centroid if not cut_.is_empty else shapely.get_point(shapely.shortest_line(QG_[j], RP[i]), 0); r_ = QR_[j]; x0, z0 = at_.x, at_.y
            sa_ = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"][r_].astype(float)), np.diff(e["z"][r_].astype(float))))]; v_ = QG_[j].project(at_); yy_ = np.where(np.isfinite(e["y"][r_]), e["y"][r_], land(e["x"][r_], e["z"][r_])).astype(float); y = float(np.interp(v_, sa_, yy_))
            sky = bool(e.get("ug")) and pit_(e)[r_][np.clip(np.searchsorted(sa_, v_), 1, len(r_)-1)+np.array([-1, 0])].all()   # 하늘이 트인 지하차도 위에는 아무리 깊어도 건물이 떠 있을 수 없다
            if y-.4 > g+c[3]+2 or y+4.2 < (g+c[4] if c[4] > .1 else g_lo-3) and not sky: continue
            off_g = max(off_g, abs(y-float(land([x0], [z0])[0])))
            # 진입로는 건물로 들어가는 길이 많다: 모서리만 스치거나 꿰뚫고 지나갈 때만 다듬는다
            # 가운데 줄이 건물 안으로 들어가지 않고 옆을 스치기만 하는 길은 집을 길 폭만큼 깎는다
            if e["k"] == 7 and not sky and RP[i].intersection(QB[j]).area > RP[i].area*.15 and QG_[j].intersection(RP[i]).length > 1.5 and not (deg_[e["a"]] > 1 and deg_[e["b"]] > 1 and QG_[j].intersection(RP[i]).length > 1.5 and all(shapely.distance(shapely.get_point(QG_[j], q), RP[i]) > .3 for q in (0, -1))): continue   # 양쪽으로 빠져나가 다른 길과 이어지면 지나는 길이다
            js.append(j)
            # 큰 건물을 꿰뚫고 지나가는 길: 넓이로는 얼마 안 되어도 막히면 안 된다
            thru |= QG_[j].intersection(RP[i]).length > 1.5 and all(shapely.distance(shapely.get_point(QG_[j], q), RP[i]) > 0 or shapely.distance(shapely.get_point(QG_[j], q), RP[i].boundary) < 2.5 for q in (0, -1))
        if not js: out_.append(c); continue
        left = shapely.make_valid(RP[i].difference(shapely.union_all(QB[js]))); left = left.buffer(-.3, join_style="mitre").buffer(.3, join_style="mitre")   # 가시처럼 남은 조각을 턴다
        a0, a1 = RP[i].area, left.area
        if a0-a1 < .35 and not thru: out_.append(c); continue
        nthru += a1 > a0*.985
        if a1 < a0*.35:
            if c[3] > 14 and off_g < 1.5: out_.append((*c[:4], 5.2, *c[5:])); cuts[1] += 1
            else: cuts[2] += 1
            continue
        cuts[0] += 1
        for q in shapely.get_parts(left):
            if q.geom_type == "Polygon" and q.area > max(12, a0*.06):
                for ring_ in rings(shapely.Polygon(q.exterior).buffer(-.05)): out_.append((ring_, *c[1:]))
    return out_, cuts, nthru
out_, cuts, nthru = yield_road(rec)
rec = out_; log("road conflicts: 자름/들어올림/뺌", cuts, "꿰뚫린 큰 건물", nthru)
bt = np.array([[c[0][:, 0].mean(), c[0][:, 1].mean()] for c in rec]); bti = np.floor(bt/TILE).astype(int)
log("records", len(rec), np.bincount([c[1] for c in rec]))
BPOLY = np.array([shapely.polygons(c[0]) for c in rec]); BT = shapely.STRtree(BPOLY)
# --- 지표 분류 도형 ---
CL = {"park": 1, "grass": 1, "garden": 1, "village_green": 1, "recreation_ground": 1, "cemetery": 1, "golf_course": 1, "fairway": 1, "rough": 1, "green": 1, "dog_park": 1, "meadow": 1, "flowerbed": 1, "nature_reserve": 1, "tee": 1, "brownfield": 0, "construction": 0,
      "farmland": 5, "farmyard": 5, "orchard": 5, "allotments": 5, "vineyard": 5, "greenhouse_horticulture": 5, "plant_nursery": 5, "residential": 7, "industrial": 11, "works": 11, "commercial": 6, "retail": 6, "school": 17, "kindergarten": 17, "university": 1, "education": 1, "college": 1,
      "pedestrian": 6, "plaza": 6, "pitch": 10, "track": 10, "playground": 17, "bunker": 3, "railway": 18, "traffic_island": 1}
ORD = ["residential", "industrial", "works", "commercial", "retail", "farmland", "farmyard", "orchard", "allotments", "vineyard", "nature_reserve", "cemetery", "golf_course", "park"]
SH = []   # (도형, 값)
ca, cg_ = load("land_cover", "subtype in ('forest','crop')", "subtype"); SH += [(p, 2 if s == "forest" else 5) for g, s in zip(shapely.make_valid(cg_), ca["subtype"]) for p in shapely.get_parts(g)]
o = sorted((i for i in range(len(lg)) if lcls[i] in CL), key=lambda i: ORD.index(lcls[i]) if lcls[i] in ORD else 99); first = [i for i in o if lcls[i] in ORD]; rest = [i for i in o if lcls[i] not in ORD]
SH += [(lg[i], CL[lcls[i]]) for i in first]
SH += [(p, 15) for p, c in zip(ag, acl) if c in ("airport", "international_airport") and p.area > 1e6]
na, ng = load("land", "class in ('wood','forest','scrub','grassland','sand','beach','bare_rock','wetland','heath','grass')", "class")
LC = {"wood": 2, "forest": 2, "scrub": 2, "heath": 1, "grassland": 1, "grass": 1, "sand": 3, "beach": 3, "bare_rock": 13, "wetland": 14}
SH += [(g, LC[c]) for g, c in zip(shapely.make_valid(ng), na["class"])]; SH += [(lg[i], CL[lcls[i]]) for i in rest]
SH += [(g, 16 if c == "apron" else 8) for g, c in zip(ag, acl) if c in ("apron", "parking")]; SH += [(g, 2) for g in mil]
wa, wg = load("water", "class not in ('wastewater')", "class"); wg = shapely.make_valid(wg); SH += [(g.difference(RWC) if g.intersects(RWC) else g, 4) for g in wg if g.area > 0]
fa, fgeo = load("segment", "class in ('footway','path','cycleway','steps','track') and subtype='road'", "class,level_rules lr,road_flags rf")
ug = np.array([bool(q) and min(v["value"] for v in q) < 0 or "is_tunnel" in str(f) or "is_indoor" in str(f) for q, f in zip(fa["lr"], fa["rf"])]); fgeo2 = shapely.simplify(fgeo[~ug], 0.3); fcl = np.array(fa["class"], object)[~ug]
SH += [(g, 19 if c == "cycleway" else 12) for g, c in zip(shapely.buffer(fgeo2, 1.5, quad_segs=1), fcl) if not shapely.contains_properly(IN, g)]
SH = [(g, v) for g, v in SH if not g.is_empty and g.area > 4]; SG = np.array([s[0] for s in SH], object); SV = np.array([s[1] for s in SH]); STS = shapely.STRtree(SG)
# 도로 리본
def ln(e): return shapely.linestrings(np.column_stack([e["x"], e["z"]]))
GND = [i for i, e in enumerate(E) if e["k"] <= 10 and e["k"] != 9 or e["k"] == 9]
eg = np.array([ln(e) for e in E], object); 
def flush_(e):   # 땅과 맞닿은 점: 높이가 적혀 있어도 땅에서 1.1 m 안이면 땅 위의 길이다. 굴은 어귀까지만, 파인 길은 전부 바닥을 차지한다
    if e["k"] > 7: return ~np.isfinite(e["y"]) & ~e["tun"].astype(bool)
    if e.get("ug") and e["tun"].any(): return ~e["tun"].astype(bool) | pit_(e)   # 지하차도: 트인 곳은 바닥까지 다 차지하고, 덮인 곳은 땅에 아무것도 없다
    d = np.nan_to_num(e["y"]-land(e["x"], e["z"])); return (d < 1.1) & (~e["tun"].astype(bool) | (d > -1.6))
FL = [flush_(e) for e in E]; up = np.array([f.mean() < .5 for f in FL]); part = np.array([bool(f.any()) and (not f.all() or bool(e["open"].any())) for e, f in zip(E, FL)])
def runs(i, h, f=None):   # 땅에 닿은 토막들의 모양. h는 점마다의 반폭
    e = E[i]; f = FL[i] if f is None else f; p = np.column_stack([e["x"], e["z"]]).astype(float); c = np.flatnonzero(np.diff(np.r_[False, f, False].astype(int))); o = [strip_poly(p[a:b], h[a:b], caps=True) for a, b in zip(c[::2], c[1::2]) if b-a > 1]; return shapely.union_all(o) if o else shapely.Polygon()
ew = np.array([e["w"] for e in E]); ek = np.array([e["k"] for e in E])
wide = np.array([np.ptp(e["wv"]) > .05 for e in E]); RB = shapely.buffer(eg, ew/2, quad_segs=3, cap_style="round")
def cap_(q): return [shapely.to_wkb(strip_poly(np.column_stack([E[i]["x"], E[i]["z"]]).astype(float), E[i]["wv"]/2, caps=True)) for i in q]
wi_ = np.nonzero(wide)[0]; log("폭이 바뀌는 길", len(wi_))
with get_context("fork").Pool(4) as pool: RB[wi_] = shapely.from_wkb(np.array([g for q in pool.map(cap_, np.array_split(wi_, 64)) for g in q], object))
RG = RB.copy()   # 땅에 닿은 부분만의 노면
def run_(q): return [shapely.to_wkb(runs(i, E[i]["wv"]/2+.45*pit_(E[i]))) for i in q]
pi_ = np.nonzero(part & (ek <= 7))[0]; log("뜨거나 묻힌 토막이 섞인 길", len(pi_), "땅에 닿은 길", int((~up).sum()))
with get_context("fork").Pool(4) as pool: RG[pi_] = shapely.from_wkb(np.array([g for q in pool.map(run_, np.array_split(pi_, 64)) for g in q], object))
# 막 떠오르는 램프: 밑으로 사람이 지날 만큼 높지 않은 토막에는 옆 큰길의 보도판을 깔지 않는다
RISE = []
for i, e in enumerate(E):
    if e["k"] > 7 or e.get("ug") or FL[i].all() or not np.isfinite(e["y"]).any(): continue
    d_ = np.nan_to_num(e["y"]-land(e["x"], e["z"]), nan=9.); f_ = (d_ < 3.4) & ~e["tun"].astype(bool); f_ &= ~FL[i] | np.r_[False, ~FL[i][:-1]] | np.r_[~FL[i][1:], False]
    if f_.any(): g_ = runs(i, e["wv"]/2+.45, f_); RISE += [] if g_.is_empty else [g_]
RISE = np.array(RISE, object); RIT = shapely.STRtree(RISE); log("막 떠오르는 토막", len(RISE))
low_ = np.array([bool(f.any()) for f in FL]) & ((ek <= 7) | ~up)
log("노면 모양"); RT = shapely.STRtree(RB)
rwp = np.array([shapely.linestrings([q["a"], q["b"]]).buffer(q["w"]/2+4, cap_style="flat") for q in RW])
wpoly, wlev, wflat = pickle.load(open(OUT+"water.pkl", "rb")); wpoly = np.array([p.difference(RWC) if p.intersects(RWC) else p for p in wpoly], object)
# 잠실수중보: 물높이가 바뀌는 선을 지도에 그려진 보의 자리(잠실대교 바로 아래)로 옮긴다
_a, _d = np.array([14645.0, -30.0]), np.array([0.5261, 0.8504]); _n = np.array([-_d[1], _d[0]])
_ds = shapely.polygons([_a-_d*420, _a+_d*1050, _a+_d*1050+_n*620, _a-_d*420+_n*620]); _hi = [i for i, l in enumerate(wlev) if abs(l-3.55) < 0.06 and wpoly[i].area > 1e7 and wpoly[i].intersects(_ds)]; _lo = [i for i, l in enumerate(wlev) if l < 1.6 and wpoly[i].area > 1e7 and wpoly[i].intersects(_ds)]
if len(_hi) == 1 and len(_lo) == 1:
    cut = wpoly[_hi[0]].intersection(_ds); wpoly[_lo[0]] = shapely.union_all([wpoly[_lo[0]], cut.buffer(0.05)]); wpoly[_hi[0]] = wpoly[_hi[0]].difference(_ds); log("수중보 아래로 옮긴 물", round(cut.area))
else: log("수중보 자리를 찾지 못함", _hi, _lo)
def dry():
    """물낯에 잠기는 노면 둘레의 물을 걷어 낸다: 낮은 천변길과 둑길, 다리로 적히지 않은 개천 건널목. 높이 지나는 다리 밑의 물은 그대로 둔다"""
    T = shapely.STRtree(wpoly); cut = defaultdict(list); n = 0
    for i in np.unique(T.query(eg, predicate="intersects")[0]):
        e = E[i]
        if e["k"] > 7 or len(e["x"]) < 2: continue
        p = np.c_[e["x"], e["z"]].astype(float); s_ = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]
        if s_[-1] < .5: continue
        t = np.linspace(0, s_[-1], int(s_[-1]/3)+2); q = np.c_[np.interp(t, s_, p[:, 0]), np.interp(t, s_, p[:, 1])]; g = land(q[:, 0], q[:, 1])+.05; y = np.asarray(e["y"], float); y = np.interp(t, s_, np.where(np.isfinite(y), y, land(p[:, 0], p[:, 1])+.05)); w = np.interp(t, s_, e["wv"]); tn = np.interp(t, s_, np.asarray(e["tun"], float)) > .5
        a, b = T.query(shapely.points(q), "dwithin", distance=w/2+3)
        for v in np.unique(b):
            m = np.zeros(len(t), bool); m[a[b == v]] = True; m &= ~tn & (y < (wlev[v]+.45 if wflat[v] else g+.55))
            if not m.any(): continue
            m = nd.binary_dilation(m); j = np.nonzero(m[1:] & m[:-1])[0]; n += 1
            if len(j): cut[v].append(shapely.union_all(shapely.buffer(shapely.linestrings(np.stack([q[j], q[j+1]], 1)), np.maximum(w[j], w[j+1])/2+(3.2 if e["k"] <= 5 else 1.4), quad_segs=2)))
    for v, c in cut.items(): wpoly[v] = shapely.make_valid(wpoly[v].difference(shapely.union_all(c)))
    log("물에 잠기던 길 둘레의 물을 걷어 냄: 길", n, "물", len(cut))
dry()
WT = shapely.STRtree(wpoly)
# --- 지도에 빠진 집: 빈 블록을 둘레와 같은 집으로 메운다 (infill.py) ---
import infill
from looks import CLEAR as LCLEAR
sa_, sg_ = load("place", "confidence > 0.35", "id"); sc_ = shapely.get_coordinates(sg_)
HERO = [(4850.0, -5100.0, 640.0)]   # 사진과 맞춰 둔 광화문~종각
NEW = infill.run(rec, E, up, SG, SV, wpoly, np.r_[lg, mil], np.r_[lcls, ["military"]*len(mil)].astype(object), sc_, list(LCLEAR)+HERO, lambda x, z: land(x, z), TILE, (TX0, TX1, TZ0, TZ1), log)
n_ = len(NEW); NEW, c_, _ = yield_road(NEW); log("메운 집을 새 길에 맞춤", n_, "→", len(NEW), c_); rec += NEW; bt = np.array([[c[0][:, 0].mean(), c[0][:, 1].mean()] for c in rec]); bti = np.floor(bt/TILE).astype(int); BPOLY = np.array([shapely.polygons(c[0]) for c in rec]); BT = shapely.STRtree(BPOLY); NTR = shapely.STRtree(BPOLY[len(rec)-len(NEW):]) if NEW else None
log("메운 집", len(NEW), np.bincount([c[1] for c in NEW], minlength=3) if NEW else "")
print("활주로와 만나는 지상 도로:", [(E[i]["k"], E[i]["nm"], round(shapely.length(shapely.intersection(eg[i], RWC)))) for i in RT.query(RWC, predicate="intersects") if E[i]["k"] != 10 and not up[i]][:40])
# 땅 이름은 동네 이름만 남긴다 (통·반, 광장, 쉼터는 지도를 어지럽힌다)
def tidy(p):
    out = []
    for a in p:
        if a[1] == "동" and not re.search(r"^[가-힣][가-힣0-9·]*(동|가|읍|면|리|로)$", a[0]): continue
        if any(b[0] == a[0] and b[1] == a[1] and np.hypot(b[2]-a[2], b[3]-a[3]) < 1500 for b in out): continue
        out.append(a)
    return out
# 이름
names = [""]; nid = {"": 0}
KOR = {"ソウル橋": "서울교", "Seonyu Bridge": "선유교", "Hangangdaegyo Bridge": "한강대교", "Seongsu Bridge": "성수대교", "Yeongdongdaegyo Bridge": "영동대교", "Gunjagyo Bridge": "군자교", "Jamsilcheolgyo": "잠실철교", "Hyeonchungno": "현충로", "World Cup-ro": "월드컵로", "Sincheon-ro 79beon-gil": "신천로79번길", "Baekbeom-ro 506beon-gil": "백범로506번길", "Baekbeom-ro 39-gil": "백범로39길", "Yongin - Seoul Gosokdoro": "용인서울고속도로", "Gwansugyo Bridge": "관수교", "silnice Sjednocení": "통일로", "東小門路13街": "동소문로13길", "Buram-ro": "불암로", "Rodeogeori": "로데오거리"}   # 지도에 한글 이름이 빠진 길. 여기 없으면 이름 없이 둔다
def nameid(s):
    s = KOR.get(s, s); s = s if s and re.search("[가-힣]", s) else None
    if not s: return 0
    if s not in nid: nid[s] = len(names); names.append(s)
    return nid[s]
for e in E: e["ni"] = nameid(e["nm"])
def mid_(e):   # 길이로 한가운데: 부딪힘은 제 타일에서 320 m까지만 뻗는다
    c = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"].astype(float)), np.diff(e["z"].astype(float))))]; return [np.interp(c[-1]/2, c, e["x"]), np.interp(c[-1]/2, c, e["z"])]
em = np.array([mid_(e) for e in E]); eti = np.floor(em/TILE).astype(int)
# 시설물 방향
ld = [i for i, e in enumerate(E) if e["k"] <= 6 and not up[i]]; rp = np.concatenate([np.column_stack([e["x"], e["z"]]) for e in (E[i] for i in ld)]); ro = np.concatenate([np.full(len(E[i]["x"]), i) for i in ld]); rk = np.concatenate([np.arange(len(E[i]["x"])) for i in ld])
rt = cKDTree(rp); dn, jn = rt.query(pc, workers=3); pts = []; zeb = []
for q in range(len(pc)):
    x, z = pc[q]; t = pt[q]
    if not inb(x, z) or RWC.contains(shapely.points(x, z)) or shapely.contains_xy(IN, x, z): continue
    i, k = ro[jn[q]], rk[jn[q]]; e = E[i]; a, b = max(k-1, 0), min(k+1, len(e["x"])-1); an = np.arctan2(e["z"][b]-e["z"][a], e["x"][b]-e["x"][a]); par = 0
    if t == 3:
        if dn[q] > 14 or e["k"] > 5: continue
        if e["tun"][max(k-1, 0):k+2].any(): continue
        zeb.append((i, float(shapely.line_locate_point(eg[i], shapely.points(x, z))))); continue
    if t in (1, 2, 9) and dn[q] < 60: par = min(int(e["w"]), 255)
    pts.append((int(t), x, z, int(round(an/(2*np.pi)*256)) % 256, par))
import zebra
zeb, n_ = zebra.align(E, eg, sg, trim, zeb, up); log("횡단보도: 지도 자리로 옮긴 신호 앞", n_[0], "겹쳐서 뺀 것", n_[1], "맞은편에 이은 것", n_[2], "그중 옮긴 것", n_[3], "남은 것", len(zeb))
for i, d in zeb:
    e = E[i]; (x, z), a, b = (shapely.get_coordinates(shapely.line_interpolate_point(eg[i], v))[0] for v in (d, max(d-1.5, 0), d+1.5))
    if inb(x, z): pts.append((3, x, z, int(round(np.arctan2(b[1]-a[1], b[0]-a[0])/(2*np.pi)*256)) % 256, min(int(np.interp(d, np.r_[0, np.cumsum(np.hypot(np.diff(e["x"].astype(float)), np.diff(e["z"].astype(float))))], e["wv"])), 255)))
oa, og = load("land", "class='tree'", "class"); oc = shapely.get_coordinates(shapely.centroid(og)); pts += [(5, x, z, 0, 0) for x, z in oc if inb(x, z) and not RWC.contains(shapely.points(x, z))]
if NTR is not None:   # 새로 메운 집 안에 든 나무와 기둥은 뺀다
    hit = set(int(i) for i in NTR.query(shapely.points([p[1] for p in pts], [p[2] for p in pts]), predicate="dwithin", distance=0.6)[0]); pts = [p for i, p in enumerate(pts) if i not in hit]
pti = np.array([[int(np.floor(p[1]/TILE)), int(np.floor(p[2]/TILE))] for p in pts])
log("prepared", len(SH), "shapes", len(pts), "points", len(names), "names")
def group(ti):
    d = {}
    for i, (a, b) in enumerate(ti): d.setdefault((a, b), []).append(i)
    return d
GB, GE, GP = group(bti), group(eti), group(pti)
q16 = lambda v, o, s: np.clip(np.round((np.asarray(v)-o)*s), -32767, 32767).astype("<i2")
def ringb(c, ox, oz): return np.column_stack([q16(c[:, 0], ox, 32), q16(c[:, 1], oz, 32)]).astype("<i2").tobytes()
def polyb(p, ox, oz):
    rs = [p.exterior]+[r for r in p.interiors if abs(shapely.area(shapely.polygons(r))) > 3]; rs = rs[:255]; o = struct.pack("<B", len(rs))
    for r in rs: c = np.asarray(r.coords)[:-1]; o += struct.pack("<H", len(c))+ringb(c, ox, oz)
    return o
def ras(shapes, ox, oz, w, h, res, fill=0, dtype=np.uint8, at=False):
    sh = [(shapely.transform(g, lambda a: a*[1, -1]), v) for g, v in shapes]
    return rasterize(sh, out_shape=(h, w), transform=from_origin(ox, -oz, res, res), fill=fill, dtype=dtype, all_touched=at) if sh else np.full((h, w), fill, dtype)
# --- 둥근 모퉁이: 두 길이 만나는 구석을 굽은 경계석으로 잇는다 ---
SUNK = {n for n, L in inc.items() if any(E[i].get("ug") and E[i]["tun"][-q] and E[i]["y"][-q] < float(land([nodes[n][0]], [nodes[n][1]])[0])-.6 for i, q in L)}   # 땅 밑에서 갈라지는 자리
JN = [n for n, L in inc.items() if len(L) >= 3 and n not in SUNK and not any(up[i] for i, _ in L)]; JT = {}
RN = [n for n, L in inc.items() if len(L) >= 3 and all(E[i]["k"] <= 7 for i, _ in L) and any(np.isfinite(E[i]["y"][-q]) for i, q in L) and not any(E[i]["tun"][-q] for i, q in L)]   # 땅에서 뜬 교차로 (고가 끝, 다리목, 비탈)
def off_(n): return max(abs(E[i]["y"][-q]-float(hills([nodes[n][0]], [nodes[n][1]])[0])-.05) for i, q in inc[n] if np.isfinite(E[i]["y"][-q]))
NEAR_ = [n for n in RN if off_(n) <= .13]; RN = sorted(set(RN)-set(NEAR_))   # 땅과 거의 같은 높이면 땅 위에 그리는 모퉁이로 넉넉하다
JN = sorted((set(JN) | set(NEAR_))-set(RN))
for n in JN+RN: JT.setdefault((int(np.floor(nodes[n][0]/TILE)), int(np.floor(nodes[n][1]/TILE))), []).append(n)
# 지하차도가 교차로 한가운데를 지나는 자리: 천장 위에 차도를 깐다
PLATE = []
for e in E:
    if e["k"] > 7 or not e["slab"][:-1].any(): continue
    c = np.flatnonzero(np.diff(np.r_[False, e["slab"][:-1], False].astype(int)))
    for a, b in zip(c[::2], c[1::2]): PLATE.append((strip_poly(np.column_stack([e["x"], e["z"]]).astype(float)[a:b+1], e["wv"][a:b+1]/2+.7), min(e["k"], 3)))
log("교차로 한가운데를 덮은 자리", len(PLATE))
def lift(n): return max(float(E[i]["y"][-q]-hills([E[i]["x"][-q]], [E[i]["z"][-q]])[0]) if np.isfinite(E[i]["y"][-q]) else 0. for i, q in inc[n])
LIFT = {n: lift(n) for n in RN}; log("모퉁이를 이을 교차로", len(JN), "높이가 적힌 교차로", len(RN), "1.1 m 넘게 뜬 것", sum(v > 1.1 for v in LIFT.values()))
# 뜬 길들로 둘러싸인 구멍: 둘레의 길을 모두 만나는 가짜 교차로(음수 번호)로 적어 모퉁이처럼 메운다
import pockets
POCK = []
for q, (p, mine) in enumerate(pockets.find(E, hills, land)): inc[-1-q] = [(i, 0) for i in mine]; POCK.append((p, -1-q))
log("뜬 길 사이의 구멍을 덮은 자리", len(POCK), "넓이", round(sum(p.area for p, _ in POCK)))
def high(n, P):
    """뜬 교차로의 모퉁이 점들의 높이: 맞닿은 길의 노면을 따르고, 굽은 바깥 변은 두 길 사이를 고르게 잇는다"""
    S_ = np.zeros(len(P)); W_ = np.zeros(len(P)); gq = hills(P[:, 0], P[:, 1])+.05; ss = lambda p, q, v: (lambda u: u*u*(3-2*u))(np.clip((v-p)/(q-p), 0, 1)); k = np.arange(len(P))
    for i, _ in inc[n]:
        e = E[i]; p = np.column_stack([e["x"], e["z"]]).astype(float); g = hills(p[:, 0], p[:, 1])+.05; y = np.where(np.isfinite(e["y"]), e["y"], g).astype(float); a, d = p[:-1], p[1:]-p[:-1]; t = np.clip(((P[:, None]-a)*d).sum(2)/np.maximum((d**2).sum(1), 1e-4), 0, 1); F = a+d*t[..., None]; D = np.hypot(P[:, None, 0]-F[..., 0], P[:, None, 1]-F[..., 1]); j = D.argmin(1); t, F, D = t[k, j], F[k, j], D[k, j]
        yj = y[j]*(1-t)+y[j+1]*t; gf = hills(F[:, 0], F[:, 1])+.05; h_ = yj-gf; fl = np.where(h_ > 0, ss(.3, 3.2, h_), ss(.2, 1.6, -h_)); w = 1/(np.maximum(D-(e["wv"][j]*(1-t)+e["wv"][j+1]*t)/2, 0)+.03)**2; cm = min([.060, .070, .090, .110, .160, .180, .300, .350][min(e["k"], 7)], .045 if e["br"].any() and not e.get("span") else 1.)*D; S_ += w*(yj+np.clip((gq-gf)*(1-fl), -cm, cm)); W_ += w
    return S_/W_
def fills(n, p, ox, oz):
    """뜬 교차로의 모퉁이 하나: 세모로 나눈 면과, 길에 닿지 않는 바깥 변"""
    T = np.array([shapely.get_coordinates(t)[:3] for t in shapely.get_parts(shapely.constrained_delaunay_triangles(p))]); c = shapely.get_coordinates(shapely.orient_polygons(shapely.polygons(shapely.get_exterior_ring(p))))[:-1]
    al = shapely.union_all([strip_poly(np.column_stack([E[i]["x"], E[i]["z"]]).astype(float), E[i]["wv"]/2, caps=True) for i, _ in inc[n]]); far = shapely.distance(shapely.points((c+np.roll(c, -1, 0))/2), al) > .045; yc = high(n, c); m = len(c); ch = []
    rec_ = lambda q, z: b"".join(struct.pack("<hhf", int(round((a[0]-ox)*32)), int(round((a[1]-oz)*32)), float(b_)) for a, b_ in zip(q, z))
    if far.any() and not far.all():
        s0 = next(q for q in range(m) if far[q] and not far[q-1]); q = 0
        while q < m:
            if not far[(s0+q) % m]: q += 1; continue
            a = q
            while q < m and far[(s0+q) % m]: q += 1
            ch.append([(s0+v) % m for v in range(a, q+1)])
    return struct.pack("<BBH", min(E[i]["k"] for i, _ in inc[n]), int(any(bool(E[i]["br"][-q]) for i, q in inc[n])), len(T))+rec_(T.reshape(-1, 2), high(n, T.reshape(-1, 2)))+struct.pack("<B", len(ch))+b"".join(struct.pack("<H", len(v))+rec_(c[v], yc[v]) for v in ch)
def corners(n):
    A = []
    for i, q in inc[n]:
        e = E[i]; p = np.column_stack([e["x"], e["z"]]).astype(float); h = e["wv"]/2; p, h = (p[::-1], h[::-1]) if q else (p, h); s = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; m = int(np.searchsorted(s, 30)); m = min(max(m, 1), len(p)-1)
        c = shapely.get_coordinates(shapely.simplify(shapely.linestrings(p[:m+1]), .02)); g = strip_poly(p[:m+1], h[:m+1], caps=True); v = p[min(np.searchsorted(s, 9), len(p)-1)]-p[0]; A.append((np.arctan2(v[1], v[0]), e["k"], bool(e["link"]), g))
    A.sort(key=lambda a: a[0]); al = shapely.union_all([a[3] for a in A]); out = []
    for a, b in zip(A, A[1:]+A[:1]):
        t = np.degrees((b[0]-a[0]) % (2*np.pi)); k = max(a[1], b[1])
        if not 28 < t < 160 or k > 7: continue
        r = (7.0 if k <= 3 else 5.0 if k <= 5 else 3.0 if k == 6 else 2.4)*(1 if t > 55 else .5); r = min(r, 3.0) if a[2] or b[2] else r
        u = shapely.union_all([a[3], b[3]]); out.append(u.buffer(r, quad_segs=6).buffer(-r, quad_segs=6).intersection(shapely.Point(*nodes[n]).buffer(30)))
    if not out: return []
    f = shapely.union_all(out).difference(al.buffer(-.02)); bi = BT.query(f, predicate="intersects")
    if len(bi): f = f.difference(shapely.union_all(shapely.buffer(BPOLY[bi], .3, quad_segs=1)))
    if n in LIFT:   # 같은 높이로 곁을 지나는 다른 길 위에는 덮지 않는다
        mine = {i for i, _ in inc[n]}; zone = shapely.Point(*nodes[n]).buffer(24)
        for i in mine: f = f.difference(shapely.buffer(RB[i], -.02).difference(zone))   # 이 교차로의 길이 굽어 돌아와 겹치는 자리
        yn = max(E[i]["y"][-q] for i, q in inc[n] if np.isfinite(E[i]["y"][-q]))
        for i in RT.query(f, predicate="intersects"):
            if i in mine or ek[i] > 7: continue
            e = E[i]; j = int(np.hypot(e["x"]-nodes[n][0], e["z"]-nodes[n][1]).argmin()); y_ = e["y"][j] if np.isfinite(e["y"][j]) else hills([e["x"][j]], [e["z"][j]])[0]
            if abs(y_-yn) < 1.6: f = f.difference(shapely.buffer(RB[i], .02))
    # 길 가장자리를 따라 난 종이처럼 얇은 부스러기는 버린다
    return [shapely.simplify(p, .03) for p in shapely.get_parts(shapely.make_valid(f)) if p.geom_type == "Polygon" and .12 < p.area < 90 and p.buffer(-.12).area > .04]
def row(tz):
    out = []; low = []
    for tx in range(TX0, TX1):
        ox, oz = tx*TILE, tz*TILE; bx = shapely.box(ox, oz, ox+TILE, oz+TILE)
        si = np.sort(STS.query(bx, predicate="intersects")); lc = ras([(SG[i], int(SV[i])) for i in si], ox, oz, 256, 256, 2)
        ri = RT.query(bx, predicate="intersects"); rg = ri[low_[ri]]
        side = []
        maj_ = rg[(ek[rg] >= 1) & (ek[rg] <= 5) & (ew[rg] > 5)]; fil = [(p, min(E[i]["k"] for i, _ in inc[n]), n) for a in (-1, 0, 1) for b in (-1, 0, 1) for n in JT.get((tx+a, tz+b), []) if ox-30 < nodes[n][0] < ox+TILE+30 and oz-30 < nodes[n][1] < oz+TILE+30 for p in corners(n)] + [(p, k, None) for p, k in PLATE if p.intersects(bx)]; high_ = [(p, n) for p, n in [(p, n) for p, _, n in fil if n in LIFT]+POCK if ox <= p.centroid.x < ox+TILE and oz <= p.centroid.y < oz+TILE]; fil = [(p, k, n) for p, k, n in fil if LIFT.get(n, 0) < 1.1]
        road_u = shapely.union_all(np.r_[RG[rg[ek[rg] <= 7]], np.array([p for p, _, _ in fil], object)]) if len(rg) else shapely.Polygon()
        if len(maj_):
            wd = np.select([ek[maj_] <= 2, ek[maj_] == 3], [4.6, 3.8], 2.8); sw = shapely.union_all([runs(i, E[i]["wv"]/2+d_) if part[i] else strip_poly(shapely.get_coordinates(eg[i]), E[i]["wv"]/2+d_) if wide[i] else shapely.buffer(eg[i], ew[i]/2+d_, quad_segs=3, cap_style="flat") for i, d_ in zip(maj_, wd)]).intersection(bx)
            sw = sw.difference(road_u); qi = RIT.query(bx, predicate="intersects")
            if len(qi): sw = sw.difference(shapely.union_all(RISE[qi]))
            bi = BT.query(bx, predicate="intersects")
            if len(bi): sw = sw.difference(shapely.union_all(shapely.buffer(BPOLY[bi], 0.25, quad_segs=1)))
            wi = WT.query(bx, predicate="intersects")
            if len(wi): sw = sw.difference(shapely.union_all(wpoly[wi]))
            for p in shapely.get_parts(shapely.make_valid(shapely.simplify(sw.buffer(-0.3).buffer(0.3, quad_segs=3), 0.04))):
                if p.geom_type == "Polygon" and p.area > 6: side.append(p)
        lc |= 0
        sr = ras([(p, 1) for p in side], ox, oz, 256, 256, 2); lc[sr > 0] = 9
        rr = ras([(RG[i], 1) for i in rg if ek[i] <= 7 and not RG[i].is_empty]+[(p, 1) for p, _, _ in fil], ox, oz, 256, 256, 2, at=True); lc[rr > 0] = 32 | 8
        rl = ras([(RB[i], 1) for i in rg if ek[i] == 8], ox, oz, 256, 256, 2, at=True); lc[(rl > 0) & (rr == 0)] = 18
        rp_ = [(RB[i], 1) for i in rg if ek[i] == 10]; rz = ras(rp_, ox, oz, 256, 256, 2); lc[rz > 0] = 32 | 16
        for w_ in rwp:
            if w_.intersects(bx): lc[ras([(w_, 1)], ox, oz, 256, 256, 2) > 0] = 32 | 8
        bi = BT.query(bx, predicate="intersects"); br = ras([(BPOLY[i], 1) for i in bi], ox, oz, 256, 256, 2, at=True); lc[br > 0] |= 128
        low.append(np.where(lc[4::8, 4::8] & 128, 20+0*lc[4::8, 4::8], lc[4::8, 4::8] & 63))
        B = GB.get((tx, tz), []); b = [struct.pack("<I", len(B))]
        for i in B:
            c, k, f, h, m, lab, sd = rec[i]; g = land(c[:, 0], c[:, 1]); base = float(g.min()); h2 = h+min(float(g.max()-g.min()), 6)*0.5
            b.append(struct.pack("<BBHhHHBB", k, min(f, 255), min(int(h2*16), 65535), int(base*16), int(m*16), min(lab, 65535), sd, len(c))+ringb(c, ox, oz))
        EE = GE.get((tx, tz), []); b.append(struct.pack("<I", len(EE)))
        for i in EE:
            e = E[i]; m = len(e["x"]); y = np.where(np.isfinite(e["y"]), np.clip(np.round(np.nan_to_num(e["y"])*32), -32000, 32000), -32768).astype("<i2")
            b.append(struct.pack("<BBBHHIIBBH", e["k"], e["n"] | 128*bool(e["k"] in (2, 3) and e["n"] >= (4 if e["ow"] else 6) and e["nm"] in BUS), e["ow"] | 2*bool(e["link"]) | 4*bool(e["br"].any() and not e.get("span")) | 8*bool(e["tun"].any()) | 16*bool(sg[i, 0]) | 32*bool(sg[i, 1]) | 64*bool(axis[i, 0]) | 128*bool(axis[i, 1]), int(e["w"]*32), e["ni"], NID[e["a"]], NID[e["b"]], int(trim[i, 0]*4), int(trim[i, 1]*4), m))
            b.append(np.column_stack([q16(e["x"], ox, 16), q16(e["z"], oz, 16), y]).astype("<i2").tobytes()); b.append((e["br"].astype(np.uint8) | 2*e["tun"].astype(np.uint8) | sum(v*e[a].astype(np.uint8) for a, v in zip(PIT, (4, 16, 32, 64, 128))) | 8*(e["tun"].astype(bool) & bool(e.get("ug"))).astype(np.uint8)).astype(np.uint8).tobytes()); b.append(np.round(e["wv"]*128).astype("<u2").tobytes())
        b.append(struct.pack("<H", len(side)))
        for p in side: b.append(polyb(p, ox, oz))
        W = []
        for i in WT.query(bx, predicate="intersects"):
            for p in shapely.get_parts(shapely.simplify(shapely.intersection(wpoly[i], bx.buffer(2)), 0.6)):
                if p.geom_type == "Polygon" and p.area > 20: W.append((p, i))
        b.append(struct.pack("<H", len(W)))
        for p, i in W: b.append(struct.pack("<Bf", 0 if wflat[i] else 1, float(wlev[i]))+polyb(p.segmentize(24) if not wflat[i] else p, ox, oz))
        Q = GP.get((tx, tz), []); b.append(struct.pack("<I", len(Q)))
        for i in Q: t, x, z, a, w_ = pts[i]; b.append(struct.pack("<BhhBB", t, int((x-ox)*32), int((z-oz)*32), a, w_))
        own = [(p, k) for p, k, n in fil if n not in LIFT and ox <= p.centroid.x < ox+TILE and oz <= p.centroid.y < oz+TILE]; b.append(struct.pack("<H", len(own)))
        for p, k in own: b.append(struct.pack("<B", k)+polyb(p, ox, oz))
        b.append(struct.pack("<H", len(high_)))
        for p, n in high_: b.append(fills(n, p, ox, oz))
        # 이웃 타일에 적힌 길 가운데 이 타일로 뻗은 토막: 물건을 차도에 놓지 않으려고 본다
        far_ = [np.zeros((0, 6))]
        for i in ri[ek[ri] <= 7]:
            if eti[i][0] == tx and eti[i][1] == tz: continue
            e = E[i]; p = np.column_stack([e["x"]-ox, e["z"]-oz]).astype(float); h = np.maximum(e["wv"][:-1], e["wv"][1:])/2; lo, hi = np.minimum(p[:-1], p[1:])-h[:, None]-3, np.maximum(p[:-1], p[1:])+h[:, None]+3; m = (hi > 0).all(1) & (lo < TILE).all(1); tn_ = e["tun"][:-1] & e["tun"][1:]
            if (m & tn_).any():   # 굴 어귀에서는 덮인 땅이 얇아 노면이 곧 땅이다
                u_ = np.linspace(0, 1, 9)[None]; xs_, zs_, ys_ = (e[a][:-1, None]*(1-u_)+e[a][1:, None]*u_ for a in ("x", "z", "y")); m &= ~tn_ | e["open"][:-1] | (np.nan_to_num(ys_, nan=-1e4) > land(xs_.ravel(), zs_.ravel()).reshape(xs_.shape)-2.6).any(1)
            y = np.where(e["open"][:-1], np.nan, (e["y"][:-1]+e["y"][1:])/2); h = h+.5*e["open"][:-1]
            if m.any(): far_.append(np.column_stack([p[:-1]*16, p[1:]*16, h*128, np.where(np.isfinite(y), np.clip(np.nan_to_num(y)*32, -32000, 32000), -32768)])[m])
        far_ = np.concatenate(far_); b.append(struct.pack("<I", len(far_))+np.clip(np.round(far_), -32768, 32767).astype("<i2").tobytes())
        out.append(zlib.compress(lc.tobytes()+b"".join(b), 6))
    return tz, out, np.hstack(low)
if __name__ == "__main__":
    if "PROF" in os.environ:
        import cProfile, pstats; p_ = cProfile.Profile(); p_.enable(); row(int(os.environ["PROF"])); p_.disable(); pstats.Stats(p_).sort_stats("tottime").print_stats(22); log("한 줄"); sys.exit()
    with get_context("fork").Pool(4) as pool:
        res = {}
        for i, (tz, o, l) in enumerate(pool.imap_unordered(row, range(TZ0, TZ1))): res[tz] = (o, l)
    blob = []; idx = []; off = 0
    for tz in range(TZ0, TZ1):
        for c in res[tz][0]: idx.append((off, len(c))); blob.append(c); off += len(c)
    open(DST+"tiles.bin", "wb").write(b"".join(blob)); open(DST+"tiles.idx", "wb").write(np.array(idx, "<u4").tobytes())
    low = np.vstack([res[tz][1] for tz in range(TZ0, TZ1)]); open(DST+"cover16.bin", "wb").write(zlib.compress(low.astype(np.uint8).tobytes(), 9))
    hq = np.round(H*32).astype("<i2"); dq = hq.copy(); dq[:, 1:] = hq[:, 1:]-hq[:, :-1]; open(DST+"terrain.bin", "wb").write(zlib.compress(dq.tobytes(), 9))
    far = np.round(np.load(OUT+"far.npy")*8).astype("<i2"); dq = far.copy(); dq[:, 1:] = far[:, 1:]-far[:, :-1]; open(DST+"far.bin", "wb").write(zlib.compress(dq.tobytes(), 9))
    da_, dg_ = load("division", "subtype in ('county','locality','neighborhood','microhood','macrohood')", f"{KO},subtype,class"); pl = []
    for n, s, c, g in zip(da_["nm"], da_["subtype"], da_["class"], dg_):
        x, z = shapely.get_coordinates(g)[0]
        if n and inb(x, z): pl.append([n, "구" if n.endswith("구") else "동", round(x), round(z)])
    st = {}
    for n, c, (x, z) in zip(pa["nm"], pa["class"], pc):
        if c == "subway_station" and n and inb(x, z): st.setdefault(n, [n, "역", round(x), round(z)])
    json.dump(dict(tile=TILE, tx0=TX0, tx1=TX1, tz0=TZ0, tz1=TZ1, cell=CELL, nx=NX, nz=NZ, far_n=far.shape[0], far_cell=256, lat0=LAT0, lon0=LON0, landmarks=marks, places=tidy(pl+list(st.values())),
        runways=[dict(airport=q["ap"], ref=q["ref"], a=[round(float(v), 2) for v in q["a"]], b=[round(float(v), 2) for v in q["b"]], w=q["w"], y=round(float(np.median(land(np.linspace(q["a"][0], q["b"][0], 40), np.linspace(q["a"][1], q["b"][1], 40)))), 2)) for q in RW], names=names), open(DST+"world.json", "w"), ensure_ascii=False, separators=(",", ":"))
    log("written", {f: round(os.path.getsize(DST+f)/1e6, 2) for f in sorted(os.listdir(DST))})
