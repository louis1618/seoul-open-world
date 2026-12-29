"""자동차, 버스, 트럭, 비행기 모델. 앞=-z, 오른쪽=+x, 위=+y, 바닥 y=0에서 만들고 저장할 때 무게중심으로 옮긴다."""
import sys, numpy as np
from meshkit import *
import cabin, cockpit
MIRROR = 26; LIVERY = 27
OUT = "/home/user/seoul-open-world/assets/models/vehicles.bin"
Q_ = 1.0   # 세밀도: 멀리서 쓰는 모델은 낮춘다
ROOM = dict(t_sedan=(.95, 1.38, .02), t_taxi=(.95, 1.38, .02), t_sport=(.83, 1.16, .10), t_suv=(1.05, 1.58, -.05), t_mini=(.97, 1.47, -.02), t_van=(1.12, 1.90, -.62), t_truck=(1.17, 1.78, -1.16))   # 창턱, 지붕, 앞좌석 등받이

def curve(keys, n):
    """꼭짓점 표를 매끄럽게 잇는다. keys: (k, 값들)"""
    k = np.arange(len(keys)); return PchipInterpolator(k, np.asarray(keys, float), axis=0)

class Body:
    """세단·쿠페·SUV 차체. 표의 한 줄 = 앞에서 뒤로 가는 한 지점.
    zc,yc 가운데 선 / zr,yr,xr 지붕선 / zb,yb,xb 창 아래 선 / xs 아래쪽 반너비"""
    def __init__(s, keys, marks, axle, rw, arch, sill, nose, tail, bulge=0.035, tumble=0.0):
        s.f = curve(keys, 1); s.K = len(keys); s.marks = marks; s.axle = axle; s.rw = rw; s.arch = arch; s.sill = sill; s.nose = nose; s.tail = tail; s.bulge = bulge
        u = np.linspace(0, s.K-1, 4000); s._u = u; s._z = np.maximum.accumulate(s.f(u)[:, 5]+np.arange(4000)*1e-9)
    def u_at(s, z): return np.interp(z, s._z, s._u)
    def low(s, z):
        y = np.full_like(z, s.sill)
        for a in s.axle: d = np.abs(z-a); y = np.where(d < s.arch, np.maximum(y, s.rw+np.sqrt(np.maximum(s.arch**2-d**2, 0))), y)
        return y
    def side(s, k, t):
        """창 아래 옆면. t: 0 창 아래 선 → 1 맨 아래. k: 표에서 읽은 값"""
        z, yb, xb, xs = k[..., 5], k[..., 6], k[..., 7], k[..., 8]; yl = s.low(z); y = yb+(yl-yb)*t; h = np.clip((y-s.sill)/np.maximum(yb-s.sill, .1), 0, 1)
        x = xs+(xb-xs)*np.clip(h, 0, 1)**0.8+s.bulge*np.sin(np.pi*np.clip(h, 0, 1)**0.85)-0.05*np.clip(1-h*4.2, 0, 1)**2
        x += 0.010*np.exp(-((h-0.80)/0.055)**2)-0.012*np.exp(-((h-0.66)/0.09)**2)+0.012*np.exp(-((h-0.16)/0.05)**2)   # 어깨 선과 문 아래 면
        for a in s.axle: x += 0.022*np.exp(-((np.hypot(z-a, y-s.rw)-s.arch-0.02)/0.055)**2)   # 펜더 볼륨
        return np.stack(np.broadcast_arrays(x, y, z), -1)
    def top(s, k, q):
        zc, yc, zr, yr, xr = (k[..., i] for i in range(5)); a = np.abs(q); f, c = s.f(0.)[0], s.f(float(s.marks["cowl"]))[0]; w = np.clip((c-zc)/.45, 0, 1)*np.clip((zc-f)/.30, 0, 1)   # 보닛: 양옆에서 앞으로 모이는 접힌 선과 그 안쪽의 얕은 골
        m = .70-.16*np.clip((c-zc)/(c-f), 0, 1); y = yr+(yc-yr)*(1-a**2.3)+w*(.013*np.exp(-((a-m)/.075)**2)-.007*np.exp(-((a-m+.20)/.11)**2)); return np.stack(np.broadcast_arrays(xr*q, y, zc+(zr-zc)*a**2.4), -1)
    def green(s, k, t):
        a = k[..., [4, 3, 2]]; b = k[..., [7, 6, 5]]; p = a+(b-a)*t[..., None] if np.ndim(t) else a+(b-a)*t
        d = np.linalg.norm(b-a, axis=-1); p = p.copy(); p[..., 0] += np.sin(np.pi*np.asarray(t))*np.minimum(d, .5)*0.055; return p
    def corner(s, end, t):
        k = s.f(0. if end < 0 else float(s.K-1)); return s.side(np.broadcast_to(k, np.shape(t)+(9,)), np.asarray(t, float))
    def face(s, end, a, t):
        """앞뒤 범퍼 면. a: -1~1 좌우, t: 0 위 → 1 아래"""
        a, t = np.broadcast_arrays(np.asarray(a, float), np.asarray(t, float)); c = s.corner(end, t); pr = s.nose if end < 0 else s.tail
        zc = np.interp(t, pr[0], pr[1]) if len(pr[0]) < 3 else PchipInterpolator(pr[0], pr[1])(t); k = s.f(0. if end < 0 else float(s.K-1))
        topc = s.top(np.broadcast_to(k, a.shape+(9,)), a); y = c[..., 1]+(topc[..., 1]-c[0, ..., 1] if False else (topc[..., 1]-k[6])*(1-t)**3)
        x = c[..., 0]*np.sin(np.clip(a, -1, 1)*np.pi/2*0.80)/np.sin(np.pi/2*0.80); w = 1-np.sqrt(np.maximum(1-np.abs(a)**3.4*0.985, 0)); w /= 1-np.sqrt(1-.985)
        z = zc+(c[..., 2]-zc)*w; z = z*(1-(1-t)**8)+((1-t)**8)*topc[..., 2]; return np.stack(np.broadcast_arrays(x, y, z), -1)

def patch(p, F, a, b, mat, off=0.0, flip=False, n=(12, 8), smooth=40, uv=False):
    """곡면 F(a,b) 위에 덧붙인 조각. a, b는 (0,0)(1,0)(1,1)(0,1) 네 모서리의 매개변수 또는 격자."""
    if np.ndim(a) == 1:
        n = (max(2, int(n[0]*Q_)), max(2, int(n[1]*Q_)))
        s, t = np.meshgrid(np.linspace(0, 1, n[0]), np.linspace(0, 1, n[1]), indexing="ij"); w = [(1-s)*(1-t), s*(1-t), s*t, (1-s)*t]; A = sum(q*w_ for q, w_ in zip(a, w)); B = sum(q*w_ for q, w_ in zip(b, w)); U = np.stack([s, t], -1)
    else: A, B = a, b; U = None
    P = F(A, B); e = 1e-3; da = F(A+e, B)-F(A-e, B); db = F(A, B+e)-F(A, B-e); N = np.cross(da, db); N /= np.linalg.norm(N, axis=-1, keepdims=True)+1e-12
    out = np.sign((N*(P-[0, .6, 0])).sum(-1).mean()) or 1; N *= out; Q = P+N*off; fl = np.sign((np.cross(Q[1:, :-1]-Q[:-1, :-1], Q[:-1, 1:]-Q[:-1, :-1])*N[:-1, :-1]).sum(-1).mean()) < 0
    p.grid(Q, mat, flip=not (not fl) if False else fl, uv=lens(Q) if mat == HEAD else U if uv else None, smooth=smooth); return Q, N, fl
def lens(P):
    """전조등 안쪽 좌표: x는 높이를 1로 본 가로 자리, y는 위에서 아래로 0~1에 2*(가로세로비*4)를 더한 값"""
    n, m = P.shape[:2]; a, b = P[:, m//2], P[n//2]; W = np.linalg.norm(np.diff(a, axis=0), axis=1).sum(); H = np.linalg.norm(np.diff(b, axis=0), axis=1).sum(); k = max(1, round(W/max(H, 1e-4)*4))
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(a, axis=0), axis=1))]/max(W, 1e-6); t = np.r_[0, np.cumsum(np.linalg.norm(np.diff(b, axis=0), axis=1))]/max(H, 1e-6); t = 1-t if b[-1, 1] > b[0, 1] else t
    S, T = np.meshgrid(s*k/4, t, indexing="ij"); return np.stack([S, T+2*k], -1)
def glaze(p, belt, top, zf):
    """유리에 실내 치수를 적는다: 창턱 높이, 지붕 높이, 앞좌석 등받이 자리. 셰이더가 유리 너머의 좌석과 맞은편 창을 그린다"""
    for m, u in zip(p.m, p.uv): u[m == DGLASS] = [belt+10*round(top*100), zf+10]
    return p

def glazed(nm, p): return glaze(p, *ROOM[nm]) if nm in ROOM else p
def ribbon(p, F, a, b, mat, w=0.0045, off=0.0015):
    """이음매: 매개변수 선을 따라 난 가는 띠"""
    if Q_ < .5: return
    a, b = np.asarray(a, float), np.asarray(b, float); P = F(a, b); e = 1e-3; N = np.cross(F(a+e, b)-F(a-e, b), F(a, b+e)-F(a, b-e)); N /= np.linalg.norm(N, axis=-1, keepdims=True)+1e-12; N *= np.sign((N*(P-[0, .6, 0])).sum(-1))[..., None]
    T = np.gradient(P, axis=0); S = np.cross(N, T); S /= np.linalg.norm(S, axis=-1, keepdims=True)+1e-12; G = np.stack([P+S*w+N*off, P-S*w+N*off]); fl = (np.cross(G[1, 0]-G[0, 0], G[0, 1]-G[0, 0])*N[0]).sum() < 0; p.grid(G, mat, flip=fl, smooth=80)

