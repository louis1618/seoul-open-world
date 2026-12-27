"""승용차 실내를 만든다. 좌표는 08_vehicles.py와 같다: x 오른쪽, y 위(땅 0), z 뒤쪽. 단위는 미터.
승용차 틀로 만들고 스포츠카는 낮추어 옮겨 쓴다."""
import importlib.util, numpy as np
from pathlib import Path
from meshkit import *
_s = importlib.util.spec_from_file_location("dash", Path(__file__).with_name("08b_dash.py")); dash = importlib.util.module_from_spec(_s); _s.loader.exec_module(dash)
SOFT, HIDE, LINER, CARPET, TRIM, SATIN, PRINT, STITCH, HIDE2, GRILLE, SEATIN, BELT = range(28, 40)
rx = lambda a: np.array([[1, 0, 0], [0, np.cos(a), -np.sin(a)], [0, np.sin(a), np.cos(a)]])
ry = lambda a: np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
rz = lambda a: np.array([[np.cos(a), -np.sin(a), 0], [np.sin(a), np.cos(a), 0], [0, 0, 1]])
EYE = np.array([-.10, 1.12, .15]); WHEEL = (-.37, .880, -.285)

def face(p, i0, d=None, at=None):
    """i0부터 넣은 판을 통째로 뒤집어 앞면이 d 쪽(또는 at 점)을 보게 한다"""
    for k in range(i0, len(p.t)):
        t = p.t[k]; n = np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0]); v = np.asarray(d, float) if d is not None else at-t.mean(1)
        if (n*v).sum() < 0: p.t[k] = t[:, ::-1]; p.uv[k] = p.uv[k][:, ::-1]
def sheet(p, P, mat, d=None, at=None, uv=None, smooth=40, keep=None): i = len(p.t); p.grid(np.asarray(P, float), mat, uv=uv, smooth=smooth, keep=keep); face(p, i, d, EYE if at is None and d is None else at)
def quad(p, c, w, h, mat, uvr=None, M=None, page=None):
    """c를 가운데로 +z를 보는 네모. uvr = (u0, v0, u1, v1)"""
    w, h = w/2, h/2; P = np.array([[[-w, h, 0], [w, h, 0]], [[-w, -h, 0], [w, -h, 0]]], float); u0, v0, u1, v1 = uvr or ((page, 0, page+.9999, 1) if page is not None else (0, 0, 1, 1)); q = Part(); i = len(q.t)
    q.grid(P, mat, uv=[[[u0, v0], [u1, v0]], [[u0, v1], [u1, v1]]], smooth=5); face(q, i, (0, 0, 1)); p.add(q, M, c)
def rr(w, h, r, n=5):
    """둥근 네모 둘레 (반시계). 반폭, 반높이, 모서리"""
    o = []
    for cx, cy, a in ((w-r, h-r, 0), (-w+r, h-r, 90), (-w+r, -h+r, 180), (w-r, -h+r, 270)):
        for t in np.linspace(a, a+90, n+1): o.append((cx+r*np.cos(np.radians(t)), cy+r*np.sin(np.radians(t))))
    return np.array(o)
def nor2(P):
    a = np.roll(P, -1, 0)-P; b = P-np.roll(P, 1, 0); a /= np.linalg.norm(a, axis=1, keepdims=True)+1e-9; b /= np.linalg.norm(b, axis=1, keepdims=True)+1e-9; t = a+b; t /= np.linalg.norm(t, axis=1, keepdims=True)+1e-9; return np.c_[t[:, 1], -t[:, 0]]
def loop(p, path, prof, mat, M=None, off=(0, 0, 0), smooth=40):
    """둘레를 따라 단면 [(바깥으로, z)]을 훑는다"""
    n = nor2(path); P = np.array([np.c_[path+n*a, np.full(len(path), z)] for a, z in prof]); P = np.concatenate([P, P[:, :1]], 1); q = Part(); q.grid(P, mat, flip=True, smooth=smooth); p.add(q, M, off)
def fill(p, path, z, mat, uvr=None, M=None, off=(0, 0, 0), dome=0.0):
    c = path.mean(0); lo, hi = path.min(0), path.max(0); T = []; U = []; R = [1, .72, .4, 0] if dome else [1, 0]
    f = lambda q, k: np.r_[c+(q-c)*k, z+dome*(1-k*k)]; g = (lambda v: ((v[0]-lo[0])/(hi[0]-lo[0])*(uvr[2]-uvr[0])+uvr[0], (hi[1]-v[1])/(hi[1]-lo[1])*(uvr[3]-uvr[1])+uvr[1])) if uvr else (lambda v: (0, 0))
    for a, b in zip(path, np.roll(path, -1, 0)):
        for k0, k1 in zip(R[:-1], R[1:]):
            q = [f(a, k0), f(b, k0), f(b, k1), f(a, k1)]; T += [[q[0], q[1], q[2]]]; U += [[g(v) for v in (q[0], q[1], q[2])]]
            if k1 > 0: T += [[q[0], q[2], q[3]]]; U += [[g(v) for v in (q[0], q[2], q[3])]]
    q = Part(); q.tris(np.array(T), mat, np.array(U), smooth=50); p.add(q, M, off)
def pad(p, path, h, r, mat, M=None, off=(0, 0, 0), dome=0.0, back=None, uvr=None, top=None):
    """둥근 모서리를 가진 판: 두께 h, 모서리 r. 버튼, 화면, 손잡이에 두루 쓴다"""
    a = np.linspace(0, np.pi/2, 4); prof = [(0, 0 if back is None else back)]+[(-r*(1-np.cos(t)), h-r+r*np.sin(t)) for t in a]; loop(p, path, prof, mat, M, off, 50); fill(p, path-nor2(path)*r, h, top if top is not None else mat, uvr, M, off, dome)
def soft(p, c, h, r, mat, M=None, crown=.0, n=9, e=1.0):
    """속이 찬 쿠션: 모서리가 둥글고 가운데가 부푼 상자"""
    h = np.asarray(h, float); q = Part(); crown = np.broadcast_to(crown, 3)
    for ax in range(3):
        for sg in (-1, 1):
            u, v = (ax+1) % 3, (ax+2) % 3; t = np.linspace(-1, 1, n); s = np.sign(t)*np.abs(t)**.8; A, B = np.meshgrid(s*h[u], s*h[v], indexing="ij"); P = np.zeros(A.shape+(3,)); P[..., u] = A; P[..., v] = B; P[..., ax] = sg*h[ax]
            i_ = np.clip(P, -(h-r), h-r); d = P-i_; L = np.linalg.norm(d, axis=-1, keepdims=True); P = i_+d/np.maximum(L, 1e-9)*r; P[..., ax] += sg*crown[ax]*(1-(A/h[u])**2)*(1-(B/h[v])**2); q.grid(P, mat, flip=sg < 0, smooth=70)
    p.add(q, M, c)
