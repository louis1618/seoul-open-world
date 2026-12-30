"""사진과 치수로 만든 랜드마크 → assets/models/monuments.bin, assets/world/monuments.json
사용: python3 tools/19_landmarks.py [이름 …]   (이름을 주면 그것만 다시 만들고 나머지는 저장된 것을 쓴다)
모형 좌표는 월드 방향 그대로, 놓는 자리가 원점이고 그 자리의 땅이 y=0이다. 치수는 랜드마크마다 맨 위 표에 적는다(m)."""
import json, os, pickle, struct, sys, numpy as np, shapely
from multiprocessing import Pool
from meshkit import Part, shade
from monokit import *
OUT = "/home/user/seoul-open-world/assets/"; CACHE = "/home/user/geo-work/mono/"; os.makedirs(CACHE, exist_ok=True)
C = {}; T = []
def col(n, r, g, b, a=0.0, k=0): C[n] = len(T); T.append([r, g, b, a, k])   # k: mono.wesl의 재질 갈래
col("plaster", .335, .315, .280, .55, 3); col("ashlar", .405, .385, .345, .55, 1); col("rough", .385, .365, .330, .55, 2); col("spandrel", .235, .225, .205, .35, 3); col("sash", .030, .052, .046, 0, 8); col("wood", .235, .095, .035, .25); col("bronze", .200, .118, .045, 0, 16)
col("patina", .285, .425, .375, .25, 4); col("dark", .030, .032, .034, .35); col("iron", .10, .105, .11, .5); col("white", .74, .74, .72, .2); col("red", .42, .030, .020, .2); col("navy", .012, .030, .085, .3); col("roofc", .235, .235, .225, 0, 3)
col("tri", .020, .046, .044, .95, 6); col("trid", .010, .026, .025, .12, 6); col("wavegl", .010, .025, .025, 0, 7); col("wavetop", .235, .275, .300, .55, 4); col("backgl", .030, .060, .058, 0, 5); col("teal", .008, .075, .060, .4); col("lamp", 1, .93, .80, .8, 14); col("lampw", .85, .92, 1.0, .8, 14); col("banner", .80, .80, .785, .05, 15); col("ink", .012, .030, .085, .1); col("inkg", .03, .26, .07, .1)
col("granite", .470, .452, .415, .75, 17); col("gwall", .425, .408, .372, .60, 17); col("soffit", .52, .50, .46, 0, 3); col("gdark", .022, .030, .032, 0, 5); col("dome", .315, .465, .405, .22, 4); col("stair", .43, .415, .385, 0, 17); col("steel", .50, .51, .52, .8)
col("gold", .78, .49, .26, 0, 10); col("copperd", .050, .032, .028, 0, 5); col("skyg", .050, .110, .160, 0, 5); col("sign_o", .55, .30, .16, .98, 15); col("gran63", .345, .285, .245, 0, 17)
col("shaft", .72, .72, .70, .62, 15); col("deckw", .56, .565, .56, .2); col("obsg", .022, .034, .040, 0, 5); col("roofg", .070, .250, .175, .2); col("plasterw", .52, .51, .48, 0, 3); col("brickd", .235, .135, .095, 0, 1); col("pavb", .290, .225, .190, 0, 17); col("orange", .62, .155, .020, .2)
col("lotteg", .300, .345, .375, 0, 11); col("fin", .50, .52, .53, .75); col("seamg", .060, .085, .095, 0, 11); col("tradeg", .230, .300, .345, 0, 12); col("panel", .46, .47, .47, .3, 17); col("coexg", .060, .090, .100, 0, 5); col("roofm", .42, .44, .45, .5, 4); col("led", .02, .02, .02, 0, 13); col("signl", .82, .84, .85, .98, 15)
col("alu", .520, .530, .540, 0, 9); col("aluu", .500, .505, .510, .9, 9); col("grass", .075, .120, .040, 0, 19); col("concw", .40, .395, .38, 0, 3); col("pavw", .36, .355, .345, 0, 17); col("deck", .30, .20, .12, .1); col("glow0", .32, .40, .43, .0, 18); col("glow1", .36, .40, .42, .35, 18); col("glow2", .38, .40, .40, .7, 18)
col("pier", .43, .45, .475, .2); col("asph", .085, .085, .087, 0, 3); col("pierw", .52, .52, .505, 0, 3); col("redway", .27, .085, .065, 0, 3); col("yel", .70, .42, .03, .1); [col("jet%d" % i, i/12, 0, 0) for i in range(12)]; col("mist", 0, 1, 0)
col("castle", .60, .555, .480, .55, 3); col("castleb", .46, .40, .33, .45, 1); col("cone", .040, .105, .250, .35, 4); col("gildc", .62, .42, .10, .8); col("rides", .70, .70, .69, .3); col("rider", .50, .045, .035, .3); col("rockm", .245, .205, .170, 0, 2); col("domeg", .30, .34, .33, .4, 4); col("bluer", .125, .330, .470, .35, 4); col("purpr", .300, .210, .400, .35, 4); col("greenr", .110, .270, .200, .35, 4); col("coast", .200, .470, .600, .3); col("water_", .30, .52, .62, .7); col("whitep", .620, .600, .570, .60, 17); col("redgl", .160, .022, .024, 0, 5); col("tealr", .170, .330, .300, .3); col("roofl", .200, .330, .290, .3, 4); col("vault", .060, .085, .085, 0, 5); col("stoneb", .430, .365, .285, .60, 1); col("redl", .72, .035, .035, .98, 15)
col("awall", .600, .585, .555, .45, 17); col("abronze", .330, .225, .105, 0, 16); col("adome", .385, .560, .490, .16, 4)
col("weave", .640, .628, .598, .42, 3); col("weaved", .022, .022, .023, .1); col("ribw", .610, .600, .580, .45, 3); col("shell", .560, .565, .570, 0, 9); col("goldg", .390, .275, .150, 0, 10); col("mallg", .040, .062, .062, 0, 5); col("canopy", .060, .190, .150, .0, 5); col("greenst", .110, .310, .230, .5); col("stripw", .60, .595, .57, .30, 17); col("hotelg", .110, .135, .150, 0, 12)
CAT = {n: i for n, i in C.items()}; M = {}
def make(f): M[f.__name__] = f; return f
def pitched(f, L, n): return [(-L/2+L*(i+.5)/n) for i in range(n)]

@make
def cityhall():
    """서울도서관(1926년 옛 청사): 둘레는 지도의 윤곽, 처마 19.0, 가운데 덩어리 20.4, 시계탑 27.0, 첨탑 33.0. 창 간격 2.7, 창 너비 1.3 / 신청사: 106 x 50, 물결 마루 61.8, 앞으로 12.6 내민다"""
    O = np.array([4760., -4545.]); p, d = Part(), Part(); c = C
    R = np.array([(4691.5,-4537.9),(4691.3,-4557.7),(4675.2,-4557.6),(4675.7,-4530.1),(4687.8,-4516.7),(4741.9,-4516.0),(4756.0,-4531.7),(4743.8,-4541.6),(4737.1,-4533.9),(4729.1,-4533.6),(4729.0,-4539.6),(4703.5,-4539.4),(4703.5,-4533.4),(4696.2,-4533.4)])-O
    # 모서리는 둥글게 굽었다
    q = shapely.Polygon(R).buffer(-4.0, join_style="mitre").buffer(4.0, quad_segs=5); q = shapely.simplify(q, .12); P = ccw(np.array(q.exterior.coords)[:-1])
    def low(i, L): return [(a, b, .9, 3.0, .40, c["sash"]) for a, b in bays(L, 2.7, 1.25, .25)] if L > 2.2 else []
    ringwall(p, P, -3.0, 4.2, low, c["rough"], c["ashlar"])
    prism(p, q.buffer(.16, join_style="mitre"), 4.2, 4.55, c["ashlar"], c["ashlar"], c["ashlar"])
    lev = ((5.3, 8.05), (9.5, 12.25), (13.6, 16.1)); u = 0
    for i in range(len(P)):
        a, b = P[i], P[(i+1) % len(P)]; L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); S = bays(L, 2.7, 1.42, .25) if L > 2.2 else []
        punched(p, a, b, 4.55, 17.0, [(s0, s1, 4.9, 16.5, .32, None) for s0, s1 in S], c["plaster"], None, u); u += L
        for s0, s1 in S: punched(p, a+t*s0-o*.32, a+t*s1-o*.32, 4.9, 16.5, [(.08, s1-s0-.08, y0, y1, .20, c["sash"]) for y0, y1 in lev], c["spandrel"], c["ashlar"])
    prism(p, q.buffer(.10), 17.0, 17.35, c["ashlar"], c["ashlar"], c["ashlar"]); wall(p, P, 17.35, 18.7, c["plaster"]); prism(p, q.buffer(.22), 18.7, 19.1, c["ashlar"], None, c["ashlar"]); inn = q.buffer(-.55)
    lid(p, q.buffer(.22).difference(inn), 19.1, c["ashlar"]); wall(p, ccw(np.array(inn.exterior.coords)[:-1])[::-1], 18.0, 19.1, c["plaster"]); lid(p, inn, 18.0, c["roofc"])
    # 가운데 덩어리와 현관
    f = Frame(np.array([4714.7, -4516.35])-O, (54.1, .7)); hw = 9.35; W = 1.35
    B = rect(f, -hw, hw, -6, W); PB = [f(hw, W), f(-hw, W)]
    punched(p, *PB, -1.0, 8.6, [(hw-4.1, hw+4.1, -.2, 6.3, 2.2, None)]+[(hw+s*6.6+e-.36, hw+s*6.6+e+.36, 4.6, 7.4, .45, c["dark"]) for s in (-1, 1) for e in (-.62, .62)]+[(hw+s*6.6-.5, hw+s*6.6+.5, .9, 2.9, .45, c["dark"]) for s in (-1, 1)], c["rough"], c["ashlar"])
    for s in (-1, 1): e = f(s*hw, W), f(s*hw, -.2); wall(p, [e[0], e[1]] if s < 0 else [e[1], e[0]], -1, 20.4, c["ashlar"], closed=False)
    punched(p, *PB, 8.6, 20.4, [(a, b, 9.2, 17.6, .4, None) for a, b in bays(2*hw, 2.9, 1.3, 1.6)], c["ashlar"])
    for a, b in bays(2*hw, 2.9, 1.3, 1.6): punched(p, PB[0]-f.a*a-f.b*.4, PB[0]-f.a*b-f.b*.4, 9.2, 17.6, [(.08, b-a-.08, y0, y1, .2, c["sash"]) for y0, y1 in ((9.6, 11.9), (13.6, 16.9))], c["spandrel"])
    lid(p, B, 20.4, c["roofc"], True, f); wall(p, [f(-hw, -6), f(hw, -6)], 18, 20.4, c["plaster"], closed=False)
    box(p, f, 0, W-.1, 19.9, 20.75, hw+.2, .35, c["ashlar"], c["ashlar"], c["ashlar"])
    # 현관 안: 상인방 돌, 나무 문 셋
    back = f(4.1, W-2.2), f(-4.1, W-2.2); punched(p, *back, -.2, 6.3, [(.55+2.45*i, .55+2.45*i+2.2, .55, 4.1, .25, None) for i in range(3)], c["ashlar"])
    for i in range(3):
        u = 4.1-.55-2.45*i-1.1; w = W-2.45; box(d, f, u, w, .55, 4.1, 1.1, .05, c["wood"])
        for s in (-1, 1):
            for y0, y1 in ((.85, 1.7), (1.9, 3.05)): box(d, f, u+s*.55, w+.07, y0, y1, .36, .04, c["wood"] if y0 < 1 else c["gdark"])
            box(d, f, u+s*.12, w+.12, 1.45, 1.95, .025, .03, c["bronze"])
        box(d, f, u, w+.07, 3.25, 3.95, .95, .03, c["gdark"])
    for i in range(3): box(p, f, 0, W+.35+.38*(2-i)/1, -1, .18*(i+1), 5.6, .55+.38*(2-i), c["stair"], c["stair"])
    lid(p, rect(f, -4.1, 4.1, W-2.5, W), .55, c["stair"], True, f)
    # 꿈새김판 자리의 큰 글판
    box(p, f, 0, W+.18, 9.0, 17.4, 9.0, .12, c["white"], c["white"], c["white"]); quad(p, *[f(u, W+.32, y) for u, y in ((-8.9, 9.1), (8.9, 9.1), (8.9, 17.3), (-8.9, 17.3))], c["banner"], [(-8.9, 0), (8.9, 0), (8.9, 8.2), (-8.9, 8.2)], [f.b[0], 0, f.b[1]])
    letters(p, "SEOUL", f(-1.6, W+.33, 14.7), f.a, 2.5, .03, c["ink"]); letters(p, "MY SOUL", f(1.2, W+.33, 11.4), f.a, 2.5, .03, c["inkg"])
    # 시계탑
    tw = Frame(f(0, -7.4), f.a); ch = lambda h, k: shapely.Polygon(tw.ring([(-h+k, h), (-h, h-k), (-h, -h+k), (-h+k, -h), (h-k, -h), (h, -h+k), (h, h-k), (h-k, h)]))
    prism(p, ch(6.4, .8), 18.0, 22.6, c["plaster"], c["ashlar"]); prism(p, ch(6.65, .9), 22.6, 23.0, c["ashlar"], c["ashlar"], c["ashlar"]); Q = ccw(np.array(ch(5.5, 1.1).exterior.coords)[:-1])
    ringwall(p, Q, 23.0, 27.4, lambda i, L: [(a, b, 24.0, 26.2, .35, c["sash"]) for a, b in bays(L, 1.15, .62, 1.6)] if L > 5 else [], c["plaster"]); prism(p, ch(5.85, 1.2), 27.4, 27.85, c["ashlar"], c["ashlar"], c["ashlar"])
    r0, r1 = np.array(ch(5.6, 1.1).exterior.coords), np.array(ch(1.3, .4).exterior.coords)
    for i in range(8): a, b, e, g = r0[i], r0[i+1], r1[i+1], r1[i]; L = np.hypot(*(b-a)); l = np.hypot(*(e-g)); m = (a+b)/2-tw.c; quad(p, [a[0], 27.85, a[1]], [b[0], 27.85, b[1]], [e[0], 30.3, e[1]], [g[0], 30.3, g[1]], c["patina"], [(-L/2, 0), (L/2, 0), (l/2, 4.6), (-l/2, 4.6)], [m[0], 3, m[1]])
    prism(p, ch(1.25, .4), 30.3, 31.3, c["iron"], c["iron"]); lathe(p, tw.c, [(1.45, 31.3), (1.2, 31.6), (.5, 32.0), (.42, 32.6), (.10, 33.2), (.06, 35.0), (0, 35.05)], c["iron"], 12)
    k = f(0, -.98+.9); K = lambda r, w, m, n=36: [quad(p, *[f(rr*np.sin(t), w, 21.55+rr*np.cos(t)) for rr, t in ((r[0], a), (r[0], b), (r[1], b), (r[1], a))], m(i), [(0, 0)]*4, [f.b[0], 0, f.b[1]]) for i, (a, b) in enumerate(zip(np.linspace(0, 2*np.pi, n+1)[:-1], np.linspace(0, 2*np.pi, n+1)[1:]))]
    box(p, f, 0, .2, 20.4, 23.2, 1.9, .5, c["plaster"], c["ashlar"]); wq = .74; K((0, 1.12), wq, lambda i: c["navy"]); K((1.12, 1.5), wq+.03, lambda i: c["red"] if i % 3 else c["white"]); K((1.5, 1.62), wq+.05, lambda i: c["ashlar"])
    for t, l, w in ((-1.0, .62, .07), (.9, .95, .045)):
        s_, k_ = np.sin(t), np.cos(t); quad(d, *[f(s_*a+k_*b, wq+.06, 21.55+k_*a-s_*b) for a, b in ((-.15, -w), (-.15, w), (l, w), (l, -w))], c["white"], [(0, 0)]*4, [f.b[0], 0, f.b[1]])
    # 신청사
    x0, x1, zf = 4711-O[0], 4817-O[0], -4548-O[1]
    from scipy.interpolate import PchipInterpolator, CubicSpline
    sec = np.array([(0,-3),(0,0),(1.0,5),(1.4,10),(.8,16),(-.8,22),(-2.2,27),(-2.6,31),(-1.6,36),(1.2,41),(5.0,46),(8.8,50.5),(11.6,54),(12.6,57),(11.8,59.4),(9.2,61),(5.5,61.8),(-3,62.2),(-16,61.3),(-32,58.4),(-44,55),(-50,52.4)]); s = np.r_[0, np.cumsum(np.hypot(*np.diff(sec, axis=0).T))]
    X = PchipInterpolator(s, sec[:, 0]); Y = PchipInterpolator(s, sec[:, 1]); nu, nv = 60, 96; vv = np.linspace(0, s[-1], nv+1); cx = 4786-O[0]
    def surf_(u, v):
        x = x0+(x1-x0)*u; o, y = X(v), Y(v); g = np.exp(-((x-cx)/21)**2)*np.exp(-((y-12)/13)**2)*(v < 60); o = o+4.6*g; fl = np.clip((y-26)/34, 0, 1)**1.4*(v < 75)+np.clip((y-26)/34, 0, 1)**1.4*(v >= 75)
        return np.stack([x+fl*(np.clip((u-.5)*2, 0, 1)**3*5.5-np.clip((.5-u)*2, 0, 1)**3*2.0), y, zf+o], -1)
    U, V = np.meshgrid(np.linspace(0, 1, nu+1), vv); G = surf_(U, V); Xm = U*(x1-x0); cy, cxm = (G[1:, 1:, 1]+G[:-1, :-1, 1])/2, (G[1:, 1:, 0]+G[:-1, :-1, 0])/2; vm = (V[1:, 1:]+V[:-1, :-1])/2
    e = ((cxm-cx)/33)**2+((cy-11)/19.5)**2; sv = [s[11]-1.0, s[15]+.8]; Z = dict(tri=(e < 1) & (vm < sv[0]), trid=(e >= 1) & (vm < sv[0]), wavegl=(vm >= sv[0]) & (vm < sv[1]), wavetop=vm >= sv[1])
    lat = np.stack([Xm/3.3-V/2.9*.5, V/2.9], -1); flat_ = np.stack([Xm, V], -1); N0 = np.zeros_like(G); N0[..., 2] = 1; N0[..., 1] = .3
    for n_, k_ in Z.items(): p.grid(G, c[n_], uv=lat if n_[:3] == "tri" else flat_, smooth=45, keep=k_)
    for k_ in range(-4, 0): tt = p.t[k_]; f_ = np.cross(tt[:, 1]-tt[:, 0], tt[:, 2]-tt[:, 0]); good = f_ @ [0, .8, .6]; p.t[k_], p.uv[k_] = (tt, p.uv[k_]) if good.sum() > 0 else (tt[:, ::-1], p.uv[k_][:, ::-1])
    zb = zf-50.0
    for u, sg in ((0., -1), (1., 1)):
        E = surf_(np.full(nv+1, u), vv); poly = np.c_[E[:, 2], E[:, 1]]; poly = np.vstack([poly, [[zb, 52.4], [zb, -3]]]); g = shapely.Polygon(poly).buffer(0); Tz = np.array([np.array(t.exterior.coords)[:3] for t in shapely.get_parts(shapely.constrained_delaunay_triangles(g))])
        yy = Tz[..., 1]; xx = np.interp(yy, [0, 26, 60], [E[0, 0], E[0, 0], E[0, 0]+(0 if sg < 0 else 0)]); xe = (x0 if sg < 0 else x1)+np.clip((yy-26)/34, 0, 1)**1.4*(5.5 if sg > 0 else -2.0); W3 = np.stack([xe, yy, Tz[..., 0]], -1); n = np.cross(W3[:, 1]-W3[:, 0], W3[:, 2]-W3[:, 0])[:, 0]*sg < 0; W3[n] = W3[n][:, ::-1]; uvz = np.stack([W3[..., 2]/3.3-W3[..., 1]/2.9*.5, W3[..., 1]/2.9], -1); p.tris(W3, c["trid"], uvz, 10)
        tube(p, E[2:70, :], .28, c["wavetop"], 6)
    wall(p, [(x1, zb), (x0, zb)], -3, 52.4, c["backgl"], closed=False)
    for a, b in ((4722, 4748), (4754, 4781), (4787, 4813)):
        fr = Frame((0, 0)); box(p, fr, (a+b)/2-O[0], zf-9, 61.0, 64.6, (b-a)/2-1.0, 4.0, c["iron"], c["iron"]); box(p, fr, (a+b)/2-O[0], zf-8.6, 64.6, 65.1, (b-a)/2, 5.2, c["dark"], c["dark"], c["dark"])
        for x in np.arange(a+1.5, b-1, .9): box(d, fr, x-O[0], zf-4.9, 61.2, 64.6, .06, .18, c["steel"])
    # 정문: 짙은 초록 유리 상자
    fr = Frame(np.array([4776., -4548.])-O); ze = 7.4; prism(p, rect(fr, -7.5, 7.5, -3, ze), 0, 4.9, c["teal"], c["teal"]); box(p, fr, 0, ze+.6, 4.6, 5.1, 8.2, 1.4, c["teal"], c["teal"], c["teal"]); letters(p, "서울특별시청", fr(0, ze+2.02, 4.85) if False else fr(0, ze+.02, 4.0), fr.a, .72, .04, c["white"])
    quad(p, *[fr(u, ze+.03, y) for u, y in ((-6.6, .1), (6.6, .1), (6.6, 3.2), (-6.6, 3.2))], c["backgl"], [(-6.6, 0), (6.6, 0), (6.6, 3.1), (-6.6, 3.1)], [0, 0, 1])
    for x in np.linspace(-6.6, 6.6, 9): box(d, fr, x, ze+.08, 0, 3.3, .05, .06, c["steel"])
    lib = [tuple(x+O) for x in P]; new = [(4711, -4598), (4817, -4598), (4817, -4545), (4711, -4545)]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[(lib, -3, 19.1), ([tuple(x+O) for x in np.array(ch(6.4, .8).exterior.coords)[:-1]], 18, 34), (new, -3, 45), ([(4709, -4598), (4822, -4598), (4822, -4536), (4709, -4536)], 45, 63)], gone=[(4764, -4573), (4763, -4576), (4713, -4530), (4757, -4631)][:3])

