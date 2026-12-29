"""도로: 교차점에서 나누고, 다리·고가·터널의 높이를 풀어 도로망을 만든다."""
import time, pickle, numpy as np, shapely, scipy.sparse as sp, scipy.sparse.csgraph as cg, scipy.sparse.linalg as sl
from scipy import ndimage as nd
from collections import Counter
from common import *
t0 = time.time()
def log(*a): print(f"[{time.time()-t0:5.1f}s]", *a, flush=True)
H = np.load(OUT+"height0.npy"); WM = np.load(OUT+"wmask.npy"); LV = np.nan_to_num(np.load(OUT+"level.npy"), nan=0)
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
CUT = [(3425., -4088., 170.)]   # 실제로는 깊이 파인 자리로 지나는 철길: 성긴 땅 높이로는 찻길이 언덕처럼 솟으므로 굴로 본다 (충정로)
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
        if k == 8 and (typ == 2).any():   # 일부만 굴인 철길: 굴만 빼고 땅 위의 토막은 남긴다. 통째로 버리면 역 앞에서 선로가 몇백 m씩 끊긴다
            nm_ = a["nm"][i] or ""   # 지하철은 29_metro.py가 스스로 그리므로 일반 철도만
            if (c != "standard_gauge" and nm_ != "서울 지하철 1호선") or any(q in nm_ for q in ("호선", "인천국제공항선", "공항철도", "일산선", "진접선", "과천선", "하남선", "분당선")) and nm_ != "서울 지하철 1호선": continue
            x, z = at(full); up = np.nonzero((typ != 2) & ~np.any([np.hypot(x-u, z-v) < r for u, v, r in CUT], axis=0))[0]
            for q in np.split(up, np.nonzero(np.diff(up) > 1)[0]+1):
                if len(q) < 2 or np.hypot(np.diff(x[q]), np.diff(z[q])).sum() < 25: continue
                v = q[::-1] if ow_flip else q; n1, n2 = (node((c1 if u == 0 else c2 if u == len(full)-1 else f"s{i}r{t1:.6f}_{u}"), x[u], z[u]) for u in (v[0], v[-1]))
                if n1 != n2: E.append(dict(k=k, a=n1, b=n2, x=x[v], z=z[v], lev=lev[v], typ=typ[v], ow=int(ow != 0), nl=nl, link=link, nm=a["nm"][i], sub=c))
            continue
        x, z = at(full); n1, n2 = node(c1, x[0], z[0]), node(c2, x[-1], z[-1])
        if n1 == n2: continue
        if ow_flip: x, z, lev, typ, n1, n2 = x[::-1], z[::-1], lev[::-1], typ[::-1], n2, n1
        E.append(dict(k=k, a=n1, b=n2, x=x, z=z, lev=lev, typ=typ, ow=int(ow != 0), nl=nl, link=link, nm=a["nm"][i], sub=c))
log("edges", len(E), "nodes", len(NXY))
# --- 꼭짓점 그래프 ---
def bury(L_, lab_):
    """도심 땅속 깊이 지나는 긴 지하도로는 지상 길과 겹치므로 빼고, 그리로만 이어지던 진입로도 갈림길까지 걷어 낸다"""
    ln_ = Counter(); lo = Counter()
    for e in E:
        v = lab_[e["idx"]]; m = (v[1:] >= 0) & (v[1:] == v[:-1])
        if m.any(): c_ = v[1:][m][0]; ln_[c_] += np.hypot(np.diff(e["x"]), np.diff(e["z"]))[m].sum(); lo[c_] = min(lo[c_], e["lev"].min())
    bad = {c_ for c_ in ln_ if ln_[c_] > 700 and lo[c_] <= -3 and not L_[c_]}
    dead = {i for i, e in enumerate(E) if set(lab_[e["idx"]].tolist()) & bad}; at_ = {}
    for i, e in enumerate(E):
        if e["k"] <= 7:
            for n in (e["a"], e["b"]): at_.setdefault(n, set()).add(i)
    q = [n for i in dead for n in (E[i]["a"], E[i]["b"])]; far = 0
    while q:
        n = q.pop(); v = at_.get(n, set())-dead
        if len(v) != 1: continue
        i, = v
        if E[i]["k"] > 5: continue
        dead.add(i); far += 1; q += [E[i]["a"], E[i]["b"]]
    log("뺀 지하도로", len(bad), "간선", len(dead), "그중 진입로", far, Counter(E[i]["nm"] for i in dead).most_common(8)); return dead
