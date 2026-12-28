"""거리에 놓는 물건 (가까이에서만 세운다). 스캔 모형(20_kit)과 직접 지은 것을 섞는다. 앞은 +z, 바닥 0. 이름의 차례는 clutter.rs의 NEAR와 같다.
치수(m): 실외기 .68x.79x.31 | 플라스틱 원탁 지름 .80 높이 .72 | 소주 상자 .44x.34x.26 | 파라솔 지름 2.1 높이 2.3 | X배너 .60x1.60 | 수건 건조대 .60x1.10 | 종량제 봉투 .45x.55"""
import importlib, json, pickle, struct, sys, numpy as np, trimesh
sys.argv, av = sys.argv[:1], sys.argv[1:]; sh = importlib.import_module("21_shops"); Kit, cell = sh.Kit, sh.cell; OUT = "/home/user/seoul-open-world/assets/models/clutter.bin"; METAL, GLOSS = sh.METAL, sh.GLOSS
N = {}
def make(fn): N[fn.__name__.strip("_")] = fn; return fn
def one(name, item, sc=1.0, tint=(1, 1, 1)):
    def f(r): g = Kit(); g.item(item, 0, 0, 0, 0, sc, tint); return g
    N[name] = f
@make
def ac(r):
    """벽걸이 실외기: 몸통 .80 x .56 x .30, 팬 지름 .44의 둥근 창살, 오른쪽 배관 덮개"""
    g = Kit(); w = (.60, .595, .56); d = (.018, .018, .020); X, Y, Zf = .40, .56, .15; cx, cy, R = -.10, .285, .225; y0 = .05
    n = 28; t = np.linspace(0, 2*np.pi, n+1); C = np.stack([cx+R*np.cos(t), cy+y0+R*np.sin(t)], 1); sq = np.stack([np.clip(cx+(X+.4)*np.cos(t)*1.0, -X, X), np.clip(cy+y0+(X+.4)*np.sin(t), y0, y0+Y)], 1)   # 앞판: 둥근 구멍이 난 네모
    for i in range(n): a, b_, c, e = sq[i], sq[i+1], C[i+1], C[i]; g.quad((e[0], e[1], Zf), (a[0], a[1], Zf), (b_[0], b_[1], Zf), (c[0], c[1], Zf), tint=w)
    for i in range(n): a, b_ = C[i], C[i+1]; g.quad((a[0], a[1], Zf), (b_[0], b_[1], Zf), (b_[0], b_[1], Zf-.07), (a[0], a[1], Zf-.07), tint=(.30, .30, .29))
    g.quad((cx-R, cy+y0-R, Zf-.068), (cx+R, cy+y0-R, Zf-.068), (cx+R, cy+y0+R, Zf-.068), (cx-R, cy+y0+R, Zf-.068), tint=d)
    for k in range(3):   # 날개 셋
        a = 2.1*k+.4; u, v = np.array([np.cos(a), np.sin(a)]), np.array([-np.sin(a), np.cos(a)]); P = lambda r_, s_, z: (cx+u[0]*r_+v[0]*s_, cy+y0+u[1]*r_+v[1]*s_, Zf+z); g.quad(P(.05, -.03, -.062), P(.20, -.10, -.062), P(.20, .06, -.035), P(.05, .03, -.045), tint=(.10, .10, .105))
    for q in (.045, .085, .125, .165, .205): m = 20; a = np.linspace(0, 2*np.pi, m+1); [g.tube((cx+q*np.cos(a[i]), cy+y0+q*np.sin(a[i]), Zf+.006), (cx+q*np.cos(a[i+1]), cy+y0+q*np.sin(a[i+1]), Zf+.006), .0035, (.50, .50, .48), 0, 3) for i in range(m)]
    [g.tube((cx+.04*np.cos(a), cy+y0+.04*np.sin(a), Zf+.008), (cx+(R+.01)*np.cos(a), cy+y0+(R+.01)*np.sin(a), Zf+.004), .004, (.50, .50, .48), 0, 3) for a in np.arange(8)*np.pi/4]; g.lathe(0, 0, [(0, 0), (0, 0)], 3) if False else None
    g.quad((X, y0, Zf), (X, y0, -Zf), (X, y0+Y, -Zf), (X, y0+Y, Zf), tint=w); g.quad((-X, y0, -Zf), (-X, y0, Zf), (-X, y0+Y, Zf), (-X, y0+Y, -Zf), tint=np.array(w)*.55); g.quad((-X, y0+Y, Zf), (X, y0+Y, Zf), (X, y0+Y, -Zf), (-X, y0+Y, -Zf), tint=w); g.quad((-X, y0, -Zf), (X, y0, -Zf), (X, y0, Zf), (-X, y0, Zf), tint=(.2, .2, .2)); g.quad((X, y0, -Zf), (-X, y0, -Zf), (-X, y0+Y, -Zf), (X, y0+Y, -Zf), tint=(.10, .10, .10))
    [g.quad((-X-.002, y0+.05+.045*i, -Zf+.03), (-X-.002, y0+.05+.045*i, Zf-.03), (-X-.002, y0+.07+.045*i, Zf-.03), (-X-.002, y0+.07+.045*i, -Zf+.03), tint=(.12, .12, .12)) for i in range(11)]
    g.box(X, X+.035, y0+.06, y0+.30, -.10, .04, tint=np.array(w)*.9); g.quad((.20, y0+Y-.11, Zf+.002), (.34, y0+Y-.11, Zf+.002), (.34, y0+Y-.06, Zf+.002), (.20, y0+Y-.06, Zf+.002), tint=(.10, .16, .30))
    [g.box(x-.02, x+.02, .01, .05, -.24, .19, tint=(.42, .42, .42), k=METAL) for x in (-.28, .28)]; g.tube((X+.02, .20, -.03), (X+.06, .14, -.17), .020, (.72, .71, .66), 0, 6); g.tube((X+.06, .14, -.17), (X+.06, 1.15, -.20), .022, (.72, .71, .66), 0, 6); return g
