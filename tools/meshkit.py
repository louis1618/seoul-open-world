"""삼각형 덩어리를 모아 부드러운 법선을 계산하고 한 파일로 묶는 작은 도구."""
import json, struct, numpy as np
from scipy.interpolate import PchipInterpolator
PAINT, GLOSS, PLASTIC, RUBBER, ALLOY, DGLASS, DARK, LIGHTIN, HEAD, TAIL, BRAKE, BL, BR, PLATE, SCREEN, SIGN, PAINT2, WHITE, DISC, GLASS, SKINV, LOGO, WINDOW, REDP, WOOD = range(25)

class Part:
    round = True
    fine = True   # 거리 시설처럼 많이 놓는 것은 모서리를 성기게 깎는다
    def __init__(s): s.t = []; s.m = []; s.uv = []; s.sm = []
    def tris(s, T, mat, uv=None, smooth=40):
        T = np.asarray(T, float).reshape(-1, 3, 3)
        a = np.linalg.norm(np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]), axis=1); k = a > 1e-9
        s.t.append(T[k]); s.m.append(np.full(k.sum(), mat)); s.sm.append(np.full(k.sum(), smooth))
        s.uv.append(np.zeros((k.sum(), 3, 2)) if uv is None else np.asarray(uv, float).reshape(-1, 3, 2)[k])
    def grid(s, P, mat, flip=False, uv=None, smooth=40, keep=None):
        """P: (행, 열, 3). 기본은 행×열 외적 방향이 앞면."""
        P = np.asarray(P, float); a, b, c, d = P[:-1, :-1], P[:-1, 1:], P[1:, 1:], P[1:, :-1]
        def q(a, b, c, d, n):
            o = np.stack([a, d, c, a, c, b], 2) if not flip else np.stack([a, c, d, a, b, c], 2)
            return o.reshape(-1, 6, n)
        T = q(a, b, c, d, 3); U = None
        if uv is not None: u = np.asarray(uv, float); U = q(u[:-1, :-1], u[:-1, 1:], u[1:, 1:], u[1:, :-1], 2)
        if keep is not None: k = np.asarray(keep).reshape(-1); T = T[k]; U = U[k] if U is not None else None
        s.tris(T.reshape(-1, 3, 3), mat, None if U is None else U.reshape(-1, 3, 2), smooth)
    def add(s, o, M=None, off=(0, 0, 0), mirror=False):
        for t, m, u, g in zip(o.t, o.m, o.uv, o.sm):
            t = t if M is None else t @ np.asarray(M).T; t = t+np.asarray(off)
            if mirror: t = (t*[-1, 1, 1])[:, ::-1]; u = u[:, ::-1]
            s.t.append(t); s.m.append(m.copy()); s.uv.append(u); s.sm.append(g)
        return s
    def box(s, c, h, mat, r=0.0, M=None):
        """둥근 모서리 상자: 중심, 반크기, 모서리 반지름"""
        h = np.asarray(h, float); r, n = (r, 4) if s.fine or r <= 0 else ((0, 1) if r < .008 else (r, 2 if r < .03 else 3)); n = n if r > 0 else 1; p = Part(); r = r if s.round else 0.0
        for ax in range(3):
            for sg in (-1, 1):
                u, v = (ax+1) % 3, (ax+2) % 3
                if r > 0:
                    e = np.r_[-1, -1+np.sin(np.linspace(0, np.pi/4, n))*0, 1]
                    a = np.unique(np.r_[-h[u], -h[u]+r*np.linspace(0, 1, n), h[u]-r*np.linspace(0, 1, n), h[u]]); b = np.unique(np.r_[-h[v], -h[v]+r*np.linspace(0, 1, n), h[v]-r*np.linspace(0, 1, n), h[v]])
                else: a, b = np.array([-h[u], h[u]]), np.array([-h[v], h[v]])
                A, B = np.meshgrid(a, b, indexing="ij"); P = np.zeros(A.shape+(3,)); P[..., u] = A; P[..., v] = B; P[..., ax] = sg*h[ax]
                if r > 0:
                    q = np.clip(P, -(h-r), h-r); d = P-q; L = np.linalg.norm(d, axis=-1, keepdims=True); P = q+d/np.maximum(L, 1e-9)*r
                p.grid(P, mat, flip=sg < 0, smooth=50 if r > 0 else 10)
        s.add(p, M, c); return s
    def lathe(s, prof, mat, n=32, axis=0, c=(0, 0, 0), smooth=35, cap=False):
        """(축 위치, 반지름) 윤곽을 축 둘레로 돌린다. 바깥이 앞면이 되게 자동으로 맞춘다."""
        pr = np.asarray(prof, float); th = np.linspace(0, 2*np.pi, n+1); P = np.zeros((len(pr), n+1, 3)); u, v = (axis+1) % 3, (axis+2) % 3
        P[..., axis] = pr[:, :1]; P[..., u] = pr[:, 1:]*np.cos(th); P[..., v] = pr[:, 1:]*np.sin(th)
        s.grid(P+np.asarray(c), mat, flip=True, smooth=smooth)
        T = s.t[-1]; n_ = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]); m_ = T.mean(1)-np.asarray(c); m_[:, axis] = 0; m_ /= np.linalg.norm(m_, axis=1, keepdims=True)+1e-9
        if (n_*m_).sum() < -.15*np.linalg.norm(n_, axis=1).sum(): s.t[-1] = T[:, ::-1]; s.uv[-1] = s.uv[-1][:, ::-1]
    def tube(s, pts, r, mat, n=8, smooth=60):
        pts = np.asarray(pts, float); r = np.broadcast_to(np.asarray(r, float), (len(pts),)); R = []
        d = np.gradient(pts, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True)+1e-12; up = np.array([0, 1, 0.]) if abs(d[0, 1]) < .9 else np.array([1., 0, 0])
        for p, t, q in zip(pts, d, r):
            a = np.cross(up, t); a /= np.linalg.norm(a)+1e-12; b = np.cross(t, a); up = b; th = np.linspace(0, 2*np.pi, n+1)
            R.append(p+q*(np.outer(np.cos(th), a)+np.outer(np.sin(th), b)))
        s.grid(np.array(R), mat, flip=True, smooth=smooth)
        for k, f in ((0, False), (-1, True)):
            c = pts[k]; ring = R[k]; T = [[c, ring[i], ring[i+1]] if f else [c, ring[i+1], ring[i]] for i in range(n)]; s.tris(T, mat, smooth=10)
    def orient(s, i0, ref):
        """i0 이후에 넣은 면이 ref에서 바깥을 보게 뒤집는다 (볼록한 부품용)."""
        for k in range(i0, len(s.t)):
            t = s.t[k]; n = np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0]); f = ((t.mean(1)-ref)*n).sum(1) < 0; t[f] = t[f][:, ::-1]; s.uv[k][f] = s.uv[k][f][:, ::-1]
    def bake(s, off=(0, 0, 0)):
        T = np.concatenate(s.t)+np.asarray(off); M = np.concatenate(s.m); U = np.concatenate(s.uv); S = np.concatenate(s.sm); n = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]); fn = n/np.linalg.norm(n, axis=1, keepdims=True)
        V = T.reshape(-1, 3); fi = np.repeat(np.arange(len(T)), 3); key = np.round(V*2500).astype(np.int64); _, inv = np.unique(key, axis=0, return_inverse=True); inv = inv.ravel()
        o = np.argsort(inv, kind="stable"); st = np.r_[0, np.nonzero(np.diff(inv[o]))[0]+1, len(o)]; N = np.zeros_like(V); cs = np.cos(np.radians(S))
        for a, b in zip(st[:-1], st[1:]):
            ix = o[a:b]; f = fi[ix]; d = fn[f] @ fn[f].T; w = (d > np.minimum(cs[f][:, None], cs[f][None])-1e-6) & (M[f][:, None] == M[f][None] if False else True); N[ix] = w.astype(float) @ n[f]
        N /= np.linalg.norm(N, axis=1, keepdims=True)+1e-12
        rec = np.column_stack([np.round(V, 4), np.round(N, 3), np.round(U.reshape(-1, 2), 4), np.repeat(M, 3)]); u, iv = np.unique(rec, axis=0, return_inverse=True)
        return u.astype(np.float32), iv.ravel().astype(np.uint32)

