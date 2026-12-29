"""빠져 있던 이름난 건물 열넷 + 잠실실내체육관. 자리와 윤곽, 높이는 지도와 알려진 값, 겉의 짜임은 알려진 설명과 짐작 (사진과 대조하지 못함). 19_landmarks.py가 같은 이름 공간에서 읽는다"""
col("lgm", .42, .43, .44, .35, 9); col("lgg", .075, .090, .100, 0, 5); col("etfe", .60, .635, .645, .25, 3); col("rooft", .400, .150, .075, .3, 4); col("pvp", .022, .030, .050, 0, 5); col("fkig", .160, .205, .235, 0, 12)
col("seatn", .030, .055, .180, .3); col("seato", .480, .160, .040, .3); col("seatr", .360, .050, .045, .3); col("seatg", .050, .190, .095, .3); col("infld", .300, .190, .120, 0, 3); col("palg", .085, .150, .160, 0, 12); col("samg", .120, .160, .190, 0, 12); col("samd", .055, .075, .092, 0, 12); col("hyg", .130, .128, .120, 0, 12); col("sktg", .110, .170, .230, 0, 12); col("tubea", .46, .475, .485, .1, 9); col("woodr", .230, .070, .040, .25)
def parts_(x, z, r, O, tol=.2, table="building_part"):
    """둘레의 부분 건물들 (윤곽, 위, 아래)"""
    import duckdb; from common import ll; lo, la = 126.9245+x/88290, 37.5255-z/110950; k = r/88290; R = []
    for g, h, mh in duckdb.connect().sql(f"select geometry, height, min_height from '/home/user/geo-raw/{table}.parquet' where bbox.xmin<{lo+k} and bbox.xmax>{lo-k} and bbox.ymin<{la+k} and bbox.ymax>{la-k}").fetchall():
        for q in shapely.get_parts(shapely.transform(shapely.from_wkb(bytes(g)), lambda p: np.stack(ll(p[:, 0], p[:, 1]), 1))):
            if q.geom_type == "Polygon" and np.hypot(q.centroid.x-x, q.centroid.y-z) < r: R.append((shapely.simplify(shapely.transform(q, lambda v: v-O), tol), h or 0, mh or 0))
    return R
def inner_(g, O): return tuple(np.array(g.representative_point().coords[0])+O)
def belts(d, g, ys, h, out, m):
    """층마다 두르는 띠"""
    for y in ys: band(d, Z_(g), y, y+h, out, m)
def giwa(p, f, hu, hw, y, rise, over, m, lift=.9, gab=True, under=None):
    """기와지붕: 처마 끝이 살짝 들리고 오목하게 흐른다. gab이면 팔작, 아니면 사모지붕"""
    a, b = hu+over, hw+over; e, g_ = (max(hu*.80, hu-hw*.45), hw*.52) if gab else (.05, .05); ym = y+rise*(.46 if gab else 1); n = 17; t = np.linspace(0, 1, 7)[:, None]; s = np.linspace(-1, 1, n)[None]
    Y = y+(ym-y)*(.62*t**1.55+.38*t)+lift*np.abs(s)**5*(1-t)**2
    for k, (A, B, C_, D) in enumerate(((a, b, e, g_), (b, a, g_, e), (a, b, e, g_), (b, a, g_, e))):
        sg = 1 if k < 2 else -1; al = s*(A+(C_-A)*t); ac = np.broadcast_to(sg*(B+(D-B)*t), al.shape); u, w = (al, ac) if k % 2 == 0 else (ac, al); o = f.b*sg if k % 2 == 0 else f.a*sg
        grid(p, f(u, w, Y), np.stack([al, np.broadcast_to(t*np.hypot(B-D, ym-y), al.shape)], -1), m, [o[0], 1.2, o[1]], 40)
    if gab: gable(p, f, -e, e, g_, ym-.02, y+rise, m, C["woodr"], .25); box(p, f, 0, 0, y+rise-.1, y+rise+.55, e+.3, .28, C["slate"])
    lid(p, rect(f, -a+.15, a-.15, -b+.15, b-.15), y+.05, C["woodr"] if under is None else under, False)
def jip(p, d, f, hu, hw, y0, y1, nu, nw):
    """붉은 기둥과 창호를 낸 전각의 몸체 한 층"""
    prism(p, rect(f, -hu, hu, -hw, hw), y0, y1, C["creamw"])
    for sg, fr, L, n in ((1, 0, hu, nu), (-1, 0, hu, nu), (1, 1, hw, nw), (-1, 1, hw, nw)):
        o = (f.b if fr == 0 else f.a)*sg; t = f.a if fr == 0 else f.b; c0 = f.c+o*(hw if fr == 0 else hu); W = 2*L/n
        for i in range(n+1): lathe(d, tuple(c0+t*(-L+W*i)+o*.05), [(.24, y0), (.22, y1)], C["woodr"], 10)
        for i in range(n): e = Frame(c0+t*(-L+W*(i+.5))+o*.08, t); box(d, e, 0, 0, y0+.5, y1-(y1-y0)*.30, W/2-.42, .06, C["teal"]); box(d, e, 0, 0, y1-(y1-y0)*.27, y1-.05, W/2-.1, .10, C["tealr"])

@make
def lgtwin():
    """LG트윈타워(1986, SOM): 144 m 쌍둥이. 바깥 모서리가 다섯 단으로 깎여 내려가고 사이를 계단꼴 유리 홀이 잇는다. 윤곽과 단 높이는 지도"""
    O = np.array([420., -269.]); c = C; p, d = Part(), Part(); B = []; Q = parts_(420, -269, 95, O, .1); hi = [q for q in Q if q[1] >= 100]; lo = [q for q in Q if q[1] < 40]; print("LG", len(hi), len(lo))
    for g, h, _ in hi:
        prism(p, g, -2, h, c["lgg"], c["roofc"]); belts(d, g, np.arange(8.6, h-3, 3.95), 1.55, .22, c["lgm"]); band(p, Z_(g), h-3.2, h+1.0, .26, c["lgm"]); band(p, Z_(g), -2, .8, .3, c["granite"])
        if g.area > 1000: mullions(d, g, 8.6, h-3, 9.2, .8, .30, c["lgm"]); rooftop(p, g, h, 4, int(h+g.centroid.x)); [letters(p, "LG", (q[0]+o[0]*.5, h-7.5, q[1]+o[1]*.5), r, 5.2, .4, c["crim"]) for v in ((.3, 1), (-.3, -1)) for q, r, o, *_ in [side(g, v)]]
        B += blk(g, O, -3, h, .4)
    for g, h, _ in lo: prism(p, g, -2, h, c["stnglass"], c["stnglass"]); mullions(d, g, 0, h, 2.0, .09, .12, c["fin"], np.arange(4, h+.1, 4), c["fin"], .14); band(p, Z_(g), h-.12, h+.08, .10, c["fin"]); B += blk(g, O, -3, h, .3)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[inner_(g, O) for g, *_ in Q]+[tuple(O)])