def mono(g, x, z, a, c): g.item("plastic_monobloc_chair_01", x, z, a, 0, 1, c)
@make
def patio(r):
    """편의점 앞 파라솔 탁자와 의자 셋"""
    g = Kit(); w = (.62, .62, .60); g.lathe(0, 0, [(.40, .70), (.41, .715), (.40, .73), (0, .735)], 20, tint=w); [g.tube((.24*np.cos(a), 0, .24*np.sin(a)), (.10*np.cos(a), .70, .10*np.sin(a)), .022, w, 0, 6) for a in np.arange(4)*np.pi/2+.4]
    g.tube((0, 0, 0), (0, 2.25, 0), .02, (.7, .7, .7)); g.lathe(0, 0, [(.24, 0), (.24, .06), (.05, .10)], 12, tint=(.10, .10, .11)); n = 8; c = [(.45, .03, .04), (.62, .62, .60)]
    for i in range(n):
        a, b = 2*np.pi*i/n, 2*np.pi*(i+1)/n; P = lambda q, R, y: (R*np.cos(q), y, R*np.sin(q)); t = c[i % 2]; m = (a+b)/2
        for A, B, C in ((P(a, 1.05, 1.95), (0, 2.28, 0), P(b, 1.05, 1.95)),): g.tri([A, B, C], np.full((1, 3, 2), .5), sh.CLOTH, t); g.tri([C, B, A], np.full((1, 3, 2), .5), sh.CLOTH, np.array(t)*.6)
        A, B = P(a, 1.05, 1.95), P(b, 1.05, 1.95); A2, B2 = P(a, 1.06, 1.80), P(b, 1.06, 1.80); g.quad(A, B, B2, A2, sh.CLOTH, t); g.quad(B, A, A2, B2, sh.CLOTH, t)
    [mono(g, .72*np.cos(a), .72*np.sin(a), 270-np.degrees(a)+r.uniform(-15, 15), q) for a, q in ((.4, (.9, .9, .9)), (2.5, (.9, .9, .9)), (4.4, (.9, .9, .9)))]; return g