def wheel(r, w, spokes, style=0):
    """바깥 면이 +x를 보는 바퀴"""
    if Q_ < .15:
        p = Part(); h = w/2; p.lathe([(-h, r*.6), (-h, r), (h, r), (h, r*.68)], RUBBER, 12, smooth=30); p.lathe([(h*.9, r*.70), (h*.7, 0)], ALLOY, 12); p.orient(0, np.array([-h, 0, 0])); return p
    p = Part(); h = w/2; R = r*0.70; sg_ = 40 if Q_ > .5 else 14
    tyre = [(-h*0.80, R), (-h*0.98, R+.012), (-h, r*0.86), (-h*0.90, r*0.965), (-h*0.72, r*0.995), (-h*0.35, r), (0, r), (h*0.35, r), (h*0.72, r*0.995), (h*0.90, r*0.965), (h, r*0.86), (h*0.98, R+.012), (h*0.80, R)]
    p.lathe(tyre if Q_ > .5 else tyre[::3], RUBBER, sg_); p.orient(0, np.zeros(3)*0)
    i = len(p.t); p.lathe([(h*0.80, R), (h*0.86, R-.004), (h*0.84, R-.016), (h*0.45, R-.028), (-h*0.80, R-.03)], ALLOY, sg_)
    t = p.t[i]; n = np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0]); c = t.mean(1); rad = c*[0, 1, 1]; f = (n*np.where(c[:, :1] > h*.83, [1, 0, 0], -rad)).sum(1) < 0; t[f] = t[f][:, ::-1]
    if spokes < 0:   # 화물차와 버스의 강철 휠: 우묵한 원반에 둥근 구멍과 바퀴 너트
        j = len(p.t); p.lathe([(h*.66, R-.022), (h*.40, R*.90), (h*.26, R*.80), (h*.30, R*.62), (h*.52, R*.50), (h*.58, R*.36), (h*.58, .0)], ALLOY, 40 if Q_ > .5 else 14); p.orient(j, np.array([-h*2, 0, 0])); m_ = -spokes
        for k in range(m_):
            a = 2*np.pi*(k+.5)/m_; C = np.array([h*.285, np.cos(a)*R*.72, np.sin(a)*R*.72]); q = Part(); q.lathe([(.006, .001), (.006, R*.105), (.0, R*.125)], RUBBER, 14 if Q_ > .5 else 6); q.orient(0, np.array([-.1, 0, 0])); p.add(q, off=C)
            if Q_ > .5: a = 2*np.pi*k/m_; q = Part(); q.lathe([(.0, .013), (.020, .012), (.024, .008), (.024, .001)], ALLOY, 6); q.orient(0, np.array([-.02, 0, 0])); p.add(q, off=(h*.58, np.cos(a)*R*.43, np.sin(a)*R*.43))
        j = len(p.t); p.lathe([(h*.58, R*.27), (h*.86, R*.24), (h*.92, R*.17), (h*.92, .001)], PLASTIC, 24 if Q_ > .5 else 8); p.orient(j, np.array([0, 0, 0])); return p
    # 살
    for k in range(spokes):
        a = 2*np.pi*k/spokes
        for off in ((-.10, .10) if style == 1 else (0,)):
            for (r0, r1, w0, w1, x0, x1) in ((0.035, R-.018, 0.030 if style != 2 else .036, 0.017 if style != 2 else .074, h*0.62, h*0.74),):
                n = 6 if Q_ > .5 else 3; rr = np.linspace(r0, r1, n); ww = np.linspace(w0, w1, n)*(1-.25*np.sin(np.linspace(0, np.pi, n))); xx = np.linspace(x0, x1, n)-0.012*np.sin(np.linspace(0, np.pi, n)); aa = a+off*np.linspace(.2, 1, n)
                er = np.stack([0*aa, np.cos(aa), np.sin(aa)], -1); et = np.stack([0*aa, -np.sin(aa), np.cos(aa)], -1); C = er*rr[:, None]+np.array([1, 0, 0])*xx[:, None]
                sec = [C-et*ww[:, None]-[.030, 0, 0], C-et*ww[:, None]*.82, C+et*ww[:, None]*.82, C+et*ww[:, None]-[.030, 0, 0]]; j = len(p.t); p.grid(np.array(sec), ALLOY, smooth=25); p.orient(j, C.mean(0)-[.05, 0, 0])
    j = len(p.t); p.lathe([(h*.40, .0), (h*.40, .062), (h*.70, .060), (h*.78, .045), (h*.78, 0)], ALLOY, 24); p.orient(j, np.array([h*.5, 0, 0])); j = len(p.t); p.lathe([(h*.785, .001), (h*.785, .028), (h*.77, .032)], GLOSS, 20); p.orient(j, np.array([0, 0, 0.]))
    j = len(p.t); p.lathe([(0.0, .07), (.0, R*.80), (.022, R*.80), (.022, .07)], DISC, 36, smooth=20); p.orient(j, np.array([.011, 0, 0])); return p

def caliper(R, h, red):
    p = Part(); p.box((h*.12, R*.55, 0.0), (.045, .055, .10), REDP if red else PLASTIC, .015); return p

def seat(p, x, z, y, mat=DARK, low=1.0):
    if low < 1: q = Part(); seat(q, 0, 0, 0, mat); return p.add(q, M=np.diag([1, low, 1.0]), off=(x, y, z))
    p.box((x, y+.30, z), (.245, .085, .255), mat, .06); c, s = np.cos(.28), np.sin(.28); M = np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
    p.box((x, y+.66, z+.30), (.235, .33, .065), mat, .055, M); p.box((x, y+1.03 if y < .3 else y+1.0, z+.385), (.12, .085, .045), mat, .04, M)
    for sd in (-1, 1): p.box((x+sd*.20, y+.62, z+.25), (.05, .26, .055), mat, .04, M)

def car(b, detail=1.0, opaque=False, inner=True, door=(-.78, .16, 1.02), windows=None):
    """차체 전체. 돌려주는 값: (불투명, 유리)"""
    p, g = Part(), Part(); m = b.marks; step = .042/detail
    lo_ = Q_ < .15; zs = [np.arange(b.f(0.)[5], b.f(b.K-1.)[5], step if not lo_ else 9.)]
    for a in b.axle: zs.append(a+b.arch*np.array([-1.0, -.985, -.94, -.85, -.72, .72, .85, .94, .985, 1.0] if not lo_ else [-1.0, -.94, -.55, .55, .94, 1.0]))
    u = np.unique(np.r_[b.u_at(np.concatenate(zs)), np.arange(b.K), [b.u_at(z) for z in door] if not lo_ else []]); u = u[np.r_[True, np.diff(u) > (2e-3 if not lo_ else .15)]]; u = np.unique(np.r_[u[np.min(np.abs(u[:, None]-np.arange(b.K)), 1) > .012], np.arange(b.K)]); k = b.f(u); um = (u[1:]+u[:-1])/2
    nq = int(10*detail)+2; q = np.unique(np.r_[np.linspace(0, .9, nq), .94, .975, 1.0]) if not lo_ else np.array([0, .6, 1.0]); T = b.top(k[None], q[:, None]*np.ones(len(u))); gm = np.linspace(0, 1, 6 if not lo_ else 2); G = np.stack([b.green(k, t) for t in gm]); sm = np.unique(np.r_[0, .02, .05, .09, np.linspace(.14, 1, int(11*detail)+2)]) if not lo_ else np.array([0, .22, .6, 1.0]); S = b.side(k[None], sm[:, None]*np.ones(len(u)))
    qm = (q[1:]+q[:-1])/2; cab_ = (um > m["cowl"]) & (um < m["deck"]); ws = (um > m["cowl"]) & (um < m["head0"]); rg = (um > m["head1"]) & (um < m["deck"]); qw = .945
    wt = (ws | rg)[None] & (qm < qw)[:, None]; pil = np.zeros(len(um), bool)
    for a in m["pillars"]: pil |= np.abs(um-a) < m.get("pw", .10)
    sw = cab_ & (um > m["sw0"]) & (um < m["sw1"])
    roofglass = m.get("glassroof") and True
    top_mat = np.full(wt.shape, PAINT); tr = (um >= m["head0"]) & (um <= m["head1"])
    if roofglass: top_mat[(qm < .93)[:, None] & tr[None]] = GLOSS
    sides = []
    for mir in (False, True):
        o, og = Part(), Part()
        def put(P, mat_, keep, part=o, **kw): part.grid(P, mat_, flip=True, keep=keep, **kw)
        for mm in (PAINT, GLOSS): put(T, mm, ~wt & (top_mat == mm))
        gl = DGLASS if opaque else GLASS
        put(T, gl, wt, o if opaque else og)
        full = np.ones((len(gm)-1, 1), bool); w_ = full & (sw & ~pil)[None]; put(G, GLOSS, full & (cab_ & (pil | ~sw))[None]); put(G, PAINT, full & ~cab_[None]); put(G, gl, w_, o if opaque else og)
        put(S, PAINT, np.ones((len(sm)-1, len(um)), bool))
        if lo_: p.add(o, mirror=mir); continue
        # 옆 유리 둘레의 검은 고무
        for row, a_, b_ in ((G[-1], .0, .014), (G[0], -.004, .016)):
            c = np.r_[False, cab_] | np.r_[cab_, False]; r = row[c]; d = np.array([0, 1., 0]); N = np.array([.9, .35, 0]); p2 = np.stack([r+N*.004+d*(b_ if row is G[-1] else -a_), r+N*.004-d*(a_ if row is G[-1] else b_)]); o.grid(p2, GLOSS, flip=True)
        # 창 아래와 위를 두르는 크롬 띠
        if m.get("chrome"):
            c = (u >= m["sw0"]) & (u <= m["sw1"]); N = np.array([.9, .35, 0])
            for row, y0, y1 in ((G[-1], -.013, .001), (G[0], .0, .010)): q_ = row[c]; o.grid(np.stack([q_+N*.0075+[0, y1, 0], q_+N*.0095+[0, (y0+y1)/2, 0], q_+N*.0075+[0, y0, 0]]), ALLOY, flip=True, smooth=60)
        # 바퀴집
        for a in b.axle:
            c = np.abs(k[:, 5]-a) <= b.arch+1e-6; e = S[-1][c]; L = [e]; 
            for dx, dy in ((.018, .006), (.05, .012), (.38, .012)): f = e.copy(); f[:, 0] -= dx; f[:, 1] += dy*(e[:, 1] > b.sill+.01); L.append(f)
            o.grid(np.array(L[:2]), PAINT, flip=True); o.grid(np.array(L[1:]), PLASTIC, flip=True); f = L[-1]; ce = f.mean(0)*[1, 0, 1]+[0, .1, 0]; o.tris([[ce, f[i+1], f[i]] for i in range(len(f)-1)]+[[ce, f[0], f[-1]]], PLASTIC, smooth=5)
        # 아래쪽 검은 치마
        c = ~np.any([np.abs(um-0) < 0], 0); lo = S[-1]; ok = ~((np.abs(k[:, 5:6]-np.array(b.axle)) < b.arch-1e-6).any(1)); okq = (ok[1:] & ok[:-1])[None]; f = lo.copy(); f[:, 1] -= .05; f[:, 0] -= .03; h = f.copy(); h[:, 0] = .0; o.grid(np.array([lo, f]), PLASTIC, flip=True, keep=okq); o.grid(np.array([f, h]), PLASTIC, flip=True, keep=okq)
        if inner:
            for P, kp in ((T-np.array([0, .035, 0]), ~wt), (G*[.955, 1, 1], full & (cab_ & (pil | ~sw))[None]), (S*[.965, 1, 1], ((sm[1:]+sm[:-1])/2 < .93)[:, None] & cab_[None])): o.grid(P, cabin.CARPET if P.shape == S.shape else cabin.LINER, flip=False, keep=kp & cab_[None])
        p.add(o, mirror=mir); g.add(og, mirror=mir)
        # 문 이음매, 손잡이
        s_ = lambda a, t: b.side(b.f(np.clip(a, 0, b.K-1)), t); r = Part(); tt = np.linspace(.01, .94, 26)
        for z in door:
            uu = b.u_at(z); zz = np.full(26, uu)
            if z == door[-1] and len(door) > 2: zl = [z0 for z0 in [z]]; yk = tt; zz = np.array([b.u_at(z-.0*t) for t in yk])
            ribbon(r, s_, zz, tt, PLASTIC)
        ua = np.linspace(b.u_at(door[0]), b.u_at(door[-1]), 40); ribbon(r, s_, ua, np.full(40, .94), PLASTIC)
        for z in door[1:]: uu = b.u_at(z-.10); P = s_(np.array([uu]), np.array([.235]))[0]; r.box(P+[.006, 0, 0], (.012, .013, .095), PAINT, .010)
        p.add(r, mirror=mir)
    # 앞뒤 면
    ab = np.array([.93, .955, .975, .99, 1.0]); aa = np.r_[-ab[::-1], np.linspace(-.9, .9, 31), ab] if Q_ > .5 else np.r_[-1, -.97, np.linspace(-.9, .9, 11), .97, 1] if not lo_ else np.linspace(-1, 1, 5); tt = np.unique(np.r_[np.linspace(0, 1, 23 if Q_ > .5 else 7), .02, .05]) if not lo_ else np.linspace(0, 1, 4)
    for end in (-1, 1): patch(p, lambda a, t: b.face(end, a, t), *np.meshgrid(aa, tt, indexing="ij"), PAINT); q_ = b.face(end, aa, 1.0); f = q_.copy(); f[:, 1] = b.sill-.05; f[:, 2] -= end*.05; p.grid(np.array([q_, f]) if end > 0 else np.array([f, q_]), PLASTIC); h = f.copy(); h[:, 2] = b.axle[0]-b.arch if end < 0 else b.axle[1]+b.arch; p.grid(np.array([f, h]) if end > 0 else np.array([h, f]), PLASTIC)
    return p, g

