"""걸어 들어가는 큰 건물의 실내 → assets/world/malls.json (seoul-world/src/mall.rs가 읽는다)
롯데월드몰 두 동, 롯데백화점 잠실점, 롯데월드 어드벤처. 윤곽과 문 자리는 tools/jamsil.py, 안의 길과 가게 배치는 규칙으로 짠 것이다(실제 매장 배치와 다르다)."""
import json, zlib, numpy as np, shapely
from shapely import affinity
import jamsil as J
OUT = "/home/user/seoul-open-world/assets/world/"; B1 = 8.88; BAND = 6.6; rng = np.random.default_rng(11)
TRADE = dict(mart=1, cafe=2, bakery=3, diner=4, wear=5, drug=6, office=7, pub=8, salon=9, tech=10, goods=11)
# 가게 이름은 업종을 적은 말만 쓴다
KINDS = [("wear", ["WOMEN", "MEN", "CASUAL", "DENIM", "여성복", "남성복", "아동복", "SPORTS", "OUTDOOR", "KNIT"]), ("goods", ["가방", "SHOES", "JEWELRY", "WATCH", "문구", "완구", "LIVING", "안경", "BOOKS", "주방용품"]), ("drug", ["화장품", "BEAUTY", "PERFUME", "SKIN CARE"]), ("tech", ["전자제품", "MOBILE", "AUDIO", "CAMERA"]), ("cafe", ["CAFE", "COFFEE", "TEA"]), ("bakery", ["BAKERY", "CAKE", "도넛"])]
FOOD = [("diner", ["한식", "분식", "국수", "돈가스", "비빔밥", "만두", "카레", "초밥"]), ("cafe", ["CAFE", "JUICE", "아이스크림"]), ("bakery", ["BAKERY", "떡집", "도넛"]), ("mart", ["식품관", "과일", "반찬"])]
def flat(P): return [round(float(v), 2) for q in P for v in q]
def parts(g, a=.5): return [q for q in shapely.get_parts(g) if q.geom_type == "Polygon" and q.area > a]
def ccw(P): P = np.asarray(P, float); return P if np.sum(P[:, 0]*np.roll(P[:, 1], -1)-np.roll(P[:, 0], -1)*P[:, 1]) > 0 else P[::-1]
def box(c, d, u0, u1, w): d = np.asarray(d, float)/np.hypot(*d); n = np.array([-d[1], d[0]]); c = np.asarray(c, float); return shapely.Polygon([c+d*u0-n*w/2, c+d*u1-n*w/2, c+d*u1+n*w/2, c+d*u0+n*w/2])
def one(g): return max(parts(g), key=lambda q: q.area)
class Mall:
    def __init__(s, name, at): s.d = dict(name=name, at=list(at), floors=[], walls=[], shops=[], ramps=[], rails=[], cols=[], props=[], words=[], paths=[], links=[], cuts=[], sky=[]); s.used = {}
    def floor(s, k, y, h, walk, hole=None, look=0, food=False, shops=True, up=None, inner=None, last=False):
        """한 층. walk: 걷는 바닥, hole: 뚫린 자리, up: 위층의 뚫린 자리(천장 구멍), inner: 가게를 낼 테두리의 기준"""
        w = shapely.simplify(one(walk), .08); hl = [q for q in parts(hole.intersection(w.buffer(-1.0)))] if hole is not None else []; ul = [q for q in parts(up)] if up is not None else []
        s.d["floors"].append(dict(k=k, y=round(y, 2), h=round(h, 2), ring=flat(ccw(np.array(w.exterior.coords)[:-1])), inner=[flat(np.array(i.coords)[:-1]) for i in w.interiors], holes=[flat(np.array(q.exterior.coords)[:-1]) for q in hl], up=[flat(np.array(q.exterior.coords)[:-1]) for q in ul], look=look))
        opens = shapely.union_all([g for kk, g in s.used.get("open", []) if kk == k]) if s.used.get("open") else shapely.Polygon()
        for ri, ring in enumerate([w.exterior, *w.interiors]):
            P = np.array(ring.coords)[:-1]; P = ccw(P) if ri == 0 else ccw(P)[::-1]
            for a, b in zip(P, np.roll(P, -1, 0)):
                L = float(np.hypot(*(b-a))); 
                if L < .05: continue
                t = (b-a)/L; o = np.array([t[1], -t[0]]); m = (a+b)/2   # o: 방 밖
                if not opens.is_empty and opens.contains(shapely.Point(m)): continue   # 트인 끝
                front = shops and L > 3.6 and (inner is None or shapely.distance(inner.exterior, shapely.Point(m)) < .25)
                if not front: s.d["walls"].append([*map(lambda v: round(float(v), 2), (*a, *b)), round(y, 2), round(h, 2), 0]); continue
                pad = .35 if L < 30 else .5; n = max(1, int(round((L-2*pad)/5.3))); q = (L-2*pad)/n
                # 가게 뒷방(깊이 6 m)이 다른 복도나 통로로 튀어나오는 칸은 그냥 벽으로 둔다
                room = lambda i: shapely.Polygon([a+t*(pad+q*i+.1)+o*.3, a+t*(pad+q*(i+1)-.1)+o*.3, a+t*(pad+q*(i+1)-.1)+o*6.2, a+t*(pad+q*i+.1)+o*6.2]); fit = [w.intersection(room(i)).area < .05 for i in range(n)]; W = lambda u0, u1, k_: s.d["walls"].append([*map(lambda v: round(float(v), 2), (*(a+t*u0), *(a+t*u1))), round(y, 2), round(h, 2), k_])
                if all(fit): W(0, L, 1)
                else:
                    i = 0
                    while i < n:
                        e = i
                        while e < n and fit[e] == fit[i]: e += 1
                        W(0 if i == 0 else pad+q*i, L if e == n else pad+q*e, int(fit[i])); i = e
                for i in range(n):
                    if not fit[i]: continue
                    c = a+t*(pad+q*(i+.5)); kind, names = (FOOD if food else KINDS)[int(rng.choice(len(FOOD if food else KINDS), p=[.55, .15, .15, .15] if food else [.42, .24, .12, .08, .09, .05]))]; used = s.used.setdefault((k, "n"), []); free = [v for v in names if v not in used[-7:]] or names; nm = free[int(rng.integers(len(free)))]; used.append(nm)
                    s.d["shops"].append([round(float(c[0]), 2), round(y, 2), round(float(c[1]), 2), round(float(-o[0]), 4), round(float(-o[1]), 4), round(q-.24, 2), TRADE[kind], int(rng.integers(256)), nm, k])
        # 난간: 구멍 둘레에서 계단이 닿는 자리만 비운다
        ends = [shapely.LineString([np.array(p)-n*(hw+.02), np.array(p)+n*(hw+.02)]).buffer(.45, cap_style="flat") for yy, p, n, hw in s.used.get("ends", []) if abs(yy-y) < .1]
        for q in hl:
            L = shapely.LineString(np.array(q.exterior.coords)); L = L.difference(shapely.union_all(ends)) if ends else L
            for g in shapely.get_parts(L):
                A = np.array(g.coords); [s.d["rails"].append([*map(lambda v: round(float(v), 2), (*a, *b)), round(y, 2)]) for a, b in zip(A[:-1], A[1:]) if np.hypot(*(b-a)) > .04]
        return w, hl
    def stair(s, a, d, y0, y1, hw=1.05, run=None, kind=1):
        d = np.asarray(d, float)/np.hypot(*d); run = run or (y1-y0)/.577; a = np.asarray(a, float); s.d["ramps"].append([*map(lambda v: round(float(v), 3), (*a, *d, run, hw, y0, y1)), kind]); n = np.array([-d[1], d[0]]); s.used.setdefault("ends", []).extend([(y0, a, n, hw), (y1, a+d*run, n, hw)]); return a+d*run
    def open(s, k, g): s.used.setdefault("open", []).append((k, g))
    def lights(s, c, r, y0, y1, n):
        for i in range(n): a, q = 2.39996*i, r*np.sqrt((i+.5)/n); s.d["props"].append(["drop", round(float(c[0]+q*np.cos(a)), 2), round(float(y0+(y1-y0)*(.5+.5*np.sin(i*1.7))), 2), round(float(c[1]+q*np.sin(a)), 2), 1, 0, round(float(y1+1.5), 2)])
    def prop(s, k, x, y, z, d=(1, 0), v=1.0): s.d["props"].append([k, round(float(x), 2), round(float(y), 2), round(float(z), 2), round(float(d[0]), 4), round(float(d[1]), 4), round(float(v), 2)])
    def word(s, x, y, z, f, h, wide, text, ink=(250, 250, 248)): s.d["words"].append([round(float(x), 2), round(float(y), 2), round(float(z), 2), round(float(f[0]), 4), round(float(f[1]), 4), h, wide, text, *ink])
    def round_path(s, y, P): s.d["paths"].append([round(y, 2), *flat(P)])
    def dig(s, g):
        for t in shapely.get_parts(shapely.constrained_delaunay_triangles(shapely.simplify(one(g), .15))):
            if t.area > .05: s.d["cuts"].append(flat(np.array(t.exterior.coords)[:3]))