@make
def seats(r): g = Kit(); mono(g, -.32, 0, 10, (.25, .45, .8)); mono(g, .36, .05, -14, (.25, .45, .8)); return g
@make
def soju(r): g = Kit(); [sh.soju(g, 0, 0, .245*j, r.uniform(-3, 3)) for j in range(4)]; [sh.soju(g, .48, .02, .245*j, r.uniform(-3, 3)) for j in range(2)]; return g
@make
def crates(r): g = Kit(); g.item("plastic_crate_01", 0, 0, 4); g.item("plastic_crate_02", .02, .01, -6, ITEMS("plastic_crate_01")); g.item("plastic_crate_03", .62, 0, 12); return g
def ITEMS(n): return float(sh.ITEMS[n]["P"][..., 1].max())
@make
def boxes(r): g = Kit(); h = ITEMS("cardboard_box_01"); g.item("cardboard_box_01", 0, 0, 5); g.item("cardboard_box_01", .05, .02, -12, h*.98, .9); g.item("cardboard_box_01", .55, .05, 40, 0, .8); return g
@make
def bags(r):
    """종량제 봉투(흰색)와 검은 봉투, 상자"""
    g = Kit(); g.item("trashbag", 0, 0, 20, 0, 1.0, (9, 9, 9.4)); g.item("trashbag", .46, .10, 130, 0, .9, (9, 9, 9.4)); g.item("trashbag", .20, -.34, 250, 0, 1.05); g.item("cardboard_box_01", -.50, -.12, 24, 0, .8); return g
one("bag", "trashbag"); one("chalk", "standing_chalkboard_01"); one("cctv", "security_camera_01"); one("meter", "power_box_01"); one("util_a", "utility_box_01"); one("util_b", "utility_box_02")
@make
def lpg(r): g = Kit(); g.item("propane_tank", 0, 0, 10, 0, 1, (1.0, 1.0, 1.05)); g.item("propane_tank", .40, .02, 80, 0, 1, (1.0, 1.0, 1.05)); g.tube((0, ITEMS("propane_tank")-.05, 0), (.40, ITEMS("propane_tank")-.05, .02), .010, (.5, .4, .05), 0, 5); return g
@make
def pots(r):
    """문가의 화분 셋"""
    g = Kit(); g.add(sh.plant(r, 1.25, (.16, .15, .14)), 0, 0); g.add(sh.plant(r, .8, (.40, .17, .09)), .46, .08); g.add(sh.plant(r, .65, (.62, .60, .56)), -.40, .10); return g
@make
def pot(r): return sh.plant(r, 1.5, (.55, .54, .50))
@make
def bed(r):
    """나무 화단에 심은 낮은 관목"""
    g = Kit(); g.box(-.50, .50, 0, .38, -.17, .17, sh.WOOD, step=.4); g.box(-.46, .46, .36, .37, -.13, .13, tint=(.04, .03, .02))
    for i in range(5): q = sh.plant(r, .75); k = [j for j in range(len(q.P)) if len(q.P[j]) == 4]; [(g.P.append(q.P[j]*[.9, .8, .7]+[-.38+.19*i, .12, 0]), g.U.append(q.U[j]), g.L.append(q.L[j]), g.C.append(q.C[j]), g.K.append(q.K[j]), g.B.append(q.B[j]), g.S.append(q.S[j])) for j in k]
    return g