def common(p, b, spec):
    """등, 그릴, 번호판, 거울"""
    F = lambda a, t: b.face(-1, a, t); R = lambda a, t: b.face(1, a, t)
    lo_ = Q_ < .15; big = lambda m: m in (HEAD, TAIL, BRAKE, GLOSS) or not lo_
    if lo_: spec = {**spec, "front": [x for x in spec["front"] if big(x[1])][:4], "rear": [x for x in spec["rear"] if big(x[1])][:4], "side": [], "plates": []}; spec.pop("mirror", None)
    def stick(F, polys, rear):
        for poly, mat, off in polys:   # 모서리까지 온 조각은 옆면의 등과 만나게 끝까지 늘이고, 굽은 끝은 촘촘히 나눈다
            poly = [(np.sign(x)*(1.0 if mat in (GLOSS, PLASTIC, TAIL) else .992) if abs(x) > .95 else x, t) for x, t in poly]; w_ = max(abs(poly[1][0]-poly[0][0]), abs(poly[2][0]-poly[3][0])); n = (int(10+22*w_+(16 if max(abs(x) for x, _ in poly) > .9 else 0)), 7)
            for sg in ((1, -1) if poly[0][0] > 0 else (1,)): patch(p, F, [sg*q[0] for q in poly], [q[1] for q in poly], (BL if sg < 0 else BR) if rear and mat == BL else mat, off+.0025, n=n)
    stick(F, spec["front"], False); stick(R, spec["rear"], True)
    s_ = lambda a, t: b.side(b.f(np.clip(a, 0, b.K-1)), t)
    for poly, mat, off in spec["side"]:
        r = Part(); patch(r, lambda a, t: s_(b.u_at(a), t), [q[0] for q in poly], [q[1] for q in poly], mat, off, n=(8, 4)); p.add(r); p.add(r, mirror=True)
    for end, t, w in spec["plates"]:
        c = b.face(end, 0., t); f_ = [b.face(end, 0., q) for q in np.linspace(0, 1, 60)]; c = c*[1, 1, 0]+[0, 0, end*max(end*f[2] for f in f_ if c[1]-.13 < f[1] < c[1]+.02)]; q = np.array([[c+[s*w, -h, end*.010] for s in (-1, 1)] for h in (.0, .11)]); p.grid(q, PLATE, flip=end < 0, uv=[[[0, 0], [1, 0]], [[0, 1], [1, 1]]] if end > 0 else [[[1, 0], [0, 0]], [[1, 1], [0, 1]]], smooth=5); p.box(c+[0, -.055, -end*.012], (w+.01, .062, .020), PLASTIC, .004)
    if "mirror" in spec:
        x, y, z = spec["mirror"]; r = Part(); r.box((x+.088, y+.002, z-.004), (.097, .069, .050), PAINT, .047); r.box((x+.088, y-.050, z-.004), (.080, .012, .040), GLOSS, .010); r.box((x-.005, y-.045, z), (.035, .014, .022), GLOSS, .01); r.grid(np.array([[[x+.012, y-.042, z+.0465], [x+.158, y-.042, z+.0465]], [[x+.012, y+.045, z+.0465], [x+.158, y+.045, z+.0465]]]), ALLOY, flip=True, smooth=5); r.box((x+.10, y-.02, z-.047), (.05, .006, .003), BR); p.add(r)
        l = Part(); l.add(r, mirror=True); l.m = [np.where(q == BR, BL, q) for q in l.m]; p.add(l)

# ---------------------------------------------------------------- 승용차
#        zc     yc    zr     yr    xr    zb     yb    xb    xs
sedan_k = [(-2.33, .735, -2.06, .700, .715, -2.02, .672, .800, .800), (-2.05, .815, -1.86, .775, .755, -1.84, .742, .845, .850), (-1.60, .885, -1.50, .845, .775, -1.49, .810, .875, .890), (-1.02, .965, -.92, .925, .765, -.92, .888, .885, .905),
           (-.62, 1.19, -.56, 1.165, .655, -.66, .905, .888, .908), (-.26, 1.355, -.16, 1.335, .575, -.36, .915, .890, .910), (.05, 1.425, .10, 1.392, .555, .10, .925, .892, .910), (.50, 1.442, .50, 1.405, .550, .56, .938, .890, .910), (.98, 1.405, .92, 1.375, .550, 1.02, .955, .882, .905),
           (1.36, 1.275, 1.30, 1.245, .580, 1.32, .972, .872, .900), (1.72, 1.105, 1.70, 1.065, .655, 1.66, .985, .858, .890), (2.02, 1.088, 1.97, 1.046, .690, 1.95, .990, .835, .870), (2.32, 1.075, 2.12, 1.030, .690, 2.08, .985, .800, .825)]
def sedan(detail=1., opaque=False, taxi=False):
    b = Body(sedan_k, dict(cowl=3, head0=5.36, head1=8, deck=10, sw0=3.35, sw1=9.62, pillars=[6.42, 8.62], pw=.10, chrome=True), (-1.42, 1.42), .335, .385, .215, ([0, .10, .3, .62, .8, 1], [-2.33, -2.375, -2.40, -2.42, -2.415, -2.34]), ([0, .06, .3, .55, .8, 1], [2.32, 2.345, 2.33, 2.40, 2.42, 2.34]))
    p, g = car(b, detail, opaque, not opaque, door=(-.86, .20, 1.12))
    common(p, b, dict(front=[([(.52, .10), (.985, .16), (.985, .30), (.50, .24)], GLOSS, .003), ([(.55, .125), (.96, .18), (.95, .245), (.54, .20)], HEAD, .006), ([(-.50, .20), (.50, .20), (.44, .52), (-.44, .52)], GLOSS, .003), ([(-.60, .66), (.60, .66), (.70, .90), (-.70, .90)], PLASTIC, .003), ([(.72, .62), (.93, .60), (.93, .84), (.76, .84)], GLOSS, .003)] + [([(-.485+i*.004, .235+i*.05), (.485-i*.004, .235+i*.05), (.483-i*.004, .247+i*.05), (-.483+i*.004, .247+i*.05)], ALLOY, .010) for i in range(6)],
        rear=[([(-.985, .10), (.985, .10), (.985, .155), (-.985, .155)], GLOSS, .003), ([(-.95, .112), (.95, .112), (.95, .140), (-.95, .140)], TAIL, .006), ([(.60, .155), (.985, .155), (.985, .30), (.66, .28)], GLOSS, .003), ([(.66, .17), (.96, .17), (.96, .215), (.68, .21)], BRAKE, .006), ([(.68, .225), (.96, .23), (.95, .275), (.70, .265)], BL, .006), ([(-.62, .78), (.62, .78), (.70, .97), (-.70, .97)], PLASTIC, .003), ([(.40, .86), (.56, .86), (.56, .93), (.40, .93)], ALLOY, .006)],
        side=[([(-2.02, .13), (-1.80, .10), (-1.84, .17), (-2.02, .25)], HEAD, .004), ([(1.90, .10), (2.07, .10), (2.07, .28), (1.96, .24)], TAIL, .004)], plates=[(-1, .60, .26), (1, .50, .26)], mirror=(.90, .985, -.62)))
    F = lambda a, t: b.top(b.f(a), t); ribbon(p, F, np.full(30, .04), np.linspace(-.93, .93, 30), PLASTIC); ribbon(p, F, np.full(30, 10.15), np.linspace(-.93, .93, 30), PLASTIC)
    for sg in (-1, 1): ribbon(p, F, np.linspace(.04, 2.92, 30), np.full(30, sg*.95), PLASTIC); ribbon(p, F, np.linspace(10.15, 11.95, 14), np.full(14, sg*.95), PLASTIC)
    if opaque: p.box((0, .62, .3), (.70, .28, 1.3), DARK)
    if taxi:
        p.box((0, 1.512, .32), (.255, .076, .080), SIGN, .030); p.box((0, 1.436, .32), (.315, .013, .098), PLASTIC, .012); [p.box((x, 1.500, .32), (.036, .064, .086), PAINT, .032) for x in (-.285, .285)]
        s_ = lambda a, t: b.side(b.f(np.clip(a, 0, b.K-1)), t)
        for sd in (0, 1): r = Part(); patch(r, lambda a, t: s_(b.u_at(a), t), [-.80, 1.08, 1.08, -.80], [.50, .50, .56, .56], WHITE, .002, n=(30, 2)); p.add(r, mirror=bool(sd))
    return p, g

# ---------------------------------------------------------------- 스포츠카
sport_k = [(-2.20, .610, -1.93, .610, .735, -1.90, .585, .820, .835), (-1.92, .690, -1.72, .715, .760, -1.72, .690, .860, .880), (-1.35, .765, -1.32, .805, .790, -1.34, .775, .898, .925), (-.82, .845, -.74, .830, .765, -.74, .795, .895, .930),
           (-.42, 1.010, -.36, .985, .640, -.50, .800, .892, .930), (-.02, 1.155, .06, 1.130, .545, -.16, .808, .888, .928), (.28, 1.215, .32, 1.182, .520, .22, .820, .885, .926), (.62, 1.222, .62, 1.188, .515, .58, .838, .888, .928), (.95, 1.180, .92, 1.145, .530, .90, .862, .905, .938),
           (1.42, 1.045, 1.36, 1.015, .600, 1.30, .892, .925, .950), (1.88, .935, 1.78, .925, .700, 1.76, .880, .900, .935), (2.08, .925, 1.94, .915, .720, 1.92, .868, .870, .900), (2.20, .930, 2.02, .910, .725, 1.98, .855, .845, .870)]
def sport(detail=1., opaque=False):
    b = Body(sport_k, dict(cowl=3, head0=5.22, head1=7.6, deck=10, sw0=3.4, sw1=8.9, pillars=[7.35], pw=.09, glassroof=True), (-1.30, 1.30), .345, .392, .150, ([0, .12, .35, .65, .85, 1], [-2.20, -2.235, -2.25, -2.26, -2.26, -2.20]), ([0, .08, .3, .55, .8, 1], [2.20, 2.215, 2.17, 2.24, 2.26, 2.12]), bulge=.03)
    p, g = car(b, detail, opaque, not opaque, door=(-.70, .74))
    common(p, b, dict(front=[([(.55, .11), (.99, .12), (.99, .26), (.62, .25)], GLOSS, .003), ([(.60, .135), (.97, .14), (.97, .185), (.62, .19)], HEAD, .006), ([(-.62, .46), (.62, .46), (.52, .86), (-.52, .86)], PLASTIC, .003), ([(.68, .44), (.96, .36), (.95, .84), (.62, .86)], GLOSS, .003), ([(-.80, .92), (.80, .92), (.84, .97), (-.84, .97)], GLOSS, .012)] + [([(-.60+i*.012, .51+i*.065), (.60-i*.012, .51+i*.065), (.595-i*.012, .523+i*.065), (-.595+i*.012, .523+i*.065)], GLOSS, .008) for i in range(5)],
        rear=[([(-.985, .13), (.985, .13), (.985, .25), (-.985, .25)], GLOSS, .003), ([(-.96, .160), (.96, .160), (.96, .185), (-.96, .185)], TAIL, .007), ([(.62, .195), (.96, .195), (.96, .232), (.66, .232)], BRAKE, .007), ([(.70, .26), (.95, .26), (.95, .30), (.72, .30)], BL, .005), ([(-.74, .66), (.74, .66), (.84, .99), (-.84, .99)], PLASTIC, .004)],
        side=[([(-1.90, .15), (-1.66, .10), (-1.72, .16), (-1.90, .28)], HEAD, .004), ([(1.82, .13), (1.97, .13), (1.97, .27), (1.90, .22)], TAIL, .004), ([(.86, .30), (1.00, .22), (.96, .70), (.80, .62)], PLASTIC, .004)], plates=[(-1, .60, .26), (1, .46, .26)], mirror=(.90, .885, -.48)))
    F = lambda a, t: b.top(b.f(a), t); ribbon(p, F, np.full(30, .10), np.linspace(-.90, .90, 30), PLASTIC)
    for sg in (-1, 1): ribbon(p, F, np.linspace(.10, 2.92, 30), np.full(30, sg*.90), PLASTIC); patch(p, F, [2.35, 2.75, 2.75, 2.35], [sg*.30, sg*.34, sg*.56, sg*.52], PLASTIC, .002)
    # 뒷날개, 디퓨저 날, 배기구
    a = np.linspace(-1, 1, 25); sec = [(-.10, .0), (-.04, .022), (.06, .024), (.13, .042), (.06, .010), (-.04, .0), (-.10, .0)]; P = np.array([[[.80*q, 1.045+y-.03*q**4, 1.98+z+.06*q*q] for q in a] for z, y in sec]); i = len(p.t); p.grid(P, GLOSS, smooth=40); p.orient(i, np.array([0, 1.055, 2.0]))
    for sg in (-1, 1):
        p.box((sg*.52, .985, 2.0), (.010, .07, .06), GLOSS, .004)
        for q in (.36, .47): i = len(p.t); p.lathe([(2.16, .040), (2.30, .040), (2.30, .034), (2.18, .034)], ALLOY, 20, axis=2, c=(sg*q, .31, -.02)); p.orient(i, np.array([sg*q, .31, 2.2]))
        for q in (.10, .24): p.box((sg*q, .20, 2.14), (.006, .06, .12), PLASTIC)
    if opaque: p.box((0, .52, .3), (.70, .24, 1.0), DARK)
    return p, g

