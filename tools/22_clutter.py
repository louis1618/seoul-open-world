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
@make
def banner(r):
    """X배너: 음식 사진 차림표"""
    g = Kit(); c = cell(2, int(r.integers(0, 4))); g.quad((-.30, .12, .02), (.30, .12, .02), (.30, .75, .0), (-.30, .75, .0), cell(2, 4)); g.quad((-.30, .75, 0), (.30, .75, 0), (.30, 1.62, -.04), (-.30, 1.62, -.04), c); g.quad((.30, .12, .015), (-.30, .12, .015), (-.30, 1.62, -.045), (.30, 1.62, -.045), tint=(.5, .5, .5))
    g.tube((-.30, .10, 0), (.30, 1.64, -.06), .008, (.05, .05, .05)); g.tube((.30, .10, 0), (-.30, 1.64, -.06), .008, (.05, .05, .05)); g.tube((0, .85, -.05), (0, 0, -.42), .009, (.05, .05, .05)); [g.tube((s*.30, .10, 0), (s*.34, 0, .16), .009, (.05, .05, .05)) for s in (-1, 1)]; return g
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
@make
def stove(r): g = Kit(); g.box(-.55, .55, 0, .80, -.32, .32, tint=(.55, .56, .57), k=METAL, step=.5); g.box(-.50, .50, .80, .84, -.28, .28, tint=(.05, .05, .05)); [g.lathe(x, 0, [(.17, .84), (.21, .90), (.20, .90), (0, .86)], 14, tint=c) for x, c in ((-.26, (.45, .06, .02)), (.24, (.55, .30, .08)))]; g.box(-.60, .60, .84, 1.30, -.34, -.33, tint=(.6, .62, .62), k=METAL); return g   # 떡볶이 판
def bake(g):
    P = np.concatenate(g.P); U = np.concatenate(g.U); L = np.concatenate(g.L); C = np.concatenate(g.C); K = np.concatenate(g.K); S = np.concatenate(g.S); n = np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0]); a = np.linalg.norm(n, axis=1); ok = a > 1e-9; P, U, L, C, K, S, n, a = [q[ok] for q in (P, U, L, C, K, S, n, a)]; fn = n/a[:, None]
    q = np.round(P.reshape(-1, 3), 4); u, inv = np.unique(q, axis=0, return_inverse=True); inv = inv.reshape(-1); sm = np.repeat(S == 1, 3); fv = np.repeat(fn, 3, 0); w = np.repeat(a, 3); o = np.argsort(inv, kind="stable"); st = np.r_[0, np.flatnonzero(np.diff(inv[o]))+1, len(o)]; N_ = fv.copy()
    for i, j in zip(st[:-1], st[1:]):
        k = o[i:j]; k = k[sm[k]]
        if len(k) > 1: M = fv[k]@fv[k].T > .5; v = (M*w[k][None])@fv[k]; N_[k] = v/np.maximum(np.linalg.norm(v, axis=1, keepdims=True), 1e-9)
    V = P.reshape(-1, 3); m = trimesh.Trimesh(V, np.arange(len(V)).reshape(-1, 3), process=False); _, f, back = np.unique(np.round(np.c_[V, N_*8], 2), axis=0, return_index=True, return_inverse=True); X = V[f]+(np.repeat(P.mean(1), 3, 0)[f]-V[f])*.06+N_[f]*.006; M = N_[f]; r = np.random.default_rng(1); R = 40; hit = np.zeros(len(X))
    for _ in range(R):
        s = r.normal(size=(len(X), 3)); s /= np.linalg.norm(s, axis=1)[:, None]; s = M+s*.98; s /= np.linalg.norm(s, axis=1)[:, None]; loc, ir, _ = m.ray.intersects_location(X, s, multiple_hits=False); h = np.zeros(len(X)); h[ir] = np.linalg.norm(loc-X[ir], axis=1) < .6; down = (s[:, 1] < -.05) & (X[:, 1]/np.maximum(-s[:, 1], 1e-3) < .45); hit += np.maximum(h, down*.6)
    e = (1-hit/R)[back.reshape(-1)]; return P, U, N_, L, C, K, e
def main():
    head, data = {}, b""
    for i, (name, fn) in enumerate(N.items()):
        g = fn(np.random.default_rng(i+3)); P, U, n, L, C, K, E = bake(g); nv = len(P)*3; q = np.zeros(nv, dtype=[("p", "<i2", 3), ("n", "i1", 3), ("k", "u1"), ("u", "<u2", 2), ("e", "u1"), ("f", "u1"), ("c", "u1", 3), ("l", "u1")]); lum = np.clip(C.max(1), 1, None)
        q["p"] = np.round(P.reshape(-1, 3)*2000); q["n"] = np.round(n*127); q["k"] = np.repeat(np.where(C.max(1) > 1.5, 5, K), 3); q["l"] = np.repeat(L, 3); q["u"] = np.round(np.clip(U.reshape(-1, 2), 0, 1)*65535); q["e"] = np.clip(E*255/3, 0, 255); q["f"] = 0; C = np.where(C.max(1, keepdims=True) > 1.5, C/10, C); q["c"] = np.round(np.clip(np.repeat(C, 3, 0), 0, 1)**(1/2.2)*255)
        u, k = np.unique(q, return_inverse=True); k = k.reshape(-1).astype("<u4"); head[f"{name}_{int(0)}_0"] = [len(data), len(u), len(k)]; data += u.tobytes()+k.tobytes(); print(i, name, len(u), len(k)//3, P.reshape(-1, 3).min(0).round(2), P.reshape(-1, 3).max(0).round(2))
    h = json.dumps(dict(parts=head, names=list(N))).encode(); h += b" "*((4-len(h) % 4) % 4); open(OUT, "wb").write(struct.pack("<I", len(h))+h+data); print(len(data)//1024, "KB")
main()