@make
def assembly():
    """국회의사당: 지붕 122 x 81, 기둥 24개(높이 32.5, 여덟모), 벽 104 x 63, 창 여섯 층, 지붕 두께 5, 북통 지름 54, 돔 지름 50 높이 15"""
    O = np.array([-910.64, -704.74]); f = Frame((0, 0), (.788, -.616)); p, d = Part(), Part(); c = C; hx, hz, bx, bz = 61., 40.5, 51., 31.0; yf, yc, yr = 3.2, 32.5, 37.4
    # 기단과 계단
    prism(p, rect(f, -hx-1.5, hx+1.5, -hz-1.5, hz+1.5), -6, 1.6, c["stair"], c["stair"], None, f); prism(p, rect(f, -hx+2, hx-2, -hz+2, hz-2), 1.6, yf, c["stair"], c["stair"], None, f)
    for sg in (1, -1):
        g = Frame((0, 0), f.a*sg)
        for i in range(18): box(p, g, 0, hz-2+.38*(17-i)/2+.1, -3, yf-.178*(17-i)-.0, 17.5, .38*(17-i)/2+.3, c["stair"], c["stair"])
        for s in (-1, 1): box(p, g, s*20.2, hz+2.6, -4, yf+1.0, 2.6, 5.2, c["awall"], c["stair"]); box(p, g, s*20.2, hz+2.6, yf+1.0, yf+1.5, 2.9, 5.5, c["awall"], c["awall"], c["awall"])
    # 벽: 한 칸 3.4, 두 짝 창 2.1 x 2.5, 층 높이 4.75
    lev = [yf+1.5+4.75*i for i in range(6)]
    def win(L, w0=None):
        H = [(a, b, y, y+2.5, .55, c["sash"]) for a, b in bays(L, 3.35, 2.1, 1.6) for y in lev]
        return [h for h in H if w0 is None or not (w0[0] < (h[0]+h[1])/2 < w0[1])]
    cor = [f(-bx, bz), f(bx, bz), f(bx, -bz), f(-bx, -bz)]; P = ccw(np.array(cor)); u = 0
    for i in range(4):
        a, b = P[i], P[(i+1) % 4]; L = np.hypot(*(b-a)); front = L > 80; mid = (L/2-7.4, L/2+7.4) if front else None
        H = win(L, (mid[0]-.4, mid[1]+.4) if mid else None)+([(mid[0], mid[1], yf, yf+8.4, 3.0, c["gdark"]), (mid[0], mid[1], yf+9.6, yc-1.2, .9, c["abronze"])] if front else []); punched(p, a, b, -2, yc, H, c["awall"], c["ashlar"], u); u += L
        t = (b-a)/L; o = np.array([t[1], -t[0]])
        if front:   # 청동 창살과 유리문의 살
            for x in np.arange(mid[0]+.6, mid[1], 1.02): q = a+t*x-o*.55; box(d, Frame(q, t), 0, 0, yf+9.6, yc-1.2, .10, .30, c["abronze"])
            for y in np.arange(yf+10.6, yc-1.4, 1.02): q = a+t*(mid[0]+mid[1])/2-o*.62; box(d, Frame(q, t), 0, 0, y, y+.16, (mid[1]-mid[0])/2, .22, c["abronze"], c["abronze"], c["abronze"])
            for x in np.linspace(mid[0], mid[1], 10): q = a+t*x-o*2.9; box(p, Frame(q, t), 0, 0, yf, yf+8.4, .12, .2, c["abronze"])
            q = a+t*L/2-o*2.8; box(p, Frame(q, t), 0, 0, yf+3.2, yf+3.6, 7.4, .3, c["abronze"], c["abronze"], c["abronze"])
        for x0, x1, y0, y1, dep, *_ in H:   # 창마다 가운데 세로 살과 위쪽 가로 살
            if x1-x0 > 3: continue
            q = a+t*(x0+x1)/2-o*(dep-.05); box(d, Frame(q, t), 0, 0, y0, y1, .045, .06, c["pier"]); box(d, Frame(q, t), 0, 0, y0+1.72, y0+1.80, (x1-x0)/2, .05, c["pier"], c["pier"], c["pier"])
    # 지붕판: 밑은 우물반자, 옆은 위로 벌어진 두 단
    lid(p, rect(f, -hx+1.6, hx-1.6, -hz+1.6, hz-1.6), yc+1.3, c["soffit"], False, f); E = lambda k: np.array(ccw(np.array(rect(f, -hx+k, hx-k, -hz+k, hz-k).exterior.coords)[:-1]))
    for (k0, y0), (k1, y1) in (((1.6, yc), (1.6, yc+.7)), ((1.6, yc+.7), (.25, yc+2.0)), ((.25, yc+2.0), (0, yr)), ((0, yr), (.9, yr)), ((.9, yr), (.9, yr-1.1)), ((2.7, yc), (1.6, yc)), ((2.7, yc+1.3), (2.7, yc))):
        A, B = E(k0), E(k1); s = 0
        for i in range(4):
            a, b, e, g = A[i], A[(i+1) % 4], B[(i+1) % 4], B[i]; L = np.hypot(*(b-a)); m = (a+b)/2; m = m/np.hypot(*m); dy, dk = y1-y0, k0-k1; out = [m[0]*dy, -dk, m[1]*dy]; quad(p, [a[0], y0, a[1]], [b[0], y0, b[1]], [e[0], y1, e[1]], [g[0], y1, g[1]], c["awall"], [(s, y0-dk), (s+L, y0-dk), (s+L, y1), (s, y1)], out); s += L
    lid(p, rect(f, -hx+.9, hx-.9, -hz+.9, hz-.9), yr-1.1, c["roofc"], True, f)
    for x in np.arange(-hx+6.3, hx-4, 4.05):
        for s in (-1, 1): box(d, f, x, s*(bz+hz-2.4)/2, yc+.25, yc+1.35, .28, (hz-2.4-bz)/2, c["soffit"], c["soffit"], c["soffit"])
    for z in np.arange(-hz+6.3, hz-4, 4.05):
        for s in (-1, 1): box(d, f, s*(bx+hx-2.4)/2, z, yc+.25, yc+1.35, (hx-2.4-bx)/2, .28, c["soffit"], c["soffit"], c["soffit"])
    for x in np.arange(-hx+4.3, hx-4, 4.05):
        for s in (-1, 1): box(d, f, x, s*(hz-2.9), yc+1.15, yc+1.32, .35, .35, c["lamp"], c["lamp"], c["lamp"])
    # 기둥: 여덟모, 위로 갈수록 가늘다
    cx, cz = hx-4.6, hz-4.6; pos = [(x, s*cz) for x in np.linspace(-cx, cx, 8) for s in (-1, 1)]+[(s*cx, z) for z in np.linspace(-cz, cz, 6)[1:-1] for s in (-1, 1)]
    for x, z in pos:
        oc = lambda r: np.array([f(x+r*np.cos(t), z+r*np.sin(t)) for t in np.arange(8)*np.pi/4+np.pi/8]); a, b = oc(1.85), oc(1.42); L = 0
        for i in range(8): j = (i+1) % 8; m = (a[i]+a[j])/2-f(x, z); w = np.hypot(*(a[i]-a[j])); v = np.hypot(*(b[i]-b[j])); quad(p, [a[i][0], yf-1.7, a[i][1]], [a[j][0], yf-1.7, a[j][1]], [b[j][0], yc+.4, b[j][1]], [b[i][0], yc+.4, b[i][1]], c["awall"], [(-w/2+.75+i*1.5, 0), (w/2+.75+i*1.5, 0), (v/2+.75+i*1.5, yc-1.5), (-v/2+.75+i*1.5, yc-1.5)], [m[0], 0, m[1]])
    # 북통과 돔: 살 32개
    lathe(p, (0, 0), [(28.2, yr-1.1), (28.2, yr+.6), (27.2, yr+.6), (27.2, yr+4.2), (28.0, yr+4.4), (28.0, yr+5.2), (25.8, yr+5.4)], c["awall"], 96, 20); R = 25.2; h = 14.8; rr = (R*R+h*h)/(2*h); y0 = yr+5.3
    prof = [(rr*np.sin(t), y0+h-rr+rr*np.cos(t)) for t in np.linspace(np.arcsin(R/rr), 0.012, 22)]; lathe(p, (0, 0), prof, c["adome"], 96, 30)
    for i in range(48): t = i*np.pi/24; e = np.array([np.cos(t), np.sin(t)]); box(d, Frame(e*27.3, (-e[1], e[0])), 0, 0, yr+1.7, yr+3.2, .62, .12, c["dark"])
    for i in range(32):
        t = i*np.pi/16; tube(p, [[r*np.cos(t), y+.06, r*np.sin(t)] for r, y in prof[::3]], .17, c["adome"], 5)
    lathe(p, (0, 0), [(1.6, y0+h-.3), (1.6, y0+h+.5), (.7, y0+h+.9), (.05, y0+h+1.2)], c["patina"], 16)
    ring = lambda a, b: [tuple(q+O) for q in [f(-a, b), f(a, b), f(a, -b), f(-a, -b)]]; circ = [tuple(O+27*np.array([np.cos(t), np.sin(t)])) for t in np.arange(16)*np.pi/8]
    return dict(at=O, parts={"": p, "_d": d}, id=2, y=18.0, blocks=[(ring(hx+1.5, hz+1.5), -6, 1.6), (ring(hx-2, hz-2), -6, yf), (ring(bx, bz), 0, yc), (ring(hx, hz), yc, yr), (circ, yr, yr+18)], gone=[])

def land(x, z, H=[]):
    if not H:
        import zlib; from common import X0, Z0, CELL
        m = json.load(open(OUT+"world/world.json")); H += [np.cumsum(np.frombuffer(zlib.decompress(open(OUT+"world/terrain.bin", "rb").read()), "<i2").reshape(-1, m["nx"]).astype(float), 1)/32, X0, Z0, CELL]
    u, v = (x-H[1])/H[3], (z-H[2])/H[3]; i, j = int(u), int(v); a, b = u-i, v-j; h = H[0]; return (h[j, i]*(1-a)+h[j, i+1]*a)*(1-b)+(h[j+1, i]*(1-a)+h[j+1, i+1]*a)*b
def outline(name, la, lo, table="building"):
    import duckdb; from common import ll
    for n, g in duckdb.connect().sql(f"select names.primary, geometry from '/home/user/geo-raw/{table}.parquet' where bbox.xmin<{lo+.004} and bbox.xmax>{lo-.004} and bbox.ymin<{la+.003} and bbox.ymax>{la-.003}").fetchall():
        if n == name: return shapely.transform(shapely.from_wkb(bytes(g)), lambda p: np.stack(ll(p[:, 0], p[:, 1]), 1))
def loft(p, rings, m, u=None, smooth=30, closed=True, out=None):
    """높이마다의 윤곽 [(y, (n,2))]을 이어 세운 면. 재질은 층(줄)마다 다르게 줄 수 있다"""
    Y = np.array([y for y, _ in rings]); Q = np.array([r for _, r in rings], float); Q = np.concatenate([Q, Q[:, :1]], 1) if closed else Q; n = Q.shape[1]
    U = np.r_[0, np.cumsum(np.hypot(*np.diff(Q[0], axis=0).T))] if u is None else np.asarray(u, float); P = np.stack([Q[..., 0], np.broadcast_to(Y[:, None], Q.shape[:2]), Q[..., 1]], -1); UV = np.stack([np.broadcast_to(U, Q.shape[:2]), np.broadcast_to(Y[:, None], Q.shape[:2])], -1)
    c = Q[0].mean(0) if out is None else None
    ms = [m]*(len(Y)-1) if np.isscalar(m) else m
    for mm in sorted(set(ms)):
        k = np.array([x == mm for x in ms])[:, None]&np.ones((1, n-1), bool); p.grid(P, mm, uv=UV, smooth=smooth, keep=k); t = p.t[-1]; g = np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0]); ctr = t.mean(1)
        o = ctr[:, [0, 2]]-c if out is None else np.broadcast_to(np.asarray(out, float), (len(t), 2))
        if (g[:, 0]*o[:, 0]+g[:, 2]*o[:, 1]).sum() < 0: p.t[-1] = t[:, ::-1]; p.uv[-1] = p.uv[-1][:, ::-1]
def loft_box(p, f, s0, s1, w, hw, y0, y1, m, n=40):
    """길을 따라 높이가 바뀌는 긴 상자"""
    s = np.linspace(s0, s1, n); a, b = np.array([y0(x) for x in s]), np.array([y1(x) for x in s]); w = np.array([w(x) for x in s]) if callable(w) else np.full(n, float(w)); C4_ = [(w-hw, a), (w-hw, b), (w+hw, b), (w+hw, a)]
    for k in range(4):
        (w0, h0), (w1, h1) = C4_[k], C4_[(k+1) % 4]; o = [-f.b, None, f.b, None][k]; o = [0, 1 if k == 1 else -1, 0] if o is None else [o[0], 0, o[1]]
        grid(p, np.array([f(s, w0, h0), f(s, w1, h1)]), np.array([np.stack([s, h0 if k % 2 == 0 else w0], -1), np.stack([s, h1 if k % 2 == 0 else w1], -1)]), m, o, 30)
def lattice(p, c, w, ys, r, mats, legs=4):
    """네 다리 철탑: 높이 ys에서 반폭 w(y), 칸마다 X자 버팀"""
    A = [np.array([sx, sz]) for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]; v = lambda k, y: [c[0]+A[k][0]*w(y), y, c[1]+A[k][1]*w(y)]
    for i, (a, b) in enumerate(zip(ys[:-1], ys[1:])):
        m = mats(i, (a+b)/2); R = r*(.45+.55*min(w(a)/6, 1))
        for k in range(4):
            j = (k+1) % 4; p.tube([v(k, a), v(k, b)], R, m, 5); p.tube([v(k, a), v(j, b)], R*.55, m, 4); p.tube([v(j, a), v(k, b)], R*.55, m, 4); p.tube([v(k, b), v(j, b)], R*.6, m, 4)