# ---------------------------------------------------------------- SUV, 경차
suv_k = [(-2.20, .92, -2.00, .895, .735, -1.98, .855, .815, .820), (-1.95, .985, -1.80, .955, .775, -1.80, .915, .855, .865), (-1.50, 1.035, -1.42, 1.005, .790, -1.42, .965, .880, .895), (-1.02, 1.085, -.92, 1.050, .785, -.92, 1.010, .890, .905),
         (-.68, 1.32, -.62, 1.295, .700, -.72, 1.020, .892, .908), (-.36, 1.535, -.26, 1.510, .635, -.44, 1.028, .893, .910), (.0, 1.625, .05, 1.590, .612, .04, 1.036, .893, .910), (.6, 1.655, .6, 1.618, .608, .60, 1.048, .892, .910), (1.35, 1.635, 1.32, 1.600, .604, 1.30, 1.060, .886, .905),
         (1.92, 1.585, 1.86, 1.550, .604, 1.76, 1.068, .875, .895), (2.17, 1.30, 2.10, 1.27, .660, 1.98, 1.070, .855, .872), (2.27, 1.085, 2.14, 1.075, .720, 2.06, 1.050, .830, .845), (2.31, 1.03, 2.16, 1.025, .735, 2.10, 1.010, .810, .820)]
def suv(detail=.55):
    b = Body(suv_k, dict(cowl=3, head0=6, head1=9, deck=11, sw0=3.35, sw1=10.2, pillars=[6.25, 7.62, 8.9], pw=.09), (-1.35, 1.35), .365, .42, .27, ([0, .10, .35, .65, .85, 1], [-2.20, -2.26, -2.29, -2.31, -2.30, -2.22]), ([0, .1, .4, .6, .85, 1], [2.31, 2.33, 2.33, 2.35, 2.34, 2.26]))
    p, g = car(b, detail, True, False, door=(-.86, .18, 1.10))
    common(p, b, dict(front=[([(.48, .05), (.985, .08), (.985, .16), (.48, .13)], HEAD, .006), ([(-.46, .06), (.46, .06), (.42, .44), (-.42, .44)], GLOSS, .003), ([(.66, .34), (.90, .34), (.90, .52), (.70, .52)], HEAD, .005), ([(-.80, .70), (.80, .70), (.86, .97), (-.86, .97)], PLASTIC, .003)] + [([(-.44, .11+i*.07), (.44, .11+i*.07), (.44, .125+i*.07), (-.44, .125+i*.07)], ALLOY, .008) for i in range(5)],
        rear=[([(.70, .02), (.985, .02), (.985, .22), (.74, .20)], TAIL, .005), ([(.74, .06), (.96, .06), (.96, .12), (.76, .12)], BRAKE, .008), ([(-.70, .06), (.70, .06), (.70, .085), (-.70, .085)], TAIL, .005), ([(.76, .15), (.96, .15), (.96, .19), (.78, .19)], BL, .008), ([(-.84, .70), (.84, .70), (.88, .97), (-.88, .97)], PLASTIC, .003)],
        side=[([(-1.98, .06), (-1.78, .05), (-1.82, .11), (-1.98, .14)], HEAD, .004), ([(1.92, .04), (2.09, .04), (2.09, .22), (1.98, .18)], TAIL, .004)], plates=[(-1, .52, .26), (1, .36, .26)], mirror=(.90, 1.10, -.66)))
    p.box((0, .75, .4), (.72, .32, 1.4), DARK)
    for sg in (-1, 1): p.tube([(sg*.60, 1.625, -.05), (sg*.62, 1.665, .1), (sg*.62, 1.675, 1.4), (sg*.60, 1.625, 1.65)], .016, ALLOY, 6)
    return p
mini_k = [(-1.72, .82, -1.52, .800, .660, -1.50, .770, .725, .730), (-1.55, .88, -1.42, .860, .690, -1.42, .825, .755, .760), (-1.28, .945, -1.20, .920, .700, -1.20, .885, .775, .785), (-1.00, 1.005, -.92, .975, .695, -.92, .935, .783, .792),
          (-.68, 1.25, -.62, 1.225, .620, -.70, .945, .785, .795), (-.36, 1.445, -.28, 1.42, .565, -.42, .955, .786, .796), (.0, 1.515, .04, 1.482, .548, .02, .963, .786, .796), (.5, 1.53, .5, 1.495, .545, .50, .975, .785, .795), (1.05, 1.51, 1.02, 1.475, .543, .98, .985, .780, .790),
          (1.45, 1.455, 1.40, 1.425, .545, 1.32, .990, .770, .780), (1.66, 1.20, 1.60, 1.18, .590, 1.50, .985, .755, .762), (1.74, 1.01, 1.64, 1.00, .640, 1.57, .970, .735, .742), (1.76, .95, 1.66, .945, .655, 1.60, .925, .722, .725)]
def mini(detail=.55):
    b = Body(mini_k, dict(cowl=3, head0=6, head1=9, deck=11, sw0=3.35, sw1=10.0, pillars=[6.5, 8.6], pw=.10), (-1.15, 1.15), .29, .335, .22, ([0, .15, .5, .8, 1], [-1.72, -1.765, -1.79, -1.79, -1.72]), ([0, .15, .5, .8, 1], [1.76, 1.785, 1.80, 1.80, 1.74]))
    p, g = car(b, detail, True, False, door=(-.84, .16, .96))
    common(p, b, dict(front=[([(.56, .06), (.96, .10), (.93, .34), (.60, .30)], HEAD, .006), ([(-.50, .20), (.50, .20), (.46, .28), (-.46, .28)], GLOSS, .003), ([(-.62, .60), (.62, .60), (.58, .88), (-.58, .88)], PLASTIC, .003)], rear=[([(.74, .03), (.985, .03), (.985, .34), (.78, .32)], TAIL, .005), ([(.78, .08), (.96, .08), (.96, .16), (.79, .16)], BRAKE, .008), ([(.79, .19), (.96, .19), (.96, .26), (.80, .26)], BL, .008), ([(-.80, .74), (.80, .74), (.80, .95), (-.80, .95)], PLASTIC, .003)],
        side=[([(-1.50, .08), (-1.36, .08), (-1.40, .22), (-1.50, .30)], HEAD, .004)], plates=[(-1, .50, .22), (1, .44, .22)], mirror=(.79, 1.02, -.68)))
    p.box((0, .7, .3), (.62, .28, 1.0), DARK); return p

# ---------------------------------------------------------------- 상자꼴: 버스, 1톤 트럭, 승합차
def rbox(p, w, z0, z1, y0, y1, r, mat, rf=None, n=5, slope=0.0, tumble=.03):
    """모서리가 둥근 긴 상자. slope: 앞면이 위로 갈수록 뒤로 눕는 정도"""
    n = n if Q_ > .15 else 2; rf = rf or r; th = np.linspace(0, np.pi/2, n+1); zs = np.r_[z0+rf*(1-np.sin(th[::-1])), z1-r*(1-np.cos(th[::-1]))] if False else np.r_[z0+rf*(1-np.cos(th)), z1-r*(1-np.cos(th[::-1]))]
    ins = np.r_[rf*(1-np.sin(th)), r*(1-np.sin(th[::-1]))]; pr = []
    for t in th: pr.append((w-r*(1-np.cos(t)), y1-r*(1-np.sin(t)), 1))
    ring = [(w-.012, y0)]+[(w, y0+.10)]+[(w-tumble*((y-y0)/(y1-y0))**3, y) for y in np.linspace(y0+.3, y1-r, 6)]+[(w-tumble-r*(1-np.cos(t)), y1-r+r*np.sin(t)) for t in th[1:]]+[(q*(w-tumble-r), y1+.02*(1-q*q)) for q in (.5, 0)]
    ring = ring+[(-x, y) for x, y in ring[-2::-1]]; R = np.array(ring); cy = (y0+y1)/2; P = np.zeros((len(zs), len(R), 3))
    for i, (z, d) in enumerate(zip(zs, ins)):
        s = (w-d)/w; P[i, :, 0] = R[:, 0]*s; P[i, :, 1] = np.where(R[:, 1] > cy, R[:, 1]-d*.8*(R[:, 1]-cy)/(y1-cy), R[:, 1]); P[i, :, 2] = z+slope*np.clip((P[i, :, 1]-cy)/(y1-cy), 0, 1)**1.3*max(0, 1-(z-z0)/2.2)
    j = len(p.t); p.grid(P, mat, smooth=45)
    for e in (0, -1): c = P[e].mean(0); p.tris([[c, P[e, a], P[e, a+1]] for a in range(len(R)-1)]+[[c, P[e, -1], P[e, 0]]], mat, smooth=45)
    p.orient(j, np.array([0, cy, (z0+z1)/2])); return P
def panel(p, q, mat, out, uv=None):
    q = np.asarray(q, float).reshape(2, 2, 3); n = np.cross(q[1, 0]-q[0, 0], q[0, 1]-q[0, 0]); p.grid(q, mat, flip=(n@np.asarray(out)) < 0, smooth=5, uv=uv)
def sideband(p, x, y0, y1, z0, z1, mat, tum=0., yb=0., yt=1., lean=0.):
    """tum: 옆면이 안으로 눕는 정도, yb·yt: 차체 아래·위 높이, lean: 앞 모서리가 뒤로 눕는 길이"""
    ys = np.linspace(y0, y1, (7 if Q_ > .15 else 3) if tum else 2); xs = x-tum*np.clip((ys-yb)/(yt-yb), 0, 1)**3
    for s in (-1, 1): p.grid(np.array([[[s*a, y, z0+lean*(y-y0)/(y1-y0)], [s*a, y, z1]] for a, y in zip(xs, ys)]), mat, flip=s < 0, smooth=60)
class Hull:
    """둥근 상자 차체(rbox)와 그 위의 자리: 앞면 F(x,y), 뒷면 R(x,y), 옆면 S(z,y)"""
    def __init__(s, p, w, z0, z1, y0, y1, r, mat, rf, slope, tumble):
        s.a = (w, z0, z1, y0, y1, r, rf, slope, tumble); rbox(p, w, z0, z1, y0, y1, r, mat, rf=rf, n=8 if Q_ > .5 else 4, slope=slope, tumble=tumble)
    def half(s, y):
        w, z0, z1, y0, y1, r, rf, sl, tu = s.a; x = w-tu*np.clip((y-y0)/(y1-y0), 0, 1)**3; q = np.clip((y-(y1-r))/r, 0, 1); return x-r*(1-np.sqrt(np.maximum(1-q*q, 0)))
    def end(s, x, y, rad, front):
        w, z0, z1, y0, y1, r, rf, sl, tu = s.a; x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float)); cy = (y0+y1)/2; t = np.linspace(0, np.pi/2, 300); d = rad*(1-np.sin(t)); z = rad*(1-np.cos(t)); out = np.zeros(x.shape)
        for i in np.ndindex(x.shape):
            yy = np.where(y[i] > cy, cy+(y[i]-cy)/(1-.8*d/(y1-cy)), y[i]); ok = (s.half(yy)*(w-d)/w >= abs(x[i])) & (yy <= y1); k = int(ok.argmax()) if ok.any() else len(t)-1; out[i] = z[k]
        lean = sl*np.clip((y-cy)/(y1-cy), 0, 1)**1.3*np.maximum(0, 1-out/2.2) if front else 0
        return np.stack([x, y, z0+out+lean if front else z1-out], -1)
    def F(s, x, y): return s.end(x, y, s.a[6], True)
    def R(s, x, y): return s.end(x, y, s.a[5], False)
    def S(s, z, y):
        w, z0, z1, y0, y1, r, rf, sl, tu = s.a; z, y = np.broadcast_arrays(np.asarray(z, float), np.asarray(y, float)); q = np.clip((z0+rf-z)/rf, 0, 1); g = np.clip((z-(z1-r))/r, 0, 1)
        return np.stack([s.half(y)-rf*(1-np.sqrt(1-q*q))-r*(1-np.sqrt(1-g*g)), y, z], -1)
