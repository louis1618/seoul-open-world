"""현대 건축과 큰 돌집. 자리와 윤곽은 지도, 치수는 알려진 값과 짐작 (사진과 대조하지 못함). 19_landmarks.py가 같은 이름 공간에서 읽는다"""
col("finglass", .105, .120, .125, 0, 63); col("graym", .245, .240, .225, .55, 2); col("domeb", .085, .110, .105, .25, 4); col("paleg", .150, .200, .235, 0, 12); col("silverg", .215, .265, .300, 0, 10); col("finw", .74, .74, .72, .35); col("redst", .60, .055, .025, .45); col("beigep", .520, .465, .385, .50, 17); col("brown", .165, .120, .095, .30, 17); col("glassd", .040, .055, .065, 0, 5); col("wingu", .055, .160, .310, .55, 15); col("wingr", .420, .070, .045, .55, 15); col("wingy", .640, .400, .110, .55, 15); col("wingg", .080, .260, .170, .55, 15); col("wingw", .620, .610, .590, .50, 3); col("hatroof", .330, .335, .330, .25, 4); col("hatedge", .520, .500, .455, .55, 3); col("termc", .470, .440, .385, .30, 3); col("termd", .235, .220, .200, .10, 3); col("bronzeg", .120, .085, .055, 0, 10); col("letterw", .88, .88, .86, .95, 15); col("letterk", .035, .035, .038, .2); col("lettero", .75, .13, .03, .9, 15); col("musw", .505, .490, .450, .65, 17)
def Z_(g): return ccw(np.array(g.exterior.coords)[:-1])
def blk(g, O, y0, y1, tol=.5):
    """충돌용 기둥: 오목한 윤곽은 삼각형으로 쪼갠다"""
    g = shapely.simplify(g, tol); parts_ = [g] if g.convex_hull.area < g.area*1.015 else shapely.get_parts(shapely.constrained_delaunay_triangles(g)); return [([tuple(np.array(v)+O) for v in Z_(h)], y0, y1) for h in parts_ if h.area > .3]
def side(g, dirv, off=.0):
    """dirv 쪽을 보는 가장 긴 변: 가운데, 가로 방향(읽는 방향), 바깥, 길이"""
    P = Z_(g); best = None
    for a, b in zip(P, np.roll(P, -1, 0)):
        L = np.hypot(*(b-a)); 
        if L < 1: continue
        t = (b-a)/L; o = np.array([t[1], -t[0]]); k = L*max(o@np.asarray(dirv, float)/np.hypot(*dirv), 0)**4
        if best is None or k > best[0]: best = (k, (a+b)/2+o*off, np.array([o[1], -o[0]]), o, L, a, b)
    return best[1:]
def mullions(d, g, y0, y1, step, w, dep, m, rows=None, rm=None, rw=.12):
    """벽을 따라 세로 살(과 가로 띠)"""
    for a, b in zip(Z_(g), np.roll(Z_(g), -1, 0)):
        L = np.hypot(*(b-a)); 
        if L < 1: continue
        t = (b-a)/L; o = np.array([t[1], -t[0]]); n = max(1, round(L/step))
        for i in range(n+1): q = a+t*L*i/n+o*dep/2; box(d, Frame(q, t), 0, 0, y0, y1, w/2, dep/2, m)
        if rows is not None:
            for y in rows: box(d, Frame((a+b)/2+o*dep*.35, t), 0, 0, y, y+rw, L/2, dep*.35, rm, rm, rm)
def stonewin(p, d, g, y0, y1, rows, pitch, width, wallm, trim, glass, dep=.35, minl=3.0):
    """줄 맞춘 창이 난 돌벽. rows: (v0, v1, 꼴)"""
    P = Z_(g)
    for a, b in zip(P, np.roll(P, -1, 0)):
        L = np.hypot(*(b-a)); W = [(q0, q1, v0, v1, dep, glass, s) for v0, v1, s in rows for q0, q1 in bays(L, pitch, width, .5)] if L > minl else []; fwall(p, a, b, y0, y1, W, wallm, trim, 0, trim)
def hipped(p, g, y0, y1, inset, m, top=None, steps=6, curve=1.0):
    """처마에서 안쪽으로 솟는 지붕 (볼록한 정도 curve)"""
    k = np.linspace(0, 1, steps+1); last = g
    for i in range(steps):
        a, b = g.buffer(-inset*k[i], join_style="mitre"), g.buffer(-inset*k[i+1], join_style="mitre"); ya, yb = y0+(y1-y0)*k[i]**curve, y0+(y1-y0)*k[i+1]**curve
        if a.is_empty: break
        ring_ = a.difference(b) if not b.is_empty else a; da = lambda x, z, a=a, ya=ya, yb=yb, i=i: ya+(yb-ya)*np.clip(shapely.distance(shapely.points(np.stack([x, z], -1)), a.exterior if a.geom_type == "Polygon" else shapely.unary_union([q.exterior for q in a.geoms]))/(inset*(k[i+1]-k[i])), 0, 1); lid(p, ring_, da, m); last = b
    if not last.is_empty: lid(p, last, y1, m if top is None else top)

@make
def bokmuseum():
    """한국은행 화폐박물관(1912): 회색 화강암 2층, 처마 13, 앞쪽 두 모퉁이의 둥근 탑과 돔(24), 가운데 박공 현관. 앞은 동남쪽 분수대"""
    g = shapely.simplify(outline("한국은행 화폐박물관", 37.5621, 126.9805), .3); O = np.array([4950., -4057.]); g = shapely.transform(g, lambda q: q-O); c = C; p, d = Part(), Part(); S, K = c["graym"], c["stoneg"]; E = 13.0
    stonewin(p, d, g, -2, E, [(1.4, 4.9, "r"), (7.2, 10.6, "")], 3.8, 1.55, S, K, c["sash"]); P = Z_(g)
    for y0, y1, o in ((-2, .9, .18), (5.7, 6.25, .16), (E-.9, E, .5)): band(p, P, y0, y1, o, K)
    hipped(p, g.buffer(.35, join_style="mitre"), E, E+6.4, 5.4, c["domeb"], None, 5, .75)
    # 모퉁이 탑: 지도의 둥근 자리 둘
    m, r, o, L, a, b = side(g, (.7, .7)); hull = g.convex_hull; far = [q for q in P]; ends = sorted(far, key=lambda q: (q@r)); A = [ends[0], ends[-1]]; T = []
    import duckdb; from common import ll
    for (w,) in duckdb.connect().sql("select geometry from '/home/user/geo-raw/building_part.parquet' where bbox.xmin<126.9818 and bbox.xmax>126.9795 and bbox.ymin<37.5628 and bbox.ymax>37.5612").fetchall():
        q = shapely.transform(shapely.from_wkb(bytes(w)), lambda v: np.stack(ll(v[:, 0], v[:, 1]), 1)-O); q = shapely.Polygon(q.exterior) if q.geom_type == "Polygon" else q
        if q.geom_type == "Polygon" and 4*np.pi*q.area/q.length**2 > .93 and 18 < q.area < 90 and g.buffer(3).contains(q.centroid): cc = np.array(q.centroid.coords[0]); (T.append((cc, np.sqrt(q.area/np.pi))) if all(np.hypot(*(cc-t[0])) > 4 for t in T) else None)
    print("탑", [(np.round(t[0]+O, 1).tolist(), round(t[1], 1)) for t in T])
    for q, r_ in T:
        r_ = max(r_, 3.4); n = 24; lathe(p, tuple(q), [(r_+.25, -2), (r_+.25, .9), (r_, 1.0), (r_, 5.7), (r_+.18, 5.8), (r_+.18, 6.25), (r_, 6.3), (r_, E+.1), (r_+.5, E+.4), (r_+.5, E+.8), (r_*.96, E+1.0), (r_*.96, E+3.6), (r_+.35, E+3.9), (r_+.35, E+4.3)], S, 32); lathe(p, tuple(q), [((r_+.2)*np.cos(t)**.85, E+4.3+(r_*1.18)*np.sin(t)) for t in np.linspace(0, 1.42, 12)], c["domeb"], 32, 40); y = E+4.3+r_*1.17; lathe(p, tuple(q), [(.62, y-.1), (.62, y+1.3), (.8, y+1.4), (.1, y+2.4), (.05, y+4.2)], c["domeb"], 14, 40)
        for i in range(8):
            t = i*np.pi/4; u = np.array([np.cos(t), np.sin(t)]); e = Frame(q+u*(r_+.02), (-u[1], u[0]))
            for v0, v1 in ((1.6, 4.8), (7.4, 10.6), (E+1.4, E+3.2)): box(d, e, 0, 0, v0, v1, .52, .10, c["sash"]); box(d, e, 0, 0, v1, v1+.3, .72, .16, K, K, K); box(d, e, 0, 0, v0-.2, v0, .68, .18, K, K, K)
    f = Frame(m, r, o); w = 6.2; box(p, f, 0, .6, -2, E+.6, w, 1.8, S, K); g1 = Frame(m, o, r); gable(p, g1, -5.5, 2.4, w+.3, E+.6, E+3.6, c["domeb"], K, .25, (False, True))
    for s in (-3, -1, 1, 3): lathe(p, tuple(f(s*1.75, 3.2)), [(.52, -1), (.52, .5), (.40, .7), (.36, 4.9), (.5, 5.1)], K, 14)
    box(p, f, 0, 3.0, 5.1, 6.0, 6.0, .9, K, K, c["soffit"]); [box(d, f, u, 2.42, .3, 4.4, .85, .06, c["doorw"]) for u in (-3.5, 0, 3.5)]; [box(d, f, u, 2.42, 7.0, 11.2, .8, .06, c["sash"]) for u in (-3.5, 0, 3.5)]
    [box(p, f, 0, 4.2+.38*i, -2, .30-.15*i, 5.6, .38, c["stair"], c["stair"]) for i in range(4)]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -3, E+2)+[([tuple(q+np.array([np.cos(t), np.sin(t)])*r_+O) for t in np.arange(8)*np.pi/4], -3, E+7) for q, r_ in T], gone=[])

