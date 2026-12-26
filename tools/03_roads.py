"""도로: 교차점에서 나누고, 다리·고가·터널의 높이를 풀어 도로망을 만든다."""
import time, pickle, numpy as np, shapely, scipy.sparse as sp, scipy.sparse.csgraph as cg, scipy.sparse.linalg as sl
from scipy import ndimage as nd
from collections import Counter
from common import *
t0 = time.time()
def log(*a): print(f"[{time.time()-t0:5.1f}s]", *a, flush=True)
H = np.load(OUT+"height.npy"); WM = np.load(OUT+"wmask.npy"); LV = np.nan_to_num(np.load(OUT+"level.npy"), nan=0)
def samp(a, x, z, order=1): return nd.map_coordinates(a, [(np.asarray(z)-Z0)/CELL, (np.asarray(x)-X0)/CELL], order=order, mode="nearest")
# 등급: 0 고속 1 도시고속(trunk) 2 primary 3 secondary 4 tertiary 5 일반 6 골목 7 진입로 8 철도 9 보행
CLS = {"motorway": 0, "trunk": 1, "primary": 2, "secondary": 3, "tertiary": 4, "unclassified": 5, "residential": 6, "living_street": 6, "service": 7, "footway": 9, "pedestrian": 9, "cycleway": 9, "path": 9}
RAIL = {"standard_gauge": 8, "light_rail": 8, "subway": 8, "monorail": 8}
lanes = {}
for l in open(RAW+"lanes.csv", encoding="utf8"):
    p = l.rstrip("\n").split("|")
    try: lanes[int(p[0])] = int(float(p[1].split(";")[0]))
    except (ValueError, IndexError): pass
a, g = load("segment", "subtype in ('road','rail')", f"subtype,class,subclass,{KO},road_flags rf,rail_flags railf,level_rules lr,access_restrictions ar,connectors c,sources src")
log("segments", len(g), "lanes", len(lanes))
use = Counter()
for i in range(len(g)):
    if a["class"][i] in CLS and CLS[a["class"][i]] <= 7 or a["class"][i] in RAIL:
        for c in {c["connector_id"] for c in a["c"][i] or []}: use[c] += 1
ends = set()
node_id, NXY = {}, []
E = []   # 간선
VX, VZ, VL, VT = [], [], [], []   # 내부 꼭짓점: 좌표, 층(level), 종류(0 지상 1 다리 2 터널)
def node(cid, x, z):
    k = node_id.get(cid)
    if k is None: k = node_id[cid] = len(NXY); NXY.append((x, z))
    return k
def ranges(rules, key):
    return [((r.get("between") or [0., 1.]), r[key]) for r in rules or []]
