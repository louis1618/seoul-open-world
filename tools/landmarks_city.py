"""서울 곳곳에서 바로 알아볼 건물 묶음. 자리와 윤곽은 지도, 치수는 알려진 값과 짐작 (사진과 대조하지 못함). 19_landmarks.py가 같은 이름 공간에서 읽는다"""
col("disc", .56, .60, .62, 0, 60); col("holew", .58, .575, .555, 0, 61); col("terra", .235, .112, .076, 1, 62); col("terrap", .235, .112, .076, .3, 42); col("clay", .400, .150, .085, .35, 42); col("bronzeg", .060, .042, .026, 0, 5); col("blacks", .030, .030, .032, .45); col("gtg", .070, .165, .175, 0, 12); col("whitep", .60, .59, .565, .30, 3); col("tileb", .040, .200, .240, .5)
col("beige2", .470, .415, .345, 0, 17); col("domew", .60, .62, .60, .10, 4); col("memb", .66, .66, .64, .15, 3); col("bluesign", .020, .110, .380, .55, 15); col("stnglass", .055, .085, .095, 0, 5); col("whst", .70, .71, .72, .5); col("crim", .45, .035, .040, .55, 15); col("bandg", .050, .110, .160, 0, 10)
def pick(x, z, area, table="building", r=60.):
    """그 자리에 가장 가까운, 넓이가 맞는 윤곽"""
    import duckdb; from common import ll; lo, la = 126.9245+x/88290, 37.5255-z/110950; k = r/88290; best = None
    for (g,) in duckdb.connect().sql(f"select geometry from '/home/user/geo-raw/{table}.parquet' where bbox.xmin<{lo+k} and bbox.xmax>{lo-k} and bbox.ymin<{la+k} and bbox.ymax>{la-k}").fetchall():
        for q in shapely.get_parts(shapely.transform(shapely.from_wkb(bytes(g)), lambda p: np.stack(ll(p[:, 0], p[:, 1]), 1))):
            m = q.centroid; e = np.hypot(m.x-x, m.y-z)
            if q.geom_type == "Polygon" and abs(q.area-area) < max(6, area*.02) and (best is None or e < best[0]): best = (e, q)
    return shapely.Polygon(best[1].exterior)
def long_(g):
    """긴 방향을 가로로 둔 틀과 반길이"""
    r = np.array(g.minimum_rotated_rectangle.exterior.coords)[:4]; e, h = r[1]-r[0], r[2]-r[1]; e, h = (e, h) if np.hypot(*e) >= np.hypot(*h) else (h, e); a = e/np.hypot(*e); a = a if a[0] > 0 else -a; f = Frame(r.mean(0), a); f.b = f.b if f.b[1] > 0 else -f.b; return f, np.hypot(*e)/2, np.hypot(*h)/2
def rel(g, O, tol=.3): return shapely.simplify(shapely.transform(g, lambda q: q-O), tol)
def face(g):
    """변마다 (a, b, 길이, 방향, 바깥)"""
    P = Z_(g)
    for a, b in zip(P, np.roll(P, -1, 0)):
        L = np.hypot(*(b-a)); t = (b-a)/max(L, 1e-6); yield a, b, L, t, np.array([t[1], -t[0]])
def rooftop(p, g, y, n=5, seed=0):
    rng = np.random.default_rng(seed); q = g.buffer(-4)
    for x, z in rng.uniform(g.bounds[:2], g.bounds[2:], (60, 2)):
        if n and q.contains(shapely.Point(x, z)): f, _, _ = long_(g); box(p, Frame((x, z), f.a), 0, 0, y, y+rng.uniform(1.4, 3.4), rng.uniform(1.4, 3.6), rng.uniform(1.2, 2.6), C["fin"], C["roofc"]); n -= 1

@make
def indgate():
    """독립문(1897): 높이 14.28, 너비 11.48의 화강암 홍예문. 앞뒤에 네모기둥 둘씩, 위에 난간을 두른 돌단"""
    g = pick(3094.8, -5206.1, 122); O = np.array([3094.8, -5206.1]); f, hu, hw = long_(rel(g, O, .1)); c = C; p, d = Part(), Part(); S, K = c["stoneg"], c["rough"]; hu, hw = 5.74, 3.1; A = 2.45; top = 8.6
    for s in (-1, 1):   # 앞뒤 벽: 홍예를 뚫는다
        a, b = f(-hu, s*hw), f(hu, s*hw); t = f.a; o = f.b*s; a, b = (a, b) if np.array([(b-a)[1], -(b-a)[0]])@o > 0 else (b, a); fwall(p, a, b, -1, 11.2, [(hu-A, hu+A, -.9, top, hw, None, "r")], K, S, 0, S)
        for u in (-4.15, 4.15): e = Frame(f(u, s*(hw+.35)), f.a); box(p, e, 0, 0, -1, 1.1, .95, .55, S, S); box(p, e, 0, 0, 1.1, 8.9, .62, .38, S, S); box(p, e, 0, 0, 8.9, 9.5, .85, .50, S, S, S)
        r = np.array([o[1], -o[0]]); q = f(0, s*(hw+.42)); box(p, Frame(f(0, s*(hw+.2)), f.a), 0, 0, 9.75, 11.0, 1.9, .2, S, S, S); letters(d, "독립문", (q[0], 10.4, q[1]), r, .95, .05, c["ink"])
        box(p, Frame(f(0, s*(hw+.12)), f.a), 0, 0, 8.35, 9.35, .42, .30, S, S, S)   # 이맛돌
    for s in (-1, 1): a, b = f(s*hu, -hw), f(s*hu, hw); a, b = (a, b) if np.array([(b-a)[1], -(b-a)[0]])@(f.a*s) > 0 else (b, a); L = 2*hw; fwall(p, a, b, -1, 11.2, [(L/2-.45, L/2+.45, .1, 2.2, .4, c["dark"], "")] if s > 0 else [], K, S)
    R = np.array(f.ring([(-hu, -hw), (hu, -hw), (hu, hw), (-hu, hw)])); band(p, R, 9.5, 9.75, .35, S); band(p, R, 11.0, 11.6, .55, S); q = shapely.Polygon(R); prism(p, q.buffer(.1, join_style="mitre"), 11.6, 12.4, S, c["roofc"])
    for a, b, L, t, o in face(q.buffer(.25, join_style="mitre")):   # 난간
        n = max(2, round(L/1.5)); box(p, Frame((a+b)/2-o*.2, t), 0, 0, 13.85, 14.28, L/2, .24, S, S, S)
        for i in range(n+1): box(p, Frame(a+t*L*i/n-o*.2, t), 0, 0, 12.4, 13.85, .24 if i in (0, n) else .15, .20, S)
    th = np.linspace(0, np.pi, 19)   # 홍예 속
    P = np.array([[np.r_[(lambda v: [v[0], top-A+A*np.sin(k), v[1]])(f(A*np.cos(k), w))] for k in th] for w in (-hw, hw)]); grid(p, P, np.array([[(A*k, w) for k in th] for w in (-hw, hw)]), S, np.array([[[-np.cos(k)*f.a[0], -np.sin(k), -np.cos(k)*f.a[1]] for k in th]]*2), 50)
    for s in (-1, 1): quad(p, *[np.array([*f(s*A, w)[[0]], y, f(s*A, w)[1]]) for w, y in ((-hw, -1), (hw, -1), (hw, top-A), (-hw, top-A))], S, [(-hw, -1), (hw, -1), (hw, top-A), (-hw, top-A)], [-s*f.a[0], 0, -s*f.a[1]])
    leg = lambda u0, u1, y0, y1: ([tuple(v+O) for v in f.ring([(u0, -hw), (u1, -hw), (u1, hw), (u0, hw)])], y0, y1)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[leg(-hu, -A, -1, 12.4), leg(A, hu, -1, 12.4), leg(-A, A, top, 12.4)], gone=[], clear=[tuple(O)])