@make
def samsungtown():
    """삼성타운 서초(2008, KPF): 전자 203 m, 물산과 생명 150 m. 맞물린 푸른 회색 유리 덩어리가 층을 건너 어긋난다"""
    O = np.array([9020., 3225.]); c = C; p, d = Part(), Part(); B = []; E_ = rel(pick(9055.3, 3206.4, 5642), O, .5); M_, L_ = rel(pick(8990.4, 3278.0, 1727), O, .5), rel(pick(8954.0, 3186.5, 1507), O, .5)
    z0, z1 = 3206.4-225-28-3000, 3206.4+40-3225; tw = E_.intersection(shapely.box(-200, -46.6, 200, 21.0)); tw = max(shapely.get_parts(tw), key=lambda q: q.area); lo = E_.difference(tw.buffer(.05)); print("삼성", round(tw.area), [round(q.area) for q in shapely.get_parts(lo)])
    for q in shapely.get_parts(lo):
        if q.area > 30: prism(p, q, -2, 22, c["samd"], c["roofc"]); mullions(d, q, 0, 22, 3.0, .10, .3, c["fin"], np.arange(5.5, 21, 5.5), c["fin"], .25); band(p, Z_(q), 21, 22.8, .4, c["fin"]); rooftop(p, q, 22, 4, 8); B += blk(q, O, -3, 22, .6)
    for g, H, nm_, k0 in ((tw, 203.0, "SAMSUNG", 0), (M_, 150.0, "", 1), (L_, 150.0, "", 2)):
        prism(p, g, -2, H, c["samg"], c["roofc"]); f, hu, hw = long_(g); belts(d, g, np.arange(6.0, H-4, 4.2), .30, .10, c["fin"]); mullions(d, g, 6, H-1, 3.0, .10, .16, c["fin"])
        for i, (s, a, b) in enumerate(((1, .12, .46), (-1, .40, .80), (1, .62, .985))):   # 맞물려 내민 덩어리
            s = s if k0 != 1 else -s; q = g.buffer(1.5, join_style="mitre").intersection(rect(f, *((.04*hu, hu*2) if s > 0 else (-hu*2, -.04*hu)), -hw*2, hw*2)); q = max(shapely.get_parts(q), key=lambda v: v.area); y0, y1 = H*a, H*b; prism(p, q, y0, y1, c["samd"] if i != 1 else c["samg"], c["fin"], c["fin"]); mullions(d, q, y0, y1, 1.5, .09, .34, c["fin"], np.arange(y0+4.2, y1-1, 4.2), c["fin"], .22)
        band(p, Z_(g), H-1.2, H+2.4, .15, c["fin"]); band(p, Z_(g), 5.2, 6.0, .5, c["fin"]); rooftop(p, g, H, 4, k0+3); B += blk(g, O, -3, H, .6)
        if nm_: q, r, o, L, *_ = side(g, (1, .2)); letters(p, nm_, (q[0]+o[0]*1.9, H-6.5, q[1]+o[1]*1.9), r, 3.0, .3, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[inner_(g, O) for g in (E_, tw, M_, L_)])