@make
def flowers(r):
    """꽃집 앞의 계단식 꽃 통"""
    g = Kit(); g.box(-.75, .75, 0, .22, -.46, -.12, sh.WOOD); g.box(-.75, .75, .22, .50, -.46, -.28, sh.WOOD)
    for y, z in ((0, .06), (.22, -.20), (.50, -.38)):
        for x in np.arange(-.60, .61, .30):
            g.lathe(x, z, [(.085, y), (.11, y+.20), (.10, y+.20), (0, y+.12)], 8, tint=(.42, .43, .44), k=METAL); h = [(.70, .08, .12), (.80, .45, .05), (.72, .30, .45), (.78, .76, .70), (.45, .16, .50), (.80, .62, .10)][int(r.integers(6))]
            for _ in range(9): a, q = r.uniform(0, 6.28), r.uniform(0, .10); X, Z, Y = x+q*np.cos(a), z+q*np.sin(a), y+r.uniform(.30, .42); g.tube((x+q*.3*np.cos(a), y+.14, z+q*.3*np.sin(a)), (X, Y-.02, Z), .006, (.05, .13, .03), 0, 3); g.lathe(X, Z, [(.008, Y-.03), (.036, Y), (.030, Y+.022), (0, Y+.028)], 6, tint=np.array(h)*r.uniform(.8, 1.15))
    return g
def xban(i, sheet):
    """X배너: 음식 사진과 차림표. 사진만 다른 네 가지"""
    def f(r):
        g = Kit(); c = cell(2, i); g.quad((-.30, .12, .02), (.30, .12, .02), (.30, .75, .0), (-.30, .75, .0), cell(2, sheet)); g.quad((-.30, .75, 0), (.30, .75, 0), (.30, 1.62, -.04), (-.30, 1.62, -.04), c); g.quad((.30, .12, .015), (-.30, .12, .015), (-.30, 1.62, -.045), (.30, 1.62, -.045), tint=(.5, .5, .5))
        g.tube((-.30, .10, 0), (.30, 1.64, -.06), .008, (.05, .05, .05)); g.tube((.30, .10, 0), (-.30, 1.64, -.06), .008, (.05, .05, .05)); g.tube((0, .85, -.05), (0, 0, -.42), .009, (.05, .05, .05)); [g.tube((s*.30, .10, 0), (s*.34, 0, .16), .009, (.05, .05, .05)) for s in (-1, 1)]; return g
    return f
for i in range(4): N[f"banner{i}"] = xban(i, 4)
@make
def cafeban(r):
    g = Kit(); g.quad((-.30, .12, .02), (.30, .12, .02), (.30, .82, .0), (-.30, .82, .0), cell(2, 5)); g.quad((-.30, .82, 0), (.30, .82, 0), (.30, 1.62, -.04), (-.30, 1.62, -.04), cell(2, 8)); g.quad((.30, .12, .015), (-.30, .12, .015), (-.30, 1.62, -.045), (.30, 1.62, -.045), tint=(.5, .5, .5)); g.tube((0, .85, -.05), (0, 0, -.42), .009, (.05, .05, .05)); [g.tube((s*.28, .14, 0), (s*.34, 0, .16), .009, (.05, .05, .05)) for s in (-1, 1)]; return g
@make
def towels(r):
    """미용실 앞 수건 건조대"""
    g = Kit(); w = (.70, .70, .70)
    for z in (-.28, .28): g.tube((-.42, 0, z), (-.42, 1.05, 0), .010, w); g.tube((.42, 0, z), (.42, 1.05, 0), .010, w)
    for y, z in ((1.05, 0), (.85, .06), (.85, -.06), (.62, .12), (.62, -.12)):
        g.tube((-.42, y, z), (.42, y, z), .006, w); x = -.38
        while x < .30: c = [(.70, .66, .60), (.42, .52, .62), (.75, .74, .72), (.62, .40, .40)][int(r.integers(4))]; d = r.uniform(.16, .20); g.quad((x, y-d, z+.012), (x+.16, y-d, z+.012), (x+.16, y, z+.008), (x, y, z+.008), sh.CLOTH, c); g.quad((x+.16, y-d, z-.012), (x, y-d, z-.012), (x, y, z-.008), (x+.16, y, z-.008), sh.CLOTH, c); x += .175
    return g