def doors(m, k, name, inner, walk):
    """길로 난 문마다 안쪽 길까지 복도를 잇는다"""
    for x, z, w in J.DOORS[name]:
        q, t, o = J.edge(J.G[name], x, z); g = box(q, -o, -.05, 60, w).difference(inner); g = min(parts(box(q, -o, -.05, 90, w).difference(inner)), key=lambda p: shapely.distance(p, shapely.Point(q))); walk = walk.union(g.buffer(.02)); m.open(k, shapely.Point(q).buffer(.6)); (m.d["props"].append(["door", *[round(float(v), 4) for v in ((q-o*.25)[0], m.y0, (q-o*.25)[1], *t, w)]]) if not any(p[0] == "door" and abs(p[1]-(q-o*.25)[0]) < .1 for p in m.d["props"]) else None)
    return walk
def well(m, c, ax, L, W, ys, first, walk, clip=None, round_=3.0):
    """긴 구멍(L x W)과 그 옆을 오르내리는 에스컬레이터. ys: 층 바닥들. 층마다 (구멍) 목록을 돌려준다"""
    ax = np.asarray(ax, float)/np.hypot(*ax); n = np.array([-ax[1], ax[0]]); base = box(c, ax, -L/2, L/2, W); base = base.buffer(-round_).buffer(round_) if round_ else base; base = base if clip is None else base.intersection(clip); H = [base]*len(ys)
    for i in range(len(ys)-1):
        sd = 1 if i % 2 == 0 else -1; run = (ys[i+1]-ys[i])/.577; a = np.asarray(c)+n*sd*(W/2-1.35)-ax*sd*run/2; b = m.stair(a, ax*sd, ys[i], ys[i+1])
        lb = box(a, ax*sd, -2.6, 0, 2.7).union(box(a-ax*sd*1.3+n*sd*1.3, n*sd, -.1, 2.5, 2.6)); lt = box(b, ax*sd, 0, 2.6, 2.7).union(box(b+ax*sd*1.3+n*sd*1.3, n*sd, -.1, 2.5, 2.6))
        H[i] = H[i].difference(lb); H[i+1] = H[i+1].difference(lt)
    return [None if i < first else one(h) for i, h in enumerate(H)]