def embank(H):
    """물가를 따라가는 도로 밑 땅을 돋운다: 16 m 격자가 물 쪽으로 꺼지면서 노면이 패는 것을 막는다"""
    from scipy.spatial import cKDTree
    shore = samp(nd.distance_transform_edt(~WM).astype(np.float32)*CELL, X, Z) < 40
    kd = np.full(N, 9); hw_ = np.zeros(N)
    for e in E:
        if e["k"] <= 7:
            n = e["nl"] or (2 if e["ow"] else 4) if e["k"] <= 4 else 2; v = e["idx"]
            kd[v] = np.minimum(kd[v], e["k"]); hw_[v] = np.maximum(hw_[v], n*1.75+1)
    use_ = shore & G & (kd <= 7); u = np.nonzero(use_)[0]
    kv_ = np.concatenate([np.full(len(e["idx"])-1, e["k"]) for e in E]); ok = use_[r] & use_[c] & (kv_ <= 7); a_, b_ = r[ok], c[ok]
    # 길을 따라 넓혔다 좁힌다: 비탈은 그대로 두고 짧게 패인 곳만 메워진다
    fill = hg.copy()
    for op_, n_ in ((np.maximum, 6), (np.minimum, 6)):
        for _ in range(n_): q = fill.copy(); op_.at(q, a_, fill[b_]); op_.at(q, b_, fill[a_]); fill = q
    fill = np.where(use_, np.clip(fill, hg, hg+4), hg)
    P_, Q_, W_ = [], [], []
    for e in E:
        v = e["idx"]
        if e["k"] > 7 or not use_[v].any(): continue
        a_, b_ = v[:-1], v[1:]; q = use_[a_] & use_[b_]
        for t in np.linspace(0, 1, 5): P_.append(np.column_stack([X[a_[q]]*(1-t)+X[b_[q]]*t, Z[a_[q]]*(1-t)+Z[b_[q]]*t])); Q_.append(fill[a_[q]]*(1-t)+fill[b_[q]]*t); W_.append(hw_[a_[q]])
    P_, Q_, W_ = np.concatenate(P_), np.concatenate(Q_), np.concatenate(W_)
    near_ = np.zeros(H.shape, bool); near_[np.clip(np.round((P_[:, 1]-Z0)/CELL).astype(int), 0, NZ-1), np.clip(np.round((P_[:, 0]-X0)/CELL).astype(int), 0, NX-1)] = True
    jj, ii = np.nonzero(nd.binary_dilation(near_, iterations=4)); d, k_ = cKDTree(P_).query(np.column_stack([X0+ii*CELL, Z0+jj*CELL]), k=6, workers=-1)
    o_ = d-W_[k_]; b = o_.argmin(1); n_ = np.arange(len(b)); t = np.clip(1-np.maximum(o_[n_, b]-13, 0)/14, 0, 1); want_ = H[jj, ii]+np.clip(Q_[k_[n_, b]]-H[jj, ii], 0, 6)*t   # 가장 가까운 길의 높이만 따른다
    up_ = np.maximum(H[jj, ii], want_); log("돋운 땅", (up_-H[jj, ii] > .3).sum(), "가장 크게", (up_-H[jj, ii]).max().round(1)); H = H.copy(); H[jj, ii] = up_; return H
def laplace(free, fixed_z):
    f = np.nonzero(free)[0]; 
    W = A.copy(); W.data = 1/W.data
    Lp = sp.diags(np.asarray(W.sum(1)).ravel())-W
    M = Lp[f][:, f]+sp.diags(np.full(len(f), 1e-7)); rhs = -Lp[f][:, ~free] @ fixed_z[~free]+1e-7*fixed_z[f]
    out = fixed_z.copy(); out[f] = sl.spsolve(M.tocsc(), rhs); return out
