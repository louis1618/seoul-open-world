"""가게 안을 실제 모형으로 짓는다. 거리에서 가까운 가게에만 쓴다 (stream.rs의 shops).
자리: x 오른쪽(거리에서 볼 때), y 위, z 거리 쪽. 유리는 z=-0.30, 뒷벽은 z=-5.30, 바닥 0, 천장 2.90. 폭은 3.6/4.6/5.8 세 가지를 지어 두고 칸에 맞게 조금 늘인다.
빛: 꼭짓점마다 전등이 비추는 몫(lamp)과 창으로 드는 하늘빛(win)을 광선으로 구해 싣는다.

부품 치수(m) — 냉장 진열장 문 폭 .66 높이 2.02 깊이 .62, 선반 5단 | 매대 높이 1.36 깊이 .42 4단 간격 .32 | 계산대 높이 1.00 깊이 .55 | 봉지 과자 .15 x .20 x .05 | 캔 지름 .066 높이 .122
병 지름 .066 높이 .215 | 컵라면 지름 .11 높이 .11 | 책 .02 x .22 x .15 | 옷걸이 봉 높이 1.55 옷 폭 .42 길이 .72~1.05 | 식탁 .75 높이 .74 | 거울 .72 x 1.30 | 마네킹 1.82 | 펜던트 높이 2.05"""
import importlib, json, pickle, struct, sys, numpy as np, trimesh
from multiprocessing import Pool
ITEMS = pickle.load(open("/home/user/geo-work/kit/items.pkl", "rb")); OUT = "/home/user/seoul-open-world/assets/models/shops.bin"; H = 2.9; D = 5.0; Z0 = -.30; Z1 = -5.30
LAMP, GLOSS, METAL = 1, 2, 3   # 재질 갈래: 0 그대로 1 스스로 빛남 2 윤 나는 면 3 쇠
def ry(a): c, s = np.cos(a), np.sin(a); return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
def cell(s, i, n=4, m=4): return (s, (i % n)/n, (i//n)/m, 1/n, 1/m)
WHITE = cell(3, 0); WOOD, PALE, CLOTH, BOOKS, SMOKE, PILL, COSM, TILE, DARK, CONC, FOLD, BOOK2, POS, BRICK, SCREEN = [cell(3, i) for i in range(1, 16)]
class Kit:
    def __init__(s): s.P, s.U, s.L, s.C, s.K, s.B, s.S, s.lamps = [], [], [], [], [], [], [], []
    def tri(s, P, U, c, tint=(1, 1, 1), k=0, boost=0.0, smooth=0):
        """U는 칸 안의 0~1 좌표"""
        P = np.asarray(P, float).reshape(-1, 3, 3); U = np.asarray(U, float).reshape(-1, 3, 2); n = len(P); e = .012; U = (np.clip(U, 0, 1)*(1-2*e)+e)*[c[3], c[4]]+[c[1], c[2]]
        s.P.append(P); s.U.append(U); s.L.append(np.full(n, c[0])); s.C.append(np.broadcast_to(np.asarray(tint, float), (n, 3))); s.K.append(np.full(n, k)); s.B.append(np.full(n, boost)); s.S.append(np.full(n, smooth))
    def quad(s, a, b, c_, d, c=WHITE, tint=(1, 1, 1), k=0, boost=0.0, uv=((0, 1), (1, 1), (1, 0), (0, 0))): s.tri([a, b, c_, a, c_, d], [uv[0], uv[1], uv[2], uv[0], uv[2], uv[3]], c, tint, k, boost)
    def face(s, o, ux, uy, w, h, c=WHITE, tint=(1, 1, 1), k=0, step=None, size=1.0, boost=0.0):
        """o에서 ux 방향으로 w, uy 방향으로 h인 면. step이 있으면 빛을 담게 잘게 나누고 무늬를 size m마다 되풀이한다"""
        o, ux, uy = [np.asarray(v, float) for v in (o, ux, uy)]
        if step is None: return s.quad(o, o+ux*w, o+ux*w+uy*h, o+uy*h, c, tint, k, boost)
        cut = lambda L: np.unique(np.round(np.r_[np.arange(0, L, size), np.linspace(0, L, max(int(np.ceil(L/step)), 1)+1)], 4)); X, Y = cut(w), cut(h); X = X[np.r_[True, np.diff(X) > .02]]; Y = Y[np.r_[True, np.diff(Y) > .02]]; X[-1], Y[-1] = w, h
        for x0, x1 in zip(X, X[1:]):
            for y0, y1 in zip(Y, Y[1:]): f = lambda v, a: (v-np.floor(a/size+1e-6)*size)/size; u0, u1, v0, v1 = f(x0, x0), f(x1, x0), f(y0, y0), f(y1, y0); s.quad(o+ux*x0+uy*y0, o+ux*x1+uy*y0, o+ux*x1+uy*y1, o+ux*x0+uy*y1, c, tint, k, boost, ((u0, 1-v0), (u1, 1-v0), (u1, 1-v1), (u0, 1-v1)))
    def box(s, x0, x1, y0, y1, z0, z1, c=WHITE, tint=(1, 1, 1), k=0, front=None, step=None, size=1.0, boost=0.0, bottom=True):
        a = dict(tint=tint, k=k, step=step, size=size, boost=boost); w, h, d = x1-x0, y1-y0, z1-z0; s.face((x0, y0, z1), (1, 0, 0), (0, 1, 0), w, h, front or c, **a); s.face((x1, y0, z0), (-1, 0, 0), (0, 1, 0), w, h, c, **a); s.face((x1, y0, z1), (0, 0, -1), (0, 1, 0), d, h, c, **a); s.face((x0, y0, z0), (0, 0, 1), (0, 1, 0), d, h, c, **a); s.face((x0, y1, z1), (1, 0, 0), (0, 0, -1), w, d, c, **a)
        if bottom: s.face((x0, y0, z0), (1, 0, 0), (0, 0, 1), w, d, c, **a)
    def lathe(s, x, z, prof, n, c=WHITE, tint=(1, 1, 1), k=0, boost=0.0, el=1.0, span=(0, 2*np.pi), vf=None):
        pr = np.asarray(prof, float); t = np.linspace(*span, n+1); P = np.stack([x+pr[:, :1]*np.cos(t), np.broadcast_to(pr[:, 1:], (len(pr), n+1)), z+pr[:, :1]*np.sin(t)*el], -1); v = (pr[-1, 1]-pr[:, 1])/max(np.ptp(pr[:, 1]), 1e-6) if vf is None else np.asarray(vf); UV = np.stack(np.broadcast_arrays(1-np.linspace(0, 1, n+1)[None], v[:, None]), -1)
        T = lambda A: np.concatenate([np.stack([A[:-1, :-1], A[1:, 1:], A[:-1, 1:]], 2), np.stack([A[:-1, :-1], A[1:, :-1], A[1:, 1:]], 2)]).reshape(-1, 3, A.shape[-1]); q = T(P); s.tri(q, T(UV), c, tint, k, boost, 1)
    def tube(s, a, b, r, tint=(.5, .5, .5), k=METAL, n=6, c=WHITE):
        a, b = np.asarray(a, float), np.asarray(b, float); d = (b-a)/np.linalg.norm(b-a); u = np.cross(d, [0, 1, 0] if abs(d[1]) < .9 else [1, 0, 0]); u /= np.linalg.norm(u); v = np.cross(d, u); t = np.linspace(0, 2*np.pi, n+1); R = np.cos(t)[:, None]*u+np.sin(t)[:, None]*v; A, B = a+R*r, b+R*r; q = np.concatenate([np.stack([A[:-1], B[1:], A[1:]], 1), np.stack([A[:-1], B[:-1], B[1:]], 1)]); m = np.cross(q[:, 1]-q[:, 0], q[:, 2]-q[:, 0]); w = q.mean(1)-(a+b)/2; w -= (w@d)[:, None]*d; f = (m*w).sum(1) < 0; q[f] = q[f][:, ::-1]; s.tri(q, np.zeros((len(q), 3, 2))+.5, c, tint, k, 0, 1)
    def item(s, n, x, z, yaw=0.0, y=0.0, sc=1.0, tint=(1, 1, 1), k=None, boost=0.0):
        q = ITEMS[n]; P = (q["P"]*np.asarray(sc, float)) @ ry(np.radians(yaw)).T+[x, y, z]; m = len(P); s.P.append(P); s.U.append(q["U"].astype(float)); s.L.append(np.full(m, q["L"])); s.C.append(np.broadcast_to(np.asarray(tint, float), (m, 3))); s.K.append(np.where(q["M"] > .5, METAL, np.where(q["R"] < .35, GLOSS, 0)) if k is None else np.full(m, k)); s.B.append(np.full(m, boost)); s.S.append(np.full(m, 1))
    def add(s, g, x=0, z=0, yaw=0.0, y=0.0):
        R = ry(np.radians(yaw)); s.P += [p @ R.T+[x, y, z] for p in g.P]; s.U += g.U; s.L += g.L; s.C += g.C; s.K += g.K; s.B += g.B; s.S += g.S; s.lamps += [(np.asarray(p) @ R.T+[x, y, z], e) for p, e in g.lamps]
    def lamp(s, x, z, y=H-.12, e=1.0): s.lamps.append((np.array([x, y, z], float), e))

# ---------- 상품 ----------
def bag(g, x, y, z, i, w=.15, h=.20, d=.055, r=None):
    """부푼 봉지: 가운데가 볼록하고 위아래가 납작하다"""
    a = 0 if r is None else r.uniform(-.12, .12); X, Y = np.linspace(-1, 1, 4), np.array([0, .12, .5, .88, 1]); zf = lambda u, v: d*(.5*(1-u*u)**.5*np.sin(np.pi*v)**.6)+.004; P = np.array([[[u*w/2*(1-.06*np.sin(np.pi*v)), v*h, zf(u, v)] for u in X] for v in Y]) @ ry(a).T+[x, y, z]; UV = np.array([[[(u+1)/2, 1-v] for u in X] for v in Y])
    T = lambda A: np.concatenate([np.stack([A[:-1, :-1], A[:-1, 1:], A[1:, 1:]], 2), np.stack([A[:-1, :-1], A[1:, 1:], A[1:, :-1]], 2)]).reshape(-1, 3, A.shape[-1]); g.tri(T(P), T(UV), cell(0, i), k=GLOSS, smooth=1)
def pack(g, x, y, z, i, w, h, d): e = cell(0, i); g.face((x-w/2, y, z), (1, 0, 0), (0, 1, 0), w, h, e); c = (.55, .5, .45); g.face((x-w/2, y+h, z), (1, 0, 0), (0, 0, -1), w, d, WHITE, c); g.face((x+w/2, y, z), (0, 0, -1), (0, 1, 0), d, h, WHITE, c); g.face((x-w/2, y, z-d), (0, 0, 1), (0, 1, 0), d, h, WHITE, c)
def can(g, x, y, z, i, boost=0.0, n=6): g.lathe(x, z, [(.026, 0), (.033, .012), (.033, .108), (.027, .122), (0, .122)], n, cell(1, 16+i % 16, 8, 4), k=GLOSS, boost=boost, span=(-.25, np.pi+.25))
def bottle(g, x, y, z, i, boost=0.0, n=6): pass
def bottles(g, x0, x1, y, z, r, boost=0.0, kind=None, gap=.075):
    """앞줄만 세운 음료: 두세 개씩 같은 것이 나란하다"""
    x = x0+gap/2; i = 0; c = 0
    while x < x1:
        if c <= 0: i = int(r.integers(16)); c = int(r.integers(2, 5)); tall = r.random() < .6 if kind is None else kind
        off = Kit()
        if tall: off.lathe(0, 0, [(.031, 0), (.033, .02), (.032, .125), (.016, .178), (.014, .20), (.015, .215), (0, .215)], 5, cell(1, i, 8, 4), k=GLOSS, boost=boost, span=(0, np.pi), vf=[1, .92, .36, .14, .09, .03, 0])
        else: off.lathe(0, 0, [(.026, 0), (.033, .012), (.033, .108), (.027, .122), (0, .122)], 5, cell(1, 16+i, 8, 4), k=GLOSS, boost=boost, span=(0, np.pi))
        off.lathe(0, 0, [(.031, .001), (.031, .002)], 3) if False else None; g.add(off, x, z, 0, y); x += gap; c -= 1
def cup(g, x, y, z, i, boost=0): g.lathe(x, z, [(.040, y), (.056, y+.105), (.058, y+.112), (0, y+.113)], 7, cell(0, [4, 5, 9, 10][i % 4]), span=(-.2, np.pi+.2))
def row(g, x0, x1, y, z, r, what, boost=0.0):
    """선반 한 줄 (z는 앞 가장자리)"""
    x = x0
    if what == "drink": return bottles(g, x0, x1, y, z-.05, r, boost)
    while x < x1-.06:
        i = int(r.integers(16)); k = int(r.integers(2, 4)); t = what if what != "mix" else ["bag", "pack", "cup"][int(r.integers(3))]; w = dict(bag=.155, pack=r.uniform(.10, .19), cup=.125)[t]; h = dict(bag=r.uniform(.18, .22), pack=r.uniform(.10, .22), cup=.11)[t]
        for _ in range(k):
            if x+w > x1: break
            if t == "bag": bag(g, x+w/2, y, z-.07, i, w*.97, h, .07, r)
            elif t == "pack": pack(g, x+w/2, y, z-.02-r.uniform(0, .02), i, w*.96, h, .10)
            else: cup(g, x+w/2, y, z-.08, i)
            x += w+.004
        if r.random() < .10: x += .09
def gondola(L, r, h=1.36, rows=4, what="mix", both=True, back=(.62, .62, .60)):
    """매대: 길이 L, 앞(+z)과 뒤 두 면"""
    g = Kit(); g.box(-L/2, L/2, 0, .12, -.40, .40, tint=(.20, .20, .21)); g.box(-L/2, L/2, .12, h, -.02, .02, tint=back, step=.7)
    for s in (0, 180) if both else (0,):
        q = Kit()
        for j in range(rows):
            y = .14+j*(h-.10)/rows; q.box(-L/2, L/2, y-.018, y, .02, .40-.04*j, tint=(.70, .70, .68)); q.face((-L/2, y-.03, .405-.04*j), (1, 0, 0), (0, 1, 0), L, .035, tint=(.75, .72, .30)); row(q, -L/2+.02, L/2-.02, y, .39-.04*j, r, what)
        g.add(q, 0, 0, s)
    for x in (-L/2, L/2): g.box(x-.015, x+.015, 0, h+.03, -.03, .03, tint=(.45, .45, .46), k=METAL)
    return g
def fridge(n, r, h=2.02):
    """문이 n개인 음료 냉장고. 앞은 +z"""
    w = .66*n; g = Kit(); g.box(-w/2, w/2, 0, h, -.62, -.56, tint=(.86, .88, .90), boost=.9, step=.5); g.box(-w/2, w/2, h-.20, h, -.56, 0, tint=(.05, .05, .055)); g.box(-w/2, w/2, 0, .16, -.56, 0, tint=(.05, .05, .055)); [g.box(x-.02, x+.02, 0, h, -.60, .0, tint=(.06, .06, .065)) for x in (-w/2, w/2)]
    g.face((-w/2+.05, h-.17, .003), (1, 0, 0), (0, 1, 0), w-.1, .13, tint=(.75, .88, 1.0), k=LAMP)
    for j in range(5): y = .18+j*.325; g.box(-w/2+.02, w/2-.02, y-.012, y, -.55, -.06, tint=(.70, .72, .74), boost=.8); bottles(g, -w/2+.05, w/2-.05, y, -.12, r, .85)
    for i in range(n+1): x = -w/2+.66*i; g.box(x-.022, x+.022, .14, h-.20, -.03, .012, tint=(.10, .10, .11), k=METAL)
    for i in range(n): x = -w/2+.66*i+.58*(1 if i % 2 else .12); g.tube((x, .80, .045), (x, 1.30, .045), .010, (.7, .7, .72))
    return g
def counter(L, r, top=WOOD, body=WHITE, tint=(.70, .68, .64), h=1.0, d=.55): g = Kit(); g.box(-L/2, L/2, 0, h-.04, -d/2, d/2, body, tint, step=.6); g.box(-L/2-.03, L/2+.03, h-.04, h, -d/2-.03, d/2+.03, top, k=GLOSS, step=.6); return g
def table(kind, r, seats=4):
    g = Kit()
    if kind == "round": g.lathe(0, 0, [(.24, 0), (.24, .02), (.03, .05), (.03, .71)], 10, tint=(.06, .06, .065), k=METAL); g.lathe(0, 0, [(.33, .715), (.33, .742), (0, .743)], 16, PALE); g.item("bar_chair_round_01" if False else "wooden_stool_01", .56, 0, 80); g.item("wooden_stool_01", -.56, .05, 10)
    else:
        w = .60 if seats == 2 else 1.18; g.box(-w/2, w/2, .715, .745, -.36, .36, kind, k=GLOSS); [g.box(x-.02, x+.02, 0, .715, z-.02, z+.02, tint=(.05, .05, .05), k=METAL) for x in (-w/2+.05, w/2-.05) for z in (-.30, .30)]
        for x in ((0,) if seats == 2 else (-.29, .29)): [chair(g, x+r.uniform(-.03, .03), s*(.56+r.uniform(0, .08)), 0 if s < 0 else 180) for s in (-1, 1)]
    return g
def chair(g, x, z, yaw, seat=(.22, .12, .06), c=DARK):
    """나무 의자: 앉는 높이 .45 등받이 .82. 등받이는 -z 쪽"""
    q = Kit(); q.box(-.20, .20, .425, .455, -.20, .20, c); [q.tube((a*.17, 0, b*.17), (a*.17, .43, b*.17), .014, seat, 0, 4) for a in (-1, 1) for b in (-1, 1)]; [q.tube((a*.17, .43, -.18), (a*.17, .82, -.23), .013, seat, 0, 4) for a in (-1, 1)]; q.box(-.19, .19, .62, .82, -.235, -.215, c); g.add(q, x, z, yaw)
def swivel(g, x, z, yaw, c=(.022, .021, .021)):
    """미용 의자: 둥근 쇠 받침, 앉는 높이 .55, 검은 가죽"""
    q = Kit(); q.lathe(0, 0, [(.30, 0), (.30, .018), (.05, .04), (.035, .06), (.035, .42)], 14, tint=(.62, .62, .63), k=METAL); q.box(-.27, .27, .42, .55, -.26, .27, CLOTH, c, GLOSS, step=.3); q.box(-.26, .26, .56, 1.02, -.34, -.24, CLOTH, c, GLOSS, step=.3); [(q.box(s*.30-.035, s*.30+.035, .68, .74, -.26, .18, CLOTH, c, GLOSS), q.tube((s*.30, .45, 0), (s*.30, .70, 0), .014, (.62, .62, .63))) for s in (-1, 1)]; q.tube((-.16, .20, .42), (.16, .20, .42), .014, (.62, .62, .63)); [q.tube((s*.12, .42, .20), (s*.12, .20, .42), .011, (.62, .62, .63)) for s in (-1, 1)]; g.add(q, x, z, yaw)
def couch(g, x, z, yaw, L=1.5, c=(.20, .19, .18)):
    q = Kit(); q.box(-L/2, L/2, .10, .30, -.38, .36, CLOTH, c, step=.5); n = 2 if L < 1.7 else 3; w = (L-.28)/n; [(q.box(-L/2+.14+w*i+.008, -L/2+.14+w*(i+1)-.008, .30, .44, -.24, .37, CLOTH, np.array(c)*1.15, step=.4), q.box(-L/2+.14+w*i+.008, -L/2+.14+w*(i+1)-.008, .42, .78, -.36, -.20, CLOTH, np.array(c)*1.1, step=.4)) for i in range(n)]; [q.box(s*(L/2-.07)-.07, s*(L/2-.07)+.07, .10, .58, -.38, .36, CLOTH, c, step=.4) for s in (-1, 1)]; [q.box(a*(L/2-.08)-.02, a*(L/2-.08)+.02, 0, .10, b*.30-.02, b*.30+.02, DARK) for a in (-1, 1) for b in (-1, 1)]; g.add(q, x, z, yaw)
def soju(g, x, z, y=0.0, yaw=0):
    """소주 상자: 초록 플라스틱 상자에 초록 병 5 x 4"""
    q = Kit(); c = (.02, .14, .07); [q.box(-.22, .22, y+h, y+h+t, s*.17-.008, s*.17+.008, tint=c) for s in (-1, 1) for h, t in ((0, .05), (.09, .04), (.17, .05))]; [q.box(s*.22-.008, s*.22+.008, y+h, y+h+t, -.17, .17, tint=c) for s in (-1, 1) for h, t in ((0, .05), (.09, .04), (.17, .05))]; [q.box(a*.215-.014, a*.215+.014, y, y+.22, b*.165-.014, b*.165+.014, tint=c) for a in (-1, 1) for b in (-1, 1)]; q.box(-.21, .21, y+.005, y+.015, -.16, .16, tint=c)
    [q.lathe(-.168+.084*i, -.123+.082*j, [(.030, y+.02), (.031, y+.13), (.014, y+.18), (.013, y+.215), (0, y+.216)], 6, tint=(.03, .20, .10), k=GLOSS) for i in range(5) for j in range(4)]; g.add(q, x, z, yaw)
def garment(g, x, y, z, tint, L, r):
    """옷걸이에 걸린 옷 한 벌: 봉은 x 방향, 옷은 z 방향으로 펼쳐진다"""
    w = .21*r.uniform(.9, 1.05); t = .018*r.uniform(.8, 1.5); f = r.uniform(.02, .05); S = [(-w, -.10), (-.05, 0), (.05, 0), (w, -.10), (w+f, -L), (-w-f, -L)]
    for s in (-1, 1): P = [(x+s*t*(1 if j < 4 else 1.4), y+b, z+a) for j, (a, b) in enumerate(S)]; I = [(0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5)]; T = [[P[i] for i in (q if s < 0 else q[::-1])] for q in I]; U = [[((S[i][0]+w+f)/(2*w+2*f), -S[i][1]/L) for i in (q if s < 0 else q[::-1])] for q in I]; g.tri(T, U, CLOTH, tint)
    for j in (3, 5): a, b = S[j], S[(j+1) % 6]; tt = 1.4 if j == 3 else 1; q = [(x-t, y+a[1], z+a[0]), (x+t, y+a[1], z+a[0]), (x+t*1.4, y+b[1], z+b[0]), (x-t*1.4, y+b[1], z+b[0])]; q = q if j == 3 else q[::-1]; g.quad(*q[::-1], CLOTH, tint)
HUES = [(.03, .035, .05), (.55, .50, .42), (.12, .16, .26), (.30, .17, .10), (.62, .60, .56), (.33, .06, .06), (.10, .15, .10), (.45, .28, .16), (.04, .04, .04)]
def rack(L, r):
    g = Kit(); [g.tube((s*L/2, 0, 0), (s*L/2, 1.55, 0), .014) for s in (-1, 1)]; [g.tube((s*L/2, .02, -.24), (s*L/2, .02, .24), .014) for s in (-1, 1)]; g.tube((-L/2, 1.55, 0), (L/2, 1.55, 0), .012); x = -L/2+.06; h = HUES[int(r.integers(len(HUES)))]
    while x < L/2-.05:
        if r.random() < .28: h = HUES[int(r.integers(len(HUES)))]
        garment(g, x, 1.50, 0, np.array(h)*r.uniform(.8, 1.2), r.uniform(.68, 1.02), r); x += r.uniform(.05, .075)
    return g
def mannequin(r):
    """마네킹 1.82: 흰 머리와 다리, 외투나 원피스"""
    g = Kit(); a, b = HUES[int(r.integers(len(HUES)))], HUES[int(r.integers(len(HUES)))]; w = (.60, .59, .57); L = r.choice([.50, .72, .90])
    [g.lathe(x, 0, [(.035, .02), (.045, .10), (.062, .38), (.055, .50), (.082, .92)], 7, CLOTH if L > .8 else WHITE, b if L > .8 else w) for x in (-.09, .09)]; g.lathe(0, 0, [(.24, L), (.215, L+.02), (.175, 1.06), (.165, 1.14), (.205, 1.34), (.215, 1.42), (.10, 1.50), (.055, 1.52)], 12, CLOTH, a, el=.62); g.lathe(0, 0, [(.05, 1.50), (.048, 1.58), (.075, 1.64), (.085, 1.72), (.07, 1.79), (0, 1.825)], 10, tint=w, el=1.15, k=GLOSS)
    for s in (-1, 1): g.tube((s*.20, 1.42, 0), (s*.255, 1.12, .02), .046, a, 0, 6, CLOTH); g.tube((s*.255, 1.12, .02), (s*.24, .86, .09), .038, a, 0, 6, CLOTH); g.tube((s*.24, .86, .09), (s*.235, .76, .11), .026, w, 0, 5)
    g.lathe(0, 0, [(.17, 0), (.17, .012), (0, .014)], 12, tint=(.5, .5, .5), k=METAL); return g
def plant(r, h=1.4, pot=(.62, .60, .56)):
    """화분: 넓은 잎이 줄기 끝에서 휘어 나온다. 잎은 앞뒤 두 면"""
    g = Kit(); g.lathe(0, 0, [(.13, 0), (.17, .30), (.18, .32), (.16, .32), (.155, .27), (0, .27)], 12, tint=pot); col = np.array((.045, .115, .030))
    for _ in range(int(16+h*10)):
        a = r.uniform(0, 2*np.pi); t0 = r.uniform(.25, 1); y0 = .30+(h-.45)*t0*r.uniform(.5, 1); R = r.uniform(.10, .34)*(1.25-.5*t0); s = r.uniform(.13, .22); d = np.array([np.cos(a), 0, np.sin(a)]); n = np.array([-d[2], 0, d[0]]); b = d*.02+[0, .28, 0]; m = d*R*.7+[0, y0, 0]; g.tube(b, m, .005, (.10, .13, .05), 0, 3)
        c = [m, m+d*s*.35+[0, .03, 0], m+d*s*.75+[0, .01, 0], m+d*s*1.15-[0, .06, 0]]; w = [0, .055, .05, 0]; L = [c[i]-n*w[i]*s/.17 for i in range(4)]; Q = [c[i]+n*w[i]*s/.17 for i in range(4)]; T = [[L[0], Q[1], L[1]], [L[1], Q[1], Q[2]], [L[1], Q[2], L[2]], [L[2], Q[2], L[3]]]; k = col*r.uniform(.7, 1.6); g.tri(T, np.full((4, 3, 2), .5), WHITE, k, GLOSS, 0, 1); g.tri([q[::-1] for q in T], np.full((4, 3, 2), .5), WHITE, k*1.3, 0, 0, 1)
    return g
def frame(g, x0, y0, z, w, h, c, yaw=0, lit=0, edge=(.05, .05, .05)):
    """벽에 거는 그림이나 차림표. z면에 붙고 +z를 본다"""
    q = Kit(); q.box(-w/2-.02, w/2+.02, 0, h+.04, -.02, 0, tint=edge); q.face((-w/2, .02, .002), (1, 0, 0), (0, 1, 0), w, h, c, k=LAMP if lit else 0, tint=(lit,)*3 if lit else (1, 1, 1)); g.add(q, x0, z, yaw, y0)
def monitor(g, x, z, y, yaw=0, w=.38): q = Kit(); q.box(-w/2, w/2, .10, .10+w*.62, -.015, .015, tint=(.02, .02, .022)); q.face((-w/2+.01, .11, .017), (1, 0, 0), (0, 1, 0), w-.02, w*.62-.02, POS, k=LAMP, tint=(.8, .8, .8)); q.box(-.015, .015, 0, .12, -.03, -.01, tint=(.05, .05, .05)); q.box(-.10, .10, 0, .012, -.08, .06, tint=(.05, .05, .05)); g.add(q, x, z, yaw, y)
def pendant(g, x, z, y=2.05, c=(.05, .05, .05), e=.8): g.tube((x, y+.18, z), (x, H, z), .004, (.03, .03, .03), 0, 3); g.lathe(x, z, [(.13, y), (.125, y+.05), (.05, y+.16), (.02, y+.19), (0, y+.19)], 12, tint=c); g.lathe(x, z, [(0, y+.03), (.035, y+.045), (.045, y+.075), (.02, y+.11)][::1], 8, tint=(1.0, .80, .52), k=LAMP); g.lamp(x, z, y-.02, e)
def panels(g, W, n, e=1.0, size=(.30, 1.2), z=(-.9, -2.5, -4.1)):
    for i in range(n):
        x = ((i+.5)/n-.5)*(W-.4)
        for q in z: g.face((x-size[0]/2, H-.012, q-size[1]/2), (1, 0, 0), (0, 0, 1), size[0], size[1], tint=(1, 1, 1), k=LAMP); g.lamp(x, q, H-.05, e)
def shell_(g, W, floor, wall, ceil, back=None, tf=(1, 1, 1), tw=(1, 1, 1), tc=(1, 1, 1), tb=None, sf=1.0, sw=1.2):
    """바닥, 벽 셋, 천장, 유리 앞 문턱"""
    x = W/2-.02; a = dict(step=.55); g.face((-x, 0, Z0+.28), (1, 0, 0), (0, 0, -1), 2*x, -Z1+Z0+.28, floor, tf, GLOSS, size=sf, **a); g.face((-x, H, Z1), (1, 0, 0), (0, 0, 1), 2*x, -Z1+Z0, ceil, tc, size=1.2, **a)
    g.face((-x, 0, Z1), (1, 0, 0), (0, 1, 0), 2*x, H, back or wall, tw if tb is None else tb, 4 if (back or wall) is WHITE else 0, size=sw, **a); g.face((-x, 0, Z0), (0, 0, -1), (0, 1, 0), -Z1+Z0, H, wall, tw, 4 if wall is WHITE else 0, size=sw, **a); g.face((x, 0, Z1), (0, 0, 1), (0, 1, 0), -Z1+Z0, H, wall, tw, 4 if wall is WHITE else 0, size=sw, **a); g.box(-x, x, 0, .08, Z1, Z1+.012, tint=(.10, .09, .085))
    g.face((x, 0, Z0-.001), (-1, 0, 0), (0, 1, 0), 2*x, H, WHITE, (.12, .12, .12)) if False else None
def door(g, W, s, r):
    """유리문의 손잡이와 안쪽 매트. s=+1이면 오른쪽 칸"""
    x = s*(W/2-.16-1.12); g.tube((x, .75, Z0+.05), (x, 1.45, Z0+.05), .016, (.75, .75, .76), METAL, 8); [g.tube((x, y, Z0+.05), (x, y, Z0-.02), .010, (.75, .75, .76), METAL, 5) for y in (.82, 1.38)]; g.box(s*(W/2-.75)-.50, s*(W/2-.75)+.50, 0, .012, Z0-.95, Z0-.25, tint=(.055, .05, .048))
def shell(g, *a, **k): n = len(g.S); shell_(g, *a, **k); g.S[n:] = [q*0+2 for q in g.S[n:]]
G = {}
def trade(k):
    def f(fn): G[k] = fn; return fn
    return f

@trade("mart")
def mart(W, r, v):
    g = Kit(); shell(g, W, TILE, WHITE, WHITE, tw=(.80, .80, .78), tc=(.86, .86, .85), sf=1.2); panels(g, W, max(int(W/1.5), 2), .9); n = int((W-1.1)/.66); g.add(fridge(n, r), W/2-.33*n-.06, Z1+.64); L = 2.3
    m = 1 if W < 4 else 2; [g.add(gondola(L, r, what=["bag", "mix", "pack"][(i+v) % 3]), -W/2+1.75+i*(W-2.35)/max(m, 1)+.35, -2.75, 90) for i in range(m)]
    c = counter(1.9, r, WHITE, WHITE, (.30, .33, .36)); c.item("CashRegister_01", .25, 0, 180, 1.0); monitor(c, -.35, .05, 1.0, 180); row(c, -.9, .9, 1.0, .26, r, "pack"); g.add(c, -W/2+1.02, -1.75, 90); g.box(-W/2+.02, -W/2+.10, 1.05, 2.15, -2.75, -.85, SMOKE, step=.55, size=1.1, boost=.35); g.face((-W/2+.105, 1.05, -.85), (0, 0, -1), (0, 1, 0), 1.9, 1.10, SMOKE, step=.95, size=1.10, boost=.5)
    g.add(counter(W*.42, r, PALE, WHITE, (.8, .8, .8), 1.02, .10) if False else Kit()); g.box(W/2-W*.50, W/2-.1, .98, 1.02, Z0-.42, Z0-.06, PALE, k=GLOSS); [g.item("metal_stool_01", W/2-W*.42+i*.62, Z0-.70, 20*i, 0, (1, .85, 1)) for i in range(max(int(W*.42/.62), 1))]; [cup(g, W/2-W*.3+.5*i, 1.02, Z0-.24, i+v) for i in range(2)]
    [frame(g, x, 2.12, Z1+.66, .62, .55, cell(2, c_), lit=.8) for x, c_ in ((W/2-.7, 14), (W/2-1.5, 15), (W/2-2.3, 14)) if x > -W/2+1.2]; g.item("plastic_crate_02", -W/2+.45, Z1+.42, 10); g.item("cardboard_box_01", -W/2+.45, Z1+.45, 30, .26); door(g, W, -1, r); return g
@trade("cafe")
def cafe(W, r, v):
    g = Kit(); dark = v == 1; shell(g, W, [PALE, CONC][v], WHITE, WHITE, BRICK if dark else WHITE, tw=[(.74, .70, .63), (.40, .39, .37)][v], tc=[(.70, .69, .66), (.06, .06, .06)][v], tb=(.9, .9, .9) if dark else (.36, .42, .36), tf=[(1, 1, 1), (.8, .8, .8)][v]); L = W-1.1; x = -W/2+L/2+.05
    c = counter(L, r, DARK if dark else PALE, WOOD if dark else TILE, (1, 1, 1)); c.box(-L/2+.15, -L/2+.95, 1.0, 1.36, -.22, .22, tint=(.62, .63, .64), k=METAL); c.box(-L/2+.20, -L/2+.90, 1.36, 1.42, -.20, .20, tint=(.05, .05, .05)); [c.lathe(-L/2+.30+.13*i, .10, [(.030, 1.42), (.040, 1.50), (.036, 1.50), (0, 1.44)], 8, tint=(.75, .72, .66)) for i in range(5)]; [c.tube((-L/2+.35+.28*i, 1.12, .22), (-L/2+.35+.28*i, 1.12, .34), .022, (.06, .05, .05), 0) for i in range(2)]
    X = L/2-.75; c.box(X-.62, X+.62, 1.0, 1.02, -.24, .24, tint=(.6, .6, .6), k=METAL); [c.box(X+a*.61-.008, X+a*.61+.008, 1.02, 1.42, -.24, .24, tint=(.05, .05, .05)) for a in (-1, 1)]; c.box(X-.62, X+.62, 1.40, 1.43, -.24, .24, tint=(.05, .05, .05)); c.box(X-.60, X+.60, 1.21, 1.22, -.22, .16, tint=(.75, .8, .8)); [c.item("croissant", X-.50+.20*i, .10+.02*(i % 2), 20*i, 1.02, .9, boost=.7) for i in range(6)]; c.item("carrot_cake", X-.35, .0, 0, 1.22, .75, boost=.7); c.item("strawberry_chocolate_cake", X+.05, .0, 30, 1.22, .75, boost=.7); c.item("croissant", X+.42, 0, 60, 1.22, 1, boost=.7)
    monitor(c, L/2-1.75 if L > 2.6 else .1, .02, 1.0, 0, .30); g.add(c, x, -3.75); m = max(int(L/1.05), 2); [frame(g, x-L/2+.55+1.02*i, 1.95, Z1+.35, .96, .66, cell(2, [5, 5, 3, 14][i % 4]), lit=.42) for i in range(m)]; g.box(x-L/2, x+L/2, 1.50, 1.535, Z1+.02, Z1+.30, WOOD); [g.lathe(x-L/2+.12+.115*i, Z1+.16, [(.030, 1.535), (.042, 1.62), (.038, 1.62), (0, 1.55)], 7, tint=[(.72, .70, .64), (.10, .10, .11), (.45, .22, .12)][int(r.integers(3))]) for i in range(int(L/.115)) if r.random() < .8]
    if W > 4: g.add(table("round", r), -W/2+.95, -1.30, 20); g.add(table("round", r), -W/2+2.45, -1.45, -35)
    else: g.add(table("round", r), -W/2+1.1, -1.35, 20)
    if W > 5.4: g.add(table("round", r), -W/2+.95, -2.55, 60)
    [pendant(g, -W/2+.9+i*(W-1.6)/max(int(W/1.2)-1, 1), -3.55, 2.0, e=.9) for i in range(int(W/1.2))]; [pendant(g, -W/2+.95+1.5*i, -1.35, 2.05, e=1.0) for i in range(int(W/1.8))]; [g.lamp(q*W/4, -2.4, H-.1, .7) for q in (-1, 1)]; g.add(plant(r, 1.5), W/2-.35, -2.3); g.add(plant(r, .7, (.35, .18, .11)), -W/2+.28, -.62); frame(g, W/2-.03, 1.25, -1.4, .55, .7, cell(2, 8+v), -90); door(g, W, 1, r); return g
@trade("bakery")
def bakery(W, r, v):
    g = Kit(); shell(g, W, PALE, WHITE, WHITE, WOOD, tw=(.76, .71, .62), tc=(.78, .76, .72), sf=1.0); panels(g, W, 2, .55, (.12, 1.4)); [pendant(g, x, -1.75, 1.95, (.50, .28, .10), 1.1) for x in np.linspace(-W/2+.9, W/2-1.5, max(int(W/1.4), 2))]
    for x, z, L in ((-W*.10, -1.70, W-2.2), (-W*.10, -2.95, W-2.2)):
        g.box(x-L/2, x+L/2, .80, .84, z-.38, z+.38, WOOD, step=.7); g.box(x-L/2+.05, x+L/2-.05, .10, .80, z-.33, z+.33, WOOD, (.8, .8, .8), step=.7); n = int(L/.44)
        for i in range(n): q = x-L/2+.22+.44*i; g.item("wicker_basket_01", q, z+.13, 0, .84); [g.item("croissant", q+r.uniform(-.09, .09), z+.13+r.uniform(-.07, .07), r.uniform(0, 360), .90+.03*j, 1.0, (1, .92, .8)) for j in range(4)]; [g.lathe(q+.11*j-.11, z-.20, [(.0, .84), (.05, .85), (.055, .90), (.03, .935), (0, .94)], 9, WOOD, (1.2, .85, .5)) for j in range(3)]
    s = W/2-.30
    for y in (.45, .85, 1.25, 1.65):
        g.box(s-.22, s+.26, y-.03, y, -4.1, -1.2, WOOD); z = -1.32
        while z > -4.0: L = r.uniform(.16, .26); g.lathe(s-.02, z, [(0, y), (.07, y+.01), (.075, y+.07), (.04, y+.115), (0, y+.12)], 8, WOOD, np.array((1.3, .82, .42))*r.uniform(.8, 1.15), el=1.5) if r.random() < .75 else pack(g, s-.05, y, z+.05, 9, .12, .16, .1); z -= L
    c = counter(W*.55, r, WHITE, TILE, (1, 1, 1)); c.item("CashRegister_01", .3, 0, 180, 1.0); c.item("strawberry_chocolate_cake", -.35, 0, 0, 1.0); c.item("carrot_cake", -.75, .05, 0, 1.0); g.add(c, -W*.18, -4.2); [frame(g, -W*.36+i*1.0, 1.9, Z1+.03, .85, .62, cell(2, [3, 5, 14][i % 3]), lit=.5) for i in range(int(W*.8))]; g.add(plant(r, .9), -W/2+.35, -.72); door(g, W, 1, r); return g
@trade("diner")
def diner(W, r, v):
    g = Kit(); shell(g, W, [TILE, DARK][v], WHITE, WHITE, tw=[(.78, .74, .64), (.60, .52, .40)][v], tc=(.80, .79, .76), tf=[(.72, .68, .60), (1, 1, 1)][v], sf=1.0); panels(g, W, 2, .85, (.15, 1.2)); x = W/2-.03
    for s in (-1, 1): g.face((s*x*1.0-(.0 if s < 0 else 0), 0, Z0 if s < 0 else Z1), (0, 0, s*1.0), (0, 1, 0), D, 1.0, WOOD, step=.8) if False else g.box(s*x-.012, s*x+.012, 0, 1.0, Z1+.02, Z0-.05, WOOD, step=.9)
    m = 1 if W < 4.2 else 2
    for i in range(m):
        for j in range(3):
            q = Kit(); q.add(table([PALE, WOOD][v], r)); q.box(-.12, .12, .745, .80, -.05, .05, tint=(.55, .56, .57), k=METAL); q.lathe(.22, .02, [(.04, .745), (.045, .95), (.03, .97), (0, .97)], 8, tint=(.55, .70, .78), k=GLOSS); [q.lathe(.30+.07*a, .12, [(.025, .745), (.032, .84), (.028, .84), (0, .75)], 6, tint=(.60, .61, .62), k=METAL) for a in range(2)]; [q.lathe(-.35+.2*a, .1*(-1)**a, [(.03, .745), (.065, .79), (.06, .79), (0, .76)], 9, tint=[(.70, .68, .62), (.45, .12, .05)][a]) for a in range(2)] if r.random() < .5 else None
            g.add(q, 0 if m == 1 else (-1)**i*(W/4+.02), -1.25-1.32*j, r.uniform(-3, 3))
    y = 1.35; k = [0, 1, 2, 4, 7, 6, 12]; [frame(g, -W/2+.55+.72*i, y, Z1+.03, .56, .72, cell(2, k[(i+v*2) % 7]), edge=(.45, .30, .16)) for i in range(int((W-1.6)/.72)+1)]; [frame(g, -W/2+.03, 1.30, -1.1-.80*i, .58, .60, cell(2, [1, 0, 2, 7][(i+v) % 4]), 90, edge=(.4, .28, .16)) for i in range(4)]; g.add(fridge(1, r, 1.85), W/2-.42, Z1+.66); g.item("wall_clock", W/2-1.3, Z1+.05, 0, 2.2); frame(g, W/2-.03, 1.3, -2.2, .6, .6, cell(2, 4), -90, edge=(.4, .28, .16)); g.item("korean_fire_extinguisher_01", W/2-.25, -.62, 200); door(g, W, 1, r); return g
@trade("wear")
def wear(W, r, v):
    g = Kit(); shell(g, W, [CONC, PALE][v], WHITE, WHITE, tw=(.80, .79, .76), tc=(.80, .80, .79), tb=[(.45, .43, .40), (.74, .72, .68)][v]); panels(g, W, max(int(W/1.6), 2), .8, (.10, 1.5)); g.box(-W/2+.15, W/2-1.45, 0, .14, -1.25, Z0-.08, WHITE, (.78, .77, .74), step=.7); n = max(int((W-1.7)/.72), 1); [g.add(mannequin(r), -W/2+.55+.74*i, -.80+.12*(i % 2), r.uniform(-25, 25), .14) for i in range(n)]
    g.add(rack(1.9, r), -W/2+.34, -2.9, 90); g.add(rack(1.9, r), W/2-.34, -2.9, 90); g.add(rack(min(W-1.6, 2.2), r), 0, Z1+.40)
    if W > 4: g.box(-.60, .60, .70, .74, -3.05, -2.25, PALE, step=.6); [g.box(a*.52-.02, a*.52+.02, 0, .70, b-.02, b+.02, tint=(.05, .05, .05)) for a in (-1, 1) for b in (-2.95, -2.35)]; [g.box(-.50+.36*i, -.20+.36*i, .74, .77+.035*j, -2.62-.34*k, -2.36-.34*k, CLOTH, HUES[int(r.integers(9))]) for i in range(3) for k in range(2) for j in [int(r.integers(1, 5))]]
    [g.box(-W/2+.9, W/2-.9, y-.025, y, Z1+.02, Z1+.34, PALE) for y in (1.95, 2.3)]; [g.box(x, x+.24, y, y+.05*j, Z1+.05, Z1+.30, CLOTH, HUES[int(r.integers(9))]) for x in np.arange(-W/2+.95, W/2-1.2, .30) for y in (1.95, 2.3) for j in [int(r.integers(1, 5))]]; q = Kit(); q.box(-.36, .36, .05, 1.85, -.03, 0, tint=(.05, .05, .05)); q.face((-.33, .08, .003), (1, 0, 0), (0, 1, 0), .66, 1.74, tint=(.42, .46, .48), k=GLOSS); g.add(q, W/2-.10, -1.6, -80); g.add(plant(r, 1.3), W/2-.38, -4.2); door(g, W, 1, r); return g
@trade("drug")
def drug(W, r, v):
    g = Kit(); shell(g, W, TILE, WHITE, WHITE, tw=[(.82, .83, .82), (.80, .72, .70)][v], tc=(.86, .86, .85), sf=1.2); panels(g, W, max(int(W/1.4), 2), .95); c = [PILL, COSM][v]
    def cab(L, h=2.05, lit=.35):
        q = Kit(); q.box(-L/2, L/2, 0, .55, -.38, 0, tint=(.74, .75, .74)); q.box(-L/2, L/2, .55, h, -.38, -.34, tint=(.8, .8, .8), step=.6); q.box(-L/2, L/2, h, h+.10, -.38, .0, tint=[(.10, .42, .22), (.75, .40, .42)][v]); 
        for j in range(4): y = .57+j*.37; q.box(-L/2, L/2, y-.02, y, -.36, -.02, tint=(.82, .82, .82)); q.face((-L/2+.01, y, -.12), (1, 0, 0), (0, 1, 0), L-.02, .26, (c[0], c[1], c[2]+c[4]*.2*j, c[3], c[4]*.2), step=1.1, size=1.1, boost=lit); q.face((-L/2+.01, y+.26, -.12), (1, 0, 0), (0, 0, -1), L-.02, .22, tint=(.7, .7, .7))
        return q
    n = 1; g.add(cab(W-.9), .30, Z1+.40); g.add(cab(3.0), -W/2+.40, -2.6, 90); g.add(cab(2.4), W/2-.40, -3.0, -90); q = counter(W*.52, r, WHITE, WHITE, (.72, .74, .74)); q.item("CashRegister_01", .4, 0, 180, 1.0); [pack(q, -.6+.16*i, 1.0, .15, 6+i, .12, .10, .08) for i in range(4)]; g.add(q, .2, -3.75)
    if W > 4: g.add(gondola(1.6, r, 1.25, 4, "pack"), .0, -1.95, 90 if W < 5 else 0)
    frame(g, 0, 2.25, Z1+.44, 1.3, .42, cell(2, 14), lit=.8); g.item("metal_stool_01", .9, -3.1, 0, 0, (1, .8, 1)); g.add(plant(r, .8), W/2-.35, -.65); door(g, W, 1, r); return g
@trade("office")
def office(W, r, v):
    g = Kit(); shell(g, W, [PALE, TILE][v], WHITE, WHITE, tw=(.78, .77, .73), tc=(.84, .84, .83), sf=1.0, tf=(.9, .9, .9)); panels(g, W, 2, .9, (.6, .6))
    for i in range(1 if W < 4.2 else 2): x = -W/2+1.15+i*(W-2.4); q = Kit(); q.item("metal_office_desk", 0, 0, 0, 0, (.75, .93, .8)); monitor(q, .30, .05, .735, 180, .52); q.item("clipboard", -.35, .1, 20, .735); q.item("classic_laptop", -.15, -.05, 180, .735) if v else None; g.add(q, x, -3.3, 0); g.item("mid_century_lounge_chair" if v else "modern_arm_chair_01", x, -4.15, 0, 0, .82); chair(g, x-.35, -2.45, 180); chair(g, x+.35, -2.45, 180)
    couch(g, -W/2+.42, -1.45, 90, 1.6, (.05, .06, .08)); g.item("side_table_01", -W/2+1.25, -1.45, 0); q = Kit(); q.box(-.55, .55, 0, 1.95, -.36, 0, WHITE, (.55, .55, .54)); q.face((-.52, .10, .003), (1, 0, 0), (0, 1, 0), 1.04, 1.80, BOOKS, step=1.0, size=1.04); g.add(q, W/2-.7, Z1+.38); frame(g, -W/2+1.3, 1.15, Z1+.03, 1.5, 1.25, cell(2, 13), edge=(.5, .5, .5)); frame(g, W/2-.03, 1.4, -2.0, .55, .75, cell(2, 12), -90); frame(g, -W/2+.03, 1.35, -2.9, .6, .8, cell(2, 10), 90); g.item("wall_clock", W/2-.7, Z1+.05, 0, 2.25); g.add(plant(r, 1.6), W/2-.42, -.95); g.item("plastic_bottle_gallon", W/2-.32, -3.5, 0, 1.02, 1.35, (.5, .7, .9)); g.box(W/2-.48, W/2-.16, 0, 1.02, -3.66, -3.34, tint=(.75, .76, .77)); door(g, W, 1, r); return g
@trade("pub")
def pub(W, r, v):
    g = Kit(); shell(g, W, DARK, WOOD, WHITE, [BRICK, WOOD][v], tw=(.55, .50, .45), tc=(.05, .045, .04), sf=1.0); m = 1 if W < 4.2 else 2
    for i in range(m):
        for j in range(2):
            x = 0 if m == 1 else (-1)**i*(W/4+.02); z = -1.30-1.42*j; q = Kit(); q.add(table(WOOD, r)); [q.lathe(-.2+.35*a, .08, [(.035, .745), (.042, .90), (.038, .90), (0, .76)], 8, tint=(.80, .45, .08), k=GLOSS) for a in range(2)]; q.lathe(.05, -.08, [(.03, .745), (.12, .775), (.115, .78), (0, .76)], 10, tint=(.6, .3, .12)); g.add(q, x, z, r.uniform(-4, 4)); pendant(g, x, z, 1.75, [(.30, .05, .03), (.05, .05, .05)][v], 1.25)
    L = W-.9; g.add(counter(L, r, WOOD, WOOD, (.7, .6, .5), 1.05), -.2, -4.15); [g.box(-L/2-.2, L/2-.2, y-.03, y, Z1+.02, Z1+.26, WOOD) for y in (1.30, 1.72)]; x = -L/2-.1
    while x < L/2-.3: g.lathe(x, Z1+.14, [(.036, 1.30), (.036, 1.50), (.013, 1.56), (.013, 1.62), (0, 1.62)], 7, tint=[(.03, .10, .04), (.25, .10, .02), (.45, .30, .08), (.30, .33, .35)][int(r.integers(4))], k=GLOSS, boost=.5); (g.lathe(x+.04, Z1+.14, [(.034, 1.72), (.034, 1.90), (.013, 1.97), (.013, 2.02), (0, 2.02)], 7, tint=[(.55, .42, .15), (.05, .16, .08), (.35, .05, .05)][int(r.integers(3))], k=GLOSS, boost=.5) if r.random() < .8 else None); x += r.uniform(.085, .15)
    g.box(-L/2-.2, L/2-.2, 1.24, 1.262, Z1+.25, Z1+.27, tint=(1.0, .62, .25), k=LAMP); g.lamp(0, Z1+.5, 1.5, .5); g.lamp(-W/4, -4.0, 2.4, .5); g.lamp(W/4, -4.0, 2.4, .5); [frame(g, -W/2+.75+1.0*i, 2.05, Z1+.03, .85, .60, cell(2, [1, 0, 3, 7][(i+v) % 4]), lit=.45) for i in range(int(W-.6))]; soju(g, W/2-.36, -.95, 0, 88); soju(g, W/2-.36, -.95, .24, 92); soju(g, W/2-.36, -1.45, 0, 90); frame(g, -W/2+.04, 1.25, -1.9, .7, .7, cell(2, 4), 90, edge=(.2, .1, .05)); door(g, W, 1, r); return g
@trade("salon")
def salon(W, r, v):
    g = Kit(); shell(g, W, [CONC, PALE][v], WHITE, WHITE, tw=[(.80, .78, .75), (.62, .50, .46)][v], tc=(.82, .82, .81), tf=(.95, .95, .95)); panels(g, W, 2, .9, (.10, 1.5)); n = 3
    for s in (-1, 1) if W > 4 else (-1,):
        for i in range(n):
            q = Kit(); q.box(-.38, .38, .78, 2.12, -.03, 0, tint=(1.0, .93, .80), k=LAMP); q.box(-.35, .35, .81, 2.09, 0, .012, tint=(.05, .05, .05)); q.face((-.34, .82, .014), (1, 0, 0), (0, 1, 0), .68, 1.26, tint=(.40, .45, .47), k=GLOSS); q.box(-.42, .42, .70, .74, 0, .26, PALE); [q.lathe(-.3+.09*a, .13, [(.02, .74), (.022, .86), (.008, .89), (0, .92)], 6, tint=[(.05, .05, .05), (.7, .6, .4), (.6, .3, .35)][a % 3], k=GLOSS) for a in range(4)]; q.lamps.append((np.array([0, 1.5, .25]), .25)); z = -1.45-1.32*i; g.add(q, s*(W/2-.04), z, -90*s); swivel(g, s*(W/2-.98), z, 90*s+r.uniform(-25, 25))
    c = counter(1.3, r, WHITE, DARK, (1, 1, 1), 1.05); monitor(c, .2, 0, 1.05, 180, .4); c.item("ceramic_vase_01", -.4, 0, 0, 1.05, .8); g.add(c, 0 if W > 4 else .6, -4.35); couch(g, 0 if W > 5 else W/2-.45, -.95 if W < 5 else Z0-.62, 180 if W > 5 else -90, 1.4, (.32, .26, .22)); frame(g, 0, 1.5, Z1+.03, .9, .9, cell(2, 6)); frame(g, 1.1, 1.6, Z1+.03, .55, .7, cell(2, 10)); g.add(plant(r, 1.5), W/2-.35, Z1+.45); door(g, W, 1, r); return g
@trade("tech")
def tech(W, r, v):
    g = Kit(); shell(g, W, PALE, WHITE, WHITE, tw=(.82, .82, .81), tc=(.86, .86, .86), tf=(1, 1, 1)); panels(g, W, max(int(W/1.5), 2), .95, (.12, 1.6)); n = 1 if W < 4.4 else 2
    for i in range(n):
        x = 0 if n == 1 else (-1)**i*W*.23
        for z in (-1.6, -3.0): g.box(x-.42, x+.42, .86, .91, z-.55, z+.55, PALE, step=.6); [g.box(x+a*.36-.03, x+a*.36+.03, 0, .86, z+b*.48-.03, z+b*.48+.03, tint=(.60, .60, .60), k=METAL) for a in (-1, 1) for b in (-1, 1)]; [(g.box(x+a*.22-.04, x+a*.22+.04, .945, .955, z-.42+.28*k-.08, z-.42+.28*k+.08, tint=(.03, .03, .035)), g.face((x+a*.22-.036, .957, z-.42+.28*k+.075), (1, 0, 0), (0, 0, -1), .072, .15, SCREEN, k=LAMP, tint=(.7, .7, .7)), g.box(x+a*.22-.015, x+a*.22+.015, .91, .945, z-.42+.28*k-.015, z-.42+.28*k+.015, tint=(.7, .7, .7))) for a in (-1, 1) for k in range(4)]
    m = int(W/1.25); [frame(g, -W/2+.7+(W-1.4)/max(m-1, 1)*i, .95, Z1+.05, 1.02, 1.55, [cell(2, 14), SCREEN, cell(2, 15), cell(2, 11)][(i+v) % 4], lit=.8, edge=(.7, .7, .7)) for i in range(m)]; [frame(g, s*(W/2-.03), 1.0, z, .95, 1.4, [cell(2, 14), SCREEN][(j+(s > 0)) % 2], -90*s, lit=.75, edge=(.7, .7, .7)) for s in (-1, 1) for j, z in enumerate((-1.5, -3.2))]; g.add(counter(1.6, r, WHITE, WHITE, (.8, .8, .8)), 0, -4.45); g.add(plant(r, 1.2), W/2-.36, -.8); door(g, W, 1, r); return g
@trade("goods")
def store(W, r, v):
    g = Kit(); shell(g, W, PALE, WHITE, WHITE, tw=(.74, .70, .62), tc=(.82, .81, .79), sf=1.0); panels(g, W, 2, .85, (.12, 1.4)); [g.item("wooden_display_shelves_01", s*(W/2-.26), z, 90*s if False else (0 if s < 0 else 180), 0, (1, 1.05, 1.0)) for s in (-1, 1) for z in (-1.6, -2.8, -4.0)]
    fl = lambda q, x, z, y: ([q.lathe(x+r.uniform(-.07, .07), z+r.uniform(-.07, .07), [(0, y+.18), (.035, y+.22+k_), (.045, y+.26+k_), (0, y+.25+k_)], 6, tint=[(.70, .08, .12), (.80, .45, .05), (.72, .30, .45), (.78, .76, .70), (.45, .16, .50)][int(r.integers(5))]) for k_ in r.uniform(0, .12, 7)], [q.tube((x, y+.1, z), (x+r.uniform(-.12, .12), y+.24, z+r.uniform(-.12, .12)), .012, (.05, .13, .03), 0, 3) for _ in range(8)])
    if v == 1:
        for i in range(int((W-1.7)/.36)): x = -W/2+.75+.36*i; [(g.lathe(x, z, [(.10, y), (.13, y+.22), (.12, y+.22), (0, y+.1)], 9, tint=(.45, .46, .47), k=METAL), fl(g, x, z, y+.05)) for z, y in ((-.75, 0), (-1.12, .30))]
        g.box(-W/2+.5, W/2-1.3, 0, .30, -1.32, -.94, WOOD); [g.add(plant(r, r.uniform(.6, 1.6)), x, z) for x, z in ((-W/2+.8, -2.4), (-W/2+1.3, -3.4), (W/2-1.0, -2.3), (0, -4.6), (W/2-.9, -4.4))]
    else:
        for i in range(2 if W > 4.4 else 1): g.add(gondola(1.8, r, 1.15, 3, "mix", back=(.6, .5, .38)), (i-.5)*1.5 if W > 4.4 else 0, -2.4, 90)
        g.box(-W/2+.4, W/2-1.4, .0, .55, -.98, -.50, WOOD, step=.7); [(g.item(["book_encyclopedia_set_01", "ceramic_vase_03", "wicker_basket_02", "tea_set_01", "ceramic_vase_01"][int(r.integers(5))], x, -.74, r.uniform(-30, 30), .55)) for x in np.arange(-W/2+.6, W/2-1.5, .38)]
        for s in (-1, 1):
            for z in (-1.6, -2.8, -4.0): [pack(q_, 0, 0, .08, int(r.integers(16)), .13, .13, .1) or g.add(q_, s*(W/2-.28), z+a, 90*-s, y) for y in (.42, .80, 1.18) for a in (-.34, -.12, .12, .34) for q_ in [Kit()]]
    c = counter(1.4, r, WOOD, PALE, (1, 1, 1)); c.item("CashRegister_01", .2, 0, 180, 1.0); g.add(c, 0, -4.35); g.box(-W/2+1, W/2-1, 1.5, 1.53, Z1+.02, Z1+.28, WOOD); [pack(g, x, 1.53, Z1+.22, int(r.integers(16)), .15, .18, .1) for x in np.arange(-W/2+1.1, W/2-1.1, .19)]; frame(g, 0, 1.95, Z1+.03, .9, .6, cell(2, 9)); door(g, W, 1, r); return g
@trade("empty")
def lobby(W, r, v):
    """큰 건물의 로비: 0 안내대, 1 쉬는 자리, 2 출입 개찰구, 3 비어 있는 상가"""
    if v == 3: return vacant(W, r, v)
    g = Kit(); shell(g, W, [TILE, PALE, TILE][v], WHITE, WHITE, [WOOD, WHITE, CONC][v], tf=[(.62, .60, .57), (.80, .78, .74), (.34, .34, .35)][v], tw=(.60, .58, .54), tc=(.80, .79, .77), tb=[(.85, .74, .60), (.44, .41, .37), (.55, .54, .52)][v], sf=1.4)
    for x in np.arange(-W/2+.6, W/2-.3, 1.1): [(g.lathe(x, z, [(.06, H-.012), (0, H-.013)], 10, tint=(1.0, .90, .74), k=LAMP), g.lamp(x, z, H-.05, .28)) for z in (-1.0, -2.6, -4.2)]
    g.box(-W/2+.1, W/2-.1, H-.10, H-.07, Z1+.10, Z1+.14, tint=(1.0, .84, .60), k=LAMP); [g.lamp(x, Z1+.30, H-.25, .45) for x in np.linspace(-W/2+.6, W/2-.6, 4)]   # 뒷벽을 훑는 간접등
    if v == 0:
        [g.box(x-.018, x+.018, 0, H-.12, Z1+.02, Z1+.07, WOOD, (.75, .62, .48)) for x in np.arange(-W/2+.08, W/2, .13)]; L = min(W-1.6, 2.8); g.box(-L/2, L/2, 0, 1.06, -4.05, -3.55, TILE, (.50, .47, .43), step=.6, size=1.2); g.box(-L/2-.05, L/2+.05, 1.06, 1.10, -4.10, -3.50, PALE); g.box(-L/2+.05, L/2-.05, .06, .09, -3.55, -3.53, tint=(1.0, .80, .55), k=LAMP); g.lamp(0, -3.35, .15, .3)
        monitor(g, -.45, -3.85, 1.0, 180, .5); g.item("ceramic_vase_01", L/2-.3, -3.8, 0, 1.10, 1.1); swivel(g, .2, -4.45, 0); frame(g, 0, 1.75, Z1+.09, 1.7, .42, WHITE, edge=(.35, .30, .22)); [g.add(plant(r, 1.7, (.16, .16, .17)), s*(W/2-.45), z) for s, z in ((-1, -4.4), (1, -.95))]; couch(g, -W/2+.50, -1.7, 90, 1.7, (.09, .10, .11))
    elif v == 1:
        g.box(-1.35, 1.35, .004, .016, -3.6, -1.35, CLOTH, (.34, .33, .31), step=.6); couch(g, 0, -3.75, 0, min(W-1.4, 2.2), (.30, .27, .23)); [g.item("mid_century_lounge_chair", s*.95, -1.75, 180-18*s, 0, .85) for s in (-1, 1)]; g.item("coffee_table_round_01", 0, -2.65, 0); g.item("ceramic_vase_03", .1, -2.6, 0, .42, .5); q = Kit(); q.box(-1.05, 1.05, 0, 1.30, -.05, 0, tint=(.10, .09, .08))
        cols = [(.52, .30, .10), (.10, .20, .26), (.62, .56, .46), (.36, .10, .07), (.20, .26, .18)]; [q.box(x0, x0+w_, y0, y0+h_, 0, .008+.006*i, tint=cols[i % 5]) for i, (x0, y0, w_, h_) in enumerate(((-.98, .06, 1.96, 1.18), (-.80, .20, .70, .80), (-.20, .48, .85, .62), (.25, .15, .55, .52), (-.55, .75, .42, .36)))]; g.add(q, 0, Z1+.07, 0, 1.05); g.lamp(0, Z1+.9, 2.6, .8)
        g.lathe(-W/2+.45, -4.4, [(.14, 0), (.14, .02), (.012, .03), (.012, 1.55)], 12, tint=(.08, .08, .08), k=METAL); g.lathe(-W/2+.45, -4.4, [(.19, 1.52), (.14, 1.82), (.13, 1.82), (.18, 1.52)], 14, tint=(1.0, .84, .62), k=LAMP); g.lamp(-W/2+.45, -4.2, 1.6, .5); [g.add(plant(r, h, (.60, .58, .54)), x, z) for x, z, h in ((W/2-.45, -4.45, 1.9), (W/2-.40, -.9, 1.3))]
    else:
        n = max(int((W-1.0)/.95), 2)
        for i in range(n+1):
            x = (i-n/2)*.92; g.box(x-.09, x+.09, 0, .98, -3.5, -2.1, tint=(.62, .63, .64), k=METAL); g.box(x-.095, x+.095, .98, 1.01, -3.52, -2.08, tint=(.03, .03, .035), k=GLOSS); g.box(x-.03, x+.03, 1.012, 1.016, -2.30, -2.20, tint=(.10, .85, .35), k=LAMP)
            if i < n: [g.box(x+.10+.40*s, x+.44+.40*s, .22, .92, -2.83, -2.815, tint=(.40, .50, .50), k=GLOSS) for s in (0, 1)]
        [g.box(x-.42, x+.42, 0, 2.2, Z1+.02, Z1+.06, tint=(.42, .42, .43), k=METAL) for x in np.arange(-W/2+.9, W/2-.6, 1.25)]; [g.box(x-.005, x+.005, 0, 2.2, Z1+.061, Z1+.065, tint=(.03, .03, .03)) for x in np.arange(-W/2+.9, W/2-.6, 1.25)]; [g.box(x+.52, x+.58, 1.10, 1.22, Z1+.02, Z1+.04, tint=(1.0, .55, .20), k=LAMP) for x in np.arange(-W/2+.9, W/2-.9, 1.25)]; [g.add(plant(r, 1.6, (.16, .16, .17)), s*(W/2-.40), -1.05) for s in (-1, 1)]
    door(g, W, 1, r); return g
def vacant(W, r, v):
    g = Kit(); shell(g, W, CONC, CONC, CONC, tf=(.55, .55, .54), tw=(.62, .62, .60), tc=(.42, .42, .42), sf=1.2); g.lamp(0, -2.5, 2.7, .6); g.item("wooden_ladder", -W/4, -3.6, 25); [g.item("cardboard_box_01", x, z, a, y) for x, z, a, y in ((W/4, -4.3, 10, 0), (W/4+.5, -4.4, -20, 0), (W/4+.2, -4.35, 40, .34), (-W/3, -1.6, 70, 0))]; g.item("trashbag", W/3, -3.4, 0); g.item("cement_bag" if "cement_bag" in ITEMS else "compost_bags", -W/3, -4.4, 0); g.item("plastic_broom", W/2-.5, -2.2, 60); [g.tube((x, H, z), (x+.1, 2.2, z+.05), .006, (.05, .05, .05), 0, 3) for x, z in ((-W/5, -2), (W/6, -3.2))]; g.item("plastic_crate_03", 0, -2.6, 30); return g

def bake(g, W):
    """꼭짓점마다 전등 빛과 창빛. 전등은 점으로 보고 가려짐을 광선으로 확인한다"""
    P = np.concatenate(g.P); U = np.concatenate(g.U); L = np.concatenate(g.L); C = np.concatenate(g.C); K = np.concatenate(g.K); B = np.concatenate(g.B); S = np.concatenate(g.S); n = np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0]); a = np.linalg.norm(n, axis=1); ok = a > 1e-9; P, U, L, C, K, B, S, n, a = P[ok], U[ok], L[ok], C[ok], K[ok], B[ok], S[ok], n[ok], a[ok]; fn = n/a[:, None]
    # 부드러운 법선: 같은 자리에서 60도 안쪽으로 만나는 면끼리
    N = np.repeat(fn[:, None], 3, 1); q = np.round(P.reshape(-1, 3), 4); u, inv = np.unique(q, axis=0, return_inverse=True); inv = inv.reshape(-1); sm = np.repeat(S == 1, 3); fnv = np.repeat(fn, 3, 0); w = np.repeat(a, 3); o = np.argsort(inv, kind="stable"); st = np.r_[0, np.flatnonzero(np.diff(inv[o]))+1, len(o)]; Nf = N.reshape(-1, 3).copy()
    for i, j in zip(st[:-1], st[1:]):
        k = o[i:j]; k = k[sm[k]]
        if len(k) > 1: M = fnv[k]@fnv[k].T > .5; v = (M*w[k][None])@fnv[k]; Nf[k] = v/np.maximum(np.linalg.norm(v, axis=1, keepdims=True), 1e-9)
    N = Nf; V = P.reshape(-1, 3); m = trimesh.Trimesh(P.reshape(-1, 3), np.arange(len(V)).reshape(-1, 3), process=False); solid = K != LAMP; m = trimesh.Trimesh(P[solid].reshape(-1, 3), np.arange(solid.sum()*3).reshape(-1, 3), process=False); ray = trimesh.ray.ray_pyembree.RayMeshIntersector(m) if hasattr(trimesh.ray, "ray_pyembree") else m.ray
    key = np.round(np.c_[V, N*8], 2); _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True); inv = inv.reshape(-1); X, M = V[first], N[first]; ce = np.repeat(P.mean(1), 3, 0)[first]-X; O = X+ce*np.minimum(.12, .03/np.maximum(np.linalg.norm(ce, axis=1), 1e-6))[:, None]+M*np.where(np.repeat(S == 2, 3)[first], .075, .012)[:, None]; E = np.zeros(len(X)); w0 = np.zeros(len(X))
    def seen(T, idx):
        d = T-O[idx]; l = np.linalg.norm(d, axis=1); h = ray.intersects_any(O[idx], d/l[:, None]) if False else None
        loc, ir, _ = ray.intersects_location(O[idx], d/l[:, None], multiple_hits=False); v = np.ones(len(idx), bool); v[ir[np.linalg.norm(loc-O[idx][ir], axis=1) < l[ir]-.09]] = False; return v
    for p, e in g.lamps:
        d = p-X; l2 = (d*d).sum(1); l = np.sqrt(l2); c = (M*d).sum(1)/l; idx = np.flatnonzero(c > .01); f = c[idx]*e*1.9/(l2[idx]+.10)*np.clip(.35+.65*d[idx, 1]/l[idx], .15, 1); v = seen(np.broadcast_to(p, (len(idx), 3)), idx); E[idx] += f*v
    r = np.random.default_rng(1); R = 18
    for i in range(R):   # 고른 간접광: 짧은 광선이 막히지 않은 비율
        s = r.normal(size=(len(X), 3)); s /= np.linalg.norm(s, axis=1)[:, None]; s = M+s*.98; s /= np.linalg.norm(s, axis=1)[:, None]; w0 += ~(np.isin(np.arange(len(X)), (lambda q: q[1][np.linalg.norm(q[0]-O[q[1]], axis=1) < .55])(ray.intersects_location(O, s, multiple_hits=False))))
    ao = w0/R; F = np.zeros(len(X)); Q = 14; wx, wy = r.uniform(-W/2+.2, W/2-.2, Q), (np.arange(Q)+.5)/Q*2.6+.1
    for x, y in zip(wx, wy): T = np.array([x, y, Z0+.02]); d = T-X; l2 = (d*d).sum(1); l = np.sqrt(l2); c = (M*d).sum(1)/l; c2 = d[:, 2]/l; idx = np.flatnonzero((c > .01)&(c2 > .01)); F[idx] += c[idx]*c2[idx]/(l2[idx]+.05)*(W-.4)*2.6/np.pi/Q*seen(np.broadcast_to(T, (len(idx), 3)), idx)
    E = E+.42*ao; Fw = np.clip(F, 0, 1)*.92+.05*ao; return P, U, N, L, C, K, E[inv]+np.repeat(B, 3), Fw[inv]