one("truck", "hand_truck"); one("broom", "plastic_broom"); one("jerry", "plastic_jerrycan"); one("set", "outdoor_table_chair_set_01"); one("hose", "garden_hose_wall_mounted_01")
@make
def parcels(r): g = Kit(); g.item("hand_truck", 0, -.12, 0); h = ITEMS("cardboard_box_01"); [g.item("cardboard_box_01", r.uniform(-.03, .03), .14, r.uniform(-6, 6), .06+h*.92*j, (.9, .92, .9)) for j in range(3)]; g.item("cardboard_box_01", .6, .1, 30, 0, .9); return g
def basket(c):
    """창밖 쇠 난간(화분 받침): 폭 1.75, 높이 .42, 깊이 .30. 벽은 z=0. 옆에 소용돌이 받침"""
    def f(r):
        g = Kit(); X, Y, Z = .875, .42, .30; T = lambda a, b, q=.008, n=4: g.tube(a, b, q, c, 0, n)
        for y in (0, .21, Y): T((-X, y, Z), (X, y, Z), .010); [T((s*X, y, 0), (s*X, y, Z), .010) for s in (-1, 1)]
        for z in (.05, .13, .21): T((-X, 0, z), (X, 0, z), .006)
        for x in np.linspace(-X, X, 15): T((x, 0, Z), (x, Y, Z), .0065, 3)
        for s in (-1, 1):
            for z in (.10, .20): T((s*X, 0, z), (s*X, Y, z), .0065, 3)
            a = np.linspace(0, 1.5*np.pi, 9); q = [(s*(X-.12), -.10-.09*np.sin(t), .02+.10*(1-np.cos(t))) for t in a]; [T(q[i], q[i+1], .007, 3) for i in range(8)]
        if r.random() < 2:
            for x in (-.55, -.10, .48): p = sh.plant(r, .42, (.34, .15, .09)); g.add(p, x, .15) if x != -.10 else None
        return g
    return f
N["basket0"] = basket((.60, .59, .55)); N["basket1"] = basket((.055, .052, .050))
@make
def bars(r):
    """1층 창의 방범창: 1.72 x 1.40, 벽에서 .07"""
    g = Kit(); c = (.52, .525, .53); X, Y, Z = .86, 1.40, .07; [g.tube((-X, y, Z), (X, y, Z), .011, c, METAL, 4) for y in (0, .47, .93, Y)]; [g.tube((x, -.03, Z), (x, Y+.03, Z), .009, c, METAL, 5) for x in np.linspace(-X, X, 14)]
    [g.tube((s*X, y, 0), (s*X, y, Z), .009, c, METAL, 4) for s in (-1, 1) for y in (0, Y)]; return g
