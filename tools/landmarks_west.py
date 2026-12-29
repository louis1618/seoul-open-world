"""용산역·서울드래곤시티·상암 MBC·서울역사박물관·노들섬. 자리와 윤곽은 지도, 생김새와 치수는 알려진 값과 짐작 (사진과 대조하지 못함). 19_landmarks.py가 같은 이름 공간에서 읽는다"""
col("mallw", .50, .505, .51, 0, 9); col("brzp", .150, .118, .090, .2, 9); col("dragg", .090, .098, .108, 0, 12); col("mbcg", .070, .110, .140, 0, 12); col("corr", .300, .305, .31, .35, 9); col("redsq", .50, .030, .025, .25); col("tramg", .045, .105, .070, .4); col("tramc", .55, .48, .33, .35)
def slab(p, d, g, y0, y1, glass, frame, st=3.6, fl=3.9, fin=.22, top=1.4):
    """유리벽에 층마다 띠와 세로살을 두른 사무동"""
    prism(p, g, y0, y1, glass, C["roofc"]); mullions(d, g, max(y0, 0)+.2, y1-top, st, fin, .22, frame, np.arange(max(y0, 0)+fl, y1-top, fl), frame, .34); band(p, Z_(g), y1-top, y1+.7, .3, frame); rooftop(p, g, y1, 4, int(abs(y1*7)))