@make
def gold63():
    """63빌딩: 높이 249.6, 넓은 면 57(위)~62(아래), 좁은 면 31(위)~42(아래). 좁은 면 가운데 7.2 폭의 짙은 홈, 기계층 짙은 띠 두 겹이 높이 31 %와 62 %, 꼭대기 아래 푸른 유리 한 층"""
    O = np.array([1392.41, 627.12]); p, d = Part(), Part(); c = C; f = Frame((0, 0), (-.785, .619)); H = 249.6
    ez = lambda y: 15.6+5.6*max(1-y/175, 0)**1.7; ex = lambda y: 28.6+2.4*max(1-y/175, 0)**1.7; cw = 3.6; Y = sorted(set([14, 226, 230, H]+list(np.arange(20, 180, 10))+[180, 200, 215]))
    ms = [c["skyg"] if a == 226 else c["gold"] for a in Y[:-1]]
    for s in (1, -1):
        K9 = np.linspace(-1, 1, 9); loft(p, [(y, f(K9*ex(y), np.full(9, s*ez(y)))) for y in Y], ms, K9*ex(20), 20, False, f.b*s)
        for q in (1, -1):
            loft(p, [(y, f(np.array([s*ex(y)]*2), np.array([q*cw, q*ez(y)]))) for y in Y], ms, [0, ez(20)-cw], 20, False, f.a*s)
            loft(p, [(y, f(np.array([s*ex(y), s*(ex(y)-2.0)]), np.array([q*cw]*2))) for y in Y], c["copperd"], [0, 2], 20, False, -f.b*q)
            for y in (.31*H, .31*H+7, .62*H, .62*H+7): w = (ez(y)-cw)/2; box(p, f, s*(ex(y)-.35), q*(cw+w), y, y+3.4, .5, w+.12, c["copperd"], c["copperd"], c["copperd"])
        loft(p, [(y, f(np.array([s*(ex(y)-2.0)]*2), np.array([-cw, cw]))) for y in Y], c["copperd"], [-cw, cw], 20, False, f.a*s); loft(p, [(y, f(np.array([s*(ex(y)-1.35)]*2), np.array([-1.25, 1.25]))) for y in Y], c["gold"], [-1.25, 1.25], 20, False, f.a*s)
        for q in (1, -1): loft(p, [(y, f(np.array([s*(ex(y)-1.35), s*(ex(y)-2.0)]), np.array([q*1.25]*2))) for y in Y], c["copperd"], [0, .65], 20, False, f.b*q)
        # 꼭대기의 긴 홈과 글자
        box(p, f, 0, s*15.62, 235.6, 237.6, 24.0, .12, c["dark"], c["dark"], c["dark"]); g = Frame((0, 0), f.a*s); letters(p, "Hanwha", g(2, 15.75, 242.2), g.a, 6.0, .25, c["sign_o"])
    pl = shapely.Polygon(f.ring([(-28.6, -15.6), (28.6, -15.6), (28.6, 15.6), (-28.6, 15.6)])); lid(p, pl, H-.2, c["roofc"], True, f); 
    for a, b in ((-28.6, 28.6),): prism(p, pl.difference(pl.buffer(-.4)), H-.2, H+.9, c["copperd"], c["copperd"])
    for u, w, a, b, h in ((-14, 2, 7, 6, 4.2), (2, -3, 6, 7, 5.0), (15, 3, 5, 5, 3.4), (22, -8, 3, 3, 2.2)): box(p, f, u, w, H-.2, H+h, a, b, c["white"], c["roofc"])
    for i in range(9): box(d, f, -22+5*i, 12, H, H+1.6, 1.6, 1.0, c["steel"], c["steel"])
    m = f(19, 1); seg = [(H+3, 9.5, 1.15), (H+12.5, 6, .85), (H+18.5, 5, .55), (H+23.5, 5, .28)]
    for i, (y, h, r) in enumerate(seg):
        for j in range(2): lathe(p, m, [(r, y+h*j/2), (r, y+h*(j+1)/2), (0, y+h*(j+1)/2)], c["red"] if j == 0 else c["white"], 10)
        for k in range(3): lathe(d, m, [(r+.1, y+h*(k+.4)/3), (r+.5, y+h*(k+.4)/3), (r+.5, y+h*(k+.4)/3+.12), (r+.1, y+h*(k+.4)/3+.12)], c["iron"], 10)
    # 저층부: 화강석 기단과 유리 로비
    b0 = rect(f, -36, 36, -25, 25); prism(p, b0, -5, .5, c["stair"], c["stair"], None, f); q = rect(f, -31.5, 31.5, -21.8, 21.8); prism(p, q, .5, 9.5, c["gold"], None); prism(p, q.buffer(1.2, join_style="mitre"), 9.5, 11.0, c["gran63"], c["roofc"], c["soffit"], f); prism(p, rect(f, -30.9, 30.9, -20.9, 20.9), 11.0, 14.2, c["copperd"], c["roofc"], None, f)
    for s in (1, -1):
        g = Frame((0, 0), f.a*s); box(p, g, 0, 25.4, 5.2, 6.1, 11, 4.2, c["copperd"], c["copperd"], c["soffit"])
        for x in (-10, -3.4, 3.4, 10): lathe(p, g(x, 28.8), [(.34, .4), (.34, 5.2)], c["steel"], 14)
        for i in range(3): box(p, g, 0, 25+.4*(3-i), -4, .17*i+.16, 13, .4*(3-i)+.4, c["stair"], c["stair"])
        for x in np.linspace(-9, 9, 10): box(d, g, x, 21.95, .5, 4.6, .06, .12, c["steel"])
    R = lambda x, z: [tuple(q+O) for q in f(np.array([-x, x, x, -x]), np.array([z, z, -z, -z]))]
    return dict(at=O, parts={"": p, "_d": d}, id=1, y=12.85, blocks=[(R(36, 25), -5, .5), (R(32.7, 23), .5, 11), (R(30.4, 20), 11, 60), (R(28.6, 15.6), 60, H+4)], gone=[])

@make
def ntower():
    """N서울타워: 전체 236.7(탑신 135.7 + 안테나 101), 기둥 지름 8.3, 전망대 지름 23, 아래 둥근 건물 지름 27"""
    O = np.array([5630.61, -2862.06]); p, d = Part(), Part(); c = C; o = (0, 0)
    lathe(p, o, [(6.6, -4), (6.4, 0), (5.3, 6), (4.5, 14), (4.15, 28), (4.15, 90), (4.5, 95), (5.8, 99), (8.2, 102.2), (10.4, 104.3), (11.0, 105.6)], c["shaft"], 48, 40)
    for i in range(24): t = i*np.pi/12; tube(d, [[5.6*np.cos(t), 21, 5.6*np.sin(t)], [6.4*np.cos(t), 22.5, 6.4*np.sin(t)], [6.4*np.cos(t), 27, 6.4*np.sin(t)], [5.6*np.cos(t), 28.4, 5.6*np.sin(t)]], .09, c["white"], 4)
    for y, r in ((21, 5.7), (22.5, 6.5), (24.7, 6.5), (27, 6.5), (28.4, 5.7)): lathe(p, o, [(r-.35, y-.14), (r, y-.14), (r, y+.14), (r-.35, y+.14)], c["white"], 40, 10)
    # 전망대: 난간 고리가 겹겹이 두른 네 층, 그 위의 유리 한 층과 초록 지붕
    for k in range(4):
        y = 105.6+3.9*k; r = [11.0, 11.6, 11.6, 11.2][k]; lathe(p, o, [(9.0, y), (r, y), (r+.15, y+.1), (r+.15, y+.75), (r, y+.85), (9.6, y+.85)], c["deckw"], 72, 25); lathe(p, o, [(9.8, y+.85), (9.8, y+3.9)], c["obsg"], 72, 40, umul=9.8)
        for h in (1.35, 1.8, 2.25): lathe(p, o, [(r-.05, y+h), (r+.05, y+h), (r+.05, y+h+.09), (r-.05, y+h+.09)], c["steel"], 72, 10)
        for i in range(48): t = i*np.pi/24; box(d, Frame((r*np.cos(t), r*np.sin(t)), (-np.sin(t), np.cos(t))), 0, 0, y+.8, y+3.9 if i % 4 == 0 else y+2.35, .06, .07, c["deckw"])
    lathe(p, o, [(9.4, 121.2), (11.3, 121.2), (11.4, 121.4), (11.4, 122.0), (10.7, 122.2)], c["deckw"], 72, 25); lathe(p, o, [(10.6, 122.2), (10.9, 125.6)], c["obsg"], 72, 40, umul=10.8); lathe(p, o, [(10.9, 125.6), (11.5, 125.6), (11.5, 126.2), (7.4, 128.4)], c["roofg"], 72, 25)
    lathe(p, o, [(7.4, 128.4), (7.4, 129.0), (6.2, 129.0), (6.2, 132.0), (6.8, 132.2), (6.8, 132.8), (4.0, 133.2), (3.4, 135.7), (2.4, 135.9)], c["deckw"], 48, 25)
    for i in range(10): t = i*np.pi/5+.2; lathe(d, (7.0*np.cos(t), 7.0*np.sin(t)), [(.75, 129.3), (.75, 131.3), (0, 131.6)], c["white"], 10)
    # 안테나: 붉은색과 흰색이 번갈고 잔가지 단이 붙었다
    seg = [(135.9, 150, 2.1, "red"), (150, 162, 1.75, "white"), (162, 171, 1.55, "red"), (171, 184, 1.3, "white"), (184, 194, 1.1, "red"), (194, 206, .8, "white"), (206, 217, .6, "red"), (217, 226, .4, "white"), (226, 236.7, .22, "red")]
    for a, b, r, m in seg:
        lathe(p, o, [(r*.62, a), (r*.62, b)], c[m], 14, 40); lathe(p, o, [(r*1.25, b-.25), (r*1.25, b), (0, b)], c["white"], 14, 10)
        for i in range(8):
            t = i*np.pi/4; e = np.array([np.cos(t), np.sin(t)]); box(p, Frame(e*r, (-e[1], e[0])), 0, 0, a+.3, b-.5, r*.17, r*.08, c[m], c[m], c[m])
        for y in np.arange(a+1.2, b-.6, 2.4): lathe(d, o, [(r*1.02, y), (r*1.16, y), (r*1.16, y+.18), (r*1.02, y+.18)], c[m], 14, 10)
    # 아래 둥근 건물
    lathe(p, o, [(13.4, -4), (13.4, .3), (12.6, .3)], c["stair"], 64, 10); lathe(p, o, [(12.6, .3), (12.6, 4.2)], c["obsg"], 64, 40, umul=12.6); lathe(p, o, [(12.6, 4.2), (13.6, 4.2), (13.6, 5.0), (12.8, 5.0)], c["deckw"], 64, 15); lathe(p, o, [(12.8, 5.0), (12.8, 8.4)], c["obsg"], 64, 40, umul=12.8); lathe(p, o, [(12.8, 8.4), (13.7, 8.4), (13.7, 9.0), (6.4, 10.6), (5.0, 10.7)], c["roofg"], 64, 15)
    for i in range(32): t = i*np.pi/16; box(d, Frame((12.75*np.cos(t), 12.75*np.sin(t)), (-np.sin(t), np.cos(t))), 0, 0, .3, 8.4, .07, .10, c["deckw"])
    g = outline("남산서울타워", 37.5512, 126.9882); g = shapely.transform(g, lambda q: q-O); h = shapely.Point(0, 0).buffer(11); prism(p, g.difference(h), -7, .35, c["brickd"], c["pavb"]); e = shapely.simplify(g, .5)
    for a, b in zip(np.array(e.exterior.coords)[:-1], np.array(e.exterior.coords)[1:]):
        L = np.hypot(*(b-a)); 
        if L < 1: continue
        fr = Frame((a+b)/2, (b-a)/L); box(p, fr, 0, 0, 1.30, 1.40, L/2, .05, c["steel"], c["steel"], c["steel"]); box(p, fr, 0, 0, .35, .60, L/2, .12, c["stair"], c["stair"])
        for x in np.arange(-L/2, L/2, 1.6): box(d, fr, x, 0, .35, 1.35, .03, .03, c["steel"])
    # 탑에서 팔각정으로 오르는 계단 광장: 넓은 화강석 단과 갈색 난간
    a = np.array([-.752, -.659]); fr = Frame((0, 0), (-a[1], a[0])); top = -9.0
    for i in range(16):
        s = 17.5+2.9*i; q = np.array([a*(s+u)+np.array([-a[1], a[0]])*v for u in (0, 1.5, 3.0) for v in (-11, -5, 0, 5, 11)]); y = max(max(land(*(O+k)) for k in q)-258.92+.12, top); top = y
        P = shapely.Polygon([a*(s+u)+np.array([-a[1], a[0]])*v for u, v in ((0, -11.5), (3.0, -11.5), (3.0, 11.5), (0, 11.5))]); prism(p, P.difference(g), y-5, y, c["stair"], c["pavb"] if i % 4 == 3 else c["stair"])
        for v in (-11.4, 11.4, -3.6, 3.6):
            m = a*(s+1.5)+np.array([-a[1], a[0]])*v; F = Frame(m, a); box(p, F, 0, 0, y+.92, y+.98, 1.5, .03, c["steel"], c["steel"], c["steel"]); box(p, F, 0, 0, y+.50, y+.53, 1.5, .015, c["steel"], c["steel"], c["steel"]); [box(d, F, x, 0, y, y+.95, .022, .022, c["steel"]) for x in (-1.4, 0)]
    K = lambda r: [tuple(O+r*np.array([np.cos(t), np.sin(t)])) for t in np.arange(16)*np.pi/8]
    return dict(at=O, parts={"": p, "_d": d}, id=6, y=258.92, blocks=[(K(13.4), -4, 9.5), (K(5.2), 0, 101), (K(11.8), 101, 128), (K(4), 128, 150), (K(1.8), 150, 236)]+[([tuple(q+O) for q in np.array(e.exterior.coords)[:-1]], -7, .35)], gone=[])

@make
def mast():
    """남산 송신탑: 높이 약 100, 주황과 흰 철골 네 다리, 아래 초록 지붕 두 층 건물 22 x 23"""
    O = np.array([5562.8, -2849.4]); p, d = Part(), Part(); c = C; f = Frame((0, 0)); w = lambda y: float(np.interp(y, [0, 8, 22, 40, 62, 84, 100], [8.4, 6.9, 4.3, 2.6, 1.5, .8, .35]))
    ringwall(p, f.ring([(-10.5, -11.3), (10.5, -11.3), (10.5, 11.3), (-10.5, 11.3)]), -4, 7.2, lambda i, L: [(a, b, y, y+1.7, .2, c["sash"]) for a, b in bays(L, 3.3, 1.9, .8) for y in (1.0, 4.4)], c["plasterw"]); q = rect(f, -10.9, 10.9, -11.7, 11.7); prism(p, q, 7.2, 7.7, c["plasterw"], None, c["soffit"]); prism(p, q.difference(q.buffer(-.3)), 7.7, 8.4, c["plasterw"], c["plasterw"]); lid(p, q, 7.7, c["roofg"])
    ys = np.r_[np.linspace(7.7, 24, 4), np.linspace(24, 62, 11)[1:], np.linspace(62, 96, 16)[1:]]; lattice(p, (0, 0), w, ys, .30, lambda i, y: c["orange"] if int(y/12.5) % 2 == 0 else c["white"])
    for y in (24, 45, 62, 78): r = w(y)+1.0; pl = rect(f, -r, r, -r, r); prism(p, pl.difference(pl.buffer(-.9)), y, y+.15, c["steel"], c["steel"], c["steel"]); [box(d, f, s*r if k else 0, 0 if k else s*r, y+1.0, y+1.08, .04 if k else r, r if k else .04, c["steel"]) for s in (-1, 1) for k in (0, 1)]
    for y in (30, 38, 50, 56, 68, 73): 
        for t in np.arange(4)*np.pi/2+.4: r = w(y)+.5; lathe(d, (r*np.cos(t), r*np.sin(t)), [(0, y), (.55, y), (.55, y+.9), (0, y+1.1)], c["white"], 10)
    lathe(p, (0, 0), [(.16, 96), (.10, 104), (0, 104.1)], c["orange"], 8)
    R = lambda r: [tuple(O+np.array(q)) for q in ((-r, -r), (r, -r), (r, r), (-r, r))]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[(R(11), -4, 8.4), (R(4.5), 8, 30), (R(2), 30, 70), (R(.8), 70, 104)], gone=[(5562, -2849)])