def rod(p, pts, r, mat, n=8): i = len(p.t); p.tube(pts, r, mat, n)
def button(p, c, w, h, M, icon=None, mat=PLASTIC, r=.0016, z=.0028, k=.74, back=-.004, crown=0.0):
    pad(p, rr(w/2, h/2, min(.0035, h*.24), 3), z, r, mat, M, c, crown, back)
    if icon:
        u = dash.uv(icon); a = dash.ICON[icon][2]; s = min(h*k, w*k/a*1.25); quad(p, np.asarray(c)+np.asarray(M) @ [0, 0, z+crown+.00025], s*a, s, PRINT, u, M)
def screw(p, c, M, r=.004): q = Part(); q.lathe([(0, r), (.0012, r*.9), (.0016, 0)], SATIN, 12, axis=2); p.add(q, M, c)
def knob(p, c, r, h, M, mat=SATIN, cap=PLASTIC, icon=None, n=36, ribs=True):
    q = Part(); a = np.linspace(0, 2*np.pi, n*2+1); R = r*(1+(.022*np.cos(a*n) if ribs else 0)); prof = [(0, 1.0), (h*.9, .985), (h, .93)]; P = np.array([np.c_[R*k*np.cos(a), R*k*np.sin(a), np.full(len(a), z)] for z, k in prof]); q.grid(P, mat, flip=True, smooth=30)
    q.lathe([(0, r*1.10), (.0012, r*1.10), (.0016, r*1.02)], GLOSS, 36, axis=2); p.add(q, M, c); fill(p, np.c_[r*.93*np.cos(a[:-1:2]), r*.93*np.sin(a[:-1:2])], h, cap, None, M, c, -.0008)
    if icon: quad(p, np.asarray(c)+np.asarray(M) @ [0, 0, h+.0006], r*1.0*dash.ICON[icon][2], r*1.0, PRINT, dash.uv(icon), M)
def vent(p, c, w, h, M, slats=5, vanes=5, tab=True):
    """송풍구: 은빛 테, 깊은 속, 기울어진 날과 조절 손잡이"""
    q = Part(); path = rr(w/2, h/2, h*.30, 5); loop(q, path, [(.0032, -.004), (.0032, .0010), (.0024, .0019), (.0008, .0018), (0, .0008), (0, -.004)], SATIN); loop(q, path, [(0, .0015), (-.0006, -.045)], PLASTIC); fill(q, path*.985, -.042, RUBBER)
    for i in range(vanes): x = (i+.5)/vanes*w-w/2; q.box((x, 0, -.030), (.0008, h*.47, .0085), PLASTIC)
    for i in range(slats): y = (i+.5)/slats*h-h/2; hw = w/2-.0015-(.10*h if i in (0, slats-1) else 0); q.box((0, y, -.0085), (hw, .0011, .0085), PLASTIC, .0008, rx(.12))
    if tab: q.box((w*.0, 0, .0005), (.0085, .0042, .0065), PLASTIC, .0025); q.box((0, 0, .0066), (.0065, .0008, .0008), SATIN)
    p.add(q, M, c)
def stitch(p, pts, n=None, off=.0): pts = np.asarray(pts, float); L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]; K = 4; th = np.linspace(0, 2*np.pi, K+1); i = len(p.t); p.tube(pts, .0011, STITCH, K); m = p.uv[i]; g = (len(pts)-1); u = np.zeros_like(m); u[..., 0] = np.repeat(L[:-1], K*2)[:, None]; u = np.where(True, u, u); T = p.t[i]; d = np.linalg.norm(T[:, :, None]-pts[None, None], axis=-1).argmin(-1); u[..., 0] = L[d]; u[..., 1] = 1; p.uv[i] = u

# ---------------------------------------------------------------- 대시보드
W = .815
def dash_z(x): return .05*(x/W)**2          # 앞유리 굽이를 따라 양끝이 뒤로 온다
PROF = [(-1.045, .952), (-.96, .958), (-.86, .960), (-.76, .957), (-.69, .950), (-.640, .941), (-.618, .932), (-.607, .920), (-.606, .909), (-.614, .901)]
LOW = [(-.592, .846), (-.585, .838), (-.578, .820), (-.568, .795), (-.560, .765), (-.557, .730), (-.562, .690), (-.576, .650), (-.602, .615), (-.640, .590), (-.72, .575)]
def dashboard(p, hx=-.37, tone=HIDE2, trim=TRIM, accent=STITCH, glass=None):
    xs = np.unique(np.r_[np.linspace(-W, W, 73), hx-.186, hx-.183, hx+.183, hx+.186, -.18, .18]); tone_ = tone
    def f(pr, dy=0):   # 계기판이 들어앉을 자리는 파 낸다
        P = np.array([[[x, y-.016*(x/W)**2+dy, z+dash_z(x)] for x in xs] for z, y in pr]); k = (np.abs(P[..., 0]-hx) < .1845) & (np.array(pr)[:, 0] > -.72)[:, None]; P[..., 1] = np.where(k, np.minimum(P[..., 1], .838), P[..., 1]); return P
    top = f(PROF)
    if glass is not None: zc, yc, zr, yr, xr = glass; top[0] = np.array([[xr*1.03*x/W, yc+(yr-yc)*(x/W)**2-.006, zc+(zr-zc)*(x/W)**2-.02] for x in xs])
    sheet(p, top, SOFT, at=np.array([0, 1.4, 0.])); sheet(p, f([(-.614, .901), (-.625, .897), (-.628, .850), (-.592, .846)]), PLASTIC); low = f(LOW); sheet(p, low, tone_)
    sheet(p, f([(-.72, .575), (-.98, .60)]), PLASTIC, d=(0, -1, 0))
    # 장식 띠: 알루미늄결 판이 문에서 문까지 이어진다
    sheet(p, f([(-.6125, .8975), (-.6105, .8965), (-.6105, .8745), (-.6125, .8735)]), trim); sheet(p, f([(-.6085, .8735), (-.6070, .8725), (-.6070, .8710), (-.6085, .8700)]), SATIN)
    for x0, x1 in ((-W+.02, hx-.1855), (hx+.1855, W-.02)): stitch(p, top[6][[i for i, x in enumerate(xs) if x0 <= x <= x1]]+[0, .0016, .0006])
    for x0, x1 in ((-W+.02, -.18), (.18, W-.02)): stitch(p, low[2][[i for i, x in enumerate(xs) if x0 <= x <= x1]]+[0, .001, .0016])
    # 앞유리 밑 성에 제거 구멍과 스피커 망
    for x0, x1 in ((-.62, -.10), (.10, .62)):
        x = np.linspace(x0, x1, 14); sheet(p, np.array([np.c_[x, .9585-.016*(x/W)**2+.0012+0*x, -.955+dash_z(x)+dz] for dz in (-.012, .012)]), GRILLE, d=(0, 1, 0), uv=np.array([np.c_[x, 0*x+v] for v in (0, .024)]))
    for sx in (-1, 1): a = np.linspace(0, 2*np.pi, 33); q = np.c_[.045*np.cos(a), .030*np.sin(a)]; i = len(p.t); T = [[[sx*.66+u0, .950, -.80+v0], [sx*.66+u1, .950, -.80+v1], [sx*.66, .952, -.80]] for (u0, v0), (u1, v1) in zip(q[:-1], q[1:])]; p.tris(T, GRILLE, uv=[[[t[0], t[2]] for t in q_] for q_ in T]); face(p, i, (0, 1, 0))
    # 장갑함: 가는 틈과 손잡이
    for a, b in (((.215, .800), (.715, .796)), ((.215, .640), (.700, .640)), ((.215, .800), (.215, .640)), ((.715, .796), (.700, .640))):
        t = np.linspace(0, 1, 24)[:, None]; xy = np.array(a)*(1-t)+np.array(b)*t; P = np.array([[x, y, np.interp(-y, [-q[1]+.016*(x/W)**2 for q in LOW], [q[0] for q in LOW])+dash_z(x)+.0004] for x, y in xy]); p.tube(P, .0014, RUBBER, 5)
    pad(p, rr(.045, .009, .008), .006, .003, SATIN, off=(.46, .773, -.5475))