@make
def shinsegae():
    """신세계 본점: 더 리저브(1930, 옛 미쓰코시, 25 m)는 길 쪽 벽이 통째로 전광판, 더 헤리티지(1935, 옛 제일은행, 30 m)는 네 기둥의 화강암 앞면, 디 에스테이트(19층, 90 m)는 볕에 밝은 유리와 돌"""
    la, lo = 37.5608, 126.9812; O = np.array([4980., -3915.]); mv = lambda n: shapely.simplify(shapely.transform(outline(n, la, lo), lambda q: q-O), .2); R, Hh, E = mv("신세계백화점 본점 더 리저브"), mv("신세계백화점 본점 더 헤리티지"), mv("신세계백화점 본점 디 에스테이트"); c = C; p, d = Part(), Part()
    # 더 리저브
    H = 22.5; stonewin(p, d, R, -2, H, [(1.0, 4.4, ""), (6.6, 9.6, ""), (11.0, 14.0, ""), (15.6, 18.6, "r")], 4.2, 2.0, c["beigep"], c["stoneg"], c["sash"], .3); P = Z_(R)
    for y0, y1, o in ((5.0, 5.7, .35), (19.6, 20.1, .2), (H-.8, H, .55)): band(p, P, y0, y1, o, c["stoneg"])
    lid(p, R, H, c["roofc"]); band(p, P, H, H+1.1, -.1, c["beigep"]); box(p, Frame(np.array(R.centroid.coords[0])), 0, 0, H, H+3.4, 9, 6, c["beigep"], c["roofc"])
    q = R.buffer(.55, join_style="mitre"); Q = Z_(q)
    for a, b in zip(Q, np.roll(Q, -1, 0)):
        L = np.hypot(*(b-a)); t = (b-a)/max(L, 1e-6); o = np.array([t[1], -t[0]])
        if L > .4 and o@np.array([.45, -.89]) > .35: wall(p, [a, b], 5.8, 21.4, c["led"], closed=False); wall(p, [a, b], 5.5, 5.8, c["dark"], closed=False); wall(p, [a, b], 21.4, 21.7, c["dark"], closed=False)
    # 더 헤리티지: 북쪽 앞면의 기둥
    H2 = 26.5; stonewin(p, d, Hh, -2, H2, [(1.2, 5.2, "r"), (8.0, 11.4, ""), (13.0, 16.4, ""), (18.0, 21.0, "")], 4.4, 1.9, c["musw"], c["stoneg"], c["sash"], .4); P = Z_(Hh)
    for y0, y1, o in ((-2, 1.0, .2), (6.6, 7.3, .3), (22.4, 23.6, .35), (23.6, 24.2, .8), (H2-.5, H2, .25)): band(p, P, y0, y1, o, c["stoneg"])
    lid(p, Hh, H2, c["roofc"]); m, r, o, L, *_ = side(Hh, (.1, -1)); f = Frame(m, r, o); box(p, f, 0, .5, 6.6, 7.4, 12.6, 1.6, c["stoneg"], c["stoneg"], c["soffit"]); box(p, f, 0, .5, 21.4, 24.2, 12.6, 1.7, c["musw"], c["stoneg"], c["soffit"])
    for u in (-9.6, -3.2, 3.2, 9.6): lathe(p, tuple(f(u, 1.1)), [(1.05, 7.4), (1.05, 7.8), (.86, 8.1), (.84, 12), (.72, 20.2), (.92, 20.6), (1.05, 21.0), (1.05, 21.4)], c["musw"], 24, 40)
    box(p, f, 0, .5, 24.2, 28.2, 13.2, 1.2, c["musw"], c["stoneg"]); letters(p, "SHINSEGAE", (*[f(0, 1.75)[0], 25.6], f(0, 1.75)[1]), [o[1], -o[0]], 1.4, .2, c["letterw"])
    # 디 에스테이트
    H3 = 86.0; low = E; prism(p, E, -2, 9.5, c["glassd"]); band(p, Z_(E), 9.5, 11.2, .5, c["stripw"]); stonewin(p, d, E, 11.2, 62, [(y, y+2.6, "") for y in np.arange(13, 60, 4.3)], 6.2, 3.6, c["beigep"], c["stripw"], c["sash"], .35); band(p, Z_(E), 61, 62.4, .3, c["stripw"]); lid(p, E, 62.3, c["roofc"]); U = E.buffer(-6.0, join_style="round"); prism(p, U, 62.3, H3, c["paleg"]); band(p, Z_(U), H3-.6, H3+1.4, .3, c["stripw"]); lid(p, U, H3+1.2, c["roofc"]); mullions(d, E, 11.2, 61, 6.2, .5, .35, c["stripw"])
    m, r, o, L, *_ = side(E, (.1, -1)); f = Frame(m, r, o); letters(p, "SHINSEGAE", (f(0, .7)[0], 56.4, f(0, .7)[1]), [o[1], -o[0]], 3.4, .4, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(R, O, -3, H)+blk(Hh, O, -3, H2)+blk(E, O, -3, 62)+blk(U, O, 50, H3), gone=[])

@make
def lottehq():
    """소공동 롯데타운: 롯데백화점 본점(저층 14층 흰 벽과 전광판), 롯데호텔 서울(37층 150 m, 갈색 돌과 줄창), 신관 높은 동(147 m)"""
    la, lo = 37.5648, 126.9815; O = np.array([5010., -4390.]); mv = lambda g: shapely.simplify(shapely.transform(g, lambda q: q-O), .3); D, Ht = mv(outline("롯데백화점", la, lo)), mv(outline("롯데호텔서울", la, lo)); T = mv(outline_part(5048, -4357, 2022)); c = C; p, d = Part(), Part(); H = 52.0
    prism(p, D, -2, 7.5, c["mallg"]); band(p, Z_(D), 7.5, 9.3, .7, c["finw"]); stonewin(p, d, D, 9.3, H, [(y, y+2.2, "") for y in np.arange(12, 47, 8.4)], 9.0, 5.6, c["stripw"], c["finw"], c["sash"], .3, 12); band(p, Z_(D), H-1.4, H, .4, c["finw"]); lid(p, D, H, c["roofc"]); mullions(d, D, 9.3, H-1.4, 1.5, .22, .22, c["stripw"])
    for v in ((1, .1), (.2, -1)):
        m, r, o, L, *_ = side(D, v); f = Frame(m, r, o); w = min(L*.32, 15); box(p, f, 0, .5, 16, 38, w+.5, .45, c["dark"], c["dark"], c["dark"]); q = [f(-w, 1.0), f(w, 1.0)]; q = q if np.array([(q[1]-q[0])[1], -(q[1]-q[0])[0]])@o > 0 else q[::-1]; wall(p, q, 16.5, 37.5, c["led"], closed=False); letters(p, "롯데백화점", (f(0, .6)[0], 43.4, f(0, .6)[1]), [o[1], -o[0]], 3.2, .4, c["redl"])
    P = Z_(T); stonewin(p, d, T, H, 146, [(y, y+2.0, "") for y in np.arange(H+3, 142, 3.7)], 3.0, 2.1, c["musw"], c["stripw"], c["sash"], .25); lid(p, T, 146, c["roofc"]); band(p, P, 145, 147.4, .15, c["stripw"]); box(p, Frame(np.array(T.centroid.coords[0]), (.94, .34)), 0, 0, 146, 151, 9, 6, c["stripw"], c["roofc"]); m, r, o, L, *_ = side(T, (.2, 1)); letters(p, "LOTTE", (m[0]+o[0]*.3, 142.6, m[1]+o[1]*.3), [o[1], -o[0]], 3.0, .35, c["redl"])
    P = Z_(Ht); stonewin(p, d, Ht, 10, 143, [(y, y+2.1, "") for y in np.arange(13, 140, 3.55)], 3.2, 2.4, c["brown"], c["termd"], c["sash"], .3); prism(p, Ht, -2, 10, c["glassd"]); band(p, P, 9.2, 10.4, .5, c["musw"]); lid(p, Ht, 143, c["roofc"]); band(p, P, 140, 144.6, .2, c["brown"]); box(p, Frame(np.array(Ht.centroid.coords[0])), 0, 0, 143, 150, 16, 7, c["brown"], c["roofc"]); mullions(d, Ht, 10, 140, 3.2, .4, .3, c["brown"])
    for v in ((0, -1), (0, 1)): m, r, o, L, *_ = side(Ht, v); letters(p, "LOTTE HOTEL", (m[0]+o[0]*.4, 141.2, m[1]+o[1]*.4), [o[1], -o[0]], 2.6, .35, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(D, O, -3, H)+blk(T, O, 30, 146)+blk(Ht, O, -3, 143), gone=[])

