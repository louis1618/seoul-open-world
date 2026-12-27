"""랜드마크를 쌓는 도구: 월드 방향(x 동, y 위, z 남) 그대로, 재질의 무늬가 m 단위로 이어지게 uv를 함께 만든다."""
import numpy as np, shapely
from shapely import affinity
from PIL import Image, ImageDraw, ImageFont
from meshkit import Part
GF = "/home/user/geo-raw/font/"; FONT = dict(sans=GF+"package/dist/public/static/alternative/Pretendard-ExtraBold.ttf", serif=GF+"g/nanummyeongjo_NanumMyeongjo-ExtraBold.ttf")
class Frame:
    """중심 c, 오른쪽 a, 앞 b (둘 다 수평 단위벡터)"""
    def __init__(s, c=(0, 0), a=(1, 0), b=None):
        s.c = np.asarray(c, float); s.a = np.asarray(a, float)/np.hypot(*a); s.b = np.array([-s.a[1], s.a[0]]) if b is None else np.asarray(b, float)/np.hypot(*b)
    def __call__(s, u, w, y=None):
        u, w = np.broadcast_arrays(np.asarray(u, float), np.asarray(w, float)); p = s.c+u[..., None]*s.a+w[..., None]*s.b
        return p if y is None else np.stack([p[..., 0], np.broadcast_to(np.asarray(y, float), u.shape), p[..., 1]], -1)
    def ring(s, pts): return [tuple(s(u, w)) for u, w in pts]
def ccw(P):
    """위에서 볼 때 바깥이 진행 방향의 왼쪽에 오도록 (x 동, z 남)"""
    P = np.asarray(P, float); x, z = P[:, 0], P[:, 1]; return P if np.sum(x*np.roll(z, -1)-np.roll(x, -1)*z) > 0 else P[::-1]
def quad(p, a, b, c, d, m, uv, out=None, smooth=10):
    """a→b→c→d 네모. out을 주면 그쪽이 앞면"""
    P = np.array([a, b, c, d], float); U = np.array(uv, float); n = np.cross(P[1]-P[0], P[2]-P[0]); n = n if np.abs(n).sum() > 1e-9 else np.cross(P[2]-P[0], P[3]-P[0])
    if out is not None and n @ np.asarray(out, float) < 0: P, U = P[::-1], U[::-1]
    p.tris([P[[0, 1, 2]], P[[0, 2, 3]]], m, [U[[0, 1, 2]], U[[0, 2, 3]]], smooth)
def grid(p, P, UV, m, out, smooth=40):
    """P (r,c,3), UV (r,c,2). out(r,c,3)이나 벡터 쪽이 앞면"""
    P = np.asarray(P, float); n = np.cross(P[1:, :-1]-P[:-1, :-1], P[:-1, 1:]-P[:-1, :-1]); o = np.broadcast_to(np.asarray(out, float), P.shape)[:-1, :-1]
    p.grid(P, m, flip=bool(np.sum(n*o) < 0), uv=UV, smooth=smooth)
    # meshkit의 grid 앞면 방향을 직접 확인해 맞춘다
    T = p.t[-1]; f = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]); O = np.asarray(out, float); C = T.mean(1)
    if O.ndim == 1: g = (f @ O).sum()
    else: g = np.sum(f*np.repeat(o.reshape(-1, 3), 2, 0)) if len(f) == 2*o.shape[0]*o.shape[1] else 1
    if g < 0: p.t[-1] = T[:, ::-1]; p.uv[-1] = p.uv[-1][:, ::-1]