def binnacle(p, hx=-.37, flat=False):
    """계기판: 머리 위 챙과 그 아래 굽은 유리 화면"""
    a = np.linspace(-1, 1, 41); hw = .192; arch = lambda k, y0, y1: y1-(y1-y0)*np.abs(a)**k
    rows = [(-.86, .950, .958, .235), (-.78, .944, .984, .212), (-.70, .930, 1.000, .202), (-.63, .880, 1.004, .197), (-.590, .846, 1.000, .194), (-.578, .840, .994, .191), (-.576, .838, .986, .188), (-.584, .838, .980, .184), (-.68, .838, .974, .180)]
    P = np.array([np.c_[hx+w*a, arch(4.5, y0, y1), np.full(41, z)+.02*np.abs(a)**3] for z, y0, y1, w in rows]); i = len(p.t); p.grid(P[:7], SOFT, smooth=60); face(p, i, at=np.array([hx, 1.6, -.4])); i = len(p.t); p.grid(P[6:], PLASTIC, smooth=60); face(p, i, at=np.array([hx, .85, -.5])); stitch(p, P[4]+[0, .0015, 0])
    M = rx(-.20); c = np.array([hx, .905, -.655]); path = rr(.166, .066, .014); q = Part(); loop(q, path, [(.012, -.02), (.012, .004), (.008, .007), (.002, .006), (0, .001)], PLASTIC); pad(q, path, .0010, .0008, GLOSS); quad(q, (0, 0, .0016), .322, .122, SCREEN, page=0); p.add(q, M, c)
    p.box((hx, .848, -.625), (.186, .016, .040), PLASTIC, .012)
def centre(p, taxi=False):
    """가운데 화면과 공조 장치. 운전자 쪽으로 조금 틀고 뒤로 눕힌다"""
    M = ry(-.10) @ rx(-.16); c = np.array([.015, .966, -.605]); path = rr(.158, .066, .012); q = Part(); pad(q, path, .0045, .0025, GLOSS, back=-.007); loop(q, path, [(.0008, -.006), (.0008, .001), (-.0002, .0022)], SATIN); quad(q, (0, .002, .0049), .300, .1172, SCREEN, page=2); p.add(q, M, c); p.box((.015, .905, -.640), (.075, .03, .03), PLASTIC, .012)
    q = Part(); wd = .152; body = rr(wd+.006, .110, .020); pad(q, body, .0, .004, PLASTIC, back=-.09); loop(q, body, [(.0025, -.02), (.0030, -.002), (.0012, .0008), (0, 0)], SATIN)
    I = np.eye(3)
    for s in (-1, 1): vent(q, (s*.0755, .0725, .001), .134, .044, I, 5, 6)
    # 버튼 줄
    x = -.139
    for n, w in (("map", .034), ("nav", .034), ("media", .034), ("hazard", .040), ("radio", .034), ("setup", .034), ("star", .034)): button(q, (x+w/2, .0315, 0), w-.0018, .0165, I, n, GLOSS if n != "hazard" else REDP if False else GLOSS, k=.80); x += w+.0048 if n != "x" else 0
    # 공조: 양쪽 돌림 손잡이 사이에 표시창과 버튼
    for s in (-1, 1): knob(q, (s*.123, -.011, 0), .0205, .017, I)
    pad(q, rr(.092, .0145, .004), .0012, .0008, GLOSS, off=(0, .003, 0)); quad(q, (0, .003, .0016), .176, .0255, SCREEN, page=1)
    for i, n in enumerate(("auto", "ac", "front", "rear", "recirc", "off")): button(q, (-.0775+i*.031, -.0235, 0), .0290, .0165, I, n, PLASTIC, k=.82)
    for i, n in enumerate(("seat_h", "fan_dn", "fan_up", "sync", "mode", "wheel_h", "seat_h")): button(q, (-.120+i*.040, -.0500, 0), .0375, .0150, I, n, PLASTIC, k=.86)
    # 앞 수납칸: 충전 단자와 무선 충전대
    path = rr(.128, .0185, .008); loop(q, path, [(.002, 0), (.0015, .0012), (0, .0008), (-.001, -.07)], PLASTIC, off=(0, -.0835, 0)); fill(q, path*.98, -.065, RUBBER, off=(0, -.0835, 0)); 
    for x_, n in ((-.085, "usb"), (-.052, "usb"), (.085, "sock")): q.box((x_, -.0835, -.055), (.0075, .0035, .004) if n == "usb" else (.012, .012, .004), SATIN if n == "usb" else GLOSS, .002); quad(q, (x_, -.071, -.0490), .012, .012, PRINT, dash.uv(n))
    p.add(q, rx(-.27), (0, .745, -.532))