skip = 0; dang = 0
for i in range(len(g)):
    c = a["class"][i]; k = CLS.get(c, RAIL.get(c) if a["subtype"][i] == "rail" else None)
    if k is None: continue
    fl = ranges(a["rf"][i] if k != 8 else a["railf"][i], "values"); lv = ranges(a["lr"][i], "value")
    allf = {v for _, vs in fl for v in vs}
    if allf & {"is_under_construction", "is_abandoned", "is_indoor", "is_disused"}: continue
    if k == 9:
        if c != "pedestrian" and not ("is_bridge" in allf): continue
        if min([v for _, v in lv], default=0) < 0: continue
    if k == 8 and (min([v for _, v in lv], default=0) < 0 and "is_tunnel" not in allf and c == "subway"): continue
    xy = shapely.get_coordinates(g[i])
    if len(xy) < 2: continue
    seg = np.hypot(*np.diff(xy, axis=0).T); s = np.r_[0, np.cumsum(seg)]; Ln = s[-1]
    if Ln < 0.5: continue
    if xy[:, 0].max() < X0+5 or xy[:, 0].min() > X1-5 or xy[:, 1].max() < Z0+5 or xy[:, 1].min() > Z1-5: continue
    ow = 0
    for r in a["ar"][i] or []:
        w = r.get("when") or {}
        if r["access_type"] == "denied" and w.get("heading") and not w.get("mode") and not w.get("using"): ow = 1 if w["heading"] == "backward" else -1
    nl = 0
    for src in a["src"][i] or []:
        rid = src.get("record_id") or ""
        if rid.startswith("w"):
            nl = lanes.get(int(rid[1:].split("@")[0]), 0)
            if nl: break
    link = "is_link" in allf
    cs = sorted({(min(max(q["at"], 0), 1), q["connector_id"]) for q in a["c"][i] or []})
    cut = [q for q in cs if q[0] in (0, 1) or use[q[1]] >= 2 or k == 9]
    if not cut or cut[0][0] > 1e-9: cut = [(0., f"s{i}a")]+cut
    if cut[-1][0] < 1-1e-9: cut = cut+[(1., f"s{i}b")]
    at = lambda t: (np.interp(t*Ln, s, xy[:, 0]), np.interp(t*Ln, s, xy[:, 1]))
    # 촘촘한 점: 원래 꼭짓점 + 14 m 간격 + 층 경계
    marks = sorted({b for r, _ in fl+lv for b in r if 0 < b < 1})
    ow_flip = ow < 0
    for (t1, c1), (t2, c2) in zip(cut[:-1], cut[1:]):
        if (t2-t1)*Ln < 0.3: 
            continue
        ts = [t1]+[v/Ln for v in s if t1*Ln+0.4 < v < t2*Ln-0.4]+[m for m in marks if t1+0.3/Ln < m < t2-0.3/Ln]+[t2]
        ts = sorted(set(ts)); full = [ts[0]]
        for u, v in zip(ts[:-1], ts[1:]):
            n = max(1, int(np.ceil((v-u)*Ln/14)))
            full += [u+(v-u)*q/n for q in range(1, n+1)]
        full = np.array(full); mid = np.clip(full, t1+0.02/Ln, t2-0.02/Ln)
        lev = np.zeros(len(full), np.int8); typ = np.zeros(len(full), np.int8)
        for (b0, b1), v in lv: lev[(mid >= b0-1e-9) & (mid <= b1+1e-9)] = np.clip(v, -5, 5)
        for (b0, b1), vs in fl:
            q = (mid >= b0-1e-9) & (mid <= b1+1e-9)
            if "is_bridge" in vs: typ[q] = 1
            if "is_tunnel" in vs: typ[q] = 2
        typ[(lev > 0) & (typ == 0) & (k != 9)] = 1; typ[(lev < 0) & (typ == 0)] = 2
        if k == 8 and (typ == 2).any(): continue
        x, z = at(full); n1, n2 = node(c1, x[0], z[0]), node(c2, x[-1], z[-1])
        if n1 == n2: continue
        if ow_flip: x, z, lev, typ, n1, n2 = x[::-1], z[::-1], lev[::-1], typ[::-1], n2, n1
        E.append(dict(k=k, a=n1, b=n2, x=x, z=z, lev=lev, typ=typ, ow=int(ow != 0), nl=nl, link=link, nm=a["nm"][i], sub=c))
log("edges", len(E), "nodes", len(NXY))
# --- 꼭짓점 그래프 ---
NN = len(NXY); off = NN; xs = [np.array([p[0] for p in NXY])]; zs = [np.array([p[1] for p in NXY])]
nlev = np.full(NN, 99, int); nmax = np.zeros(NN, int); ntyp = np.full(NN, 9, int)
rows, cols, w, levs, typs = [], [], [], [], []
for e in E:
    m = len(e["x"])-2; idx = np.r_[e["a"], np.arange(off, off+m), e["b"]]; off += m; e["idx"] = idx
    xs.append(e["x"][1:-1]); zs.append(e["z"][1:-1]); levs.append(e["lev"][1:-1]); typs.append(e["typ"][1:-1])
    for n, q in ((e["a"], 0), (e["b"], -1)):
        nlev[n] = min(nlev[n], e["lev"][q]); nmax[n] = max(nmax[n], e["lev"][q]); ntyp[n] = min(ntyp[n], e["typ"][q])
    d = np.hypot(np.diff(e["x"]), np.diff(e["z"])); rows.append(idx[:-1]); cols.append(idx[1:]); w.append(np.maximum(d, 0.2))