def stair(c, vis):
    """집 옆구리의 바깥 계단: 벽은 z=0, 왼쪽 아래에서 오른쪽 위로 2.9 m. 끝에 참과 현관문, 문 위에 플라스틱 차양"""
    def f(r):
        g = Kit(); n = 16; rise, run, W = 2.9/n, .245, .92; x0 = -n*run/2-.35; con = np.array((.36, .35, .325)); T = lambda a, b, q=.017, m=5: g.tube(a, b, q, c, 0, m)
        for i in range(n):
            x, y = x0+i*run, (i+1)*rise; g.box(x, x+run+.02, max(y-rise-.16, -.9), y, .02, W, tint=con*r.uniform(.94, 1.04)); g.box(x-.012, x+.03, y-.022, y+.004, .02, W, tint=con*.62)
        xe = x0+n*run; L = 1.25; g.box(xe, xe+L, 2.72, 2.90, .02, W+.05, tint=con); g.box(xe+L-.18, xe+L-.02, -.9, 2.72, W-.16, W, tint=con*.95)   # 참과 받침 기둥
        g.quad((x0, -.9, W-.005), (x0+run*3, -.9, W-.005), (x0+run*3, 3*rise-.02, W-.005), (x0, .06, W-.005), tint=con*.9)
        for z in (W-.05,):
            P = [(x0+.05, rise+.88, z), (xe+.04, 2.9+.92, z), (xe+L-.05, 2.9+.92, z)]; Q = [(p[0], p[1]-.40, p[2]) for p in P]; [T(P[i], P[i+1], .020) for i in (0, 1)]; [T(Q[i], Q[i+1], .012, 4) for i in (0, 1)]
            for i in range(n+1): x = x0+.05+i*run if i < n else xe+.04; y = min(i+1, n)*rise; T((x, y, z), (x, y+.90, z), .010 if i % 4 else .018, 4)
            for x in np.linspace(xe+.16, xe+L-.05, 9): T((x, 2.9, z), (x, 3.82, z), .010, 4)
        for z in np.linspace(.12, W-.05, 7): T((xe+L-.05, 2.9, z), (xe+L-.05, 3.82, z), .010, 4)
        T((xe+L-.05, 3.82, .02), (xe+L-.05, 3.82, W-.05), .020)
        d = xe+.62; g.box(d-.52, d+.52, 2.90, 5.02, 0, .05, tint=(.30, .30, .29)); g.box(d-.45, d+.45, 2.92, 4.95, .05, .075, tint=vis[1], k=GLOSS); [g.box(d-.33, d+.33, y, y+.62, .075, .088, tint=np.array(vis[1])*1.25, k=GLOSS) for y in (3.10, 4.05)]; g.box(d+.30, d+.40, 3.86, 3.92, .075, .14, tint=(.6, .58, .5), k=METAL)
        a = np.linspace(0, 1.25, 7); q = [(.02+.95*np.sin(t), 5.42-.55*(1-np.cos(t))) for t in a]
        for i in range(6): A, B = q[i], q[i+1]; g.quad((d-.80, B[1], B[0]), (d+.80, B[1], B[0]), (d+.80, A[1], A[0]), (d-.80, A[1], A[0]), tint=vis[0], k=GLOSS); g.quad((d+.80, B[1]-.004, B[0]), (d-.80, B[1]-.004, B[0]), (d-.80, A[1]-.004, A[0]), (d+.80, A[1]-.004, A[0]), tint=np.array(vis[0])*.7, k=GLOSS)
        for x in (d-.80, d, d+.80): [T((x, q[i][1]-.012, q[i][0]), (x, q[i+1][1]-.012, q[i+1][0]), .011, 4) for i in range(6)]; T((x, 4.90, .03), (x, q[4][1]-.012, q[4][0]), .010, 4)
        return g
    return f
N["stair0"] = stair((.55, .55, .53), ((.30, .40, .42), (.115, .060, .040))); N["stair1"] = stair((.040, .085, .062), ((.095, .22, .155), (.17, .18, .19)))
@make
def visor(r):
    """가게 옆문과 창 위의 천막 차양: 폭 1.9, 내밈 .85"""
    g = Kit(); W, D = .95, .85; c = [(.62, .60, .55), (.075, .20, .125)]; n = 10
    for i in range(n):
        a, b_ = -W+2*W*i/n, -W+2*W*(i+1)/n; t = c[i % 2]; g.quad((a, 0, D), (b_, 0, D), (b_, .46, .02), (a, .46, .02), sh.CLOTH, t); g.quad((b_, -.006, D), (a, -.006, D), (a, .454, .02), (b_, .454, .02), sh.CLOTH, np.array(t)*.55); g.quad((a, -.17, D+.003), (b_, -.17, D+.003), (b_, 0, D), (a, 0, D), sh.CLOTH, t); g.quad((b_, -.17, D-.002), (a, -.17, D-.002), (a, 0, D-.004), (b_, 0, D-.004), sh.CLOTH, np.array(t)*.6)
    for s in (-1, 1): g.tube((s*W, 0, D), (s*W, .46, .02), .011, (.5, .5, .5), METAL, 5); g.tube((s*W, 0, D), (s*W, -.10, .02), .010, (.5, .5, .5), METAL, 5)
    return g