def console(p, tone=HIDE2, trim=TRIM, sport=False, taxi=False, y=0.0):
    """변속기 둘레와 팔걸이"""
    zs = np.array([-.60, -.52, -.40, -.26, -.10, .02, .06, .30, .40, .47]); ty = np.array([.622, .612, .598, .590, .588, .590, .590, .590, .570, .50])+y; hw = np.array([.150, .145, .138, .132, .128, .126, .126, .124, .118, .11]); S = []
    for z, t, w in zip(zs, ty, hw):
        S.append([[-w-.030, .27, z], [-w-.022, t-.10, z], [-w-.006, t-.022, z], [-w+.004, t-.004, z], [-w+.016, t, z], [w-.016, t, z], [w-.004, t-.004, z], [w+.006, t-.022, z], [w+.022, t-.10, z], [w+.030, .27, z]])
    S = np.array(S); up = np.array([0, .3, 0.]); i = len(p.t); p.grid(S[:, 3:7], GLOSS, smooth=50); face(p, i, (0, 1, 0))
    for a, b, d in ((0, 4, (-1, .3, 0)), (6, 10, (1, .3, 0))): i = len(p.t); p.grid(S[:, a:b], tone, smooth=50); face(p, i, d)
    i = len(p.t); p.grid(np.array([S[-1][:5], S[-1][:4:-1]]), PLASTIC, smooth=20); face(p, i, (0, 0, 1))
    for s, k in ((-1, 3), (1, 6)): stitch(p, S[1:7, k if s < 0 else 6]+[s*.004, -.012, 0]); p.tube(S[:7, k]+[0, .003, 0], .0022, SATIN, 6)
    top = lambda z: np.interp(z, zs, ty); lay = lambda z: rx(-np.pi/2) @ np.eye(3)
    # 변속기: 가죽 주름과 손잡이
    z0 = -.395; p0 = np.array([-.028, top(z0), z0]); M = rx(-np.pi/2)
    path = rr(.040, .062, .016); loop(p, path, [(.006, 0), (.0055, .003), (.002, .004), (0, .002)], SATIN, M, p0); H = [(0, .003), (-.004, .010), (-.012, .020), (-.021, .032), (-.029, .044), (-.0325, .052)]
    n = nor2(path); P = np.array([np.c_[path*[1-(.0+k/7.5), 1-(k/6.6)], np.full(len(path), h+(.0022 if k % 2 else 0))] for k, (o, h) in enumerate(H)]); P = np.concatenate([P, P[:, :1]], 1); q = Part(); q.grid(P, HIDE, flip=True, smooth=35); p.add(q, M, p0)
    Mk = rx(-np.pi/2-.10); q = Part(); pr = [(.040, .008), (.060, .0095), (.075, .016), (.088, .0225), (.104, .0245), (.118, .0225), (.127, .015), (.130, 0)]; a = np.linspace(0, 2*np.pi, 33); q.grid(np.array([np.c_[r*np.cos(a)*.92, r*np.sin(a)*1.28, np.full(33, z)] for z, r in pr]), HIDE, flip=True, smooth=70); loop(q, np.c_[.0165*np.cos(a[:-1])*.92, .0165*np.sin(a[:-1])*1.28], [(0, .070), (.002, .072), (.002, .076), (0, .078)], SATIN); p.add(q, Mk, p0); quad(p, p0+np.array([0, .1315, -.013]), .020, .005, PRINT, dash.uv("prnd"), M)
    quad(p, p0+np.array([.060, .0015, 0]), .040, .010, PRINT, dash.uv("prnd"), M @ rz(-np.pi/2)); 
    # 주행 모드, 주차 브레이크, 카메라
    for i, (n_, w) in enumerate((("drive", .032), ("parkb", .030), ("hold", .030), ("esc", .030), ("park_s", .030), ("cam", .030))): button(p, np.array([.088-(i // 6)*.03, top(-.455+i*.024), -.455+i*.024]), w, .0215, M, n_, PLASTIC, k=.62)
    # 컵 두 자리
    for i, z in enumerate((-.225, -.130)):
        q = Part(); c = np.array([-.030, top(z), z]); q.lathe([(.0005, .0435), (.0032, .0425), (.0036, .040), (.0010, .0385), (-.006, .0378), (-.065, .034), (-.066, 0)], SATIN, 40, axis=2); i0 = 0; q.m[0][:] = np.where((q.t[0].mean(1)[:, 2] < -.0055), RUBBER, SATIN); face(q, 0, (0, 0, 1)); p.add(q, M, c)
        if i == 0:   # 들고 탄 커피
            q = Part(); q.lathe([(-.060, 0), (-.060, .0275), (.050, .0385), (.0515, .0400), (.054, .0400), (.0555, .0385), (.0640, .0360), (.0655, .0345), (.0625, .0335), (.0625, 0)], WHITE, 40, axis=2); q.m[0][:] = np.where(q.t[0].mean(1)[:, 2] > .049, PLASTIC, WHITE); T = q.t[0]; n_ = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]); 
            if (n_[:, :2]*T.mean(1)[:, :2]).sum() < 0: q.t[0] = T[:, ::-1]
            q.lathe([(-.022, .0325), (-.022, .0333), (.022, .0378), (.022, .0370)], HIDE2 if not taxi else PLASTIC, 40, axis=2); T = q.t[1]; n_ = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]); 
            if (n_[:, :2]*T.mean(1)[:, :2]).sum() < 0: q.t[1] = T[:, ::-1]
            p.add(q, M, c)
    pad(p, rr(.030, .098, .010), .0015, .001, GLOSS, M, np.array([.062, top(-.18)-.001, -.18]))
    # 열쇠와 팔걸이
    soft(p, (0, .625+y, .235), (.118, .036, .190), .024, tone, None, (0, .006, .004), 13); stitch(p, [(-.094, .6625+y, z) for z in np.linspace(.07, .40, 30)]); stitch(p, [(.094, .6625+y, z) for z in np.linspace(.07, .40, 30)]); p.box((0, .640+y, .046), (.022, .006, .006), SATIN, .003)

