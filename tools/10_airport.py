"""공항 주기장: 탑승구마다 가상 항공사 여객기를 세울 자리를 고른다 → assets/world/stands.json"""
import json, pickle, numpy as np, shapely
from common import *
from runways import runways
_, gate = load("infrastructure", "class='airport_gate'", "class"); g = shapely.get_coordinates(shapely.centroid(gate))
_, apron = load("infrastructure", "class='apron'", "class"); ap = shapely.union_all(shapely.make_valid(apron))
bat, b = load("building", "coalesce(is_underground,false)=false", "class"); b = shapely.make_valid(b)
AIR = [shapely.box(-47000, 2500, -38000, 13000), shapely.box(-12500, -6500, -8000, 500)]
b = b[[any(a.intersects(q) for a in AIR) for q in b]]
# 공중에 뜬 통로(탑승교)도 건물처럼 피한다
E = pickle.load(open("/home/user/geo-work/roads.pkl", "rb"))["E"]
deck = [shapely.linestrings(np.c_[e["x"], e["z"]]).buffer(e["w"]/2+1) for e in E if len(e["x"]) > 1 and e["k"] not in (8, 10) and (np.isfinite(e["y"]) | e["br"]).any() and any(a.contains(shapely.points(e["x"][0], e["z"][0])) for a in AIR)]
print("공중 통로", len(deck)); b = np.r_[b, np.array(deck, object)]; T = shapely.STRtree(b); rw = [shapely.linestrings([q["a"], q["b"]]) for q in runways()]
out = []
def fits(c, d):
    r = np.array([-d[1], d[0]]); body = shapely.linestrings([c+d*18, c-d*19]).buffer(2.6); wing = shapely.linestrings([c+r*17.6-d*2, c-r*17.6-d*2]).buffer(4)
    s = shapely.union_all([body, wing])
    return not len(T.query(s, predicate="intersects")) and s.intersection(ap).area > s.area*.7 and all(q.distance(s) > 140 for q in rw)
for p in g:
    if not any(a.contains(shapely.points(p)) for a in AIR): continue
    if any(np.hypot(*(p-np.array(o[:2]))) < 12 for o in out): pass
    i = T.query_nearest(shapely.points(p))[0]; near = shapely.get_coordinates(shapely.shortest_line(shapely.points(p), b[i]))[1]; best = None
    # 건물을 보고 서도록 여러 방향과 거리를 맞춰 본다
    for a in np.linspace(0, 2*np.pi, 48, endpoint=False):
        d = np.array([np.cos(a), np.sin(a)])       # 기수 방향
        for back in (16, 20, 25, 31, 38):
            c = p-d*back
            if not fits(c, d) or any(np.hypot(*(c-np.array(o[:2]))) < 41 for o in out): continue
            hit = shapely.linestrings([c+d*18, c+d*70]); k = T.query(hit, predicate="intersects"); gap = min((shapely.points(c+d*18).distance(b[j]) for j in k), default=70)
            e = shapely.get_coordinates(shapely.shortest_line(shapely.points(c+d*19), b[i])); n = e[1]-e[0]; n = n/(np.hypot(*n)+1e-6); score = gap*.5+(1-n@d)*60+back*.3
            if best is None or score < best[0]: best = (score, c, d)
    if best and best[0] < 45: out.append([round(float(best[1][0]), 1), round(float(best[1][1]), 1), round(float(np.degrees(np.arctan2(best[2][0], -best[2][1]))), 1)])
print(len(g), "gates →", len(out), "stands; 김포", sum(o[0] > -20000 for o in out))
json.dump(out, open("/home/user/seoul-open-world/assets/world/stands.json", "w"))