@make
def posttower():
    """서울중앙우체국 포스트타워(2007): 아래는 한 덩어리, 위로 갈수록 V자로 벌어지는 두 화강암 탑과 그 사이의 유리. 21층"""
    O = np.array([5095.1, -4010.7]); g = rel(pick(*O, 3247), O, .8); c = C; p, d = Part(), Part(); H, h0 = 90.0, 13.0; S = c["whitep"]; ax = np.array([.10, 1.0]); f = Frame((0, 0), ax/np.hypot(*ax)); B = []; W = lambda y: 3.4+(y-h0)/(H-h0)*8.8
    stonewin(p, d, g, -2, h0, [(.6, 5.4, ""), (7.4, 11.2, "")], 5.2, 4.0, c["granite"], c["stoneg"], c["sash"], .5, 8); lid(p, g, h0, c["roofc"]); band(p, Z_(g), h0-.9, h0+.5, .35, c["granite"]); B += blk(g, O, -3, h0, .8)
    g2 = g.buffer(-1.6, join_style="mitre")
    for s in (-1, 1):
        cut = lambda y: max(shapely.get_parts(g2.intersection(rect(f, *((W(y), 200) if s > 0 else (-200, -W(y))), -200, 200))), key=lambda q: q.area); Y = np.r_[h0, np.arange(h0+3.9, H-3, 3.9), H]; R = []
        for y in Y:
            P = Z_(shapely.simplify(cut(y), .05)); k = int((np.abs((P-f.c)@f.a)+(P-f.c)@f.b*1e-3).argmax()); R.append(np.roll(P, -k, 0))
        n = min(len(r) for r in R); same = all(len(r) == n for r in R)
        if same: loft(p, [(y, r) for y, r in zip(Y, R)], S, smooth=12)
        else: [prism(p, shapely.Polygon(R[i]), Y[i], Y[i+1], S, S) for i in range(len(Y)-1)]
        for i, y in enumerate(Y[:-1]):   # 층마다 긴 창 띠
            q = shapely.Polygon(R[i])
            for a, b, L, t, o in face(q):
                if L < 5: continue
                inn_ = abs(((a+b)/2-f.c)@f.a) < W(y)+1.2 and abs(t@f.b) > .8; box(d, Frame((a+b)/2+o*.03, t), 0, 0, y+(1.0 if not inn_ else .15), y+(3.0 if not inn_ else 3.75), L/2-(1.1 if not inn_ else .3), .07, c["glassd"] if not inn_ else c["fkig"])
                if not inn_: [box(d, Frame(a+t*(1.1+(L-2.2)*j/max(1, round(L/2.6)))+o*.09, t), 0, 0, y+1.0, y+3.0, .10, .08, c["fin"]) for j in range(max(1, round(L/2.6))+1)]
        top = shapely.Polygon(R[-1]); lid(p, top, H, c["roofc"]); band(p, Z_(top), H-1.4, H+1.2, .25, S); rooftop(p, top, H, 3, s+4); B += blk(shapely.Polygon(R[len(R)//2]), O, h0, H, .8)
    mid = lambda y: g2.buffer(-3.5, join_style="mitre").intersection(rect(f, -W(y)-.3, W(y)+.3, -200, 200)); Y = np.arange(h0, H*.80, 3.9)   # 사이의 유리
    for y in Y: [prism(p, q, y, y+3.9, c["fkig"], c["fin"]) for q in shapely.get_parts(mid(y)) if q.area > 5]
    B += blk(max(shapely.get_parts(mid(H*.5)), key=lambda q: q.area), O, h0, H*.8, .8)
    for v in ((-1, .1),): q, r, o, L, *_ = side(g, v); letters(p, "서울중앙우체국", (q[0]+o[0]*.5, 12.0, q[1]+o[1]*.5), r, 1.6, .2, c["crim"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(O), inner_(g, O)])

@make
def folkmuseum():
    """국립민속박물관(1972): 넓은 화강암 단 위에 옛 건물 셋을 본뜬 콘크리트 집. 가운데 법주사 팔상전을 닮은 5층, 동쪽 3층, 서쪽 2층. 앞은 남쪽, 불국사 청운교를 닮은 계단"""
    O = np.array([4813., -6233.]); c = C; p, d = Part(), Part(); Q = parts_(4813, -6233, 90, O, .4); at = lambda x, z, a: min((q for q in Q if abs(q[0].area-a) < a*.08), key=lambda q: np.hypot(q[0].centroid.x+O[0]-x, q[0].centroid.y+O[1]-z))[0]; Bs = at(4813, -6233, 9578); K, S = c["stoneg"], c["granite"]; B = []; hb = 7.0
    stonewin(p, d, Bs, -2, hb, [(1.2, 4.6, "")], 7.2, 1.5, S, K, c["sash"], .5, 18); lid(p, Bs, hb, c["pavw"]); band(p, Z_(Bs), hb-.7, hb+.05, .35, K); B += blk(Bs, O, -3, hb, .8)
    ed = Bs.buffer(-.5, join_style="mitre").exterior; n = int(ed.length/2.4)   # 난간: 돌기둥과 가로대
    for i in range(n): q = np.array(ed.interpolate(ed.length*i/n).coords[0]); r = np.array(ed.interpolate(ed.length*((i+1) % n)/n).coords[0]); box(d, Frame(q, (1, 0)), 0, 0, hb, hb+1.15, .13, .13, K); t = r-q; L = np.hypot(*t); L < 3.2 and box(d, Frame((q+r)/2, t), 0, 0, hb+.72, hb+.90, L/2, .09, K)
    gc = at(4808, -6206, 1357); f, hu, hw = long_(gc); m = np.array(at(4808, -6213, 262).centroid.coords[0]); f = Frame(m, (1, 0)); y = hb; ws = (13.0, 10.6, 8.3, 6.2, 4.3); hs = (4.6, 3.3, 3.1, 2.9, 2.7)
    for k, (w, h) in enumerate(zip(ws, hs)):
        jip(p, d, f, w, w, y, y+h, 5 if k < 2 else 3, 5 if k < 2 else 3); last = k == 4; r_ = 4.6 if last else 2.2; giwa(p, f, w, w, y+h, r_ if last else (h+r_)*.62, 2.4 if k < 2 else 2.0, c["slate"], .7, gab=False) if last else None
        if not last:   # 층 사이의 치마 지붕
            a, b, w2 = w+2.3, w+2.3, ws[k+1]-.1; s = np.linspace(-1, 1, 17)[None]; t = np.linspace(0, 1, 5)[:, None]; Y = y+h+r_*(.6*t**1.5+.4*t)+.7*np.abs(s)**5*(1-t)**2
            for j in range(4): al = s*(a+(w2-a)*t); ac = np.broadcast_to((1 if j < 2 else -1)*(a+(w2-a)*t), al.shape); u, v = (al, ac) if j % 2 == 0 else (ac, al); o = (f.b if j % 2 == 0 else f.a)*(1 if j < 2 else -1); grid(p, f(u, v, Y), np.stack([al, np.broadcast_to(t*3, al.shape)], -1), c["slate"], [o[0], 1.2, o[1]], 40)
            lid(p, rect(f, -a+.15, a-.15, -a+.15, a-.15), y+h+.05, c["woodr"], False)
        B.append(([tuple(v+O) for v in f.ring([(-w, -w), (w, -w), (w, w), (-w, w)])], hb-1, y+h+r_)); y += h+r_
    top = y; lathe(p, tuple(m), [(.5, top-.3), (.75, top), (.35, top+.4), (.7, top+.8), (.3, top+1.2), (.55, top+1.6), (.2, top+2.0), (.05, top+4.4)], c["bronze"], 16, 40)
    for a_, x, z, fl, H in ((510, 4856, -6243, 3, 19), (793, 4793, -6267, 2, 15)):
        g = at(x, z, a_); f, hu, hw = long_(g); hu -= 1.6; hw -= 1.6; y = hb*0; st = (H-4.2)/fl
        for k in range(fl):
            q = 1-.14*k; jip(p, d, f, hu*q, hw*q, y, y+st-1.1, 5, 3); last = k == fl-1
            if last: giwa(p, f, hu*q, hw*q, y+st-1.1, 5.2, 2.0, c["slate"], .8)
            else:
                a, b = hu*q+2.0, hw*q+2.0; w2, v2 = hu*(q-.14)-.1, hw*(q-.14)-.1; s = np.linspace(-1, 1, 17)[None]; t = np.linspace(0, 1, 5)[:, None]; Y = y+st-1.1+1.5*(.6*t**1.5+.4*t)+.6*np.abs(s)**5*(1-t)**2
                for j in range(4): A, A2, D_, D2_ = (a, w2, b, v2) if j % 2 == 0 else (b, v2, a, w2); al = s*(A+(A2-A)*t); ac = np.broadcast_to((1 if j < 2 else -1)*(D_+(D2_-D_)*t), al.shape); u, v = (al, ac) if j % 2 == 0 else (ac, al); o = (f.b if j % 2 == 0 else f.a)*(1 if j < 2 else -1); grid(p, f(u, v, Y), np.stack([al, np.broadcast_to(t*2.6, al.shape)], -1), c["slate"], [o[0], 1.2, o[1]], 40)
                lid(p, rect(f, -a+.15, a-.15, -b+.15, b-.15), y+st-1.05, c["woodr"], False)
            y += st
        B += blk(g, O, -3, H, .5)
    q, r, o, L, *_ = side(Bs, (0, 1)); e = Frame(np.array([m[0], q[1]]), r, o); n = 36   # 남쪽의 두 단 계단
    for i in range(n): box(p, e, 0, .33*(i+.5)+.1, -2, hb-.19*(i+1), 6.5, .165, c["stair"], c["stair"])
    for s in (-1, 1): box(p, e, s*7.0, .165*n, -2, 1.2, .45, .165*n+.3, S, S)
    for i in range(0, n, 4): B.append(([tuple(v+O) for v in e.ring([(-6.5, .33*i), (6.5, .33*i), (6.5, .33*(i+4)), (-6.5, .33*(i+4))])], -2, max(hb-.19*(i+2.5), .2)))
    letters(p, "국립민속박물관", (e(0, .4)[0]+r[0]*18, 5.6, e(0, .4)[1]+r[1]*18), r, 1.3, .15, c["bronze"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[inner_(g, O) for g, *_ in Q]+[tuple(O)])

@make
def fkitower():
    """전경련회관(2013, Smith Gill): 246 m. 층마다 창은 15도 아래로, 창 밑 벽은 30도 위로 기울여 태양광 판을 붙인 톱니 벽. 아래에 달걀꼴 회의동"""
    O = np.array([-404.1, 369.3]); g = rel(pick(*O, 2582), O, .4); cf = rel(pick(-345.5, 343.9, 3040), O, .5); c = C; p, d = Part(), Part(); H = 240.0; fl = 3.98; g0 = g.buffer(-1.2, join_style="mitre"); R = [(-2.0, g0), (11.0, g0)]; m = [c["glassd"]]; y = 11.0
    while y < H-fl: R += [(y+2.55, g0.buffer(.72, join_style="mitre")), (y+fl, g0)]; m += [c["fkig"], c["pvp"]]; y += fl
    def rg(q): P = Z_(q); k = int((P@np.array([1., .37])).argmax()); return np.roll(P, -k, 0)
    loft(p, [(a, rg(q)) for a, q in R], m, smooth=5); lid(p, g0, y, c["roofc"]); prism(p, g0.difference(g0.buffer(-1.0, join_style="mitre")), y, H+6, c["fkig"], c["fin"]); mullions(d, g0, 0, 11, 3.2, .16, .3, c["fin"], [5.5], c["fin"], .3)
    for a, b, L, t, o in face(g0):   # 층마다 창틀
        n = max(1, round(L/3.0))
        for i in range(n+1):
            for k in range(0, len(R)-2, 2): q = a+t*L*i/n; y_ = R[k+1][0]; tube(d, [[q[0]+o[0]*.03, y_, q[1]+o[1]*.03], [q[0]+o[0]*.76, y_+2.55, q[1]+o[1]*.76]], .05, c["fin"], 4)
    P = Z_(cf.buffer(-4).buffer(4)); cc = P.mean(0); R2 = [(yy, cc+(P-cc)*k) for yy, k in ((-1, .82), (3, .90), (7, .97), (10.5, 1.0), (13.5, .96), (15.6, .84))]; loft(p, R2, [c["glassd"], c["stripw"], c["stripw"], c["stripw"], c["stripw"]], smooth=60); lid(p, shapely.Polygon(R2[-1][1]), 15.6, c["roofc"])
    q, r, o, L, *_ = side(g0, (.5, 1)); letters(p, "FKI TOWER", (q[0]+o[0]*.9, 9.2, q[1]+o[1]*.9), r, 1.6, .2, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -3, H, .6)+blk(cf, O, -3, 15, 1.2), gone=[], clear=[tuple(O), inner_(cf, O)])

@make
def anglican():
    """성공회 서울주교좌성당(1926·1996): 십자 평면의 로마네스크 성당. 아래는 화강암, 위는 붉은 벽돌, 주황 기와지붕, 가운데 네모 탑. 축은 서북서~동남동"""
    O = np.array([4553., -4611.9]); g = rel(pick(*O, 1478), O, .8); c = C; p, d = Part(), Part(); a = np.array([.923, .385]); f = Frame((0, 0), a); P = Z_(g); U, W_ = (P-f.c)@f.a, (P-f.c)@f.b; wc = np.median([W_[(U > -24) & (U < -8)].min(), W_[(U > -24) & (U < -8)].max()]) if ((U > -24) & (U < -8)).any() else 0; f = Frame(f.c+f.b*wc, a); S, Bk, Rf = c["rough"], c["brickr"], c["rooft"]; B = []
    u0, u1 = U.min(), U.max(); print("성공회", round(u0, 1), round(u1, 1), round(W_.min()-wc, 1), round(W_.max()-wc, 1)); hw, ha = 5.4, 10.0; tw = 16.5; cu = 5.0
    def hall(fr, a0, a1, w, y1, yr, rows, ends=(True, True)):
        """화강암 위에 벽돌을 쌓고 아치 창을 낸 박공 집"""
        R_ = ccw(np.array(rect(fr, a0, a1, -w, w).exterior.coords)[:-1])
        for i in range(4): q0, q1 = R_[i], R_[(i+1) % 4]; L = np.hypot(*(q1-q0)); fwall(p, q0, q1, -2, 3.4, [(s0, s1, 1.2, 2.9, .4, c["sash"], "r") for s0, s1 in bays(L, 3.4, .8, .8)] if rows else [], S, S); fwall(p, q0, q1, 3.4, y1, [(s0, s1, v0, v1, .45, c["stained"], "r") for v0, v1 in rows for s0, s1 in bays(L, 3.4, 1.0, .8)], Bk, S)
        band(p, R_, y1-.55, y1, .22, S); band(p, R_, 3.2, 3.6, .15, S); gable(p, fr, a0, a1, w, y1, yr, Rf, Bk, .5, ends); B.append(([tuple(np.array(v)+O) for v in R_], -3, y1))
    fx = Frame(f(cu, 0), f.b)
    hall(f, u0+8.5, cu-5, hw, 13.2, 17.4, [(9.2, 12.0)]); hall(f, cu+5, u1-6.5, hw, 12.4, 16.2, [(5.0, 10.6)]); hall(fx, -tw, tw, hw, 13.2, 17.4, [(5.2, 7.6), (9.0, 12.0)])
    for s in (-1, 1):   # 곁칸: 낮은 외쪽지붕
        lo_, hi_ = (hw-.2, ha) if s > 0 else (-ha, -hw+.2); R_ = ccw(np.array(rect(f, u0+8.5, cu-6, lo_, hi_).exterior.coords)[:-1])
        for i in range(4): q0, q1 = R_[i], R_[(i+1) % 4]; L = np.hypot(*(q1-q0)); fwall(p, q0, q1, -2, 3.4, [], S); fwall(p, q0, q1, 3.4, 6.6, [(s0, s1, 3.8, 5.8, .4, c["stained"], "r") for s0, s1 in bays(L, 3.4, .95, .8)], Bk, S)
        V = lambda u, w, y: f(u, w, y); quad(p, V(u0+8.2, s*(ha+.5), 6.4), V(cu-6, s*(ha+.5), 6.4), V(cu-6, s*(hw-.1), 9.0), V(u0+8.2, s*(hw-.1), 9.0), Rf, [(0, 0), (20, 0), (20, 5.3), (0, 5.3)], [f.b[0]*s, 1.5, f.b[1]*s]); B.append(([tuple(np.array(v)+O) for v in R_], -3, 7.5))
    # 앞쪽 현관채와 작은 탑 둘
    hall(Frame(f(u0+4.5, 0), f.b), -12.2, 12.2, 4.3, 8.6, 11.6, [(4.6, 7.4)])
    for s in (-1, 1): q = f(u0+4.5, s*8.6); box(p, Frame(q, f.a), 0, 0, 0, 13.4, 1.9, 1.9, S); [box(d, Frame(q, f.a), x*1.92, z*1.92, 10.4, 12.6, .42 if z else .05, .05 if z else .42, c["dark"]) for x, z in ((1, 0), (-1, 0), (0, 1), (0, -1))]; spire(p, tuple(q), 2.9, 13.4, 16.6, Rf, 4, np.arctan2(f.a[1], f.a[0])+np.pi/4); cross_(d, tuple(q), 16.5, 1.2, c["steel"])
    # 가운데 큰 탑
    ft = Frame(f(cu, 0), f.a); R_ = ccw(np.array(rect(ft, -5.6, 5.6, -5.6, 5.6).exterior.coords)[:-1])
    for i in range(4): q0, q1 = R_[i], R_[(i+1) % 4]; L = np.hypot(*(q1-q0)); fwall(p, q0, q1, 10, 25.5, [(s0, s1, 18.6, 23.4, .7, c["dark"], "r") for s0, s1 in bays(L, 2.6, 1.5, 1.6)]+[(s0, s1, 14.6, 16.8, .4, c["stained"], "r") for s0, s1 in bays(L, 3.4, .8, 1.6)], S, S)
    band(p, R_, 25.0, 25.9, .35, S); band(p, R_, 17.4, 17.9, .2, S); band(p, R_, 13.4, 13.8, .2, S); spire(p, tuple(ft.c), 8.3, 25.9, 30.2, Rf, 4, np.arctan2(f.a[1], f.a[0])+np.pi/4); cross_(d, tuple(ft.c), 30.0, 2.4, c["gildc"]); B.append(([tuple(np.array(v)+O) for v in R_], 9, 27))
    for s in (-1, 1):
        for e in (-1, 1): q = ft(e*5.3, s*5.3); lathe(p, tuple(q), [(1.0, 10), (1.0, 26.6), (1.15, 26.7), (1.15, 27.2), (.02, 29.4)], S, 12, 30)
    # 동쪽 끝의 반원 제단
    A = f(u1-6.5, 0); th0 = np.arctan2(f.a[1], f.a[0]); lathe(p, tuple(A), [(5.3, -2), (5.3, 3.4)], S, 28, 40, th0-np.pi/2, th0+np.pi/2); lathe(p, tuple(A), [(5.25, 3.4), (5.25, 10.2)], Bk, 28, 40, th0-np.pi/2, th0+np.pi/2); lathe(p, tuple(A), [(5.8, 10.0), (3.2, 12.0), (.05, 13.4)], Rf, 28, 40, th0-np.pi/2, th0+np.pi/2); lathe(p, tuple(A), [(5.5, 9.6), (5.5, 10.2)], S, 28, 40, th0-np.pi/2, th0+np.pi/2)
    for t in np.linspace(-1.1, 1.1, 5): v = np.array([np.cos(th0+t), np.sin(th0+t)]); box(d, Frame(A+v*5.27, (-v[1], v[0])), 0, 0, 4.8, 8.4, .45, .06, c["stained"])
    q = f(u0+.15, 0); e = Frame(q, f.b); box(d, e, 0, 0, 0, 3.4, 1.5, .12, c["doorw"]); box(p, e, 0, 0, 3.4, 3.8, 1.9, .3, S)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(O), inner_(g, O)])

@make
def hyatt():
    """그랜드 하얏트 서울(1978): 남산 남쪽 비탈에 병풍처럼 휘어 선 114 x 29, 70 m의 거울 유리 건물과 낮은 기단"""
    O = np.array([6421., -1547.8]); g = rel(pick(6438, -1543, 2062, "building_part"), O, .15); lo = rel(pick(*O, 14183), O, .8); c = C; p, d = Part(), Part(); H = 70.0; hl = 11.0
    prism(p, g, -2, H, c["hyg"], c["roofc"]); mullions(d, g, hl, H-2.4, 4.1, .16, .16, c["brzp"], np.arange(hl+3.2, H-3, 3.2), c["brzp"], .22); band(p, Z_(g), H-2.4, H+1.2, .3, c["brzp"]); rooftop(p, g, H, 5, 11)
    r = lo.difference(g.buffer(.05)); B = blk(g, O, -3, H, .6)
    for q in shapely.get_parts(r.buffer(-.4, join_style="mitre").buffer(.35, join_style="mitre")):
        if q.geom_type != "Polygon" or q.area < 40: continue
        q = shapely.Polygon(q.exterior); stonewin(p, d, q, -2, hl, [(.6, 4.2, ""), (6.0, 9.0, "")], 5.4, 4.2, c["beigep"], c["stoneg"], c["sash"], .5, 9); lid(p, q, hl, c["roofc"]); band(p, Z_(q), hl-.8, hl+.6, .35, c["stoneg"]); rooftop(p, q, hl, 6, 5); B += blk(q, O, -3, hl, .9)
    for v in ((-.6, -1), (.6, 1)): q, r_, o, L, *_ = side(g, v); letters(p, "GRAND HYATT", (q[0]+o[0]*.6, H-6, q[1]+o[1]*.6), r_, 3.2, .3, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=[tuple(O), inner_(lo, O), inner_(g, O)])

def homes(O, L_, glass, frame, fl=3.05, crown=6.0):
    """고층 주상복합 탑들: 층마다 얇은 띠, 모서리의 굵은 살, 물러난 꼭대기"""
    p, d = Part(), Part(); B = []; K = []; c = C
    for x, z, a, H, n in L_:
        g = rel(pick(x, z, a, r=90), O, .5); K.append(inner_(g, O)); prism(p, g, -2, H, c[glass], c["roofc"]); belts(d, g, np.arange(9, H-1, fl*2), .55, .16, c[frame]); mullions(d, g, 9, H, 5.2, .5, .34, c[frame]); band(p, Z_(g), 7.4, 9.0, .5, c["granite"]); band(p, Z_(g), H-1.4, H+1.0, .4, c[frame])
        q = g.buffer(-4.2, join_style="mitre"); q = max(shapely.get_parts(q), key=lambda v: v.area); prism(p, q, H, H+crown, c[glass], c["roofc"]); band(p, Z_(q), H+crown-.8, H+crown+.6, .3, c[frame]); m = np.array(q.centroid.coords[0]); box(p, Frame(m, long_(g)[0].a), 0, 0, H+crown, H+crown+3.2, 5, 3.4, c["fin"], c["roofc"]); B += blk(g, O, -3, H, .8)
        if n: s_, r, o, L, *_ = side(g, (.2, -1)); letters(p, n, (s_[0]+o[0]*.6, H-6.5, s_[1]+o[1]*.6), r, 4.0, .3, c["letterw"])
    return p, d, B, K

@make
def towerpalace():
    """타워팰리스(2002~2004): 도곡동의 주상복합 일곱 채. G동은 264 m, 세 갈래로 벌어진 평면. 높이는 지도"""
    O = np.array([11450., 4110.]); p, d, B, K = homes(O, [(11351.1, 4255.8, 2251, 264, "G"), (11522.8, 4124.3, 1754, 234, "B"), (11561.1, 4063.3, 1762, 211, "A"), (11483.6, 4183.5, 1996, 211, "C"), (11454.0, 3990.9, 2770, 191, "E"), (11538.1, 3944.7, 2813, 191, "F"), (11408.3, 4148.4, 2191, 154, "D")], "palg", "fin")
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=K)

