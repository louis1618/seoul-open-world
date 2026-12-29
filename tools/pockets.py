"""뜬 노면들로 둘러싸인 작은 구멍: 다리목의 세모난 교통섬이나 갈라지는 길 사이의 좁은 틈.
그냥 두면 차가 몇 m 아래로 떨어지므로 둘레 노면을 이은 판으로 덮는다."""
import numpy as np, shapely
def find(E, hills, land):
    """(구멍 다각형, 둘레 길 번호들) 목록"""
    P = []; Y = []; I = []
    for q, e in enumerate(E):
        if e["k"] > 7 or len(e["x"]) < 2: continue
        p = np.column_stack([e["x"], e["z"]]).astype(float); y = np.asarray(e["y"], float); g = hills(p[:, 0], p[:, 1])+.05; y = np.where(np.isfinite(y), y, g); up = (y-g > .9) & ~np.asarray(e["tun"], bool); s = np.flatnonzero(up[:-1] | up[1:])
        if not len(s): continue
        d = np.diff(p, axis=0); n = np.column_stack([-d[:, 1], d[:, 0]])/np.maximum(np.hypot(*d.T), 1e-3)[:, None]; w = np.asarray(e["wv"], float)/2; u = np.vstack([n[:1], n]); v = np.vstack([n, n[-1:]]); m = u+v; m /= np.maximum((m*m).sum(1)/2, .8)[:, None]   # 꺾인 곳은 두 토막의 가로선을 나눠 가진다
        for i in s: P.append(shapely.Polygon([p[i]+m[i]*w[i], p[i+1]+m[i+1]*w[i+1], p[i+1]-m[i+1]*w[i+1], p[i]-m[i]*w[i]]).buffer(.05)); Y.append((y[i]+y[i+1])/2); I.append(q)
    P, Y, I = np.array(P, object), np.array(Y), np.array(I); U = shapely.union_all(P); T = shapely.STRtree(P)
    H = [shapely.Polygon(r) for g in shapely.get_parts(U) for r in g.interiors]; H = [h for h in H if .4 < h.area < 350]; N = 24
    R = np.array([[h.exterior.interpolate(t, normalized=True).coords[0] for t in np.linspace(0, 1, N, endpoint=False)] for h in H]); a, b = T.query(shapely.points(R.reshape(-1, 2)), predicate="dwithin", distance=.3); hi = np.full(len(H)*N, -1e9); np.maximum.at(hi, a, Y[b]); hi = hi.reshape(-1, N)
    near = {}
    for x, y in zip(a, b): near.setdefault(x//N, []).append(y)
    al = shapely.STRtree([shapely.linestrings(np.column_stack([e["x"], e["z"]])) if len(e["x"]) > 1 else shapely.Point() for e in E]); out = []
    for q, h in enumerate(H):
        ok = hi[q] > -1e8
        if ok.sum() < N*.8: continue
        A = np.c_[R[q]-R[q].mean(0), np.ones(N)][ok]; f = np.linalg.lstsq(A, hi[q][ok], rcond=None)[0]; c = h.representative_point(); top = hi[q][ok].min()
        if np.abs(A@f-hi[q][ok]).max() > .6 or top-float(land([c.x], [c.y])[0]) < .7: continue
        mine = sorted({int(I[j]) for j in near[q] if Y[j] > hi[q][ok].min()-.8}); big = h.area > 90
        if big and not any(not E[i]["ow"] and E[i]["k"] >= 3 for i in mine): continue   # 고속 램프 사이의 넓은 틈은 실제로도 비어 있다
        bad = False
        for i in al.query(h, predicate="intersects"):   # 구멍 속을 지나는 길이나 선로
            e = E[i]
            if i in mine or e["k"] > 8: continue
            j = int(np.hypot(e["x"]-c.x, e["z"]-c.y).argmin()); y = float(e["y"][j]) if np.isfinite(e["y"][j]) else float(land([c.x], [c.y])[0]); bad |= top-4.4 < y < top+4.5
        if not bad: out.append((shapely.simplify(h.buffer(.07, join_style="mitre"), .03), mine))
    return out