@make
def yongsan():
    """용산역과 아이파크몰(2004): 선로 위에 얹은 넓은 대합실과 그 둘레의 상가 다섯 채. 동쪽 광장에서 넓은 계단으로 올라간다"""
    O = np.array([3560., -470.]); S_ = rel(pick(3549.3, -475.6, 45008, r=120), O, .8); c = C; p, d = Part(), Part(); W_ = c["mallw"]; lo, up = 7.4, 20.0
    # 북동쪽 끝은 집이 아니라 차가 도는 옥상 마당이다 (지도의 고가 진입로가 17.6~18.1 m 높이로 지난다)
    ex = Frame((0, 0), (.742, -.670)); cut = rect(ex, 99, 400, -300, 300); Dk = S_.intersection(cut); Dk = max(shapely.get_parts(Dk), key=lambda q: q.area); S_ = max(shapely.get_parts(S_.difference(cut)), key=lambda q: q.area); prism(p, Dk, 5.3, 6.55, W_, c["asph"], c["soffit"]); ways_ = shapely.unary_union([shapely.LineString([(x-3560, z+470) for x, z in q]).buffer(4.0) for q in (((3717, -540), (3703, -553), (3668, -590), (3628, -630), (3575, -580)), ((3570, -612), (3601, -581), (3627, -554), (3668, -590)))])
    for q in shapely.get_parts(Dk.difference(Dk.buffer(-.35)).difference(ways_)):
        if q.geom_type == "Polygon" and q.area > .5: prism(p, q, 6.5, 7.65, W_, c["fin"])
    U = [(rel(pick(x, z, a, r=60), O, .4), h, n) for x, z, a, h, n in ((3465.8, -461.8, 2878, 39, "신라면세점"), (3507.0, -417.1, 5700, 44, ""), (3657.3, -463.6, 3343, 36, "I'PARK MALL"), (3617.1, -419.2, 1641, 40, "I'PARK MALL"), (3547.9, -373.2, 2755, 44, "I'PARK MALL"))]
    prism(p, S_, lo, up, c["stnglass"], c["roofc"], c["soffit"]); band(p, Z_(S_), lo-.2, lo+1.6, .35, W_); band(p, Z_(S_), up-2.4, up+.8, .45, W_); mullions(d, S_, lo+1.6, up-2.4, 4.8, .22, .28, W_, [13.2], W_, .5); rooftop(p, S_, up, 14, 3)
    b0 = S_.bounds
    for x in np.arange(b0[0]+4, b0[2], 13.0):   # 승강장 층의 기둥
        for z in np.arange(b0[1]+4, b0[3], 15.0):
            if S_.buffer(-1.2).contains(shapely.Point(x, z)): box(p, Frame((x, z), (1, 0)), 0, 0, -3, lo, .45, .45, c["concw"])
    B = blk(S_, O, lo, up, 1.0)+blk(Dk, O, 5.3, 6.55, 1.0)
    for x in np.arange(Dk.bounds[0]+4, Dk.bounds[2], 13.0):
        for z in np.arange(Dk.bounds[1]+4, Dk.bounds[3], 15.0):
            if Dk.buffer(-1.2).contains(shapely.Point(x, z)): box(p, Frame((x, z), (1, 0)), 0, 0, -3, 5.3, .45, .45, c["concw"])
    for g, h, n in U:
        lid(p, g, up-.05, c["soffit"], False); stonewin(p, d, g, up-.1, h, [(v, v+2.4, "") for v in np.arange(up+2.2, h-6, 5.0)], 8.4, 5.6, W_, c["fin"], c["sash"], .3, 12); lid(p, g, h, c["roofc"]); band(p, Z_(g), h-1.0, h+.4, .35, c["fin"]); rooftop(p, g, h, 6, int(h)); B += blk(g, O, up, h, 1.0)
        if n: s_, r, o, L, *_ = side(g, (1, .1)); letters(p, n, (s_[0]+o[0]*.5, h-4.2, s_[1]+o[1]*.5), r, min(3.2, L/len(n)*1.1), .4, c["letterw"] if n[0] == "I" else c["crim"])
    # 동쪽 정면: 휜 유리벽, 넓은 계단, 처마, 역 이름
    s_, r, o, L, a_, b_ = side(S_, (1, .15)); k = (a_+b_)/2; e = Frame(k, r, o); w = min(L/2-3, 24)
    box(p, e, 0, 4.2, up-5.6, up-4.6, w+3, 4.6, W_, W_, c["soffit"]); [tube(p, [[*f3] for f3 in ([e(u, 8.0)[0], -1, e(u, 8.0)[1]], [e(u, 8.0)[0], up-5.6, e(u, 8.0)[1]])], .34, c["whst"], 12) for u in np.linspace(-w, w, 7)]
    n = 40
    for i in range(n): box(p, e, 0, .34*(i+.5)+.2, -2, lo+1.0-.21*(i+1), w, .17, c["stair"], c["stair"])
    for s in (-1, 1): box(p, e, s*(w+.8), .17*n, -2, 1.1, .6, .17*n+.4, c["granite"], c["granite"])
    for i in range(0, n, 5): B.append(([tuple(v+O) for v in e.ring([(-w, .34*i), (w, .34*i), (w, .34*(i+5)), (-w, .34*(i+5))])], -2, max(lo+1.0-.21*(i+3), .3)))
    q = k+o*1.1; letters(p, "용산역", (q[0]-r[0]*7, up-1.2, q[1]-r[1]*7), r, 3.0, .25, c["letterw"]); letters(p, "YONGSAN STATION", (q[0]+r[0]*6.5, up-1.2, q[1]+r[1]*6.5), r, 1.5, .2, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(np.array(g.representative_point().coords[0])+O) for g in [S_, Dk]+[u[0] for u in U]])