@make
def lottetower():
    """롯데월드타워: 높이 554.5, 밑변 72의 둥근 네모가 위로 갈수록 가늘어진다. 세로 이음새 둘(마주 보는 모서리), 505 위는 벌어진 두 장의 철골 덮개. 기계층 환기창은 세 줄씩"""
    O = np.array([15741.52, 1422.39]); p, d = Part(), Part(); c = C; H = 554.5; hw = lambda y: float(np.interp(y, [0, 90, 184, 250, 320, 380, 422, 460, 490, 520, 540, 554.5], [36, 35.9, 34.6, 32.2, 28.4, 24.2, 20.6, 17.0, 14.0, 10.8, 8.6, 6.9])); from scipy.interpolate import PchipInterpolator
    hp = PchipInterpolator([0, 90, 184, 250, 320, 380, 422, 460, 490, 520, 540, 554.5], [36, 35.9, 34.6, 32.2, 28.4, 24.2, 20.6, 17.0, 14.0, 10.8, 8.6, 6.9]); n = 96; a0 = np.pi/4+.12; seam = .075
    def sec(y, t, k=0.0):
        e = 2/(2+2.6*np.clip(1-y/600, .1, 1)); x, z = np.sign(np.cos(t))*np.abs(np.cos(t))**e, np.sign(np.sin(t))*np.abs(np.sin(t))**e; r = float(hp(y))-k; a = .12; X, Z = x*r, z*r; return np.stack([X*np.cos(a)-Z*np.sin(a), X*np.sin(a)+Z*np.cos(a)], -1)
    Y = np.r_[0:200:12.5, 200:505:8.0, 505.0]; per = 262.0
    for h in (0, 1):
        t = np.linspace(a0+h*np.pi+seam, a0+(h+1)*np.pi-seam, n); s0 = sec(0, t); u = np.r_[0, np.cumsum(np.hypot(*np.diff(s0, axis=0).T))]
        P = np.stack([np.stack([sec(y, t)[:, 0], np.full(n, y), sec(y, t)[:, 1]], -1) for y in Y]); grid(p, P, np.stack([np.broadcast_to(u, (len(Y), n)), np.broadcast_to(Y[:, None], (len(Y), n))], -1), c["lotteg"], P*[1, 0, 1], 50)
        # 덮개: 가로 살이 촘촘한 벌어진 철골 두 장
        Y2 = np.linspace(505, H-(6 if h else 0), 24); t2 = np.linspace(a0+h*np.pi+seam*2.4, a0+(h+1)*np.pi-seam*2.4, 40)
        for y in np.arange(507, Y2[-1], 3.0):
            q, q2 = sec(y, t2), sec(y, t2, .5); R4 = [np.stack([Q[:, 0], np.full(40, h_), Q[:, 1]], -1) for Q, h_ in ((q, y), (q, y+1.0), (q2, y+1.0), (q2, y))]; z0 = np.zeros((2, 40, 2)); rad = np.stack([q[:, 0], 0*q[:, 0], q[:, 1]], -1)
            for A_, B_, o_ in ((0, 1, rad), (1, 2, [0, 1, 0]), (2, 3, -rad), (3, 0, [0, -1, 0])): grid(p, np.array([R4[A_], R4[B_]]), z0, c["fin"], np.broadcast_to(o_, (2, 40, 3)) if len(np.shape(o_)) == 2 else o_, 20)
        for i in range(0, 40, 3): p.tube([[*sec(y, t2[i:i+1], .2)[0][:1], y, sec(y, t2[i:i+1], .2)[0][1]] for y in Y2[::3]], .22, c["fin"], 5)
        # 기계층 환기창: 세 줄씩, 얼굴마다 높이가 다르다
        for q, yy in enumerate((95, 172, 232, 292, 338, 392, 440)):
            tt = a0+h*np.pi+np.pi*(.28 if q % 2 else .70); w = 5.2*hp(yy)/36
            for j in range(3): m = sec(yy+4.2*j, np.array([tt-.001, tt+.001])); dr = m[1]-m[0]; dr /= np.hypot(*dr); o = np.array([dr[1], -dr[0]]); o = o if o@m[0] > 0 else -o; fr = Frame(m[0]+o*.0, dr); box(p, fr, 0, 0, yy+4.2*j, yy+4.2*j+2.0, w*(1 if j == 1 else .85), .45, c["dark"], c["dark"], c["dark"])
    for h in (0, 1):   # 이음새의 깊은 홈
        t = np.array([a0+h*np.pi-seam, a0+h*np.pi+seam]); 
        for k, (i0, i1) in enumerate((((0, 0), (0, 1)), ((0, 1), (1, 1)), ((1, 1), (1, 0)))):
            f_ = lambda y, i: (sec(y, t[i[0]:i[0]+1], 2.6*i[1])[0]); P = np.array([[[*f_(y, i0)[:1], y, f_(y, i0)[1]], [*f_(y, i1)[:1], y, f_(y, i1)[1]]] for y in Y]); m = P[:, :, [0, 2]].mean(1); mid = np.array([np.cos(a0+h*np.pi), np.sin(a0+h*np.pi)]); tdir = np.array([-mid[1], mid[0]]); O_ = {0: tdir, 1: mid, 2: -tdir}[k]; grid(p, P, np.stack([np.broadcast_to([0., 2.6], (len(P), 2)), np.broadcast_to(P[:, :1, 1], (len(P), 2))], -1), c["dark"] if k != 1 else c["seamg"], [O_[0], 0, O_[1]], 30)
    core = [(y, sec(y, np.linspace(0, 2*np.pi, 25)[:-1], 2.8)) for y in (500, 520, 538)]; loft(p, core, c["obsg"]); lid(p, core[-1][1], 538, c["roofc"]); lid(p, sec(505, np.linspace(0, 2*np.pi, 97)[:-1]), 505, c["roofc"])
    # 밑동: 화강석 기단과 유리 로비, 넓은 차양
    lathe(p, (0, 0), [(52, -4), (52, .3), (36, .35)], c["stair"], 64, 10); ring = sec(0, np.linspace(0, 2*np.pi, 65)[:-1], -5.0); prism(p, shapely.Polygon(ring).difference(shapely.Polygon(sec(0, np.linspace(0, 2*np.pi, 65)[:-1], .3))), 11.5, 12.6, c["fin"], c["fin"], c["soffit"])
    for i in range(32): q = sec(0, np.array([i*np.pi/16]), -3.8)[0]; lathe(d, q, [(.42, .2), (.42, 11.5)], c["steel"], 12)
    K = lambda y, k=0: [tuple(O+q) for q in sec(y, np.linspace(0, 2*np.pi, 25)[:-1], k)]
    return dict(at=O, parts={"": p, "_d": d}, id=7, y=12.19, blocks=[(K(0), -4, 200), (K(200), 200, 320), (K(320), 320, 440), (K(440), 440, 554)], gone=[])

@make
def trade():
    """트레이드타워: 높이 228, 평면 50 x 42를 반으로 나눠 엇갈려 놓은 두 덩어리, 끝이 계단처럼 물러난다(한 단 2.6 x 13)"""
    O = np.array([12065., 1677.4]); p, d = Part(), Part(); c = C; f = Frame((0, 0), (-.921, .390)); H = 228.0; hx, hz = 25.0, 21.0; B = []
    for s in (1, -1):
        g = Frame((0, 0), f.a*s); cols = [(-hx-1.5, hx-18.2, H)]+[(hx-18.2+2.6*i, hx-18.2+2.6*(i+1), H-13.0*(i+1)) for i in range(7)]
        for i, (a, b, h) in enumerate(cols):
            nx = cols[i+1][2] if i+1 < len(cols) else 0
            for y0, y1, sides in ((0, h, "f"), (nx, h, "r")):
                if sides == "f": wall(p, ccw(np.array([g(a, hz), g(b, hz)]))[::1] if False else [g(b, hz), g(a, hz)], y0, y1, c["tradeg"], closed=False, u0=a+40); B.append((g(a, hz), g(b, hz), g(b, 0), g(a, 0), h)) if i in (0, 3, 6) else None
                else: wall(p, [g(b, 0), g(b, hz)], y0, y1, c["tradeg"], closed=False)
            lid(p, rect(g, a, b, 0, hz), h, c["roofc"], True, g); box(p, g, (a+b)/2, hz-.1, h, h+1.0, (b-a)/2, .2, c["fin"]); box(p, g, b-.1, hz/2, h, h+1.0, .2, hz/2, c["fin"])
        wall(p, [g(-hx-1.5, hz), g(-hx-1.5, 0)], 0, H, c["tradeg"], closed=False)
        for i in range(len(cols)):   # 가운데 갈라진 면: 뒤 덩어리보다 높은 쪽만 보인다
            a, b, h = cols[i]; wall(p, [g(a, 0), g(b, 0)], 0, h, c["tradeg"], closed=False, u0=a+40)
        for x in (-hx-1.5, hx): box(p, g, x, hz/2, 0, 9 if x > 0 else H, .35, .35, c["fin"])
        box(p, g, -12, hz/2, H, H+4.5, 7, 6, c["fin"], c["roofc"]); lathe(p, g(-16, hz/2), [(.35, H+4), (.2, H+16), (0, H+16.1)], c["white"], 8)
        for i in range(5): box(d, g, -20+4*i, 5, H, H+1.8, 1.4, 1.1, c["steel"], c["steel"])
        box(p, g, 0, hz+3, 7.4, 8.4, 16, 3.4, c["fin"], c["fin"], c["soffit"]); [lathe(p, g(x, hz+5.6), [(.45, -1), (.45, 7.4)], c["steel"], 14) for x in (-14, -5, 5, 14)]
    prism(p, rect(f, -hx-9, hx+9, -hz-9, hz+9), -4, .3, c["stair"], c["stair"], None, f)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[([tuple(q+O) for q in b[:4]], -4, b[4]) for b in B], gone=[(12065, 1677)])

@make
def coex():
    """코엑스 전시장: 지도 윤곽, 처마 24, 동쪽 정면은 반지름 44.5 유리 원통 높이 33, 양쪽에 굽은 전광판(높이 9~27), 가운데 유리와 글자, 차양 높이 8"""
    O = np.array([11930., 1540.]); p, d = Part(), Part(); c = C; g = outline("코엑스", 37.5118, 127.0592); g = shapely.transform(g, lambda q: q-O); cc = np.array([12027., 1574.])-O; R = 44.5
    drum = shapely.Point(*cc).buffer(R, quad_segs=32); body = shapely.simplify(g.difference(drum.buffer(.6)), .6).buffer(0); body = max(shapely.get_parts(body), key=lambda q: q.area); F = Frame((0, 0), (.4, .9165)); P = ccw(np.array(body.exterior.coords)[:-1]); u = 0
    for i in range(len(P)):
        a, b = P[i], P[(i+1) % len(P)]; L = np.hypot(*(b-a)); H = [(q0, q1, .3, 7.0, 1.2, c["obsg"]) for q0, q1 in bays(L, 9.0, 7.6, .8)]+[(q0, q1, 10.5, 19.5, .5, c["coexg"]) for q0, q1 in bays(L, 9.0, 8.5, .8)] if L > 12 else []; punched(p, a, b, -4, 24, H, c["panel"], c["fin"], u); u += L
    prism(p, body.buffer(1.4, join_style="mitre"), 7.6, 8.4, c["fin"], c["fin"], c["soffit"]); prism(p, body.buffer(.9, join_style="mitre"), 23.2, 24.2, c["fin"], None, c["soffit"]); lid(p, body.buffer(.9, join_style="mitre"), 24.2, c["roofc"], True, F)
    # 지붕: 물결치는 금속 볼트가 줄지어 있다
    q = F; mn, mx = np.array(body.exterior.coords).min(0), np.array(body.exterior.coords).max(0); inn = body.buffer(-7)
    for u0 in np.arange(-260, 260, 27.0):
        for v0 in np.arange(-240, 240, 42.0):
            z = rect(F, u0, u0+25.5, v0, v0+40)
            if not inn.contains(z): continue
            t = np.linspace(0, np.pi, 9); X, V = np.meshgrid(np.linspace(0, 40, 2), t); Pg = F(u0+12.75-12.75*np.cos(V), v0+X, 24.2+3.8*np.sin(V)); grid(p, Pg, np.stack([X, V*14], -1), c["roofm"], [0, 1, 0], 40)
            for e in (v0, v0+40): poly = [(u0+12.75-12.75*np.cos(k), 24.2+3.8*np.sin(k)) for k in t]; o = F.b*(1 if e > v0 else -1); [quad(p, F(poly[k][0], e, 24.2), F(poly[k+1][0], e, 24.2), F(poly[k+1][0], e, poly[k+1][1]), F(poly[k][0], e, poly[k][1]), c["fin"], [(0, 0)]*4, [o[0], 0, o[1]]) for k in range(8)]
    # 동쪽 원통: 방위각은 +x에서 잰다
    A = lambda r, t0, t1, y0, y1, m, n=40, umul=None: lathe(p, cc, [(r, y0), (r, y1)], m, n, 40, t0, t1, r)
    t0, t1 = -1.75, .95; mid = (t0+t1)/2; A(R-1.4, t0, t1, 0, 32, c["coexg"], 80); lathe(p, cc, [(R-1.5, 31.6), (R+3.4, 32.6), (R+3.4, 33.4), (R-3, 34.0)], c["fin"], 80, 20, t0, t1); lathe(p, cc, [(0.1, 34.2), (R-3, 34.0)][::-1], c["roofm"], 80, 30)
    for a, b in ((t0+.08, mid-.30), (mid+.30, t1-.08)):
        A(R+.1, a, b, 10.5, 28.5, c["led"], 40); lathe(p, cc, [(R-1.4, 9.8), (R+.3, 9.8), (R+.3, 10.5), (R+.1, 10.5)], c["dark"], 40, 10, a, b); lathe(p, cc, [(R+.1, 28.5), (R+.3, 28.5), (R+.3, 29.2), (R-1.4, 29.2)], c["dark"], 40, 10, a, b)
        for t in (a, b): e = np.array([np.cos(t), np.sin(t)]); box(p, Frame(cc+e*(R-.55), (-e[1], e[0])), 0, 0, 9.8, 29.2, .25, .95, c["dark"])
    lathe(p, cc, [(R-1.5, 7.6), (R+8, 7.9), (R+8, 8.5), (R-1.5, 8.7)], c["fin"], 60, 12, mid-.42, mid+.42); e = np.array([np.cos(mid), np.sin(mid)]); r_ = np.array([-e[1], e[0]]); r_ = -r_ if np.cross(np.r_[r_[0], 0, r_[1]], [0, 1, 0])@np.r_[e[0], 0, e[1]] < 0 else r_
    letters(p, "coex", [*(cc+e*(R+7.9))[:1], 10.3, (cc+e*(R+7.9))[1]], r_, 3.3, .3, c["signl"])
    for t in np.linspace(t0+.05, t1-.05, 22): e2 = np.array([np.cos(t), np.sin(t)]); lathe(p, cc+e2*(R-.2), [(.5, -2), (.5, 9.8)], c["steel"], 12)
    for t in np.linspace(mid-.4, mid+.4, 6): e2 = np.array([np.cos(t), np.sin(t)]); lathe(p, cc+e2*(R+7), [(.32, -2), (.32, 7.9)], c["steel"], 12)
    lathe(p, cc, [(R+16, -4), (R+16, .25), (R-3, .3)], c["stair"], 60, 10, t0-.1, t1+.1)
    bl = [tuple(q+O) for q in np.array(shapely.simplify(body, 3).exterior.coords)[:-1]]; dr = [tuple(O+cc+(R-1)*np.array([np.cos(t), np.sin(t)])) for t in np.arange(24)*np.pi/12]
    return dict(at=O, y=18.35, parts={"": p, "_d": d}, id=0, blocks=[(bl, -4, 24.2), (dr, -4, 34)], gone=[tuple(np.round(np.array(shapely.transform(g, lambda q: q+O).centroid.coords[0]), 1)), (11994, 1705)])

def sheet(p, poly, rim, ds, top, m, frame, up=True, planar=14.0, seams=()):
    """경계에서 안쪽으로 잰 거리 d로 높이를 정하는 매끈한 판. 가장자리(rim)는 둘레를 따라 고른 격자로, 안쪽(ds)은 삼각망으로 잇는다. m(d, x, z) → 재질"""
    from scipy.spatial import Delaunay
    L = poly.exterior; B = shapely.get_coordinates(L)[:-1]; e = np.roll(B, -1, 0)-np.roll(B, 1, 0); e /= np.hypot(*e.T)[:, None]; nrm = np.stack([-e[:, 1], e[:, 0]], 1); nrm = nrm if shapely.contains(poly, shapely.Point(*(B[0]+nrm[0]*.05))) else -nrm
    prof = np.linspace(0, planar+1, 200); x_, z_ = np.full(200, B[0, 0]), np.full(200, B[0, 1]); py = top(prof, x_, z_); arc = np.r_[0, np.cumsum(np.hypot(np.diff(prof), np.diff(py)))]; V_ = lambda q: 12.5+np.interp(q, prof, arc) if up else 12.5-np.interp(q, prof, arc)
    R = [B+nrm*q for q in rim]; U = np.r_[0, np.cumsum(np.hypot(*(np.roll(B, -1, 0)-B).T))]; cl = lambda a: np.concatenate([a, a[:1]])
    P = np.array([cl(np.stack([r[:, 0], top(np.full(len(r), q), r[:, 0], r[:, 1]), r[:, 1]], -1)) for r, q in zip(R, rim)]); UV = np.array([np.stack([U, np.full(len(U), V_(q))], -1) for q in rim]); oy = 1 if up else -1; out = np.array([np.concatenate([cl(-nrm)[:, :1], np.full((len(U), 1), oy*.6), cl(-nrm)[:, 1:]], 1)]*len(rim))
    kk = m(np.array([rim[-1]/2]), B[:1, 0], B[:1, 1])[0]; grid(p, P, UV, int(kk), out, 70)
    inner = shapely.Polygon(R[-1]).buffer(0); pts = [R[-1]]
    for d in ds:
        for g in shapely.get_parts(poly.buffer(-d, quad_segs=8)):
            if g.geom_type != "Polygon" or g.is_empty: continue
            for r in [g.exterior, *g.interiors]: n = max(int(r.length/max(2.0, min(d*.5, 6.0))), 6); pts.append(shapely.get_coordinates(shapely.line_interpolate_point(r, np.arange(n)/n*r.length)))
    x0, z0, x1, z1 = poly.bounds; G = np.stack(np.meshgrid(np.arange(x0, x1, 7.0), np.arange(z0, z1, 7.0)), -1).reshape(-1, 2); sp = shapely.points(G); G = G[shapely.contains(poly, sp) & (shapely.distance(sp, L) > ds[-1]+3)]
    if len(seams):   # 재질이 바뀌는 선을 따라 촘촘한 점을 넣고, 그 가까이의 다른 점은 뺀다
        ln = shapely.unary_union([shapely.LineString(q) for q in seams]); keep = [pts[0]]+[a[shapely.distance(shapely.points(a), ln) > .9] for a in pts[1:]]; G = G[shapely.distance(shapely.points(G), ln) > 1.2]; pts = keep+[shapely.get_coordinates(shapely.line_interpolate_point(shapely.LineString(q), np.arange(0, shapely.LineString(q).length, 1.0))) for q in seams]
    V = np.concatenate(pts+[G]); V = V[np.sort(np.unique(np.round(V, 3), axis=0, return_index=True)[1])]; D = Delaunay(V).simplices; ctr = V[D].mean(1); D = D[shapely.contains(inner.buffer(1e-4), shapely.points(ctr))]; P0 = shapely.points(V); dist = np.maximum(shapely.distance(P0, L), 0); dist[:len(B)] = rim[-1]; s = shapely.line_locate_point(L, P0); Y = top(dist, V[:, 0], V[:, 1])
    W = np.stack([V[:, 0], Y, V[:, 1]], -1)[D]; n = np.cross(W[:, 1]-W[:, 0], W[:, 2]-W[:, 0])[:, 1]; f = (n > 0) != up; D[f] = D[f][:, ::-1]; W = np.stack([V[:, 0], Y, V[:, 1]], -1)[D]; dd = dist[D]; S_ = s[D]; edge = (dd.max(1) < planar) & (np.ptp(S_, axis=1) < 14)
    q2 = np.stack([W[..., 0], W[..., 2]], -1)-frame.c; fl = np.stack([q2@frame.a, q2@frame.b], -1); U2 = np.where(edge[:, None, None], np.stack([S_, V_(dd)], -1), fl); M_ = m(dd.mean(1), W[..., 0].mean(1), W[..., 2].mean(1))
    for k in np.unique(M_): q = M_ == k; p.tris(W[q], int(k), U2[q], 70)