def rr(p, F, a0, a1, b0, b1, r, mat, off, n=8):
    """면 위에 붙이는 모서리 둥근 조각"""
    if Q_ < .15: u = np.linspace(-1, 1, 3); b = np.array([b0, b1]); sh = np.zeros(2)
    else:
        r = min(r, (a1-a0)/2, (b1-b0)/2); th = np.linspace(0, np.pi/2, 6 if Q_ > .5 else 3); e = r*(1-np.cos(th)); mid = np.linspace(0, 1, 2+int((b1-b0)/.22))[1:-1]*(b1-b0-2*r)+b0+r if b1-b0-2*r > .05 else []
        b = np.r_[b0+e, mid, (b1-e)[::-1]]; sh = np.r_[r*(1-np.sin(th)), np.zeros(len(mid)), (r*(1-np.sin(th)))[::-1]]; m = max(3, int(n*(1 if Q_ > .5 else .5))); u = np.linspace(-1, 1, m) if n < 14 else np.sin(np.linspace(-1.35, 1.35, m+m//3))/np.sin(1.35)
        k = np.r_[True, np.diff(b) > 1e-6]; b, sh = b[k], sh[k]
    U, B = np.meshgrid(u, b, indexing="ij"); patch(p, F, (a0+a1)/2+U*((a1-a0)/2-sh[None]), B, mat, off)
def arch(p, x, y, z, R, mat):
    """바퀴집: 어두운 안쪽과 도톰한 테"""
    for s in (-1, 1):
        th = np.linspace(0, np.pi, 25 if Q_ > .5 else 13); c = [s*x, y, z]; ring = np.stack([0*th, R*np.sin(th), R*np.cos(th)], -1)+c; T = [[c, a, b] for a, b in zip(ring, ring[1:])]; T = [t if np.cross(np.subtract(t[1], t[0]), np.subtract(t[2], t[0]))[0]*s > 0 else t[::-1] for t in T]; p.tris(T, PLASTIC, smooth=5)
        if Q_ > .5: p.tube(ring+[s*.002, 0, 0], .020, PLASTIC, 8)
def slab(p, F, lo, hi, mat, off):
    """글자판: 왼쪽 위에서 시작하는 그림 좌표"""
    patch(p, F, [lo[0], hi[0], hi[0], lo[0]], [hi[1], hi[1], lo[1], lo[1]], mat, off, n=(10, 3), uv=True)
def bus():
    p = Part(); W, L = 1.245, 5.45; h = Hull(p, W, -L, L, .34, 3.08, .20, PAINT, .34, .16, .035); r = Part(); l = Part()
    # 앞: 검은 가면 속의 큰 앞유리와 행선판, 둥근 전조등
    rr(p, h.F, -1.14, 1.14, 1.03, 2.90, .20, GLOSS, .006, 22); rr(p, h.F, -1.08, 1.08, 1.10, 2.48, .15, DGLASS, .011, 22); slab(p, h.F, (-.94, 2.56), (.94, 2.82), SIGN, .013)
    rr(p, h.F, -1.17, 1.17, .36, .55, .06, PLASTIC, .006, 22); rr(p, h.F, -.60, .60, .66, .80, .06, PLASTIC, .004, 10); slab(p, h.F, (-.26, .40), (.26, .51), PLATE, .010)
    for s in (-1, 1):
        q = lambda a, b: (a, b) if s > 0 else (-b, -a)
        rr(p, h.F, *q(.70, 1.19), .645, .835, .08, GLOSS, .004); rr(p, h.F, *q(.735, .875), .67, .81, .07, HEAD, .009); rr(p, h.F, *q(.905, 1.045), .67, .81, .07, HEAD, .009); rr(p, h.F, *q(1.07, 1.17), .67, .81, .045, BL if s < 0 else BR, .008); rr(p, h.F, *q(.82, .92), .41, .49, .04, HEAD, .008)
        p.box((s*1.40, 2.14, -L-.10), (.095, .19, .055), GLOSS, .045); p.tube([(s*1.12, 2.80, -L+.20), (s*1.30, 2.72, -L-.02), (s*1.40, 2.55, -L-.10), (s*1.40, 2.3, -L-.10)], .020, PLASTIC, 8)
        if Q_ > .15: a = h.F(np.array([s*.10, s*.40, s*.70]), np.array([1.06, 1.13, 1.17])); p.tube(a-[0, 0, .022], .013, PLASTIC, 6)
    # 옆: 이어진 검은 띠 안에 창을 하나씩, 위쪽은 여닫는 창
    for q, spans in ((l, [(-4.56, -3.36), (-3.30, -1.98), (-1.92, -.60), (-.54, .78), (.84, 2.16), (2.22, 3.54), (3.60, 4.96)]), (r, [(-3.66, -2.24), (-2.18, -.72), (.88, 2.22), (2.28, 3.60), (3.66, 4.96)])):
        rr(q, h.S, -4.66, 5.06, 1.12, 2.56, .16, GLOSS, .003, 14)
        for a, b in spans:
            rr(q, h.S, a, b, 1.18, 2.50, .08, 41, .007, 4)
            if Q_ > .5: rr(q, h.S, a+.05, b-.05, 2.12, 2.145, .01, GLOSS, .009, 3); rr(q, h.S, (a+b)/2-.012, (a+b)/2+.012, 2.145, 2.47, .008, GLOSS, .009, 3)
        rr(q, h.S, -4.95, 5.12, .36, .59, .05, PLASTIC, .004, 12)
        if Q_ > .15:
            rr(q, h.S, -4.98, 5.16, .915, .965, .02, WHITE, .005, 12)
            for z in (-3.72, -2.2, -.9, 1.0, 2.0, 3.55, 4.6): rr(q, h.S, z, z+.012, .60, 1.10, .004, PLASTIC, .004, 3)
            for z in (-1.6, 1.6, 4.4): rr(q, h.S, z, z+.11, .66, .70, .02, BR, .006, 3)
    for z0, z1 in ((-4.95, -3.83), (-.62, .78)):
        m = (z0+z1)/2; rr(r, h.S, z0, z1, .40, 2.60, .10, GLOSS, .010, 4)
        for a, b in ((z0+.05, m-.025), (m+.025, z1-.05)): rr(r, h.S, a, b, .50, 2.52, .07, 41, .014, 3)
        if Q_ > .5:
            for z in (m-.075, m+.075): r.tube([h.S(z, 1.05)+[.05, 0, 0], h.S(z, 1.65)+[.05, 0, 0]], .012, ALLOY, 8)
    l.m = [np.where(q == BR, BL, q) for q in l.m]; p.add(r); p.add(l, mirror=True)
    # 뒤: 위에 창, 아래에 엔진 덮개와 둥근 등 세 개씩
    rr(p, h.R, -1.02, 1.02, 1.74, 2.60, .16, GLOSS, .003, 14); rr(p, h.R, -.95, .95, 1.80, 2.54, .12, 41, .007, 14); rr(p, h.R, -.84, .84, .82, 1.54, .06, PLASTIC, .003, 10); rr(p, h.R, -1.18, 1.18, .36, .57, .06, PLASTIC, .006, 22); slab(p, h.R, (-.26, .62), (.26, .74), PLATE, .008)
    if Q_ > .15:
        for i in range(8): rr(p, h.R, -.78, .78, .87+i*.082, .905+i*.082, .015, GLOSS, .010, 6)
    for s in (-1, 1):
        q = lambda a, b: (a, b) if s > 0 else (-b, -a)
        rr(p, h.R, *q(.93, 1.15), .68, 1.42, .11, GLOSS, .003)
        for y, m in ((.71, BRAKE), (.95, BL if s < 0 else BR), (1.19, TAIL)): rr(p, h.R, *q(.945, 1.135), y, y+.19, .095, m, .008)
    p.box((0, 3.13, -1.6), (.80, .13, 1.5), WHITE, .11); p.box((0, 3.13, 2.4), (.88, .15, 1.7), WHITE, .13)
    if Q_ > .5:
        for z in (1.5, 2.4, 3.3): p.lathe([(3.281, .30), (3.292, .29), (3.292, .06), (3.284, .0)], PLASTIC, 28, axis=1, c=(0, 0, z))
    for z in (-2.95, 2.75): arch(p, W+.005, .48, z, .60, PLASTIC)
    return p
def truck():
    """1톤 화물차"""
    p = Part(); W = .85; h = Hull(p, W, -2.45, -.98, .42, 1.95, .17, PAINT, .24, .40, .06); r = Part()
    rr(p, h.F, -.765, .765, 1.135, 1.775, .12, GLOSS, .003, 16); rr(p, h.F, -.745, .745, 1.155, 1.755, .11, DGLASS, .007, 16); rr(p, h.F, -.83, .83, .44, .64, .06, PLASTIC, .004, 16); rr(p, h.F, -.455, .455, .765, .885, .035, PLASTIC, .004, 8); slab(p, h.F, (-.18, .49), (.18, .60), PLATE, .010)
    if Q_ > .15:
        for i in range(2): rr(p, h.F, -.44, .44, .797+i*.040, .808+i*.040, .005, GLOSS, .010, 6)
        rr(p, h.F, -.80, .80, 1.00, 1.085, .03, PLASTIC, .004, 14)
    for s in (-1, 1):
        q = lambda a, b: (a, b) if s > 0 else (-b, -a)
        rr(p, h.F, *q(.475, .84), .695, .925, .055, GLOSS, .004); rr(p, h.F, *q(.487, .715), .707, .913, .045, HEAD, .009); rr(p, h.F, *q(.727, .832), .715, .905, .035, BL if s < 0 else BR, .008); rr(p, h.F, *q(.53, .66), .50, .57, .035, HEAD, .009)
        p.box((s*1.0, 1.42, -2.20), (.075, .16, .045), GLOSS, .035); p.tube([(s*.80, 1.56, -2.08), (s*.90, 1.60, -2.16), (s*.99, 1.52, -2.20)], .012, PLASTIC, 8); p.tube([(s*.82, 1.28, -2.12), (s*.99, 1.30, -2.20)], .010, PLASTIC, 6)
        rr(p, lambda x, y: np.stack(np.broadcast_arrays(x, y, 2.471), -1), *q(.58, .84), .60, .76, .04, GLOSS, .002); rr(p, lambda x, y: np.stack(np.broadcast_arrays(x, y, 2.471), -1), *q(.60, .70), .62, .74, .03, BRAKE, .006); rr(p, lambda x, y: np.stack(np.broadcast_arrays(x, y, 2.471), -1), *q(.72, .82), .62, .74, .03, BL if s < 0 else BR, .006)
        if Q_ > .15: a = h.F(np.array([s*.08, s*.30, s*.52]), np.array([1.15, 1.20, 1.23])); p.tube(a-[0, 0, .018], .009, PLASTIC, 6)
    # 옆문: 앞 기둥을 따라 눕는 창
    g = lambda z, y: h.S(z+np.clip((y-1.15)/.62, 0, 1)*.22*np.clip((-1.12-z)/1.0, 0, 1), y); rr(r, g, -2.13, -1.12, 1.15, 1.79, .08, GLOSS, .003); rr(r, g, -2.09, -1.15, 1.18, 1.76, .06, DGLASS, .007)
    if Q_ > .15:
        for z in (-2.16, -1.09): rr(r, h.S, z, z+.010, .50, 1.13, .004, PLASTIC, .003, 3)
        r.box((W+.012, 1.05, -1.24), (.016, .020, .075), PLASTIC, .012); rr(r, h.S, -2.36, -2.24, .80, .84, .018, BR, .005, 3)
        for z in np.arange(-.55, 2.4, .62): r.box((.885, 1.02, z), (.010, .19, .022), PLASTIC, .006)
        r.tube([(.885, 1.20, -.86), (.885, 1.20, 2.44)], .014, PLASTIC, 8)
    r.box((.86, 1.02, .78), (.022, .19, 1.68), PAINT, .012); p.add(r); p.add(r, mirror=True); arch(p, W+.004, .34, -1.72, .40, PLASTIC)
    p.box((0, .80, .78), (.87, .06, 1.68), PLASTIC, .02); p.box((0, .56, .7), (.38, .16, 1.75), PLASTIC, .03); p.box((0, 1.02, 2.45), (.87, .19, .022), PAINT, .012); p.box((0, 1.25, -.86), (.86, .42, .02), PAINT, .012)
    p.box((-.2, 1.10, .1), (.52, .24, .62), WOOD, .015); p.box((.32, 1.02, 1.5), (.42, .16, .5), PAINT2, .03); p.box((-.42, 1.06, 1.45), (.28, .20, .42), WOOD, .015); slab(p, lambda x, y: np.stack(np.broadcast_arrays(x, y, 2.476), -1), (-.18, .60), (.18, .72), PLATE, .003); return p
def _vk():
    """승합차: 짧은 보닛, 크게 누운 앞유리, 곧게 선 뒤"""
    zz = lambda z: float(np.interp(z, [-2.31, -2.2, -1.42, -.92, -.62, -.26, .05, .6, 1.35, 1.9, 2.17, 2.31], [-2.58, -2.50, -2.06, -1.78, -1.42, -.94, -.52, .35, 1.65, 2.36, 2.52, 2.58]))
    yy = lambda y: float(np.interp(y, [.8, .9, 1.05, 1.10, 1.30, 1.52, 1.655], [.93, 1.00, 1.12, 1.18, 1.50, 1.82, 1.965]))
    out = []
    for r, (zc, yc, zr, yr, xr, zb, yb, xb, xs) in enumerate(suv_k):
        big = r >= 4; out.append((zz(zc), yy(yc), zz(zr), yy(yr), xr*(1.17 if big else 1.05), zz(zb), float(np.interp(yb, [.8, 1.0, 1.07], [.92, 1.06, 1.10])), xb*1.065, xs*1.055))
    # 뒤는 거의 수직으로
    a = list(out[9]); a[1] += .02; a[3] += .02; out[9] = tuple(a); a = list(out[10]); a[0], a[1], a[2], a[3], a[4] = 2.505, 1.62, 2.45, 1.59, .735; out[10] = tuple(a); return out
van_k = _vk()
def van(detail=.55):
    b = Body(van_k, dict(cowl=3, head0=6, head1=9, deck=11, sw0=3.35, sw1=10.2, pillars=[5.9, 7.35, 8.95], pw=.075), (-1.5, 1.5), .34, .40, .24, ([0, .10, .35, .65, .85, 1], [-2.50, -2.56, -2.59, -2.61, -2.60, -2.52]), ([0, .1, .4, .6, .85, 1], [2.58, 2.60, 2.60, 2.62, 2.61, 2.53]))
    p, g = car(b, detail, True, False, door=(-1.10, .02, 1.12))
    common(p, b, dict(front=[([(-.96, .03), (.96, .03), (.96, .055), (-.96, .055)], HEAD, .006), ([(.60, .20), (.94, .18), (.94, .36), (.64, .40)], HEAD, .006), ([(-.56, .14), (.56, .14), (.50, .58), (-.50, .58)], GLOSS, .003), ([(-.84, .74), (.84, .74), (.88, .97), (-.88, .97)], PLASTIC, .003)] + [([(-.50, .19+i*.085), (.50, .19+i*.085), (.50, .205+i*.085), (-.50, .205+i*.085)], ALLOY, .008) for i in range(4)] + [([(.70, .62), (.86, .62), (.86, .68), (.70, .68)], HEAD, .004)],
        rear=[([(.84, .00), (.985, .00), (.985, .44), (.86, .44)], TAIL, .005), ([(.86, .03), (.97, .03), (.97, .18), (.87, .18)], BRAKE, .008), ([(.87, .24), (.97, .24), (.97, .36), (.87, .36)], BL, .008), ([(-.84, .74), (.84, .74), (.88, .97), (-.88, .97)], PLASTIC, .003)],
        side=[([(-2.44, .06), (-2.22, .05), (-2.26, .11), (-2.44, .14)], HEAD, .004), ([(.15, .30), (2.30, .30), (2.30, .33), (.15, .33)], GLOSS, .003)], plates=[(-1, .62, .26), (1, .50, .26)], mirror=(.965, 1.22, -1.30)))
    p.box((0, .80, .4), (.78, .34, 1.8), DARK)
    return p
def bike():
    """따릉이가 아닌 가상의 배달 오토바이"""
    p = Part()
    for z in (-.62, .62): w = wheel(.25, .11, 6); p.add(w, off=(0, .25, z))
    p.box((0, .52, .12), (.13, .13, .36), PAINT, .08); p.box((0, .36, -.10), (.16, .035, .26), PLASTIC, .03); p.box((0, .62, -.42), (.17, .26, .06), PAINT, .05); p.tube([(0, .30, -.60), (0, .95, -.40)], .025, ALLOY); p.tube([(-.32, .98, -.34), (0, .97, -.42), (.32, .98, -.34)], .016, PLASTIC)
    p.box((0, .72, .16), (.13, .05, .32), DARK, .04); p.box((0, .97, .62), (.23, .21, .22), PAINT2, .03); p.box((0, .82, -.49), (.08, .06, .03), HEAD, .03); p.box((0, .66, .86), (.10, .03, .02), TAIL, .01); return p

# ---------------------------------------------------------------- 비행기
def foil(c, t, n=14, camber=.02):
    x = (1-np.cos(np.linspace(0, np.pi, n)))/2; y = 5*t*(.2969*np.sqrt(x)-.126*x-.3516*x**2+.2843*x**3-.1036*x**4); m = camber*4*x*(1-x); return np.r_[np.c_[x[::-1], (m+y)[::-1]], np.c_[x[1:], (m-y)[1:]]]*c
def surface(p, secs, mat, thick=.12, mats=None, camber=.02):
    """날개: 단면마다 (x, y, z앞전, 시위)"""
    P = np.array([np.c_[np.full(27, x), y+foil(c, thick, camber=camber)[:, 1], z+foil(c, thick, camber=camber)[:, 0]] for x, y, z, c in secs]); 
    for i in range(len(secs)-1): q = Part(); q.grid(P[i:i+2], mats[i] if mats else mat, smooth=50); c = P[i:i+2].mean((0, 1)); t = q.t[0]; n = np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0]); d = t.mean(1)-c; s = np.sign((n*d).sum(1).sum()); (p.add(q) if s > 0 else p.add(_flip(q)))
    for e in (0, -1): c = P[e].mean(0); s = 1 if e else -1; T = [[c, P[e, a], P[e, a+1]] for a in range(26)]; nx = np.cross(T[5][1]-T[5][0], T[5][2]-T[5][0]); ox = P[-1].mean(0)-P[0].mean(0); p.tris(T if (nx@ox)*s > 0 else [t[::-1] for t in T], mats[e] if mats else mat, smooth=10)
