"""종로·중구의 근대 건축. 19_landmarks.py가 같은 이름 공간에서 읽는다. 자리와 윤곽은 지도, 치수는 알려진 값과 짐작 (사진과 대조하지 못함)"""
from shapely import affinity
col("brickr", .315, .135, .098, .55, 42); col("brickg", .200, .175, .155, .55, 42); col("slate", .085, .105, .100, .25, 4); col("copperg", .190, .330, .285, .25, 4); col("stoneg", .430, .415, .380, .60, 1); col("stonew", .470, .455, .420, .60, 17); col("stained", .035, .040, .070, .35, 15); col("doorw", .180, .075, .035, .35); col("clockf", .80, .79, .74, .85, 15); col("creamw", .520, .490, .420, .55, 3); col("ledw", .92, .90, .84, .9, 14)

def arched(p, a, b, u0, u1, v0, v1, dep, m, glass=None, point=False, seg=9, trim=None, tw=.28):
    """a→b 벽에 뚫은 네모 구멍의 윗부분을 반원(또는 뾰족) 아치로 메운다. v1이 아치 꼭대기"""
    a, b = np.asarray(a, float), np.asarray(b, float); t = (b-a)/np.hypot(*(b-a)); o = np.array([t[1], -t[0]]); r = (u1-u0)/2; c = (u0+u1)/2; O = [o[0], 0, o[1]]
    if point: h = min(r*1.75, v1-v0); s = np.linspace(0, 1, seg); L = np.stack([u0+r*(1-np.cos(s*np.pi/2)), v1-h+h*np.sin(s*np.pi/2)**.9], 1); A = np.r_[L, (np.array([2*c, 0])-L*[1, -1])[::-1][1:]]
    else: h = min(r, v1-v0); s = np.linspace(np.pi, 0, 2*seg-1); A = np.stack([c+r*np.cos(s), v1-h+h*np.sin(s)], 1)
    P = lambda q, d=0.0: np.array([a[0]+t[0]*q[0]-o[0]*d, q[1], a[1]+t[1]*q[0]-o[1]*d]); k = len(A)//2
    for i in range(len(A)-1):   # 모서리 메우기: 벽과 같은 면의 부채꼴
        g = (u0, v1) if i < k else (u1, v1); T = np.array([P(g), P(A[i]), P(A[i+1])]); n = np.cross(T[1]-T[0], T[2]-T[0]); U = np.array([g, A[i], A[i+1]]); T, U = (T[::-1], U[::-1]) if n@np.array(O) < 0 else (T, U); p.tris(T[None], m, U[None], 10)
        q = [c-(A[i][0]+A[i+1][0])/2, (v1-h)-(A[i][1]+A[i+1][1])/2]; quad(p, P(A[i]), P(A[i+1]), P(A[i+1], dep), P(A[i], dep), m, [(0, 0), (.3, 0), (.3, dep), (0, dep)], [t[0]*q[0], q[1]-.01, t[1]*q[0]], 40)
    if trim is not None:   # 아치를 따라 두른 돌 테
        cc = np.array([c, v1-h]); B = np.array([cc+(q-cc)*(1+tw/max(np.hypot(*(q-cc)), .1)) for q in A]); Q0 = np.r_[[[u0, v0]], A, [[u1, v0]]]; Q1 = np.r_[[[u0-tw, v0]], B, [[u1+tw, v0]]]
        for i in range(len(Q0)-1): quad(p, P(Q0[i], -.07), P(Q0[i+1], -.07), P(Q1[i+1], -.07), P(Q1[i], -.07), trim, [Q0[i], Q0[i+1], Q1[i+1], Q1[i]], O); quad(p, P(Q1[i], -.07), P(Q1[i+1], -.07), P(Q1[i+1]), P(Q1[i]), trim, [(0, 0), (.3, 0), (.3, .07), (0, .07)], [t[0]*(Q1[i][0]-c), Q1[i][1]-cc[1], t[1]*(Q1[i][0]-c)])
def fwall(p, a, b, y0, y1, W, m, rev=None, u0=0.0, trim=None):
    """창을 낸 벽 한 면. W: (u0,u1,v0,v1,깊이,유리,꼴) 꼴은 "" 네모 "r" 반원 "p" 뾰족"""
    punched(p, a, b, y0, y1, [w[:6] for w in W], m, rev, u0)
    for w in W:
        if w[6]: arched(p, a, b, w[0], w[1], w[2], w[3], w[4], m, point=w[6] == "p", trim=trim)