def wall(p, P, y0, y1, m, closed=True, smooth=10, u0=0.0, top=None):
    """윤곽 P를 세운 벽 (바깥이 앞면). y1은 수나 꼭짓점별 값"""
    P = np.asarray(P, float); Q = np.vstack([P, P[:1]]) if closed else P; L = np.r_[0, np.cumsum(np.hypot(*np.diff(Q, axis=0).T))]+u0
    Y0 = np.broadcast_to(np.asarray(y0, float), (len(P),)); Y1 = np.broadcast_to(np.asarray(y1, float), (len(P),)); Y0 = np.r_[Y0, Y0[:1]] if closed else Y0; Y1 = np.r_[Y1, Y1[:1]] if closed else Y1
    T = []; U = []
    for i in range(len(Q)-1):
        a, b = Q[i], Q[i+1]; v = lambda q, y: [q[0], y, q[1]]
        A, B, C, D = v(a, Y0[i]), v(b, Y0[i+1]), v(b, Y1[i+1]), v(a, Y1[i]); ua, ub, uc, ud = (L[i], Y0[i]), (L[i+1], Y0[i+1]), (L[i+1], Y1[i+1]), (L[i], Y1[i])
        T += [[A, C, B], [A, D, C]]; U += [[ua, uc, ub], [ua, ud, uc]]
    T = np.array(T); U = np.array(U); n = np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0]); d = np.repeat(np.diff(Q, axis=0), 2, 0); o = np.stack([d[:, 1], 0*d[:, 0], -d[:, 0]], 1); f = (n*o).sum(1) < 0
    T[f] = T[f][:, ::-1]; U[f] = U[f][:, ::-1]; p.tris(T, m, U, smooth)
def lid(p, poly, y, m, up=True, frame=None):
    """평면 다각형(구멍 가능)을 덮는다. y는 수나 (x,z)→높이 함수"""
    for g in shapely.get_parts(poly if hasattr(poly, "geom_type") else shapely.Polygon(poly)):
        if g.geom_type != "Polygon" or g.area < 1e-3: continue
        T = [np.array(t.exterior.coords)[:3] for t in shapely.get_parts(shapely.constrained_delaunay_triangles(g))]; T = np.array(T); Y = y(T[..., 0], T[..., 1]) if callable(y) else np.full(T.shape[:2], float(y))
        V = np.stack([T[..., 0], Y, T[..., 1]], -1); U = T if frame is None else np.stack([(T-frame.c) @ frame.a, (T-frame.c) @ frame.b], -1); n = np.cross(V[:, 1]-V[:, 0], V[:, 2]-V[:, 0])[:, 1]; f = (n > 0) != up
        V[f] = V[f][:, ::-1]; U = U.copy(); U[f] = U[f][:, ::-1]; p.tris(V, m, U, 25)
def prism(p, poly, y0, y1, side, top=None, bottom=None, frame=None, smooth=10):
    g = poly if hasattr(poly, "geom_type") else shapely.Polygon(poly)
    for q in shapely.get_parts(g):
        wall(p, ccw(np.array(q.exterior.coords)[:-1]), y0, y1, side, smooth=smooth)
        for h in q.interiors: wall(p, ccw(np.array(h.coords)[:-1])[::-1], y0, y1, side, smooth=smooth)
    if top is not None: lid(p, g, y1, top, True, frame)
    if bottom is not None: lid(p, g, y0, bottom, False, frame)