def _flip(q):
    q.t = [t[:, ::-1] for t in q.t]; q.uv = [u[:, ::-1] for u in q.uv]; return q
def fuse(p, secs, matf, n=28, e=2.4, m=5):
    """동체: (z, 가운데 y, 반너비, 반높이 위, 반높이 아래)"""
    f = PchipInterpolator(np.arange(len(secs)), np.array(secs, float)); u = np.linspace(0, len(secs)-1, (len(secs)-1)*m+1); K = f(u); th = np.linspace(0, 2*np.pi, n+1); cs, sn = np.cos(th), np.sin(th)
    P = np.array([np.c_[k[2]*np.sign(sn)*np.abs(sn)**(2/e), k[1]+np.where(cs > 0, k[3], k[4])*np.sign(cs)*np.abs(cs)**(2/e), np.full(n+1, k[0])] for k in K]); C = (P[:-1, :-1]+P[1:, 1:])/2; M = matf(C[..., 2], C[..., 1], C[..., 0], (u[:-1]+u[1:])/2, th); return P, M
def plane():
    """고정익 경비행기 '한새 172'(가상). 원점은 무게중심, 바닥은 y=-1.22"""
    p, g = Part(), Part(); secs = [(-2.02, -.22, .16, .16, .18), (-1.94, -.20, .36, .30, .32), (-1.45, -.18, .47, .37, .40), (-.98, -.16, .54, .42, .44), (-.90, -.15, .545, .44, .445), (-.42, -.12, .560, .78, .47), (-.10, -.10, .565, .84, .47), (.95, -.08, .550, .82, .46), (1.55, -.02, .44, .62, .42), (2.4, .06, .30, .36, .30), (3.8, .18, .15, .20, .17), (5.05, .30, .05, .10, .08)]
    def mf(z, y, x, u, th):
        m = np.full(z.shape, WHITE); m[(y < -.18) & (y > -.36)] = PAINT; m[y <= -.36] = PAINT2; m[(z < -1.90)] = PAINT
        side = (np.abs(x) > .33) & (y > .05) & (y < .58); m[(z > -.78) & (z < .28) & side] = GLASS; m[(z > .38) & (z < 1.22) & side] = GLASS; m[(z > -.88) & (z < -.14) & (y > .27) & (np.abs(x) < .50)] = GLASS; m[(z > 1.30) & (z < 1.75) & (y > .22)] = GLASS; return m
    P, M = fuse(p, secs, mf, 144, 2.6, 13)
    for mt in np.unique(M): (g if mt == GLASS else p).grid(P, int(mt), flip=False, keep=(M == mt), smooth=50)
    q = p.t[0]; n = np.cross(q[:, 1]-q[:, 0], q[:, 2]-q[:, 0]); bad = ((q.mean(1)-[0, 0, 0])*n*[1, 1, 0]).sum(1).sum() < 0
    if bad: p = _flip(p); g = _flip(g)
    cab_ = cockpit.cockpit(P, M != GLASS)
    for s in (0, 1):
        w = Part(); surface(w, [(.0, .755, -.55, 1.62), (2.6, .82, -.55, 1.62), (4.9, .88, -.40, 1.26), (5.35, .91, -.34, 1.12), (5.50, .94, -.20, .85)], WHITE, .13, mats=[WHITE, WHITE, PAINT, PAINT])
        for a, b in ((.75, 2.5), (2.65, 4.85)): z0, z1 = .66, .62; w.box(((a+b)/2, .80+.02*((a+b)/2-.45)+.062, .62), ((b-a)/2, .001, .003), PLASTIC)
        surface(w, [(.05, .34, 4.25, .95), (1.35, .36, 4.42, .72), (1.62, .37, 4.52, .55)], WHITE, .10, mats=[WHITE, PAINT], camber=0)
        w.tube([(.52, -.42, -.10), (2.55, .80, -.12)], .032, WHITE, 8); w.box((5.52, .955, .15), (.03, .02, .05), BR, .01); w.tube([(.35, -.50, .45), (1.0, -.86, .47), (1.3, -1.02, .48)], [.05, .035, .03], WHITE, 8)
        surface(w, [(1.18, -1.02, .12, .78), (1.30, -1.0, .06, .90), (1.42, -1.02, .12, .78)], PAINT, .22, camber=0); wl = wheel(.20, .13, 6); w.add(wl, off=(1.30, -1.02, .48)); p.add(w, mirror=bool(s))
    p.m = [m for m in p.m]
    for t, m in zip(p.t, p.m): m[(m == BR) & (t[:, 0, 0] < 0)] = BL
    surface_v(p, [(.42, 4.0, 1.35), (.95, 4.30, 1.12), (1.72, 4.72, .72), (1.80, 4.86, .50)], [WHITE, PAINT, PAINT2]); p.box((0, 1.83, 5.05), (.02, .025, .04), TAIL, .01)
    p.tube([(0, -.50, -1.25), (0, -.98, -1.15)], [.045, .035], ALLOY, 8); q = Part(); surface(q, [(-.10, -1.02, -1.50, .72), (.0, -1.0, -1.56, .82), (.10, -1.02, -1.50, .72)], PAINT, .24, camber=0); p.add(q); p.add(wheel(.19, .11, 6), off=(0, -1.03, -1.15)); p.box((0, .95, .2), (.05, .03, .12), BRAKE, .02); p.tube([(.18, -.60, -1.35), (.18, -.72, -1.15)], .03, PLASTIC); p.box((0, -.42, -2.0), (.17, .10, .03), PLASTIC, .03)
    for s in (-1, 1): p.box((s*.22, -.12, -1.99), (.09, .055, .03), PLASTIC, .025); p.box((s*.36, -.36, -1.90), (.07, .05, .03), HEAD, .02)
    # 창틀: 유리 경계를 따라 몸체 겉면에 띠를 두른다
    f = PchipInterpolator(np.arange(len(secs)), np.array(secs, float)); uz = np.linspace(0, len(secs)-1, 600); kz = f(uz)
    def wall(z, y=None, x=None):
        """겉면의 점: 높이나 너비 하나를 주면 나머지를 구한다"""
        k = [np.interp(z, kz[:, 0], kz[:, j]) for j in range(5)]
        if x is None: h = k[3] if y > k[1] else k[4]; return np.array([k[2]*max(1-abs((y-k[1])/h)**2.6, 0)**(1/2.6), y, z])
        return np.array([x, k[1]+k[3]*max(1-abs(x/k[2])**2.6, 0)**(1/2.6), z])
    for s in (-1, 1):
        flip = np.array([s, 1, 1.]); T = lambda pts, r=.009, m=LIGHTIN: p.tube(np.array(pts)*flip, r, m, 8)
        T([wall(-.865+.735*t, y=.262+.355*t**.88) for t in np.linspace(0, 1, 24)], .010, PLASTIC)   # 앞유리와 옆창 사이 기둥
        for z0, z1 in ((-.78, .28), (.38, 1.22)):
            top = min(.58, wall(z0, x=.40)[1]); T([wall(z, y=.05) for z in np.linspace(z0, z1, 8)]); T([wall(z, y=min(.58, wall(z, x=.36)[1])) for z in np.linspace(max(z0, -.14), z1, 12)])
            for z in (z0, z1): t_ = min(.58, wall(z, x=.36)[1]) if z > -.5 else .27; T([wall(z, y=y) for y in np.linspace(.05, t_, 10)])
        T([wall(z, y=.22) for z in np.linspace(1.30, 1.75, 6)])
    for z in (-.885, -.14, 1.30, 1.75): w_ = wall(z, y=.27 if z < 0 else .22)[0]; p.tube([wall(z, x=x) for x in np.linspace(-min(.50, w_), min(.50, w_), 21)], .009, PLASTIC, 8)
    for s in (-1, 1):   # 창 아래 턱
        S_ = []
        for z in np.linspace(-.84, 1.28, 40): x = wall(z, y=.085)[0]; S_.append([[s*x*.992, .080, z], [s*(x-.018), .078, z], [s*(x-.036), .066, z], [s*(x-.044), .040, z], [s*(x-.044), -.035, z]])
        cockpit.sheet(cab_, np.array(S_), cockpit.PANEL, at=np.array([0, .3, .2]), smooth=60)
    return p, g, cab_