@make
def peacegate():
    """올림픽공원 세계평화의문(1988, 김중업): 너비 62, 높이 24. 네 다리에 얹힌 두 날개 지붕이 밖으로 갈수록 솟고, 아랫면에 사신도 빛깔을 칠했다. 앞뒤로 탈을 쓴 돌기둥이 늘어선다"""
    O = np.array([16861., 780.]); g = shapely.transform(outline("올림픽공원 세계평화의문", 37.5186, 127.1155), lambda q: q-O); c = C; p, d = Part(), Part(); r = np.array(g.minimum_rotated_rectangle.exterior.coords)[:4]; e0, e1 = r[1]-r[0], r[2]-r[1]; a = e0 if np.hypot(*e0) > np.hypot(*e1) else e1; a = a/np.hypot(*a); cc = np.array(g.minimum_rotated_rectangle.centroid.coords[0]); P = np.array(g.exterior.coords)[:-1]; f = Frame(cc, a); U = (P-cc)@f.a; W = (P-cc)@f.b; hu, hw = np.ptp(U)/2, np.ptp(W)/2; print("평화의문", round(hu*2, 1), round(hw*2, 1))
    lo_, hi_ = (hw, hu) if hu > hw else (hu, hw); hw = min(hu, hw); hu = max(np.ptp(U), np.ptp(W))/2
    n, k = 56, 40; top = lambda t: 13.2+10.8*t**1.7; und = lambda t: 11.4+10.6*t**1.55   # t: 가운데 0 → 끝 1
    half = lambda t: hw*(.62+.38*t**1.6)   # 끝으로 갈수록 넓어지고
    for s in (-1, 1):
        t = np.linspace(0, 1, n+1); v = np.linspace(-1, 1, k+1); TT, V = np.meshgrid(t, v, indexing="ij"); uo = s*(1.6+(hu-1.6)*TT-3.6*TT**3*(1-V**2)*1.0); w = V*half(TT); yt = top(TT)+.9*np.abs(V)**2.2*(.4+TT); yu = und(TT)+.7*np.abs(V)**2*(.3+TT); T3 = np.stack([f(uo, w)[..., 0], yt, f(uo, w)[..., 1]], -1); B3 = np.stack([f(uo, w)[..., 0], yu, f(uo, w)[..., 1]], -1); UV = np.stack([uo, w], -1)
        grid(p, T3, UV, c["hatroof"], [0, 1, 0], 50); 
        # 아랫면: 네 빛깔의 구름과 네 신. 폭마다 휘어진 띠
        cols = [c["wingu"], c["wingr"], c["wingy"], c["wingg"], c["wingw"]]
        for i in range(n):
            for j in range(k):
                z = (i*.20+1.9*np.sin(j*.21+s*.7+i*.062)+1.1*np.sin(i*.13-j*.33)+7) % 5; m_ = cols[int(z)]; q = [B3[i, j], B3[i+1, j], B3[i+1, j+1], B3[i, j+1]]; quad(p, *q, m_, [UV[i, j], UV[i+1, j], UV[i+1, j+1], UV[i, j+1]], [0, -1, 0], 40)
        for j, sg in ((0, -1), (k, 1)): q = np.stack([B3[:, j], T3[:, j]]); grid(p, q, np.stack([np.stack([uo[:, j], yu[:, j]], -1), np.stack([uo[:, j], yt[:, j]], -1)]), c["wingw"], [f.b[0]*sg, 0, f.b[1]*sg], 40)
        for i, sg in ((n, s), (0, -s)): q = np.stack([B3[i], T3[i]]); grid(p, q, np.stack([np.stack([w[i], yu[i]], -1), np.stack([w[i], yt[i]], -1)]), c["wingw"], [f.a[0]*sg, 0, f.a[1]*sg], 40)
        # 다리: 아래가 두껍고 위로 휘어 벌어지는 벽 기둥 둘
        for sw in (-1, 1):
            R_ = []
            for y in np.linspace(-1, 1, 12):
                h = (y+1)/2; Y = 12.2*h; b = 1+.9*(1-h)**3+.7*h**5; u0, u1 = s*(8.4-2.0*b), s*(8.4+3.6*b+1.6*h**2); wc = sw*(5.2+.6*h**2); R_.append((Y-.6, f.ring([(u0, wc-1.35*b), (u1, wc-1.35*b), (u1, wc+1.35*b), (u0, wc+1.35*b)])))
            loft(p, R_, c["granite"], smooth=30)
        box(p, f, s*9.5, 0, 9.6, 12.4, 5.4, 6.2, c["granite"], c["granite"], c["wingu"])
    box(p, f, 0, 0, 10.6, 12.0, 3.4, 5.2, c["granite"], c["granite"], c["wingr"])
    prism(p, rect(f, -hu*.62, hu*.62, -hw*.72, hw*.72), -2, .25, c["granite"], c["pavw"], None, f); prism(p, rect(f, -2.0, 2.0, -2.0, 2.0), .2, .95, c["dark"], c["dark"], None, f); lathe(p, tuple(cc), [(.9, .95), (1.1, 1.25), (.75, 1.3)], c["bronze"], 24)
    for s in (-1, 1):   # 탈을 쓴 열주
        for i in range(15):
            q = f(s*(7.5+2.9*i) if False else (-20.3+2.9*i), s*(hw+9+.012*(i-7)**2*3)); lathe(d, tuple(q), [(.42, -1), (.42, .3), (.30, .45), (.28, 3.3), (.42, 3.45), (.42, 3.6)], c["granite"], 12); lathe(d, tuple(q), [(.05, 3.6), (.34, 3.75), (.42, 4.15), (.33, 4.6), (.06, 4.78)], [c["wingr"], c["wingy"], c["wingw"], c["bronze"]][i % 4], 12, 40)
    B = [([tuple(np.array(v)+O) for v in f.ring([(s*4.5, sw*5.6-2.4), (s*14.0, sw*5.6-2.4), (s*14.0, sw*5.6+2.4), (s*4.5, sw*5.6+2.4)])], -3, 12) for s in (-1, 1) for sw in (-1, 1)]+[([tuple(np.array(v)+O) for v in f.ring([(s*2, -hw*.7), (s*hu*.98, -hw), (s*hu*.98, hw), (s*2, hw*.7)])], 14, 20) for s in (-1, 1)]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[(16861, 780)])