@make
def dragoncity():
    """서울드래곤시티(2017): 호텔 탑 셋. 이비스와 노보텔의 31~34층을 하늘 다리가 잇는다. 자리와 다리 높이(110~130 m)는 지도"""
    O = np.array([3310., -720.]); G = [rel(pick(x, z, a, "building", 60), O, .3) for x, z, a in ((3225.1, -739.7, 1215), (3302.8, -722.3, 949), (3418.4, -698.1, 2235))]; Br = rel(pick(3265.5, -727.1, 1003), O, .3); Lo = rel(pick(3352.3, -712.8, 2318), O, .3); c = C; p, d = Part(), Part(); B = []
    for g, h in zip(G, (138, 142, 148)):
        prism(p, g, -2, h, c["dragg"], c["roofc"]); mullions(d, g, 9, h-2, 4.4, 1.1, .20, c["brzp"], np.arange(12.2, h-3, 3.5), c["brzp"], .62); band(p, Z_(g), h-2.6, h+1.2, .4, c["brzp"]); band(p, Z_(g), 7.6, 9.2, .5, c["fin"]); rooftop(p, g, h, 4, int(h)); B += blk(g, O, -3, h, .5)
    prism(p, Br.buffer(1.0, join_style="mitre"), 109, 130, c["skyg"], c["roofc"], c["fin"]); q = Br.buffer(1.0, join_style="mitre"); mullions(d, q, 109.5, 129.5, 2.6, .12, .22, c["fin"], [113.6, 118.6, 123.6], c["fin"], .7); band(p, Z_(q), 108.4, 109.6, .3, c["fin"]); band(p, Z_(q), 129.2, 130.8, .3, c["fin"]); B += blk(Br, O, 108.5, 130, .5)
    stonewin(p, d, Lo, -2, 20, [(1.0, 6.5, ""), (9.5, 12.8, ""), (14.5, 17.6, "")], 6.0, 4.6, c["fin"], c["stripw"], c["sash"], .3, 12); lid(p, Lo, 20, c["roofc"]); band(p, Z_(Lo), 19, 20.6, .4, c["fin"]); rooftop(p, Lo, 20, 5, 4); B += blk(Lo, O, -3, 20, .5)
    for g, h, n in ((G[0], 138, "ibis Styles"), (G[1], 142, "NOVOTEL"), (G[2], 148, "NOVOTEL SUITES")):
        for v in ((0, 1), (0, -1)): s_, r, o, L, *_ = side(g, v); letters(p, n, (s_[0]+o[0]*.6, h-6.0, s_[1]+o[1]*.6), r, min(3.0, L/len(n)*1.25), .3, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(np.array(g.representative_point().coords[0])+O) for g in G+[Br, Lo]])

@make
def mbc():
    """상암 MBC(2014): 납작한 사무동(경영센터), 넓은 유리 방송센터, 미디어센터. 가운데 광장에 붉은 네모 틀을 사이에 두고 마주 선 두 사람"""
    O = np.array([-2950., -6150.]); pk = lambda x, z, a: rel(pick(x, z, a), O, .3); K_, H_, M_ = pk(-2945.8, -6189.2, 2184), pk(-3009.0, -6172.9, 6127), pk(-2851.3, -6113.4, 1080); L_ = [pk(-2921.5, -6163.5, 2631), pk(-3016.2, -6137.0, 1404), pk(-2867.5, -6127.5, 763), pk(-2877.7, -6096.6, 1691)]; c = C; p, d = Part(), Part(); B = []
    slab(p, d, K_, -2, 72, c["mbcg"], c["whst"], 3.0, 4.2, .16); slab(p, d, H_, -2, 58, c["mbcg"], c["mallw"], 5.4, 4.6, .34); slab(p, d, M_, -2, 72, c["mbcg"], c["whst"], 3.0, 4.2, .16)
    for g, h in ((K_, 72), (H_, 58), (M_, 72)): B += blk(g, O, -3, h, .8)
    for g, h in zip(L_, (18, 17, 16, 36)):
        rest = g.difference(shapely.unary_union([K_, H_, M_]).buffer(.05))
        for q in shapely.get_parts(rest.buffer(-.3, join_style="mitre").buffer(.25, join_style="mitre")):
            if q.geom_type != "Polygon" or q.area < 25: continue
            prism(p, q, -2, h, c["mbcg"], c["roofc"]); band(p, Z_(q), h-3.2, h+.6, .35, c["whst"]); mullions(d, q, 0, h-3.2, 3.2, .12, .2, c["fin"], np.arange(5, h-3.4, 5), c["fin"], .25); B += blk(q, O, -3, h, .8)
    for g, h in ((K_, 72), (M_, 72), (H_, 58)):
        for v in ((.1, 1), (0, -1)): s_, r, o, L, *_ = side(g, v); letters(p, "MBC", (s_[0]+o[0]*.6-r[0]*L*.28, h-5.2, s_[1]+o[1]*.6-r[1]*L*.28), r, 5.0, .5, c["letterw"])
    at = np.array([-2968., -6098.])-O; e = Frame(at, np.array([1., .12])/np.hypot(1, .12)); R_ = c["redsq"]   # 광장: 네모 틀과 두 사람 (단순한 모양)
    for u in (-1, 1): box(p, e, u*4.6, 0, 0, 10.4, .55, 1.2, R_, R_, R_)
    box(p, e, 0, 0, 9.3, 10.4, 5.1, 1.2, R_, R_, R_); box(p, e, 0, 0, -.5, .25, 5.6, 1.7, R_, R_)
    for s in (-1, 1):
        P3 = lambda u, w, y: [e(u, w)[0], y, e(u, w)[1]]
        for k in (-1, 1): tube(p, [P3(0+k*.42, s*3.6, 0), P3(k*.38, s*3.5, 4.6)], .42, R_, 14)
        tube(p, [P3(0, s*3.5, 4.4), P3(0, s*3.45, 5.6), P3(0, s*3.45, 7.4)], .82, R_, 18); lathe(p, tuple(e(0, s*3.4)), [(0.01, 8.0), (.50, 8.25), (.66, 8.8), (.55, 9.35), (.02, 9.7)], R_, 20, 80); tube(p, [P3(.72, s*3.4, 7.1), P3(.95, s*2.2, 6.6), P3(.6, s*.12, 6.9)], .24, R_, 12); tube(p, [P3(-.78, s*3.45, 7.1), P3(-1.0, s*3.5, 5.6), P3(-.95, s*3.4, 4.3)], .24, R_, 12)
    B += [([tuple(v+O) for v in e.ring([(u-.6, -1.2), (u+.6, -1.2), (u+.6, 1.2), (u-.6, 1.2)])], -1, 10.4) for u in (-4.6, 4.6)]+[([tuple(v+O) for v in e.ring([(-.9, s*3.5-.9), (.9, s*3.5-.9), (.9, s*3.5+.9), (-.9, s*3.5+.9)])], -1, 9.6) for s in (-1, 1)]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(np.array(g.representative_point().coords[0])+O) for g in [K_, H_, M_]+L_])