for turn in range(2):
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
    if turn: H = embank(H); np.save(OUT+"height.npy", H); np.save(OUT+"height_base.npy", H); hg = samp(H, X, Z)
    z = hg+0.0
    base = laplace(~G, hg); log("vertices", N, "bridge", B.sum(), "tunnel", T.sum())
    # 얕은 지하차도는 지상으로 처리하고 산을 뚫는 터널만 남긴다
    deep = hg-base; ncomp, lab = cg.connected_components(A[T][:, T], directed=False)
    mx = np.full(ncomp, -9.); np.maximum.at(mx, lab, deep[T]); realT = np.zeros(N, bool); realT[np.nonzero(T)[0]] = mx[lab] > 9
    if turn == 0: la = np.full(N, -1); la[np.nonzero(T)[0]] = lab; gone = bury(mx > 9, la); E = [e for i, e in enumerate(E) if i not in gone]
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
pt = shapely.intersection(np.array(geo, object)[qi], np.array(geo, object)[qj]); req = np.full(N, -1e4); ncr = 0
for p, q, u in zip(qi, qj, pt):
    if u.is_empty: continue
    # 한 길에 다리와 굴이 섞여 있으므로 엇갈리는 그 자리의 층과 종류를 본다
    cx, cy = u.centroid.x, u.centroid.y; e = E[p]; f = E[q]; ix = e["idx"]
    d = np.hypot(e["x"]-cx, e["z"]-cy); vp = ix[d.argmin()]; vq = f["idx"][np.hypot(f["x"]-cx, f["z"]-cy).argmin()]
    if typ[vp] == 2 or typ[vp] == 0 and lev[vp] <= 0 or typ[vq] == 1 and lev[vq] >= max(lev[vp], 1): continue
    n_ = min(max(lev[vp], 1), 3 if E[p]["k"] <= 1 else 2); up_ = 4.9 if e["k"] >= 6 else 5.9; ncr += 1
    for v in ix[(d < 16) & (typ[ix] != 2)]: req[v] = max(req[v], float(samp(H, [cx], [cy])[0])+up_+5.9*(n_-1)*(typ[vq] == 1)+(0.7 if f["k"] == 8 else 0))
log("crossings", len(qi), ncr)
# 작은 길일수록 가파른 오르막으로 짧게 다리에 닿는다: 옆 골목까지 들어 올리지 않게
GR = np.array([.045, .05, .06, .07, .09, .11, .16, .20, .03, .45]); kv = np.concatenate([np.full(len(e["idx"])-1, e["k"]) for e in E]); gv = GR[kv]
AG = sp.coo_matrix((np.r_[w*gv, w*gv], (np.r_[r, c], np.r_[c, r])), shape=(N, N)).tocsr()
def spread(src, off_):
    """min_u(off_u + 등급별 기울기*거리)"""
    big = AG; o = off_[src]; m0 = o.min()-1
    M = sp.bmat([[big, None], [sp.coo_matrix((o-m0, (np.zeros(len(o), int), src)), shape=(1, N)), sp.csr_matrix((1, 1))]]).tocsr()
    return cg.dijkstra(M, directed=True, indices=N)[:N]+m0
U = spread(np.nonzero(G)[0], z); Lw = -spread(np.nonzero(req > -1e3)[0], -req)
z[B] = np.maximum(base, np.minimum(des, U))[B]
z = np.where(T, z, np.maximum(z, Lw)); mov = B | (z > hg+0.05); mov &= ~T
P = A.copy(); P.data = 1/np.maximum(P.data, 2); D = 1/np.maximum(np.asarray(P.sum(1)).ravel(), 1e-9)
floor = np.maximum(req, np.where(over, wl+3.0, hg))
for it in range(60):
    q = D*(P @ z); z = np.where(mov, np.maximum(0.35*z+0.65*q, floor), z)