@make
def natmuseum():
    """국립중앙박물관(2005): 길이 404, 높이 43. 성벽 같은 긴 화강암 벽을 가운데의 열린마당이 가른다. 열린마당은 북쪽 남산을 액자처럼 담는다. 동쪽 덩어리에 둥근 으뜸홀"""
    O = np.array([4911., 176.]); g = shapely.transform(outline("국립중앙박물관", 37.5240, 126.9803), lambda q: q-O); g = shapely.simplify(g, .4); c = C; p, d = Part(), Part(); r = np.array(g.minimum_rotated_rectangle.exterior.coords)[:4]; e = r[1]-r[0] if np.hypot(*(r[1]-r[0])) > np.hypot(*(r[2]-r[1])) else r[2]-r[1]; a = e/np.hypot(*e); a = a if a[0] > 0 else -a; f = Frame((0, 0), a); S = c["musw"]; H = 24.0
    print("박물관", np.round(np.array(shapely.transform(g, lambda q: np.stack([q@f.a, q@f.b], 1)).bounds), 1)); b = shapely.transform(g, lambda q: np.stack([q@f.a, q@f.b], 1)).bounds; u0, u1 = -52.0, -8.0   # 열린마당
    gap = rect(f, u0, u1, -200, 200); W_, E_ = [max(shapely.get_parts(q), key=lambda v: v.area) for q in (g.intersection(rect(f, -400, u0, -200, 200)), g.intersection(rect(f, u1, 400, -200, 200)))]; mid = g.intersection(gap)
    for q, h in ((W_, H), (E_, H)):
        P = Z_(q)
        for a_, b_ in zip(P, np.roll(P, -1, 0)):
            L = np.hypot(*(b_-a_)); o = np.array([(b_-a_)[1], -(b_-a_)[0]])/L; W = []
            if L > 30: W = [(x-.55, x+.55, 6.0, 17.5, .7, c["gdark"], "") for x in np.arange(12, L-10, 13.0)]+[(x-4.0, x+4.0, .2, 3.6, 1.2, c["glassd"], "") for x in np.arange(18, L-16, 39.0)]
            punched(p, a_, b_, -3, h, [w[:6] for w in W], S)
        lid(p, q, h-1.0, c["roofc"]); band(p, P, h-.6, h, .15, c["stripw"]); q2 = q.buffer(-9, join_style="mitre")
        for z in shapely.get_parts(q2):
            if z.area > 80: prism(p, z, h-1, h+7.5, c["stripw"], c["hatroof"]); band(p, Z_(z), h+6.7, h+7.7, 1.2, c["finw"])
    # 열린마당: 깊은 지붕과 넓은 층계, 뒤로 트임
    prism(p, mid.buffer(.0), H-5.0, H+5.0, S, c["roofc"], c["soffit"]); bw = shapely.transform(mid, lambda q: np.stack([q@f.a, q@f.b], 1)).bounds; w0, w1 = bw[1], bw[3]
    prism(p, rect(f, u0, u1, w0-1, w1-10), -3, 4.6, S, c["pavw"], None, f)
    for i in range(24): box(p, f, (u0+u1)/2, w1-10+.42*(i+.5), -3, 4.6-4.6*(i+1)/24, (u1-u0)/2, .21, c["stair"], c["stair"])
    for x in np.linspace(u0+6, u1-6, 5): [lathe(p, tuple(f(x, w)), [(.75, 4.6), (.75, H-5)], S, 20) for w in (w0+3, w1-13)]
    q = f(46, (w0+w1)/2); lathe(p, tuple(q), [(23, H-1), (23, H+10.5), (24, H+10.8), (24, H+12)], S, 56, 20); lathe(p, tuple(q), [(23*np.cos(t), H+12+5.5*np.sin(t)) for t in np.linspace(0, 1.57, 10)], c["glassd"], 56, 40); [tube(d, [[q[0]+23.1*np.cos(t)*np.cos(k), H+12.05+5.5*np.sin(t), q[1]+23.1*np.cos(t)*np.sin(k)] for t in np.linspace(0, 1.5, 7)], .12, c["finw"], 5) for k in np.arange(24)*np.pi/12]
    # 거울못: 앞의 못과 정자는 지도에 있는 못을 쓴다
    m, r_, o, L, *_ = side(E_, f.b); letters(p, "국립중앙박물관", (m[0]-f.a[0]*60+o[0]*.2, 13.5, m[1]-f.a[1]*60+o[1]*.2), [o[1], -o[0]], 2.6, .3, c["letterk"])
    pav = shapely.transform(outline_part(4945, 268, 812, "building"), lambda q: q-O); prism(p, pav.buffer(-.8, join_style="mitre"), -2, 4.6, c["glassd"]); prism(p, pav.buffer(.8, join_style="mitre"), 4.6, 5.3, c["stripw"], c["roofc"], c["soffit"]); mullions(d, pav.buffer(-.8, join_style="mitre"), 0, 4.6, 1.8, .07, .12, c["finw"])   # 앞마당의 낮은 유리집
    B = blk(pav, O, -3, 5.3)+blk(W_, O, -4, H)+blk(E_, O, -4, H)+blk(mid, O, H-5, H+4)+[([tuple(np.array(v)+O) for v in f.ring([(u0, w0-1), (u1, w0-1), (u1, w1-10), (u0, w1-10)])], -4, 4.6)]+[([tuple(np.array(v)+O) for v in f.ring([(u0, w1-10+1.26*i), (u1, w1-10+1.26*i), (u1, w1-10+1.26*(i+1)), (u0, w1-10+1.26*(i+1))])], -4, 4.6-4.6*(i+.5)/8) for i in range(8)]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[(4945, 268), (4919, 275), (5018, 137), (5046, 121)])

@make
def amore():
    """아모레퍼시픽 본사(2017, 치퍼필드): 한 변 82~95, 높이 110의 흰 정육면체. 길고 짧은 흰 알루미늄 살이 벽을 덮고, 5·11·17층에 큰 구멍 정원 셋"""
    O = np.array([3900., -367.]); g = shapely.transform(outline("아모레퍼시픽 본사", 37.5288, 126.9687), lambda q: q-O); r = Z_(g.minimum_rotated_rectangle); c = C; p, d = Part(), Part(); H = 110.0; e = [np.hypot(*(np.roll(r, -1, 0)[i]-r[i])) for i in range(4)]; print("아모레", np.round(e, 1)); cc = r.mean(0); inn = shapely.Polygon(r).buffer(-.9, join_style="mitre"); hole = affinity.scale(shapely.Polygon(r), .33, .33); cut = {0: (18, 40), 1: (40, 62), 2: (62, 84)}   # 변마다 구멍의 높이
    Q = Z_(inn); fin = c["finw"]; gl = c["finglass"]
    for i in range(4):
        a, b = Q[i], Q[(i+1) % 4]; L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); h = cut.get(i); k = (L*.19, L*.81)
        punched(p, a, b, -2, H, [(k[0], k[1], h[0], h[1], 0, None)] if h else [], gl)
        if h:   # 안으로 뚫린 정원: 바닥의 나무, 천장, 옆벽
            dep = L*.33; A = lambda u, w: a+t*u-o*w; z = shapely.Polygon([A(k[0], 0), A(k[1], 0), A(k[1], dep), A(k[0], dep)]); lid(p, z, h[0], c["pavw"]); lid(p, z, h[1], c["soffit"], False)
            for q0, q1 in ((A(k[0], 0), A(k[0], dep)), (A(k[1], dep), A(k[1], 0)), (A(k[0], dep), A(k[1], dep))):
                n_ = np.array([(q1-q0)[1], -(q1-q0)[0]]); mid = A((k[0]+k[1])/2, dep/2); q = [q0, q1] if n_@(mid-(q0+q1)/2) > 0 else [q1, q0]; wall(p, q, h[0], h[1], gl, closed=False); LL = np.hypot(*(q1-q0)); tt = (q1-q0)/LL; oo = (mid-(q0+q1)/2); oo = oo/np.hypot(*oo); [box(d, Frame(q0+tt*x+oo*.25, tt), 0, 0, h[0], h[1], .09, .22, fin) for x in np.arange(.6, LL, 1.6)]
            for x in np.linspace(k[0]+5, k[1]-5, 6):
                for w in (dep*.3, dep*.68): q = A(x, w); tube(d, [[q[0], h[0], q[1]], [q[0]+.2, h[0]+5, q[1]]], .16, c["brown"], 6); [lathe(d, tuple(q+np.array(v)), [(.1, h[0]+y), (1.9, h[0]+y+1.0), (2.0, h[0]+y+2.0), (.9, h[0]+y+3.1), (.05, h[0]+y+3.4)], c["grass"], 9, 60) for v, y in (((0, 0), 4.6), ((1.2, .5), 3.7), ((-.9, -.8), 3.9))]
            for j in (1, 2, 3): u = k[0]+(k[1]-k[0])*j/4; q = A(u, 1.2); lathe(p, tuple(q), [(.75, h[0]), (.75, h[1])], c["finw"], 16)
            box(p, Frame(A((k[0]+k[1])/2, .15), t), 0, 0, h[0], h[0]+1.1, (k[1]-k[0])/2, .05, c["glassd"])
        # 세로 살: 높이마다 굵기와 어긋남이 다르다
        rng_ = np.random.default_rng(i); lv = np.r_[6.5, np.arange(18, 107, 11), H]
        for j in range(len(lv)-1):
            x = .4
            while x < L-.2:
                w_, dp = ((.40, .55), (.30, .42), (.52, .62))[rng_.integers(3)]; ins = h and lv[j] >= h[0]-.1 and lv[j+1] <= h[1]+.1 and k[0]-.1 < x < k[1]+.1
                if not ins:
                    pieces = [(lv[j], lv[j+1])]
                    if h and k[0]-.1 < x < k[1]+.1: pieces = [(s0, s1) for s0, s1 in ((lv[j], min(lv[j+1], h[0])), (max(lv[j], h[1]), lv[j+1])) if s1-s0 > .3]
                    for s0, s1 in pieces: box(d, Frame(a+t*x+o*dp/2, t), 0, 0, s0, s1, w_/2, dp/2, fin)
                x += .58+.42*rng_.random()
            y = lv[j]; seg = [(0, L)] if not (h and h[0] < y < h[1]) else [(0, k[0]), (k[1], L)]
            for s0, s1 in seg: box(p, Frame(a+t*(s0+s1)/2+o*.45, t), 0, 0, y-.35, y+.35, (s1-s0)/2+.4, .45, fin, fin, fin)
        for x in np.arange(L/16, L, L/8): lathe(p, tuple(a+t*x+o*.3), [(.62, -2), (.62, 6.2)], c["finw"], 16)
    lid(p, inn.difference(hole), H, c["roofc"]); prism(p, inn.buffer(1.0, join_style="mitre").difference(inn.buffer(-1.0, join_style="mitre")), H-.4, H+2.2, fin, fin); HP = Z_(hole)[::-1]; wall(p, HP, 18, H, gl, closed=True); lid(p, hole, 18, c["pavw"])
    B = [([tuple(np.array(v)+O) for v in Q], -3, 18), ([tuple(np.array(v)+O) for v in Q], 84, H)]
    for i in range(4):
        a, b = Q[i], Q[(i+1) % 4]; L = np.hypot(*(b-a)); t = (b-a)/L; o = np.array([t[1], -t[0]]); w = L*.32; h = cut.get(i); full = lambda x0, x1, y0, y1: ([tuple(v+O) for v in (a+t*x0, a+t*x1, a+t*x1-o*w, a+t*x0-o*w)], y0, y1)
        if h: B += [full(0, L*.19, 18, 84), full(L*.81, L, 18, 84)]+([full(L*.19, L*.81, 18, h[0])] if h[0] > 18 else [])+([full(L*.19, L*.81, h[1], 84)] if h[1] < 84 else [])
        else: B.append(full(0, L, 18, 84))
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[])