def surface_v(p, secs, mats):
    """수직 날개: (y, z앞전, 시위)"""
    q = Part(); surface(q, [(y, 0, z, c) for y, z, c in secs], WHITE, .10, mats=mats, camber=0); q.t = [np.stack([-t[..., 1], t[..., 0], t[..., 2]], -1) for t in q.t]; p.add(q)
def prop():
    p = Part()
    for s in (1, -1):
        q = Part(); secs = []; r = np.linspace(.12, .95, 10)
        for ri in r: tw = np.radians(58-46*(ri/.95)**.6); c = .075+.055*np.sin(np.pi*min(ri/.95, 1)**.8); f = foil(c, .10, 8); f = f-[c/2, 0]; secs.append(np.c_[f[:, 0]*np.cos(tw)+f[:, 1]*np.sin(tw), np.full(len(f), ri), -f[:, 0]*np.sin(tw)+f[:, 1]*np.cos(tw)])
        P = np.array(secs); q.grid(P, PLASTIC, smooth=50); q.orient(0, P.mean((0, 1))); q.tris([[P[-1].mean(0), P[-1, i], P[-1, i+1]] for i in range(P.shape[1]-1)]+[[P[-1].mean(0), P[-1, i+1], P[-1, i]] for i in range(P.shape[1]-1)], REDP, smooth=5); p.add(q, M=np.diag([s, s, 1.0]))
    return p
def spinner(): p = Part(); p.lathe([(.10, .17), (.0, .165), (-.10, .13), (-.18, .075), (-.225, .0)], WHITE, 32, axis=2); p.orient(0, np.array([0, 0, 0.05])); return p
def disc():
    """빠르게 도는 프로펠러가 남기는 흐릿한 원판"""
    p = Part(); a = np.linspace(0, 2*np.pi, 73); r = np.array([.10, .3, .5, .7, .86, .95]); p.grid(np.array([np.c_[q*np.cos(a), q*np.sin(a), np.zeros(73)] for q in r]), 41, uv=np.array([[[q, k/72] for k in range(73)] for q in r]), smooth=5); return p
def airliner():
    """공항에 서 있는 가상 항공사 여객기 (길이 39 m)"""
    p = Part(); R = 1.98; secs = [(-19.0, -.55, .05, .05, .05), (-18.5, -.45, .62, .62, .55), (-17.2, -.20, 1.32, 1.35, 1.25), (-15.2, 0, 1.86, 1.90, 1.85), (-13.0, 0, R, R, R), (0, 0, R, R, R), (8.5, 0, R, R, R), (12.5, .35, 1.65, 1.68, 1.75), (16.5, .95, .90, 1.0, 1.05), (19.6, 1.45, .22, .35, .30)]
    # 도색 경계는 면을 따라 계단지지 않게 셰이더가 그린다 (UV = 앞뒤, 높이)
    P, M = fuse(p, secs, lambda z, y, x, u, th: np.full(z.shape, LIVERY), 40, 2.0)
    p.grid(P, LIVERY, uv=np.stack([P[..., 2]/42+.5, P[..., 1]/8+.5], -1), smooth=50)
    t = np.concatenate(p.t); 
    if ((t.mean(1))*np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0])*[1, 1, 0]).sum() < 0: _flip(p)
    for s in (-1, 1):
        panel(p, [[s*1.905, .38, -14.4], [s*1.945, .38, 11.6], [s*1.86, .72, -14.4], [s*1.90, .72, 11.6]], WINDOW, (s, 0, 0), uv=[[[0, 1], [52, 1]], [[0, 0], [52, 0]]])
        for z in (-14.9, 12.3): panel(p, [[s*1.955, -.75, z], [s*1.955, -.75, z+.8], [s*1.80, 1.05, z], [s*1.80, 1.05, z+.8]], LIGHTIN, (s, 0, 0)) if z < 0 else None
    for m_ in (0, 1):
        w = Part(); surface(w, [(1.4, -1.25, -4.2, 7.4), (6.0, -.95, -.9, 4.2), (16.4, -.10, 4.9, 1.7)], WHITE, .11, mats=[ALLOY, ALLOY]); surface(w, [(16.4, -.10, 4.95, 1.65), (16.9, .7, 5.7, 1.1), (17.1, 2.2, 6.9, .6)], PAINT, .09); surface(w, [(.4, 1.35, 13.6, 3.9), (6.3, 1.75, 17.0, 1.5)], WHITE, .09, camber=0)
        i = len(w.t); w.lathe([(-5.4, 1.02), (-5.6, 1.12), (-5.2, 1.22), (-3.6, 1.26), (-1.8, 1.02), (-1.5, .92)], PAINT, 28, axis=2, c=(5.6, -2.05, 0)); w.orient(i, np.array([5.6, -2.05, -3.5])); i = len(w.t); w.lathe([(-5.35, 1.02), (-4.6, 1.0)], PLASTIC, 28, axis=2, c=(5.6, -2.05, 0)); w.orient(i, np.array([5.6, -2.05, -3.5])); w.t[-1] = w.t[-1][:, ::-1]; w.lathe([(-4.6, 1.0), (-4.6, .05)], DISC, 28, axis=2, c=(5.6, -2.05, 0)); i = len(w.t); w.lathe([(-1.6, .85), (-.4, .35), (-.2, .0)], ALLOY, 20, axis=2, c=(5.6, -2.05, 0)); w.orient(i, np.array([5.6, -2.05, -1.5])); w.box((5.6, -1.0, -2.2), (.14, .55, 1.6), WHITE, .1)
        w.tube([(2.6, -1.3, 1.6), (2.6, -2.9, 1.6)], .16, ALLOY, 10)
        for x in (2.25, 2.95): w.add(wheel(.55, .40, 8), off=(x, -3.05, 1.6))
        p.add(w, mirror=bool(m_))
    surface_v(p, [(1.2, 11.4, 6.6), (2.4, 13.0, 5.2), (7.6, 17.3, 2.0)], [WHITE, PAINT]); p.tube([(0, -1.6, -14.2), (0, -2.9, -14.2)], .11, ALLOY, 8)
    for x in (-.28, .28): p.add(wheel(.38, .24, 8), off=(x, -3.2, -14.2))
    return p

def umbrella():
    """손잡이 끝이 원점, 위로 펴진 우산"""
    p = Part(); p.tube([(0, -.04, 0), (0, .78, 0)], .007, ALLOY, 6); p.tube([(0, -.10, .0), (0, .05, 0)], .013, PLASTIC, 8); n = 8; R = .56; rows = []
    for a in np.linspace(0, 1, 7):
        th = np.linspace(0, 2*np.pi, n*2+1); k = 1-.07*(np.arange(n*2+1) % 2)*a; r = R*np.sin(a*1.12)/np.sin(1.12)*k; y = .80-.24*(1-np.cos(a*1.35))/(1-np.cos(1.35))-.02*(np.arange(n*2+1) % 2 == 0)*a**3; rows.append(np.c_[r*np.cos(th), y, r*np.sin(th)])
    P = np.array(rows); p.grid(P, PAINT, flip=True, smooth=30); p.grid(P-[0, .004, 0], DARK, smooth=30); return p
def phone():
    p = Part(); p.box((0, 0, 0), (.037, .078, .0045), GLOSS, .003); panel(p, [[-.034, -.074, .0048], [.034, -.074, .0048], [-.034, .074, .0048], [.034, .074, .0048]], SKINV, (0, 0, 1)); return p
def tug():
    """공항 견인차"""
    p = Part(); p.box((0, .62, 0), (.85, .30, 1.45), PAINT, .08); p.box((0, .98, -.95), (.80, .10, .50), PAINT, .06); p.box((0, .95, .42), (.62, .08, .30), DARK, .04); p.box((0, 1.28, .74), (.62, .30, .06), DARK, .04)
    for x in (-.78, .78):
        for z in (-.38, .95): p.tube([(x, .9, z), (x, 2.0, z)], .03, PLASTIC, 6)
    p.box((0, 2.04, .28), (.88, .04, .82), WHITE, .03); p.tube([(0, 1.0, -.28), (0, 1.35, -.02)], .02, PLASTIC, 6); p.lathe([(-.02, .17), (.02, .17)], PLASTIC, 14, 1, (0, 1.36, -.02)); p.lathe([(0, .09), (.16, .07), (.17, 0)], BL, 10, 1, (0, 2.08, .28))
    for x in (-.55, .55): p.box((x, .78, -1.46), (.12, .08, .02), HEAD, .01); p.box((x, .70, 1.46), (.10, .06, .02), TAIL, .01)
    for s in (0, 1):
        for z in (-.92, .92): p.add(wheel(.32, .24, 5), off=(.74, .32, z), mirror=bool(s))
    return p