@make
def seoulhist():
    """서울역사박물관(2002): 밝은 화강암과 유리로 지은 낮고 긴 세 층 집. 앞마당에 옛 전차 한 량"""
    O = np.array([4050., -4995.]); g = rel(pick(4047.5, -4995.4, 7625), O, .4); c = C; p, d = Part(), Part(); H = 16.0; S, K = c["granite"], c["stoneg"]
    stonewin(p, d, g, -2, H, [(.9, 4.6, ""), (6.6, 9.6, ""), (11.0, 13.6, "")], 5.4, 3.6, S, K, c["sash"], .5, 14); lid(p, g, H-.1, c["roofc"]); band(p, Z_(g), -2, .7, .25, K); band(p, Z_(g), 5.4, 6.0, .3, K); band(p, Z_(g), H-1.6, H+.2, .9, K); u = g.buffer(-14, join_style="mitre")
    for q in shapely.get_parts(u):
        if q.area > 120: prism(p, q, H-.1, H+4.2, c["stnglass"], c["copperg"]); mullions(d, q, H, H+3.6, 2.4, .1, .16, c["fin"]); band(p, Z_(q), H+3.6, H+4.6, 1.0, c["copperg"])
    rooftop(p, g, H, 7, 5); s_, r, o, L, a_, b_ = side(g, (.25, 1)); e = Frame(s_, r, o); w = min(11., L*.2); box(p, e, 0, 1.6, 0, H-1.7, w, 1.7, c["stnglass"], c["fin"]); [box(d, e, x, 3.4, 0, H-1.7, .1, .16, c["fin"]) for x in np.arange(-w, w+.1, 2.2)]; box(p, e, 0, 4.6, 5.2, 5.9, w+1.5, 3.4, c["whst"], c["whst"], c["soffit"]); q = s_+o*8.1; letters(p, "서울역사박물관", (q[0], 6.7, q[1]), r, 1.5, .2, c["letterk"]); [box(p, e, 0, 8.4+.36*i, -2, .5-.16*i, w+2, .2, c["stair"], c["stair"]) for i in range(4)]
    B = blk(g, O, -3, H, .8)+[([tuple(v+O) for v in e.ring([(-w, 0), (w, 0), (w, 3.4), (-w, 3.4)])], -2, H-1.7)]
    t = Frame(s_+o*19+r*L*.22, r, o)   # 전차
    prism(p, shapely.Polygon(t.ring([(-6.6, -1.0), (-6.0, -1.2), (6.0, -1.2), (6.6, -1.0), (6.6, 1.0), (6.0, 1.2), (-6.0, 1.2), (-6.6, 1.0)])), .75, 1.75, c["tramg"], None, c["dark"]); prism(p, shapely.Polygon(t.ring([(-6.5, -.95), (-5.9, -1.14), (5.9, -1.14), (6.5, -.95), (6.5, .95), (5.9, 1.14), (-5.9, 1.14), (-6.5, .95)])), 1.75, 2.75, c["glassd"]); prism(p, shapely.Polygon(t.ring([(-6.7, -1.05), (-6.1, -1.25), (6.1, -1.25), (6.7, -1.05), (6.7, 1.05), (6.1, 1.25), (-6.1, 1.25), (-6.7, 1.05)])), 2.75, 3.15, c["tramc"], c["tramc"], c["tramc"])
    [box(d, t, x, s*1.16, 1.75, 2.75, .09, .05, c["tramc"]) for x in np.arange(-5.9, 6.0, .98) for s in (-1, 1)]; box(p, t, 0, 0, 3.15, 3.5, 4.8, .55, c["tramc"], c["tramc"]); box(p, t, 0, 0, .35, .78, 4.4, .75, c["dark"]); [box(p, t, x+k, 0, 0, .7, .34, .72, c["iron"], c["iron"]) for x in (-2.9, 2.9) for k in (-.6, .6)]; [box(p, t, 0, s*.72, -.2, .1, 9, .05, c["iron"], c["iron"]) for s in (-1, 1)]; B.append(([tuple(v+O) for v in t.ring([(-6.6, -1.2), (6.6, -1.2), (6.6, 1.2), (-6.6, 1.2)])], -1, 3.5))
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(np.array(g.representative_point().coords[0])+O)])