# ---------------------------------------------------------------- 운전대
def steering(sport=False, tone=HIDE):
    """중심이 원점, 바퀴 면이 +z(운전자)를 본다"""
    p = Part(); n = 120; th = np.linspace(0, 2*np.pi, n+1); m = 20; ph = np.linspace(0, 2*np.pi, m+1); R = .1845
    bump = lambda a: 1+.20*sum(np.exp(-((np.angle(np.exp(1j*(a-c))))/.17)**2) for c in (np.radians(38), np.radians(142))); flat = lambda x, y: np.maximum(y, -.166-.018*(1-np.clip(np.abs(x)/.12, 0, 1)**2)*0) if True else y
    cx = lambda a: np.array([R*np.cos(a), max(R*np.sin(a), -.172+(.012 if sport else 0)-.004*np.cos(a*1.0)**2)])
    C = np.array([cx(a) for a in th]); nd = C/np.linalg.norm(C, axis=1, keepdims=True); G = np.array([[np.r_[c+d*(.0150*b*np.cos(f)), .0178*b*np.sin(f)] for f in ph] for c, d, b in zip(C, nd, bump(th))]); L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]; U = np.array([[[l, f*.0165] for f in ph] for l in L])
    i = len(p.t); p.grid(G, tone, uv=U, smooth=80); T = p.t[i]; c = T.mean(1); ax = c*[1, 1, 0]; ax = ax/np.linalg.norm(ax, axis=1, keepdims=True)*R; ns = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0])
    if (ns*(c-ax)).sum() < 0: p.t[i] = T[:, ::-1]; p.uv[i] = p.uv[i][:, ::-1]
    stitch(p, np.c_[C-nd*(.0150*bump(th))[:, None], np.zeros(n+1)+.0006]); 
    for a in (np.radians(16), np.radians(164), np.radians(-52), np.radians(-128)): k = np.argmin(np.abs(np.angle(np.exp(1j*(th-a))))); q = G[k]; p.tube(q+(q-np.r_[C[k], 0])*.012, .0009, RUBBER, 5)
    # 허브: 에어백 덮개
    a = np.linspace(0, 2*np.pi, 57)[:-1]; e = lambda w, h, k: np.c_[w*np.sign(np.cos(a))*np.abs(np.cos(a))**k, h*np.sign(np.sin(a))*np.abs(np.sin(a))**k]; hub = e(.079, .056, .62); hub[:, 1] -= .006+np.where(hub[:, 1] < 0, 0, 0); hub[:, 0] *= 1-.16*np.clip(-hub[:, 1]/.06, 0, 1)
    pr = [(0, -.034), (0, -.010), (-.002, -.003), (-.007, .003), (-.016, .0075)]; loop(p, hub, pr, SOFT, smooth=60); fill(p, hub-nor2(hub)*.016, .0075, SOFT, dome=.0075); loop(p, hub, [(.0012, -.012), (.0024, -.010), (.0012, -.008)], RUBBER)
    fill(p, np.c_[.0155*np.cos(a), .0155*np.sin(a)], .0158, SATIN, dome=.0012); fill(p, np.c_[.0125*np.cos(a), .0125*np.sin(a)], .0166, GLOSS, dome=.0012); quad(p, (0, -.043, .0098), .036, .0090, PRINT, dash.uv("airbag"), rx(.10))
    loop(p, hub, [(-.03, -.050), (-.004, -.034), (0, -.034)], PLASTIC)
    # 옆 살과 버튼 꾸러미
    for s in (-1, 1):
        S = [(.062, .024, -.013, .017), (.095, .0235, -.012, .016), (.125, .019, -.009, .014), (.150, .0155, -.006, .012), (.176, .013, -.003, .010)]; ph2 = np.linspace(0, 2*np.pi, 25); P = np.array([np.c_[np.full(25, s*x), .001+h*np.sign(np.cos(ph2))*np.abs(np.cos(ph2))**.6, z+t*.62*np.sign(np.sin(ph2))*np.abs(np.sin(ph2))**.6] for x, h, z, t in S]); i = len(p.t); p.grid(P, GLOSS, smooth=60); p.orient(i, np.array([s*.11, .001, -.010]))
        M = ry(-s*.16); names = (("vol_up", "vol_dn", "mute", "voice", "phone", "prev"), ("res", "set", "ok", "cruise", "lane", "dist"))[0 if s < 0 else 1]; o = np.array([s*.1115, .001, .0012])
        for (dx, dy, w, h), n_ in zip(((-.0145, .0105, .0165, .0165), (-.0145, -.0085, .0165, .0165), (.004, .001, .0165, .034), (.0215, .0105, .0150, .0150), (.0215, -.0085, .0150, .0150), (-.033, .001, .0150, .030)), names): button(p, o+M @ np.array([dx, dy, .0]), w, h, M, n_, PLASTIC, .0014, .0016, .80, back=-.006)
        q = Part(); pad(q, rr(.012, .040, .008), .004, .0016, GLOSS, back=0); p.add(q, rz(-s*.10) @ ry(np.pi*0), (s*.150, .018, -.040)); quad(p, (s*.151, .040, -.0355), .013, .013, PRINT, dash.uv("vol_up" if False else ("set" if s < 0 else "res")))
    # 아래 살
    for s in (-1, 1): P = [(s*.036, -.050, -.012), (s*.040, -.090, -.011), (s*.052, -.128, -.007), (s*.066, -.158, -.002)]; i = len(p.t); p.tube(P, [.0085, .0075, .0075, .0085], SATIN, 12)
    p.box((0, 0, -.050), (.05, .042, .018), PLASTIC, .012); return p
def column(p, c, tilt):
    """운전대 기둥과 방향지시등·와이퍼 막대"""
    M = rx(-tilt); q = Part(); soft(q, (0, -.004, -.115), (.052, .044, .078), .022, PLASTIC); soft(q, (0, .0, -.205), (.046, .040, .06), .02, PLASTIC)
    for s, names, tip in ((-1, ("light_o", "light_l", "light_h", "fog"), "arr_l"), (1, ("mist", "woff", "int", "lo", "hi"), "washr")):
        a = np.array([s*.045, .012, -.082]); b = np.array([s*.172, .034, -.070]); t = np.linspace(0, 1, 9)[:, None]; P = a*(1-t)+b*t; i = len(q.t); q.tube(P, [.0065, .0068, .0072, .0085, .0098, .0100, .0098, .0092, .0070], PLASTIC, 14); d = (b-a)/np.linalg.norm(b-a); k = P[5]; q.tube([k-d*.0015, k+d*.0015], .0106, SATIN, 14); q.tube([P[7]-d*.001, P[7]+d*.001], .0101, SATIN, 14)
        for j, n_ in enumerate(names[:3]): c_ = a*(1-(.50+.085*j))+b*(.50+.085*j); quad(q, c_+[0, .0, .0106], .0092, .0092, PRINT, dash.uv(n_), rz(s*.17))
    p.add(q, M, c)