def cart():
    """수하물 카트"""
    p = Part(); p.box((0, .52, 0), (.80, .05, 1.35), ALLOY, .02); p.tube([(0, .45, -1.3), (0, .42, -2.05)], .035, PLASTIC, 6); rng = np.random.default_rng(3)
    for x in (-.78, .78):
        for z in (-1.32, 1.32): p.tube([(x, .5, z), (x, 1.75, z)], .025, ALLOY, 6)
    p.box((0, 1.78, 0), (.84, .03, 1.40), PAINT, .02)
    for i in range(9): x, z = -.4+.8*(i % 2)+rng.uniform(-.08, .08), -1.0+.5*(i//2); h = rng.uniform(.18, .34); p.box((x, .57+h, z), (rng.uniform(.24, .34), h, rng.uniform(.16, .22)), [GLOSS, REDP, PAINT2, PLASTIC, DARK][i % 5], .04)
    for s in (0, 1):
        for z in (-.95, .95): p.add(wheel(.20, .12, 5), off=(.70, .20, z), mirror=bool(s))
    return p
def stairs():
    """탑승 계단차"""
    p = Part(); p.box((0, .65, .6), (1.05, .25, 3.0), WHITE, .05); p.box((0, 1.35, -3.2), (1.05, .85, .85), WHITE, .12); p.box((0, 1.62, -4.06), (.92, .38, .02), DGLASS); n = 15
    for i in range(n): p.box((0, .95+i*.17, 2.9-i*.30), (.72, .03, .17), ALLOY); 
    for x in (-.76, .76): p.tube([(x, 1.9, 3.0), (x, 4.45, -1.5), (x, 4.45, -2.9)], .035, ALLOY, 6); p.box((x*1.02, 2.2, .7), (.02, .28, .05), ALLOY); P = np.array([[(x*1.03, .8, 3.0), (x*1.03, .8+2.55, -1.5)], [(x*1.03, 1.45, 3.0), (x*1.03, 4.0, -1.5)]]); p.grid(P, PAINT, smooth=5); p.grid(P, PAINT, flip=True, smooth=5)
    p.box((0, 3.38, -2.2), (.76, .05, .75), ALLOY)
    for s in (0, 1):
        for z in (-2.9, 2.2): p.add(wheel(.40, .26, 6), off=(.90, .40, z), mirror=bool(s))
    return p
def tent():
    """한강공원 그늘막 텐트"""
    p = Part(); w, d, h = 1.15, 1.0, 1.25; rows = []
    for v in np.linspace(0, 1, 9):
        a = np.linspace(0, np.pi, 13); k = np.cos(v*np.pi-np.pi/2)**.0 if v in (0, 1) else 1; z = -d+2*d*v; s = 1-.16*abs(2*v-1)**2.2; rows.append(np.c_[-w*np.cos(a), h*s*np.sin(a)**.85, np.full(13, z)])
    P = np.array(rows); p.grid(P, PAINT, smooth=50); p.grid(P, PAINT2, flip=True, smooth=50); a = np.linspace(0, np.pi, 13); B = np.array([np.c_[-w*np.cos(a), h*.84*np.sin(a)**.85, np.full(13, d)], np.c_[-w*np.cos(a), np.zeros(13), np.full(13, d)]]); p.grid(B, PAINT, smooth=10); p.grid(B, PAINT, flip=True, smooth=10)
    for z in (-d, d): p.tube([(-w*np.cos(t), h*.845*np.sin(t)**.85, z) for t in a], .012, PLASTIC, 5)
    p.box((0, .012, 0), (w, .012, d), PAINT2); return p
def mat():
    """돗자리와 간식"""
    p = Part(); n = 10; X, Z = np.meshgrid(np.linspace(-1.0, 1.0, n), np.linspace(-.8, .8, n), indexing="ij"); Y = .018+.006*np.sin(X*9+Z*4)
    p.grid(np.stack([X, Y, Z], -1), PAINT, flip=True, smooth=20)
    for x in np.linspace(-.85, .85, 6): p.box((x, .027, 0), (.05, .003, .79), WHITE)
    p.box((.35, .07, -.15), (.17, .035, .17), WOOD, .01); p.box((-.05, .13, .2), (.13, .10, .09), PAINT2, .03)
    for x, z in ((.62, .1), (.52, .3), (.1, -.35)): p.lathe([(.03, .036), (.14, .040), (.145, 0)], [WHITE, REDP, WHITE][int(x*10) % 3], 12, 1, (x, 0, z))
    return p
def mirrors(x, y, z, room):
    """거울 유리: 뒤를 비추는 화면을 좌우로 뒤집어 붙인다 (좌우 거울과 실내 거울)"""
    p = Part()
    def face(c, h, u, v): p.grid(np.array([[[c[0]+a*h[0], c[1]+b*h[1], c[2]] for a in (-1, 1)] for b in (1, -1)]), MIRROR, uv=[[[u[0], v[0]], [u[1], v[0]]], [[u[0], v[1]], [u[1], v[1]]]], smooth=5)
    face((-x-.085, y+.0015, z+.0475), (.073, .0435), (.99, .70), (.24, .93)); face((x+.085, y+.0015, z+.0475), (.073, .0435), (.30, .01), (.24, .93))
    face(room, (.114, .0275), (.64, .36), (.34, .63)); return p
def lamp():
    """진입각 지시등 한 개: 색은 셰이더가 보는 각도로 정한다"""
    p = Part(); n = 16; th = np.linspace(0, 2*np.pi, n+1); P = np.array([np.c_[np.zeros(n+1), np.zeros(n+1), np.zeros(n+1)], np.c_[np.cos(th), np.sin(th), np.zeros(n+1)]]); p.grid(P, 25, smooth=5); p.grid(P, 25, flip=True, smooth=5); return p
if __name__ == "__main__":
    out = {}; cg = dict(sedan=.54, sport=.45)
    steer = {k: cabin.steering(k == "sport", cabin.HIDE) for k in ("sedan", "sport")}
    def player(nm, fn, c, room):
        """내가 모는 차: 차체, 실내, 유리, 거울. 실내는 차체에 가려지는 빛까지 재어 둔다"""
        p, g = fn(); o = (0, -c, 0); body = p.bake(o); q = cabin.cabin(nm); inn = q.bake(o); w = Part(); w.add(steer["sport" if nm == "sport" else "sedan"], cabin.rx(-.40), np.array(cabin.WHEEL)+(np.array([0, -.12, .20]) if nm == "sport" else 0)); w = w.bake(o)
        return {nm: shade(body, [inn], 32), nm+"_in": shade(inn, [body, w], 56, .003), nm+"_glass": g.bake(o), nm+"_mirror": (mirrors(.90, .885, -.48, room) if nm == "sport" else mirrors(.90, .985, -.62, room)).bake(o)}
    for q in (player("sedan", lambda: sedan(1.0), .54, (0, 1.280, -.1785)), player("sport", lambda: sport(1.0), .45, (0, 1.067, .0115)), player("taxi", lambda: sedan(1.0, taxi=True), .54, (0, 1.280, -.1785))): out.update(q)
    for nm, fn in (("t_sedan", lambda: sedan(.5, True)[0]), ("t_taxi", lambda: sedan(.5, True, True)[0]), ("t_sport", lambda: sport(.5, True)[0]), ("t_suv", suv), ("t_mini", mini), ("t_van", van), ("t_truck", truck), ("t_bus", bus), ("t_bike", bike)):
        p = fn()
        for ax, tr, r, w, n in {"t_sedan": [(1.42, .80, .335, .21, 5)], "t_taxi": [(1.42, .80, .335, .21, 5)], "t_sport": [(1.30, .83, .345, .24, 5)], "t_suv": [(1.35, .80, .365, .23, 5)], "t_mini": [(1.15, .70, .29, .17, 5)], "t_van": [(1.5, .84, .34, .21, 6)]}.get(nm, []):
            for s in (0, 1):
                for z in (-ax, ax): p.add(wheel(r, w, n), off=(tr, r, z), mirror=bool(s))
        if nm == "t_truck":
            for s in (0, 1): p.add(wheel(.32, .19, -8), off=(.775, .32, -1.72), mirror=bool(s)); p.add(wheel(.30, .30, -8), off=(.70, .30, 1.25), mirror=bool(s))
        if nm == "t_bus":
            for s in (0, 1):
                for z in (-2.95, 2.75): p.add(wheel(.48, .28, -10), off=(1.155, .48, z), mirror=bool(s))
        out[nm+"_far"] = glazed(nm, p).bake()
    for nm, fn in (("t_sedan", lambda: sedan(.5, True)[0]), ("t_taxi", lambda: sedan(.5, True, True)[0]), ("t_sport", lambda: sport(.5, True)[0]), ("t_suv", suv), ("t_mini", mini), ("t_van", van), ("t_truck", truck), ("t_bus", bus), ("t_bike", bike)): out[nm] = glazed(nm, fn()).bake()
    for nm, r, w, n in (("w_sedan", .335, .21, 5), ("w_taxi", .335, .21, 5), ("w_sport", .345, .24, 5), ("w_suv", .365, .23, 5), ("w_mini", .29, .17, 5), ("w_van", .34, .21, 6), ("w_truck", .32, .19, -8), ("w_bus", .48, .28, -10)): out[nm] = wheel(r, w, n).bake()
    Q_ = .3
    for nm, fn, ax in (("t_sedan", lambda: sedan(.22, True)[0], (1.42, .80, .335, .21, 5)), ("t_taxi", lambda: sedan(.22, True, True)[0], (1.42, .80, .335, .21, 5)), ("t_sport", lambda: sport(.22, True)[0], (1.30, .83, .345, .24, 5)), ("t_suv", lambda: suv(.22), (1.35, .80, .365, .23, 5)), ("t_mini", lambda: mini(.22), (1.15, .70, .29, .17, 5)), ("t_van", lambda: van(.22), (1.5, .84, .34, .21, 6))):
        p = fn(); a, tr, r, w, n = ax
        for s in (0, 1):
            for z in (-a, a): p.add(wheel(r, w, n), off=(tr, r, z), mirror=bool(s))
        out[nm+"_far"] = glazed(nm, p).bake()
    Q_ = .1; Part.round = False
    for nm, fn, ax in (("t_sedan", lambda: sedan(.05, True)[0], (1.42, .80, .335, .21, 5)), ("t_taxi", lambda: sedan(.05, True, True)[0], (1.42, .80, .335, .21, 5)), ("t_sport", lambda: sport(.05, True)[0], (1.30, .83, .345, .24, 5)), ("t_suv", lambda: suv(.05), (1.35, .80, .365, .23, 5)), ("t_mini", lambda: mini(.05), (1.15, .70, .29, .17, 5)), ("t_van", lambda: van(.05), (1.5, .84, .34, .21, 6)), ("t_truck", truck, (1.5, .72, .31, .19, 6)), ("t_bus", bus, (2.85, 1.13, .48, .28, 8))):
        p = fn(); a, tr, r, w, n = ax
        for s in (0, 1):
            for z in (-a, a): p.add(wheel(r, w, n), off=(tr, r, z), mirror=bool(s))
        out[nm+"_low"] = glazed(nm, p).bake()
    Q_ = 1.0; Part.round = True
    out["wheel_sedan"] = wheel(.335, .225, 5, 1).bake(); out["wheel_sport"] = wheel(.345, .265, 7, 1).bake(); out["wheel_taxi"] = wheel(.335, .215, 5, 2).bake(); out["caliper"] = caliper(.24, .11, False).bake(); out["caliper_sport"] = caliper(.24, .13, True).bake(); out["steering"] = shade(steer["sedan"].bake(), (), 40); out["steering_sport"] = shade(steer["sport"].bake(), (), 40); out["steering_yoke"] = shade(cockpit.yoke().bake(), (), 40); out["steering_throttle"] = shade(cockpit.throttle().bake(), (), 40); out["steering_flap"] = shade(cockpit.flap().bake(), (), 40); out["prop"] = prop().bake(); out["spinner"] = spinner().bake(); out["disc_glass"] = disc().bake()
    p, g, c_ = plane(); out["plane"] = p.bake(); out["plane_in"] = shade(c_.bake(), (out["plane"],), 144); out["plane_glass"] = g.bake(); out["umbrella"] = umbrella().bake(); out["phone"] = phone().bake()
    for nm, fn in (("tug", tug), ("cart", cart), ("stairs", stairs), ("tent", tent), ("mat", mat), ("lamp", lamp)): out[nm] = fn().bake()
    out["airliner"] = airliner().bake((0, 3.60, 0))
    for k in out:   # 거리의 차와 비행기도 스스로 드리우는 그늘을 재어 둔다
        if k in out and out[k][0].shape[1] < 10 and not k.endswith(("_glass", "_mirror", "_low")) and k not in ("lamp",): out[k] = shade(out[k], (), 32)
    import os; os.makedirs(os.path.dirname(OUT), exist_ok=True); save(OUT, out)