@make
def hyundai():
    """더현대 서울(2021): 8층의 낮고 넓은 상자. 앞뒤로 늘어선 붉은 기둥 여덟과 옥상 위 크레인 같은 붉은 트러스가 지붕을 매단다(리처드 로저스)"""
    O = np.array([346., -51.]); g = shapely.simplify(shapely.transform(outline("더현대 서울", 37.5259, 126.9284), lambda q: q-O), .3); c = C; p, d = Part(), Part(); H = 44.0; r = np.array(g.minimum_rotated_rectangle.exterior.coords)[:4]; e = r[1]-r[0] if np.hypot(*(r[1]-r[0])) > np.hypot(*(r[2]-r[1])) else r[2]-r[1]; f = Frame(np.array(g.minimum_rotated_rectangle.centroid.coords[0]), e/np.hypot(*e)); B = shapely.transform(g, lambda q: np.stack([(q-f.c)@f.a, (q-f.c)@f.b], 1)).bounds; hu, hw = (B[2]-B[0])/2, (B[3]-B[1])/2; print("더현대", np.round(B, 1)); R = c["redst"]
    prism(p, g.buffer(-1.4, join_style="mitre"), -2, 7.2, c["glassd"]); prism(p, g, 7.2, 8.4, c["finw"], None, c["soffit"]); prism(p, g, 8.4, H, c["stripw"]); band(p, Z_(g), H-1.2, H+1.0, .35, c["finw"]); lid(p, g, H, c["roofc"])
    for a, b in zip(Z_(g), np.roll(Z_(g), -1, 0)):   # 층마다 흰 판과 가로 유리 띠, 가는 세로 살
        L = np.hypot(*(b-a)); t = (b-a)/max(L, .01); o = np.array([t[1], -t[0]])
        if L < 6: continue
        for y in (12.0, 21.5, 31.0): q = [a+t*.6+o*.06, b-t*.6+o*.06]; wall(p, q, y, y+5.2, c["glassd"], closed=False); box(d, Frame((a+b)/2+o*.3, t), 0, 0, y-.3, y, L/2, .3, c["finw"], c["finw"], c["finw"]); box(d, Frame((a+b)/2+o*.3, t), 0, 0, y+5.2, y+5.5, L/2, .3, c["finw"], c["finw"], c["finw"])
        for x in np.arange(1.5, L, 3.0): box(d, Frame(a+t*x+o*.22, t), 0, 0, 8.4, H-1.2, .06, .2, c["finw"])
    n = 4; us = np.linspace(-hu*.78, hu*.78, n); top = H+27
    for u in us:
        for s in (-1, 1):   # 붉은 쌍기둥과 기둥머리
            for k in (-1.5, 1.5): lathe(p, tuple(f(u+k, s*(hw+2.0))), [(.62, -2), (.62, top-6)], R, 14)
            for y in np.arange(8, top-6, 7.0): box(d, f, u, s*(hw+2.0), y, y+.5, 1.5, .28, R, R, R); [tube(d, [f(u-1.5, s*(hw+2.0), y), f(u+1.5, s*(hw+2.0), y+7.0)], .14, R, 5)]
            box(p, f, u, s*(hw+2.0), top-6, top-5, 2.6, 1.1, R, R, R); [tube(p, [f(u+k, s*(hw+2.0), top-5.6), f(u+k, s*hw*.42, H+15)], .30, R, 8) for k in (-1.5, 1.5)]; [tube(d, [f(u+k, s*(hw+2.0), top-5.6), f(u+k, s*(hw*.80), H+1)], .16, R, 6) for k in (-1.5, 1.5)]
        V = np.linspace(-hw-2, hw+2, 15)   # 지붕을 가로지르는 트러스
        for k in (-1.5, 1.5): tube(p, [f(u+k, v, H+15) for v in (V[0]*.45, V[-1]*.45)], .30, R, 8); tube(p, [f(u+k, v, H+9.0) for v in (V[0], V[-1])], .38, R, 8)
        for j in range(14): a, b = V[j], V[j+1]; inn = abs((a+b)/2) < hw*.45; h1 = H+15 if inn else H+9.0; [tube(d, [f(u+k, a, H+9.0), f(u+k, b, h1)], .16, R, 5) for k in (-1.5, 1.5) if inn]; tube(d, [f(u-1.5, a, H+9.0), f(u+1.5, b, H+9.0)], .13, R, 5)
        for v in np.linspace(-hw*.7, hw*.7, 5): tube(d, [f(u, v, H+9.0), f(u, v, H+1.6)], .09, c["finw"], 5)
    prism(p, rect(f, -hu*.62, hu*.62, -hw*.52, hw*.52), H, H+5.6, c["finw"]); q = rect(f, -hu*.62, hu*.62, -hw*.52, hw*.52); lid(p, q, H+5.6, c["glassd"]); [box(d, f, x, 0, H+5.6, H+5.85, .14, hw*.52, c["finw"], c["finw"]) for x in np.arange(-hu*.62, hu*.62+.1, 4.0)]; [box(d, f, 0, w, H+5.6, H+5.9, hu*.62, .14, c["finw"], c["finw"]) for w in np.arange(-hw*.52, hw*.53, 4.0)]
    for v in (f.b, -f.b, f.a): m, r_, o, L, *_ = side(g, v); letters(p, "THE HYUNDAI SEOUL", (m[0]+o[0]*.35, 39.0, m[1]+o[1]*.35), r_, 2.6, .35, c["letterk"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -3, H+1), gone=[])

@make
def ifc():
    """여의도 IFC: 세 동(185, 176, 283 m)과 콘래드(199 m). 모서리를 비스듬히 깎은 수정 같은 유리 덩어리"""
    O = np.array([110., 10.]); la, lo = 37.5253, 126.9258; c = C; p, d = Part(), Part(); B = []
    def tower(g, H, cutdir, drop, podium=0.):
        """위로 갈수록 cutdir 쪽 모서리가 안으로 눕는 유리 기둥"""
        P = Z_(g); cc = P.mean(0); v = np.asarray(cutdir, float)/np.hypot(*cutdir); s = (P-cc)@v; R_ = []
        Q = np.vstack([P, P[:1]]); L = np.hypot(*np.diff(Q, axis=0).T)
        for i in range(len(P)):
            a, b = P[i], P[(i+1) % len(P)]; hits = []
            f0 = lambda q, y: q-v*max(0., ((q-cc)@v)-s.max()*.18)*max(0., (y-H*.35)/(H*.65))**1.3*.55; ys = np.r_[-2, 6, np.linspace(6, H*.35, 3)[1:], np.linspace(H*.35, H, 14)[1:]]; tp = lambda q: H-drop*max(0., (q-cc)@v/s.max())
            A3, B3 = [], []
            for y in ys: ya, yb = min(y, tp(a)), min(y, tp(b)); A3.append([*f0(a, ya), ya]); B3.append([*f0(b, yb), yb])
            for j in range(len(ys)-1):
                qa, qb, qc, qd = A3[j], B3[j], B3[j+1], A3[j+1]; t = (b-a); o = [t[1], 0, -t[0]]; m = c["glassd"] if ys[j] < 6 else c["paleg"]
                if qa[2] == qd[2] and qb[2] == qc[2]: continue
                u0 = L[:i].sum(); quad(p, [qa[0], qa[2], qa[1]], [qb[0], qb[2], qb[1]], [qc[0], qc[2], qc[1]], [qd[0], qd[2], qd[1]], m, [(u0, qa[2]), (u0+L[i], qb[2]), (u0+L[i], qc[2]), (u0, qd[2])], o)
            for j in range(len(ys)-1): q0, q1 = A3[j], A3[j+1]; tube(d, [[q0[0], q0[2], q0[1]], [q1[0], q1[2], q1[1]]], .16, c["finw"], 5) if q1[2]-q0[2] > .1 else None
        top = [f0(q, tp(q)) for q in P]; z = shapely.Polygon(top); sk = sorted((float((np.asarray(q)-cc)@v), float(tp(r_))) for q, r_ in zip(top, P)); y_ = lambda x, w: np.interp((np.stack([x, w], -1)-cc)@v, [k[0] for k in sk], [k[1] for k in sk]); lid(p, z, y_, c["paleg"]); lid(p, z.buffer(-3.5, join_style="mitre"), lambda x, w: y_(x, w)+.4, c["finw"]); B.extend(blk(g, O, -3, H*.36)+blk(z.convex_hull, O, H*.36, H-drop))
    mv = lambda g: shapely.simplify(shapely.transform(g, lambda q: q-O), .5)
    tower(mv(outline("One IFC", la, lo)), 185, (-.5, -.8), 16); tower(mv(outline("Two IFC", la, lo)), 176, (.4, .9), 15); tower(mv(outline("Three IFC", la, lo)), 283, (.9, -.4), 26); hg = mv(outline_part(201, 6, 1503)); tower(hg, 199, (.6, .8), 18); pod = mv(outline("Conrad Seoul", la, lo)); prism(p, pod, -2, 24, c["paleg"]); band(p, Z_(pod), 23.4, 24.8, .3, c["finw"]); lid(p, pod.difference(hg), 24, c["roofc"]); B.extend(blk(pod, O, -3, 24))
    for n in ("IFC mall (North Gate)", "IFC mall (South Gate)"):   # 유리로 덮인 지하 상가 들머리
        g = mv(outline(n, la, lo)); P = Z_(g); r = np.array(g.minimum_rotated_rectangle.exterior.coords)[:4]; e = r[1]-r[0] if np.hypot(*(r[1]-r[0])) > np.hypot(*(r[2]-r[1])) else r[2]-r[1]; f = Frame(np.array(g.centroid.coords[0]), e/np.hypot(*e)); y_ = lambda x, z, f=f: 5.0+6.5*(.5+.5*np.clip(((np.stack([x, z], -1)-f.c)@f.a)/30, -1, 1)); wall(p, P, -1, [float(y_(*q)) for q in P], c["glassd"]); lid(p, g, y_, c["glassd"]); B.extend(blk(g, O, -3, 8))
        for a, b in zip(P, np.roll(P, -1, 0)): tube(d, [[a[0], float(y_(*a)), a[1]], [b[0], float(y_(*b)), b[1]]], .18, c["finw"], 6)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[])