# ---------------------------------------------------------------- 문
def door(p, side, z0, z1, front=True, tone=HIDE2, trim=TRIM, xb=.850):
    """안쪽 문 판. 위 어깨, 장식, 팔걸이, 주머니를 한 장으로 훑고 부품을 붙인다"""
    zs = np.linspace(z0, z1, 41); q = Part(); u = (zs-z0)/(z1-z0); arm = np.clip((u-.16)/.16, 0, 1)*np.clip((.97-u)/.10, 0, 1); arm = arm*arm*(3-2*arm); rows = []
    prof = [(xb+.030, .934, 0), (xb+.006, .938, 0), (xb-.018, .932, 0), (xb-.030, .915, 0), (xb-.032, .880, 0), (xb-.026, .852, 0), (xb-.022, .846, 0), (xb-.022, .800, 0), (xb-.026, .796, 0), (xb-.028, .760, .000), (xb-.030, .735, .030), (xb-.034, .722, .072), (xb-.038, .705, .084), (xb-.040, .682, .078), (xb-.038, .655, .040), (xb-.036, .60, .004), (xb-.036, .50, 0), (xb-.030, .40, 0), (xb-.018, .335, 0), (xb+.01, .31, 0)]
    for x, y, a in prof: rows.append(np.c_[x-a*arm, y+0*u-.012*(1-u if front else 0*u), zs])
    R = np.array(rows); I = np.array([0, .7, .2]); f = lambda a, b, m, sm=45: sheet(q, R[a:b], m, d=(-1, .25, 0), smooth=sm)
    f(0, 6, SOFT); f(5, 9, trim, 20); f(8, 14, tone); f(13, 20, SOFT if not front else HIDE, 50); stitch(q, R[3]+[-.0014, 0, 0]); stitch(q, R[12]+[-.0010, .004, 0]); q.tube(R[6]+[-.0012, -.0005, 0], .0018, SATIN, 6)
    # 손잡이
    zc = z0+(z1-z0)*.20; Mx = ry(-np.pi/2); b = np.array([xb-.026, .820, zc+.03]); path = rr(.056, .020, .012); loop(q, path, [(.003, 0), (.0025, .003), (0, .002), (-.002, -.012)], SATIN, Mx, b); fill(q, path*.96, -.010, RUBBER, None, Mx, b); pad(q, rr(.046, .0085, .007), .012, .004, SATIN, Mx, b+[0, .001, 0], back=-.004)
    for i, n in enumerate(("lock", "unlock")): button(q, b+np.array([-.001, 0, .073+i*.022]), .0195, .0225, Mx, n, PLASTIC, k=.7)
    # 팔걸이 위 창문 스위치
    zc = z0+(z1-z0)*.42; Mu = rx(-np.pi/2) @ np.eye(3); o = np.array([xb-.070, .7285, zc]); Ms = np.array([[-1, 0, 0], [0, 0, 1], [0, 1, 0]], float) @ np.eye(3); Mt = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], float); pad(q, rr(.028, .080 if front else .035, .008), .004, .0018, GLOSS, Mt, o, back=-.02)
    if front:
        for i, (dx, dz, n) in enumerate(((-.0125, .034, "win"), (.0125, .034, "win"), (-.0125, .062, "win"), (.0125, .062, "win"), (0, .006, "win_lock"), (-.0125, -.022, "mirror"), (.0125, -.022, "fold"))): button(q, o+np.array([dx, .004, dz]), .0205 if dz > 0 else .019, .023 if n == "win" else .015, Mt, n, PLASTIC, .003, .0062 if n == "win" else .003, .62, crown=.001)
        knob(q, o+np.array([0, .004, -.050]), .0105, .008, Mt, PLASTIC, PLASTIC)
        for i, n in enumerate(("m1", "m2", "mset")): button(q, np.array([xb-.0225, .8275, z0+(z1-z0)*.50+i*.024]), .021, .0165, Mx, n, PLASTIC, k=.72)
    else: button(q, o+np.array([0, .004, 0]), .022, .026, Mt, "win", PLASTIC, .003, .0062, .62)
    # 스피커와 주머니
    zc = z0+(z1-z0)*(.20 if front else .28); a = np.linspace(0, 2*np.pi, 49)[:-1]; path = np.c_[.082*np.cos(a), .082*np.sin(a)]; b = np.array([xb-.0385, .475, zc+.02]); fill(q, path, .004, GRILLE, (-.082, -.082, .082, .082), Mx, b, .006); loop(q, path, [(.006, -.006), (.006, .004), (.002, .006), (0, .004)], PLASTIC, Mx, b)
    zz = np.linspace(z0+.24*(z1-z0)/1.0, z1-.10, 13); pk = np.array([np.c_[np.full(13, xb-.038-d), np.full(13, y)-.0*zz, zz] for d, y in ((.0, .335), (.045, .345), (.058, .40), (.060, .455), (.056, .458), (.050, .452), (.046, .36))]); sheet(q, pk, HIDE, d=(-1, .3, 0)); 
    p.add(q, mirror=side < 0)

# ---------------------------------------------------------------- 좌석
def seat(p, x, z=.30, y=.57, tone=SEATIN, side=HIDE2, low=1.0, sport=False, belt=1):
    """가로 줄이 들어간 등받이, 옆 받침, 머리받침 기둥까지"""
    q = Part(); bl = .245; T = .30; B = rx(T)
    # 방석: 가운데 세 칸과 옆 받침
    for k in range(3): soft(q, (0, -.055+.008*k, -.215+k*.150-.10), (.150, .060, .082), .038, tone, rx(-.07), (.0, .012, .006), 9)
    for s in (-1, 1): soft(q, (s*.196, -.050, -.070), (.056, .078, .262), .048, side, rx(-.07) @ rz(-s*.12), (.004, .010, .004), 11); stitch(q, [np.r_[s*.1455, .014+.07*(.0-z_)*.1+.0085, z_] for z_ in np.linspace(-.28, .14, 24)])
    soft(q, (0, -.085, -.372), (.200, .055, .040), .036, side, None, (0, .004, .008), 9); q.box((0, -.155, -.08), (.215, .045, .24), PLASTIC, .03)
    for s in (-1, 1): q.box((s*.243, -.130, -.06), (.018, .045, .21), PLASTIC, .015)
    for i, n in enumerate((.0, .05)): q.box((-.262, -.118, -.10+n*1.6), (.006, .010, .028), SATIN, .004)
    # 등받이
    O = np.array([0, -.02, .165]); at = lambda x_, h, d: O+B @ np.array([x_, h, d])
    for k in range(6): soft(q, at(0, .105+k*.083, -.012-.006*np.cos(k*.8)), (.146-.004*k, .046, .050), .032, tone, B, (0, .004, .011), 9)
    for s in (-1, 1):
        soft(q, at(s*.186, .275, -.034), (.054, .245, .066), .046, side, B @ ry(-s*.30), (.003, .004, .010), 11); soft(q, at(s*.158, .560, -.006), (.050, .080, .048), .042, side, B @ rz(s*.22), .004, 9); stitch(q, [at(s*.142, h, -.064) for h in np.linspace(.08, .52, 24)])
    soft(q, at(0, .600, .004), (.130, .055, .046), .040, side, B, (0, .004, .004), 9); soft(q, at(0, .33, .062), (.212, .300, .036), .034, SOFT, B, (0, 0, .012), 9)
    for s in (-1, 1): q.tube([at(s*.052, .63, .004), at(s*.052, .73, -.002)], .0065, SATIN, 10)
    soft(q, at(0, .765, -.020), (.128, .078, .050), .044, tone if not sport else side, B @ rx(-.10), (.003, .006, .012), 11); stitch(q, [at(np.cos(a)*.098, .765+np.sin(a)*.052, -.0755) for a in np.linspace(0, 2*np.pi, 41)])
    # 안전띠 버클
    if belt: q.box((belt*.262, -.010, .10), (.011, .042, .020), PLASTIC, .006); q.box((belt*.262, .030, .10), (.0095, .004, .015), REDP, .002)
    p.add(q, np.diag([1, low, 1.0]), (x, y, z))