@make
def ddp():
    """동대문디자인플라자: 지도 윤곽 그대로, 가장 튀어나온 코의 높이 12.5, 지붕 20~27(서쪽 큰 덩어리가 높다), 밑으로 9 말려 들어가 유리벽(안쪽 8.5)에 닿는다. 알루미늄 판 1.6 x 1.2, 동남쪽 지붕은 잔디"""
    O = np.array([7522.34, -4588.68]); p, d = Part(), Part(); c = C; g = outline("동대문디자인플라자", 37.5671, 127.0095); g = shapely.transform(g, lambda q: q-O); g = shapely.Polygon(max(shapely.get_parts(g), key=lambda q: q.area).exterior)
    g = g.buffer(5, quad_segs=10).buffer(-10, quad_segs=10).buffer(5, quad_segs=10); g = max(shapely.get_parts(g), key=lambda q: q.area); g = shapely.Polygon(shapely.get_coordinates(shapely.line_interpolate_point(g.exterior, np.arange(0, g.exterior.length, 2.0)))); F = Frame((0, 0), (.80, .60))
    big = lambda x, z: 8.4+5.2*np.exp(-(((x+45)/48)**2+((z-62)/46)**2))+3.0*np.exp(-(((x-52)/60)**2+((z-55)/30)**2))+3.6*np.exp(-(((x-0)/32)**2+((z+95)/60)**2))+.8*np.sin(x/23)*np.cos(z/31)
    top = lambda q, x, z: 12.5+big(x, z)*np.sqrt(np.clip(1-(1-np.clip(q/17, 0, 1))**2.3, 0, 1)); low = lambda q, x, z: 12.5-8.9*np.sqrt(np.clip(1-(1-np.clip(q/9.5, 0, 1))**2, 0, 1)); rim = [0, .02, .08, .2, .4, .75, 1.3, 2.0, 2.9]; ds = [4.2, 5.8, 7.6, 9.6, 12, 16, 21]
    lawn = g.buffer(-12.5).intersection(shapely.box(5, 22, 400, 400)).union(g.buffer(-13).intersection(affinity.scale(shapely.Point(45, 12).buffer(1, quad_segs=24), 62, 26))).buffer(-3).buffer(6).buffer(-3); lawn = lawn.intersection(g.buffer(-11.0)); seam = [np.array(r.coords) for q in shapely.get_parts(lawn) for r in [q.exterior, *q.interiors] if r.length > 20]
    grass = lambda q, x, z: np.where(shapely.contains_xy(lawn, x, z), c["grass"], c["alu"]); sheet(p, g, rim, ds, top, grass, F, seams=seam); sheet(p, g, rim, ds[:4], low, lambda q, x, z: np.where(q > 7.2, c["aluu"], c["alu"]), F, False)
    w = g.buffer(-8.6); w = [q for q in shapely.get_parts(w) if q.area > 60]
    for q in w: P = ccw(np.array(shapely.simplify(q, .3).exterior.coords)[:-1]); wall(p, P, -4, 4.2, c["obsg"], smooth=30)
    # 유리벽의 비스듬한 콘크리트 기둥과 길가의 둥근 난간
    for q in w:
        r = q.buffer(.5).exterior; n = int(r.length/6)
        for i in range(n):
            a, b = [shapely.get_coordinates(shapely.line_interpolate_point(r, (i+k)*r.length/n % r.length))[0] for k in ((0, .9) if i % 2 else (.9, 0))]; p.tube([[a[0], -2, a[1]], [b[0], 4.3, b[1]]], .30, c["concw"], 6)
    for q in w: r = shapely.simplify(q.buffer(4.0), .4); prism(p, r, -4, .18, c["concw"], c["pavw"], None, F)
    bl = []
    x0, z0, x1, z1 = g.bounds
    for q in w:
        for tx in np.arange(x0, x1, 60.):
            for tz in np.arange(z0, z1, 60.):
                for h in shapely.get_parts(q.intersection(shapely.box(tx, tz, tx+60, tz+60))):
                    if h.geom_type == "Polygon" and h.area > 12: h = shapely.simplify(h, 1.0); m = np.array(h.exterior.coords)[:-1]; ctr = h.centroid; bl.append(([tuple(k+O) for k in m], -4, 12.5+.95*float(big(ctr.x, ctr.y))))
    return dict(at=O, parts={"": p, "_d": d}, id=8, y=21.96, blocks=bl, gone=[])

@make
def sevit():
    """세빛섬: 지도의 섬 윤곽 셋. 물 위 갑판 1.2, 유리 덩어리 높이 14~22가 꽃봉오리처럼 기울었다"""
    import duckdb; from common import ll
    O = np.array([6270., 1480.]); p, d = Part(), Part(); c = C; L = [shapely.transform(shapely.from_wkb(bytes(g)), lambda q: np.stack(ll(q[:, 0], q[:, 1]), 1)-O) for g, in duckdb.connect().sql("select geometry from '/home/user/geo-raw/building.parquet' where bbox.xmin<126.9985 and bbox.xmax>126.9925 and bbox.ymin<37.5140 and bbox.ymax>37.5100").fetchall()]; L = [q for q in L if q.area > 500 and np.hypot(q.centroid.x, q.centroid.y) < 130]; bl = []
    for i, g in enumerate(sorted(L, key=lambda q: -q.area)):
        H = [22.0, 17.0, 13.0][min(i, 2)]; ct = np.array(g.centroid.coords[0]); P = shapely.get_coordinates(shapely.line_interpolate_point(g.exterior, np.arange(48)/48*g.exterior.length)); P = shapely.get_coordinates(shapely.Polygon(P).buffer(-3).buffer(3).exterior); P = shapely.get_coordinates(shapely.line_interpolate_point(shapely.LinearRing(P), np.arange(48)/48*shapely.LinearRing(P).length))
        prism(p, shapely.Polygon(P).buffer(5), -3, 1.2, c["concw"], c["deck"]); e = np.array(shapely.Polygon(P).buffer(4.8).exterior.coords)
        for a, b in zip(e[:-1], e[1:]): p.tube([[a[0], 2.3, a[1]], [b[0], 2.3, b[1]]], .04, c["steel"], 4)
        lean = np.array([[.06, -.03], [-.05, .04], [.03, .05]][min(i, 2)])*H; pr = [(0, .86), (.12, .92), (.3, 1.02), (.5, 1.05), (.68, .98), (.82, .82), (.92, .58), (.98, .3), (1, .05)]
        loft(p, [(1.2+H*t*(1), ct+(P-ct)*r+lean*t) for t, r in pr], c["glow%d" % min(i, 2)], None, 60)
        for k in range(0, 48, 4): p.tube([[*(ct+(P[k]-ct)*(r+.012)+lean*t)[:1], 1.2+H*t, (ct+(P[k]-ct)*(r+.012)+lean*t)[1]] for t, r in pr], .16, c["white"], 5)
        bl.append(([tuple(q+O) for q in np.array(shapely.simplify(shapely.Polygon(P), 1).exterior.coords)[:-1]], -3, H)); bl.append(([tuple(q+O) for q in np.array(shapely.simplify(shapely.Polygon(P).buffer(5), 1).exterior.coords)[:-1]], -3, 1.2))
    return dict(at=O, parts={"": p, "_d": d}, id=0, y=1.0, blocks=bl, gone=[tuple(np.round(np.array(q.centroid.coords[0])+O, 1)) for q in L])