@make
def artscenter():
    """예술의전당(1988~93, 김석철): 갓을 본뜬 원형 지붕의 오페라하우스, 부채꼴 처마의 음악당"""
    la, lo = 37.4792, 127.0130; O = np.array([7820., 5130.]); mv = lambda n: shapely.simplify(shapely.transform(outline(n, la, lo), lambda q: q-O), .3); c = C; p, d = Part(), Part(); S, W = c["beigep"], c["stripw"]; o_ = mv("오페라하우스"); q = np.array(o_.minimum_rotated_rectangle.centroid.coords[0]); r = np.sqrt(o_.area/np.pi); print("오페라", round(r, 1), np.round(q+O, 1))
    # 오페라하우스: 둥근 돌 몸, 유리 띠, 넓은 갓
    lathe(p, tuple(q), [(r*.985, -3), (r*.985, 13.4)], S, 96, 20); lathe(p, tuple(q), [(r*.93, 13.4), (r*.93, 17.4)], c["glassd"], 96, 20); lathe(p, tuple(q), [(r*.985, 13.4), (r*.93, 13.42)], S, 96, 20)
    lathe(p, tuple(q), [(r*.93, 17.3), (r*1.13, 18.2), (r*1.145, 18.9)], c["hatedge"], 96, 20); lathe(p, tuple(q), [(r*1.145, 18.9), (r*1.10, 20.2), (r*.86, 22.0), (r*.66, 24.4), (r*.56, 27.0)], c["hatroof"], 96, 50); lathe(p, tuple(q), [(r*.56, 27.0), (r*.545, 40.0)], c["hatedge"], 72, 20); lathe(p, tuple(q), [(r*.545, 40.0), (r*.60, 40.6), (r*.60, 41.8), (r*.30, 43.6), (.1, 44.4)], c["hatroof"], 72, 20)
    for i in range(48):
        t = i*np.pi/24; u = np.array([np.cos(t), np.sin(t)]); e = Frame(q, (-u[1], u[0]), u); box(d, e, 0, r*1.0, -2, 13.4, .40, .55, W, W); tube(d, [[*(q+u*r*k)[[0]], y, (q+u*r*k)[1]] for k, y in ((1.10, 20.28), (.86, 22.08), (.66, 24.48), (.56, 27.1))], .12, c["hatedge"], 5)
        if i % 2 == 0: box(d, e, 0, r*.965, 3.0, 10.4, .75, .22, c["sash"]); box(d, e, 0, r*.553, 29, 38, .5, .2, c["hatroof"])
    # 음악당: 부채꼴 몸과 앞으로 솟은 처마
    g = mv("예술의전당 음악당"); P = Z_(g); H = 17.0
    for a, b in zip(P, np.roll(P, -1, 0)):
        L = np.hypot(*(b-a)); south = np.array([(b-a)[1], -(b-a)[0]])@np.array([.3, 1.0]) > .55*L; fwall(p, a, b, -3, H, [(q0, q1, 1.0, 13.5, 1.0, c["glassd"], "") for q0, q1 in bays(L, 5.5, 4.4, .4)] if south and L > 4 else [], S, W)
    k = g.buffer(3.2, join_style="round"); wall(p, Z_(k), H-.3, H+1.5, c["hatedge"]); lid(p, k, H-.3, c["soffit"], False); hipped(p, k, H+1.5, H+13.5, 24.0, c["hatroof"], None, 8, .62)
    for v, t_, w_ in ((np.array([.2, 1.0]), "예술의전당", o_),): u = v/np.hypot(*v); w = q+u*r*1.0; letters(p, t_, (w[0]+u[0]*.7, 10.6, w[1]+u[1]*.7), [u[1], -u[0]], 2.2, .3, c["letterk"])
    B = [([tuple(q+O+r*np.array([np.cos(t), np.sin(t)])) for t in np.arange(20)*np.pi/10], -4, 18), ([tuple(q+O+r*.56*np.array([np.cos(t), np.sin(t)])) for t in np.arange(16)*np.pi/8], 18, 42)]+blk(g, O, -4, H+4)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[])

@make
def express():
    """서울고속버스터미널(1981, 경부·영동선): 갈수록 물러나는 계단꼴 콘크리트 덩어리 / 센트럴시티: JW 메리어트(144 m), 신세계 강남점, 호남선 터미널"""
    la, lo = 37.5055, 127.0050; O = np.array([7130., 2290.]); mv = lambda g: shapely.simplify(shapely.transform(g, lambda q: q-O), .4); c = C; p, d = Part(), Part(); T, Sg, J_, Ce = (mv(outline(n, la, lo)) for n in ("서울고속버스터미널", "신세계백화점", "JW 메리어트 호텔 서울", "센트럴시티터미널")); K = c["termc"]; B = []
    # 터미널: 남서쪽 큰 덩어리와 북동으로 뻗은 낮은 채
    r = np.array(T.minimum_rotated_rectangle.exterior.coords)[:4]; e = r[1]-r[0] if np.hypot(*(r[1]-r[0])) > np.hypot(*(r[2]-r[1])) else r[2]-r[1]; f = Frame(np.array(T.minimum_rotated_rectangle.centroid.coords[0]), e/np.hypot(*e)); big = T.buffer(-26, join_style="mitre").buffer(26, join_style="mitre").intersection(T); big = max(shapely.get_parts(big), key=lambda q: q.area); print("터미널 큰 덩어리", round(big.area), round(T.area))
    y = -2.0
    for i, (h, s) in enumerate(((9.5, 0), (16.5, 0), (23.0, 3.5), (29.5, 7.0), (36.0, 10.5), (42.5, 14.0), (51.0, 19.0))):
        g = (T if i < 2 else big).buffer(-s, join_style="mitre") if s else T
        for q in shapely.get_parts(g):
            if q.area < 60: continue
            for a, b in zip(Z_(q), np.roll(Z_(q), -1, 0)): L = np.hypot(*(b-a)); fwall(p, a, b, y, h, [(q0, q1, max(y, 0)+1.2, h-1.9, .55, c["glassd"], "") for q0, q1 in bays(L, 7.2, 6.3, .3)] if L > 7 else [], K, c["termd"])
            band(p, Z_(q), h-1.5, h, .5, K); lid(p, q, h-.05, c["roofc"]); B.extend(blk(q, O, y-1, h, 1.0))
        y = h-.05
    m, r_, o, L, *_ = side(big, (-.4, 1)); letters(p, "서울고속버스터미널", (m[0]+o[0]*.8, 14.4, m[1]+o[1]*.8), r_, 2.8, .4, c["lettero"]); m, r_, o, L, *_ = side(big, (-1, -.3)); letters(p, "서울고속버스터미널", (m[0]+o[0]*.8, 14.4, m[1]+o[1]*.8), r_, 2.8, .4, c["lettero"])
    # 센트럴시티
    for g, h, nm in ((Sg, 52.0, "SHINSEGAE"), (J_, 40.0, "CENTRAL CITY"), (Ce, 24.0, "CENTRAL CITY")):
        prism(p, g, -2, 8.0, c["glassd"]); band(p, Z_(g), 8.0, 9.6, .6, c["finw"]); stonewin(p, d, g, 9.6, h, [(v, v+2.6, "") for v in np.arange(12.5, h-5, 5.2)], 7.4, 5.0, c["beigep"], c["stripw"], c["sash"], .3, 10); band(p, Z_(g), h-1.2, h, .35, c["stripw"]); lid(p, g, h, c["roofc"]); B.extend(blk(g, O, -3, h, 1.0)); mullions(d, g, 9.6, h-1.2, 3.7, .3, .25, c["stripw"])
        for v in ((-.4, -1), (-1, .3)): m, r_, o, L, *_ = side(g, v); letters(p, nm, (m[0]+o[0]*.6, h-4.2, m[1]+o[1]*.6), r_, 2.6, .35, c["letterw"])
    r = np.array(J_.minimum_rotated_rectangle.exterior.coords)[:4]; e = r[1]-r[0] if np.hypot(*(r[1]-r[0])) > np.hypot(*(r[2]-r[1])) else r[2]-r[1]; f = Frame(np.array(J_.centroid.coords[0]), e/np.hypot(*e)); a_ = np.linspace(-1, 1, 15); hu, hw = 33.0, 11.0; P = f.ring([(hu*x, hw+4.5*(1-x*x)) for x in a_]+[(hu*x, -hw-4.5*(1-x*x)) for x in a_[::-1]]); P = ccw(np.array(P)); wall(p, P, 40, 138, c["bronzeg"], smooth=30); band(p, P, 137.4, 139.4, .4, c["finw"]); lid(p, shapely.Polygon(P), 138, c["roofc"]); box(p, f, 0, 0, 138, 144, 16, 7, c["bronzeg"], c["roofc"]); [box(p, f, s*(hu-.1), 0, 40, 141, .8, 3.5, c["beigep"], c["beigep"]) for s in (-1, 1)]; B.append(([tuple(np.array(v)+O) for v in P[::3]], 30, 138))
    for s in (-1, 1): q = f(0, s*(hw+4.8)); u = f.b*s; letters(p, "JW MARRIOTT", (q[0], 133.5, q[1]), [u[1], -u[0]], 3.0, .4, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[])