@make
def hyperion():
    """목동 하이페리온(2003): 256·239·201 m의 주상복합 세 채와 그 아래 현대백화점"""
    O = np.array([-4380., -160.]); p, d, B, K = homes(O, [(-4335.6, -181.9, 1836, 256, "A"), (-4406.6, -198.4, 1653, 239, "B"), (-4423.4, -117.4, 1678, 201, "C")], "tradeg", "beigep"); g = rel(pick(-4353.6, -114.3, 5337), O, .5); c = C; H = 38.0
    stonewin(p, d, g, -2, H, [(.4, 6.2, "")], 7.0, 6.0, c["beigep"], c["stoneg"], c["glassd"], .5, 9); lid(p, g, H, c["roofc"]); band(p, Z_(g), H-1.5, H+1.0, .4, c["stoneg"]); band(p, Z_(g), 7.0, 8.4, .45, c["stoneg"]); mullions(d, g, 9, H-1.6, 7.4, .5, .25, c["stoneg"]); rooftop(p, g, H, 10, 2); B += blk(g, O, -3, H, .8)
    for v in ((1, .3), (.3, 1)): s_, r, o, L, *_ = side(g, v); letters(p, "현대백화점", (s_[0]+o[0]*.6, H-5.5, s_[1]+o[1]*.6), r, 3.2, .3, c["greenst"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=B, gone=[], clear=K+[inner_(g, O)])

@make
def tangent():
    """아이파크타워 탄젠트(2005, 리베스킨트): 삼성역 앞 63 x 11의 얇은 건물 서쪽 벽에 지름 62 m 강철 고리와 벽을 꿰뚫는 막대, 붉은 도형들"""
    O = np.array([12086.4, 1311.7]); g = rel(pick(*O, 613), O, .3); c = C; p, d = Part(), Part(); H = 69.0; prism(p, g, -2, H, c["samg"], c["roofc"]); mullions(d, g, 5, H-1, 3.0, .10, .14, c["fin"], np.arange(5, H-1, 4.1), c["fin"], .5); band(p, Z_(g), H-1.2, H+.8, .2, c["fin"]); rooftop(p, g, H, 3, 7)
    q, r, o, L, *_ = side(g, (-1, .2)); e = Frame(q, r, o); V = lambda u, w, y: [e(u, w)[0], y, e(u, w)[1]]; cy = 34.6; R = 31.0; th = np.linspace(0, 2*np.pi, 97)
    tube(p, [V(R*np.cos(t), 1.9, cy+R*np.sin(t)) for t in th], .85, c["whst"], 16)
    for t in np.arange(0, 2*np.pi, np.pi/8): tube(d, [V(R*np.cos(t), 1.9, cy+R*np.sin(t)), V(R*np.cos(t), 0, cy+R*np.sin(t))], .16, c["steel"], 8)
    def patch(pts, m, w=.22):
        P = np.array([V(u, w, y) for u, y in pts]); T_ = np.array([[P[0], P[i], P[i+1]] for i in range(1, len(P)-1)]); n = np.cross(T_[:, 1]-T_[:, 0], T_[:, 2]-T_[:, 0]); k = n@np.array([o[0], 0, o[1]]) < 0; T_[k] = T_[k][:, ::-1]; p.tris(T_, m, T_[..., [0, 1]], 5)
    patch([(-27, 14), (-3, 62), (8, 58), (-14, 10)], c["redst"], .24); patch([(4, 6), (28, 40), (30, 30), (14, 5)], c["whst"], .20); patch([(R*.62*np.cos(t)+3, cy+4+R*.62*np.sin(t)) for t in np.linspace(.2, 2.2, 14)], c["fin"], .17); [tube(d, [V(a, .3, b), V(a2, .3, b2)], .22, c["blacks"], 6) for a, b, a2, b2 in ((-28, 40, 26, 12), (-20, 60, 24, 50), (-10, 5, 22, 64))]
    tube(p, [V(-24, 5.5, 8), V(26, -13.5, 63)], .75, c["redst"], 14)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -3, H, .4), gone=[], clear=[tuple(O), inner_(g, O)])