def ringpath(m, g, y, k): P = np.array(g.exterior.segmentize(4).coords)[:-1]; m.round_path(y, P if k % 2 else P[::-1])
def columns(m, g, y0, y1, step, r=.42, ok=None):
    L = g.exterior.length; n = int(L/step)
    for i in range(n):
        q = g.exterior.interpolate(L*(i+.5)/n)
        if ok is None or ok.contains(q): m.d["cols"].append([round(q.x, 2), round(q.y, 2), r, round(y0, 2), round(y1, 2)])
def furnish(m, g, holes, y, step, kinds, seed):
    """넓은 바닥에 긴 의자와 안내판, 진열대를 띄엄띄엄 놓는다"""
    free = g.buffer(-3.4); busy = [h.buffer(2.6) for h in holes if h is not None]+[shapely.Point(r[0]+r[2]*t, r[1]+r[3]*t).buffer(3.4) for r in m.d["ramps"] if abs(r[6]-y) < .2 or abs(r[7]-y) < .2 for t in (-2, 0, r[4], r[4]+2)]+[shapely.Point(c[0], c[1]).buffer(1.4) for c in m.d["cols"]]+[shapely.LineString(np.array(q[1:]+q[1:3]).reshape(-1, 2)).buffer(1.7) for q in m.d["paths"] if abs(q[0]-y) < .1]
    free = free.difference(shapely.union_all(busy)) if busy else free; r = np.random.default_rng(seed); x0, z0, x1, z1 = free.bounds; i = 0
    for x in np.arange(x0, x1, step):
        for z in np.arange(z0, z1, step):
            q = np.array([x, z])+r.uniform(-.8, .8, 2)
            if free.contains(shapely.Point(q)): a = r.choice(4)*np.pi/2+m.ang; m.prop(kinds[i % len(kinds)], q[0], y, q[1], (np.cos(a), np.sin(a))); i += 1