@make
def banpo():
    """반포대교: 위 갑판은 게임의 실제 차도(녹사평대로·반포대로)의 자리와 높이를 따르고, 교각 간격 25, 아래층 잠수교 폭 18(높이 5, 가운데는 배가 지나게 9로 솟는다), 양쪽 분수 570(노즐 간격 1.8, 물줄기는 33 밖 강물에 떨어진다)"""
    O = np.array([6356.9, 1189.6]); p, d, j = Part(), Part(), Part(); c = C; f = Frame((0, 0), (.3576, .9339)); S0, S1 = -390, 345
    lo = lambda s: 5.0+4.2*np.exp(-((s+20)/62)**4)
    # 두 차도의 바깥 끝(R 오른쪽, L 왼쪽)과 높이, 잠수교의 가운데(M)
    T = {}
    for e in pickle.load(open("/home/user/geo-work/roads2.pkl", "rb"))["E"]:
        x, z = np.asarray(e["x"], float), np.asarray(e["z"], float); nm = e["nm"] or ""
        if nm in ("녹사평대로", "반포대로") and e["k"] == 2 and len(x) == 141 or nm == "잠수교" and np.any(e["br"]) and len(x) > 10:
            P = np.c_[x, z]-O; q = P@f.a; o = np.argsort(q); T[nm] = (q[o], (P@f.b)[o], np.asarray(e["y"], float)[o], float(np.max(e["w"]))/2)
    KA, KB, KW = T["녹사평대로"], T["반포대로"], T["잠수교"]; KA, KB = (KA, KB) if KA[1].mean() > KB[1].mean() else (KB, KA)
    R_ = lambda s: np.interp(s, KA[0], KA[1])+KA[3]; L_ = lambda s: np.interp(s, KB[0], KB[1])-KB[3]; M = lambda s: np.interp(s, KW[0], KW[1]); dk = lambda s: min(np.interp(s, KA[0], KA[2]), np.interp(s, KB[0], KB[2]))
    rim = {1: R_, -1: L_}; leg = lambda s, q: q*max(q*rim[q](s)-1.0, q*M(s)+9.2+1.35)
    # 교각: 연회색 강철 문형. 다리 둘과 비스듬한 어깨, 두꺼운 가로보
    for s in np.arange(S0, S1, 25.0):
        y1 = dk(s)-2.78; a, b = leg(s, -1), leg(s, 1)
        for q, w in ((-1, a), (1, b)):
            box(p, f, s, w, -6, y1-1.6, 1.15, 1.25, c["pierw"], c["pierw"]); box(p, f, s, w, -6, 1.9, 1.9, 2.3, c["concw"], c["concw"])
            # 안쪽 어깨: 기둥에서 가로보로 매끈하게 휘어 넘어간다
            t = np.linspace(0, np.pi/2, 9); a_, h_ = w-q*(1.25+3.4*(1-np.cos(t))), y1-1.6-3.6*(1-np.sin(t)); at = lambda e, a, h: f(np.full(9, s+e), a, h)
            uv_ = np.stack([np.broadcast_to(np.array([-.95, .95]), (9, 2)), np.stack([h_, h_], 1)], 2)
            p.grid(np.stack([at(-.95, a_, h_), at(.95, a_, h_)], 1), c["pierw"], flip=q < 0, uv=uv_, smooth=60)
            for e in (-.95, .95): p.grid(np.stack([at(e, a_, h_), at(e, a_, np.full(9, y1-1.55))], 1), c["pierw"], flip=(q > 0) == (e > 0), uv=np.stack([np.stack([a_, h_], 1), np.stack([a_, np.full(9, y1-1.55)], 1)], 1), smooth=10)
            box(d, f, s-1.18, w, 3, y1-1.2, .06, .35, c["steel"])
        box(p, f, s, (a+b)/2, y1-1.7, y1, 1.15, (b-a)/2+1.25, c["pierw"], c["pierw"], c["pierw"]); box(p, f, s, M(s), lo(s)-1.6, lo(s)-.75, .9, 9.3, c["pierw"], None, c["pierw"])
    # 갑판 옆에 매단 분수 관
    for q in (-1, 1): loft_box(p, f, -286, 286, lambda s: rim[q](s)+q*.26, .16, lambda s: dk(s)-.78, lambda s: dk(s)-.46, c["iron"], n=90)
    # 잠수교: 차도, 자전거길의 붉은 칠, 흰 난간
    for w, hw, h0, h1, m in ((0, 7.6, -.75, 0, "asph"), (7.7, 1.5, -.70, .03, "redway"), (-7.7, 1.5, -.70, .03, "pavw")): loft_box(p, f, S0-20, S1+20, lambda s: M(s)+w, hw, lambda s: lo(s)+h0, lambda s: lo(s)+h1, c[m], n=90)
    for q in (-1, 1):
        for h in (.55, 1.05): loft_box(p, f, S0-20, S1+20, lambda s: M(s)+q*9.2, .05, lambda s: lo(s)+h, lambda s: lo(s)+h+.08, c["white"], n=90)
        for s in np.arange(S0-20, S1+20, 2.5): box(d, f, s, M(s)+q*9.2, lo(s)-.1, lo(s)+1.1, .05, .06, c["white"])
    for s in np.arange(S0, S1, 1.0*8): box(d, f, s, M(s), lo(s), lo(s)+.025, 1.6, .07, c["yel"], c["yel"])
    # 분수: 노즐마다 포물선 물줄기. uv.x 폭, uv.y 흐른 시간(초), 색 r=차례
    r = np.random.default_rng(3); T_ = np.linspace(0, 2.62, 15)
    for q in (-1, 1):
        for i, s in enumerate(np.arange(-285, 285, 1.8)):
            v, th = 14.4*r.uniform(.95, 1.05), np.radians(r.uniform(25, 31)); u = v*np.cos(th)*T_; y = dk(s)-.32+v*np.sin(th)*T_-4.9*T_**2; wd = .12+.52*T_; ss = s+r.normal(0, .02)*u
            for k in (0, 1):
                v_ = rim[q](s)+q*(.42+u); A, B = (f(ss-wd, v_, y), f(ss+wd, v_, y)) if k == 0 else (f(ss, v_, y-wd), f(ss, v_, y+wd)); j.grid(np.stack([A, B], 1), c["jet%d" % int((s+285)//12 % 12)], uv=np.stack([np.stack([-np.ones(15), T_+i*7.0], 1), np.stack([np.ones(15), T_+i*7.0], 1)], 1), smooth=60)
    # 물줄기 사이의 물막: 가운데 궤적을 따라 다리와 나란히 이어진다
    ss = np.linspace(-288, 288, 193); T2 = np.linspace(0, 2.9, 14); th = np.radians(28)
    for q in (-1, 1):
        edge_, deck_ = np.array([rim[q](x) for x in ss], float), np.array([dk(x) for x in ss], float)
        for v in (14.0, 14.9): j.grid(np.stack([f(ss, edge_+q*(.42+v*np.cos(th)*t), deck_-.32+v*np.sin(th)*t-4.9*t*t) for t in T2], 1), c["mist"], uv=np.stack([np.stack([ss, np.full_like(ss, t)], 1) for t in T2], 1), smooth=60)
    R = lambda a, b, w0, w1: [tuple(np.array(k)+O) for k in f.ring([(a, w0), (b, w0), (b, w1), (a, w1)])]
    return dict(at=O, parts={"": p, "_d": d, "_j": j}, id=0, y=0.0, blocks=[(R(s-1.9, s+1.9, leg(s, q)-2.3, leg(s, q)+2.3), -6, dk(s)-3.2) for s in np.arange(S0, S1, 25.0) for q in (-1, 1)], gone=[])

@make
def magic():
    """석촌호수 매직아일랜드. 자리와 윤곽은 지도의 건물, 생김새는 항공 사진(lref/w/lo_94)에 맞춘다: 가운데 성(끝 45), 서쪽 바위산과 돔의 신전(26), 남쪽 하늘색 지붕 마을, 자이로스윙(20), 자이로드롭(70), 번지드롭(38), 섬을 도는 하늘색 롤러코스터. 높이는 사진에서 어림했다"""
    J = json.load(open("/home/user/geo-work/lotteworld.json"))["isle"]; O = np.array([15516., 1830.]); I = [np.array(q)-O for q in J]; p, d = Part(), Part(); c = C; rng = np.random.default_rng(7); B = []
    mid = lambda q: np.array([(q[:, 0].min()+q[:, 0].max())/2, (q[:, 1].min()+q[:, 1].max())/2])
    def tur(at, r, y0, y1, h, n=20, win=2, a=0.0, roof="cone", body="castle"):
        lathe(p, at, [(r, y0), (r, y1-1.3), (r*1.22, y1-.5), (r*1.22, y1+.4), (r*1.05, y1+.4)], c[body], n, 40); lathe(p, at, [(r*1.36, y1+.35), (r*.86, y1+.35+h*.30), (r*.42, y1+.35+h*.64), (.06, y1+.35+h)], c[roof], n, 40); lathe(d, at, [(.05, y1+h), (.16, y1+h+.35), (.05, y1+h+.7), (.02, y1+h+1.9)], c["gildc"], 8, 40)
        for k in range(win):
            for q in range(4): t = a+np.pi/4*(1+2*q); y = y1-3.2-4.2*k; v = np.array([np.cos(t), np.sin(t)]); box(d, Frame(np.asarray(at)+v*r, (-v[1], v[0])), 0, 0, y, y+1.7, .34, .10, c["dark"]) if y > y0+.5 else None
        for q in range(n): t = 2*np.pi*q/n; v = np.array([np.cos(t), np.sin(t)]); box(d, Frame(np.asarray(at)+v*r*1.15, (-v[1], v[0])), 0, 0, y1-.55, y1+.40, r*.13, .10, c["castleb"]) if q % 2 == 0 else None
    def merlon(P, y, m="castle"):
        for i in range(len(P)):
            A, E = P[i], P[(i+1) % len(P)]; L = np.hypot(*(E-A))
            if L < 1.5: continue
            t = (E-A)/L; k = int(L/1.3); [box(d, Frame(A+t*(q+.5)*L/k, t), 0, 0, y, y+.9, L/k*.29, .22, c[m]) for q in range(k)]; box(d, Frame((A+E)/2, t), 0, 0, y-.45, y-.10, L/2+.12, .26, c["castleb"])
    # 성: 지도의 십자 윤곽을 몸으로, 안으로 물러난 둘째 단과 가운데 첨탑
    P = ccw(I[13]); g = shapely.Polygon(P); a = np.radians(-30); f = Frame((0, 0), (np.cos(a), np.sin(a)))
    ringwall(p, P, -2.5, 12.5, lambda i, L: [(L/2-1.9, L/2+1.9, .1, 5.2, 1.2, c["dark"])]*int(L > 9)+[(s-.55, s+.55, y, y+2.2, .35, c["dark"]) for y in (2.4, 7.4) for s in np.arange(1.7, L-1.2, 2.7) if L < 9 or abs(s-L/2) > 2.8 or y > 6], c["castle"], c["castleb"]); lid(p, g, 12.3, c["roofc"]); merlon(P, 12.5); B.append((P, -2, 12.5))
    q2 = [np.array(f(u, w)) for u, w in ((-7.4, -5), (7.4, -5), (7.4, 5), (-7.4, 5))]; q2 = ccw(np.array(q2)); ringwall(p, q2, 12, 20.5, lambda i, L: [(s-.55, s+.55, 14.6, 17.8, .35, c["dark"]) for s in np.arange(2.0, L-1.4, 2.5)], c["castle"], c["castleb"]); lid(p, shapely.Polygon(q2), 20.3, c["roofc"]); merlon(q2, 20.5); B.append((q2, 12, 26))
    hull = np.array(g.convex_hull.simplify(1.5).exterior.coords)[:-1]
    for v in hull: v = v*.95; tur(v, 2.1, -2.5, 16.5+rng.uniform(0, 3), 7.4, 22, 3, a)
    for su in (-1, 1):
        for sw in (-1, 1): tur(f(su*7.4, sw*5), 1.5, 12, 25.5+rng.uniform(-1, 1.5), 6.8, 18, 2, a)
        tur(f(su*4.4, sw*0+su*2.2), 1.15, 20, 29.5+su, 6.0, 16, 1, a)
    tur((0, 0), 3.3, 19.5, 32.5, 13.0, 28, 3, a); [tur(np.array([np.cos(t), np.sin(t)])*4.1, .85, 24.5, 31+k, 4.4, 14, 1, a) for k, t in enumerate(a+np.array([.8, 2.9, 5.0]))]; B.append((np.array([[-3, -3], [3, -3], [3, 3], [-3, 3]], float), 20, 44))
    # 바위산과 신전: 바위 켜를 쌓고 위에 돔과 첨탑
    q = I[0]; k = q[(q[:, 0]+O[0] < 15462) & (q[:, 1]+O[1] < 1853)]; e = shapely.Polygon(shapely.MultiPoint(k).convex_hull).buffer(1.5); m = np.array(e.centroid.coords[0]); th = np.linspace(0, 2*np.pi, 49)[:-1]; R0 = []
    for t in th: v = np.array([np.cos(t), np.sin(t)]); h = e.exterior.intersection(shapely.LineString([m, m+v*60])); R0.append(np.hypot(*(np.array(h.coords[0] if h.geom_type == "Point" else h.geoms[0].coords[0])-m)))
    R0 = np.array(R0); ys = np.r_[-2.5, np.linspace(0, 15.5, 9)]; V = np.zeros((len(ys), 49, 3)); U = np.zeros((len(ys), 49, 2))
    for r, y in enumerate(ys):
        s_ = 1.10-.034*max(y, 0)*(1+.25*np.sin(th*3+1)); rr = R0*s_*(1+.075*np.sin(th*5+y*.7)+.05*np.sin(th*11-y*1.3)+rng.uniform(-.045, .045, 48)); rr = np.r_[rr, rr[:1]]; tt = np.r_[th, 2*np.pi]; V[r] = np.stack([m[0]+rr*np.cos(tt), np.full(49, y), m[1]+rr*np.sin(tt)], 1); U[r] = np.stack([tt*15, np.full(49, y)], 1)
    grid(p, V, U, c["rockm"], np.stack([V[..., 0]-m[0], np.full(V.shape[:2], 3.0), V[..., 2]-m[1]], -1), 20); top = shapely.Polygon(V[-1][:-1][:, [0, 2]]); lid(p, top, 15.5, c["rockm"]); B.append((V[2][:-1][:, [0, 2]][::4], -2, 15.5))
    prism(p, shapely.Point(m).buffer(8.4, quad_segs=6), 15.3, 20.4, c["castle"], c["roofc"]); ring_ = np.array(shapely.Point(m).buffer(8.4, quad_segs=6).exterior.coords)[:-1]; merlon(ring_[::3], 20.4)
    for t in np.linspace(0, 2*np.pi, 13)[:-1]: v = np.array([np.cos(t), np.sin(t)]); lathe(d, m+v*8.7, [(.42, 15.4), (.34, 19.9), (.55, 20.4)], c["castle"], 10, 40); box(d, Frame(m+v*8.36, (-v[1], v[0])), 0, 0, 16, 19.2, .8, .09, c["dark"]) if 1 else None
    lathe(p, m, [(6.3, 20.3), (6.3, 23.0), (6.7, 23.2), (6.5, 23.6)], c["castle"], 32, 40); lathe(p, m, [(6.4, 23.5), (6.2, 25.3), (5.2, 27.2), (3.4, 28.7), (1.4, 29.5), (.5, 29.7), (.5, 31.2), (.05, 33.6)], c["domeg"], 32, 50)
    for t, h in ((.6, 27), (2.2, 24), (4.0, 25.5), (5.3, 29.5)): v = m+np.array([np.cos(t), np.sin(t)])*9.6; lathe(p, v, [(1.0, 12), (.95, h-2), (1.35, h-1.4), (1.35, h-.9), (.95, h-.8), (.95, h), (.80, h+.9), (.2, h+1.6), (.05, h+3.2)], c["castle"], 16, 40)
    # 바위산에서 남쪽으로 내려오는 물길
    n0, n1 = m+np.array([12., 9]), mid(I[0][I[0][:, 1]+O[1] > 1862]); T3 = lambda q, y: (q[0], y, q[1]); pw = [T3(n0*(1-t)+n1*t, 13.5*(1-t)**1.3+2.2) for t in np.linspace(0, 1, 12)]
    for s_ in (-1.6, 1.6): tube(p, [(x+s_, y, z) for x, y, z in pw], .55, c["water_"], 8)
    # 마을: 지도 윤곽마다 회벽과 돌벽, 가파른 하늘색 지붕과 뾰족 창
    def house(q, i, hw):
        P = ccw(q); g = shapely.Polygon(P); w = ["castle", "plasterw", "castle", "brickd"][i % 4]; roof = "bluer" if i in (17, 21, 3) else ["bluer", "bluer", "purpr", "bluer", "greenr"][i % 5]; g = g.buffer(0); g = max(shapely.get_parts(g), key=lambda t: t.area)
        P = ccw(np.array(g.exterior.coords)[:-1]); ringwall(p, P, -2.5, hw, lambda k, L: [(s-.5, s+.5, y, y+1.5, .22, c["dark"]) for y in np.arange(1.1, hw-1.6, 2.9) for s in np.arange(1.5, L-1.0, 2.3)] if L > 3 else [], c[w], c["castleb"]); B.append((P, -2, hw+1.5))
        # 지붕: 처마를 내밀고 안쪽으로 줄여 가며 올린 모임지붕
        cur = g.buffer(.55, join_style="mitre", mitre_limit=2); y = hw; prism(p, cur, hw-.25, hw, c["castleb"], None, c["castleb"])
        for st in range(7):
            n_ = cur.buffer(-1.0, join_style="mitre", mitre_limit=2.2)
            if n_.is_empty: break
            for a_ in shapely.get_parts(cur):
                Pa = np.array(a_.exterior.coords)[:-1]
                fn = lambda x, z, n_=n_, y=y: y+1.35*np.clip(shapely.distance(shapely.points(np.stack([x, z], -1)), a_.exterior), 0, 1.0)
                lid(p, a_.difference(n_), fn, c[roof])
            cur = n_; y += 1.35
            if cur.area < 1.2: break
        lid(p, cur, y, c[roof])
        if g.area > 80:
            for v in P[::max(len(P)//(2 if g.area < 300 else 5), 1)]: tur(np.array(v)*.985, 1.25, -2.5, hw+rng.uniform(2.0, 4.5), 4.6, 14, 1, 0, roof, w)
    for i, q in enumerate(I):
        if i in (0, 7, 8, 13, 15, 19): continue
        house(q, i, 8.2 if i in (17, 21) else 6.4 if shapely.Polygon(q).area > 100 else 4.2)
    # 자이로드롭과 번지드롭
    def drop(g, h, r, seat, m0, m1):
        n = int(h/5)
        for i in range(n):
            y0, y1 = i*h/n, (i+1)*h/n
            for k in range(4): v = np.array([np.cos(np.pi/4+k*np.pi/2), np.sin(np.pi/4+k*np.pi/2)])*r; vn = np.array([np.cos(np.pi*3/4+k*np.pi/2), np.sin(np.pi*3/4+k*np.pi/2)])*r; tube(p, [(g[0]+v[0], y0, g[1]+v[1]), (g[0]+v[0], y1, g[1]+v[1])], .22, c[m0], 6); tube(d, [(g[0]+v[0], y0, g[1]+v[1]), (g[0]+vn[0], y1, g[1]+vn[1])], .09, c[m0], 5); tube(d, [(g[0]+v[0], y1, g[1]+v[1]), (g[0]+vn[0], y1, g[1]+vn[1])], .09, c[m0], 5)
        lathe(p, g, [(r*.62, 0), (r*.62, h)], c[m1], 12, 40); lathe(p, g, [(4.4, -2), (4.4, .9), (0, .9)], c["stair"], 28); lathe(p, g, [(r, h-.4), (r*2.3, h), (r*2.3, h+3.0), (r*1.2, h+3.6), (.12, h+4), (.05, h+10)], c["white"], 20); lathe(d, g, [(r*2.34, h+.9), (r*2.34, h+2.2)], c["rider"], 20)
        lathe(p, g, [(r*1.2, seat-.7), (r*2.6, seat-.5), (r*2.8, seat+.1), (r*2.6, seat+.8), (r*1.2, seat+1.1)], c["navy"], 28); N = int(2*np.pi*r*2.9/.62)
        for i in range(N): t = 2*np.pi*i/N; v = np.array([np.cos(t), np.sin(t)]); box(d, Frame(np.array(g)+v*r*2.95, (-v[1], v[0])), 0, 0, seat-1.3, seat+.3, .22, .24, c["rider"] if i % 2 else c["gildc"])
        B.append((np.array(g)+np.array([[-1, -1], [1, -1], [1, 1], [-1, 1]])*r*1.1, -1, h+3))
    drop(tuple(mid(I[19])), 66, 1.35, 9.0, "white", "navy"); drop(tuple(mid(I[8])), 34, .85, 20.0, "white", "white")
    g = mid(I[7]); lathe(p, g, [(5.0, -2), (5.0, .5), (0, .5)], c["stair"], 28); lathe(p, g, [(.5, .5), (.5, 5.6)], c["gildc"], 14); lathe(p, g, [(6.0, 4.7), (6.1, 5.3), (3.2, 7.2), (.3, 8.6), (.05, 10)], c["purpr"], 28, 40)   # 회전목마
    for t in np.linspace(0, 2*np.pi, 13)[:-1]: v = g+np.array([np.cos(t), np.sin(t)])*4.3; tube(d, [(v[0], .5, v[1]), (v[0], 4.9, v[1])], .05, c["gildc"], 5); box(d, Frame(v, (-np.sin(t), np.cos(t))), 0, 0, 1.5, 2.3, .6, .18, c["white"])
    # 자이로스윙: 다리 여섯과 큰 원판
    g = mid(I[15]); a1 = np.array([.52, .85]); b1 = np.array([-.85, .52]); H = 19.0
    for s_ in (-1, 1):
        hub = g+a1*3.6*s_
        for w in (-1, 1): e_ = g+a1*6.2*s_+b1*8.4*w; tube(p, [(e_[0], -1.5, e_[1]), (hub[0], H, hub[1])], .52, c["white"], 12)
        box(p, Frame(hub, a1), 0, 0, H-.9, H+.9, .8, 1.5, c["white"])
    tube(p, [(g[0]-a1[0]*4, H, g[1]-a1[1]*4), (g[0]+a1[0]*4, H, g[1]+a1[1]*4)], .55, c["navy"], 14); sw = g+b1*0; tube(p, [(g[0], H, g[1]), (sw[0], 4.0, sw[1])], .38, c["rider"], 12); lathe(p, sw, [(.6, 4.4), (3.6, 3.2), (4.2, 2.7), (3.6, 2.3), (.4, 2.6)], c["white"], 32); lathe(p, g, [(7.0, -2), (7.0, .25), (0, .25)], c["stair"], 32)
    for t in np.linspace(0, 2*np.pi, 33)[:-1]: v = np.array([np.cos(t), np.sin(t)]); box(d, Frame(sw+v*4.35, (-v[1], v[0])), 0, 0, 1.7, 3.2, .30, .28, c["rider"] if int(t*5.1) % 2 else c["gildc"])
    # 하늘색 롤러코스터: 바위산에서 성 뒤를 돌아 섬 동쪽으로, 다시 돌아온다
    K = np.array([(15470, 1822, 12), (15480, 1799, 19), (15506, 1786, 9), (15526, 1801, 13), (15541, 1790, 20), (15562, 1786, 9), (15590, 1797, 12), (15609, 1815, 19), (15607, 1840, 8), (15592, 1856, 14), (15572, 1853, 8), (15553, 1845, 12), (15537, 1850, 7), (15518, 1852, 13), (15497, 1866, 8), (15480, 1861, 14), (15463, 1850, 20)], float)
    from scipy.interpolate import CubicSpline
    Q = np.vstack([K, K[:1]]); s_ = np.r_[0, np.cumsum(np.hypot(*np.diff(Q[:, :2], axis=0).T))]; cs = CubicSpline(s_, Q, bc_type="periodic"); n = int(s_[-1]/2.2); u = np.linspace(0, s_[-1], n+1); X = cs(u); X[:, :2] -= O; D = cs(u, 1)[:, :2]; D /= np.hypot(D[:, 0], D[:, 1])[:, None]; N2 = np.stack([-D[:, 1], D[:, 0]], 1)
    for e_ in (-.62, .62): tube(p, [(x+k0*e_, y, z+k1*e_) for (x, z, y), (k0, k1) in zip(X, N2)], .13, c["coast"], 6)
    tube(p, [(x, y-.62, z) for x, z, y in X], .24, c["coast"], 6)
    for i in range(0, n, 1): (x, z, y), (k0, k1) = X[i], N2[i]; tube(d, [(x-k0*.62, y, z-k1*.62), (x, y-.62, z), (x+k0*.62, y, z+k1*.62)], .06, c["coast"], 4)
    for i in range(0, n, 5): x, z, y = X[i]; tube(p, [(x, -2.0, z), (x, y-.6, z)], .24, c["coast"], 8)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[([tuple(np.array(k)+O) for k in P_], y0, y1) for P_, y0, y1 in B], gone=[])

@make
def lotteworld():
    """롯데월드 어드벤처: 윤곽은 지도, 벽 높이 30, 유리 둥근 지붕 마루 43 (항공 사진 lo_94에서 어림). 흰 벽에 붉은 세로 창, 청록 처마, 남쪽 위에 붉은 큰 글자"""
    P = np.array(json.load(open("/home/user/geo-work/lotteworld.json"))["hall"]); O = np.array([15360., 1580.]); g = shapely.simplify(shapely.Polygon(P-O).buffer(0), .5); p, d = Part(), Part(); c = C; H = 30.0; Q = ccw(np.array(g.exterior.coords)[:-1]); u0 = 0.0
    ang = np.radians(-17.3); f = Frame((0, 0), (np.cos(ang), np.sin(ang)))   # 긴 쪽
    for i in range(len(Q)):
        A, E = Q[i], Q[(i+1) % len(Q)]; L = np.hypot(*(E-A)); t = (E-A)/L; o = np.array([t[1], -t[0]]); w = (A+E)/2+O; stone = w[0] > 15462 and w[1] > 1598   # 남동쪽 별관은 베이지 돌
        if stone:
            punched(p, A, E, -4, 21, [(s-.9, s+.9, y0, y1, .5, c["sash"]) for y0, y1 in ((.6, 4.6), (7.2, 10.6), (13.0, 16.6)) for s in np.arange(2.6, L-1.8, 4.2)], c["stoneb"], c["stoneb"], u0); u0 += L; continue
        S = np.arange(4.0, L-3.2, 8.4) if L > 9 else []; S = S+(L-(S[0]+S[-1]))/2 if len(S) else S
        punched(p, A, E, -4, H, [(s-1.15, s+1.15, 5.5, H-6.0, .55, c["redgl"]) for s in S]+[(s-3.4, s+3.4, .2, 4.0, .9, c["backgl"]) for s in S], c["whitep"], c["whitep"], u0); u0 += L
        for s in S:   # 창 위의 붉은 부채 장식
            e = A+t*s+o*.16
            for k in (-1, 0, 1): quad(d, (e[0]-t[0]*.35, H-5.4, e[1]-t[1]*.35), (e[0]+t[0]*.35, H-5.4, e[1]+t[1]*.35), (e[0]+t[0]*(.8+1.5*k), H-2.6, e[1]+t[1]*(.8+1.5*k)), (e[0]+t[0]*(-.8+1.5*k), H-2.6, e[1]+t[1]*(-.8+1.5*k)), c["rider"], [(0, 0), (1, 0), (1, 1), (0, 1)], [o[0], 0, o[1]])
        box(p, Frame((A+E)/2, t), 0, 0, H-1.0, H+.5, L/2+.3, .45, c["tealr"])
    low = shapely.box(100, 14, 300, 200); body = g.difference(low); lid(p, body, H, c["roofl"]); lid(p, g.intersection(low), 21, c["roofc"])
    for y in ((H+.02),): pass
    # 유리 둥근 지붕
    C0 = np.array([15325., 1590.])-O; fr = Frame(C0, f.a); hu, hw = 98.0, 37.0; us, ws = np.linspace(-1, 1, 41), np.linspace(-1, 1, 17); W, U_ = np.meshgrid(ws, us, indexing="ij"); fall = np.clip((1-np.abs(U_))/.22, 0, 1)**.55; Y = H+13.0*np.sqrt(np.clip(1-W**2, 0, 1))**.9*fall; XY = fr(U_*hu, W*hw); V = np.stack([XY[..., 0], Y, XY[..., 1]], -1)
    grid(p, V, np.stack([U_*hu, W*hw*1.1], -1), c["vault"], [0, 1, 0], 60)
    for u in np.linspace(-.97, .97, 34): k = float(np.clip((1-abs(u))/.22, 0, 1)**.55); pts = [(*fr(u*hu, w*hw),) for w in ws]; tube(d, [(x, H+.12+13.0*np.sqrt(max(1-w*w, 0))**.9*k, z) for (x, z), w in zip(pts, ws)], .16, c["tealr"], 5)
    # 붉은 큰 글자
    s0 = np.array([15345., 1666.])-O; t = np.array(f.a); letters(p, "LOTTE WORLD", (s0[0], H+5.0, s0[1]), t, 5.6, .7, c["redl"]); 
    for s_ in np.linspace(-24, 24, 13): e = s0+t*s_-np.array([-t[1], t[0]])*.3; tube(d, [(e[0], H, e[1]), (e[0], H+8.2, e[1])], .10, c["steel"], 5)
    [tube(d, [(*(s0-t*25)[:1], y, (s0-t*25)[1]), ((s0+t*25)[0], y, (s0+t*25)[1])], .09, c["steel"], 5) for y in (H+1.6, H+4.8, H+8.0)]
    out = shapely.simplify(g, 2.0); pc = [np.array(q.exterior.coords)[:-1] for q in shapely.get_parts(shapely.constrained_delaunay_triangles(out))]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[([tuple(k+O) for k in ccw(q)], -4, 21 if q.mean(0)[0] > 105 and q.mean(0)[1] > 20 else H) for q in pc], gone=[])

def path(P, r, step):
    """꺾인 길을 반지름 r로 둥글려 step 간격으로 다시 나눈다 → 점, 바깥 법선(진행 방향의 왼쪽), 거리"""
    P = np.asarray(P, float); Q = [P[0]]
    for a, b, c in zip(P[:-2], P[1:-1], P[2:]):
        u, v = (a-b)/np.hypot(*(a-b)), (c-b)/np.hypot(*(c-b)); k = min(r, .45*np.hypot(*(a-b)), .45*np.hypot(*(c-b))); Q += [(b+u*k)*(1-t)**2+2*b*t*(1-t)+(b+v*k)*t*t for t in np.linspace(0, 1, 7)]
    Q = np.array(Q+[P[-1]]); s = np.r_[0, np.cumsum(np.hypot(*np.diff(Q, axis=0).T))]; n = max(int(round(s[-1]/step)), 1); u = np.linspace(0, s[-1], n+1); X = np.stack([np.interp(u, s, Q[:, 0]), np.interp(u, s, Q[:, 1])], 1)
    T_ = np.gradient(X, axis=0); T_ /= np.hypot(*T_.T)[:, None]; return X, np.stack([T_[:, 1], -T_[:, 0]], 1), u
def strip(p, X, N, y0, y1, m, k0=0.0, k1=None, u=None, seg=1):
    """길을 따라 세운 면: 아래는 k0, 위는 k1만큼 바깥으로"""
    k1 = k0 if k1 is None else k1; Y = np.linspace(y0, y1, seg+1); K = np.linspace(k0, k1, seg+1); u = np.r_[0, np.cumsum(np.hypot(*np.diff(X, axis=0).T))] if u is None else u
    P = np.stack([np.stack([X[:, 0]+N[:, 0]*k, np.full(len(X), y), X[:, 1]+N[:, 1]*k], -1) for y, k in zip(Y, K)]); grid(p, P, np.stack([np.broadcast_to(u, P.shape[:2]), np.broadcast_to(Y[:, None], P.shape[:2])], -1), m, np.broadcast_to(np.stack([N[:, 0], 0*N[:, 0], N[:, 1]], -1), P.shape), 40)
def shelf(p, X, N, k0, k1, y, m, up=True):
    P = np.stack([np.stack([X[:, 0]+N[:, 0]*k, np.full(len(X), y), X[:, 1]+N[:, 1]*k], -1) for k in (k0, k1)]); grid(p, P, P[..., [0, 2]], m, [0, 1 if up else -1, 0], 30)
def between(P, i, j): return P[i:j+1] if j >= i else np.vstack([P[i:], P[:j+1]])
def sills(g, name, d0=.35, h=4.6):
    """문 자리마다 외벽에 뚫을 구멍: 변 (a, b) → [(u0, u1, y0, y1, 깊이, 재질)]"""
    import jamsil as J; out = []
    for x, z, w in J.DOORS[name]: q, t, o = J.edge(g, x, z); out.append((q, t, o, w))
    return out
def doorway(p, d, O, q, t, o, w, h, m, deep=1.2):
    """문: 양옆 기둥과 상인방, 앞으로 내민 유리 차양"""
    f = Frame(q-O, t); s = 1 if (f.b@o) > 0 else -1
    for e in (-1, 1): box(p, f, e*(w/2+.35), s*.1, 0, h+.5, .35, .55, m)
    box(p, f, 0, s*.1, h, h+.9, w/2+.7, .6, m); box(p, f, 0, s*2.2, h+.25, h+.42, w/2+1.6, 2.1, c_("fin"), c_("fin"), c_("soffit"))
    for e in (-1, 1): d.tube([[*f(e*(w/2+1.2), s*.4)[:1], h+2.6, f(e*(w/2+1.2), s*.4)[1]], [*f(e*(w/2+1.2), s*4.0)[:1], h+.45, f(e*(w/2+1.2), s*4.0)[1]]], .06, c_("steel"), 6)
def c_(n): return C[n]
def skirt(g, O, name, h=3.0, thick=.5):
    """걸어 들어가는 건물: 문 자리만 비운 얇은 벽을 충돌 윤곽으로 준다"""
    import jamsil as J; L = shapely.LineString(np.array(g.exterior.coords)); gap = [shapely.Point(J.edge(g, x, z)[0]).buffer(w/2+.15, cap_style="flat") for x, z, w in J.DOORS[name]]; L = L.difference(shapely.union_all(gap)); out = []
    for q in shapely.get_parts(L):
        A = np.array(q.coords)
        for a, b in zip(A[:-1], A[1:]):
            if np.hypot(*(b-a)) > .05: out.append([tuple(v) for v in ccw(np.array(shapely.LineString([a, b]).buffer(thick/2, cap_style="square").exterior.coords)[:-1])])
    return out

@make
def lottemall():
    """롯데월드몰. 서쪽 동(에비뉴엘): 사진 lo_100의 접힌 흰 판을 엮은 외벽(한 칸 3 m, 처마 41), 위로 물러난 세로 골 흰 띠 57, 남쪽은 짙은 유리 / 동쪽 동: 사진 lo_94의 둥근 금속 지붕(마루 76)과 반원 창, 금빛 유리, 엇갈린 돌판의 둥근 건물 78"""
    import jamsil as J; O = np.array([15790., 1350.]); c = C; p, d = Part(), Part(); Y0 = J.Y["west"]; B = []
    # ---- 서쪽 동
    P = ccw(np.array(J.WEST.exterior.coords)[:-1]); near = lambda x, z: int(np.hypot(P[:, 0]-x, P[:, 1]-z).argmin()); ia, ib = near(15676.3, 1475.7), near(15740., 1306.6); W = between(P, ia, ib); W = W if np.hypot(*(W[0]-P[ia])) < 1 else W[::-1]
    E = 41.0; X, N, u = path(W-O, 7.0, 3.0); n = len(X)-1; rows = 12; hh = (E-5.0)/rows; e = .24
    strip(p, X, N, 4.6, E, c["weaved"], -.45)
    V = np.zeros((rows+1, n+1, 2, 3))   # [줄, 칸, (먼저/나중), xyz]: 짝수 자리는 위아래로, 홀수 자리는 옆으로 벌어진다
    T_ = np.stack([-N[:, 1], N[:, 0]], 1)
    def corner(i, j, sx, sy):
        even = (i+j) % 2 == 0; out = .42 if even else .0; y = 5.0+hh*j+(sy*e if even and 0 < j < rows else 0); q = X[i]+N[i]*out+T_[i]*(0 if even or i in (0, n) else sx*e); return [q[0], y, q[1]]
    tr, uv = [], []
    for j in range(rows):
        for i in range(n):
            a, b, c2, d2 = corner(i, j, 1, 1), corner(i+1, j, -1, 1), corner(i+1, j+1, -1, -1), corner(i, j+1, 1, -1); U = [(u[i], 5+hh*j), (u[i+1], 5+hh*j), (u[i+1], 5+hh*(j+1)), (u[i], 5+hh*(j+1))]; o = np.array([N[i][0], 0, N[i][1]])
            for t3 in (((0, 1, 2), (0, 2, 3)) if (i+j) % 2 == 0 else ((1, 2, 3), (1, 3, 0))):
                A = np.array([(a, b, c2, d2)[k] for k in t3]); W3 = [U[k] for k in t3]
                if np.cross(A[1]-A[0], A[2]-A[0])@o < 0: A, W3 = A[::-1], W3[::-1]
                tr.append(A); uv.append(W3)
    p.tris(np.array(tr), c["weave"], np.array(uv), 2)
    holes = sills(J.WEST, "west")
    def base(poly, y0, y1, H, m, name):   # 유리 저층부: 문 자리를 비운다
        Q = ccw(np.array(poly.exterior.coords)[:-1])
        for a, b in zip(Q, np.roll(Q, -1, 0)):
            L = np.hypot(*(b-a)); t = (b-a)/L; hs = [((q-a)@t-w/2, (q-a)@t+w/2, y0, 4.3, .0, None) for q, tt, o, w in H if abs((q-a)@np.array([t[1], -t[0]])) < .2 and -.1 < (q-a)@t < L+.1]
            punched(p, a-O, b-O, y0, y1, hs, m)
    base(J.WEST, -1.2, 4.6, holes, c["mallg"], "west"); shelf(p, X, N, -.6, .75, 5.0, c["fin"]); shelf(p, X, N, -.6, .75, 4.55, c["soffit"], False); strip(p, X, N, 4.55, 5.0, c["fin"], .75)
    # 처마 위: 물러난 세로 골 띠와 지붕
    shelf(p, X, N, -3.6, .5, E, c["roofc"]); strip(p, X, N, E-.9, E+.15, c["fin"], .52); strip(p, X, N, E, 57.0, c["ribw"], -3.4, -5.6)
    for i in range(0, len(X), 1): q0, q1 = X[i]-N[i]*3.25, X[i]-N[i]*5.45; d.tube([[q0[0], E, q0[1]], [q1[0], 57, q1[1]]], .10, c["fin"], 4)
    for i in range(0, len(X)-1): a, b = X[i]+N[i]*.2, X[i+1]+N[i+1]*.2; d.tube([[a[0], E+1.15, a[1]], [b[0], E+1.15, b[1]]], .04, c["steel"], 5); d.tube([[a[0], E, a[1]], [a[0], E+1.15, a[1]]], .03, c["steel"], 4)
    top = J.WEST.buffer(-5.6, join_style="mitre"); lid(p, shapely.transform(top, lambda q: q-O), 57.0, c["roofc"])
    # 남쪽과 탑 쪽
    R = between(P, ib, ia); R = R if np.hypot(*(R[0]-P[ib])) < 1 else R[::-1]
    for a, b in zip(R[:-1], R[1:]):
        L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); south = np.hypot(*((a+b)/2-[15695.5, 1463.3])) < 4
        if not south: wall(p, [a-O, b-O], 4.6, 57.0, c["mallg"] if L > 6 else c["ribw"], closed=False); [quad(d, *[(q[0]+o[0]*k, y, q[1]+o[1]*k) for q, y, k in ((a-O, y0, .12), (b-O, y0, .12), (b-O, y0+.7, .12), (a-O, y0+.7, .12))], c["fin"], [(0, 0), (L, 0), (L, .7), (0, .7)], [o[0], 0, o[1]]) for y0 in np.arange(9, 56, 5.2)]; continue
        # 사진의 남쪽 얼굴: 흰 틀, 층마다 밝은 띠가 있는 짙은 유리, 위에 흰 띠와 붉은 글자
        fr = Frame(a-O, t); s = 1 if fr.b@o > 0 else -1; wall(p, [a-O, b-O], 4.6, 41, c["mallg"], closed=False)
        for y0 in np.arange(9.0, 40, 5.0): box(p, fr, L*.40, s*.15, y0, y0+1.1, L*.36, .22, c["fin"])
        box(p, fr, L*.885, s*.5, 4.6, 43.5, L*.115, .9, c["ribw"]); box(p, fr, 1.0, s*.4, 4.6, E, 1.0, .7, c["ribw"]); box(p, fr, L*.44, s*-1.0, 41, 57.0, L*.44, 1.9, c["ribw"]); mid = a-O+t*L*.44+o*1.0
        letters(p, "LOTTE WORLD MALL", (mid[0], 52.4, mid[1]), [-o[1], o[0]], 2.7, .35, c["redl"])
    for q, t, o, w in holes: doorway(p, d, O, q, t, o, w, 4.3, c["fin"])
    q, t, o, w = holes[1]; f = Frame(q-O, t); s = 1 if f.b@o > 0 else -1; [box(p, f, 0, s*(k*.4+.2), -1.4, -.15*k-.012, 4.6, .2, c["fin"]) for k in range(5)]   # 남쪽 문밖 계단 다섯 단
    # 서북쪽 모서리의 풀빛 유리 차양과 비스듬한 쇠기둥
    q, t, o, w = holes[0]; f = Frame(q-O, t); s = 1 if f.b@o > 0 else -1; us = np.linspace(-15, 15, 17); arch = lambda x: 5.2+2.3*(1-(x/15)**2)
    grid(p, np.array([f(us, np.full(17, s*k), arch(us)-(.9 if k > 5 else 0)) for k in (.5, 6.4)]), np.array([np.stack([us, np.full(17, k)], -1) for k in (0, 6.)]), c["canopy"], [0, 1, 0], 40); grid(p, np.array([f(us, np.full(17, s*k), arch(us)-(1.0 if k > 5 else .1)) for k in (.5, 6.4)]), np.array([np.stack([us, np.full(17, k)], -1) for k in (0, 6.)]), c["canopy"], [0, -1, 0], 40)
    for k in (.5, 6.4): p.tube([list(f(x, s*k, arch(x)-(.95 if k > 5 else .05))) for x in us], .16, c["fin"], 6)
    for x in np.arange(-13.5, 14, 4.5): [p.tube([list(f(x+g*.3, s*5.9, -.4)), list(f(x+g*2.0, s*5.9, arch(x+g*2.0)-.95))], .13, c["greenst"], 8) for g in (-1, 1)]
    B += [(r, Y0-J.Y["west"]-2, 7.0) for r in skirt(J.WEST, O, "west")]+[([tuple(v) for v in ccw(np.array(h.exterior.coords)[:-1])], 20.5, 57) for h in shapely.get_parts(shapely.constrained_delaunay_triangles(J.WEST))]
    # ---- 동쪽 동 (바닥 높이가 서쪽보다 dy 높다)
    dy = J.Y["mall"]-Y0; HO = shapely.transform(J.HALL, lambda q: q-O); DO = shapely.transform(J.DRUM, lambda q: q-O); NO = shapely.transform(J.NORTH, lambda q: q-O); MO = shapely.transform(J.MALL, lambda q: q-O)
    Q = ccw(np.array(HO.exterior.coords)[:-1]); near = lambda x, z: int(np.hypot(Q[:, 0]+O[0]-x, Q[:, 1]+O[1]-z).argmin()); tip, sw, se, ne = near(15818, 1319), near(15861, 1366), near(15935, 1331), near(15883, 1283)
    south = between(Q, se, sw) if ((se-sw) % len(Q)) > ((sw-se) % len(Q)) else between(Q, sw, se)[::-1]
    edge = shapely.LineString(np.vstack([Q[ne:ne+1], between(Q, *sorted((ne, sw)))]) if False else np.array([[15883, 1283], [15903, 1286], [15917, 1297], [15928, 1314], [15935.5, 1330], [15928, 1340], [15895, 1355], [15861, 1366]])-O)
    r0, y0, y1 = 27.0, 40.0, 76.0+dy
    def Hs(x, z):   # 껍질의 높이: 남쪽과 동쪽 벽에서 둥글게 올라간다
        k = np.clip(shapely.distance(shapely.points(x, z), edge)/r0, 0, 1); return y0+(y1-y0)*np.sqrt(np.clip(1-(1-k)**2.4, 0, 1))**(1/1.1)
    # 지붕 껍질: 격자를 윤곽으로 자른다
    x0_, z0_, x1_, z1_ = HO.bounds; T3 = []; st = 2.2
    rings_ = [HO.buffer(-k, quad_segs=6) for k in (0, .12, .5, 1.2, 2.4, 4.2, 6.6, 9.8, 14, 19, 25, 32)]
    for A_, B_ in zip(rings_, rings_[1:]+[None]):
        g = A_.segmentize(3.0) if B_ is None or B_.is_empty else A_.segmentize(3.0).difference(B_.segmentize(3.0))
        if g.is_empty or A_.is_empty: continue
        T3 += [np.array(t.exterior.coords)[:3] for t in shapely.get_parts(shapely.constrained_delaunay_triangles(g))]
    T3 = np.array(T3); H3 = Hs(T3[..., 0], T3[..., 1]); V3 = np.stack([T3[..., 0], H3, T3[..., 1]], -1); nn = np.cross(V3[:, 1]-V3[:, 0], V3[:, 2]-V3[:, 0])[:, 1]; V3[nn < 0] = V3[nn < 0][:, ::-1]; T3[nn < 0] = T3[nn < 0][:, ::-1]; ax = np.array([.913, -.408]); p.tris(V3, c["shell"], np.stack([T3@ax, V3[..., 1]*.6+T3@np.array([.408, .913])*.8], -1), 60)
    hole = sills(J.MALL, "mall")
    for i in range(len(Q)):
        a, b = Q[i], Q[(i+1) % len(Q)]; L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); k = max(int(L/3), 1); m = (a+b)/2+O; w_ = shapely.distance(shapely.points(*((a+b)/2)), edge) < 1.5
        S_ = a+t*np.linspace(0, L, k+1)[:, None]; Ht = Hs(S_[:, 0], S_[:, 1]); hs = [((q-O-a)@t-w/2, (q-O-a)@t+w/2, -1.2+dy, 4.3+dy, 0, None) for q, tt, oo, w in hole if abs((q-O-a)@o) < .3 and -.1 < (q-O-a)@t < L+.1]
        punched(p, a, b, -1.2+dy, 9.0, hs, c["mallg"]); us = np.linspace(0, L, k+1)
        if w_: quad(p, (a[0], 9, a[1]), (b[0], 9, b[1]), (b[0], y0, b[1]), (a[0], y0, a[1]), c["goldg"], [(0, 9), (L, 9), (L, y0), (0, y0)], [o[0], 0, o[1]])
        P2 = np.array([np.stack([S_[:, 0], np.full(k+1, y0 if w_ else 9.0), S_[:, 1]], -1), np.stack([S_[:, 0], Ht, S_[:, 1]], -1)]); grid(p, P2, np.stack([np.broadcast_to(us, (2, k+1)), P2[..., 1]], -1), c["shell"] if w_ else c["mallg"], [o[0], 0, o[1]], 30)
        # 껍질의 두꺼운 테두리
        if not w_:
            for x in range(k): p.tube([[S_[x][0], Ht[x], S_[x][1]], [S_[x+1][0], Ht[x+1], S_[x+1][1]]], .55, c["aluu"], 8)
            for y_ in np.arange(14, 74, 6.2):
                if y_ < Ht.min()-2: box(p, Frame(a, t), L/2, 0, y_, y_+.5, L/2, .25, c["fin"])
    # 남쪽 얼굴: 금빛 유리 위의 큰 판과 반원 창 (사진 lo_94)
    A_, B_ = np.array([15895., 1355.])-O, np.array([15928., 1340.])-O; A0 = np.array([15861., 1366.])-O; t = (B_-A0)/np.hypot(*(B_-A0)); o = np.array([-t[1], t[0]]); o = o if o@np.array([.4, .9]) > 0 else -o; L = np.hypot(*(B_-A0)); fs = Frame(A0, t); s = 1 if fs.b@o > 0 else -1; bow = lambda u_: 3.0*np.sin(np.pi*np.clip(u_/L, 0, 1))*0
    edge_at = lambda u_: float(shapely.distance(shapely.Point(A0+t*u_+o*20), shapely.Polygon(HO.exterior)))
    for u0_, u1_, v0, v1 in ((1, 27, 27, 36), (47, L-1, 26, 37), (24, 46, 11, 21), (2, 21, 11, 18), (50, L-1, 11, 22)):
        k = min(20-edge_at(u_) for u_ in np.linspace(max(u0_, .5), min(u1_, L-.5), 5)); k2 = max(20-edge_at(u_) for u_ in np.linspace(max(u0_, .5), min(u1_, L-.5), 5)); box(p, fs, (u0_+u1_)/2, s*(k2+.15), v0, v1, (u1_-u0_)/2, .25, c["ribw"])
    cu = L*.60; rr = 13.0; th = np.linspace(0, np.pi, 25); prof = []
    def onshell(u_, y_):   # 껍질 위에서 높이가 y인 자리
        lo, hi = -2.0, 26.0
        base = A0+t*u_
        for _ in range(26):
            m_ = (lo+hi)/2; q = base-o*m_; inside_ = HO.contains(shapely.Point(q)); h_ = float(Hs(q[0], q[1])) if inside_ else 0.0
            if h_ < y_: lo = m_
            else: hi = m_
        return base-o*(hi-.35)
    rim = []
    for r_ in np.linspace(0, 1, 6): rim.append([np.r_[(lambda q, y_: [q[0], y_+.25, q[1]])(onshell(cu+rr*r_*np.cos(a_), y0+1.2+rr*1.15*r_*np.sin(a_)), y0+1.2+rr*1.15*r_*np.sin(a_))] for a_ in th])
    R_ = np.array(rim); grid(p, R_, np.stack([np.broadcast_to(np.linspace(0, 1, 6)[:, None]*rr*np.cos(th), R_.shape[:2]), R_[..., 1]], -1), c["mallg"], [o[0], .5, o[1]], 50); p.tube([list(q) for q in R_[-1]], .5, c["dark"], 8); p.tube([list(R_[-1][0]), list(R_[-1][-1])], .4, c["dark"], 8)
    # 북쪽 길가 동과 사이 유리
    rest = MO.difference(shapely.union_all([HO.buffer(.05), DO.buffer(.05), NO.buffer(.05)])).buffer(-.4).buffer(.4)
    for g in shapely.get_parts(rest):
        if g.area > 25:
            Z = ccw(np.array(g.exterior.coords)[:-1]); wall(p, Z, 4.6+dy, 38+dy, c["mallg"]); lid(p, g, 38+dy, c["roofc"])
            for a, b in zip(Z, np.roll(Z, -1, 0)): L_ = np.hypot(*(b-a)); punched(p, a, b, -1.2+dy, 4.6+dy, [((q-O-a)@((b-a)/L_)-w/2, (q-O-a)@((b-a)/L_)+w/2, -1.2+dy, 4.3+dy, 0, None) for q, tt, oo, w in hole if L_ > 1 and abs((q-O-a)@np.array([(b-a)[1], -(b-a)[0]])/L_) < .3 and -.1 < (q-O-a)@((b-a)/L_) < L_+.1], c["mallg"])
    Z = ccw(np.array(NO.exterior.coords)[:-1])
    for a, b in zip(Z, np.roll(Z, -1, 0)):
        L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); hs = [((q-O-a)@t-w/2, (q-O-a)@t+w/2, -1.2+dy, 4.3+dy, 0, None) for q, tt, oo, w in hole if abs((q-O-a)@o) < 1.6 and -.1 < (q-O-a)@t < L+.1]; punched(p, a, b, -1.2+dy, 6.0+dy, hs, c["mallg"])
        punched(p, a, b, 6.0+dy, 52+dy, [(s0, s1, y_, y_+5.6, .5, c["mallg"]) for y_ in np.arange(8, 46, 8.6) for s0, s1 in bays(L, 13.0, 9.6 if L > 60 else 7.0, 2.0)], c["stripw"], c["ribw"])
        if L > 60: fr = Frame((a+b)/2, t); s = 1 if fr.b@o > 0 else -1; box(p, fr, -34*s, s*.5, 20+dy, 36+dy, 13, .6, c["fin"]); mm = (a+b)/2-t*34*s+o*1.15; quad(p, *[(mm[0]+t[0]*e_*12.4, y_, mm[1]+t[1]*e_*12.4) for e_, y_ in ((-1, 20.6+dy), (1, 20.6+dy), (1, 35.4+dy), (-1, 35.4+dy))], c["led"], [(0, 0), (24.8, 0), (24.8, 14.8), (0, 14.8)], [o[0], 0, o[1]])
        if L > 60: mm = (a+b)/2+t*22*s+o*.2; letters(p, "LOTTE WORLD MALL", (mm[0], 48.4+dy, mm[1]), [-o[1], o[0]], 3.0, .4, c["redl"])
    lid(p, NO, 52+dy, c["roofc"]); prism(p, NO.difference(NO.buffer(-.5)), 52+dy, 53.3+dy, c["fin"], c["fin"])
    # 둥근 건물: 엇갈린 돌판
    Z = ccw(np.array(DO.exterior.coords)[:-1]); X, N, u = path(np.vstack([Z, Z[:1]]), 9.0, 2.0); Hd = 78+dy; rng = np.random.default_rng(7); strip(p, X, N, 6+dy, Hd-.6, c["weaved"], -.5)
    base(J.DRUM, -1.2+dy, 6+dy, [], c["mallg"], "mall"); Lp = u[-1]; nc = int(round(Lp/7.6)); w = Lp/nc; at = lambda s_: np.stack([np.interp(s_, u, X[:, 0]), np.interp(s_, u, X[:, 1])], -1); an = lambda s_: (lambda v: v/np.hypot(*v.T)[:, None])(np.stack([np.interp(s_, u, N[:, 0]), np.interp(s_, u, N[:, 1])], -1))
    for i in range(nc):
        y = 6.4+dy+(3.4 if i % 2 else 0); first = True
        if i % 2: ss = np.linspace(i*w+.15, (i+1)*w-.15, 5); strip(p, at(ss), an(ss), 6.4+dy, y-.35, c["mallg"], -.1, u=ss)
        while y < Hd-1:
            h_ = min(6.8, Hd-y-.2); ss = np.linspace(i*w+.14, (i+1)*w-.14, 5); kind = "mallg" if rng.random() < (.55 if y < 22 else .10) else "stripw"; k_ = .10+.28*rng.random() if kind == "stripw" else -.15
            strip(p, at(ss), an(ss), y, y+h_-.32, c[kind], k_, u=ss)
            if kind == "stripw": shelf(d, at(ss), an(ss), -.4, k_, y+h_-.32, c["fin"]); shelf(d, at(ss), an(ss), -.4, k_, y, c["fin"], False); [quad(d, *[(q[0], y_, q[1]) for q, y_ in ((A_, y), (B_, y), (B_, y+h_-.32), (A_, y+h_-.32))], c["fin"], [(0, 0), (1, 0), (1, 1), (0, 1)], [*(e_*np.array([-an(ss[k:k+1])[0][1], 0]))[:1], 0, e_*an(ss[k:k+1])[0][0]]) for k, e_ in ((0, -1), (4, 1)) for A_, B_ in [(at(ss[k:k+1])[0]-an(ss[k:k+1])[0]*.4, at(ss[k:k+1])[0]+an(ss[k:k+1])[0]*k_)]]
            y += h_
    lid(p, DO, Hd-.6, c["roofc"]); strip(p, X, N, Hd-1.2, Hd+1.0, c["fin"], .35); strip(p, X[::-1], -N[::-1], Hd-1.2, Hd+1.0, c["fin"], .3)
    k = int(np.argmin(np.abs(at(np.linspace(0, Lp, 400))@np.array([.35, .94])-(at(np.linspace(0, Lp, 400))@np.array([.35, .94])).max()))); s_ = np.linspace(0, Lp, 400)[k]; q, o = at(np.array([s_]))[0], an(np.array([s_]))[0]; letters(p, "LOTTE", (q[0]+o[0]*.8, Hd-8, q[1]+o[1]*.8), [-o[1], o[0]], 3.4, .4, c["redl"])
    # 옥상의 기계실과 환풍기
    for g, y_ in ((DO.buffer(-12), Hd-.6), (NO.buffer(-5), 52+dy), (shapely.transform(J.WEST, lambda q: q-O).buffer(-11), 57.0)):
        for q in [np.array(g.representative_point().coords[0])]+[np.array([x_, z_]) for x_, z_ in rng.uniform(g.bounds[:2], g.bounds[2:], (40, 2)) if g.contains(shapely.Point(x_, z_))][:9]: fr = Frame(q, (.913, -.408)); box(p, fr, 0, 0, y_, y_+rng.uniform(1.6, 3.6), rng.uniform(1.5, 4), rng.uniform(1.2, 2.6), c["alu"], c["roofc"])
    for q, t, o, w in hole:
        n0 = len(p.t); doorway(p, d, O, q, t, o, w, 4.3, c["fin"])
        for k in range(n0, len(p.t)): p.t[k] = p.t[k]+np.array([0, dy, 0])
    B += [(r, dy-2, 7.0+dy) for r in skirt(J.MALL, O, "mall")]+[([tuple(v) for v in ccw(np.array(h.exterior.coords)[:-1])], 27+dy, y_) for g, y_ in ((J.HALL, 70), (J.DRUM, Hd), (J.NORTH, 52+dy)) for h in shapely.get_parts(shapely.constrained_delaunay_triangles(g))]
    return dict(at=O, parts={"": p, "_d": d}, id=0, y=Y0, blocks=B, gone=[])