def shade(vi, other=(), rays=48, lift=.0025, bounce=.30, back=False):
    """꼭짓점마다 하늘이 얼마나 트였는지 재어 열째 칸에 0~255로 적는다. other: 함께 가리는 (꼭짓점, 번호)"""
    import trimesh
    from trimesh.ray.ray_pyembree import RayMeshIntersector
    v, i = vi; V = [v[:, :3].astype(float)]; F = [i.reshape(-1, 3).astype(np.int64)]; n = len(v)
    for a, b in other: V.append(a[:, :3].astype(float)); F.append(b.reshape(-1, 3).astype(np.int64)+n); n += len(a)
    ray = RayMeshIntersector(trimesh.Trimesh(np.concatenate(V), np.concatenate(F), process=False)); P = v[:, :3].astype(float); N = v[:, 3:6].astype(float); r = np.random.default_rng(4)
    g = (np.arange(rays)+.5)/rays; ph = np.arange(rays)*2.399963; sn = np.sqrt(g); L = np.c_[sn*np.cos(ph), sn*np.sin(ph), np.sqrt(1-g)]; a = np.where(np.abs(N[:, :1]) < .9, [[1., 0, 0]], [[0, 1., 0]]); t = np.cross(a, N); t /= np.linalg.norm(t, axis=1, keepdims=True)+1e-9; b = np.cross(N, t); rot = r.random(len(v))*6.2832; c_, s_ = np.cos(rot)[:, None], np.sin(rot)[:, None]; t, b = t*c_+b*s_, b*c_-t*s_
    # 맞물린 상자는 모서리가 옆 상자 속에 들어 있다: 재는 자리를 가장 큰 이웃 삼각형 안쪽으로 조금 옮긴다
    T = i.reshape(-1, 3); C = P[T].mean(1); area = np.linalg.norm(np.cross(P[T[:, 1]]-P[T[:, 0]], P[T[:, 2]]-P[T[:, 0]]), axis=1); o = np.argsort(area); best = np.full(len(v), -1); best[T[o].ravel()] = np.repeat(o, 3)
    D = np.where(best[:, None] >= 0, C[best]-P, 0.0); ln = np.linalg.norm(D, axis=1, keepdims=True); O = P+D*np.minimum(.15, .06/(ln+1e-9))
    hit = np.zeros(len(v))
    for l in L: hit += ray.intersects_any(O+N*lift, t*l[0]+b*l[1]+N*l[2])
    o = 1-hit/rays; key = np.unique(np.round(np.c_[P*400, N*4]).astype(np.int64), axis=0, return_inverse=True)[1].ravel(); k = np.bincount(key, o)/np.bincount(key); q = key[i.reshape(-1, 3)]; A = np.concatenate([q[:, [0, 1]], q[:, [1, 2]], q[:, [2, 0]]]); A = np.concatenate([A, A[:, ::-1]])   # 이웃과 섞어 알갱이를 없앤다
    for _ in range(2): d = np.bincount(A[:, 0], minlength=len(k)); m = np.bincount(A[:, 0], k[A[:, 1]], minlength=len(k))/np.maximum(d, 1); k = np.where(d > 0, .45*k+.55*m, k)
    o = k[key]; o = o/(1-bounce*(1-o)); return np.c_[v[:, :9], np.round(o*255)].astype(np.float32), i

def save(path, parts):
    head = {}; blob = b""
    for k, (v, i) in parts.items():
        head[k] = [len(blob), len(v), len(i)]; blob += v[:, :8].astype("<f4").tobytes()+v[:, 8].astype("u1").tobytes()+(v[:, 9] if v.shape[1] > 9 else np.full(len(v), 255)).astype("u1").tobytes()+b"\0"*((-2*len(v)) % 4)+i.astype("<u4").tobytes()
    h = json.dumps(head).encode(); open(path, "wb").write(struct.pack("<I", len(h))+h+blob)
    for k, (v, i) in parts.items(): print(f"{k:18s} 꼭짓점 {len(v):6d} 삼각형 {len(i)//3:6d} 크기 {np.ptp(v[:, :3], 0).round(2)}")