X = np.concatenate(xs); Z = np.concatenate(zs); N = len(X)
lev = np.concatenate([np.where(nlev == 99, 0, nlev)]+levs).astype(int); typ = np.concatenate([np.where(ntyp == 9, 0, ntyp)]+typs).astype(int)
r, c, w = map(np.concatenate, (rows, cols, w))
A = sp.coo_matrix((np.r_[w, w], (np.r_[r, c], np.r_[c, r])), shape=(N, N)).tocsr()
hg = samp(H, X, Z); over = samp(WM.astype(np.float32), X, Z) > 0.5; wl = samp(LV, X, Z, 0)
width = nd.maximum_filter(nd.uniform_filter(WM.astype(np.float32), 9), 5); bigw = samp(width, X, Z) > 0.75
typ[over & (typ == 0)] = 1
B = typ == 1; T = typ == 2; G = ~B & ~T
z = hg+0.0
def laplace(free, fixed_z):
    f = np.nonzero(free)[0]; 
    W = A.copy(); W.data = 1/W.data
    Lp = sp.diags(np.asarray(W.sum(1)).ravel())-W
    M = Lp[f][:, f]+sp.diags(np.full(len(f), 1e-7)); rhs = -Lp[f][:, ~free] @ fixed_z[~free]+1e-7*fixed_z[f]
    out = fixed_z.copy(); out[f] = sl.spsolve(M.tocsc(), rhs); return out
base = laplace(~G, hg); log("vertices", N, "bridge", B.sum(), "tunnel", T.sum())
# 얕은 지하차도는 지상으로 처리하고 산을 뚫는 터널만 남긴다
deep = hg-base; ncomp, lab = cg.connected_components(A[T][:, T], directed=False)
mx = np.full(ncomp, -9.); np.maximum.at(mx, lab, deep[T]); realT = np.zeros(N, bool); realT[np.nonzero(T)[0]] = mx[lab] > 9
G |= T & ~realT; T = realT; log("real tunnel verts", T.sum())
z = hg.copy(); z[T] = base[T]; z[B] = base[B]
des = np.where(over, np.maximum(wl+np.where(bigw, 12.5, 4.5), hg), hg+6.5*np.maximum(lev, 1)); des = np.where(B, des, z)
# 큰 배가 지나는 바다 다리는 가운데가 높다: 도로 이름, 가운데 좌표, 가운데 높이, 오르막
for nm, cx, cz, top, gr in (("인천대교고속도로", -31570, 12420, 78, 0.028), ("인천국제공항고속도로", -29735, -2739, 36, 0.022)):
    for e in E:
        if e["nm"] == nm:
            d = np.hypot(e["x"]-cx, e["z"]-cz); m = (d < 4000) & over[e["idx"]]; v = e["idx"][m]; des[v] = np.where(B[v], np.maximum(des[v], top-gr*d[m]), des[v])
# 교차 여유 높이
geo = [shapely.linestrings(np.column_stack([e["x"], e["z"]])) for e in E]; tree = shapely.STRtree(geo)
elv = np.array([max(e["lev"].max(), 1 if (e["typ"] == 1).any() else 0) for e in E]); kk = np.array([e["k"] for e in E])
up = np.nonzero(elv > 0)[0]; qi, qj = tree.query(np.array(geo, object)[up], predicate="intersects"); qi = up[qi]
sh = np.array([len({E[p]["a"], E[p]["b"]} & {E[q]["a"], E[q]["b"]}) > 0 for p, q in zip(qi, qj)])
ok = ~sh & (qi != qj) & (elv[qi] > elv[qj]) & (kk[qj] <= 8); qi, qj = qi[ok], qj[ok]
pt = shapely.intersection(np.array(geo, object)[qi], np.array(geo, object)[qj]); req = np.full(N, -1e4)
for p, q, u in zip(qi, qj, pt):
    if u.is_empty: continue
    cx, cy = u.centroid.x, u.centroid.y; e = E[p]; ix = e["idx"]
    d = np.hypot(e["x"]-cx, e["z"]-cy); 
    for v in ix[d < 16]: req[v] = max(req[v], float(samp(H, [cx], [cy])[0])+5.9*max(elv[p]-min(elv[q], 1)*0, 1)+(0.7 if E[q]["k"] == 8 else 0))