def rect(f, u0, u1, w0, w1): return shapely.Polygon(f.ring([(u0, w0), (u1, w0), (u1, w1), (u0, w1)]))
def box(p, f, u, w, y0, y1, hu, hw, side, top=None, bottom=None): prism(p, rect(f, u-hu, u+hu, w-hw, w+hw), y0, y1, side, side if top is None else top, bottom, f)
def punched(p, a, b, y0, y1, holes, m, rev=None, u0=0.0):
    """a→b 벽(바깥은 왼쪽)에 구멍을 낸다. holes: (u0,u1,v0,v1,깊이,유리 재질 또는 None). u는 a에서 잰 m, v는 높이"""
    a, b = np.asarray(a, float), np.asarray(b, float); L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); rev = m if rev is None else rev; O = [o[0], 0, o[1]]
    P = lambda u, y, d=0.0: np.array([a[0]+t[0]*u-o[0]*d, y, a[1]+t[1]*u-o[1]*d])
    H = [(max(h[0], 0), min(h[1], L), max(h[2], y0), min(h[3], y1), h[4], h[5]) for h in holes if h[1] > 0 and h[0] < L]
    us = np.unique(np.round(np.r_[0, L, [h[0] for h in H], [h[1] for h in H]], 4)); vs = np.unique(np.round(np.r_[y0, y1, [h[2] for h in H], [h[3] for h in H]], 4)); uc, vc = (us[1:]+us[:-1])/2, (vs[1:]+vs[:-1])/2
    full = np.ones((len(vc), len(uc)), bool)
    for h in H: full[np.ix_((vc > h[2]) & (vc < h[3]), (uc > h[0]) & (uc < h[1]))] = False
    # 같은 줄의 이어진 칸을 합친다
    j = 0
    while j < len(vc):
        k = j+1
        while k < len(vc) and (full[k] == full[j]).all(): k += 1
        i = 0
        while i < len(uc):
            if not full[j, i]: i += 1; continue
            e = i
            while e < len(uc) and full[j, e]: e += 1
            quad(p, P(us[i], vs[j]), P(us[e], vs[j]), P(us[e], vs[k]), P(us[i], vs[k]), m, [(us[i]+u0, vs[j]), (us[e]+u0, vs[j]), (us[e]+u0, vs[k]), (us[i]+u0, vs[k])], O); i = e
        j = k
    T3 = [t[0], 0, t[1]]; N3 = [-t[0], 0, -t[1]]
    for q0, q1, v0, v1, d, g in H:
        if d > 0:
            quad(p, P(q0, v0), P(q0, v1), P(q0, v1, d), P(q0, v0, d), rev, [(0, v0), (0, v1), (d, v1), (d, v0)], T3); quad(p, P(q1, v0), P(q1, v1), P(q1, v1, d), P(q1, v0, d), rev, [(0, v0), (0, v1), (d, v1), (d, v0)], N3)
            quad(p, P(q0, v1), P(q1, v1), P(q1, v1, d), P(q0, v1, d), rev, [(q0, 0), (q1, 0), (q1, d), (q0, d)], [0, -1, 0]); quad(p, P(q0, v0), P(q1, v0), P(q1, v0, d), P(q0, v0, d), rev, [(q0, 0), (q1, 0), (q1, d), (q0, d)], [0, 1, 0])
        if g is not None: quad(p, P(q0, v0, d), P(q1, v0, d), P(q1, v1, d), P(q0, v1, d), g, [(0, 0), (q1-q0, 0), (q1-q0, v1-v0), (0, v1-v0)] if q1-q0 < 9 else [(q0, v0), (q1, v0), (q1, v1), (q0, v1)], O)
def ringwall(p, P, y0, y1, fn, m, rev=None):
    """닫힌 윤곽의 변마다 punched. fn(변 번호, 길이) → 구멍 목록"""
    P = ccw(P); u = 0.0
    for i in range(len(P)):
        a, b = P[i], P[(i+1) % len(P)]; L = np.hypot(*(b-a)); punched(p, a, b, y0, y1, fn(i, L), m, rev, u); u += L
def bays(L, pitch, width, margin=0.0):
    n = max(int(round((L-2*margin)/pitch)), 1); q = (L-2*margin)/n; return [(margin+q*(i+.5)-width/2, margin+q*(i+.5)+width/2) for i in range(n)] if L-2*margin > width else []