def job(a):
    n, W, v = a; r = np.random.default_rng(abs(hash((n, v))) % 1000 if False else sum(map(ord, n))*7+v*31+int(W*10)); g = G[n](W, r, v); P, U, N, L, C, K, E, F = bake(g, W); nv = len(P)*3; q = np.zeros(nv, dtype=[("p", "<i2", 3), ("n", "i1", 3), ("k", "u1"), ("u", "<u2", 2), ("e", "u1"), ("f", "u1"), ("c", "u1", 3), ("l", "u1")])
    q["p"] = np.round(P.reshape(-1, 3)*2000); q["n"] = np.round(N*127); q["k"] = np.repeat(K, 3); q["l"] = np.repeat(L, 3); q["u"] = np.round(np.clip(U.reshape(-1, 2), 0, 1)*65535); q["e"] = np.clip(E/3*255, 0, 255); q["f"] = np.clip(F*255, 0, 255); q["c"] = np.round(np.clip(np.repeat(C, 3, 0), 0, 1)**(1/2.2)*255)
    u, i = np.unique(q, return_inverse=True); return a, u, i.reshape(-1).astype("<u4")
def main():
    w = sys.argv[1:]; J = [(n, W, v) for n in G for W in (3.6, 4.6, 5.8) for v in {"mart": (0,), "empty": (0, 1, 2, 3)}.get(n, (0, 1)) if not w or n in w]
    with Pool(4) as p: R = p.map(job, J, 1)
    head = {}; data = b""
    for (n, W, v), u, i in R: head[f"{n}_{int(W*10)}_{v}"] = [len(data), len(u), len(i)]; data += u.tobytes(); data += i.tobytes(); print(n, W, v, "꼭짓점", len(u), "삼각형", len(i)//3)
    if w: pickle.dump((head, data), open("/home/user/geo-work/kit/try.pkl", "wb")); return
    h = json.dumps(dict(parts=head)).encode(); h += b" "*((4-len(h) % 4) % 4); open(OUT, "wb").write(struct.pack("<I", len(h))+h+data); print(len(data)//1024, "KB")
if __name__ == "__main__": main()