def link(m, k, station, q0, q1, w, y, inner):
    """역 대합실 벽의 q0에서 건물 안 q1까지 지하 통로"""
    q0, q1 = np.asarray(q0, float), np.asarray(q1, float); d = (q1-q0)/np.hypot(*(q1-q0)); m.d["links"].append([station, *map(lambda v: round(float(v), 2), (*q0, *d, w))]); m.open(k, shapely.Point(q0-d*.35).buffer(.7)); g = box(q0, d, -.02, np.hypot(*(q1-q0)), w); m.used.setdefault("link", []).append(g); return g
OUTM = []
# ---------------------------------------------------------------- 에비뉴엘동
m = Mall("롯데월드몰 에비뉴엘동", (15680, 1390)); m.y0 = J.Y["west"]; m.ang = .4; inner = one(J.WEST.buffer(-BAND, join_style="mitre")); inner = shapely.simplify(inner.buffer(-2).buffer(2), .25); ys = [B1, 12.55, 17.75, 22.95]
q, t, o = J.edge(J.WEST, *J.DOORS["west"][1][:2]); m.d["ramps"].append([*[round(float(v), 3) for v in (*(q+o*2.0), *-o, 2.0, 4.0, 11.80, 12.55)], 2])
sp = shapely.LineString([(15726, 1331), (15700, 1343), (15681, 1359), (15672, 1380), (15671, 1402), (15678, 1422), (15690, 1441)]); core = one(inner.intersection(sp.buffer(12.0))); core = shapely.simplify(core, .25)
c, ax = np.array([15671.5, 1392.]), np.array([-.05, 1.]); H = well(m, c, ax, 38.0, 9.4, ys, 1, core); w0 = link(m, 0, "잠실", (15599.0, 1336.6), (15660.5, 1390.), 5.4, B1, core)   # 1번 출구 계단통을 비켜 간다
c2, ax2 = np.array([15705., 1341.5]), np.array([.88, -.47]); H2 = box(c2, ax2, -8, 8, 7).buffer(-2.5).buffer(2.5); up = lambda i: H[i].union(H2) if i < len(H) and H[i] is not None else None
b = core.union(w0); m.floor(0, B1, 3.1, b, None, 1, True, True, up(1), core); m.dig(core.intersection(up(1).buffer(1.5)))
for i in (1, 2, 3): g = doors(m, i, "west", core, core) if i == 1 else core; m.floor(i, ys[i], 4.55 if i < 3 else 5.0, g, up(i), 6, False, True, up(i+1) if i < 3 else up(3), core)
m.d["sky"] += [[30.6, *flat(np.array(q.buffer(.5).exterior.coords)[:-1])] for q in parts(up(3))]; [columns(m, h.buffer(1.7), ys[i], ys[i]+(4.55 if i < 3 else 5.0), 9.0, .38, core) for i in (1, 2, 3) for h in parts(up(i))]; columns(m, core.buffer(-7), B1, B1+3.1, 10, .42, core.difference(shapely.union_all([up(1).buffer(4.6)]+[shapely.LineString(np.array(q[1:]).reshape(-1, 2)).buffer(1.2) for q in m.d["paths"] if q[0] == B1])))
m.lights(c2, 2.6, 19, 27.5, 60); [ringpath(m, h.buffer(3.0), ys[i], i) for i in range(4) for h in parts(up(max(i, 1)))]; [furnish(m, core, [up(max(i, 1))], ys[i], 8.5, ["bench", "stand", "bench", "sign"], i) for i in range(4)]; m.d["cuts"] = []; m.dig(one(doors(m, 1, "west", core, core))); OUTM.append(m)
# ---------------------------------------------------------------- 쇼핑몰동
m = Mall("롯데월드몰 쇼핑몰동", (15870, 1300)); m.y0 = J.Y["mall"]; m.ang = -.42; inner = one(J.MALL.buffer(-BAND, join_style="mitre")); ys = [B1, 13.0, 18.4, 23.8, 29.2]; hc, dc = np.array([15888., 1316.]), np.array([15958., 1268.])
el = affinity.rotate(affinity.scale(shapely.Point(hc).buffer(1, 24), 27, 21), -23); sp = shapely.LineString([(15797, 1306), (15840, 1303), (15870, 1296), (15915, 1272), (15958, 1268)]).buffer(10).union(shapely.LineString([(15836, 1272), (15843, 1303), (15846, 1330)]).buffer(8)); core = one(inner.intersection(sp.union(el).union(shapely.Point(dc).buffer(24, 24)))); core = shapely.simplify(core.buffer(-1.5).buffer(1.5), .2)
H = well(m, hc, (.921, -.39), 34.0, 17.0, ys, 1, core, None, 7.0); ring = shapely.Point(dc).buffer(10.5, 12); up = lambda i: H[i].union(ring) if i < len(H) and H[i] is not None else None; w0 = link(m, 0, "잠실", (15828., 1245.2), (15837.8, 1284.), 8.0, B1, core); b = one(core.union(w0))
m.floor(0, B1, 3.5, b, None, 1, True, True, up(1), core)
for i in range(1, 5): g = doors(m, i, "mall", core, core) if i == 1 else core; m.floor(i, ys[i], 4.75, g, up(i), 0, False, True, up(i+1) if i < 4 else up(4), core)
m.d["sky"] += [[37.0, *flat(np.array(q.buffer(.5).exterior.coords)[:-1])] for q in parts(up(4))]; [columns(m, h.buffer(2.0), ys[i], ys[i]+4.75, 10.0, .45, core) for i in range(1, 5) for h in parts(up(i))]; columns(m, core.buffer(-7), B1, B1+3.5, 11, .45, core.difference(shapely.union_all([up(1).buffer(4.6)]+[shapely.LineString(np.array(q[1:]).reshape(-1, 2)).buffer(1.2) for q in m.d["paths"] if q[0] == B1])))
m.lights(dc, 5.0, 17, 34.5, 150); m.lights(hc, 3.4, 26, 34.5, 70); [ringpath(m, h.buffer(3.3), ys[i], i) for i in range(5) for h in parts(up(max(i, 1)))]; P = np.array(shapely.LineString([(15800, 1306), (15840, 1303), (15862, 1298), (15840, 1307), (15800, 1310)]).segmentize(4).coords); [m.round_path(y, P) for y in ys]; [furnish(m, core, [up(max(i, 1))], ys[i], 8.5, ["bench", "stand", "sign", "bench", "kiosk"], 20+i) for i in range(5)]; m.dig(one(doors(m, 1, "mall", core, core))); OUTM.append(m)
# ---------------------------------------------------------------- 롯데백화점
m = Mall("롯데백화점 잠실점", (15463, 1470)); m.y0 = J.Y["dept"]; m.ang = -.30; inner = one(J.DEPT.buffer(-BAND, join_style="mitre")); core = shapely.simplify(inner.buffer(-2).buffer(2), .2); ys = [B1, 14.6, 19.8, 25.0]; c = np.array([15462., 1468.])
H = well(m, c, (.955, -.297), 24.0, 9.0, ys, 1, core, None, 2.5); up = lambda i: H[i] if i < len(H) else None; w0 = link(m, 0, "잠실", (15551.6, 1424.5), (15497., 1463.0), 6.5, B1, core); m.floor(0, B1, 5.1, core.union(w0), None, 1, True, True, up(1), core)
qw, tw, ow = J.edge(J.DEPT, 15411., 1462.); hall = box(qw, -ow, -.1, 9, 8.0)
for i in (1, 2, 3):
    g = core
    if i == 1: g = doors(m, 1, "dept", core, core).union(hall.difference(core).buffer(.02)); m.open(1, shapely.Point(qw).buffer(.6))
    m.floor(i, ys[i], 4.6, g, up(i), 3, False, True, up(i+1) if i < 3 else up(3), core)
