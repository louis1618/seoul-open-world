"""경비행기 조종석. 좌표는 비행기 모형과 같다: 원점 무게중심, x 오른쪽, y 위, z 뒤쪽. 단위는 미터."""
from cabin import *
ZP = -.665                 # 계기판 앞면
FLOOR = -.50
PANEL = 40                 # 회색 도장판
def gauge(p, x, y, r, page, bezel=True):
    """둥근 계기: 나사 넷 달린 검은 테, 움푹한 눈금판, 유리 테두리"""
    q = Part(); sq = rr(r*1.10, r*1.10, r*.42, 5); pad(q, sq, .0045, .0018, PLASTIC, back=-.004)
    q.lathe([(.0045, r*1.02), (.0075, r*1.00), (.0078, r*.965), (.0040, r*.945)], GLOSS, 56, axis=2); p.add(q, None, (x, y, ZP))
    a = np.linspace(0, 2*np.pi, 57); c = np.array([x, y, ZP+.0049]); T = []; U = []
    for i in range(56):
        v = [c, c+[r*.955*np.cos(a[i]), r*.955*np.sin(a[i]), 0], c+[r*.955*np.cos(a[i+1]), r*.955*np.sin(a[i+1]), 0]]; T.append(v); U.append([(page+.5+(w[0]-x)/r*.49, .5-(w[1]-y)/r*.49) for w in v])
    q = Part(); q.tris(np.array(T), SCREEN, np.array(U), smooth=5); face(q, 0, (0, 0, 1)); p.add(q)
    for sx in (-1, 1):
        for sy in (-1, 1): screw(p, (x+sx*r*.94, y+sy*r*.94, ZP+.0045), np.eye(3), .0026)
def rocker(p, x, y, M=None, red=False, on=True):
    """위아래로 눕는 스위치"""
    q = Part(); pad(q, rr(.0085, .0145, .002, 3), .002, .0008, GLOSS, back=-.003); pad(q, rr(.0068, .0125, .0015, 3), .0055, .0018, REDP if red else TRIM, rx(.22 if on else -.22), (0, 0, .0010), back=-.004); p.add(q, M, (x, y, ZP+.0005))
def knob_pull(p, x, y, r, mat, out, vernier=False):
    """당기고 미는 손잡이: 은빛 봉과 둥근 머리"""
    q = Part(); q.lathe([(-.002, .0135), (.004, .0135), (.006, .011), (.006, .006)], SATIN, 24, axis=2); q.tube([(0, 0, -.02), (0, 0, out)], .0048, SATIN, 12)
    q.lathe([(out-.002, .0055), (out, r*.72), (out+.004, r*.96), (out+.011, r), (out+.018, r*.94), (out+.0215, r*.70), (out+.0225, 0)], mat, 30, axis=2)
    if vernier: [q.box((r*np.cos(a)*.97, r*np.sin(a)*.97, out+.011), (.0014, .0014, .006), mat, .0008) for a in np.linspace(0, 2*np.pi, 20, False)]
    p.add(q, None, (x, y, ZP))
def throttle(): p = Part(); knob_pull(p, 0, 0, .0205, PLASTIC, .030); p.t = [t-[0, 0, ZP] for t in p.t]; return p
def flap():
    p = Part(); p.box((0, 0, .008), (.0035, .003, .010), SATIN, .001); soft(p, (0, 0, .024), (.0135, .0055, .0095), .004, WHITE); return p