def gable(p, f, u0, u1, hw, y0, y1, roof, end, over=.35, ends=(True, True)):
    """f.a 방향으로 뻗은 박공지붕"""
    e = over; k = (y1-y0)/hw; ye = y0-e*k; L = np.hypot(hw+e, y1-ye)
    for s in (-1, 1): quad(p, f(u0-e, s*(hw+e), ye), f(u1+e, s*(hw+e), ye), f(u1+e, 0, y1), f(u0-e, 0, y1), roof, [(u0, 0), (u1, 0), (u1, L), (u0, L)], [f.b[0]*s, 1, f.b[1]*s]); quad(p, f(u0-e, s*(hw+e), ye-.12), f(u1+e, s*(hw+e), ye-.12), f(u1+e, 0, y1-.12), f(u0-e, 0, y1-.12), end, [(u0, 0), (u1, 0), (u1, L), (u0, L)], [-f.b[0]*s, -1, -f.b[1]*s]); quad(p, f(u0-e, s*(hw+e), ye-.12), f(u1+e, s*(hw+e), ye-.12), f(u1+e, s*(hw+e), ye), f(u0-e, s*(hw+e), ye), end, [(0, 0), (1, 0), (1, .1), (0, .1)], [f.b[0]*s, 0, f.b[1]*s])
    for u, s, on in ((u0, -1, ends[0]), (u1, 1, ends[1])):
        if on: T = np.array([f(u, -hw, y0), f(u, hw, y0), f(u, 0, y1)]); n = np.cross(T[1]-T[0], T[2]-T[0]); T = T[::-1] if n@np.array([f.a[0]*s, 0, f.a[1]*s]) < 0 else T; p.tris(T[None], end, np.array([[(-hw, y0), (hw, y0), (0, y1)]], float), 10)
def spire(p, c, r, y0, y1, m, n=8, a0=None):
    a0 = np.pi/n if a0 is None else a0
    for i in range(n): q = [np.array([c[0]+r*np.cos(a0+2*np.pi*(i+k)/n), y0, c[1]+r*np.sin(a0+2*np.pi*(i+k)/n)]) for k in (0, 1)]; T = np.array([q[0], q[1], [c[0], y1, c[1]]]); mm = T.mean(0)-[c[0], 0, c[1]]; g = np.cross(T[1]-T[0], T[2]-T[0]); T = T[::-1] if g[0]*mm[0]+g[2]*mm[2] < 0 else T; w = np.hypot(*(q[1]-q[0])[[0, 2]]); p.tris(T[None], m, np.array([[(0, 0), (w, 0), (w/2, y1-y0)]]), 10)
def cross_(d, c, y, h, m): f = Frame(c, (1, 0)); box(d, f, 0, 0, y, y+h, .07, .07, m, m, m); box(d, f, 0, 0, y+h*.62, y+h*.62+.14, h*.28, .07, m, m, m)
def band(p, poly, y0, y1, out, m):
    g = shapely.Polygon(poly); q = g.buffer(out, join_style="mitre"); r = q.difference(g.buffer(-.35, join_style="mitre")); wall(p, ccw(np.array(q.exterior.coords)[:-1]), y0, y1, m); lid(p, r, y1, m); lid(p, r, y0, m, False)