@make
def sktower():
    """SK텔레콤 T타워(2004): 을지로의 149 m 파란 유리 탑. 저마다 기울인 유리판, 위쪽이 남쪽으로 꺾여 인사하듯 내민다"""
    O = np.array([5354.9, -4551.4]); g = rel(pick(*O, 2360), O, .5); c = C; p, d = Part(), Part(); H = 149.0; P = Z_(g); n = P[:, 1] > 0; Y = np.r_[-2, 6, np.arange(10, H, 3.9), H]; off = lambda y: np.interp(y, [0, 96, 124, H], [0, 0, 4.6, 4.6]); inw = lambda y: np.interp(y, [0, 96, 124, H], [0, 0, 2.2, 2.2])
    def ring(y, j=0.0): Q = P.copy(); Q[n, 1] += off(y); Q[~n, 1] += inw(y); return Q+(Q-Q.mean(0))/np.maximum(np.abs(Q-Q.mean(0)), 1)*j
    loft(p, [(y, ring(y)) for y in Y], [c["glassd"]]+[c["sktg"]]*(len(Y)-2), smooth=8); lid(p, shapely.Polygon(ring(H)), H, c["roofc"]); prism(p, shapely.Polygon(ring(H)).difference(shapely.Polygon(ring(H)).buffer(-.6, join_style="mitre")), H, H+1.6, c["fin"], c["fin"])
    rng = np.random.default_rng(4)   # 저마다 다른 쪽으로 기울인 창 모듈
    for i in range(len(P)):
        for a_, y0, y1 in ((0, y, y+3.9) for y in np.arange(10, H-4, 3.9)):
            Q0, Q1 = ring(y0), ring(y1); a, b, a1, b1 = Q0[i], Q0[(i+1) % len(P)], Q1[i], Q1[(i+1) % len(P)]; L = np.hypot(*(b-a)); m = max(1, round(L/3.6)); t = (b-a)/L; o = np.array([t[1], -t[0]])
            for k in range(m):
                e = rng.uniform(.04, .42, 4); s0, s1 = (k+.03)/m, (k+.97)/m; q = lambda A, B_, s, y, w: [(A+(B_-A)*s+o*w)[0], y, (A+(B_-A)*s+o*w)[1]]
                quad(d, q(a, b, s0, y0+.1, e[0]), q(a, b, s1, y0+.1, e[1]), q(a1, b1, s1, y1-.1, e[2]), q(a1, b1, s0, y1-.1, e[3]), c["sktg"], [(L*s0, y0), (L*s1, y0), (L*s1, y1), (L*s0, y1)], [o[0], 0, o[1]])
    rooftop(p, shapely.Polygon(ring(H)), H, 4, 6); q, r, o, L, *_ = side(g, (0, 1)); box(p, Frame(q+o*2.2, r), 0, 0, 5.2, 6.2, 12, 2.4, c["fin"], c["fin"], c["lamp"]); letters(p, "SK telecom", (q[0]+o[0]*(off(H)+.8), H-6, q[1]+o[1]*(off(H)+.8)), r, 3.4, .3, c["letterw"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -3, H, .5), gone=[], clear=[tuple(O), inner_(g, O)])