def strap(p, x, side, y0=1.10, z0=.62):
    """기둥에서 내려오는 안전띠"""
    P = np.array([[x+side*.42, y0, z0], [x+side*.405, y0-.10, z0-.01], [x+side*.395, .80, z0-.02], [x+side*.39, .50, z0-.02], [x+side*.385, .33, z0-.02]]); sheet(p, np.array([P+[0, 0, -.022], P+[0, 0, .022]]), BELT, d=(-side, 0, 0)); p.box((x+side*.425, y0+.012, z0), (.012, .035, .022), PLASTIC, .008)
def bench(p, z=1.20, y=.56, tone=SEATIN, side=HIDE2):
    q = Part(); T = .38; B = rx(T); O = np.array([0, -.02, .17]); at = lambda x_, h, d: O+B @ np.array([x_, h, d])
    for s in (-1, 1):
        for k in range(3): soft(q, (s*.335, -.05, -.24+k*.145), (.205, .060, .079), .036, tone, None, (0, .012, .005), 8)
        for k in range(5): soft(q, at(s*.335, .10+k*.092, -.01), (.205, .051, .055), .034, tone, B, (0, .004, .012), 8)
        soft(q, (s*.62, -.04, -.10), (.085, .07, .25), .045, side, None, .006, 8); soft(q, at(s*.62, .30, -.02), (.085, .27, .07), .05, side, B, .006, 8); soft(q, at(s*.335, .635, .0), (.115, .062, .042), .038, side, B, .008, 9)
    soft(q, (0, -.048, -.10), (.130, .062, .225), .036, side, None, (0, .006, 0), 8); soft(q, at(0, .28, -.018), (.128, .235, .050), .036, side, B, (0, 0, .008), 8); soft(q, (0, -.10, -.335), (.70, .055, .04), .034, side, None, 0, 7); p.add(q, off=(0, y, z))

# ---------------------------------------------------------------- 천장
def ceiling(p, yh, hz, rf):
    """해가리개, 실내등, 거울, 블랙박스. (yh, hz): 앞유리 위쪽 테, rf: 뒤로 갈수록 높아지는 천장 안쪽 높이"""
    M = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float)   # +z(앞면)가 아래를 본다
    for s in (-1, 1): soft(p, (s*.330, yh-.052, hz+.085), (.180, .0085, .080), .008, LINER, rx(-.14), (0, .002, 0), 9); p.tube([(s*.50, yh-.061, hz+.012), (s*.16, yh-.061, hz+.012)], .0055, PLASTIC, 8)
    q = Part(); path = rr(.078, .125, .022); pad(q, path, .018, .008, LINER, back=-.02); pad(q, rr(.060, .034, .008), .0195, .001, GLOSS, off=(0, .055, 0), back=.01)
    for s, n in ((-1, "lamp_l"), (1, "lamp_r")): pad(q, rr(.0225, .030, .008), .021, .002, WHITE, off=(s*.032, -.030, 0), back=.01); quad(q, (s*.030, .055, .0202), .015, .015, PRINT, dash.uv(n), rz(np.pi))
    quad(q, (0, .070, .0202), .013, .013, PRINT, dash.uv("sos"), rz(np.pi)); quad(q, (0, .040, .0202), .013, .013, PRINT, dash.uv("sunroof"), rz(np.pi)); quad(q, (0, -.085, .0185), .012, .012, PRINT, dash.uv("mic")); p.add(q, rx(-.05) @ M, (0, rf-.004, hz+.170))
    # 거울 몸체와 받침, 뒤의 블랙박스
    c = np.array([0, yh-.105, hz-.040]); Mr = ry(.0) @ rx(.0); pad(p, rr(.122, .0345, .020, 7), .010, .006, GLOSS, Mr, c, back=-.012); soft(p, c+[0, 0, -.016], (.112, .027, .016), .014, PLASTIC); p.tube([c+[0, .010, -.030], c+[0, .045, -.050], (0, yh-.050, hz-.085)], [.010, .009, .013], PLASTIC, 10); soft(p, (0, yh-.052, hz-.085), (.034, .030, .022), .014, PLASTIC)
    q = Part(); soft(q, (0, 0, 0), (.046, .021, .017), .011, GLOSS); q.lathe([(-.026, 0), (-.026, .008), (-.024, .0125), (-.012, .0135)], PLASTIC, 24, axis=2); quad(q, (.024, .003, .0174), .020, .010, PRINT, dash.uv("rec")); p.add(q, rx(.10), (.165, yh-.110, hz-.105)); p.box((.165, yh-.082, hz-.112), (.016, .014, .012), PLASTIC, .004); p.tube([(.195, yh-.100, hz-.105), (.25, yh-.062, hz-.075), (.34, yh-.052, hz-.04)], .0022, RUBBER, 6)
    for s in (-1, 1): p.tube([(s*.530, rf-.050, hz+.31), (s*.505, rf-.080, hz+.34), (s*.505, rf-.080, hz+.46), (s*.530, rf-.050, hz+.49)], .0095, LINER, 8)
def pedals(p, y=0.0):
    for x, w, h, yy in ((-.250, .022, .062, .385), (-.375, .038, .026, .400)): q = Part(); pad(q, rr(w, h, .008), .010, .004, RUBBER, back=-.006); [q.box((0, -h+.012+k*(2*h-.024)/4, .0108), (w*.78, .0035, .002), SATIN, .001) for k in range(5)]; p.add(q, rx(-.62), (x, yy+y, -.700)); p.tube([(x, yy+.01+y, -.71), (x, yy+.12+y, -.80)], .009, PLASTIC, 8)
    q = Part(); pad(q, rr(.040, .095, .010), .012, .006, RUBBER, back=-.01); p.add(q, rx(-.70), (-.565, .380+y, -.705))