@make
def nodeul():
    """노들섬(2019): 검은 상자 모양 공연장(라이브하우스)과 나무 널마루로 이은 낮은 집들"""
    O = np.array([2990., 860.]); V, A_, D_, E_ = (rel(pick(x, z, a), O, .3) for x, z, a in ((2964.7, 816.3, 2274), (2948.3, 887.2, 993), (3073.3, 898.6, 559), (3047.1, 943.8, 202))); c = C; p, d = Part(), Part(); B = []
    prism(p, V, -2, 4.2, c["glassd"]); mullions(d, V, 0, 4.2, 2.6, .1, .14, c["fin"]); lid(p, V, 4.2, c["soffit"], False); wall(p, Z_(V), 4.2, 15.5, c["corr"]); band(p, Z_(V), 4.0, 4.7, .3, c["dark"]); band(p, Z_(V), 14.9, 15.8, .2, c["dark"]); lid(p, V, 15.5, c["roofc"]); rooftop(p, V, 15.5, 5, 8); B += blk(V, O, -3, 15.5, .4)
    for g, h in ((A_, 8.4), (D_, 8.4), (E_, 4.6)):
        stonewin(p, d, g, -2, h, [(.3, 3.3, "")]+([(4.7, 7.2, "")] if h > 6 else []), 4.2, 3.3, c["corr"], c["fin"], c["sash"], .35, 14); lid(p, g, h, c["roofc"]); band(p, Z_(g), h-.5, h+.4, 1.1, c["fin"]); B += blk(g, O, -3, h, .4)
        if h > 6: band(p, Z_(g), 3.7, 4.3, 1.6, c["fin"])
    s_, r, o, L, *_ = side(V, (.6, .8)); q = s_+o*.3; letters(p, "노들섬", (q[0]-r[0]*L*.2, 11.0, q[1]-r[1]*L*.2), r, 3.2, .3, c["letterw"]); letters(p, "LIVE HOUSE", (q[0]+r[0]*L*.2, 11.0, q[1]+r[1]*L*.2), r, 1.6, .3, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(np.array(g.representative_point().coords[0])+O) for g in (V, A_, D_, E_)])
