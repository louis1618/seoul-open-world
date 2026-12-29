"""마디의 기울기: 높이가 적힌 길들이 만나는 마디마다 노면 한 장의 기울기를 정한다. 그 마디에 닿는 길은 끝 가까이에서 모두 이 기울기를 따라
(roads.rs의 ribbon), 비스듬히 갈라지고 합쳐지는 자리에서 한 노면이 다른 노면 위로 판처럼 솟지 않는다."""
import numpy as np
CAMBER = np.array([.060, .070, .090, .110, .160, .180, .300, .350]); LIFT = .05
NEAR, FAR = 6., 28.   # 마디에서 이만큼까지는 마디의 기울기 그대로, 이만큼 가면 제 기울기 (roads.rs의 TILT와 같게)
def ss(a, b, x): u = np.clip((x-a)/(b-a), 0, 1); return u*u*(3-2*u)
def nodes_tilt(E, hills):
    """{마디: (동쪽 기울기, 남쪽 기울기)}. 땅에 그대로 깔린 길이 하나라도 닿는 마디는 뺀다 (땅이 기준이다)"""
    inc = {}
    for i, e in enumerate(E):
        if e["k"] > 7 or len(e["x"]) < 2 or e["a"] == e["b"]: continue
        inc.setdefault(e["a"], []).append((i, 0)); inc.setdefault(e["b"], []).append((i, -1))
    ids, rows = [], []
    for n, v in inc.items():
        if len(v) < 2: continue
        q = []
        for i, end in v:
            e = E[i]; x, z, y = (np.asarray(e[k], float) for k in ("x", "z", "y"))
            if end: x, z, y = x[::-1], z[::-1], y[::-1]
            if not (np.isfinite(y[0]) and np.isfinite(y[1])): q = None; break
            s = np.r_[0, np.cumsum(np.hypot(np.diff(x), np.diff(z)))]; m = np.isfinite(y).cumprod().astype(bool); far = min(8., s[m][-1])
            if far < .5: q = None; break
            d = np.array([np.interp(far, s, x)-x[0], np.interp(far, s, z)-z[0]]); L = max(np.hypot(*d), 1e-3); w = np.asarray(e["wv"], float)[end]
            q.append((d/L, (np.interp(far, s[m], y[m])-y[0])/L, w, e["k"], y[0], x[0], z[0], bool(np.asarray(e["br"])[end])))
        if not q or max(a[4] for a in q)-min(a[4] for a in q) > .35: continue
        # 가장 넓은 길의 축: 마주 이어지는 길이 있으면 둘을 한 길로 본다
        a = max(q, key=lambda a: (a[2]*(1.3 if a[3] <= 2 else 1), -a[3])); o = [b for b in q if b is not a and b[0]@a[0] < -.76]; b = max(o, key=lambda b: b[2]) if o else None
        d, g = a[0], a[1]
        if b is not None: d = a[0]-b[0]; d = d/np.hypot(*d); g = (a[1]*a[2]-b[1]*b[2])/(a[2]+b[2])
        ids.append(n); rows.append((*d, np.clip(g, -.16, .16), max(a[2]/2, .5), a[3], a[4], a[5], a[6], a[7]))
    if not ids: return {}
    R = np.array(rows, float); d, g, h, k, y, x, z, br = R[:, :2], R[:, 2], R[:, 3], R[:, 4].astype(int), R[:, 5], R[:, 6], R[:, 7], R[:, 8] > 0
    nrm = np.c_[-d[:, 1], d[:, 0]]; gy = hills(x, z)+LIFT; e = y-gy; flat = np.where(e > 0, ss(.3, 3.2, e), ss(.2, 1.6, -e)); cam = np.where(br, np.minimum(CAMBER[k], .045), CAMBER[k])
    side = [np.clip((hills(x+nrm[:, 0]*h*t, z+nrm[:, 1]*h*t)+LIFT-gy)/h*(1-flat), -cam, cam) for t in (-1, 1)]; c = (side[1]-side[0])/2
    G = d*g[:, None]+nrm*c[:, None]; return dict(zip(ids, G))
def pull(s, total, ga, gb):
    """끝에서 s 떨어진 자리에서 두 마디의 기울기가 차지하는 몫과 그 기울기. ga, gb는 (n,2), 없으면 NaN"""
    wa = np.where(np.isfinite(ga[:, 0]), 1-ss(NEAR, FAR, s), 0.); wb = np.where(np.isfinite(gb[:, 0]), 1-ss(NEAR, FAR, total-s), 0.); g = (np.nan_to_num(ga)*wa[:, None]+np.nan_to_num(gb)*wb[:, None])/np.maximum(wa+wb, 1e-6)[:, None]
    return 1-(1-wa)*(1-wb), g