def yoke():
    """양쪽으로 솟은 손잡이 두 개의 조종간. 손잡이에는 무전 단추와 트림 스위치가 있다"""
    p = Part(); p.tube([(0, 0, -.28), (0, 0, -.004)], .0110, SATIN, 16); p.lathe([(-.045, .0135), (-.040, .021), (-.012, .024), (-.006, .020)], PLASTIC, 28, axis=2)
    soft(p, (0, -.002, .004), (.058, .034, .017), .015, PLASTIC, None, (0, .002, .004), 11); pad(p, rr(.040, .021, .008), .004, .0016, GLOSS, None, (0, -.001, .0225), back=-.006)
    for s in (-1, 1):
        P = np.array([(.045, -.006, .004), (.078, -.006, .008), (.105, .000, .011), (.1235, .016, .012), (.131, .040, .012), (.1315, .066, .012), (.128, .090, .013), (.121, .108, .016)]); u = np.linspace(0, 7, 34); P = PchipInterpolator(np.arange(8), P)(u)*[s, 1, 1]
        R = np.interp(u, [0, 1.6, 2.6, 3.2, 6, 7], [.0125, .0115, .0135, .0162, .0162, .0150]); i = len(p.t); p.tube(P, list(R), HIDE, 18); q = Part(); q.lathe([(-.004, .0150), (.003, .0135), (.0065, .008), (.0075, 0)], HIDE, 18, axis=2); d = P[-1]-P[-2]; d /= np.linalg.norm(d); a = np.cross([0, 0, 1.], d); a /= np.linalg.norm(a); p.add(q, np.c_[a, np.cross(d, a), d], P[-1])
        stitch(p, [v+[-s*.0163, 0, .002] for v in P[13:31]])
    q = Part(); pad(q, rr(.0045, .0062, .003, 4), .004, .0015, REDP, back=-.004); p.add(q, rx(-.5), (-.1205, .1085, .029)); button(p, (.0, .012, .0262), .012, .007, np.eye(3), None, GLOSS); q = Part(); q.box((0, 0, 0), (.0035, .009, .003), REDP, .001); p.add(q, None, (.1205, .096, .0315)); grain(p); return p
