"""길가의 땅을 노면에 맞춘다: 16 m 지형으로는 담을 수 없는 길가의 높이 차이를 4 m 격자에 따로 적는다.
노면이 땅에서 뜨거나 묻힌 길 옆은 보도 폭만큼 노면 높이로 고르고, 그 바깥은 비탈로 본디 땅에 이어 준다. 땅에 그대로 놓인 길은 건드리지 않는다.
→ geo-work/verge.npy (0.5 cm 단위 int16, 전체 격자), assets/world/verge.bin (고친 타일만). 03b 다음, 04 앞에 돌린다. 사용: python3 tools/03c_verge.py [일꾼 수]"""
import sys, pickle, zlib, struct, numpy as np, shapely
from multiprocessing import Pool; from scipy.spatial import cKDTree
from common import *; import tilt
FINE = 4; N = TILE//FINE; GX, GZ = (TX1-TX0)*N+1, (TZ1-TZ0)*N+1; BLOCK = 8
CAMBER = np.array([.060, .070, .090, .110, .160, .180, .300, .350]); WALK = np.array([4.6, 4.6, 4.6, 3.8, 3.0, 3.0, 3.0, 3.0])
land = Land(fine=False)
def close():
    """맞은편 차도와의 사이가 1 m 못 되는 틈을 닫는다: 두 차도가 틈의 절반씩 넓어져 가운데 노란 선에서 맞닿는다. 남은 틈으로 땅이 비치면 길이 갈라진 것처럼 보인다"""
    D = pickle.load(open(OUT+"roads2.pkl", "rb"))
    if D.get("closed"): return print("틈은 이미 닫음", flush=True)
    E, XY = D["E"], np.array(D["nodes"], float); J = [e for e in E if e["ow"] and not e["link"] and e["k"] <= 5 and len(e["x"]) > 1 and not np.asarray(e["tun"]).all()]
    for e in J:   # 틈은 자리마다 다르다: 점을 10 m마다 끼운다
        x, z = np.asarray(e["x"], float), np.asarray(e["z"], float); s = np.r_[0, np.cumsum(np.hypot(np.diff(x), np.diff(z)))]; m = np.maximum(np.ceil(np.diff(s)/10).astype(int), 1)
        if m.max() < 2: continue
        j = np.repeat(np.arange(len(m)), m); f = (np.arange(len(j))-np.repeat(np.r_[0, np.cumsum(m)[:-1]], m))/m[j]; keep = f == 0; L = len(x)-1
        for a in ("x", "z", "y", "wv"):
            v = np.asarray(e[a], float); w = np.where(keep, v[j], v[j]+(v[j+1]-v[j])*f); e[a] = np.r_[w, v[L]].astype("f4")
        for a in ("tun", "br"): v = np.asarray(e[a]).astype(bool); e[a] = np.r_[np.where(keep, v[j], v[j] & v[j+1]), v[L]]
        for a in ("open", "jl", "jr", "wl", "wr", "slab"):   # 지하차도의 표시는 토막에 딸린다
            if a in e: v = np.asarray(e[a]).astype(bool); e[a] = np.r_[v[j], v[L]]
    n = np.array([len(e["x"]) for e in J]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([np.asarray(e[k], float) for e in J]); P = np.c_[cat("x"), cat("z")]; h = cat("wv")/2; id_ = np.repeat(np.arange(len(J)), n); off = (cat("tun")+cat("br")) > 0
    nm = np.repeat([hash(e["nm"]) if e["nm"] else -e["k"]-1 for e in J], n); q = np.nonzero(id_[1:] == id_[:-1])[0]; u = P[q+1]-P[q]; l = np.maximum(np.hypot(*u.T), 1e-6); u /= l[:, None]; T_ = np.zeros_like(P); np.add.at(T_, q, u); np.add.at(T_, q+1, u); T_ /= np.maximum(np.hypot(*T_.T), 1e-6)[:, None]
    a, b = shapely.STRtree(shapely.linestrings(np.stack([P[q], P[q+1]], 1))).query(shapely.points(P), "dwithin", distance=h+13.); j = q[b]; m = (id_[a] != id_[j]) & (nm[a] == nm[j]) & ((T_[a]*u[b]).sum(1) < -.94) & ~off[a] & ~off[j] & ~off[j+1]; a, b, j = a[m], b[m], j[m]
    t = ((P[a]-P[j])*u[b]).sum(1)/l[b]; m = (t > -.02) & (t < 1.02); a, b, j, t = a[m], b[m], j[m], np.clip(t[m], 0, 1); v = P[j]+u[b]*(t*l[b])[:, None]-P[a]; d = np.hypot(*v.T); g = d-h[a]-h[j]*(1-t)-h[j+1]*t; o = np.lexsort((g, a)); a, v, d, g = a[o], v[o], d[o], g[o]; f = np.r_[True, a[1:] != a[:-1]]; a, v, d, g = a[f], v[f], d[f], g[f]
    m = (g > 0) & (g < 1.1); a, v, d, g = a[m], v[m], d[m], g[m]; g = (g+.02)*(1-tilt.ss(.9, 1.1, g)); mv = np.zeros_like(P); mv[a] = v/d[:, None]*(g/4)[:, None]; gw = np.zeros(len(P)); gw[a] = g
    # 마디는 거기 닿는 길이 다 함께 옮긴다
    N = {}
    for i, e in enumerate(J):
        for v_, p_ in ((e["a"], of[i]), (e["b"], of[i+1]-1)):
            if gw[p_] > 0: N.setdefault(v_, []).append(mv[p_])
    N = {v_: np.mean(w, 0) for v_, w in N.items()}
    for i, e in enumerate(J):
        for v_, p_ in ((e["a"], of[i]), (e["b"], of[i+1]-1)): mv[p_] = N.get(v_, (0., 0.))
    w = gw-2*np.hypot(*mv.T); P2 = P+mv
    for i, e in enumerate(J): c = slice(of[i], of[i+1]); e["x"], e["z"] = P2[c, 0].astype("f4"), P2[c, 1].astype("f4"); e["wv"] = (np.asarray(e["wv"], float)+np.maximum(w[c], 0)).astype("f4")
    mine = {id(e) for e in J}
    for e in E:
        if id(e) in mine: continue
        for v_, c in ((e["a"], 0), (e["b"], -1)):
            if v_ in N: e["x"][c] += N[v_][0]; e["z"][c] += N[v_][1]
    for v_, w_ in N.items(): XY[v_] += w_
    D["nodes"] = XY; D["closed"] = True; pickle.dump(D, open(OUT+"roads2.pkl", "wb")); print("닫은 가운데 틈 km", round(float((np.r_[0, np.where(id_[1:] == id_[:-1], np.hypot(*np.diff(P, axis=0).T), 0)]*(gw > 0)).sum())/2000, 1), "옮긴 마디", len(N), "가장 큰 틈", g.max().round(2), flush=True)
def settle():
    """다듬은 땅에 비추어, 옆으로 많이 기운 자리와 높이 뜬 길 바로 곁에 그대로 깔린 길은 높이를 적어 둔다. 그래야 노면이 급의 한도까지만 눕는다"""
    D = pickle.load(open(OUT+"roads2.pkl", "rb")); E = D["E"]; J = [e for e in E if e["k"] <= 7 and len(e["x"]) > 1]; n = np.array([len(e["x"]) for e in J]); of = np.r_[0, np.cumsum(n)]; cat = lambda k: np.concatenate([np.asarray(e[k], float) for e in J])
    x, z, y, h, tn = cat("x"), cat("z"), cat("y"), np.maximum(cat("wv"), 3.)/2, cat("tun") > .5; K = np.repeat([e["k"] for e in J], n); id_ = np.repeat(np.arange(len(J)), n); g = land(x, z); up = np.isfinite(y); f = np.r_[True, id_[1:] != id_[:-1]]; l = np.r_[id_[1:] != id_[:-1], True]
    i0, i1 = np.where(f, np.arange(len(x)), np.arange(len(x))-1), np.where(l, np.arange(len(x)), np.arange(len(x))+1); tx, tz = x[i1]-x[i0], z[i1]-z[i0]; L = np.hypot(tx, tz)+1e-6; nx, nz = -tz/L, tx/L
    s = np.maximum(np.abs(land(x+nx*h, z+nz*h)-g), np.abs(land(x-nx*h, z-nz*h)-g))/h; m = ~up & ~tn & (s > CAMBER[K]*1.1)
    # 60 cm 넘게 뜨거나 묻힌 길의 가장자리에서 6 m 안
    q = np.nonzero(up & ~tn & (np.abs(y-g-.05) > .6) & (np.abs(y-g-.05) < 5.))[0]; q = q[~l[q]]; q = q[up[q+1]]; b = np.nonzero(~up & ~tn & (K <= 6))[0]; T = shapely.STRtree(shapely.linestrings(np.stack([np.c_[x[q], z[q]], np.c_[x[q+1], z[q+1]]], 1))); a, _ = T.query(shapely.points(x[b], z[b]), "dwithin", distance=16.); j = q[_]; a = b[a]
    u = np.c_[x[j+1]-x[j], z[j+1]-z[j]]; t = np.clip((((np.c_[x[a], z[a]]-np.c_[x[j], z[j]])*u).sum(1))/np.maximum((u**2).sum(1), 1e-6), 0, 1); d = np.hypot(x[a]-x[j]-u[:, 0]*t, z[a]-z[j]-u[:, 1]*t)-h[a]-h[j]; m2 = np.zeros(len(x), bool); m2[a[d < 6.]] = True
    w = m | m2; w[1:] |= (m | m2)[:-1] & (id_[1:] == id_[:-1]); w[:-1] |= (m | m2)[1:] & (id_[1:] == id_[:-1]); w &= ~up & ~tn; y = np.where(w, g+.05, y)
    for i, e in enumerate(J):
        if w[of[i]:of[i+1]].any(): e["y"] = y[of[i]:of[i+1]].astype("f4")
    print("높이를 적은 자리", int(w.sum()), "옆으로 기운", int(m.sum()), "뜬 길 곁", int(m2.sum()), flush=True)
    if w.any(): pickle.dump(D, open(OUT+"roads2.pkl", "wb"))
def roads():
    E = [e for e in pickle.load(open(OUT+"roads2.pkl", "rb"))["E"] if (e["k"] <= 8) and len(e["x"]) > 1]; n = np.array([len(e["x"]) for e in E]); cat = lambda k: np.concatenate([np.asarray(e[k]) for e in E]); id_ = np.repeat(np.arange(len(E)), n)
    P = np.c_[cat("x"), cat("z")].astype(float); y = cat("y").astype(float); h = cat("wv")/2.; tn, br = cat("tun").astype(bool), cat("br").astype(bool); K = np.repeat([e["k"] for e in E], n); g = land(P[:, 0], P[:, 1])+.05
    uq = np.repeat([bool(e.get("ug")) for e in E], n); j = np.nonzero((id_[1:] == id_[:-1]) & tn[1:] & tn[:-1] & ~uq[1:])[0]; l = np.hypot(*(P[j+1]-P[j]).T); m = np.maximum((l/6).astype(int), 1)+1; q = np.repeat(j, m); f = (np.arange(len(q))-np.repeat(np.r_[0, np.cumsum(m)[:-1]], m))/np.repeat(m-1, m); TN = P[q]*(1-f[:, None])+P[q+1]*f[:, None]
    ty = np.where(np.isfinite(y), y, g); TN = TN[ty[q]*(1-f)+ty[q+1]*f > g[q]*(1-f)+g[q+1]*f-13.]   # 깊은 굴 위의 길가는 여느 땅과 같이 맞춘다. 얕은 어귀만 가만히 둔다
    s = np.nonzero(id_[1:] == id_[:-1])[0]; up = np.isfinite(y); s = s[~(tn[s] & tn[s+1])]; s = s[(K[s] < 8) | ~(up[s] | up[s+1])]; Y = np.where(up, y, g); D = Y-g
    # 다리와 높이 뜬 길 밑의 땅은 그대로 둔다
    d = np.where(np.abs(D[s]) > np.abs(D[s+1]), D[s], D[s+1]); b = br[s] | br[s+1]; lay = ~(up[s] | up[s+1]); ok = lay | np.where(b, np.minimum(D[s], D[s+1]) < 1.0, np.minimum(D[s], D[s+1]) < 4.0); s = s[ok]; d, lay, b = d[ok], lay[ok], b[ok]
    # 마디의 기울기를 따르는 몫 (tilt.py)
    T_ = tilt.nodes_tilt(E, land); nan = (np.nan, np.nan); GA = np.array([T_.get(e["a"], nan) for e in E], float); GB = np.array([T_.get(e["b"], nan) for e in E], float); dl = np.r_[0, np.where(id_[1:] == id_[:-1], np.hypot(*np.diff(P, axis=0).T), 0)]; c = np.cumsum(dl); st = np.r_[0, np.cumsum(n)[:-1]]; along = c-np.repeat(c[st], n); tot = c[np.cumsum(n)-1]-c[st]; print("기울기를 정한 마디", len(T_), flush=True)
    return dict(p=P[s], q=P[s+1], yp=Y[s], yq=Y[s+1], hp=h[s], hq=h[s+1], k=np.minimum(K[s], 7), id=id_[s], lay=lay, br=b, d=d, tn=TN, sp=along[s], sq=along[s+1], tot=tot[id_[s]], ga=GA[id_[s]], gb=GB[id_[s]])
def reach(S): return np.maximum(S["hp"], S["hq"])+np.where(S["lay"], 10.0, WALK[S["k"]]+.5+np.maximum(5., 1.7*np.minimum(np.abs(S["d"])+.6, 14.)))
def block(c):
    bx, bz = c; i0, j0 = bx*N*BLOCK, bz*N*BLOCK; nx, nz = min(N*BLOCK, GX-i0), min(N*BLOCK, GZ-j0); x0, z0 = X0+i0*FINE, Z0+j0*FINE; x1, z1 = x0+nx*FINE, z0+nz*FINE; R = RCH
    lo, hi = np.minimum(S["p"], S["q"])-R[:, None], np.maximum(S["p"], S["q"])+R[:, None]; J = np.nonzero((lo[:, 0] < x1) & (hi[:, 0] > x0) & (lo[:, 1] < z1) & (hi[:, 1] > z0))[0]; out = np.zeros((nz, nx), np.int16)
    if not (~S["lay"][J]).any(): return c, None
    # 고칠 길 둘레의 격자점만
    m = np.zeros((nz, nx), bool)
    for i in J[~S["lay"][J]]: a = np.maximum(((lo[i]-[x0, z0])//FINE).astype(int), 0); b = ((hi[i]-[x0, z0])//FINE).astype(int)+2; m[a[1]:max(b[1], 0), a[0]:max(b[0], 0)] = True
    vz, vx = np.nonzero(m); V = np.c_[x0+vx*FINE, z0+vz*FINE].astype(float); T = shapely.STRtree(shapely.points(V)); g0 = land(V[:, 0], V[:, 1]); sg = shapely.linestrings(np.stack([S["p"][J], S["q"][J]], 1)); A = []
    for o in range(0, len(J), 40000):
        a, v = T.query(sg[o:o+40000], "dwithin", distance=R[J[o:o+40000]]); a = J[a+o]; p, q = S["p"][a], S["q"][a]; u = q-p; l2 = np.maximum((u**2).sum(1), 1e-6); t = np.clip(((V[v]-p)*u).sum(1)/l2, 0, 1); F = p+u*t[:, None]; w = V[v]-F; r = np.hypot(*w.T); h = S["hp"][a]*(1-t)+S["hq"][a]*t; off = r-h
        k = off < R[a]-h; A.append(tuple(z[k] for z in (a, v, t, r, off))); del F, w
    a, v, t, r, off = (np.concatenate(z) for z in zip(*A)); o = np.lexsort((r, S["id"][a], v)); a, v, t, r, off = a[o], v[o], t[o], r[o], off[o]; f = np.r_[True, (v[1:] != v[:-1]) | (S["id"][a[1:]] != S["id"][a[:-1]])]; a, v, t, r, off = a[f], v[f], t[f], r[f], off[f]
    p, q = S["p"][a], S["q"][a]; F = p+(q-p)*t[:, None]; h = r-off; k = S["k"][a]; lay = S["lay"][a]; y = S["yp"][a]*(1-t)+S["yq"][a]*t; gf = land(F[:, 0], F[:, 1])+.05; e = F+(V[v]-F)*np.minimum(1, h/np.maximum(r, 1e-3))[:, None]; ge = land(e[:, 0], e[:, 1])+.05
    # 노면은 땅을 따라 급의 한도까지만 가로로 기운다 (roads.rs의 Rib::level)
    ss = lambda a, b, x: (lambda u: u*u*(3-2*u))(np.clip((x-a)/(b-a), 0, 1)); d_ = y-gf; fl = np.where(d_ > 0, ss(.3, 3.2, d_), ss(.2, 1.6, -d_)); tl = np.where(S["br"][a], np.minimum(CAMBER[k], .045), CAMBER[k])*np.minimum(h, r); pw, pg = tilt.pull(S["sp"][a]*(1-t)+S["sq"][a]*t, S["tot"][a], S["ga"][a], S["gb"][a]); edge = y+np.clip((ge-gf)*(1-fl), -tl, tl)*(1-pw)+pw*(pg*(V[v]-F)).sum(1)*np.minimum(1, h/np.maximum(r, 1e-3))
    d = np.where(lay, 0., edge-.05-g0[v]); high = ~lay & (d_ > np.where(S["br"][a], 1.0, 4.0)); keep = ~high; a, v, off, d, lay, k = (z[keep] for z in (a, v, off, d, lay, k)); d = np.maximum(d, -14.)
    o0 = np.where(lay, 1.0, WALK[k]+.5); L = np.where(lay, 4.0, np.maximum(5., 1.7*np.abs(d))); s = 1-ss(0, 1, (off-o0)/L); w = s/(np.maximum(off, 0)+.4)**2; n = len(V); W = np.bincount(v, w, n); D = np.bincount(v, w*d, n)/np.maximum(W, 1e-9); st = np.zeros(n); np.maximum.at(st, v, np.where(lay, 0, s))
    # 땅에 놓인 길의 둘레는 본디 땅을 지킨다
    hold = np.zeros(n); np.maximum.at(hold, v, np.where(lay, 1-ss(5.7, 10., off), 0)); near = np.full(n, 9e9); np.minimum.at(near, v, np.where(lay, 9e9, off)); D = D*st*(1-hold*(near > 0)); ins = off <= .3; low = np.full(n, 9e9); np.minimum.at(low, v[ins], d[ins]); D = np.where(low < 9e8, low, D)
    D[np.abs(D) < .015] = 0; D *= 1-WM(V[:, 0], V[:, 1]); far = cKDTree(S["tn"]).query(V[D != 0], distance_upper_bound=36.)[0]; D[D != 0] *= ss(6., 34., np.minimum(far, 36.)); out[vz, vx] = np.clip(np.rint(D*200), -32000, 32000).astype(np.int16)
    return c, out if out.any() else None
def go(): 
    global S, RCH, WM
    close(); settle(); S = roads(); RCH = reach(S); wm = np.load(OUT+"wmask.npy").astype(np.float32); wm = wm.reshape(NZ, NX) if wm.ndim == 1 else wm
    WM = lambda x, z: np.clip(wm[np.clip(np.rint((z-Z0)/CELL).astype(int), 0, NZ-1), np.clip(np.rint((x-X0)/CELL).astype(int), 0, NX-1)], 0, 1) if wm.shape == (NZ, NX) else 0.
    log("길 토막", len(S["k"]), "고칠 것", int((~S["lay"]).sum()), "물 자리표", wm.shape)
if __name__ == "__main__":
    log = lambda *a: print(*a, flush=True); np_ = int(sys.argv[1]) if len(sys.argv) > 1 else 4; go(); G = np.zeros((GZ, GX), np.int16)
    with Pool(np_) as pool:
        for i, (c, o) in enumerate(pool.imap_unordered(block, [(x, z) for z in range((TZ1-TZ0+BLOCK)//BLOCK) for x in range((TX1-TX0+BLOCK)//BLOCK)])):
            if o is not None: G[c[1]*N*BLOCK:c[1]*N*BLOCK+o.shape[0], c[0]*N*BLOCK:c[0]*N*BLOCK+o.shape[1]] = o
    np.save(OUT+"verge.npy", G); a = np.abs(G)*.005; log("고친 넓이 km²", round(float((a > .02).sum())*FINE**2/1e6, 1), "25 cm 넘게", round(float((a > .25).sum())*FINE**2/1e6, 1), "1 m 넘게", round(float((a > 1).sum())*FINE**2/1e6, 1), "가장 깊게", G.min()*.005, "가장 높게", G.max()*.005)
    idx = []; blob = []; k = 0
    for j in range(TZ1-TZ0):
        for i in range(TX1-TX0):
            t = G[j*N:(j+1)*N, i*N:(i+1)*N]
            if t.any(): idx.append(k); k += 1; blob.append(t.astype("<i2").tobytes())
            else: idx.append(0xffffffff)
    z = zlib.compress(b"".join(blob), 9); open(DST+"verge.bin", "wb").write(struct.pack("<I", k)+np.array(idx, "<u4").tobytes()+z); log("타일", k, "파일 MB", round(len(z)/1e6, 1))