log("crossings", len(qi))
def spread(src, off_, grade):
    """min_u(off_u + grade*dist)"""
    big = A.copy(); big.data = big.data*grade; o = off_[src]; m0 = o.min()-1
    M = sp.bmat([[big, None], [sp.coo_matrix((o-m0, (np.zeros(len(o), int), src)), shape=(1, N)), sp.csr_matrix((1, 1))]]).tocsr()
    return cg.dijkstra(M, directed=True, indices=N)[:N]+m0
U = spread(np.nonzero(G)[0], z, 0.065); Lw = -spread(np.nonzero(req > -1e3)[0], -req, 0.06)
z[B] = np.maximum(base, np.minimum(des, U))[B]
z = np.where(T, z, np.maximum(z, Lw)); mov = B | (z > hg+0.05); mov &= ~T
P = A.copy(); P.data = 1/np.maximum(P.data, 2); D = 1/np.asarray(P.sum(1)).ravel()
floor = np.maximum(req, np.where(over, wl+3.0, hg))
for it in range(60):
    q = D*(P @ z); z = np.where(mov, np.maximum(0.35*z+0.65*q, floor), z)
elev = (mov | T) & (np.abs(z-hg) > 0.12)
# --- 폭 ---
DEF = {0: (4, 8), 1: (4, 8), 2: (4, 6), 3: (3, 4), 4: (2, 2), 5: (1, 2), 6: (0, 0), 7: (0, 0), 8: (0, 0), 9: (0, 0)}
for e in E:
    k = e["k"]; n = e["nl"] or DEF[k][0 if e["ow"] else 1]
    if e["link"] and k <= 4: n = e["nl"] or (1 if e["ow"] else 2)
    n = min(n, 12); lw = [3.5, 3.4, 3.2, 3.1, 3.1, 3.0][k] if k <= 5 else 0
    if k <= 5: e["n"] = n; e["w"] = n*lw+(1.6 if k <= 1 else 1.0)+(1.6 if n == 1 else 0)
    else: e["n"] = 0; e["w"] = {6: 5.6 if not e["ow"] else 4.6, 7: 4.4, 8: 4.2, 9: 3.4 if e["sub"] == "pedestrian" else 2.6}[k]
    e["y"] = np.where(elev[e["idx"]], z[e["idx"]], np.nan).astype(np.float32); e["tun"] = T[e["idx"]]; e["br"] = B[e["idx"]]
    e["x"] = e["x"].astype(np.float32); e["z"] = e["z"].astype(np.float32)
    del e["lev"], e["typ"]
dz = np.concatenate([np.abs(np.diff(z[e["idx"]]))/np.maximum(np.hypot(np.diff(e["x"]), np.diff(e["z"])), 1) for e in E if e["k"] <= 5])
log("grade p50/p99/p99.9/max", np.percentile(dz, [50, 99, 99.9, 100]).round(3), "elevated", elev.sum())
Ny = np.where(elev[:NN], z[:NN], np.nan)
pickle.dump(dict(E=E, nodes=np.array(NXY), ny=Ny), open(OUT+"roads.pkl", "wb"))
for nm in ("마포대교", "원효대교", "양화대교", "한강대교", "반포대교", "영종대교", "내부순환로"):
    q = [e for e in E if e["nm"] and nm in e["nm"]]; y = np.concatenate([e["y"] for e in q]) if q else np.array([0.])
    log(nm, len(q), "elev", np.nanpercentile(y, [5, 50, 95]).round(1) if np.isfinite(y).any() else None)
log("done")