@make
def mdcath():
    """명동대성당(1898): 길이 69, 너비 29, 처마 9.5, 지붕 마루 23, 종탑 46.7. 붉은 벽돌과 회색 벽돌을 섞은 고딕. 종탑은 북북서쪽 끝"""
    g = outline("명동대성당 본당", 37.5633, 126.9873); O = np.array([5552., -4193.]); c = C; p, d = Part(), Part(); g = shapely.transform(g, lambda q: q-O); B, S, R = c["brickr"], c["brickg"], c["slate"]
    P = np.array(g.exterior.coords)[:-1]; V = np.array([np.hypot(*(np.roll(P, -1, 0)[i]-P[i])) for i in range(len(P))]); i = int(V.argmax()); ax = (np.roll(P, -1, 0)[i]-P[i])/V[i]; cen = np.array(g.centroid.coords[0]); s = (P-cen)@ax; ax = ax if abs(s.min()) < s.max() and shapely.intersection(g, shapely.LineString([cen+ax*24+np.array([-ax[1], ax[0]])*20, cen+ax*24-np.array([-ax[1], ax[0]])*20])).length < 16 else -ax
    f = Frame(cen, (-ax[1], ax[0]), ax); W = (P-cen)@f.a; mid = (W.min()+W.max())/2; f = Frame(cen+f.a*mid, f.a, f.b); w = (P-f.c)@f.b; hw = (W.max()-W.min())/2-.9; z1 = w.max(); zb = z1-9.6; za = w.min()+hw; print("성당", round(hw*2, 1), round(z1-w.min(), 1))
    apse = [(hw*np.cos(t), za-hw*np.sin(t)) for t in np.linspace(0, np.pi, 11)]; ring = [(-hw, zb), (hw, zb)]+apse; Pq = ccw(np.array(f.ring(ring))); n = len(Pq)
    H = 9.4
    for i in range(n):
        a, b = Pq[i], Pq[(i+1) % n]; L = np.hypot(*(b-a)); pc = max(1, round(L/4.7)); q = L/pc; t = (b-a)/L; o = np.array([t[1], -t[0]])
        if o@f.b > .9: continue
        aisle = lambda u, r=0.: abs((a+t*u-f.c)@f.b-(za+6.5)) < 5.6+r and L > 20
        win = [(q*(k+.5)-.85, q*(k+.5)+.85, 2.4, 7.9, .38, c["stained"], "p") for k in range(pc) if not aisle(q*(k+.5))] if L > 3 else []; fwall(p, a, b, -2, H, win, B, S, 0, S)
        for k in range(pc):
            if aisle(q*k, .3): continue
            e = Frame(a+t*q*k+o*.45, t); box(p, e, 0, 0, -2, 5.2, .42, .75, B, S); box(p, e, 0, -.0, 5.2, H-.8, .36, .45*1, B, S); box(d, e, 0, .0, 5.1, 5.35, .5, .82, S, S, S)
    band(p, Pq, 1.4, 1.75, .10, S); band(p, Pq, H-.5, H, .22, S)
    # 곁칸 지붕과 고창층
    ci = 6.9; inr = [(-ci, zb), (ci, zb)]+[(ci*np.cos(t), za-ci*np.sin(t)) for t in np.linspace(0, np.pi, 11)]; I = np.array(f.ring(inr)); Q = np.array(f.ring(ring)); m = len(Q)
    for i in range(1, m): a, b, e, g_ = Q[i], Q[(i+1) % m], I[(i+1) % m], I[i]; L = np.hypot(*(b-a)); k = (a+b)/2-(e+g_)/2; quad(p, [a[0], H, a[1]], [b[0], H, b[1]], [e[0], 12.6, e[1]], [g_[0], 12.6, g_[1]], R, [(0, 0), (L, 0), (L, 8), (0, 8)], [k[0], 6, k[1]])
    Iq = ccw(I); n = len(Iq)
    for i in range(n): a, b = Iq[i], Iq[(i+1) % n]; L = np.hypot(*(b-a)); pc = max(1, round(L/4.7)); q = L/pc; fwall(p, a, b, 12.0, 17.3, [(q*(k+s_)-.42, q*(k+s_)+.42, 13.4, 16.3, .28, c["stained"], "p") for k in range(pc) for s_ in ((.38, .62) if L > 4 else (.5,))], B, S, 0, S)
    band(p, Iq, 16.95, 17.3, .20, S)
    g1 = Frame(f.c, f.b, f.a); gable(p, g1, za, zb, ci, 17.3, 23.0, R, B, .4, (False, True))
    for i in range(10): t0, t1 = (np.pi*(i+k)/10 for k in (0, 1)); T = np.array([f((ci+.4)*np.cos(t0), za-(ci+.4)*np.sin(t0), 17.1), f((ci+.4)*np.cos(t1), za-(ci+.4)*np.sin(t1), 17.1), f(0, za, 23.0)]); T = T[::-1] if np.cross(T[1]-T[0], T[2]-T[0])[1] < 0 else T; p.tris(T[None], R, np.array([[(0, 0), (2, 0), (1, 9)]], float), 10)
    # 익랑: 양옆으로 나온 박공
    for sx in (-1, 1):
        e = Frame(f(0, za+6.5), f.a*sx, f.b); hx_ = hw+1.3; gable(p, e, ci-2, hx_, 5.0, 14.6, 20.2, R, B, .4, (False, True)); a, b = e(hx_, 5.0), e(hx_, -5.0); a, b = (a, b) if np.array([(b-a)[1], -(b-a)[0]])@e.a > 0 else (b, a); fwall(p, a, b, -2, 14.6, [(5-1.6, 5+1.6, 4.4, 12.6, .5, c["stained"], "p"), (1.0, 2.0, 3, 8, .3, c["stained"], "p"), (8.0, 9.0, 3, 8, .3, c["stained"], "p")], B, S, 0, S)
        for s in (-1, 1): q = [e(ci-1, s*5.0), e(hx_, s*5.0)]; q = q if np.array([(q[1]-q[0])[1], -(q[1]-q[0])[0]])@(e.b*s) > 0 else q[::-1]; wall(p, q, -2, 14.6, B, closed=False); box(p, e, hx_+.1, s*5.0, -2, 15.2, .55, .55, B, S); spire(d, e(hx_+.1, s*5.0), .62, 15.2, 18.2, R)
    # 정면: 가운데 종탑과 양옆의 작은 탑
    a, b = f(hw, zb+.05), f(-hw, zb+.05); a, b = (a, b) if np.array([(b-a)[1], -(b-a)[0]])@f.b > 0 else (b, a); L = 2*hw
    fwall(p, a, b, -2, 14.2, [(L/2+s*8.6-1.0, L/2+s*8.6+1.0, 0, 3.9, .7, c["doorw"], "p") for s in (-1, 1)]+[(L/2+s*8.6-.95, L/2+s*8.6+.95, 6.0, 10.8, .4, c["stained"], "p") for s in (-1, 1)], B, S, 0, S); box(p, f, 0, zb-.4, 14.2, 14.6, hw+.2, .55, S, S, S); wall(p, [b, a], H, 14.2, B, closed=False)
    for s in (-1, 1):
        for u in (hw-.4, 5.6): box(p, f, s*u, zb+.4, -2, 16.4, .75, .75, B, S); spire(p, f(s*u, zb+.4), .95, 16.4, 20.6, R); box(d, f, s*u, zb+.4, 16.0, 16.5, .95, .95, S, S, S)
    T0 = 4.7; zt = zb+T0-.4; tw = f.ring([(-T0, zt+T0), (T0, zt+T0), (T0, zt-T0), (-T0, zt-T0)]); Tq = ccw(np.array(tw))
    for i in range(4):
        a, b = Tq[i], Tq[(i+1) % 4]; o = np.array([(b-a)[1], -(b-a)[0]])/np.hypot(*(b-a)); front = o@f.b > .9; back = o@f.b < -.9
        W0 = [(T0-1.7, T0+1.7, -.1, 6.4, 1.5, c["doorw"], "p"), (T0-1.35, T0+1.35, 8.2, 14.0, .5, c["stained"], "p")] if front else ([] if back else [(T0-1.0, T0+1.0, 5.0, 10.5, .45, c["stained"], "p")])
        fwall(p, a, b, -2, 15.6, W0, B, S, 0, S); fwall(p, a, b, 15.6, 27.6, [(T0+s*1.75-.8, T0+s*1.75+.8, 18.6, 25.4, .55, c["dark"], "p") for s in (-1, 1)], B, S, 0, S)
        for k in range(9): [box(d, Frame((a+b)/2+o*-.32, (b-a)/(2*T0)), s*1.75, 0, 18.9+.62*k, 19.02+.62*k, .8, .16, c["slate"], c["slate"], c["slate"]) for s in (-1, 1)]
    for y in (6.9, 15.4, 17.0, 27.2): band(p, Tq, y, y+.42, .20, S)
    for su in (-1, 1):
        for sw in (-1, 1): q = (su*(T0-.1), zt+sw*(T0-.1)); box(p, f, *q, -2, 17.0, .85, .85, B, S); box(p, f, *q, 17.0, 28.6, .62, .62, B, S); spire(p, f(*q), .92, 28.6, 33.4, R); box(d, f, *q, 28.3, 28.7, .85, .85, S, S, S)
    lid(p, shapely.Polygon(Tq), 27.6, c["roofc"]); lathe(p, tuple(f(0, zt)), [(4.35, 27.6), (4.35, 28.3), (4.05, 28.5)], S, 8, 10, np.pi/8, 2*np.pi+np.pi/8); spire(p, f(0, zt), 4.15, 28.4, 44.4, R); cross_(d, f(0, zt), 44.0, 2.7, c["bronze"])
    for i in range(4): t = f.b if i % 2 == 0 else f.a; s = 1 if i < 2 else -1; q = f(0, zt)+t*s*3.2; e = Frame(q, (-t[1], t[0])); box(p, e, 0, 0, 28.4, 31.0, .8, .7, B, S); spire(p, q, 1.25, 31.0, 34.2, R, 4)
    # 현관 계단
    for i in range(5): box(p, f, 0, z1+.9+.36*i, -2, -.02-.16*i, 6.5, .9+.36*i, c["stair"], c["stair"])
    bl = [tuple(q+O) for q in Pq]; return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[(bl, -3, 12.5), ([tuple(q+O) for q in Iq], 0, 21), ([tuple(q+O) for q in Tq], -3, 28), ([tuple(q+O) for q in ccw(np.array(f.ring([(-2.5, zt-2.5), (2.5, zt-2.5), (2.5, zt+2.5), (-2.5, zt+2.5)])))], 28, 40)], gone=[])