@make
def skydome():
    """고척스카이돔(2015): 지도의 달걀꼴 평면, 높이 67. 은빛 알루미늄 판을 입힌 매끈한 껍질, 유리 띠와 막 지붕"""
    O = np.array([-5078., 3029.]); g = shapely.transform(outline("고척스카이돔", 37.4982, 126.8670), lambda q: q-O).buffer(-6).buffer(6); c = C; p, d = Part(), Part(); n = 144; L = g.exterior.length; P = np.array([np.array(g.exterior.interpolate(L*i/n).coords[0]) for i in range(n)]); 
    for _ in range(6): P = (np.roll(P, 1, 0)+P*2+np.roll(P, -1, 0))/4
    P = ccw(P); cc = P.mean(0); pr = [(.955, -2), (.955, 5.5), (.962, 7.5), (.990, 12.0), (1.008, 18.0), (1.010, 24.0), (.995, 30.0), (.962, 36.0), (.90, 42.5), (.80, 49.0), (.68, 54.0)]
    R_ = lambda k: cc+(P-cc)*k; m = [c["glassd"]]+[c["shell"]]*(len(pr)-2); loft(p, [(y, R_(k)) for k, y in pr], m, smooth=60)
    top = [(.68, 54.0), (.66, 54.6), (.52, 58.8), (.36, 62.4), (.18, 64.6), (.02, 65.4)]; loft(p, [(y, R_(k)) for k, y in top], c["stripw"], smooth=60)
    # 위 껍질의 유리 띠와 지붕 막을 나누는 뼈대
    for i in range(0, n, 4): q = [np.append(R_(k)[i], y) for k, y in top]; tube(d, [[a[0], a[2]+.15, a[1]] for a in q], .28, c["finw"], 6)
    for k0, y0, k1, y1 in ((.969, 34.8, .945, 38.0),): loft(p, [(y0, R_(k0*1.004)), (y1, R_(k1*1.006))], c["glassd"], smooth=60)
    for k, y in ((.958, 5.6), (.958, 7.2)): loft(p, [(y-.25, R_(k+.012)), (y+.25, R_(k+.012))], c["finw"], smooth=60)
    for i in range(0, n, 6):   # 들머리 기둥
        q = R_(1.03)[i]; a = R_(.985)[i]; tube(d, [[q[0], -1, q[1]], [a[0], 11.5, a[1]]], .38, c["finw"], 10)
    h = 27.0
    for ang in (40, 215): u = np.array([np.cos(np.radians(ang)), np.sin(np.radians(ang))]); i = int(((P-cc)@u/np.hypot(*(P-cc).T)).argmax()); t = np.roll(P, -1, 0)[i]-np.roll(P, 1, 0)[i]; t /= np.hypot(*t); o = np.array([t[1], -t[0]]); q = R_(1.006)[i]+o*.8; letters(p, "GOCHEOK SKY DOME", (q[0], h, q[1]), [o[1], -o[0]], 4.0, .6, c["letterk"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[([tuple(v+O) for v in R_(1.0)[::6]], -4, 42), ([tuple(v+O) for v in R_(.80)[::6]], 40, 58)], gone=[])

@make
def warmemorial():
    """전쟁기념관(1994): 좌우가 똑같은 화강암 집. 앞으로 뻗은 두 회랑, 가운데 높은 기둥 현관과 낮은 둥근 지붕, 앞마당의 못과 6·25 탑"""
    la, lo = 37.5371, 126.9771; O = np.array([4655., -1240.]); mv = lambda g: shapely.simplify(shapely.transform(g, lambda q: q-O), .3); G = mv(outline("전시실", la, lo)); import duckdb; from common import ll; c = C; p, d = Part(), Part(); W_ = []
    for nme, w in duckdb.connect().sql("select names.primary, geometry from '/home/user/geo-raw/building.parquet' where bbox.xmin<126.985 and bbox.xmax>126.972 and bbox.ymin<37.541 and bbox.ymax>37.533").fetchall():
        if nme == "전사자명비": W_.append(shapely.simplify(shapely.transform(shapely.from_wkb(bytes(w)), lambda q: np.stack(ll(q[:, 0], q[:, 1]), 1)-O), .3))
    r = np.array(G.minimum_rotated_rectangle.exterior.coords)[:4]; q = np.array([w.centroid.coords[0] for w in W_]); a = q[1]-q[0]; a = a/np.hypot(*a); a = a if a[0] > 0 else -a; S, K = c["musw"], c["stoneg"]; ax = q.mean(0); f = Frame(ax, a); f.b = f.b if f.b[1] > 0 else -f.b; gb = shapely.transform(G, lambda v: np.stack([(v-f.c)@f.a, (v-f.c)@f.b], 1)).bounds; print("전쟁기념관", np.round(gb, 1), np.round(q, 1)); H = 22.0
    stonewin(p, d, G, -2, H, [(3.0, 15.5, "")], 6.4, 1.5, S, K, c["sash"], .9, 14); band(p, Z_(G), -2, 1.6, .3, K); band(p, Z_(G), 17.0, 18.0, .3, K); band(p, Z_(G), H-1.6, H, .9, K); lid(p, G, H-.1, c["roofc"]); u = G.buffer(-16, join_style="mitre"); u = max(shapely.get_parts(u), key=lambda v: v.area); prism(p, u, H-.1, H+6, S, c["hatroof"]); band(p, Z_(u), H+5.0, H+6.0, .8, K)
    m = f(0, gb[3]-34); lathe(p, tuple(m), [(17, H+5.9), (17, H+11.5), (18.2, H+11.7), (18.2, H+12.9), (16.5, H+13.4)], S, 64, 20); lathe(p, tuple(m), [(16.5*np.cos(t), H+13.4+8.6*np.sin(t)) for t in np.linspace(0, 1.57, 12)], c["copperg"], 64, 40); [box(d, Frame(m+17.05*np.array([np.cos(t), np.sin(t)]), (-np.sin(t), np.cos(t))), 0, 0, H+7, H+11, .55, .25, c["sash"]) for t in np.arange(32)*np.pi/16]
    zf = gb[3]; box(p, f, 0, zf+4.0, 16.4, 21.0, 21, 5.0, S, K, c["soffit"]); box(p, f, 0, zf+4.0, 21.0, 22.2, 22, 6.0, K, K, K); [lathe(p, tuple(f(x, zf+7.4)), [(1.15, .8), (1.15, 1.4), (.98, 1.7), (.92, 15.4), (1.2, 15.9), (1.2, 16.4)], S, 24, 40) for x in np.linspace(-18.5, 18.5, 8)]; box(p, f, 0, zf+5.5, -2, .8, 22.5, 6.5, K, c["pavw"]); [box(p, f, 0, zf+12+.38*(i+.5), -2, .8-.16*(i+1), 20, .19, c["stair"], c["stair"]) for i in range(5)]; [box(d, f, x, zf+.1, .8, 6.5, 1.5, .15, c["glassd"]) for x in np.arange(-13, 14, 5.2)]; letters(p, "전쟁기념관", (f(0, zf+9.2)[0], 18.7, f(0, zf+9.2)[1]), [f.b[1], -f.b[0]], 2.2, .25, c["bronze"])
    B = blk(G, O, -3, H, 1.0)+[([tuple(v+O) for v in f.ring([(-21, zf-1), (21, zf-1), (21, zf+12), (-21, zf+12)])], -3, .8), ([tuple(v+O) for v in f.ring([(-21, zf-1), (21, zf-1), (21, zf+9), (-21, zf+9)])], 16.4, 22)]
    for w in W_:   # 전사자명비 회랑: 네모기둥이 늘어선 긴 채
        P = Z_(w); lid(p, w, 9.2, c["soffit"], False); wall(p, P, 9.2, 11.8, S); band(p, P, 11.4, 12.2, .5, K); lid(p, w, 11.9, c["roofc"]); inn = w.buffer(-3.2, join_style="mitre"); inn = max(shapely.get_parts(inn), key=lambda v: v.area) if not inn.is_empty else None
        if inn is not None: prism(p, inn, -2, 9.2, c["dark"]); B.extend(blk(inn, O, -3, 9.2, .6))
        ex = w.buffer(-.8, join_style="mitre").exterior; k = int(ex.length/5.2)
        for i in range(k): v = np.array(ex.interpolate(ex.length*i/k).coords[0]); box(p, Frame(v, f.a), 0, 0, -2, 9.2, .55, .55, S)
    # 6·25 탑: 청동검과 생명나무를 닮은 두 갈래 탑
    t0 = f(0, zf+150)
    for s in (-1, 1): R_ = [(y, [t0+f.a*(s*(.35+w*x))+f.b*(z*w2) for x, z in ((0, -1), (1, -.6), (1, .6), (0, 1))]) for y, w, w2 in ((-1, 5.2, 3.2), (3, 3.6, 2.4), (9, 2.4, 1.7), (17, 2.9, 1.4), (24, 1.7, .9), (31, .25, .2))]; loft(p, R_, c["bronze"], smooth=30)
    lathe(p, tuple(t0), [(11, -1), (11, .5), (9.4, .5), (9.4, 1.0), (7.8, 1.0), (7.8, 1.5), (.1, 1.55)], c["granite"], 48, 20)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B+[([tuple(t0+O+4*np.array([np.cos(t), np.sin(t)])) for t in np.arange(8)*np.pi/4], -2, 20)], gone=[], clear=[tuple(np.array(w.representative_point().coords[0])+O) for w in W_+[G]])