@make
def lottedept():
    """롯데백화점 잠실점: 지도 윤곽, 12층 48 m. 아이보리 세로 골 판이 휘어 돌고 1~2층은 유리 / 롯데호텔월드: 지도의 볼록 렌즈 평면, 129 m. 흰 옆벽 가운데의 짙은 홈, 꼭대기의 둥근 라운지 (사진 lo_94)"""
    import jamsil as J; O = np.array([15470., 1480.]); c = C; p, d = Part(), Part(); H = 48.0; g = shapely.transform(J.DEPT, lambda q: q-O); Z = ccw(np.array(g.exterior.coords)[:-1]); hole = sills(J.DEPT, "dept"); u0 = 0
    for a, b in zip(Z, np.roll(Z, -1, 0)):
        L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); hs = [((q-O-a)@t-w/2, (q-O-a)@t+w/2, -2.4, 4.3, 0, None) for q, tt, oo, w in hole if abs((q-O-a)@o) < .3 and -.1 < (q-O-a)@t < L+.1]; out = shapely.Point((a+b)/2+O+o*3); hid = shapely.Polygon(json.load(open("/home/user/geo-work/lotteworld.json"))["hall"]).contains(out)
        punched(p, a, b, -2.4, 9.0, hs, c["mallg"], None, u0); wall(p, [a, b], 9.0, H, c["ribw"], closed=False, u0=u0)
        if not hid:
            fr = Frame((a+b)/2, t); s = 1 if fr.b@o > 0 else -1; box(p, fr, 0, s*.35, 8.6, 9.7, L/2+.25, .5, c["fin"], c["fin"], c["soffit"]); box(p, fr, 0, s*.25, H-1.2, H+.8, L/2+.2, .4, c["fin"])
            for x in np.arange(.45, L-.2, .9): q = a+t*x+o*.16; box(d, Frame(q, t), 0, 0, 9.7, H-1.2, .10, .16, c["ribw"])
            for y in np.arange(13.6, H-3, 3.9): box(d, fr, 0, s*.02, y, y+.12, L/2, .06, c["fin"])
            if L > 12.5: box(p, fr, 0, s*.30, 14, 40, min(L*.16, 3.0), .30, c["mallg"])
        u0 += L
    lid(p, g, H, c["roofc"])
    q, t, o = J.edge(J.DEPT, 15464., 1427.); mm = q-O+o*.9; letters(p, "롯데백화점", (mm[0], 43.2, mm[1]), [-o[1], o[0]], 2.4, .35, c["redl"]); q, t, o = J.edge(J.DEPT, 15502., 1451.); mm = q-O+o*.9; letters(p, "LOTTE", (mm[0], 43.2, mm[1]), [-o[1], o[0]], 2.6, .35, c["redl"])
    for q, t, o, w in hole: doorway(p, d, O, q, t, o, w, 4.3, c["fin"])
    # 호텔
    Ht = 129.0; hp = shapely.transform(outline_part(15502, 1551, 1386), lambda q: q-O); hp = shapely.simplify(hp.buffer(0), .4); r = hp.minimum_rotated_rectangle; R = np.array(r.exterior.coords)[:4]; e0, e1 = R[1]-R[0], R[2]-R[1]; ax = e0 if np.hypot(*e0) > np.hypot(*e1) else e1; ax = ax/np.hypot(*ax); cc = np.array(r.centroid.coords[0]); lon = max(np.hypot(*e0), np.hypot(*e1)); Z = ccw(np.array(hp.exterior.coords)[:-1]); u0 = 0
    for a, b in zip(Z, np.roll(Z, -1, 0)):
        L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); end = abs(((a+b)/2-cc)@ax) > lon*.40
        if end: wall(p, [a, b], -2, Ht, c["stripw"], closed=False, u0=u0)
        else: punched(p, a, b, -2, Ht, [(s0, s1, y, y+2.0, .25, c["sash"]) for y in np.arange(12, Ht-8, 3.55) for s0, s1 in bays(L, 2.6, 1.9, .1)], c["stripw"], None, u0)
        u0 += L
    lid(p, hp, Ht, c["roofc"])
    for e in (-1, 1): q = cc+ax*e*(lon/2-.2); box(p, Frame(q, ax), 0, 0, 6, Ht-10, .7, 1.6, c["gdark"])
    lathe(p, tuple(cc), [(9.6, Ht), (9.6, Ht+1.0), (10.6, Ht+1.6), (10.6, Ht+5.2), (9.8, Ht+6.2), (0, Ht+6.8)], c["stripw"], 40, 20); lathe(p, tuple(cc), [(10.7, Ht+2.2), (10.7, Ht+4.4)], c["gdark"], 40, 40)
    q = cc+ax*(lon*.2); d.tube([[q[0], Ht, q[1]], [q[0], Ht+16, q[1]]], .16, c["steel"], 8)
    B = [(r, -3, 7.0) for r in skirt(J.DEPT, O, "dept")]+[([tuple(v) for v in ccw(np.array(h.exterior.coords)[:-1])], 14, H) for h in shapely.get_parts(shapely.constrained_delaunay_triangles(J.DEPT))]+[([tuple(np.array(v)+O) for v in Z], -3, Ht)]
    return dict(at=O, parts={"": p, "_d": d}, id=0, y=J.Y["dept"], blocks=B, gone=[])