@make
def oldstation():
    """옛 서울역(1925, 문화역서울284): 붉은 벽돌에 흰 화강암 띠, 처마 12.4, 가운데 17.5, 돔 꼭대기 29. 가운데에 반원 창과 작은 탑 넷. 앞은 동쪽 광장"""
    g = outline("문화역서울284", 37.5559, 126.9717); O = np.array([4160., -3382.]); c = C; p, d = Part(), Part(); g = shapely.transform(g, lambda q: q-O); B, S = c["brickr"], c["stonew"]; P = ccw(np.array(shapely.simplify(g, .25).exterior.coords)[:-1]); n = len(P); E = 12.4
    for i in range(n):
        a, b = P[i], P[(i+1) % n]; L = np.hypot(*(b-a))
        if L < .1: continue
        W = [(q0, q1, .9, 4.6, .35, c["sash"], "r" if L > 9 else "") for q0, q1 in bays(L, 3.9, 1.7, .5)]+[(q0, q1, 6.8, 9.9, .30, c["sash"], "") for q0, q1 in bays(L, 3.9, 1.6, .5)] if L > 3 else []; fwall(p, a, b, -2, E, W, B, S, 0, S); t = (b-a)/L; e = Frame((a+b)/2, t)
        for q0, q1, y0, y1, *_ in W:
            if y0 > 6: box(d, Frame(a+t*(q0+q1)/2, t), 0, .0, y1, y1+.42, (q1-q0)/2+.22, .10, S, S, S); box(d, Frame(a+t*(q0+q1)/2, t), 0, .0, y0-.22, y0, (q1-q0)/2+.18, .14, S, S, S)
    for y0, y1, o in ((-2, .8, .14), (5.4, 5.9, .16), (10.8, 11.1, .08), (E-.75, E, .42)): band(p, P, y0, y1, o, S)
    band(p, P, E, E+.9, -.05, B); band(p, P, E+.9, E+1.1, .05, S); q = g.buffer(-1.4, join_style="mitre")
    # 물매 낮은 동판 지붕
    top = q.buffer(-5.0, join_style="mitre"); 
    for z in shapely.get_parts(q): lid(p, z, E+.5, c["roofc"])
    x0, z0, x1, z1 = g.bounds; f = Frame((0, 0), (0, 1), (1, 0)); mids = shapely.get_parts(g.intersection(shapely.box(x0-1, -3, x1+1, 21))); PP = np.array(g.exterior.coords); far = PP[PP[:, 0] > x1-1.0]; zc = (far[:, 1].min()+far[:, 1].max())/2; hw = (far[:, 1].max()-far[:, 1].min())/2; f = Frame((x1, zc), (0, -1), (1, 0))
    for s, rng_ in ((-1, (z0+3, zc-hw-1.5)), (1, (zc+hw+1.5, z1-3))): L = abs(rng_[1]-rng_[0]); e = Frame(((x0+6.5), (rng_[0]+rng_[1])/2), (0, 1), (1, 0)); gable(p, e, -L/2, L/2, 5.2, E+.6, E+3.4, c["copperg"], S, .3)
    # 가운데 덩어리: 반원 창, 돌 모서리, 작은 탑 넷
    Hm = 17.4; dp = 19.0; M4 = ccw(np.array(f.ring([(-hw, .25), (hw, .25), (hw, -dp), (-hw, -dp)])))
    for i in range(4):
        a, b = M4[i], M4[(i+1) % 4]; L = np.hypot(*(b-a)); o = np.array([(b-a)[1], -(b-a)[0]])/L; fr = o@f.b > .9
        W = [(L/2-4.6, L/2+4.6, 7.2, 13.6, .9, c["sash"], "r")]+[(L/2+s*(hw-1.55)-.6, L/2+s*(hw-1.55)+.6, 7.6, 11.2, .4, c["sash"], "r") for s in (-1, 1)]+[(L/2+k*3.1-1.15, L/2+k*3.1+1.15, 0, 4.4, 1.2, c["gdark"], "") for k in (-1, 0, 1)] if fr else ([(L/2-3.2, L/2+3.2, 12.9, 16.0, .6, c["sash"], "r")] if o@f.b > -.9 else []); fwall(p, a, b, -2 if fr else E-1, Hm, W, B, S, 0, S); t = (b-a)/L
        if fr:
            for k in np.linspace(-3, 3, 5): box(d, Frame((a+b)/2+t*k*1.05-o*.75, t), 0, 0, 7.2, 13.0, .10, .12, S)
            for y in (9.0, 10.8): box(d, Frame((a+b)/2-o*.75, t), 0, 0, y, y+.16, 4.5, .12, S, S, S)
            for s in (-1, 1): box(p, Frame((a+b)/2+t*s*(hw-.45)+o*.1, t), 0, 0, -2, Hm, .45, .35, S, S)
            box(p, Frame((a+b)/2+o*2.0, t), 0, 0, 4.7, 5.2, 5.8, 2.1, S, S, c["soffit"]); [lathe(p, tuple((a+b)/2+t*k+o*3.6), [(.34, -1), (.34, 4.7)], S, 14) for k in (-5.2, -1.7, 1.7, 5.2)]
    for y0, y1, o in ((14.6, 14.95, .10), (Hm-.7, Hm, .40)): band(p, M4, y0, y1, o, S)
    lid(p, shapely.Polygon(M4), Hm-.1, c["roofc"]); band(p, M4, Hm, Hm+.8, -.1, B)
    for su in (-1, 1):
        for w_ in (-1.4, -dp+1.4):
            q = tuple(f(su*(hw-1.3), w_)); lathe(p, q, [(1.15, Hm), (1.15, Hm+2.6), (1.35, Hm+2.7), (1.35, Hm+3.0)], S, 8, 10, np.pi/8, 2*np.pi+np.pi/8); lathe(p, q, [(1.2*np.cos(t), Hm+3.0+1.3*np.sin(t)) for t in np.linspace(0, 1.5, 8)], c["copperg"], 20, 40); lathe(d, q, [(.10, Hm+4.2), (.05, Hm+5.4)], c["copperg"], 8)
            [box(d, Frame(np.array(q)+1.12*np.array([np.cos(t), np.sin(t)]), (-np.sin(t), np.cos(t))), 0, 0, Hm+.6, Hm+2.3, .26, .08, c["dark"]) for t in np.arange(8)*np.pi/4]
    # 돔: 모난 북통, 시계, 줄무늬 동판
    q = f(0, -dp/2+1); D4 = 6.9; e = Frame(q, f.a, f.b); dq = ccw(np.array(e.ring([(-D4, D4), (D4, D4), (D4, -D4), (-D4, -D4)])))
    for i in range(4): a, b = dq[i], dq[(i+1) % 4]; L = 2*D4; fwall(p, a, b, Hm-.3, 20.9, [(L/2-2.6, L/2+2.6, 17.9, 20.4, .6, c["sash"], "r")], S, S, 0)
    band(p, dq, 20.5, 20.95, .35, S); lid(p, shapely.Polygon(dq), 20.95, S); R = 6.9; pr = [(R*np.cos(t), 20.95+6.0*np.sin(t)) for t in np.linspace(.0, 1.36, 14)]; lathe(p, tuple(q), pr, c["copperg"], 48, 40)
    for i in range(24): t = i*np.pi/12; tube(d, [[q[0]+(r+.03)*np.cos(t), y, q[1]+(r+.03)*np.sin(t)] for r, y in pr[::2]], .09, c["copperg"], 5)
    lathe(p, tuple(q), [(1.7, 26.5), (1.7, 28.4), (1.95, 28.5), (1.95, 28.7), (1.2, 29.6), (.1, 30.2)], c["copperg"], 16, 30); lathe(d, tuple(q), [(.09, 30.0), (.05, 32.4)], c["copperg"], 8)
    for k in (f.b, -f.b): a = q+k*(D4+.36); r_ = np.array([-k[1], k[0]]); 
    cq = f(0, .62); r_ = f.a*(1 if np.cross([f.a[0], 0, f.a[1]], [0, 1, 0])@np.array([f.b[0], 0, f.b[1]]) > 0 else -1); V = lambda r, y0, k: [[cq[0]+f.b[0]*k+r_[0]*r*np.cos(t), y0+r*np.sin(t), cq[1]+f.b[1]*k+r_[1]*r*np.cos(t)] for t in np.arange(24)*np.pi/12]
    for r, k, m in ((1.05, .02, S), (.88, .06, c["clockf"])):
        v = V(r, 15.75, k)
        for i in range(24): T = np.array([[cq[0]+f.b[0]*k, 15.75, cq[1]+f.b[1]*k], v[i], v[(i+1) % 24]]); T = T[::-1] if np.cross(T[1]-T[0], T[2]-T[0])@np.array([f.b[0], 0, f.b[1]]) < 0 else T; p.tris(T[None], m, np.zeros((1, 3, 2)), 10)
    e = Frame(cq+f.b*.09, r_, f.b); box(d, e, 0, 0, 15.7, 16.35, .035, .02, c["dark"], c["dark"], c["dark"]); box(d, e, .24, 0, 15.72, 15.79, .26, .02, c["dark"], c["dark"], c["dark"])
    bl = [([tuple(np.array(v)+O) for v in ccw(np.array(h.exterior.coords)[:-1])], -3, E+1) for h in shapely.get_parts(shapely.constrained_delaunay_triangles(shapely.simplify(g, .6)))]; return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=bl+[([tuple(v+O) for v in M4], 0, Hm+1), ([tuple(v+O) for v in dq], Hm, 27)], gone=[])

