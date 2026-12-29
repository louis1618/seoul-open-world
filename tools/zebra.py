"""횡단보도를 한 갈래에 하나로 모은다. 신호등 앞 횡단보도(길 끝에서 trim+3.9 m)를 지도에 적힌 자리로 옮기고,
중앙분리대로 갈라진 길은 맞은편 나가는 길에도 같은 줄에 놓는다 (사람도 crowd.rs의 ways에서 같은 줄로 건넌다)."""
import numpy as np, shapely
from collections import defaultdict
C = 3.9
def align(E, eg, sg, trim, marks, up):
    """marks: 지도의 횡단보도 [(길 번호, 길 첫머리에서 잰 거리)]. trim을 고치고 (새 marks, 셈) 을 돌려준다"""
    ln = shapely.length(eg); on = defaultdict(list); n = [0]*4
    for i, d in marks: on[i].append(float(d))
    at = lambda i, d: shapely.get_coordinates(shapely.line_interpolate_point(eg[i], d))[0]
    def way(i, d): v = at(i, min(d+1.5, ln[i]))-at(i, max(d-1.5, 0)); return v/max(np.hypot(*v), 1e-6)
    drawn = [(i, q) for i, q in zip(*np.nonzero(sg)) if (q == 1 or not E[i]["ow"]) and E[i]["k"] <= 5]; heart = []
    for i, q in drawn:
        far = lambda d: ln[i]-d if q else d
        c = [far(d) for d in on[i] if C <= far(d) <= min(36, ln[i]*.6) and far(d)-C > trim[i, q]-3]
        if c: v = min(c, key=lambda d: abs(d-C-trim[i, q])); n[0] += abs(v-C-trim[i, q]) > .5; trim[i, q] = max(trim[i, q], min(v-C, 60))   # 모퉁이보다 안쪽으로는 당기지 않는다: 보도 끝과 신호등 기둥이 이 거리를 따라간다
        s = min(trim[i, q]+C, ln[i]*.6); d = ln[i]-s if q else s; heart.append((at(i, d), way(i, d), E[i]["wv"].max()/2, i, q))
    M = [(i, d) for i in on for d in on[i]]
    if heart:   # 같은 차도에 겹쳐 놓인 것은 뺀다
        T = shapely.STRtree(shapely.points([h[0] for h in heart])); P = [at(i, d) for i, d in M]; a, b = T.query(shapely.points(P), predicate="dwithin", distance=24); off = set()
        for x, y in zip(a, b):
            p, t, h, i, q = heart[y]; v = P[x]-p
            if abs(v@t) < 20 and abs(v[0]*t[1]-v[1]*t[0]) < h and abs(way(*M[x])@t) > .8: off.add(x)
        n[1] = len(off); M = [m for x, m in enumerate(M) if x not in off]
    out = [i for i, e in enumerate(E) if e["ow"] and 2 <= e["k"] <= 4 and not e["link"] and not np.any(e["tun"]) and not np.any(e["br"]) and not up[i]]; T = shapely.STRtree(np.array([eg[i] for i in out], object)); busy = {(i, q) for i, q in drawn}; have = defaultdict(list)
    for x, (i, d) in enumerate(M): have[i].append(x)
    gone = set(); add = []
    for p, t, h, i, q in heart:
        if not E[i]["ow"] or E[i]["k"] > 4: continue
        l = np.array([t[1], -t[0]]); ray = shapely.linestrings([p+l*h*.6, p+l*(h+32)]); best = None
        for j in T.query(ray, predicate="intersects"):
            j = out[j]; x = shapely.intersection(ray, eg[j]); x = shapely.get_coordinates(x)[:1]
            if j == i or not len(x): continue
            d = float(shapely.line_locate_point(eg[j], shapely.points(x[0]))); u = np.hypot(*(x[0]-p))
            if way(j, d)@t > -.7 or u > h+E[j]["wv"].max()/2+22 or best and best[0] < u: continue
            best = (u, j, d)
        if not best: continue
        _, j, d = best
        if (j, 1) in busy and ln[j]-d < trim[j, 1]+16: continue   # 그쪽에도 제 신호와 횡단보도가 있다
        same = [x for x in have[j] if abs(M[x][1]-d) < 26]; gone |= set(same); add.append((j, d)); n[2] += 1; n[3] += bool(same)
    return [m for x, m in enumerate(M) if x not in gone]+add, n