# 나란히 붙었거나 갈라지는 고가끼리 높이를 맞춘다: 겹친 폭 안에서는 같은 높이여야 턱이 없다
def halfw(e):
    k = e["k"]; n = e["nl"] or {0: (4, 8), 1: (4, 8), 2: (4, 6), 3: (3, 4), 4: (2, 2), 5: (1, 2)}[k][0 if e["ow"] else 1]
    if e["link"] and k <= 4: n = e["nl"] or (1 if e["ow"] else 2)
    n = min(n, 12); return (n*[3.5, 3.4, 3.2, 3.1, 3.1, 3.0][k]+(1.6 if k <= 1 else 1.0)+(1.6 if n == 1 else 0))/2
drv = np.array([i for i, e in enumerate(E) if e["k"] <= 5 and not T[e["idx"]].all()]); hw = {i: halfw(E[i]) for i in drv}
lift = np.array([i for i in drv if mov[E[i]["idx"]].any()]); cross_ = set(zip(qi.tolist(), qj.tolist())) | set(zip(qj.tolist(), qi.tolist()))
gd = np.array(geo, object)[drv]; td = shapely.STRtree(gd); pa, pb = td.query(shapely.buffer(np.array(geo, object)[lift], [hw[i] for i in lift]), predicate="intersects"); R_, C_, W_ = [], [], []
for a_, b_ in zip(pa, pb):
    i, j = lift[a_], drv[b_]
    if i == j or (i, j) in cross_: continue
    e, f = E[i], E[j]; v = e["idx"]; ok_ = mov[v]; 
    if not ok_.any(): continue
    p = np.column_stack([e["x"], e["z"]])[ok_]; q = np.column_stack([f["x"], f["z"]]); d = q[1:]-q[:-1]; L2 = (d**2).sum(1)+1e-9
    t = np.clip(((p[:, None]-q[None, :-1])*d).sum(2)/L2, 0, 1); near_ = np.linalg.norm(p[:, None]-(q[None, :-1]+t[..., None]*d), axis=2); m = near_.argmin(1); r_ = np.arange(len(p)); tt = t[r_, m]; dist = near_[r_, m]
    end = ((m == 0) & (tt <= 1e-6)) | ((m == len(d)-1) & (tt >= 1-1e-6)); g0, g1 = f["idx"][m], f["idx"][m+1]; zz = z[g0]*(1-tt)+z[g1]*tt; vv = v[ok_]
    k_ = ~end & (dist < hw[i]+hw[j]-.3) & (np.abs(zz-z[vv]) < 3.4)
    w = 1.2*np.clip((hw[i]+hw[j]-dist[k_])/2.0, .2, 1); R_ += [vv[k_], vv[k_]]; C_ += [g0[k_], g1[k_]]; W_ += [w*(1-tt[k_]), w*tt[k_]]
R_, C_, W_ = map(np.concatenate, (R_, C_, W_)); S_ = sp.coo_matrix((W_, (R_, C_)), shape=(N, N)).tocsr(); S_ = S_+S_.T; log("deck springs", len(R_))
P2 = P+S_; D2 = 1/np.maximum(np.asarray(P2.sum(1)).ravel(), 1e-9)
for it in range(400):
    q = D2*(P2 @ z); z = np.where(mov, np.maximum(0.3*z+0.7*q, floor), z)
# 굴은 양쪽 입구의 최종 높이를 잇는다 (고가에서 바로 굴로 들어가는 곳의 낙차 방지)
z = laplace(T, z)
# 경사 제한: 도로 등급마다 오를 수 있는 기울기를 넘지 않게 위아래 원뿔의 평균으로 고르고, 땅 아래로는 내려가지 않게 받친다
LIM = [.065, .075, .10, .13, .16, .20]; si, sj, sd, sk = [], [], [], []
for e in E:
    if e["k"] <= 5: v = e["idx"]; si.append(v[:-1]); sj.append(v[1:]); sd.append(np.hypot(np.diff(e["x"]), np.diff(e["z"]))); sk.append(np.full(len(v)-1, e["k"]))