@make
def jabeolle():
    """뚝섬 자벌레(2010): 뚝섬유원지역에서 한강 쪽으로 자벌레처럼 휘어 나온 은빛 관. 기둥 위에 떠 있고 아래는 빈터. 앞쪽 끝은 땅으로 고개를 숙인다"""
    O = np.array([12469.9, -548.6]); g = rel(pick(*O, 3483, r=130), O, .3); c = C; p, d = Part(), Part(); P = np.array(g.exterior.coords)[:-1]; i0 = int(np.hypot(*(P-[-48, -5]).T).argmin()); i1 = int(np.hypot(*(P-[56.5, -111]).T).argmin()); a, b = (i0, i1); s1 = np.vstack([P[a:], P[:b+1]]) if b < a else P[a:b+1]; s2 = np.vstack([P[b:], P[:a+1]]) if a < b else P[b:a+1]; s2 = s2[::-1]; N = 90
    def rs(Q): s = np.r_[0, np.cumsum(np.hypot(*np.diff(Q, axis=0).T))]; k = np.linspace(0, s[-1], N); return np.stack([np.interp(k, s, Q[:, j]) for j in (0, 1)], 1)
    A, B_ = rs(s1), rs(s2); M_ = (A+B_)/2
    for _ in range(8): M_[1:-1] = (M_[:-2]+2*M_[1:-1]+M_[2:])/4
    s = np.r_[0, np.cumsum(np.hypot(*np.diff(M_, axis=0).T))]; k = s/s[-1]; w = np.interp(k, [0, .06, .2, .45, .75, .94, 1], [3.6, 6.4, 9.0, 8.4, 4.4, 3.6, 3.4]); T_ = np.gradient(M_, axis=0); T_ /= np.hypot(*T_.T)[:, None]; NN = np.stack([-T_[:, 1], T_[:, 0]], 1); y0 = np.interp(k, [0, .10, .22, 1], [2.8, 4.6, 6.0, 8.2]); hh = np.interp(k, [0, .08, .3, .7, 1], [2.4, 3.4, 4.2, 3.2, 2.7]); yc = y0+hh; th = np.linspace(0, 2*np.pi, 33); sg = lambda v: np.sign(v)*np.abs(v)**.82
    G = np.stack([np.stack([M_[:, 0]+NN[:, 0]*w*sg(np.cos(t)), yc+hh*sg(np.sin(t)), M_[:, 1]+NN[:, 1]*w*sg(np.cos(t))], -1) for t in th], 1); UV = np.stack([np.broadcast_to(s[:, None], G.shape[:2]), np.broadcast_to(th[None]*5, G.shape[:2])], -1); ctr = np.stack([M_[:, 0], yc, M_[:, 1]], -1)[:, None]; win = np.array([abs(np.sin((th[j]+th[j+1])/2)) < .30 for j in range(32)])
    for m, sel in ((c["tubea"], ~win), (c["glassd"], win)):
        for j in np.nonzero(sel)[0]: grid(p, G[:, j:j+2], UV[:, j:j+2], m, (G-ctr)[:, j:j+2], 60)
    for i in range(0, N, 2): tube(d, [list(ctr[i, 0]+(G[i, j]-ctr[i, 0])*1.012) for j in range(33)], .10, c["fin"], 5)
    for i in (0, N-1): t = T_[i]*(-1 if i == 0 else 1); Q = G[i, :-1]; Tt = np.array([[ctr[i, 0], Q[j], Q[(j+1) % 32]] for j in range(32)]); nn = np.cross(Tt[:, 1]-Tt[:, 0], Tt[:, 2]-Tt[:, 0]); kk = nn@np.array([t[0], 0, t[1]]) < 0; Tt[kk] = Tt[kk][:, ::-1]; p.tris(Tt, c["glassd"], Tt[..., [0, 1]], 5)
    Bl = []
    for i in range(6, N-2, 7):   # V자 기둥
        for sd in (-1, 1): q = M_[i]+NN[i]*sd*w[i]*.45; [tube(p, [[q[0], -1.5, q[1]], [q[0]+T_[i, 0]*e, y0[i]+.7, q[1]+T_[i, 1]*e]], .34, c["whst"], 12) for e in (-1.7, 1.7)]; Bl.append(([tuple(q+O+.5*np.array(v)) for v in ((-1, -1), (1, -1), (1, 1), (-1, 1))], -2, 4))
    for i in range(0, N-3, 3): Bl.append(([tuple(v+O) for v in (M_[i]-NN[i]*w[i]*.9, M_[i+3]-NN[i+3]*w[i+3]*.9, M_[i+3]+NN[i+3]*w[i+3]*.9, M_[i]+NN[i]*w[i]*.9)], float(y0[i]), float(y0[i]+2*hh[i])))
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=Bl, gone=[], clear=[tuple(O), inner_(g, O)])