@make
def ecc():
    """이화여대 ECC(2008, 도미니크 페로): 땅을 갈라 낸 너비 21, 길이 230의 골. 양쪽은 스테인리스 살을 촘촘히 세운 유리벽, 끝은 큰 계단"""
    A, E = np.array([1872.0, -3860.2]), np.array([2005.6, -4046.9]); O = A.copy(); Y0 = 43.0; c = C; p, d = Part(), Part(); D = E-A; L = np.hypot(*D); D /= L; f = Frame((0, 0), D); w = 10.6; F = [(0, float(land(*A))+.05), (150, 38.6), (166, 38.6), (L-3.5, float(land(*E))), (L, float(land(*E))+.05)]; fl = lambda s: np.interp(s, [q[0] for q in F], [q[1] for q in F])-Y0
    T = np.linspace(0, L, 24); 
    def roof(s, side_): q = A+D*s+f.b*side_*(w+.3); return float(land(*q))+.35-Y0
    k = np.array([5., 150, 166]); ss = np.linspace(0, 166, 24); G = lambda u: np.array([f(s, u) for s in ss])
    grid(p, np.array([[*(f(s, u))[[0]], fl(s), f(s, u)[1]] for u in (-w, w) for s in ss]).reshape(2, -1, 3), np.array([[(s, u) for s in ss] for u in (-w, w)], float), c["pavw"], [0, 1, 0], 30)
    n = int((L-3.5-166)/.51); r = (fl(L)-fl(166))/n   # 큰 계단
    for i in range(n): s0 = 166+.51*i; y = fl(166)+r*(i+1); quad(p, *[np.array([*f(s, u)[[0]], y, f(s, u)[1]]) for s, u in ((s0, -w), (s0, w), (s0+.51, w), (s0+.51, -w))], c["stair"], [(-w, s0), (w, s0), (w, s0+.51), (-w, s0+.51)], [0, 1, 0]); quad(p, *[np.array([*f(s0, u)[[0]], yy, f(s0, u)[1]]) for u, yy in ((-w, y-r), (w, y-r), (w, y), (-w, y))], c["stair"], [(-w, 0), (w, 0), (w, r), (-w, r)], [-D[0], 0, -D[1]])
    quad(p, *[np.array([*f(s, u)[[0]], fl(L), f(s, u)[1]]) for s, u in ((166+.51*n, -w), (166+.51*n, w), (L, w), (L, -w))], c["pavw"], [(0, 0), (w*2, 0), (w*2, 3), (0, 3)], [0, 1, 0])
    for i in range(0, n, 2):   # 계단 끝의 검은 띠와 가운데 손잡이
        s0 = 166+.51*i; y = fl(166)+r*(i+1); box(d, f, s0+.03, 0, y, y+.006, .025, w, c["dark"], c["dark"])
    for u in (-3.6, 3.6): tube(d, [np.array([*f(s, u)[[0]], fl(s)+.95+.1, f(s, u)[1]]) for s in (166, L-4)], .03, c["steel"], 6); [tube(d, [np.array([*f(s, u)[[0]], fl(s), f(s, u)[1]]), np.array([*f(s, u)[[0]], fl(s)+1.05, f(s, u)[1]])], .025, c["steel"], 5) for s in np.arange(166, L-4, 2.0)]
    for sd in (-1, 1):
        S = np.r_[np.arange(0, L, 1.55), L]; top = np.array([max(roof(s, sd), fl(s)+.02) for s in S]); top = np.convolve(np.pad(top, 4, mode="edge"), np.ones(9)/9, "valid"); lo = np.array([fl(s) for s in S]); P3 = np.array([[[*f(s, sd*w)[[0]], y, f(s, sd*w)[1]] for s, y in zip(S, Y)] for Y in (lo-.3, np.maximum(top, lo))]); UV = np.array([[(s, y) for s, y in zip(S, Y)] for Y in (lo-.3, np.maximum(top, lo))]); o = [-f.b[0]*sd, 0, -f.b[1]*sd]; grid(p, P3, UV, c["glassd"], o, 20)
        for s, y0, y1 in zip(S, lo, top):   # 스테인리스 살
            if y1-y0 < .5: continue
            box(d, f, s, sd*(w-.17), y0, y1, .035, .17, c["steel"])
        for h in np.arange(3.9, 22, 3.9):   # 층마다의 가로 띠
            on = top-lo > h+.4; idx = np.flatnonzero(on)
            for i in idx[:-1]:
                if on[i+1]: q0, q1 = f(S[i], sd*(w-.1)), f(S[i+1], sd*(w-.1)); tube(d, [[q0[0], lo[i]+h, q0[1]], [q1[0], lo[i+1]+h, q1[1]]], .07, c["steel"], 4)
        for i in range(0, len(S)-1):   # 갓돌과 난간
            a, b = f((S[i]+S[i+1])/2, 0), D; y0, y1 = max(top[i], lo[i]), max(top[i+1], lo[i+1]); q = lambda s, u, y: np.array([*f(s, u)[[0]], y, f(s, u)[1]]); u0, u1 = sd*(w-.05), sd*(w+1.3); quad(p, q(S[i], u0, y0+.12), q(S[i+1], u0, y1+.12), q(S[i+1], u1, y1+.12), q(S[i], u1, y0+.12), c["granite"], [(S[i], 0), (S[i+1], 0), (S[i+1], 1.3), (S[i], 1.3)], [0, 1, 0], 40); quad(p, q(S[i], u0, y0-.35), q(S[i+1], u0, y1-.35), q(S[i+1], u0, y1+.12), q(S[i], u0, y0+.12), c["granite"], [(S[i], 0), (S[i+1], 0), (S[i+1], .4), (S[i], .4)], o); quad(p, q(S[i], u1, y0-.6), q(S[i+1], u1, y1-.6), q(S[i+1], u1, y1+.12), q(S[i], u1, y0+.12), c["granite"], [(S[i], 0), (S[i+1], 0), (S[i+1], .7), (S[i], .7)], [-v for v in o])
            if y0-lo[i] > .8: tube(d, [q(S[i], sd*(w+.35), y0+1.2), q(S[i+1], sd*(w+.35), y1+1.2)], .03, c["steel"], 5); tube(d, [q(S[i], sd*(w+.35), y0+.1), q(S[i], sd*(w+.35), y0+1.2)], .022, c["steel"], 4)
        for s in np.arange(22, 160, 27.0): e = f(s, sd*(w-.35)); box(p, Frame(e, D), 0, 0, fl(s)+2.7, fl(s)+3.0, 2.6, .75, c["steel"], c["steel"], c["soffit"]); [box(d, Frame(e, D), x, .05*sd, fl(s), fl(s)+2.6, .04, .08, c["dark"]) for x in (-1.9, -.95, 0, .95, 1.9)]
    return dict(at=O, parts={"": p, "_d": d}, id=0, y=Y0, blocks=[], gone=[], clear=[tuple(np.array(f(s_, u_))+O) for s_ in (30, 70, 115, 160, 200) for u_ in (-20, 20)], valley=dict(a=[round(float(v), 2) for v in A], b=[round(float(v), 2) for v in E], w=w, y=[[round(float(s), 2), round(float(y), 2)] for s, y in F]))