si, sj, sd, sk = map(np.concatenate, (si, sj, sd, sk)); sd = np.maximum(sd, .5); lim = np.array(LIM)[sk]
from scipy.sparse.csgraph import dijkstra
def cone(val, use, w):
    ok = use[si] & use[sj]; a, b, c = si[ok], sj[ok], np.maximum(w[ok], 1e-4); u = np.nonzero(use & np.isfinite(val))[0]; m = val[u].min()-1
    g = sp.csr_matrix((np.r_[c, c, val[u]-m], (np.r_[a, b, np.full(len(u), N)], np.r_[b, a, u])), shape=(N+1, N+1)); d = dijkstra(g, indices=N)[:N]+m
    return np.where(use & np.isfinite(d), d, val)
road = np.zeros(N, bool); road[si] = road[sj] = True; big = np.zeros(N, bool); big[si[sk <= 1]] = big[sj[sk <= 1]] = True
# 자동차 전용 도로가 산을 그대로 타고 넘으면 굴로 본다
lowc = cone(z, big, lim*sd); hump = big & ~T & ~over & (hg-lowc > 9) & (np.abs(z-hg) < 1.5); lab = np.zeros(N, bool)
cc = sp.csgraph.connected_components(sp.csr_matrix((np.ones((hump[si] & hump[sj]).sum()), (si[hump[si] & hump[sj]], sj[hump[si] & hump[sj]])), shape=(N, N)), directed=False)[1]
for c in np.unique(cc[hump]):
    v = np.nonzero((cc == c) & hump)[0]
    if len(v) >= 6: lab[v] = True; log("굴로 바꿈", X[v].mean().round(), Z[v].mean().round(), len(v), (hg[v]-lowc[v]).max().round(1))
T |= lab; z = np.where(lab, lowc, z)
grd = ~T & (z-hg < .3); nat = np.where(grd[si] & grd[sj], np.abs(hg[si]-hg[sj]), 0)
# 땅이 가파르면 조금 더 봐주되, 등급마다 넘지 못할 기울기가 있다
w = np.maximum(lim*sd, np.minimum(nat*1.001, np.array([.075, .085, .14, .19, .27, .36])[sk]*sd))
zc = cone(z, road, w); zu = -cone(-z, road, w); z1 = np.where(road & (np.abs(zc-zu) > .02), (zc+zu)/2, z)
fl2 = np.where(T, -1e4, np.where(mov, np.maximum(np.where(over, wl+3.0, hg), hg), hg)); z2 = np.maximum(z1, -cone(-fl2, road, w)); z2 = np.where(road, z2, z)
log("경사 제한으로 움직인 점", (np.abs(z2-z) > .3).sum(), "가장 크게", np.abs(z2-z).max().round(1)); mov |= road & ~T & (z2-hg > .12); z = z2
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
for e in E:
    if e["k"] <= 5 and len(e["idx"]) > 1:
        g_ = np.abs(np.diff(z[e["idx"]]))
        if (g_ > 3).any(): log("턱", e["nm"], e["x"][g_.argmax()], e["z"][g_.argmax()], g_.max().round(1))
dz = np.concatenate([np.abs(np.diff(z[e["idx"]]))/np.maximum(np.hypot(np.diff(e["x"]), np.diff(e["z"])), 1) for e in E if e["k"] <= 5])
log("grade p50/p99/p99.9/max", np.percentile(dz, [50, 99, 99.9, 100]).round(3), "elevated", elev.sum())
Ny = np.where(elev[:NN], z[:NN], np.nan)
pickle.dump(dict(E=E, nodes=np.array(NXY), ny=Ny), open(OUT+"roads.pkl", "wb"))
for nm in ("마포대교", "원효대교", "양화대교", "한강대교", "반포대교", "영종대교", "내부순환로"):
    q = [e for e in E if e["nm"] and nm in e["nm"]]; y = np.concatenate([e["y"] for e in q]) if q else np.array([0.])
    log(nm, len(q), "elev", np.nanpercentile(y, [5, 50, 95]).round(1) if np.isfinite(y).any() else None)
log("done")