def bake(g, flat=False):
    P = np.concatenate(g.P); U = np.concatenate(g.U); L = np.concatenate(g.L); C = np.concatenate(g.C); K = np.concatenate(g.K); S = np.concatenate(g.S); n = np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0]); a = np.linalg.norm(n, axis=1); ok = a > 1e-9; P, U, L, C, K, S, n, a = [q[ok] for q in (P, U, L, C, K, S, n, a)]; fn = n/a[:, None]
    q = np.round(P.reshape(-1, 3), 4); u, inv = np.unique(q, axis=0, return_inverse=True); inv = inv.reshape(-1); sm = np.repeat(S == 1, 3); fv = np.repeat(fn, 3, 0); w = np.repeat(a, 3); o = np.argsort(inv, kind="stable"); st = np.r_[0, np.flatnonzero(np.diff(inv[o]))+1, len(o)]; N_ = fv.copy()
    for i, j in zip(st[:-1], st[1:]):
        k = o[i:j]; k = k[sm[k]]
        if len(k) > 1: M = fv[k]@fv[k].T > .5; v = (M*w[k][None])@fv[k]; N_[k] = v/np.maximum(np.linalg.norm(v, axis=1, keepdims=True), 1e-9)
    V = P.reshape(-1, 3); m = trimesh.Trimesh(V, np.arange(len(V)).reshape(-1, 3), process=False); _, f, back = np.unique(np.round(np.c_[V, N_*8], 2), axis=0, return_index=True, return_inverse=True); X = V[f]+(np.repeat(P.mean(1), 3, 0)[f]-V[f])*.06+N_[f]*.006; M = N_[f]; r = np.random.default_rng(1); R = 40; hit = np.zeros(len(X))
    for _ in range(R):
        s = r.normal(size=(len(X), 3)); s /= np.linalg.norm(s, axis=1)[:, None]; s = M+s*.98; s /= np.linalg.norm(s, axis=1)[:, None]; loc, ir, _ = m.ray.intersects_location(X, s, multiple_hits=False); h = np.zeros(len(X)); h[ir] = np.linalg.norm(loc-X[ir], axis=1) < .6; down = (s[:, 1] < -.05) & (X[:, 1]/np.maximum(-s[:, 1], 1e-3) < .45); hit += np.maximum(h, down*.6)
    e = (1-hit/R)[back.reshape(-1)]
    if flat: k = (fn[:, 2] > .99) & (P[..., 2].min(1) > .149) & (a > .002); e[np.repeat(k, 3)] = 1.0   # 앞판은 고르게
    return P, U, N_, L, C, K, e
def main():
    head, data = {}, b""
    for i, (name, fn) in enumerate(N.items()):
        g = fn(np.random.default_rng(i+3)); P, U, n, L, C, K, E = bake(g, name == 'ac'); nv = len(P)*3; q = np.zeros(nv, dtype=[("p", "<i2", 3), ("n", "i1", 3), ("k", "u1"), ("u", "<u2", 2), ("e", "u1"), ("f", "u1"), ("c", "u1", 3), ("l", "u1")]); lum = np.clip(C.max(1), 1, None)
        q["p"] = np.round(P.reshape(-1, 3)*2000); q["n"] = np.round(n*127); q["k"] = np.repeat(np.where(C.max(1) > 1.5, 5, K), 3); q["l"] = np.repeat(L, 3); q["u"] = np.round(np.clip(U.reshape(-1, 2), 0, 1)*65535); q["e"] = np.clip(E*255/3, 0, 255); q["f"] = 0; C = np.where(C.max(1, keepdims=True) > 1.5, C/10, C); q["c"] = np.round(np.clip(np.repeat(C, 3, 0), 0, 1)**(1/2.2)*255)
        u, k = np.unique(q, return_inverse=True); k = k.reshape(-1).astype("<u4"); head[f"{name}_{int(0)}_0"] = [len(data), len(u), len(k)]; data += u.tobytes()+k.tobytes(); print(i, name, len(u), len(k)//3, P.reshape(-1, 3).min(0).round(2), P.reshape(-1, 3).max(0).round(2))
    h = json.dumps(dict(parts=head, names=list(N))).encode(); h += b" "*((4-len(h) % 4) % 4); open(OUT, "wb").write(struct.pack("<I", len(h))+h+data); print(len(data)//1024, "KB")
main()