@make
def seokjojeon():
    """석조전(1910): 54 x 31, 높이 17.5의 신고전주의 화강암 건물. 앞과 양옆에 이오니아식 기둥 회랑, 가운데 박공 현관. 앞은 남쪽"""
    O = np.array([4394., -4541.]); c = C; p, d = Part(), Part(); S, K = c["stonew"], c["stoneg"]; f = Frame((0, 0), (.9998, -.018), (.018, .9998)); hx, z0, z1 = 26.6, -15.6, 11.6; y1, y2, y3 = 3.2, 11.8, 14.9; bx, bw = 22.8, 7.9
    prism(p, rect(f, -hx, hx, z0, z1), -2, y1-.4, K, None, None, f); prism(p, rect(f, -hx-.2, hx+.2, z0-.2, z1+.2), y1-.4, y1, S, S, S, f)
    body = ccw(np.array(rect(f, -bx, bx, z0+.3, bw).exterior.coords)[:-1])
    for i in range(4): a, b = body[i], body[(i+1) % 4]; L = np.hypot(*(b-a)); fwall(p, a, b, y1, y2+1.2, [(q0, q1, y1+.9, y1+4.0, .35, c["sash"], "") for q0, q1 in bays(L, 3.6, 1.5, .6)]+[(q0, q1, y1+5.4, y1+7.6, .30, c["sash"], "") for q0, q1 in bays(L, 3.6, 1.4, .6)], S, S)
    def shaft(u, w, y0, yt, r=.46):
        q = tuple(f(u, w)); box(p, f, u, w, y0, y0+.28, r+.22, r+.22, S, S); lathe(p, q, [(r+.16, y0+.28), (r+.18, y0+.40), (r+.05, y0+.52), (r, y0+.62), (r*.99, y0+3), (r*.86, yt-.62), (r*.96, yt-.55)], S, 20, 40)
        for s in (-1, 1): lathe_h(d, f, u+s*(r*.92), w, yt-.44, r*.50, r*.98, S)   # 소용돌이 기둥머리
        box(p, f, u, w, yt-.24, yt, r+.18, r+.18, S, S, S)
    def lathe_h(p_, f_, u, w, y, r, half, m):
        for i in range(12):
            t0, t1 = i*np.pi/6, (i+1)*np.pi/6; a = [f_(u+r*np.cos(t), w+k*half, y+r*np.sin(t)) for k, t in ((-1, t0), (1, t0), (1, t1), (-1, t1))]; nn = f_.a*np.cos((t0+t1)/2); quad(p_, *a, m, [(0, 0), (1, 0), (1, .2), (0, .2)], [nn[0], np.sin((t0+t1)/2), nn[1]], 40)
            for k in (-1, 1): T = np.array([f_(u, w+k*half, y), f_(u+r*np.cos(t0), w+k*half, y+r*np.sin(t0)), f_(u+r*np.cos(t1), w+k*half, y+r*np.sin(t1))]); n_ = np.cross(T[1]-T[0], T[2]-T[0]); T = T[::-1] if n_@np.array([f_.b[0]*k, 0, f_.b[1]*k]) < 0 else T; p_.tris(T[None], m, np.zeros((1, 3, 2)), 10)
    ww = z1-.9
    for s in (-1, 1): [shaft(s*u, ww, y1, y2) for u in np.linspace(10.0, hx-1.0, 6)]; [shaft(s*(hx-1.0), w, y1, y2) for w in np.linspace(ww, z0+1.4, 9)[1:]]
    # 처마 도리와 난간
    for y0_, y1_, o in ((y2, y2+.9, 0.), (y2+.9, y2+1.35, .25), (y2+1.35, y2+1.6, .55)): prism(p, rect(f, -hx+.35-o, hx-.35+o, z0-.1, z1-.35+o), y0_, y1_, S, S, S, f)
    for s in (-1, 1): box(p, f, s*(hx-.7), (z0+z1)/2, y2+1.6, y2+2.7, .22, (z1-z0)/2-.6, S, S)
    for a, b in ((-hx+.7, -8.4), (8.4, hx-.7)):
        box(p, f, (a+b)/2, z1-.75, y2+2.5, y2+2.7, (b-a)/2, .24, S, S, S); box(p, f, (a+b)/2, z1-.75, y2+1.6, y2+1.8, (b-a)/2, .24, S, S, S)
        for u in np.arange(a+.3, b, .42): lathe(d, tuple(f(u, z1-.75)), [(.08, y2+1.8), (.13, y2+2.0), (.06, y2+2.35), (.09, y2+2.5)], S, 8)
    prism(p, rect(f, -bx+1, bx-1, z0+1, bw-1), y2+1.2, y3+1.1, S, c["roofc"], None, f); prism(p, rect(f, -bx+.7, bx-.7, z0+.7, bw-.7), y3+.8, y3+1.1, S, S, S, f); gable(p, Frame(f(0, -4), f.a, f.b), -bx+2, bx-2, 8.0, y3+1.1, y3+3.2, c["copperg"], S, .2)
    # 현관: 기둥 여섯, 박공, 층계
    zp = z1+3.1; prism(p, rect(f, -8.2, 8.2, z1-.5, zp), -2, y1, K, S, None, f); [shaft(u, zp-.8, y1, y2, .48) for u in np.linspace(-7.2, 7.2, 6)]; [shaft(s*7.2, z1+.3, y1, y2, .48) for s in (-1, 1)]
    for y0_, y1_, o in ((y2, y2+.9, 0.), (y2+.9, y2+1.35, .2)): prism(p, rect(f, -8.0-o, 8.0+o, z1-1, zp-.2+o), y0_, y1_, S, S, S, f)
    g1 = Frame(f(0, 0), f.b, f.a); gable(p, g1, z1-3, zp-.1, 8.2, y2+1.35, y2+4.3, S, S, .3, (False, True)); box(p, f, 0, zp-.55, y2+1.35, y2+1.6, 8.6, .75, S, S, S)
    n = 18
    for i in range(n): box(p, f, 0, zp+.36*(i+.5), -2, y1-(i+1)*y1/n, 5.2, .19, c["stair"], c["stair"])
    for s in (-1, 1): box(p, f, s*5.9, zp+.18*n, -2, y1-.6, .65, .18*n+.1, S, S); box(p, f, s*5.9, zp+.36*n+.4, -2, 1.5, .95, .95, S, S)
    for i in range(5): u = -7.2+14.4*(i+.5)/5; box(d, f, u, bw+.06, y1, y1+4.3 if i % 2 == 0 else y1+3.6, .95, .10, c["doorw"] if i == 2 else c["sash"])
    r_ = lambda a: [tuple(np.array(q)+O) for q in ccw(np.array(a.exterior.coords)[:-1])]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[(r_(rect(f, -hx, hx, z0, z1)), -3, y1), (r_(rect(f, -8.2, 8.2, z1-.5, zp)), -3, y1), (r_(rect(f, -bx, bx, z0, bw)), 0, y3+2), (r_(rect(f, -hx, hx, z0, z1)), y2, y2+1.6)]+[(r_(rect(f, -5.2, 5.2, zp+1.08*i, zp+1.08*(i+1))), -3, y1*(1-(i+1)/7+.07)) for i in range(6)], gone=[], clear=[tuple(pick(4395.3, -4520.9, 41, "building_part").representative_point().coords[0]), (4394.8, -4524.1)])