def outline_part(x, z, area, table="building_part"):
    import duckdb; from common import ll; lo, la = 126.9245+x/88290, 37.5255-z/110950
    for (g,) in duckdb.connect().sql(f"select geometry from '/home/user/geo-raw/{table}.parquet' where bbox.xmin<{lo+.0008} and bbox.xmax>{lo-.0008} and bbox.ymin<{la+.0008} and bbox.ymax>{la-.0008}").fetchall():
        g = shapely.transform(shapely.from_wkb(bytes(g)), lambda p: np.stack(ll(p[:, 0], p[:, 1]), 1))
        if abs(g.area-area) < 25: return max(shapely.get_parts(g), key=lambda q: q.area)

for f_ in ("landmarks_more.py", "landmarks_new.py", "landmarks_city.py", "landmarks_west.py", "landmarks_rest.py"): exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), f_)).read(), f_, "exec"))
def job(n):
    f = CACHE+n+".pkl"; r = M[n](); o = {}
    B = {k: q.bake() for k, q in r["parts"].items() if q.t}
    for k, v in B.items():
        s = shade(v, [w for j, w in B.items() if j == ""] if k else (), rays=40, lift=.02) if k != "_j" else (np.c_[v[0], np.full(len(v[0]), 255)], v[1]); o[k] = s
        print(f"{n+k:14s} 꼭짓점 {len(v[0]):7d} 삼각형 {len(v[1])//3:7d}", flush=True)
    r["parts"] = o; r["pal"] = [T[i] for i in range(len(T))]; pickle.dump(r, open(f, "wb"))
def stale(n):
    """재질표에 색을 끼워 넣으면 번호가 밀린다: 옛 번호로 구워 둔 건물은 다시 만든다"""
    r = pickle.load(open(CACHE+n+".pkl", "rb")); p = r.get("pal")
    return p is None or any(i >= len(p) or list(p[i]) != list(T[i]) for v, _ in r["parts"].values() for i in np.unique(v[:, 8]).astype(int))
if __name__ == "__main__":
    want = sys.argv[1:] or list(M)
    want += [n for n in M if n not in want and os.path.exists(CACHE+n+".pkl") and stale(n)]
    with Pool(min(3, len(want))) as q: q.map(job, want, 1)
    head = dict(colors=T, parts={}); blob = b""; W = []; gone = []
    for n in M:
        if not os.path.exists(CACHE+n+".pkl"): continue
        r = pickle.load(open(CACHE+n+".pkl", "rb"))
        for k, (v, i) in r["parts"].items():
            v = v.copy(); v[:, 1] += 0; head["parts"][n+k] = [len(blob), len(v), len(i)]
            blob += v[:, :8].astype("<f4").tobytes()+v[:, 8].astype("u1").tobytes()+v[:, 9].astype("u1").tobytes()+b"\0"*((-2*len(v)) % 4)+i.astype("<u4").tobytes()
        e = dict(part=n, x=round(float(r["at"][0]), 2), z=round(float(r["at"][1]), 2), id=r["id"], blocks=[[[[round(float(a), 2), round(float(b), 2)] for a, b in q], y0, y1] for q, y0, y1 in r["blocks"]])
        if r.get("y") is not None: e["y"] = r["y"]
        if r.get("clear"): e["clear"] = [[round(float(a), 2), round(float(b), 2)] for a, b in r["clear"]]
        if r.get("annex"): e["annex"] = [[round(float(v), 2) for v in q] for q in r["annex"]]
        if r.get("valley"): e["valley"] = r["valley"]
        W.append(e); gone += r["gone"]
    h = json.dumps(head).encode(); h += b" "*((-4-len(h)) % 4); open(OUT+"models/monuments.bin", "wb").write(struct.pack("<I", len(h))+h+blob); json.dump(W, open(OUT+"world/monuments.json", "w"), separators=(",", ":")); print(len(blob)//1024, "KB", len(W), "곳, 지울 건물", gone)