@make
def botanic():
    """서울식물원 온실(2019): 지름 약 95 m의 접시꼴. 바깥이 높고 가운데가 낮은 지붕에 꽃잎 같은 투명 막(ETFE) 칸, 벽은 삼각형 유리 약 3천 장"""
    O = np.array([-7904.4, -4874.5]); g = rel(pick(*O, 6439), O, .2); c = C; p, d = Part(), Part(); m = np.array(g.centroid.coords[0]); R = np.sqrt(g.area/np.pi); n = 60; H = 27.0
    prof = [(R*.955, -2.0), (R*.955, .6), (R*.985, 12.0), (R*1.01, H-2)]; lathe(p, tuple(m), prof[1:], c["stnglass"], n*2, 40); lathe(p, tuple(m), prof[:2], c["granite"], n*2, 40); pt = lambda r, a, y: [m[0]+r*np.cos(a), y, m[1]+r*np.sin(a)]; yr = lambda r: 16.0+(H-1.0-16.0)*np.clip(r/R, 0, 1)**1.7
    lathe(p, tuple(m), [(R*1.01, H-2), (R*1.035, H-1.2), (R*1.035, H-.2), (R*1.0, H+.1), (R*.985, H-1.0)], c["whst"], n*2, 40)
    lv = [(R*.955, .6), (R*.970, 6.3), (R*.985, 12), (R*.998, 18.5), (R*1.01, H-2)]
    for i, (a, b) in enumerate(zip(lv[:-1], lv[1:])):   # 삼각형 유리 살
        for j in range(n): t0, t1, tm = (2*np.pi*(j+(.5 if i % 2 else 0)+e)/n for e in (0, 1, .5)); tube(d, [pt(a[0]+.06, t0, a[1]), pt(b[0]+.06, tm, b[1])], .10, c["whst"], 5); tube(d, [pt(b[0]+.06, tm, b[1]), pt(a[0]+.06, t1, a[1])], .10, c["whst"], 5)
        lathe(d, tuple(m), [(b[0]+.02, b[1]-.09), (b[0]+.14, b[1]), (b[0]+.02, b[1]+.09)], c["whst"], n, 60)
    rr = np.linspace(R*.985, .4, 15); rg = np.array([r for r in rr])   # 지붕: 불룩한 막 칸
    cells = [(6, 0, .20), (12, .20, .42), (20, .42, .66), (28, .66, .985)]
    for k, (cnt, r0, r1) in enumerate(cells):
        for j in range(cnt):
            a0, a1 = 2*np.pi*(j+k*.5)/cnt, 2*np.pi*(j+1+k*.5)/cnt; s = np.linspace(0, 1, 7); U, V_ = np.meshgrid(s, s); r = R*(r0+(r1-r0)*V_); a = a0+(a1-a0)*U; bul = 1.5*(1-(2*U-1)**2)*(1-(2*V_-1)**2)*(r1-r0)/.3; X = np.stack([m[0]+r*np.cos(a), yr(r)+bul, m[1]+r*np.sin(a)], -1); grid(p, X, np.stack([r*(a-a0), r], -1), c["etfe"], [0, 1, 0], 60)
            tube(d, [pt(R*(r0+(r1-r0)*q), a0, yr(R*(r0+(r1-r0)*q))+.12) for q in s], .22, c["whst"], 7); r0 and tube(d, [pt(R*r0, a0+(a1-a0)*q, yr(R*r0)+.12) for q in s], .24, c["whst"], 7)
    for j in range(20): a = 2*np.pi*j/20; tube(d, [pt(R*.90, a, 0), pt(R*.93, a, yr(R*.93)-.3)], .30, c["whst"], 10)
    q, r, o, L, *_ = side(g, (.2, 1)); v = o/np.hypot(*o); e = Frame(m+v*(R+2.0), (-v[1], v[0])); box(p, e, 0, 0, 3.6, 4.2, 6, 3, c["whst"], c["whst"], c["lamp"]); box(p, e, 0, -1.2, -1, 3.6, 5.2, 1.6, c["glassd"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[([tuple(np.array(pt(R, t, 0))[[0, 2]]+O) for t in np.arange(24)*np.pi/12], -3, H-3)], gone=[], clear=[tuple(O), inner_(g, O)])

@make
def jamsilball():
    """잠실야구장(1982): 콘크리트 살이 둘러선 3층 관중석. 홈은 북쪽, 외야는 남쪽으로 낮아진다. 조명탑 여섯, 남쪽에 전광판. 옆에 잠실실내체육관(1979)"""
    import duckdb; O = np.array([13030.3, 1453.9]); c = C; p, d = Part(), Part(); big = max((q for q, *_ in parts_(*O, 60, O, .5, "building") if q.interiors), key=lambda q: q.area); inn = shapely.Polygon(big.interiors[0]); out = shapely.Polygon(big.exterior); m = np.array([-1., 22.]); N = 160; th = np.linspace(0, 2*np.pi, N, endpoint=False)
    ray = lambda q: np.array([max(np.hypot(*(np.array(v)-m)) for v in shapely.get_coordinates(q.exterior.intersection(shapely.LineString([m, m+400*np.array([np.cos(t), np.sin(t)])])))) for t in th])
    def sm(v, k): 
        for _ in range(k): v = (np.roll(v, 1)+2*v+np.roll(v, -1))/4
        return v
    ro, ri = sm(ray(out), 6), sm(ray(inn), 2); U = np.stack([np.cos(th), np.sin(th)], 1); inf = np.clip((-np.sin(th)+.25)/.75, 0, 1); inf = sm(inf*inf*(3-2*inf), 10); Ht = 11.5+13.5*inf; pt = lambda r, y: np.stack([m[0]+U[:, 0]*r, np.broadcast_to(y, r.shape), m[1]+U[:, 1]*r], -1)
    def surf_(rows, mat, up, vv=None):
        G = np.array(rows); G = np.concatenate([G, G[:, :1]], 1); s = np.r_[0, np.cumsum(np.hypot(*np.diff(G[0][:, [0, 2]], axis=0).T))]; v = np.r_[0, np.cumsum(np.linalg.norm(np.diff(G[:, 0], axis=0), axis=1))]; uv = np.stack(np.broadcast_arrays(s[None], v[:, None]), -1); o = np.concatenate([U, U[:1]]); o = np.stack([o[:, 0], 0*o[:, 0], o[:, 1]], -1)*(1 if up == "out" else -1) if up in ("out", "in") else np.array([0, 1, 0.]); grid(p, G, uv, mat, np.broadcast_to(o, G.shape) if up in ("out", "in") else o, 25)
    rb = ro-3.0; surf_([pt(rb, -2.), pt(rb, Ht-1.0)], c["glassd"], "out"); [surf_([pt(ro-.2, y0), pt(ro-.2, y1)], c["concw"], "out") for y0, y1 in ((4.6, 6.2),)]; surf_([pt(ro-.2, Ht-3.2), pt(ro, Ht)], c["concw"], "out"); surf_([pt(ro-.2, 6.2+0*Ht), pt(rb, 6.2+0*Ht)], c["concw"], "up"); surf_([pt(ro-.1, 11.2+0*Ht), pt(ro-.1, np.maximum(11.3, np.minimum(13.0, Ht-3)))], c["concw"], "out")
    D = ro-ri; r1, r2, r3 = ri+D*.36, ri+D*.44, ro-1.2; y1, y2 = 2.4+Ht*.24, 2.4+Ht*.24+np.where(inf > .35, 3.0, 1.2)
    surf_([pt(ri, -.5), pt(ri, 2.4+0*Ht)], c["seatg"], "in"); st = lambda a, b, ya, yb, n: [pt(a+(b-a)*k/n, ya+(yb-ya)*(k/n)**1.12) for k in range(n+1)]
    # 관중석: 내야 아래는 붉은색과 파랑, 위는 남색, 외야는 초록
    def seats(rows, pick_):
        G = np.array(rows)
        for name in set(pick_):
            sel = np.array([x == name for x in pick_]); i = 0
            for i in np.nonzero(sel)[0]: j = (i+1) % N; Q = G[:, [i, j]]; grid(p, Q, np.stack([np.stack([np.full(len(Q), i*1.7), np.arange(len(Q))*1.7], -1), np.stack([np.full(len(Q), i*1.7+1.7), np.arange(len(Q))*1.7], -1)], 1), c[name], [0, 1, 0], 10)
    seats(st(ri, r1, 2.4+0*Ht, y1, 6), ["seatr" if inf[i] > .75 else "seato" if inf[i] > .35 else "seatg" for i in range(N)]); surf_([pt(r1, y1), pt(r2, y1)], c["concw"], "up"); surf_([pt(r2, y1), pt(r2, y2)], c["concw"], "in"); seats(st(r2, r3, y2, Ht-.8, 8), ["seatn" if inf[i] > .35 else "seatg" for i in range(N)]); surf_([pt(r3, Ht-.8), pt(r3, Ht)], c["concw"], "in"); surf_([pt(r3, Ht), pt(ro, Ht)], c["concw"], "up")
    for i in range(0, N, 2):   # 바깥의 콘크리트 살: 위로 갈수록 앞으로 나온다
        q0, q1 = m+U[i]*(ro[i]-2.0), m+U[i]*(ro[i]+1.2); t = np.array([-U[i, 1], U[i, 0]]); e = Frame(q0, U[i], t); Pq = [(0, -2), (1.6, -2), (3.3, Ht[i]+.6), (2.0, Ht[i]+.6)]
        for s in (-1, 1): V = np.array([e(u, s*.32, y) for u, y in Pq]); T_ = np.array([V[[0, 1, 2]], V[[0, 2, 3]]]); nn = np.cross(T_[:, 1]-T_[:, 0], T_[:, 2]-T_[:, 0])@np.array([t[0]*s, 0, t[1]*s]) < 0; T_[nn] = T_[nn][:, ::-1]; p.tris(T_, c["concw"], T_[..., [0, 1]], 5)
        quad(p, e(1.6, -.32, -2), e(1.6, .32, -2), e(3.3, .32, Ht[i]+.6), e(3.3, -.32, Ht[i]+.6), c["concw"], [(0, 0), (.64, 0), (.64, 12), (0, 12)], [U[i, 0], 0, U[i, 1]]); quad(p, e(2.0, -.32, Ht[i]+.6), e(3.3, -.32, Ht[i]+.6), e(3.3, .32, Ht[i]+.6), e(2.0, .32, Ht[i]+.6), c["concw"], [(0, 0), (1, 0), (1, 1), (0, 1)], [0, 1, 0])
    hi_ = np.nonzero(inf > .80)[0]; hi_ = np.array(sorted(hi_, key=lambda i: (th[i]-np.pi/2) % (2*np.pi)))   # 홈 뒤의 지붕
    A, B_ = pt(ro+1.0, Ht+7.0)[hi_], pt(ro-D*.40, Ht+5.6)[hi_]; G = np.array([A, B_]); uv = np.stack(np.broadcast_arrays(np.arange(len(hi_))[None]*3.2, np.array([[0], [18.]])), -1); grid(p, G, uv, c["memb"], [0, 1, 0], 40); grid(p, G-[0, .35, 0], uv, c["fin"], [0, -1, 0], 40); [tube(d, [list(pt(ro-1.2, Ht)[i]), list(pt(ro-D*.12, Ht+6.4)[i])], .22, c["whst"], 8) for i in hi_[::4]]; tube(d, [list(v) for v in A], .3, c["whst"], 8); tube(d, [list(v) for v in B_], .3, c["whst"], 8)
    lid(p, inn.buffer(.6), .06, c["grass"]); hm = np.array([8.5, -34.0]); dv = m+[0, 40]-hm; dv = dv/np.hypot(*dv); e = Frame(hm, (-dv[1], dv[0]), dv); dia = shapely.Polygon(e.ring([(0, -3), (22, 19.4), (0, 41.8), (-22, 19.4)])).buffer(3.5)   # 흙 내야와 마운드
    q90 = shapely.Point(e(0, 18.4)).buffer(29, 24).intersection(shapely.Polygon(e.ring([(0, -7), (90, 83), (-90, 83)]))).intersection(inn); inner_d = shapely.Polygon(e.ring([(0, 3.2), (16, 19.4), (0, 35.6), (-16, 19.4)])).buffer(1); lid(p, q90.difference(inner_d), .085, c["infld"]); lid(p, shapely.Point(e(0, 18.44)).buffer(2.75), .11, c["infld"]); lid(p, shapely.Point(e(0, 0)).buffer(3.9), .10, c["infld"])
    for s in (-1, 1): lid(p, shapely.LineString([e(0, 0), e(s*68, 68)]).buffer(.06), .115, c["white"]); [lid(p, rect(Frame(e(*b), dv), -.24, .24, -.24, .24), .14, c["white"]) for b in ((s*19.4, 19.4), (0, 38.8))]
    so = np.array([m[0], m[1]+ro[int(N/4)]+2.0]); e2 = Frame(so, (-1, 0)); box(p, e2, 0, 0, 10, 25, 16, 1.0, c["blacks"]); box(d, e2, 0, 1.06, 12, 23.5, 14.8, .06, c["led"]); [box(p, e2, u, 1.6, -2, 10, .6, .6, c["concw"]) for u in (-12, 0, 12)]; q = so-[0, 1.2]; box(d, Frame(q, (1, 0)), 0, 0, 12, 23.5, 14.8, .06, c["led"])
    for t in (-2.75, -2.05, -1.1, -.4, .55, 2.6):   # 조명탑
        i = int((t % (2*np.pi))/(2*np.pi)*N); q = m+U[i]*(ro[i]+4.0); lattice(p, tuple(q), lambda y: 1.9-1.0*y/46, list(np.linspace(0, 42, 9)), .14, lambda i, y: c["whst"]); e3 = Frame(q, (-U[i, 1], U[i, 0])); box(p, e3, 0, 0, 40, 49, 7.0, .5, c["steel"]); v = -U[i]; [box(d, Frame(q+v*.62, (-U[i, 1], U[i, 0])), x*1.6, 0, 41+1.6*k, 42.2+1.6*k, .62, .10, c["ledw"]) for x in range(-4, 5) for k in range(5)]
    Bl = [([tuple(m+U[i]*r_[i]+O) for i, r_ in ((k, ri), (k, ro), ((k+5) % N, ro), ((k+5) % N, ri))], -3, float(Ht[k]*.8)) for k in range(0, N, 5)]
    # 잠실실내체육관: 둥근 콘크리트 홀과 얕은 돔 지붕
    g = rel(pick(13389.3, 1023.1, 11412, r=90), O, .3); m2 = np.array(g.centroid.coords[0]); R = np.sqrt(g.area/np.pi); lathe(p, tuple(m2), [(R*.90, -2), (R*.90, 13.5)], c["glassd"], 96, 40); lathe(p, tuple(m2), [(R*.90, 13.5), (R*1.0, 15.0), (R*1.01, 18.6), (R*.97, 19.4)], c["concw"], 96, 30); lathe(p, tuple(m2), [(R*.97*np.cos(t), 19.4+8.4*np.sin(t)) for t in np.linspace(0, np.pi/2, 12)], c["roofm"], 96, 60)
    for j in range(48): a = 2*np.pi*j/48; v = np.array([np.cos(a), np.sin(a)]); q = m2+v*R*.955; box(p, Frame(q, v), 0, 0, -2, 15.0, 2.2, .55, c["concw"])
    lathe(p, tuple(m2), [(7, 27.3), (7, 29.0), (6.4, 29.6), (.05, 30.0)], c["fin"], 40, 40); lathe(p, tuple(m2), [(R*.94, 5.2), (R*.985, 5.2), (R*.985, 6.4), (R*.90, 6.4)], c["concw"], 96, 20)
    Bl.append(([tuple(m2+R*.97*np.array([np.cos(t), np.sin(t)])+O) for t in np.arange(20)*np.pi/10], -3, 19)); q = m2+np.array([-.5, .866])*R*1.02; r = np.array([.866, .5]); letters(p, "잠실실내체육관", (q[0], 16.8, q[1]), r, 2.2, .3, c["blacks"]); q = m+U[int(N*.75)]*(ro[int(N*.75)]+1.6); letters(p, "잠실야구장", (q[0], 21.5, q[1]), (-1, 0), 2.6, .3, c["blacks"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=Bl, gone=[], clear=[inner_(big, O), tuple(m2+O)])
