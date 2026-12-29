"""지도에서 갈림길 없이 엇갈리는 두 길의 위아래: 층(level)과 다리·굴 표시를 읽어, 어느 길이 위인지와 지하차도가 덮인 자리를 적는다.

03_roads.py의 앞부분(지도를 읽어 간선으로 나누는 데까지)을 그대로 돌리므로 간선이 roads.pkl과 똑같이 나온다."""
import sys, pickle, collections, numpy as np, shapely
from common import *
def read():
    src = open(__file__.rsplit("/", 1)[0]+"/03_roads.py", encoding="utf8").read(); g = {"__name__": "layers"}; exec(compile(src[:src.index("# --- 꼭짓점 그래프 ---")], "03_roads.py", "exec"), g); return g["E"]
def main():
    S = collections.defaultdict(list)
    for e in read(): S[e["k"], len(e["x"]), round(float(e["x"][0]), 1), round(float(e["z"][0]), 1), round(float(e["x"][-1]), 1), round(float(e["z"][-1]), 1)].append(e)
    E = pickle.load(open(OUT+"roads.pkl", "rb"))["E"]; lay, miss = [], 0
    for e in E:
        o = S.get((e["k"], len(e["x"]), *(round(float(v), 1) for v in (e["x"][0], e["z"][0], e["x"][-1], e["z"][-1]))))
        if not o:   # 반올림이 갈린 것
            o = [q for d in range(81) for q in S.get((e["k"], len(e["x"]), *(round(round(float(v), 1)+.1*(d//3**p % 3-1), 1) for p, v in enumerate((e["x"][0], e["z"][0], e["x"][-1], e["z"][-1])))), [])]
        if not o: miss += 1; lay.append((np.zeros(len(e["x"]), "i1"), np.zeros(len(e["x"]), "i1"))); continue
        lay.append((o[0]["lev"], o[0]["typ"]))
    print("간선", len(E), "층을 못 찾은 것", miss, flush=True)
    I = np.array([i for i, e in enumerate(E) if e["k"] <= 8 and len(e["x"]) > 1]); G = np.array([shapely.LineString(np.c_[E[i]["x"], E[i]["z"]]) for i in I], object); T = shapely.STRtree(G); a, b = T.query(G, "intersects"); m = a < b; a, b = a[m], b[m]; X = shapely.intersection(G[a], G[b]); out, C = [], collections.Counter()
    def at(i, w):
        e = E[i]; s = np.hypot(e["x"]-w.x, e["z"]-w.y); q = int(s.argmin()); r = [v for v in (q-1, q, q+1) if 0 <= v < len(s)]; r = sorted(r, key=lambda v: s[v])[:2]; l, t = lay[i]; return int(l[r[0]]) if l[r[0]] else int(l[r[-1]]), max((int(t[v]) for v in r), key=lambda v: (v == 2, v))
    for p, q, w0 in zip(a, b, X):
        i, j = int(I[p]), int(I[q])
        if E[i]["k"] == 8 and E[j]["k"] == 8: continue
        for w in shapely.get_parts(w0):
            if w.is_empty: continue
            if w.geom_type != "Point": w = shapely.get_point(w, 0)
            if {E[i]["a"], E[i]["b"]} & {E[j]["a"], E[j]["b"]} and any(np.hypot(E[i]["x"][k]-w.x, E[i]["z"][k]-w.y) < 1 for k in (0, -1)): continue
            (li, ti), (lj, tj) = at(i, w), at(j, w); hi, hj = (l*4+{0: 0, 1: 2, 2: -2}[t] for l, t in ((li, ti), (lj, tj))); up = int(np.sign(hi-hj)); C[("위아래를 앎" if up else "모름"), "큰길" if min(E[i]["k"], E[j]["k"]) <= 3 else "작은 길"] += 1; out.append((i, j, up, round(w.x, 1), round(w.y, 1)))
    print("엇갈림", len(out), dict(C), flush=True)
    pickle.dump(dict(lay=lay, cross=out), open(OUT+"layers.pkl", "wb"))
if __name__ == "__main__": main()