@make
def galleria():
    """갤러리아백화점 명품관: 웨스트는 유리 원판 4,330장을 비늘처럼 붙인 벽(2004), 이스트는 밝은 돌집"""
    O = np.array([10285., -300.]); W_, E_ = rel(pick(10210.1, -332.1, 5379), O), rel(pick(10365, -272, 4101), O); c = C; p, d = Part(), Part(); H = 27.0
    inn = W_.buffer(-1.0, join_style="mitre"); prism(p, inn, -2, 5.0, c["glassd"]); mullions(d, inn, 0, 5.0, 2.4, .08, .14, c["fin"]); lid(p, W_, 5.0, c["soffit"], False); wall(p, Z_(W_), 5.0, H, c["disc"]); prism(p, W_.difference(W_.buffer(-.6, join_style="mitre")), H, H+.9, c["fin"], c["fin"]); lid(p, W_, H, c["roofc"]); rooftop(p, W_, H, 7, 1); band(p, Z_(W_), 4.7, 5.2, .12, c["fin"])
    for a, b, L, t, o in face(W_):
        if o[1] > .5: q = (a+b)/2+t*L*.30+o*.3; letters(p, "GALLERIA", (q[0], 23.6, q[1]), [o[1], -o[0]], 2.0, .3, c["letterk"]); e = Frame((a+b)/2+o*.2, t); box(p, e, 0, 0, 3.9, 5.4, 7.5, 2.2, c["whst"], c["whst"], c["lampw"])
    HE = 25.0; S, K = c["beige2"], c["stonew"]; stonewin(p, d, E_, -2, HE, [(.6, 5.0, ""), (8.6, 12.6, ""), (14.8, 18.6, "r")], 7.2, 2.6, S, K, c["sash"], .5, 10); lid(p, E_, HE-.2, c["roofc"]); rooftop(p, E_, HE-.2, 6, 2)
    for y0, y1, o in ((-2, .5, .25), (6.2, 7.0, .45), (20.2, 20.8, .3), (HE-1.4, HE, .8)): band(p, Z_(E_), y0, y1, o, K)
    for a, b, L, t, o in face(E_):
        n = max(1, round(L/7.2))
        for i in range(n+1): box(p, Frame(a+t*L*i/n+o*.2, t), 0, 0, 7.0, 20.2, .55, .25, K, K, K)
        if o[1] > .5: q = (a+b)/2+o*.35; letters(p, "GALLERIA", (q[0], 22.2, q[1]), [o[1], -o[0]], 1.9, .2, c["letterk"]); box(p, Frame((a+b)/2+o*1.4, t), 0, 0, 5.0, 5.6, 8, 1.6, K, K, c["soffit"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(W_, O, -3, H)+blk(E_, O, -3, HE), gone=[])

@make
def jangchung():
    """장충체육관(1963, 2015 새 단장): 지름 71의 둥근 집. 흰 금속 지붕과 비스듬한 흰 살을 두른 유리 띠"""
    O = np.array([7271.3, -3629.4]); g = rel(pick(*O, 3939), O); c = C; p, d = Part(), Part(); R = np.sqrt(g.area/np.pi)
    lathe(p, (0, 0), [(R+.8, -2), (R+.8, .6), (R-.6, .6)], c["granite"], 72, 20); lathe(p, (0, 0), [(R-1.4, .5), (R-1.4, 5.0)], c["glassd"], 72); lathe(p, (0, 0), [(R-1.4, 5.0), (R+.2, 5.0), (R+.5, 5.2), (R+.5, 6.0), (R-.4, 6.2)], c["whst"], 72, 20); lathe(p, (0, 0), [(R-.6, 6.1), (R+.6, 14.2)], c["stnglass"], 72); lathe(p, (0, 0), [(R-.2, 14.1), (R+1.6, 14.3), (R+1.8, 15.2), (R+.4, 15.6)], c["whst"], 72, 20)
    lathe(p, (0, 0), [((R+.6)*np.cos(t), 15.5+11.0*np.sin(t)) for t in np.linspace(0, 1.42, 16)], c["domew"], 96, 40); r1 = (R+.6)*np.cos(1.42); lathe(p, (0, 0), [(r1+.9, 26.2), (r1+.9, 28.2), (r1+1.4, 28.4), (0, 29.2)], c["whst"], 32, 20); lathe(p, (0, 0), [(r1+.95, 26.7), (r1+.95, 28.0)], c["stnglass"], 32)
    n = 120
    for i in range(n):
        a, b = 2*np.pi*i/n, 2*np.pi*(i+1.6)/n; tube(d, [[(R+.15)*np.cos(a), 6.1, (R+.15)*np.sin(a)], [(R+1.1)*np.cos(b), 14.2, (R+1.1)*np.sin(b)]], .13, c["whst"], 4)
        if i % 5 == 0: u = np.array([np.cos(a), np.sin(a)]); box(p, Frame(u*(R-.5), (-u[1], u[0])), 0, 0, .5, 5.0, .28, .40, c["concw"])
    for u in (np.array([-.66, -.75]), np.array([.2, .98])): u = u/np.hypot(*u); q = u*(R+2.6); box(p, Frame(u*(R+1.6), (-u[1], u[0])), 0, 0, 5.2, 6.4, 9.5, 2.0, c["whst"], c["whst"], c["soffit"]); letters(p, "장충체육관", (q[0]+u[0]*1.1, 7.5, q[1]+u[1]*1.1), [u[1], -u[0]], 1.9, .25, c["letterk"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[([tuple(O+R*np.array([np.cos(t), np.sin(t)])) for t in np.arange(24)*np.pi/12], -3, 16), ([tuple(O+R*.72*np.array([np.cos(t), np.sin(t)])) for t in np.arange(16)*np.pi/8], 15, 23)], gone=[])

@make
def kspo():
    """KSPO돔(올림픽체조경기장, 1986 / 2018 새 단장): 지름 136, 골이 진 흰 막 지붕과 밖으로 기운 은빛 벽"""
    O = np.array([17943.1, 676.4]); g = rel(pick(*O, 14431), O); c = C; p, d = Part(), Part(); R = np.sqrt(g.area/np.pi)
    lathe(p, (0, 0), [(R, -3), (R, 3.2), (R-7, 3.2)], c["concw"], 96, 20); lathe(p, (0, 0), [(R-8, 3.1), (R-8, 9.0)], c["glassd"], 96); lathe(p, (0, 0), [(R-8, 9.0), (R-5.5, 9.0), (R-1.0, 20.5), (R-1.2, 21.6), (R-3.2, 21.8)], [c["alu"]][0], 96, 30); n, m = 256, 14; r = np.linspace(1, 0, m+1)*(R-3.0); th = np.linspace(0, 2*np.pi, n+1); k = r/(R-3.0)
    Y = 21.6+9.5*(1-k[:, None]**2)+2.4*(k*(1-k)*4)[:, None]*np.abs(np.cos(8*th))[None]**.7; G = np.stack([r[:, None]*np.cos(th), Y, r[:, None]*np.sin(th)], -1); grid(p, G, np.stack([np.broadcast_to(th*30, Y.shape), np.broadcast_to(r[:, None], Y.shape)], -1), c["memb"], [0, 1, 0], 45)
    for i in range(16): a = np.pi*i/8; tube(d, [[r[j]*np.cos(a), Y[j, 0]+.12, r[j]*np.sin(a)] for j in range(0, m+1)], .22, c["whst"], 6)
    for i in range(48):
        a = np.pi*i/24; u = np.array([np.cos(a), np.sin(a)])
        if min(abs((np.degrees(a)-g_+180) % 360-180) for g_ in (75, 255)) < 14: continue
        tube(p, [[u[0]*(R-6), 3.0, u[1]*(R-6)], [u[0]*(R-2.2), 19.5, u[1]*(R-2.2)]], .30, c["whst"], 6)
    for i in range(0, 16): a = np.pi*(i+.5)/8; u = np.array([np.cos(a), np.sin(a)]); box(p, Frame(u*(R+2.6), (-u[1], u[0])), 0, 0, -3, 3.2, 5.0, 2.6, c["concw"], c["concw"]); [box(p, Frame(u*(R+5.4+.36*j), (-u[1], u[0])), 0, 0, -3, 3.2-.18*(j+1), 5.0, .18, c["stair"], c["stair"]) for j in range(16)]
    for ang in (75, 255): u = np.array([np.cos(np.radians(ang)), np.sin(np.radians(ang))]); q = u*(R-2.7); letters(p, "KSPO DOME", (q[0], 15.2, q[1]), [u[1], -u[0]], 3.6, .6, c["letterk"])
    ring = lambda k: [tuple(O+k*np.array([np.cos(t), np.sin(t)])) for t in np.arange(32)*np.pi/16]
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[(ring(R), -4, 3.2), (ring(R-6), 3, 21), (ring(R*.6), 20, 30)], gone=[])

@make
def mosque():
    """서울중앙성원(1976): 흰 3층 예배당, 둥근 지붕, 들머리 양옆의 높은 첨탑 둘"""
    O = np.array([6454.4, -883.8]); g = rel(pick(*O, 752), O); c = C; p, d = Part(), Part(); S, K = c["whitep"], c["stonew"]; H = 12.0; stonewin(p, d, g, -3, H, [(1.0, 3.6, "p"), (5.2, 10.2, "p")], 3.3, 1.35, S, K, c["sash"], .35, 5)
    for y0, y1, o in ((-3, .4, .2), (4.2, 4.7, .18), (H-.6, H, .35)): band(p, Z_(g), y0, y1, o, K)
    lid(p, g, H-.1, c["roofc"]); prism(p, g.difference(g.buffer(-.3, join_style="mitre")), H-.1, H+1.1, S, K)
    for a, b, L, t, o in face(g):   # 톱니 갓돌
        for i in range(int(L/1.1)): box(d, Frame(a+t*(.55+1.1*i)-o*.15, t), 0, 0, H+1.1, H+1.7, .30, .15, S)
    m, r, o, L, a, b = side(g, (.92, -.38)); t = (b-a)/L; e = Frame((a+b)/2+o*1.6, t); hw = L/2-3.6   # 들머리: 뾰족 홍예 다섯
    q0, q1 = (a+b)/2-t*hw+o*3.2, (a+b)/2+t*hw+o*3.2; n = 5; w = 2*hw/n; fwall(p, q0, q1, -3, 10.6, [(w*i+.55, w*(i+1)-.55, -2.9, 7.2 if i != 2 else 8.4, 3.0, None, "p") for i in range(n)], S, S, 0, c["tileb"])
    box(p, e, 0, 0, 8.8, 10.6, hw, 1.6, S, K, c["soffit"]); box(p, e, 0, 1.62*(1 if e.b@o > 0 else -1), 10.6, 11.5, hw+.2, .2, K, K, K)
    cc = np.array(g.centroid.coords[0]); R = 6.6; lathe(p, tuple(cc), [(R+1.2, H), (R+1.2, H+1.0), (R+.2, H+1.2), (R+.2, H+4.2), (R+.7, H+4.4), (R+.7, H+4.9)], S, 40, 20); lathe(p, tuple(cc), [((R+.25)*np.cos(s)**.80, H+4.9+R*1.08*np.sin(s)) for s in np.linspace(0, 1.52, 18)], c["domew"], 48, 45)
    for i in range(16): s = i*np.pi/8; u = np.array([np.cos(s), np.sin(s)]); box(d, Frame(cc+u*(R+.22), (-u[1], u[0])), 0, 0, H+1.8, H+3.8, .42, .08, c["sash"])
    y = H+4.9+R*1.08; tube(d, [[cc[0], y-.2, cc[1]], [cc[0], y+2.4, cc[1]]], .09, c["gildc"], 6); moon = lambda q, y: [tube(d, [[q[0]+t[0]*.55*np.sin(s), y+.55-.55*np.cos(s), q[1]+t[1]*.55*np.sin(s)] for s in np.linspace(.6, 2*np.pi-.6, 12)], .07, c["gildc"], 5)]; moon(cc, y+2.3); T_ = []
    for s in (-1, 1):   # 첨탑
        q = (a+b)/2+t*s*(L/2-1.6)+o*1.9; T_.append(q); f = Frame(q, t); box(p, f, 0, 0, -3, 17.0, 1.75, 1.75, S); box(p, f, 0, 0, 17.0, 17.7, 2.35, 2.35, K, K, K)
        [box(d, Frame(q, t if j % 2 else o), 0, (1 if j < 2 else -1)*1.77, y0, y1, .34, .05, c["sash"]) for j in range(4) for y0, y1 in ((3, 5.5), (8, 10.5), (13, 15.5))]
        lathe(p, tuple(q), [(1.45, 17.7), (1.35, 25.0), (2.0, 25.3), (2.0, 26.0), (1.2, 26.0), (1.15, 29.4), (1.5, 29.7), (1.5, 30.0)], S, 20, 25); lathe(p, tuple(q), [(1.35*np.cos(k)**.8, 30.0+2.0*np.sin(k)) for k in np.linspace(0, 1.5, 9)], c["domew"], 20, 45); tube(d, [[q[0], 31.8, q[1]], [q[0], 33.4, q[1]]], .06, c["gildc"], 5); moon(q, 33.3)
        for y0 in (17.7, 26.0): [tube(d, [[q[0]+2.1*np.cos(k), y0, q[1]+2.1*np.sin(k)], [q[0]+2.1*np.cos(k), y0+1.0, q[1]+2.1*np.sin(k)]], .035, c["whst"], 4) for k in np.arange(16)*np.pi/8]; tube(d, [[q[0]+2.1*np.cos(k), y0+1.0, q[1]+2.1*np.sin(k)] for k in np.linspace(0, 2*np.pi, 25)], .05, c["whst"], 5)
    for i in range(12): box(p, e, 0, (1.6+.34*(i+.5)+1.6)*(1 if e.b@o > 0 else -1), -4, -.17*(i+1)+.02, hw+.4, .17, c["stair"], c["stair"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -4, H+1)+[([tuple(np.array(v)+q+O) for v in ((-1.7, -1.7), (1.7, -1.7), (1.7, 1.7), (-1.7, 1.7))], -3, 30) for q in T_]+[([tuple(cc+O+R*np.array([np.cos(s), np.sin(s)])) for s in np.arange(12)*np.pi/6], H, H+10)], gone=[], clear=[tuple(O)])

@make
def gttower():
    """GT타워 동관(2011): 네 면이 물결치며 올라가는 24층 130 m 유리 건물"""
    O = np.array([8970.5, 3040.3]); g = rel(pick(*O, 1274), O); f, hu, hw = long_(g); c = C; p, d = Part(), Part(); H = 130.0; Y = np.r_[0, np.linspace(5.4, H, 49)]; A = 2.3
    w = lambda y, k: A*np.sin(2*np.pi*(y/H*1.12+k)); R = []
    for y in Y:
        a, b, e, h = hu-2.0+w(y, 0), hu-2.0+w(y, .5), hw-2.0+w(y, .30), hw-2.0+w(y, .80); R.append(np.array(f.ring([(-b, -h), (a, -h), (a, e), (-b, e)])))
    R = [r if np.array_equal(ccw(r), r) else r[::-1] for r in R]; loft(p, [(y, r) for y, r in zip(Y, R)], [c["glassd"]]+[c["gtg"]]*(len(Y)-2), smooth=25); lid(p, shapely.Polygon(R[-1]), H-1.5, c["roofc"]); base_ = shapely.Polygon(R[0]); prism(p, base_, -3, 0, c["granite"])
    for i in range(4): tube(p, [[r[i][0], y, r[i][1]] for y, r in zip(Y[1:], R[1:])], .22, c["whst"], 6)
    for y in np.arange(5.4, H, 5.02):   # 층마다 도드라진 흰 띠
        j = np.searchsorted(Y, y); k = (y-Y[max(j-1, 0)])/max(Y[min(j, 49)]-Y[max(j-1, 0)], 1e-3); r = R[max(j-1, 0)]*(1-k)+R[min(j, 49)]*k; q = shapely.Polygon(r).buffer(.32, join_style="mitre"); prism(d, q.difference(shapely.Polygon(r).buffer(-.05)), y-.14, y+.14, c["whst"], c["whst"], c["whst"])
    m, r, o, L, a, b = side(g, (1, -.3)); q = (a+b)/2+o*.8; letters(p, "GT TOWER", (q[0], 7.4, q[1]), r, 1.3, .2, c["whst"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -4, H, 1.0), gone=[])

@make
def kyobotower():
    """교보타워(2003, 마리오 보타): 붉은 벽돌을 두른 쌍둥이 덩어리 118 m, 사이를 유리 다리로 이었다"""
    O = np.array([8808.5, 2405.4]); A_, B_ = rel(pick(8815.3, 2423.7, 1040, "building_part"), O), rel(pick(8801.4, 2386.5, 1007, "building_part"), O); c = C; p, d = Part(), Part(); H = 118.0; f, hu, hw = long_(A_); S = c["clay"]; K = c["granite"]; ea = f.a if f.a[0] > 0 else -f.a
    for g, sg in ((A_, 1), (B_, -1)):
        prism(p, g, -3, 0, K)
        for a, b, L, t, o in face(g):
            if L < 6: wall(p, [a, b], 0, H, S, closed=False); continue
            road = abs(o@ea) > .7   # 길 쪽 짧은 면은 벽돌뿐이고 가운데에 가는 틈
            rows = [(y, y+1.75) for y in np.arange(10.0, H-9, 4.05)]
            W = [(L/2-.55, L/2+.55, 9.0, H-7, 1.6, c["bronzeg"], "")] if road else [(s0, s1, y0, y1, .55, c["bronzeg"], "") for s0, s1 in bays(L, 3.7, 2.2, 2.6) for y0, y1 in rows]
            fwall(p, a, b, 0, H, W+[(L/2-3.6, L/2+3.6, 0.1, 6.6, 1.2, c["glassd"], "")] if not road else W, S, S)
            for y in np.arange(9.0, H, 4.05): box(d, Frame((a+b)/2+o*.03, t), 0, 0, y, y+.22, L/2, .06, K, K, K)   # 돌 줄
        lid(p, g, H-1.2, c["roofc"]); prism(p, g.difference(g.buffer(-.7, join_style="mitre")), H-1.2, H, S, K); rooftop(p, g, H-1.2, 3, sg+2)
    gap = shapely.union_all([A_, B_]).convex_hull.difference(shapely.union_all([A_.buffer(.05), B_.buffer(.05)])); gap = max(shapely.get_parts(gap), key=lambda q: q.area).buffer(-3.6, join_style="mitre").buffer(0); g0 = max(shapely.get_parts(gap), key=lambda q: q.area); fg, gu, gw = long_(g0); gl = rect(fg, -gu+3, gu-3, -gw-3.7, gw+3.7)
    prism(p, gl, -2, 24, c["stnglass"], c["roofc"]); mullions(d, gl, 0, 24, 2.0, .06, .12, c["whst"])
    for y in np.arange(34, 108, 12.15): b_ = rect(fg, -gu*.55, gu*.55, -gw-3.8, gw+3.8); prism(p, b_, y, y+4.05, c["stnglass"], c["fin"], c["soffit"]); prism(d, b_.buffer(.15, join_style="mitre").difference(b_.buffer(-.1, join_style="mitre")), y-.2, y+.25, c["whst"], c["whst"], c["whst"])
    for g in (A_, B_):
        m, r, o, L, a, b = side(g, tuple(ea)); q = (a+b)/2+o*.25+r*0
        if g is A_: letters(p, "교보타워", (q[0], 7.4, q[1]), r, 1.6, .2, c["whst"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(A_, O, -4, H, 1)+blk(B_, O, -4, H, 1)+blk(gl, O, -3, 24, .5), gone=[], clear=[tuple(O), (8815.3, 2423.7), (8801.4, 2386.5), (8823.3, 2399.3), (8793.0, 2410.6)])

@make
def urbanhive():
    """어반하이브(2008): 둥근 구멍 3,371개가 난 흰 콘크리트 껍질, 17층 69 m"""
    O = np.array([8864.3, 2285.7]); g = rel(pick(*O, 531), O); c = C; p, d = Part(), Part(); H = 69.0; inn = g.buffer(-1.4, join_style="mitre"); prism(p, inn, -2, 5.2, c["glassd"]); mullions(d, inn, 0, 5.2, 2.2, .06, .12, c["dark"]); lid(p, g, 5.2, c["concw"], False); wall(p, Z_(g), 5.2, H, c["holew"]); prism(p, g.difference(g.buffer(-.4, join_style="mitre")), H-.02, H, c["concw"], c["concw"]); lid(p, g, H-3.4, c["deckw"]); wall(p, Z_(g.buffer(-.4, join_style="mitre"))[::-1], H-3.4, H, c["holew"])
    P = Z_(g.buffer(-.55, join_style="mitre"))
    for q in P: box(p, Frame(q, (1, 0)), 0, 0, -2, 5.2, .5, .5, c["concw"])
    prism(p, g.buffer(-6, join_style="mitre"), H-3.4, H+1.6, c["concw"], c["roofc"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -3, H), gone=[])

@make
def samil():
    """삼일빌딩(1970, 김중업): 검은 강철 살과 구릿빛 유리의 31층 111 m"""
    O = np.array([5533., -4787.]); g = rel(pick(*O, 1170), O); c = C; p, d = Part(), Part(); H = 111.0; inn = g.buffer(-1.6, join_style="mitre"); prism(p, g, -3, .3, c["granite"], c["pavw"]); prism(p, inn, 0, 7.2, c["bronzeg"]); lid(p, g, 7.2, c["soffit"], False); wall(p, Z_(g), 7.2, H, c["bronzeg"]); lid(p, g, H, c["roofc"]); prism(p, g.difference(g.buffer(-.5, join_style="mitre")), H, H+1.2, c["blacks"], c["blacks"])
    mullions(d, g, 7.0, H+1.2, 1.5, .10, .30, c["blacks"], np.arange(7.0, H, 3.52), c["blacks"], .95)
    for a, b, L, t, o in face(g):
        n = max(1, round(L/7.5)); [box(p, Frame(a+t*L*i/n-o*.45, t), 0, 0, 0, 7.2, .42, .42, c["blacks"]) for i in range(n+1)]
    m = np.array(g.centroid.coords[0]); f, _, _ = long_(g); box(p, Frame(m, f.a), 0, 0, H, H+5.5, 9, 5, c["blacks"], c["roofc"]); s_, r, o, L, a, b = side(g, (0, 1)); q = (a+b)/2+o*-1.2; box(p, Frame((a+b)/2+o*.3, r), 0, 0, 6.0, 7.1, L*.18, 1.6, c["blacks"], c["blacks"], c["lamp"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -4, H, .5), gone=[])

@make
def seoulsquare():
    """서울스퀘어(1977, 옛 대우센터): 서울역 앞을 막아선 너비 99의 붉은 벽돌 건물. 23층, 밤에는 벽 전체가 조명 그림판"""
    O = np.array([4350.2, -3333.3]); g = rel(pick(*O, 8166), O, .6); c = C; p, d = Part(), Part(); H = 82.0; S, T_ = c["terrap"], c["terra"]; x0, z0, x1, z1 = g.bounds; tw = g.intersection(shapely.box(x0-1, z0-1, x0+36, z1+1)); lo = g.difference(tw.buffer(.02)); lo = max(shapely.get_parts(lo), key=lambda q: q.area); hl = 20.0
    for q, y1 in ((tw, H), (lo, hl)):
        for a, b, L, t, o in face(q):
            m = (a+b)/2+o*.5; hid = (tw if q is lo else lo).contains(shapely.Point(m)); y0 = hl if (q is tw and hid) else -2.0
            if q is lo and hid: continue
            rows = [(y, y+2.15) for y in np.arange(9.6, y1-3.4, 3.62) if y > y0]; W = [(s0, s1, v0, v1, .42, c["sash"], "") for s0, s1 in bays(L, 2.95, 1.95, .9) for v0, v1 in rows] if L > 4 else []
            W += [(s0, s1, .5, 6.6, .9, c["glassd"], "") for s0, s1 in bays(L, 5.9, 4.7, .9)] if L > 8 and y0 < 0 else []; fwall(p, a, b, y0, y1, W, T_ if o[0] < -.7 else S, S)
        lid(p, q, y1-1.0, c["roofc"]); prism(p, q.difference(q.buffer(-.5, join_style="mitre")), y1-1.0, y1, S, c["granite"])
    band(p, Z_(g), 7.2, 8.2, .25, c["granite"]); f = Frame(np.array(tw.centroid.coords[0]), (0, 1)); box(p, f, 0, 0, H-1, H+8.5, 30, 9, S, c["roofc"]); rooftop(p, lo, hl-1, 6, 3); q = (x0-.6, 0.0); letters(p, "서울스퀘어", (x0-.35, 8.95 if False else 78.6, 0), [0, 1], 2.3, .25, c["whst"])
    box(p, Frame((x0-2.2, 0), (0, 1)), 0, 0, 6.6, 7.4, 9, 2.4, c["granite"], c["granite"], c["lamp"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(tw, O, -3, H, .6)+blk(lo, O, -3, hl, .6), gone=[])

@make
def fullgospel():
    """여의도순복음교회 대성전(1973): 지름 58의 둥근 예배당. 위로 벌어진 흰 기둥 32개와 낮은 지붕, 높은 십자가"""
    O = np.array([-105.0, -605.0]); g = rel(pick(*O, 2637), O); c = C; p, d = Part(), Part(); R = 28.6; H = 18.5; lathe(p, (0, 0), [(R+1.5, -3), (R+1.5, 1.0), (R-2, 1.0)], c["granite"], 64, 20); lathe(p, (0, 0), [(R-2.2, .9), (R-2.2, H)], c["bronzeg"], 64)
    lathe(p, (0, 0), [(R-2.2, H-.2), (R+1.6, H), (R+2.0, H+.6), (R+2.0, H+2.6), (R+1.0, H+3.0)], c["whitep"], 96, 20); lathe(p, (0, 0), [((R+1.1)*np.cos(t), H+2.9+7.4*np.sin(t)) for t in np.linspace(0, 1.36, 12)], c["domeb"], 96, 40); r1 = (R+1.1)*np.cos(1.36); y = H+2.9+7.4*np.sin(1.36); lathe(p, (0, 0), [(r1, y-.2), (r1, y+1.6), (r1+.5, y+1.8), (0, y+3.4)], c["whitep"], 24, 20); cross_(d, (0, 0), y+3.2, 7.5, c["whst"])
    for i in range(32):
        t = 2*np.pi*i/32; u = np.array([np.cos(t), np.sin(t)]); f = Frame(u*R, (-u[1], u[0])); loft(p, [(k, np.array(f.ring([(-w, -1.9), (w, -1.9), (w, e), (-w, e)]))) for k, w, e in ((.9, .42, .1), (9.0, .42, .1), (13.5, .60, .5), (16.6, 1.15, 1.1), (H, 2.35, 1.6))], c["whitep"], smooth=30)
        for y0 in (6.2, 11.6): box(d, Frame(u*(R-2.15), (-u[1], u[0])), 0, 0, y0, y0+.7, 2.8, .1, c["whitep"], c["whitep"], c["whitep"])
    u = np.array([.25, .97]); u /= np.hypot(*u); box(p, Frame(u*(R+3), (-u[1], u[0])), 0, 0, 4.6, 5.6, 9, 4.2, c["whitep"], c["whitep"], c["lamp"]); [box(p, Frame(u*(R+6.6), (-u[1], u[0])), x, 0, -2, 4.6, .3, .3, c["whitep"]) for x in (-8, -2.7, 2.7, 8)]; q = u*(R+7.4); letters(p, "여의도순복음교회", (q[0], 6.4, q[1]), [u[1], -u[0]], 1.2, .2, c["letterk"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=[([tuple(O+(R+.5)*np.array([np.cos(t), np.sin(t)])) for t in np.arange(24)*np.pi/12], -3, H+3), ([tuple(O+R*.6*np.array([np.cos(t), np.sin(t)])) for t in np.arange(16)*np.pi/8], H, H+9)], gone=[], clear=[tuple(O)], annex=[(-143.9, -605.2, 16.0), (-111.7, -546.4, 34.0), (-91.4, -562.6, 14.0), (-32.9, -561.4, 48.0)])

@make
def peacehall():
    """경희대 평화의전당(1999): 고딕 대성당을 닮은 큰 공연장. 남쪽 앞면의 두 탑, 장미창과 박공"""
    O = np.array([11327.8, -8132.0]); g = rel(pick(*O, 4131), O, .6); c = C; p, d = Part(), Part(); S, K = c["stoneg"], c["stonew"]; H = 27.0; x0, z0, x1, z1 = g.bounds; body = g.buffer(-3.5, join_style="mitre").buffer(3.5, join_style="mitre"); body = max(shapely.get_parts(body), key=lambda q: q.area)
    # 앞면: 두 탑과 가운데 박공. 남쪽 변의 두 모퉁이를 쓴다
    t = np.array([.9956, -.094]); o = np.array([.094, .9956]); Lf = 50.0; l, r = np.array([.5, 34.5])-t*Lf/2, np.array([.5, 34.5])+t*Lf/2; cut = rect(Frame((l+r)/2, t, o), -90, 90, -160, 0); body = max(shapely.get_parts(body.intersection(cut)), key=lambda q: q.area)
    stonewin(p, d, body, -4, H, [(2.0, 6.0, "p"), (9.0, 22.5, "p")], 5.2, 1.9, S, K, c["stained"], .6, 9); band(p, Z_(body), -4, 1.0, .4, K); band(p, Z_(body), 7.4, 8.0, .3, K); band(p, Z_(body), H-1.0, H, .5, K); hipped(p, body.buffer(-.4, join_style="mitre"), H-.2, H+13, 17, c["slate"], None, 5, .9)
    for a, b, L, t, o in face(body):
        n = max(1, round(L/5.2))
        if L > 9: [(box(p, Frame(a+t*L*i/n+o*.7, t), 0, 0, -4, 18, .55, 1.0, S, K), box(p, Frame(a+t*L*i/n+o*.35, t), 0, 0, 18, H, .45, .65, S, K), spire(p, tuple(a+t*L*i/n+o*.35), .75, H, H+3.6, K, 4)) for i in range(n+1)]
    t = np.array([.9956, -.094]); o = np.array([.094, .9956]); w = 6.4; f = Frame((l+r)/2, t, o); B = []
    for q in (-Lf/2+w*.7, Lf/2-w*.7):
        T_ = rect(f, q-w, q+w, -w*1.2, w*.8); stonewin(p, d, T_, -4, 44, [(9.5, 21, "p"), (24, 40, "p")], 4.4, 2.1, S, K, c["stained"], .8, 5); B.append(([tuple(np.array(v)+O) for v in Z_(T_)], -4, 44))
        for y0, y1, e in ((-4, 1.2, .5), (7.6, 8.4, .4), (22, 22.8, .4), (41.6, 44, .6)): band(p, Z_(T_), y0, y1, e, K)
        lid(p, T_, 44, c["roofc"]); [(box(p, Frame(v, t), 0, 0, -4, 46, 1.0, 1.0, S, K), spire(p, tuple(v), 1.35, 46, 53, K, 4)) for v in Z_(T_)]; m = np.array(T_.centroid.coords[0]); spire(p, tuple(m), 5.2, 44, 63, c["slate"], 8); cross_(d, tuple(m), 62.5, 2.6, c["gildc"]) if False else None
    hb = Lf/2-w*1.7; e = Frame(f(0, w*.35), t, o); q0, q1 = e(-hb, 0), e(hb, 0); q0, q1 = (q0, q1) if np.array([(q1-q0)[1], -(q1-q0)[0]])@o > 0 else (q1, q0); L = 2*hb; fwall(p, q0, q1, -4, 30, [(L*(.18+.32*i)-2.0, L*(.18+.32*i)+2.0, .3, 6.6+(1.2 if i == 1 else 0), 1.4, c["doorw"], "p") for i in range(3)]+[(L*(.10+.16*i)-1.1, L*(.10+.16*i)+1.1, 10.2, 15.4, .8, c["stained"], "p") for i in range(6)], S, K, 0, K)
    g1 = Frame(f.c, o, t); gable(p, g1, -8, w*.35, hb+.2, 30, 41, c["slate"], S, .4, (False, True)); cc = e(0, .12); th = np.linspace(0, 2*np.pi, 49); V = lambda rr, k, dd=0.: np.array([cc[0]+t[0]*rr*np.sin(k)+o[0]*dd, 24+rr*np.cos(k), cc[1]+t[1]*rr*np.sin(k)+o[1]*dd])   # 장미창
    for a, b in zip(th[:-1], th[1:]): quad(p, V(0.02, a), V(0.02, b), V(5.0, b), V(5.0, a), c["stained"], [(0, 0), (.1, 0), (1, 5), (0, 5)], [o[0], 0, o[1]]); quad(p, V(5.0, a, .25), V(5.0, b, .25), V(5.8, b, .25), V(5.8, a, .25), K, [(0, 0), (.6, 0), (.6, .8), (0, .8)], [o[0], 0, o[1]])
    [tube(d, [V(1.1, k, .15), V(5.0, k, .15)], .14, K, 5) for k in np.arange(12)*np.pi/6]; [tube(d, [V(rr, k, .15) for k in th[::2]], .16, K, 5) for rr in (1.1, 3.2, 5.0)]
    for i in range(20): box(p, f, 0, w*.8+.36*(i+.5)+.3, -6, -.0-.17*(i+1)+.4, Lf/2-2, .18, c["stair"], c["stair"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(body, O, -5, H, 1.0)+B, gone=[], clear=[tuple(O)])

@make
def technomart():
    """강변 테크노마트(1998): 열 층짜리 넓은 상가 위에 189 m 사무동. 밝은 돌과 푸른 유리"""
    O = np.array([15124.9, -1143.4]); g = rel(pick(*O, 12836), O, .8); c = C; p, d = Part(), Part(); H, hp = 189.0, 52.0; S, K = c["beigep"], c["stonew"]; P = Z_(g); sq = shapely.Polygon([(-8.8, -85.9), (-68.6, -21.0), (-55.1, -2.5), (14.4, 39.2), (21.0, 46.1), (74.5, -10.8)])
    stonewin(p, d, g, -3, hp, [(y, y+2.2, "") for y in (13.2, 18.4, 23.6, 28.8, 34.0, 39.2)], 6.2, 4.2, S, K, c["sash"], .4, 8); inn = g.buffer(.06, join_style="mitre"); wall(p, Z_(inn), .4, 9.5, c["stnglass"]); mullions(d, inn, .4, 9.5, 2.6, .08, .16, c["whst"]); lid(p, g, hp-1, c["roofc"])
    for y0, y1, o in ((-3, .5, .3), (9.4, 11.2, .7), (44.5, 45.2, .3), (hp-1.6, hp, .7)): band(p, P, y0, y1, o, K)
    # 사무동: 북쪽 네모 위, 남서쪽을 보는 긴 판. 가운데가 불룩한 푸른 유리
    a = np.array([83.3, 75.1]); a /= np.hypot(*a); m = np.array([2.0, -22.0]); f = Frame(m, a); f.b = f.b if f.b[1] > 0 else -f.b; hu, hw = 33.0, 15.0; T_ = rect(f, -hu, hu, -hw, hw)
    for A, B, L, t, o in face(T_):
        if L > 40: W = [(s0, s1, y, y+2.0, .3, c["bandg"], "") for y in np.arange(hp+4, H-12, 3.75) for s0, s1 in ((1.2, L*.27), (L*.73, L-1.2))]
        else: W = [(s0, s1, y, y+2.0, .3, c["bandg"], "") for y in np.arange(hp+4, H-12, 3.75) for s0, s1 in bays(L, 5.6, 4.4, .8)]
        fwall(p, A, B, hp-1, H-6, W, S, K)
        if L > 40:
            mid = (A+B)/2; r = L*.23; arc = [mid+t*r*s-o*.0+o*(3.6*(1-s*s)) for s in np.linspace(-1, 1, 13)]; loft(p, [(y, np.array(arc)) for y in (hp-1, H+2)], c["bandg"], smooth=40, closed=False, out=tuple((mid-o*30))); lid(p, shapely.Polygon(arc), H+2, c["roofc"])
            for y in np.arange(hp+3.75, H+2, 3.75): tube(d, [[q[0]+o[0]*.05, y, q[1]+o[1]*.05] for q in arc], .10, c["whst"], 4)
    lid(p, T_, H-7, c["roofc"]); prism(p, T_.difference(T_.buffer(-.7, join_style="mitre")), H-7, H-5, S, K); box(p, f, 0, 0, H-7, H+3, 14, 9.5, c["bandg"], c["roofc"]); tube(d, [[m[0], H+3, m[1]], [m[0], H+17, m[1]]], .22, c["whst"], 6); rooftop(p, g.difference(T_.buffer(4)), hp-1, 9, 4)
    q = f(0, hw+4.2); letters(p, "TECHNO MART", (q[0], H-3.2, q[1]), [f.b[1], -f.b[0]], 3.0, .5, c["bluesign"]); q = f(0, -hw-4.2); letters(p, "TECHNO MART", (q[0], H-3.2, q[1]), [-f.b[1], f.b[0]], 3.0, .5, c["bluesign"]); s_, r, o, L, a_, b_ = side(g, (-.7, -.7)); q = (a_+b_)/2+o*.9; letters(p, "테크노마트", (q[0], 48.4, q[1]), r, 3.4, .4, c["crim"]); s_, r, o, L, a_, b_ = side(g, (-.75, .6)); q = (a_+b_)/2+o*.9; letters(p, "테크노마트", (q[0], 48.4, q[1]), r, 3.4, .4, c["crim"])
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(g, O, -4, hp, 1.0)+blk(T_, O, hp-2, H, .5), gone=[])

@make
def seoulstation():
    """서울역 새 역사(2003): 선로 위에 얹은 대합실. 동쪽 광장을 보는 휜 유리벽과 살로 받친 흰 지붕. 북쪽은 상가, 남쪽은 승강장 지붕"""
    O = np.array([4090., -3190.]); M_ = rel(pick(4080, -3190, 20153, r=90), O, .8); Nn = rel(pick(4060, -3345, 17042, r=120), O, .8); Ss = rel(pick(4087, -3065, 20203, r=120), O, .8); c = C; p, d = Part(), Part(); deck, H = 8.4, 25.0; W_ = c["whst"]
    # 대합실: 바닥판, 유리벽, 지붕
    prism(p, M_, deck-1.4, deck, c["concw"], c["pavw"], c["soffit"]); inn = M_.buffer(-3.2, join_style="mitre").buffer(-2).buffer(2, quad_segs=6); inn = max(shapely.get_parts(inn), key=lambda q: q.area); inn = shapely.simplify(inn, .15); wall(p, Z_(inn), deck, H-3.5, c["stnglass"]); mullions(d, inn, deck, H-3.5, 3.0, .10, .35, W_, np.arange(deck+4, H-4, 4.2), W_, .14)
    x0, z0, x1, z1 = M_.bounds; hh = lambda x, z: H-3.5+4.6*np.clip(1-((np.asarray(z)-(z0+z1)/2)/((z1-z0)/2*1.12))**2, 0, 1)+1.5*np.clip((np.asarray(x)-20)/80, 0, 1); big = M_.buffer(3.0).buffer(-1.0); big = max(shapely.get_parts(big), key=lambda q: q.area); big = shapely.segmentize(shapely.simplify(big, .2), 6.0)
    cells = [q for i in range(int((x1-x0+8)//9)+1) for j in range(int((z1-z0+8)//9)+1) for q in shapely.get_parts(shapely.intersection(big, shapely.box(x0-4+9*i, z0-4+9*j, x0-4+9*(i+1), z0-4+9*(j+1)))) if q.geom_type == "Polygon" and q.area > .05]
    for q in cells: q = shapely.segmentize(q, 4.5); lid(p, q, lambda x, z: hh(x, z)+1.1, c["domew"]); lid(p, q, hh, c["whitep"], False)
    for a, b, L, t, o in face(big): ya, yb = float(hh(*a)), float(hh(*b)); quad(p, [a[0], ya, a[1]], [b[0], yb, b[1]], [b[0], yb+1.1, b[1]], [a[0], ya+1.1, a[1]], W_, [(0, 0), (L, 0), (L, 1.1), (0, 1.1)], [o[0], 0, o[1]])
    ex = M_.buffer(-1.2, join_style="mitre"); ex = max(shapely.get_parts(ex), key=lambda q: q.area).exterior; n = int(ex.length/12)
    for i in range(n):   # 나뭇가지처럼 벌어진 기둥
        q = np.array(ex.interpolate(ex.length*i/n).coords[0]); u = np.array(ex.interpolate(ex.length*(i+.02)/n).coords[0])-q; u /= np.hypot(*u); o = np.array([u[1], -u[0]]); tube(p, [[q[0], -2, q[1]], [q[0], 15.5, q[1]]], .42, W_, 10)
        for s, w in ((-3.6, 1.6), (3.6, 1.6), (0, -2.8)): e = q+u*s+o*w; tube(d, [[q[0], 15.3, q[1]], [e[0], float(hh(*e))+.1, e[1]]], .17, W_, 6)
    # 광장 쪽(동쪽) 아래층과 큰 계단
    pl = M_.intersection(shapely.box(34, z0-1, x1+1, z1+1)).buffer(-1.0, join_style="mitre"); pl = max(shapely.get_parts(pl), key=lambda q: q.area); prism(p, pl, -2, deck-1.4, c["stnglass"]); mullions(d, pl, 0, deck-1.4, 2.4, .08, .14, W_); s_, r, o, L, a_, b_ = side(M_, (.75, -.6)); k = (a_+b_)/2; e = Frame(k, r, o); B = []
    for i in range(46): box(p, e, 0, .32*(i+.5), -2, deck-.18*(i+1)-.02, min(L/2-2, 15), .16, c["stair"], c["stair"])
    for s in (-1, 1): box(p, e, s*(min(L/2-2, 15)+1.3), 7.4, -2, 3.2, 1.2, 7.4, c["granite"], c["granite"])
    for i in range(0, 46, 6): B.append(([tuple(v+O) for v in e.ring([(-14, .32*i-.1), (14, .32*i-.1), (14, .32*(i+6)), (-14, .32*(i+6))])], -2, max(deck-.18*(i+3), .3)))
    q = k-o*2.4; y = float(hh(*k)); box(p, Frame(k-o*1.0, r), 0, 0, 14.6, 18.6, 13, .35, c["bluesign"], W_, W_); q = k-o*.6; letters(p, "서울역", (q[0]-r[0]*6.2, 16.6, q[1]-r[1]*6.2), r, 2.7, .15, c["lampw"]); letters(p, "Seoul Station", (q[0]+r[0]*4.2, 16.4, q[1]+r[1]*4.2), r, 1.45, .15, c["lampw"])
    # 북쪽 상가
    Hn = 27.0; prism(p, Nn, 7.0, 7.2, c["concw"], None, c["soffit"]); stonewin(p, d, Nn, 7.0, Hn, [(9.0, 12.4, ""), (15.2, 18.4, "")], 9.0, 6.4, c["whitep"], W_, c["bandg"], .3, 14); lid(p, Nn, Hn-1, c["roofc"]); band(p, Z_(Nn), Hn-1.4, Hn, .3, W_); band(p, Z_(Nn), 7.0, 7.9, .3, W_); rooftop(p, Nn, Hn-1, 9, 5)
    for g_, y1, st in ((Nn, 7.0, 13.0), (Ss, 9.2, 13.0)):
        b0 = g_.buffer(-1.5, join_style="mitre").bounds
        for x in np.arange(b0[0], b0[2]+1, st):
            for z in np.arange(b0[1], b0[3]+1, 15.0):
                if g_.contains(shapely.Point(x, z)): box(p, Frame((x, z), (1, 0)), 0, 0, -3, y1, .45, .45, c["concw"])
    s_, r, o, L, a_, b_ = side(Nn, (1, 0)); q = (a_+b_)/2+o*.5; letters(p, "롯데마트", (q[0]-r[0]*L*.22, 22.6, q[1]-r[1]*L*.22), r, 2.8, .3, c["crim"]); letters(p, "롯데아울렛", (q[0]+r[0]*L*.22, 22.6, q[1]+r[1]*L*.22), r, 2.8, .3, c["crim"])
    # 남쪽 승강장 위: 주차장을 겸한 낮은 지붕
    prism(p, Ss, 9.2, 10.2, c["concw"], c["asph"], c["soffit"]); prism(p, Ss.difference(Ss.buffer(-.3, join_style="mitre")), 10.2, 11.3, c["whitep"], W_)
    return dict(at=O, parts={"": p, "_d": d}, id=0, blocks=blk(M_, O, deck-1.4, H-3, 1.0)+blk(pl, O, -3, deck-1, 1.0)+blk(Nn, O, 7, Hn, 1.0)+blk(Ss, O, 9.2, 10.2, 1.0)+B, gone=[], clear=[tuple(np.array(q.representative_point().coords[0])+O) for q in (M_, Nn, Ss)]+[(4044.6, -3279.6), (4118.5, -3280.2)])