def cockpit(P, keep):
    """P: 동체 겉면의 점 (안쪽 벽을 여기서 만든다), keep: 유리가 아닌 자리"""
    p = Part(); lin = P*[.955, .965, 1]; sel = keep & ~((P[:-1, :-1, 2] < -.60) & (P[:-1, :-1, 1] > .20)) & (P[:-1, :-1, 2] > -.95) & (P[:-1, :-1, 2] < 1.85); high = P[:-1, :-1, 1] > .02
    for m, k in ((LINER, high), (PANEL, ~high)): sheet(p, lin, m, at=np.array([0, .1, .45]), keep=sel & k, smooth=50)
    # 앞 덮개: 유리 밑에서 계기판 위로 넘어와 처마처럼 나온다
    xs = np.linspace(-.56, .56, 45); dy = lambda x, z: -.030*(x/.53)**4*np.interp(z, [-.80, -.62], [0, 1]); rows = [(-1.12, .286), (-1.0, .288), (-.88, .288), (-.78, .283), (-.70, .274), (-.645, .264), (-.618, .256), (-.606, .247), (-.609, .238), (-.63, .235), (ZP, .236)]
    sheet(p, np.array([[[x, y+dy(x, z), z] for x in xs] for z, y in rows]), SOFT, d=(0, .6, .5)); stitch(p, [[x, .2585+dy(x, -.62), -.6190] for x in xs[1:-1]])
    lo = -.165; sheet(p, np.array([[[x*.96, y, ZP] for x in np.linspace(-.56, .56, 94)] for y in np.linspace(.240, lo, 35)]), PANEL, d=(0, 0, 1)); sheet(p, np.array([[[x*.985, lo, z] for x in xs] for z in (ZP, -.70, -.95)]), PLASTIC, d=(0, -1, 0))
    p.tube([(x*.985, lo, ZP+.001) for x in xs], .005, SOFT, 8)
    # 계기 여섯, 회전계와 방위 지시기
    X = (-.440, -.343, -.246, -.149); Y = (.172, .074); r = .0435
    for (i, j), g in {(0, 0): 0, (1, 0): 3, (2, 0): 2, (3, 0): 6, (0, 1): 8, (1, 1): 4, (2, 1): 5, (3, 1): 1}.items(): gauge(p, X[i], Y[j], r, 10+g*2)
    knob(p, (-.343+.036, .074-.040, ZP+.006), .0062, .010, np.eye(3), TRIM); knob(p, (-.246-.036, .172-.040, ZP+.006), .0062, .010, np.eye(3), TRIM); knob(p, (-.149-.036, .074-.040, ZP+.006), .0062, .010, np.eye(3), TRIM)
    # 가운데 무선 장비 기둥: 음성판, GPS 지도, 무전기, 응답기
    cx = .022; w = .186
    pad(p, rr(w/2+.008, .186, .006), .003, .0012, TRIM, None, (cx, .040, ZP), back=-.002)
    def box_(y, h, n=None, page=None, d=.008):
        pad(p, rr(w/2, h/2, .004), d, .0016, PLASTIC, None, (cx, y, ZP+.002), back=-.002); quad(p, (cx, y, ZP+.0022+d), w*.985, h*.97, SCREEN if page is not None else PRINT, None if page is not None else dash.puv(n), page=page)
        for s in (-1, 1): screw(p, (cx+s*(w/2+.0035), y, ZP+.003), np.eye(3), .0024)
    box_(.2010, .034, "audio"); h = w*.75/1.6
    pad(p, rr(w/2, .058, .006), .012, .004, PLASTIC, None, (cx, .1225, ZP+.002), back=-.002); quad(p, (cx-.018, .1225, ZP+.0143), w*.78, w*.78/1.6, SCREEN, page=5)
    for i, n in enumerate(("menu", "back", "ok")): button(p, (cx+.077, .160-i*.017, ZP+.014), .020, .0115, np.eye(3), n, TRIM, .001, .002)
    knob(p, (cx+.077, .088, ZP+.0135), .0105, .012, np.eye(3), TRIM); knob(p, (cx+.077, .088, ZP+.0255), .0066, .009, np.eye(3), TRIM)
    box_(.0160, .092, "radio"); box_(-.0575, .046, "xpdr")
    for y in (.0402, -.0045): knob(p, (cx-w/2+w*452/512, y, ZP+.0105), .0112, .011, np.eye(3), TRIM); knob(p, (cx-w/2+w*452/512, y, ZP+.0215), .0070, .009, np.eye(3), TRIM)
    # 오른쪽: 연료와 기름 계기, 작은 물건 칸, 안내판
    gx = .190
    pad(p, rr(.050, .050, .006), .005, .002, PLASTIC, None, (gx, .164, ZP), back=-.003); quad(p, (gx, .164, ZP+.0053), .094, .094, SCREEN, page=24); loop(p, rr(.048, .048, .005), [(.001, .005), (0, .0075), (-.002, .0075), (-.003, .005)], GLOSS, None, (gx, .164, ZP))
    q = Part(); path = rr(.115, .060, .012); pad(q, path, .006, .003, PANEL, back=-.002); quad(q, (0, .040, .0063), .170, .0106, PRINT, (0, 960/2048, .25, 1024/2048)); q.box((0, -.010, .008), (.026, .006, .004), SATIN, .003); p.add(q, None, (.375, .160, ZP))
    for i in range(16): x = .160+.046*(i % 8); y = .070-.052*(i//8); q = Part(); q.lathe([(0, .0085), (.002, .0085), (.003, .007), (.0085, .0068), (.0095, .005), (.0095, 0)], PLASTIC, 20, axis=2); p.add(q, None, (x, y, ZP)); u = dash.puv("brkr"); quad(p, (x, y-.0175, ZP+.0006), .040, .040, PRINT, (u[0]+(u[2]-u[0])*i/16, u[1], u[0]+(u[2]-u[0])*(i+1)/16, u[3]))
    # 왼쪽 아래: 시동 열쇠, 스위치 줄
    u = dash.puv("mag"); quad(p, (-.462, -.030, ZP+.0006), .086, .086, PRINT, u); q = Part(); q.lathe([(0, .0165), (.004, .0160), (.0055, .0125), (.0055, 0)], SATIN, 32, axis=2); q.box((0, 0, .012), (.0022, .0105, .011), SATIN, .001, rz(-.70)); q.tube([(.004+.008*np.cos(a), -.004+.008*np.sin(a), .024+.002*np.sin(a)) for a in np.linspace(0, 6.283, 17)], .001, SATIN, 6); p.add(q, None, (-.462, -.030-.0025, ZP))
    u = dash.puv("sw")
    for i in range(8): x = -.390+.0385*i; rocker(p, x, -.020, None, i < 2, i not in (4, 5)); quad(p, (x, -.0435, ZP+.0006), .0385, .01925, PRINT, (u[0]+(u[2]-u[0])*i/8, u[1], u[0]+(u[2]-u[0])*(i+1)/8, u[3]))
    rocker(p, -.150, -.105); u = dash.puv("plac"); quad(p, (-.215, -.105, ZP+.0006), .100, .0125, PRINT, (.5*.5, u[1], .5, u[3])); vent(p, (-.470, -.115, ZP+.002), .050, .044, np.eye(3), 4, 3); vent(p, (.480, -.115, ZP+.002), .050, .044, np.eye(3), 4, 3)
    # 기화기 열, 스로틀, 혼합기, 플랩
    u = dash.puv("thr")
    for i, (x, mat, rr_, o) in enumerate(((-.055, PLASTIC, .012, .010), (.022, None, 0, 0), (.099, REDP, .0145, .012))):
        if mat: knob_pull(p, x, -.128, rr_, mat, o, mat == REDP)
        quad(p, (x, -.0985, ZP+.0010), .072, .072, PRINT, (u[0]+(u[2]-u[0])*i/3, u[1], u[0]+(u[2]-u[0])*(i+1)/3, u[3]))
    q = Part(); pad(q, rr(.036, .054, .005), .003, .0012, PLASTIC, back=-.002); quad(q, (.006, 0, .0033), .050, .100, PRINT, dash.puv("flap")); q.box((-.022, -.008, .0034), (.0022, .036, .0006), RUBBER); p.add(q, None, (.190, -.100, ZP))
    # 가운데 기둥: 트림 바퀴, 연료 선택
    sheet(p, np.array([[[x, y, z] for x in (-.075, .119)] for y, z in ((lo, ZP), (-.20, -.655), (-.30, -.600), (-.385, -.520), (-.415, -.44), (-.420, -.30), (-.445, -.275), (FLOOR, -.27))]), PANEL, d=(0, .5, 1), smooth=50)
    for s, x in ((-1, -.075), (1, .119)): q = Part(); v = [(lo, -.95), (lo, ZP), (-.20, -.655), (-.30, -.600), (-.385, -.520), (-.415, -.44), (-.420, -.30), (-.445, -.275), (FLOOR, -.27), (FLOOR, -.95)]; q.tris(np.array([[(x, *v[0]), (x, *v[i]), (x, *v[i+1])] for i in range(1, 9)]), PANEL, smooth=5); face(q, 0, (s, 0, 0)); p.add(q)
    n = np.array([0, .5, 1.]); n /= np.linalg.norm(n); Mt = rx(-.46); q = Part(); q.lathe([(-.011, .052), (-.011, .060), (-.008, .064), (.008, .064), (.011, .060), (.011, .052)], RUBBER, 64, axis=0); [q.box((0, .0645*np.cos(a), .0645*np.sin(a)), (.0095, .0018, .0018), RUBBER, .0008, rx(a)) for a in np.linspace(0, 2*np.pi, 36, False)]; p.add(q, None, (-.024, -.268, -.660)); q = Part(); pad(q, rr(.016, .070, .004), .001, .0004, GLOSS); p.add(q, rx(-.46), (-.024, -.262, -.6215))
    quad(p, (.030, -.262, -.6205), .042, .084, PRINT, dash.puv("trim"), Mt); q = Part(); q.lathe([(0, .034), (.004, .033), (.005, .028), (.005, 0)], PLASTIC, 36, axis=2); soft(q, (0, 0, .013), (.0075, .026, .008), .006, REDP); p.add(q, rx(-np.pi/2+.10), (.022, -.4170, -.365)); quad(p, (.022, -.4155, -.365), .130, .130, PRINT, dash.puv("fuel"), rx(-np.pi/2+.03))
    # 발밑과 방향타 페달
    sheet(p, np.array([[[x, FLOOR+.004, z] for x in np.linspace(-.53, .53, 16)] for z in np.linspace(-.95, 1.8, 30)]), CARPET, d=(0, 1, 0)); sheet(p, np.array([[[x, y, -.945] for x in np.linspace(-.53, .53, 16)] for y in np.linspace(FLOOR, .22, 8)]), CARPET, d=(0, 0, 1))
    for x0 in (-.27, .30):
        for s in (-1, 1): q = Part(); pad(q, rr(.040, .062, .010), .010, .004, RUBBER, back=-.006); [q.box((0, -.044+.022*k, .0108), (.031, .0030, .002), SATIN, .001) for k in range(5)]; p.add(q, rx(-.42), (x0+s*.085, -.375, -.800)); p.tube([(x0+s*.085, -.375, -.806), (x0+s*.085, -.455, -.86)], .010, SATIN, 10)
        p.tube([(x0-.14, -.455, -.86), (x0+.14, -.455, -.86)], .010, SATIN, 10)
    # 문 안쪽: 팔걸이, 손잡이, 지도 주머니. 천장: 해가리개, 등, 나침반
    for s in (-1, 1):
        wx = lambda y, z=0: s*.530
        soft(p, (s*.505, -.150, -.02), (.028, .020, .200), .014, SOFT, None, (0, .003, 0), 11); stitch(p, [(s*.4795, -.1385, z) for z in np.linspace(-.20, .16, 30)]); q = Part(); pad(q, rr(.130, .070, .02), .006, .003, HIDE2, back=-.004); stitch(q, np.c_[rr(.122, .062, .015), np.full(24, .0062)]); p.add(q, ry(-s*np.pi/2), (s*.520, -.330, -.02))
        q = Part(); pad(q, rr(.048, .017, .006), .005, .002, SATIN, back=-.006); q.box((.010, 0, .011), (.030, .0065, .004), SATIN, .003); p.add(q, ry(-s*np.pi/2), (s*.524, -.050, -.34))
        soft(p, (s*.255, .612, -.045), (.175, .006, .070), .006, TRIM, rx(-.62), (0, .002, 0), 9); p.tube([(s*.42, .650, -.10), (s*.09, .650, -.10)], .0055, SATIN, 8)
        for z in (-.36, .30): p.tube([(s*.502, -.02, z), (s*.500, .02, z)], .006, SATIN, 8)
    q = Part(); soft(q, (0, 0, 0), (.036, .032, .030), .014, PLASTIC); quad(q, (0, .004, .0302), .056, .030, SCREEN, page=6); q.box((0, -.024, .029), (.020, .004, .003), SATIN, .002); p.add(q, rx(-.05), (0, .535, -.520)); p.tube([(0, .562, -.522), (0, .640, -.330)], .006, PLASTIC, 10)
    q = Part(); pad(q, rr(.060, .100, .02), .014, .006, LINER, back=-.02); q.lathe([(.013, .022), (.017, .020), (.018, 0)], WHITE, 28, axis=2); p.add(q, np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float), (0, .690, .30))
    for x, s in ((-.27, -1), (.27, 1)):
        g = Part(); seat(g, 0, .16, -.150, SEATIN, HIDE2, 1.0, False, -s); p.add(g, np.diag([.94, .95, 1.0]), (x, -.0075, 0)); [p.box((x+k*.17, -.475, .08), (.012, .022, .32), SATIN, .004) for k in (-1, 1)]
        P_ = np.array([[x+s*.20, .52, .42], [x+s*.17, .33, .37], [x+s*.12, .02, .30], [x+s*.15, -.16, .27]]); sheet(p, np.array([P_+[-.023, 0, 0], P_+[.023, 0, 0]]), BELT, d=(0, 0, -1))
    g = Part(); bench(g, 0, 0); p.add(g, np.diag([.70, .95, .95]), (0, -.155, 1.02)); grain(p); return p