m.d["sky"] += [[31.6, *flat(np.array(q.buffer(.5).exterior.coords)[:-1])] for q in parts(up(3))]; [columns(m, up(max(i, 1)).buffer(3.4), ys[i], ys[i]+(4.6 if i else 5.1), 9.5, .45, core) for i in range(4)]; m.lights(c, 2.4, 22, 29.5, 60); [ringpath(m, up(max(i, 1)).buffer(4.6), ys[i], i) for i in range(4)]; [furnish(m, core, [up(max(i, 1))], ys[i], 5.6, ["counter", "counter", "stand", "counter", "sign"] if i == 1 else ["stand", "counter", "bench", "stand"], 40+i) for i in range(4)]; m.dig(one(doors(m, 1, "dept", core, core).union(hall))); OUTM.append(m)
# ---------------------------------------------------------------- 롯데월드 어드벤처
m = Mall("롯데월드 어드벤처", (15360, 1580)); a = np.radians(-17.3); f = np.array([np.cos(a), np.sin(a)]); n = np.array([-f[1], f[0]]); C0 = np.array([15325., 1590.]); m.ang = a; Y1 = 15.95; m.y0 = Y1; ys = [B1, Y1, 21.95, 27.95]; R = lambda u0, u1, w: box(C0, f, u0, u1, w); hall = R(-96, 96, 70)
rink = R(-34, 34, 32).buffer(-15.9).buffer(15.9, quad_segs=12); H = well(m, C0+f*2, f, 84.0, 40.0, ys, 1, hall, None, 6.0); big = [None, H[1], H[2], H[3]]
m.floor(0, B1, 6.3, R(-52, 56, 56), None, 1, True, True, H[1], R(-52, 56, 56)); 
s0 = qw+ow*3.0; e = s0+ow*2.7; far = e; bend = np.array([15389., 1512.]); q1 = C0+f*62+n*-35; way = shapely.LineString([e, e+ow*14, q1+n*-10, q1+n*.2]).buffer(4.2, cap_style="flat", join_style="mitre"); m.stair(s0, ow, 14.6, Y1, 3.9, 2.7, 0); m.open(1, shapely.Point(e).buffer(.6))
low = box(qw, ow, 0, 3.0, 8.0); OUTM[-1].d["floors"][1]["ring"] = None
g1 = hall.union(way); m.floor(1, Y1, 5.3, g1, H[1], 4, True, True, H[2], hall.union(way.buffer(.01))); m.floor(2, ys[2], 5.3, hall, H[2], 4, False, True, H[3], hall); m.floor(3, ys[3], 6.5, hall, H[3], 4, False, False, H[3], hall)
m.d["vault"] = [*map(float, C0), *map(float, f), 96, 35, 34.0, 56.0]; m.d["rink"] = [B1, *flat(np.array(rink.exterior.coords)[:-1])]
for i in range(4): ringpath(m, (H[max(i, 1)]).buffer(4.5), ys[i], i)
[columns(m, H[i].buffer(1.6), ys[i], ys[i]+5.3, 11, .55, hall) for i in (1, 2)]; m.prop("carousel", *(C0+f*-72)[:1], Y1, (C0+f*-72)[1], f, 1); m.prop("fountain", *(C0+f*76)[:1], Y1, (C0+f*76)[1], f, 1)
for i in range(5): q = C0+f*(-56+28*i)+n*(6 if i % 2 else -6); m.prop("balloon", q[0], 40+3*(i % 3), q[1], f, i)
furnish(m, R(-96, -50, 60).difference(shapely.Point(C0+f*-72).buffer(11)), [], Y1, 9, ["bench", "kiosk", "bench"], 60); furnish(m, R(50, 96, 60).difference(shapely.Point(C0+f*76).buffer(14)), [], Y1, 9, ["bench", "kiosk", "sign"], 61); furnish(m, R(-88, 88, 54), [H[3]], ys[3], 8.0, ["lamp", "bench", "kiosk", "lamp", "bench"], 62); furnish(m, R(-94, 94, 60), [H[2]], ys[2], 9.5, ["lamp", "bench", "sign"], 63); m.dig(g1); OUTM.append(m)
# 백화점 1층의 서쪽 끝을 롯데월드 계단 아래까지 늘린다
dp = OUTM[2]; dp.d["floors"] = [q for q in dp.d["floors"] if q["k"] != 1]; dp.d["walls"] = [q for q in dp.d["walls"] if abs(q[4]-14.6) > .1]; dp.d["shops"] = [q for q in dp.d["shops"] if q[9] != 1]; dp.d["rails"] = [q for q in dp.d["rails"] if abs(q[4]-14.6) > .1]
core = shapely.simplify(one(J.DEPT.buffer(-BAND, join_style="mitre")).buffer(-2).buffer(2), .2); dp.used["open"] = [(k, g) for k, g in dp.used["open"] if k != 1]; dp.d["props"] = [q for q in dp.d["props"] if q[0] != "door"]; g = doors(dp, 1, "dept", core, core).union(box(qw, -ow, -3.0, 9, 8.0).difference(core).buffer(.02)); dp.open(1, shapely.Point(qw+ow*3).buffer(.6)); Hd = [shapely.Polygon(np.array(q).reshape(-1, 2)) for q in next(v for v in dp.d["floors"] if v["k"] == 0)["up"]]; up2 = [shapely.Polygon(np.array(q).reshape(-1, 2)) for q in next(v for v in dp.d["floors"] if v["k"] == 2)["holes"]]
dp.floor(1, 14.6, 4.6, g, Hd[0], 3, False, True, up2[0], core); dp.d["floors"].sort(key=lambda q: q["k"])
json.dump([m.d for m in OUTM], open(OUT+"malls.json", "w"), ensure_ascii=False, separators=(",", ":"))
for m in OUTM: print(m.d["name"], {k: len(v) for k, v in m.d.items() if isinstance(v, list)})
