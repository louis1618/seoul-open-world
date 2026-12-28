"""한강과 바다의 큰 다리: 상판 중심선을 뽑아 상부 구조(아치·트러스·케이블)를 세울 자리를 만든다."""
from common import *
import pickle, json, re, shapely
E = pickle.load(open(OUT+"roads2.pkl", "rb"))["E"]
# 이름, 대략 위치, 도로 이름, 찾는 반경, 구조, 색, 높이
B = [
 ("영종대교", -29735, -2739, "인천국제공항고속도로", 1500, "suspension", [0.62, 0.66, 0.70], 107),
 ("인천대교", -31570, 12420, "인천대교고속도로", 1500, "cable2", [0.72, 0.73, 0.73], 190),
 ("방화대교", -8515, -7125, "인천국제공항고속도로", 1000, "bigarch", [0.62, 0.13, 0.05], 48),
 ("월드컵대교", -3722, -3199, "월드컵대교|증산로|공항대로", 900, "cable1", [0.78, 0.79, 0.80], 100),
 ("성산대교", -2944, -2954, "서부간선로|성산로|성산대교", 700, "halfmoon", [0.50, 0.11, 0.08], 9),
 ("서강대교", 250, -2050, "서강로|국회대로|서강대교", 900, "nielsen", [0.66, 0.12, 0.05], 29),
 ("한강철교", 2430, 600, "경부선|경부제3본선|경인선", 800, "railtruss", [0.30, 0.33, 0.34], 9),
 ("한강대교", 3171, 300, "양녕로|한강대로", 700, "arches", [0.55, 0.60, 0.62], 11),
 ("동작대교", 5073, 1635, "동작대로", 700, "langer", [0.20, 0.36, 0.55], 12),
 ("동호대교", 8484, -1447, "동호로|동호대교|논현로", 800, "midtruss", [0.70, 0.30, 0.08], 8),
 ("성수대교", 9766, -1449, "고산자로|언주로|성수대교", 800, "truss", [0.62, 0.14, 0.08], 8),
 ("올림픽대교", 15957, -864, "강동대로|올림픽대교", 900, "cable4", [0.70, 0.70, 0.68], 88),
 ("양화대교", -1942, -1975, "양화로|선유로|양화대교|노들로", 800, "archpair", [0.80, 0.81, 0.82], 21),
 ("원효대교", 1846, -155, "여의대방로|^-$", 700, "haunch", [0.58, 0.57, 0.54], 5),
 ("행주대교", -10109, -7877, "행주로|개화동로|행주대교|신행주대교", 900, "cable3", [0.60, 0.59, 0.56], 24),
 ("고덕토평대교", 20349, -5991, "세종포천고속도로|서울세종고속도로|고덕토평대교|구리포천고속도로", 1200, "cable5", [0.74, 0.74, 0.72], 165),
 ("구리암사대교", 18479, -4678, "양재대로|구리암사대교", 900, "nielsen", [0.72, 0.74, 0.75], 26),
]
wa, wg = load("water", "class in ('river','lagoon','bay','strait','sea','ocean') or subtype in ('river','ocean')", "class")
W = shapely.union_all([g for g in shapely.make_valid(wg) if g.geom_type.endswith("Polygon") and g.area > 1.5e5]); shapely.prepare(W)
out = []
for name, cx, cz, road, rad, kind, col, h in B:
    P = []
    near = set()
    for e in E:
        if len(e["x"]) < 2 or not e["br"].any(): continue
        d = np.hypot(e["x"]-cx, e["z"]-cz).min()
        if d > rad: continue
        near.add((e["nm"], e["k"]))
        if e["link"] or not re.search(road, e["nm"] or "-") or (not e["nm"] and e["k"] > 3) or (e["k"] == 8) != ("rail" in kind): continue
        s = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"]), np.diff(e["z"])))]; q = np.arange(0, s[-1], 4.)
        br = np.interp(q, s, e["br"].astype(float)) > .5
        p = np.column_stack([np.interp(q, s, e[k]) for k in "xzy"] + [np.interp(q, s, e["wv"])])[br]; P.append(p)
    if not P: print("못 찾음", name, sorted(near, key=str)[:14]); continue
    P = np.concatenate(P); P = P[np.isfinite(P[:, 2]) & (np.hypot(P[:, 0]-cx, P[:, 1]-cz) < rad*1.6)]
    c = P[:, :2].mean(0); u = np.linalg.svd(P[:, :2]-c)[2][0]; u = u if u[1] > 0 else -u; v = np.array([-u[1], u[0]])   # 북 → 남
    s = (P[:, :2]-c)@u; t = (P[:, :2]-c)@v; pts = []
    for a in np.arange(s.min()+6, s.max()-6, 8.):
        m = np.abs(s-a) < 6
        if m.sum() < 2: continue
        t0, t1 = (t[m]-P[m, 3]/2).min(), (t[m]+P[m, 3]/2).max(); xz = c+u*a+v*(t0+t1)/2
        pts.append([*xz, float(np.median(P[m, 2])), t1-t0, float(shapely.contains_xy(W, *xz))])
    pts = np.array(pts); w = float(np.median(pts[:, 3])); ok = np.abs(pts[:, 3]-w) < 9; pts = pts[ok]
    # 강 위 구간만
    k = np.nonzero(pts[:, 4] > 0)[0]
    if len(k) > 20 and kind not in ("suspension", "cable2"): pts = pts[max(k[0]-4, 0):k[-1]+5]
    # 중심선을 곧게 다듬는다
    q = np.arange(len(pts)); f = [np.polyval(np.polyfit(q, pts[:, i], 3), q) for i in (0, 1)]; pts[:, 0], pts[:, 1] = f
    L = np.hypot(*np.diff(pts[:, :2], axis=0).T).sum()
    print(f"{name}: 길이 {L:.0f}, 폭 {w:.1f}, 상판 {pts[:,2].min():.0f}~{pts[:,2].max():.0f}, 가장 높은 곳 {pts[pts[:,2].argmax(),:2].round()}")
    out.append(dict(name=name, kind=kind, color=col, h=h, w=round(w, 1), pts=[[round(float(a), 2), round(float(y), 2), round(float(b), 2)] for a, b, y in pts[:, :3]]))
json.dump(out, open("/home/user/seoul-open-world/assets/world/bridges.json", "w"), ensure_ascii=False, separators=(",", ":"))