def lathe(p, c, prof, m, n=48, smooth=35, a0=0.0, a1=2*np.pi, umul=None):
    """prof: (반지름, 높이) 아래에서 위로. 바깥이 앞면"""
    pr = np.asarray(prof, float); th = np.linspace(a0, a1, n+1); R, Y = pr[:, :1], pr[:, 1:]; X = c[0]+R*np.cos(th); Z = c[1]+R*np.sin(th); P = np.stack([X, np.broadcast_to(Y, X.shape), Z], -1)
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(pr, axis=0).T))]; k = pr[:, 0].max() if umul is None else umul; UV = np.stack([np.broadcast_to(th*k, X.shape), np.broadcast_to((s+pr[0, 1])[:, None], X.shape)], -1)
    T = lambda A: np.concatenate([np.stack([A[:-1, :-1], A[1:, 1:], A[:-1, 1:]], 2), np.stack([A[:-1, :-1], A[1:, :-1], A[1:, 1:]], 2)]).reshape(-1, 3, A.shape[-1])
    p.tris(T(P), m, T(UV), smooth); t = T(P); d = np.diff(pr, axis=0); g = np.tile(np.repeat(np.arange(len(d)), n), 2); q = t.mean(1)-np.array([c[0], 0, c[1]]); h = np.hypot(q[:, 0], q[:, 2])+1e-9
    want = np.stack([q[:, 0]/h*d[g, 1], -d[g, 0], q[:, 2]/h*d[g, 1]], 1); cr = np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0]); keep = np.linalg.norm(cr, axis=1) > 1e-9; f = ((cr*want).sum(1) < 0)[keep]
    p.t[-1][f] = p.t[-1][f][:, ::-1]; p.uv[-1][f] = p.uv[-1][f][:, ::-1]
def tube(p, pts, r, m, n=6): p.tube(pts, r, m, n)
def text(s, size, font="sans"):
    """글자 윤곽 다각형 (가운데가 원점, x 오른쪽, y 위, 글자 높이 size m)"""
    from skimage import measure
    K = 96; f = ImageFont.truetype(FONT[font], K); b = f.getbbox(s); w, h = b[2]-b[0]+16, b[3]-b[1]+16; im = Image.new("L", (w, h)); ImageDraw.Draw(im).text((8-b[0], 8-b[1]), s, 255, font=f); a = np.asarray(im)/255.
    out = shapely.Polygon()
    for c in sorted((c for c in measure.find_contours(a, .5) if len(c) > 6), key=lambda c: -shapely.Polygon(c).area): out = out.symmetric_difference(shapely.Polygon(c).buffer(0))
    k = size/(f.getbbox("한")[3]-f.getbbox("한")[1]); return affinity.scale(affinity.translate(shapely.simplify(shapely.transform(out, lambda q: np.stack([q[:, 1], -q[:, 0]], 1)), .55), -w/2, h/2), k, k, origin=(0, 0))
def letters(p, s, at, right, size, depth, m, side=None, font="sans"):
    """벽에 붙은 입체 글자. at: 가운데 (x,y,z), right: 읽는 방향 (x,z)"""
    g = text(s, size, font); r = np.asarray(right, float)/np.hypot(*right); o = np.array([-r[1], r[0]]); at = np.asarray(at, float); V = lambda q, d: np.stack([at[0]+q[..., 0]*r[0]+o[0]*d, at[1]+q[..., 1], at[2]+q[..., 0]*r[1]+o[1]*d], -1)
    for q in shapely.get_parts(g):
        if q.geom_type != "Polygon" or q.area < 1e-5: continue
        T = np.array([np.array(t.exterior.coords)[:3] for t in shapely.get_parts(shapely.constrained_delaunay_triangles(q))]); W = V(T, depth); n = np.cross(W[:, 1]-W[:, 0], W[:, 2]-W[:, 0]); f = n[:, 0]*o[0]+n[:, 2]*o[1] < 0; W[f] = W[f][:, ::-1]; p.tris(W, m, T, 10)
        for h, ring in enumerate([q.exterior, *q.interiors]):
            c = np.array(ring.coords); c = c if shapely.Polygon(c).exterior.is_ccw == (h == 0) else c[::-1]
            for a, b in zip(c[:-1], c[1:]): d = b-a; e = d[1]*r[0], -d[0], d[1]*r[1]; quad(p, V(a, 0), V(b, 0), V(b, depth), V(a, depth), m if side is None else side, [(0, 0), (1, 0), (1, 1), (0, 1)], e)