def floor(p, y=.285, rear=True):
    sheet(p, np.array([[[x, y, z] for x in np.linspace(-.86, .86, 24)] for z in np.linspace(-.70, 1.45 if rear else .75, 26)]), CARPET, d=(0, 1, 0)); sheet(p, np.array([[[x, y+h, z] for x in np.linspace(-.86, .86, 24)] for h, z in ((.33, -.95), (.24, -.86), (.12, -.76), (0, -.66))]), CARPET, d=(0, .6, 1))
    for s in (-1, 1): sheet(p, np.array([[[s*(.842-.02*(y_ < .4)), y_, z] for z in np.linspace(-1.0, -.66, 8)] for y_ in np.linspace(.28, .93, 12)]), CARPET, d=(-s, 0, 0))
    for x in (-.37, .37): pad(p, rr(.20, .27, .03), .010, .005, CARPET, rx(-np.pi/2), (x, y, -.36)); loop(p, rr(.20, .27, .03), [(.001, 0), (.003, .009), (-.004, .012), (-.008, .0105)], RUBBER, rx(-np.pi/2), (x, y, -.36))

GRAIN = (SOFT, HIDE, LINER, CARPET, HIDE2, SEATIN, BELT, TRIM)
def grain(p):
    """결이 있는 재질에 미터 단위 좌표를 준다 (면이 향한 축으로 비춘다)"""
    for k, (t, m, u) in enumerate(zip(p.t, p.m, p.uv)):
        w = np.isin(m, GRAIN) & (np.abs(u).sum((1, 2)) == 0)
        if not w.any(): continue
        n = np.abs(np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0])).sum(0); T = t[w]; q = np.abs(np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0])); ax = q.argmax(1); a = np.array([[2, 1], [0, 2], [0, 1]])[ax]; u = u.copy(); u[w] = np.take_along_axis(T, np.repeat(a[:, None], 3, 1), 2); p.uv[k] = u

def cabin(kind):
    """승용차(sedan), 택시(taxi), 스포츠카(sport)의 실내"""
    p = Part(); sport, taxi = kind == "sport", kind == "taxi"; tone = HIDE if sport or taxi else HIDE2; trim = TRIM; seatc = HIDE if taxi else SEATIN
    g = Part(); lift = -.12 if sport else 0.0; dz = .20 if sport else 0.0; (yh, hz, rf) = (1.292, -.16, 1.300) if sport else (1.385, -.15, 1.392); wheel = np.array(WHEEL); tilt = .40
    dashboard(g, tone=tone, trim=trim, glass=(-1.02, .965, -.92, .925, .765)); binnacle(g); centre(g, taxi); console(g, tone, trim, sport, taxi); column(g, wheel, tilt); pedals(g); floor(g, rear=not sport)
    for s in (-1, 1):
        door(g, s, -.70, .20 if not sport else .60, True, tone, trim, .848 if not sport else .855)
        if not sport: door(g, s, .245, 1.08, False, tone, trim, .848)
        strap(g, s*.37, s, 1.12 if not sport else 1.02, .30 if not sport else .56); seat(g, s*.37, .18, .575 if not sport else .50, seatc, tone, .90 if sport else 1.0, sport, -s)
    if not sport:
        for s in (-1, 1):   # 가운데 기둥
            P = np.array([[[s*(.838-.012*np.cos((z-.222)/.045*np.pi/2)), y_, z] for z in np.linspace(.180, .264, 7)] for y_ in np.linspace(.30, .945, 14)]); sheet(g, P, SOFT, d=(-s, 0, 0)); P = np.array([[[s*np.interp(y_, [.93, 1.36], [.845, .560]), y_, z+(y_-.93)*.10] for z in np.linspace(.165, .275, 5)] for y_ in np.linspace(.93, 1.36, 12)]); sheet(g, P, LINER, d=(-s, 0, 0))
            P = np.array([[[s*np.interp(y_, [.93, 1.36], [.850, .575]), y_, z+(y_-.93)*.34] for z in np.linspace(1.08, 1.40, 8)] for y_ in np.linspace(.30, 1.33, 16)]); sheet(g, P, LINER, d=(-s, 0, 0))
        sheet(g, np.array([[[x, .955+.02*np.cos(x*1.5), z] for x in np.linspace(-.80, .80, 17)] for z in np.linspace(1.42, 1.86, 7)]), CARPET, d=(0, 1, 0))
    if not sport: bench(g, tone=seatc, side=tone)
    ceiling(g, yh, hz, rf)
    for s, x in ((-1, -.755), (1, .755)): vent(g, (x, .800, -.520), .078, .044, ry(-s*.20) @ rx(-.10), 5, 4)
    button(g, (-.215, .803, -.566), .036, .036, rx(-.22), "start", GLOSS, .003, .006, .92); [button(g, (-.700+i*.034, .748, -.507-.006*i), .031, .020, rx(-.05), n, PLASTIC, k=.72) for i, n in enumerate(("esc", "lane", "trunk", "light_o"))]
    p_ = (.285, .9585, -.72); q = Part(); soft(q, (0, .008, 0), (.052, .009, .034), .006, PLASTIC); quad(q, (0, .0175, .002), .064, .032, PRINT, dash.puv("hipass"), rx(-np.pi/2)); g.add(q, ry(-.18), p_)
    if taxi:
        q = Part(); pad(q, rr(.074, .038, .006), .012, .003, PLASTIC, back=-.02); quad(q, (0, 0, .0124), .140, .070, SCREEN, page=3); g.add(q, ry(-.32) @ rx(-.20), (.250, 1.000, -.615)); g.box((.250, .955, -.625), (.012, .02, .012), PLASTIC, .004)
        q = Part(); pad(q, rr(.040, .040, .006), .016, .004, PLASTIC, back=-.012); quad(q, (0, 0, .0164), .072, .072, SCREEN, page=4); g.add(q, ry(-.10) @ rx(-.55), (.195, .855, -.545)); q = Part(); pad(q, rr(.052, .052, .004), .003, .001, PLASTIC); quad(q, (0, 0, .0034), .100, .100, PRINT, dash.puv("permit")); g.add(q, ry(-.25) @ rx(-.10), (.520, .985, -.690))
    p.add(g, off=(0, lift, dz)); grain(p); return p
if __name__ == "__main__":
    for k in ("sedan", "sport", "taxi"): q = cabin(k); print(k, sum(len(t) for t in q.t))
    print("steering", sum(len(t) for t in steering().t))
