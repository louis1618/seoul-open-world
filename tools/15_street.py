"""거리 시설 모형 → assets/models/street.bin
모형 기준: +x = 길 진행 방향, +z = 그 오른쪽(보도 안쪽), 찻길은 -z 쪽, 바닥 y=0.
부품 색은 표의 번호로 넣고 머리글에 색표를 함께 적는다. 이름_g 유리, 이름_l 빛나는 면."""
import json, struct, numpy as np
from meshkit import Part
from common import OUT as OUTD
OUT = "/home/user/seoul-open-world/assets/models/street.bin"
Part.fine = False
C = {}; T = []
def col(n, r, g, b, a=0.0): C[n] = len(T); T.append([r, g, b, a])
col("char", .040, .042, .046, .45); col("steel", .46, .47, .48, .85); col("grey", .30, .31, .32, .35); col("white", .74, .75, .75, .15); col("black", .018, .018, .020, .2); col("rub", .020, .020, .020)
col("granite", .40, .392, .375); col("marble", .46, .435, .39); col("wood", .30, .165, .075); col("green", .020, .24, .115, .15); col("teal", .006, .085, .090, .1); col("yellow", .72, .42, .012); col("orange", .72, .16, .015)
col("red", .42, .020, .015, .1); col("blue", .010, .07, .30, .1); col("cab", .27, .31, .28, .15); col("conc", .36, .35, .33); col("tile", .55, .54, .50); col("dark", .07, .07, .07); col("tent", .006, .070, .040); col("soil", .07, .045, .028)
col("leafg", .045, .10, .025); col("fl_r", .50, .025, .030); col("fl_y", .75, .42, .02); col("fl_p", .42, .06, .30); col("fl_w", .72, .70, .66); col("cream", .60, .55, .44); col("brown", .085, .055, .040, .2); col("sil", .60, .61, .62, .9); col("paper", .62, .61, .58)
# 빛나는 면: r=종류(4: 흰 판) g=밝기 b=색온도(0 차가움, 1 따뜻함)
col("lamp", 0, 0, 0, 1); col("panel", 1, .55, .15, 1); col("led", 1, .25, .95, 1); col("warm", 1, .45, .85, 1); col("cool", 1, .8, 0, 1)
I = {k: v for k, v in C.items()}
out = {}
def put(name, s=None, g=None, l=None):
    for suf, p in (("", s), ("_g", g), ("_l", l)):
        if p is not None and p.t: out[name+suf] = p.bake()
def rot(ax, deg):
    a = np.radians(deg); c, s = np.cos(a), np.sin(a); i, j = (ax+1) % 3, (ax+2) % 3; M = np.eye(3); M[i, i] = c; M[i, j] = -s; M[j, i] = s; M[j, j] = c; return M
def quad(p, a, b, c, d, m, uv=None): p.tris([[a, b, c], [a, c, d]], m, uv, smooth=10)
def face(p, c, r, u, m):
    c, r, u = map(np.asarray, (c, r, u)); quad(p, c-r-u, c+r-u, c+r+u, c-r+u, m)

# ---------------------------------------------------------------- 가로등 (사진: 짙은 회색 기둥, 납작한 LED 등)
def lamp(h, arm, n=10):
    p = Part(); l = Part(); m = I["char"]
    p.lathe([(0, .19), (.03, .19), (.05, .125), (.9, .115), (.95, .09), (h*.55, .078), (h, .052)], m, n, axis=1); p.box((0, .02, 0), (.21, .02, .21), m, .01); p.box((0, .62, -.105), (.05, .16, .012), I["grey"], .004)
    pts = [(0, h-.12, 0), (0, h+.02, -.12), (0, h+.12, -.5), (0, h+.15, -arm)]; p.tube(pts, [.05, .045, .04, .035], m, 8)
    p.box((0, h+.15, -arm-.30), (.15, .035, .42), m, .03); p.box((0, h+.185, -arm-.05), (.05, .02, .16), m, .012)
    p.tube([(0, h-.9, 0), (0, h+.10, -.62)], .014, m, 5)
    face(l, (0, h+.112, -arm-.34), (.115, 0, 0), (0, 0, .33), I["lamp"]); return p, l
s, l = lamp(9.5, 2.1); put("lamp_hi", s, None, l); s, l = lamp(6.6, 1.2); put("lamp_lo", s, None, l)
# 가로등 배너
p = Part(); p.tube([(0, 4.6, 0), (.78, 4.6, 0)], .016, I["char"], 6); p.tube([(0, 3.1, 0), (.78, 3.1, 0)], .016, I["char"], 6)

# ---------------------------------------------------------------- 신호등
def head(n, pitch=.36, r=.135):
    p = Part(); w = n*pitch/2+.05; p.box((0, 0, 0), (w, .21, .10), I["black"], .05)
    for i in range(n):
        x = (i-(n-1)/2)*pitch; th = np.linspace(-.15*np.pi, 1.15*np.pi, 13); R = r+.022
        A = np.stack([x+np.cos(th)*R, np.sin(th)*R, np.full_like(th, -.10)], -1); B = np.stack([x+np.cos(th)*R, np.sin(th)*R, np.full_like(th, -.34)], -1); B[:, 2] += .12*(1-np.clip(np.sin(th)*1.3+.3, 0, 1))
        p.grid(np.stack([A, B]), I["black"]); p.grid(np.stack([A, B]), I["black"], flip=True)
    return p
put("sig3", head(3)); put("sig4", head(4))
# 보행 신호등 몸통 (빛은 코드에서 신호 주기에 맞춘다)
p = Part(); p.box((0, 0, 0), (.21, .42, .09), I["black"], .03)
for y in (.21, -.21):
    for s_ in (-1, 1): p.box((s_*.19, y, -.16), (.006, .19, .10), I["black"])
    p.box((0, y+.19, -.18), (.19, .006, .12), I["black"])
put("walksig", p)

# ---------------------------------------------------------------- 버스 정류장
def shelter(L, depth, median=False):
    p, g, l = Part(), Part(), Part(); H = 2.62; m = I["char"]; back = depth; n = max(2, round(L/2.0)); xs = np.linspace(-L/2, L/2, n+1)
    for x in xs: p.box((x, H/2, back), (.045, H/2, .06), m, .012); p.tube([(x, H-.22, back), (x, H-.02, back-.42), (x, H+.05, back-1.0)], .028, m, 6)
    # 지붕: 앞이 살짝 들린 얇은 판, 밑은 밝은 판
    zs = np.linspace(back+.18, -.42, 9); ys = H+.06+.16*((zs[0]-zs)/(zs[0]-zs[-1]))**1.6
    for off, mm, fl in ((.05, m, True), (0, I["grey"], False)): p.grid(np.stack([np.stack([np.full_like(zs, x), ys+off, zs], -1) for x in (-L/2-.35, L/2+.35)]), mm, flip=fl)
    for x, f in ((-L/2-.35, False), (L/2+.35, True)): a = np.stack([np.full_like(zs, x), ys, zs], -1); b = a+[0, .05, 0]; p.grid(np.stack([a, b]), m, flip=f)
    p.box((0, ys[-1]+.02, zs[-1]), (L/2+.36, .055, .03), m, .01); p.box((0, ys[0]+.02, zs[0]), (L/2+.36, .05, .03), m, .01)
    for i in range(n):   # 뒤 유리와 창틀
        a, b = xs[i]+.05, xs[i+1]-.05; quad(g, (a, .30, back), (b, .30, back), (b, 2.25, back), (a, 2.25, back), I["white"]); quad(g, (b, .30, back+.012), (a, .30, back+.012), (a, 2.25, back+.012), (b, 2.25, back+.012), I["white"])
        for y in (.28, 2.27): p.box(((a+b)/2, y, back), ((b-a)/2, .022, .022), m)
        face(l, ((a+b)/2, H+.045, back-.62), ((b-a)/2*.8, 0, 0), (0, 0, .035), I["cool"]) if not median or i % 2 == 0 else None
    for k in range(1 if L < 6 else 2):   # 긴 의자
        x = 0 if L < 6 else (-L/4, L/4)[k]; w = min(L*.36, 1.7)
        for j in range(4): p.box((x, .45, back-.62+j*.115), (w, .018, .048), I["wood"], .008)
        for sx in (-.8, .8): p.box((x+sx*w, .22, back-.44), (.02, .22, .19), m, .008)
    e = L/2-.05   # 끝에 선 광고판 (밤에 켜진다)
    p.box((e, 1.22, back-.72), (.075, 1.12, .66), m, .02)
    for s_ in (-1, 1): face(l, (e+s_*.078, 1.24, back-.72), (0, 0, -s_*.56), (0, .95, 0), I["panel"])
    # 도착 안내기와 노선도
    p.box((-L*.18, 2.18, back-.55), (.52, .17, .05), I["black"], .02); p.tube([(-L*.18, 2.35, back-.55), (-L*.18, 2.66, back-.55)], .02, m, 6); face(l, (-L*.18, 2.18, back-.602), (-.47, 0, 0), (0, .13, 0), I["led"]); 
    p.box((-L/2+.62, 1.35, back-.045), (.46, .62, .02), I["white"], .008); p.box((-L/2+.62, 1.9, back-.05), (.46, .07, .022), I["blue"], .006)
    for j in range(7): p.box((-L/2+.62, 1.72-j*.15, back-.068), (.40, .045, .002), I["paper"] if j % 2 else I["blue"])
    if median:   # 가운데 섬: 턱, 점자블록, 뒤 난간, 앞머리 충격 완화통
        W = depth+.35; p.box((0, .075, W/2-.55), (L/2+3.2, .075, W/2+.05), I["granite"], .02); p.box((0, .153, -.22), (L/2+3.0, .004, .15), I["yellow"])
        for x in np.arange(-L/2-3, L/2+3.01, 1.5): p.box((x, .62, W-.62), (.022, .48, .022), I["char"])
        for y in (.55, .82, 1.08): p.box((0, y, W-.62), (L/2+3.0, .018, .018), I["char"])
        for s_ in (-1, 1):
            for k in range(3): p.lathe([(0, .30), (.35, .30), (.36, .285), (.55, .285), (.56, .30), (.9, .30), (.93, .24), (.93, 0.001)], I["yellow"] if k % 2 == 0 else I["black"], 14, axis=1, c=(s_*(L/2+3.6+k*.62), 0, W/2-.55))
    return p, g, l
put("shelter_s", *shelter(3.6, 1.25)); put("shelter_l", *shelter(5.4, 1.25)); 
s, g, l = shelter(14.0, 1.75, True); put("shelter_c", s, g, l)
# 정류장 표지판 기둥
p = Part(); l = Part(); p.lathe([(0, .13), (.02, .13), (.04, .035), (2.75, .035)], I["char"], 10, axis=1); p.lathe([(-.025, .001), (-.025, .27), (.025, .27), (.025, .001)], I["blue"], 28, axis=2, c=(0, 2.95, 0)); p.box((0, 2.95, -.028), (.13, .10, .003), I["white"], .002); p.box((0, 2.92, -.032), (.10, .035, .002), I["blue"]); p.box((0, 1.75, 0), (.24, .62, .02), I["white"], .008)
for s_ in (-1, 1): p.box((0, 2.27, s_*.022), (.24, .09, .002), I["blue"]); [p.box((0, 2.10-j*.13, s_*.023), (.21, .038, .002), I["paper"] if j % 2 else I["green"]) for j in range(8)]
put("stop_pole", p)

# ---------------------------------------------------------------- 지하철 출입구: 땅에 뚫린 계단 (구멍은 지형에서 뺀다). 입구 x=-3.2, 내려가는 쪽 +x
def entrance(roof):
    p, g, l = Part(), Part(), Part(); L, W = 3.2, 1.45; n = 19; rise = .165; run = 2*L/n; D = n*rise
    for i in range(n):
        x0, y = -L+i*run, -i*rise; quad(p, (x0, y, W), (x0+run, y, W), (x0+run, y, -W), (x0, y, -W), I["granite"]); quad(p, (x0+run, y, W), (x0+run, y-rise, W), (x0+run, y-rise, -W), (x0+run, y, -W), I["conc"]); p.box((x0+run-.03, y+.003, 0), (.022, .003, W-.05), I["yellow"] if i == 0 else I["dark"])
    for s_ in (-1, 1):   # 옆벽과 손잡이
        a = [(-L, 0, s_*W), (L, 0, s_*W), (L, -D-2.4, s_*W), (-L, -D-2.4, s_*W)]; quad(p, *(a if s_ < 0 else a[::-1]), I["tile"]) if False else quad(p, *(a[::-1] if s_ < 0 else a), I["tile"])
        p.tube([(-L-.1, .92, s_*(W-.10)), (-L+.1, .92, s_*(W-.10)), (L, .92-D+.1, s_*(W-.10))], .024, I["steel"], 7)
        for i in range(0, n, 5): x = -L+i*run+.1; p.tube([(x, -i*rise, s_*(W-.10)), (x, .92-i*rise, s_*(W-.10))], .016, I["steel"], 5)
    quad(p, (L, 0, W), (L, 0, -W), (L, -D+2.5, -W), (L, -D+2.5, W), I["tile"]); quad(p, (L, -D, W), (L+4, -D, W), (L+4, -D, -W), (L, -D, -W), I["granite"]); quad(p, (L+4, -D, W), (L+4, -D+2.5, W), (L+4, -D+2.5, -W), (L+4, -D, -W), I["tile"]); quad(p, (L, -D+2.5, -W), (L+4, -D+2.5, -W), (L+4, -D+2.5, W), (L, -D+2.5, W), I["white"])
    for s_ in (-1, 1): a = [(L, -D+2.5, s_*W), (L+4, -D+2.5, s_*W), (L+4, -D, s_*W), (L, -D, s_*W)]; quad(p, *(a[::-1] if s_ < 0 else a), I["tile"])
    for x in (L+.8, L+2.2): face(l, (x, -D+2.48, 0), (0, 0, W*.7), (.09, 0, 0), I["cool"])
    # 대리석 낮은 벽 + 유리 난간 (사진: 광화문역 7번 출구)
    seg = [((0, W+.10), (L+.12, .10)), ((0, -W-.10), (L+.12, .10)), ((L+.02, 0), (.10, W+.2))]
    for (x, z), (hx, hz) in seg:
        p.box((x, .27, z), (hx, .27, hz), I["marble"], .015); p.box((x, .555, z), (hx+.02, .02, hz+.02), I["granite"], .01); n_ = max(1, round(2*max(hx, hz)/1.25)); ax = hx > hz
        for k in range(n_):
            a, b = -max(hx, hz)+2*max(hx, hz)*np.array([k, k+1])/n_; f = (lambda u, y, o: (x+u, y, z+o)) if ax else (lambda u, y, o: (x+o, y, z+u)); sgn = 1 if ax else -1
            for o, fl in ((.012, 0), (-.012, 1)): q = [f(a+.04, .60, o), f(b-.04, .60, o), f(b-.04, 1.42, o), f(a+.04, 1.42, o)]; q = q[::-1] if (fl if sgn > 0 else 1-fl) else q; quad(g, *q, I["white"])
            c = f(a, 1.0, 0); p.box(c, (.02, .44, .02), I["char"], .004)
        p.box((x, 1.45, z), (hx if ax else .025, .018, .025 if ax else hz), I["steel"], .008)
    if roof:   # 유리 지붕을 씌운 출입구
        H = 2.75; m = I["char"]
        for x in np.linspace(-L-.4, L+.1, 5):
            th = np.linspace(0, np.pi, 11); arc = np.stack([np.full(11, x), H+.42*np.sin(th), -np.cos(th)*(W+.12)], -1); p.tube(arc, .035, m, 6)
            for s_ in (-1, 1): p.box((x, .58+(H-.58)/2, s_*(W+.12)), (.035, (H-.58)/2, .035), m, .008)
        X = np.linspace(-L-.4, L+.1, 5); th = np.linspace(0, np.pi, 11); G = np.array([[(x, H+.44*np.sin(t), -np.cos(t)*(W+.12)) for t in th] for x in X]); g.grid(G, I["white"]); g.grid(G, I["white"], flip=True)
        for s_ in (-1, 1): p.box((-.15, H, s_*(W+.12)), (L+.25, .04, .04), m, .01)
        p.box((-L-.4, H+.02, 0), (.05, .20, W+.16), I["teal"], .015); face(l, (-L-.2, H-.02, 0), (0, 0, .6), (.05, 0, 0), I["cool"])
    return p, g, l
put("exit", *entrance(False)); put("exit_r", *entrance(True))
# 출구 번호 기둥: 노란 머리의 삼각기둥
p = Part(); R = .30; th = np.radians([90, 210, 330]); tri = np.stack([np.cos(th), np.zeros(3), -np.sin(th)], -1)*R
def prism(p, y0, y1, k, m):
    a = tri*k
    for i in range(3): j = (i+1) % 3; quad(p, a[i]+[0, y0, 0], a[j]+[0, y0, 0], a[j]+[0, y1, 0], a[i]+[0, y1, 0], m)
    p.tris([[a[0]+[0, y1, 0], a[1]+[0, y1, 0], a[2]+[0, y1, 0]], [a[2]+[0, y0, 0], a[1]+[0, y0, 0], a[0]+[0, y0, 0]]], m, smooth=10)
p.lathe([(0, .12), (.02, .12), (.04, .05), (1.2, .05)], I["steel"], 10, axis=1); prism(p, 1.15, 3.02, 1, I["teal"]); prism(p, 3.02, 3.42, 1.0, I["yellow"]); prism(p, 3.42, 3.45, 1.05, I["white"]); prism(p, 1.12, 1.15, 1.05, I["char"]); put("exit_sign", p)

# ---------------------------------------------------------------- 따릉이 (흰 몸, 초록 바퀴덮개와 바구니)
def wheel(p, c, R, spokes=12, tire=.021, m=I["rub"], w2=None):
    a = np.linspace(0, 2*np.pi, 13); prof = [(np.cos(t)*tire, R+np.sin(t)*tire) for t in a]; p.lathe(prof[::-1], m, 28, axis=2, c=c); p.lathe([(-.010, R-.030), (.010, R-.030), (.010, R-.018), (-.010, R-.018), (-.010, R-.030)][::-1], I["sil"], 28, axis=2, c=c)
    p.lathe([(-.04, .001), (-.04, .022), (.04, .022), (.04, .001)], I["sil"], 10, axis=2, c=c); c = np.asarray(c, float)
    for i in range(spokes): t = i/spokes*2*np.pi; d = np.array([np.cos(t), np.sin(t), 0]); p.tube([c+d*.02+[0, 0, .02*(-1)**i], c+d*(R-.025)], .0016, I["sil"], 3)
def fender(p, c, R, a0, a1, w, m):
    t = np.radians(np.linspace(a0, a1, 14)); v = np.array([-1, -.5, 0, .5, 1]); P = np.array([[(c[0]+np.cos(k)*(R-.022*u*u), c[1]+np.sin(k)*(R-.022*u*u), c[2]+u*w) for u in v] for k in t]); p.grid(P, m); p.grid(P, m, flip=True)
def bike():
    p = Part(); R = .31; a, b = np.array([-.50, R, 0]), np.array([.53, R, 0]); wheel(p, a, R); wheel(p, b, R); W, G = I["white"], I["green"]; bb = np.array([-.06, .285, 0]); st = np.array([-.20, .66, 0]); hd = np.array([.36, .70, 0]); hu = np.array([.32, .86, 0])
    p.tube([bb, [.13, .36, 0], hd], .030, W, 9); p.tube([bb, st], .021, W, 8); p.tube([st, [-.225, .82, 0]], .014, I["sil"], 7); p.tube([hd-[.005, .02, 0], hu], .024, W, 8); p.tube([hu, [.305, 1.0, 0]], .013, I["sil"], 7)
    for s_ in (-1, 1):
        p.tube([bb+[0, 0, s_*.03], a+[0, 0, s_*.055]], .011, W, 6); p.tube([st-[0, .06, 0]+[0, 0, s_*.012], a+[0, 0, s_*.055]], .008, W, 6); p.tube([hd-[-.01, .03, -s_*.045], b+[0, 0, s_*.05]], .013, W, 6); p.tube([[.305, 1.0, s_*.02], [.285, 1.04, s_*.16], [.20, 1.05, s_*.28]], .011, I["sil"], 6); p.tube([[.22, 1.05, s_*.24], [.13, 1.055, s_*.30]], .017, I["black"], 7)
        p.box((-.06+s_*.13, .285-s_*.09, s_*.12), (.045, .010, .035), I["black"], .006); p.tube([bb+[0, 0, s_*.07], (-.06+s_*.13, .285-s_*.09, s_*.08)], .009, I["sil"], 5)
    p.lathe([(.055, .001), (.055, .085), (.062, .085), (.062, .001)], I["black"], 18, axis=2, c=bb); p.box((-.27, .33, .062), (.24, .035, .012), I["white"], .012); fender(p, a, R+.045, 20, 195, .035, G); fender(p, b, R+.045, -10, 150, .035, G)
    p.box((-.235, .855, 0), (.125, .028, .065), I["black"], .026); p.box((-.31, .86, 0), (.055, .03, .095), I["black"], .028)
    c = np.array([.50, .80, 0])   # 앞 바구니
    for y, k in ((0, .82), (.075, .88), (.15, .94), (.225, 1.0)): q = [(c[0]+sx*.125*k, c[1]+y, sz*.165*k) for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1))]; p.tube(q, .006, G, 4)
    for sx in np.linspace(-1, 1, 5):
        for sz in (-1, 1): p.tube([(c[0]+sx*.103, c[1], sz*.135), (c[0]+sx*.125, c[1]+.225, sz*.165)], .0035, G, 3)
    for sz in np.linspace(-1, 1, 6):
        for sx in (-1, 1): p.tube([(c[0]+sx*.103, c[1], sz*.135), (c[0]+sx*.125, c[1]+.225, sz*.165)], .0035, G, 3)
    p.box((c[0], c[1], 0), (.103, .006, .135), G, .003); p.box((.405, .90, 0), (.02, .06, .055), I["black"], .012); p.tube([(-.42, .30, .07), (-.36, .02, .17)], .009, I["sil"], 5); p.lathe([(-.02, .001), (0, .028), (.012, .028), (.012, .001)], I["white"], 10, axis=0, c=(.645, .78, 0)); return p
b_ = bike(); put("bike", b_)
p = Part(); p.box((0, .055, 0), (.36, .055, .16), I["grey"], .02); p.box((.0, .35, .0), (.055, .30, .06), I["white"], .025); p.box((0, .66, 0), (.07, .03, .075), I["green"], .02); put("dock", p)
p = Part(); l = Part(); p.box((0, 1.05, 0), (.28, 1.05, .10), I["white"], .03); p.box((0, 1.86, 0), (.285, .22, .105), I["green"], .03)
for s_ in (-1, 1): p.box((0, 1.05, s_*.102), (.22, .48, .003), I["paper"]); p.box((0, 1.42, s_*.104), (.22, .07, .003), I["green"])
put("bike_sign", p)

# ---------------------------------------------------------------- 배달 오토바이 (언더본형 + 배달통)
def moto(body, box):
    p = Part(); R = .245; a, b = np.array([-.60, R+.045, 0]), np.array([.61, R+.045, 0]); B = I[body]; K = I["black"]
    for c in (a, b): wheel(p, c, R, 14, .047); p.lathe([(-.045, .001), (-.045, .06), (.045, .06), (.045, .001)], I["sil"], 14, axis=2, c=c)
    # 몸통 흐름: 레그실드 → 발판 아래 → 안장 밑
    sec = [(.50, .84, .055, .10), (.44, .72, .06, .125), (.36, .56, .075, .12), (.24, .42, .075, .095), (.05, .36, .085, .085), (-.14, .44, .13, .10), (-.32, .58, .125, .115), (-.55, .66, .095, .105), (-.80, .70, .05, .07)]
    s = np.array(sec); u = np.linspace(0, len(s)-1, 34); s = np.stack([np.interp(u, np.arange(len(s)), s[:, i]) for i in range(4)], -1); k = np.array([1, 2, 1])/4
    for i in range(4): s[1:-1, i] = np.convolve(s[:, i], k, "valid")
    th = np.linspace(0, 2*np.pi, 17); d = np.gradient(s[:, :2], axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True); up = np.stack([-d[:, 1], d[:, 0]], -1); up *= np.sign(up[:, 1:]+1e-9)
    e = lambda v: np.sign(v)*np.abs(v)**.72
    P = np.stack([np.stack([s[i, 0]+up[i, 0]*e(np.sin(th))*s[i, 2], s[i, 1]+up[i, 1]*e(np.sin(th))*s[i, 2], e(np.cos(th))*s[i, 3]], -1) for i in range(len(s))]); j = len(p.t); p.grid(P, B, smooth=50); T0 = p.t[j]; ctr = np.array([-.1, .5, 0])
    n = np.cross(T0[:, 1]-T0[:, 0], T0[:, 2]-T0[:, 0]); q = T0.mean(1); f = (n[:, 2]*q[:, 2]) < 0; 
    if f.mean() > .5: p.t[j] = T0[:, ::-1]
    for s_ in (-1, 1):   # 레그실드 날개
        g_ = np.array([[(.46-.20*t+.05*w, .86-.50*t, s_*(.09+.17*w*np.sin(np.pi*(.22+.68*t)))) for w in np.linspace(0, 1, 6)] for t in np.linspace(0, 1, 9)]); p.grid(g_, B); p.grid(g_, B, flip=True)
        p.tube([(.50, .80, s_*.085), (.545, .58, s_*.085), b+[0, 0, s_*.08]], [.026, .024, .020], I["sil"], 8); p.tube([(-.16, .33, s_*.10), a+[0, 0, s_*.10]], .022, K, 7); p.tube([(-.52, .62, s_*.115), a+[.02, 0, s_*.115]], [.026, .032], I["sil"], 8)
        p.tube([(.44, .99, s_*.04), (.40, 1.03, s_*.18), (.33, 1.03, s_*.29)], .012, K, 7); p.tube([(.345, 1.03, s_*.24), (.29, 1.02, s_*.36)], .018, K, 8); p.tube([(.38, 1.05, s_*.20), (.40, 1.24, s_*.26)], .005, K, 4); p.box((.405, 1.27, s_*.275), (.008, .042, .062), K, .007); p.box((.03, .25, s_*.17), (.05, .012, .05), K, .008); p.box((-.26, .27, s_*.18), (.04, .010, .04), K, .008)
        p.lathe([(-.03, .001), (-.02, .026), (.02, .03), (.02, .001)], I["orange"], 10, axis=0, c=(.50, .92, s_*.13)); p.box((.03, .30, s_*.09), (.10, .008, .04), K)
    p.box((.47, .97, 0), (.075, .075, .115), B, .06); p.lathe([(-.02, .001), (.0, .07), (-.05, .078)], I["white"], 16, axis=0, c=(.555, .955, 0)); fender(p, b, R+.075, 25, 165, .055, B); fender(p, a, R+.085, 40, 175, .06, K)
    p.box((-.10, .30, 0), (.17, .10, .085), I["sil"], .04); p.lathe([(-.07, .001), (-.07, .085), (.07, .085), (.07, .001)], I["grey"], 14, axis=2, c=(-.07, .29, 0)); p.tube([(-.02, .25, .10), (-.25, .24, .14), (-.40, .27, .145)], .017, I["sil"], 7); p.tube([(-.38, .265, .145), (-.80, .36, .15)], [.036, .042], K, 10)
    p.box((-.30, .755, 0), (.30, .045, .115), K, .042); p.box((-.86, .60, 0), (.03, .035, .05), I["red"], .012); p.box((-.90, .47, 0), (.004, .06, .085), I["white"], .003); p.tube([(-.10, .20, -.12), (-.16, .02, -.26)], .010, K, 5)
    if box:
        for s_ in (-1, 1): p.tube([(-.45, .70, s_*.12), (-.62, .80, s_*.13), (-.98, .80, s_*.13)], .010, K, 5)
        p.box((-.76, 1.06, 0), (.225, .235, .235), I[box], .035); p.box((-.76, 1.27, 0), (.232, .022, .242), K, .012); p.box((-.993, 1.02, 0), (.004, .035, .16), I["paper"]); p.box((-.53, 1.10, 0), (.010, .05, .03), K, .006)
        p.box((.40, 1.10, .10), (.012, .075, .04), K, .008)   # 휴대전화
    return p
for i, (a, b) in enumerate((("teal", "teal"), ("white", "yellow"), ("red", "red"), ("dark", "black"))): put(f"moto{i}", moto(a, b))
put("moto_plain", moto("blue", None))

# ---------------------------------------------------------------- 작은 시설
p = Part(); p.lathe([(0, .085), (.02, .085), (.03, .058), (.82, .058), (.86, .050), (.885, .02), (.886, .001)], I["steel"], 14, axis=1); p.lathe([(.66, .0595), (.74, .0595)], I["yellow"], 14, axis=1); put("bollard", p)
p = Part(); p.lathe([(0, .21), (.05, .21), (.08, .175), (.55, .165), (.60, .175), (.66, .15), (.70, .08), (.705, .001)], I["granite"], 18, axis=1); put("bollard_g", p)
p = Part(); R_ = I["red"]; p.lathe([(0, .15), (.05, .15), (.06, .095), (.55, .095), (.57, .125), (.62, .125), (.70, .09), (.74, .035), (.78, .035), (.781, .001)], R_, 16, axis=1)
for s_ in (-1, 1): p.lathe([(0, .055), (.10, .055), (.11, .066), (.15, .066), (.151, .001)] if s_ > 0 else [(-.151, .001), (-.15, .066), (-.11, .066), (-.10, .055), (0, .055)], R_, 12, axis=0, c=(s_*.07, .44, 0))
p.lathe([(-.16, .001), (-.159, .075), (-.12, .075), (-.11, .06), (0, .06)], R_, 12, axis=2, c=(0, .40, -.05)); put("hydrant", p)
p = Part()   # 분리수거 휴지통 한 쌍
for x, m in ((-.27, "grey"), (.27, "char")): p.box((x, .46, 0), (.24, .44, .22), I[m], .03); p.box((x, .93, 0), (.25, .03, .23), I["black"], .02); p.box((x, .78, -.222), (.14, .05, .004), I["black"]); p.box((x, .55, -.222), (.10, .10, .003), I["paper"] if m == "grey" else I["blue"])
put("bins", p)
p = Part(); p.box((0, .06, 0), (.72, .06, .40), I["conc"], .01); p.box((0, .80, 0), (.66, .68, .34), I["cab"], .02); p.box((0, 1.51, 0), (.70, .035, .38), I["cab"], .015)   # 지상 변압기함
for x in (-.33, .33): p.box((x, .80, -.343), (.315, .62, .006), I["cab"], .004); p.box((x+.24*np.sign(-x), .85, -.352), (.012, .06, .008), I["steel"], .004); [p.box((x, .32+j*.035, -.351), (.20, .007, .003), I["dark"]) for j in range(5)]
p.box((-.33, 1.15, -.352), (.11, .09, .002), I["yellow"]); p.box((.33, 1.15, -.352), (.13, .05, .002), I["white"]); put("cabinet", p)
p = Part(); p.box((0, .70, 0), (.30, .70, .20), I["grey"], .02); p.box((0, 1.42, 0), (.32, .02, .22), I["grey"], .01); p.box((0, .70, -.203), (.27, .64, .004), I["grey"], .003); p.box((.2, .75, -.21), (.012, .05, .007), I["steel"], .003); p.box((0, 1.05, -.208), (.12, .06, .002), I["yellow"]); put("cabinet_s", p)
p = Part()   # 화강석 의자
for x in (-.62, .62): p.box((x, .19, 0), (.10, .19, .20), I["granite"], .012)
p.box((0, .42, 0), (.88, .045, .23), I["granite"], .018); put("bench_g", p)
p = Part()   # 나무 의자
for x in (-.68, .68): p.box((x, .21, 0), (.025, .21, .20), I["char"], .008); p.tube([(x, .42, .16), (x, .62, .22), (x, .84, .27)], .018, I["char"], 6)
for j in range(5): p.box((0, .435, -.18+j*.088), (.85, .018, .036), I["wood"], .008)
for j in range(3): p.box((0, .60+j*.10, .205+j*.026), (.85, .038, .013), I["wood"], .008)
put("bench_w", p)
rng = np.random.default_rng(4)
def planter(L, W):
    p = Part(); p.box((0, .21, 0), (L, .21, W), I["granite"], .02); p.box((0, .425, 0), (L-.07, .01, W-.07), I["soil"]); n = int(L*W*4*46)
    for i in range(n):
        x, z = rng.uniform(-L+.12, L-.12), rng.uniform(-W+.12, W-.12); h = rng.uniform(.10, .24); a = rng.uniform(0, 6.28); r = rng.uniform(.05, .09); f = ("fl_r", "fl_y", "fl_p", "fl_w")[int((np.sin(x*2.1)+1.0+rng.uniform(0, .6))*1.5) % 4]
        for k in range(3): t = a+k*2.09; q = np.array([x, .43, z]); d = np.array([np.cos(t), 0, np.sin(t)])*r; o = np.array([-np.sin(t), 0, np.cos(t)])*r*.5; T3 = [q, q+d+[0, h*.75, 0]-o, q+d+[0, h*.75, 0]+o]; p.tris([T3, T3[::-1]], I["leafg"], smooth=5)
        c = np.array([x, .43+h, z]); m = 6; ring = [c+[np.cos(t)*r*.62, .012*np.sin(3*t), np.sin(t)*r*.62] for t in np.linspace(0, 2*np.pi, m, endpoint=False)+a]; p.tris([[c+[0, .025, 0], ring[(j+1) % m], ring[j]] for j in range(m)], I[f], smooth=60)
    return p
put("planter", planter(1.5, .42)); put("planter_r", planter(.62, .62))
# 가로 판매대 / 구두 수선대 (서울시 표준: 짙은 회색 상자, 앞 차양)
p, g, l = Part(), Part(), Part(); p.box((0, .06, 0), (1.35, .06, .85), I["conc"], .01); p.box((0, 2.36, 0), (1.45, .07, .95), I["char"], .03)
for x in (-1.3, 1.3): p.box((x, 1.2, 0), (.03, 1.12, .80), I["brown"], .008)
p.box((0, 1.2, .79), (1.3, 1.12, .03), I["brown"], .008); p.box((0, .55, -.78), (1.3, .46, .03), I["brown"], .008); p.box((0, 1.03, -.70), (1.28, .02, .16), I["steel"], .006); p.box((0, 2.12, -.80), (1.32, .17, .03), I["char"], .008); p.grid(np.array([[(x, 2.02, -.82), (x, 1.86, -1.55)] for x in (-1.3, 1.3)]), I["tent"], flip=True); p.grid(np.array([[(x, 2.02, -.82), (x, 1.86, -1.55)] for x in (-1.3, 1.3)]), I["tent"])
for r_ in range(3):
    for k in range(11): m = ("fl_r", "fl_y", "blue", "green", "fl_w", "orange", "paper")[rng.integers(7)]; p.box((-1.15+k*.23, 1.15+r_*.26, .62), (.095, .10, .05), I[m], .012)
    p.box((0, 1.035+r_*.26, .64), (1.25, .01, .12), I["steel"])
for k in range(12): m = ("fl_r", "fl_y", "cream", "green", "blue", "orange")[rng.integers(6)]; p.box((-1.15+k*.21, 1.09, -.66), (.085, .035, .10), I[m], .01)
face(l, (0, 2.27, -.1), (1.0, 0, 0), (0, 0, .06), I["warm"]); put("kiosk", p, None, l)
# 길거리 음식 수레 (주황 천막)
p, g, l = Part(), Part(), Part()
for x in (-1.15, 1.15):
    for z in (-.7, .7): p.tube([(x, 0, z), (x, 2.25, z)], .02, I["steel"], 6)
G = np.array([[(x, 2.62-.42*abs(z/.95)**1.5, z) for z in np.linspace(-.98, .98, 9)] for x in np.linspace(-1.32, 1.32, 5)]); p.grid(G, I["red"]); p.grid(G, I["orange"], flip=True)
for s_ in (-1, 1): G = np.array([[(x, 2.20-y, s_*.98) for y in (0, .24)] for x in np.linspace(-1.32, 1.32, 9)]); p.grid(G, I["red"]); p.grid(G, I["red"], flip=True)
p.box((0, .52, 0), (1.12, .42, .55), I["steel"], .02); p.box((0, .96, 0), (1.18, .02, .62), I["sil"], .01); p.box((0, .5, -.553), (1.0, .30, .004), I["red"])
for x in (-.85, .85): p.lathe([(-.04, .001), (-.04, .13), (.04, .13), (.04, .001)], I["rub"], 14, axis=2, c=(x, .13, .5))
for k in range(5): p.box((-.9+k*.42, 1.02, -.15), (.17, .045, .26), I["steel"], .01); p.box((-.9+k*.42, 1.055, -.15), (.15, .02, .24), I[("fl_r", "orange", "wood", "fl_y", "cream")[k]], .015)
face(l, (0, 2.3, 0), (.7, 0, 0), (0, 0, .03), I["warm"]); put("stall", p, None, l)
# 횡단보도 그늘막 (겨울엔 접혀 있다)
p = Part(); p.lathe([(0, .24), (.06, .24), (.08, .055), (3.05, .05), (3.35, .02), (3.36, .001)], I["char"], 12, axis=1); G = []
for i in range(5):
    r = (.10, 1.2, 2.1, 2.1, 2.08)[i]; y = (3.32, 2.95, 2.62, 2.52, 2.44)[i]; G.append([(np.cos(t)*r, y, np.sin(t)*r) for t in np.linspace(0, 2*np.pi, 9)])
G = np.array(G); p.grid(G, I["tent"], smooth=20); p.grid(G, I["tent"], flip=True, smooth=20)
for t in np.linspace(0, 2*np.pi, 9)[:-1]: p.tube([(np.cos(t)*.05, 2.35, np.sin(t)*.05), (np.cos(t)*1.2, 2.88, np.sin(t)*1.2)], .012, I["char"], 5)
put("shade_o", p); p = Part(); p.lathe([(0, .24), (.06, .24), (.08, .055), (1.1, .05)], I["char"], 12, axis=1); p.lathe([(1.05, .09), (1.2, .16), (2.2, .19), (3.0, .13), (3.3, .05), (3.36, .001)], I["tent"], 12, axis=1, smooth=20); p.lathe([(2.0, .196), (2.06, .196)], I["yellow"], 12, axis=1); put("shade_c", p)
# 보행자 난간 2 m, 중앙 분리 시선유도봉
p = Part()
for x in (-1.0, 1.0): p.box((x, .55, 0), (.03, .55, .03), I["char"], .006)
for y in (.22, .98): p.box((0, y, 0), (.97, .02, .018), I["char"], .005)
for k in range(13): p.box((-.86+k*.143, .60, 0), (.008, .37, .008), I["char"])
put("fence", p)
p = Part(); p.lathe([(0, .11), (.03, .11), (.05, .042), (.74, .040), (.75, .001)], I["orange"], 12, axis=1)
for y in (.38, .55): p.lathe([(y, .0435), (y+.09, .0435)], I["white"], 12, axis=1)
put("post", p)
p = Part(); p.box((0, .03, 0), (.18, .03, .18), I["rub"], .012); p.lathe([(.05, .135), (.30, .085), (.70, .022), (.701, .001)], I["orange"], 16, axis=1); p.lathe([(.33, .0805), (.48, .054)], I["white"], 16, axis=1); put("cone", p)
# 안전 표지와 CCTV 기둥, 태양광 없는 주차 안내
p = Part(); p.lathe([(0, .10), (.03, .10), (.05, .045), (4.6, .04)], I["char"], 9, axis=1); p.tube([(0, 4.4, 0), (0, 4.55, -.7)], .025, I["char"], 6); p.lathe([(-.09, .001), (-.09, .07), (0, .075), (.05, .05), (.09, .02), (.091, .001)], I["white"], 14, axis=1, c=(0, 4.36, -.72)); p.box((0, 2.9, -.10), (.16, .22, .09), I["cab"], .02); p.box((0, 3.45, -.05), (.24, .09, .012), I["blue"], .004); put("cctv", p)
# 공중전화 부스
p, g, l = Part(), Part(), Part()
for x in (-.45, .45):
    for z in (-.45, .45): p.box((x, 1.12, z), (.03, 1.12, .03), I["char"], .006)
p.box((0, 2.30, 0), (.52, .09, .52), I["char"], .03); p.box((0, .05, 0), (.48, .05, .48), I["conc"], .01); p.box((0, 1.25, .36), (.20, .28, .08), I["sil"], .02); p.box((-.13, 1.28, .26), (.03, .11, .03), I["black"], .014); p.box((0, .92, .33), (.30, .015, .12), I["steel"], .005); p.box((0, 2.30, -.525), (.40, .06, .004), I["blue"])
for x, f in ((-.45, 0), (.45, 1)): q = [(x, .12, -.42), (x, .12, .42), (x, 2.2, .42), (x, 2.2, -.42)]; quad(g, *q, I["white"]); quad(g, *q[::-1], I["white"])
q = [(-.42, .12, .45), (.42, .12, .45), (.42, 2.2, .45), (-.42, 2.2, .45)]; quad(g, *q, I["white"]); quad(g, *q[::-1], I["white"]); face(l, (0, 2.2, 0), (.2, 0, 0), (0, 0, .2), I["cool"]); put("phone", p, g, l)
# 전봇대: 콘크리트 기둥, 발판 볼트, 완금, 애자, 변압기, 통신함
def pole(tr):
    p = Part(); p.lathe([(-.4, .175), (4, .155), (10.6, .115), (10.62, .001)], I["conc"], 12, axis=1)
    for y in np.arange(2.2, 9.6, .45): s_ = 1 if int(round(y/.45)) % 2 else -1; p.tube([(s_*.12, y, 0), (s_*.27, y, 0)], .009, I["grey"], 4)
    for y, w in ((10.1, .95), (9.35, .78)):
        p.box((0, y, -.13), (w, .045, .04), I["grey"], .006)
        for x in (-w+.08, 0, w-.08) if y > 10 else (-w+.08, w-.08): p.lathe([(.04, .018), (.07, .045), (.10, .03), (.13, .05), (.16, .03), (.20, .035), (.22, .001)], I["cream"], 8, axis=1, c=(x, y, -.13))
        p.tube([(w*.6, y-.03, -.12), (0, y-.5, -.09)], .014, I["grey"], 4); p.tube([(-w*.6, y-.03, -.12), (0, y-.5, -.09)], .014, I["grey"], 4)
    if tr:
        for x in (-.42, .42): p.lathe([(0, .001), (.01, .20), (.10, .23), (.75, .23), (.82, .19), (.86, .08), (.95, .05), (1.0, .001)], I["cab"], 14, axis=1, c=(x, 7.5, -.10)); p.box((x, 7.95, -.33), (.09, .05, .004), I["yellow"])
        p.box((0, 7.5, -.10), (.55, .04, .05), I["grey"], .006)
    p.box((.02, 5.35, -.24), (.17, .24, .09), I["grey"], .02); p.box((-.05, 6.3, -.20), (.30, .07, .06), I["black"], .02); p.box((0, 1.75, -.166), (.10, .14, .004), I["yellow"]); p.box((0, 2.15, -.163), (.07, .10, .004), I["paper"])
    for k in range(7): p.box((np.sin(k*1.9)*.10, 1.25+.10*(k % 3), -np.cos(k*1.9*.0)*.168), (.045, .035, .002), I[("paper", "fl_y", "fl_r", "blue")[k % 4]])
    p.lathe([(.35, .176), (1.05, .173)], I["yellow"], 12, axis=1); [p.lathe([(y, .1775), (y+.11, .177)], I["black"], 12, axis=1) for y in (.42, .66, .90)]
    return p
put("pole", pole(False)); put("pole_t", pole(True))

# 동상 (14b_statues.py가 빚은 것)과 화강석 좌대
A = np.load(OUTD+"statues.npz")
def statue(n, rgb, metal, p):
    base = len(T)
    for k in range(8): f = .30+.70*k/7; T.append([c*f for c in rgb]+[metal])
    v, i = p.bake(); q = A[n+"_p"]; y = {"yi": 11.45, "sejong": 4.30}[n]; w = np.zeros((len(q), v.shape[1]), np.float32); w[:, :3] = q+[0, y, 0 if n == "yi" else -.2]; w[:, 3:6] = A[n+"_n"]; w[:, 8] = base+A[n+"_c"]
    out[n] = (np.concatenate([v, w]), np.concatenate([np.asarray(i), A[n+"_i"]+len(v)]))
def frus(p, y0, y1, a, b, m, dz=0.0):   # 위로 좁아지는 돌 덩어리. a, b: 아래와 위의 (반폭, 반깊이)
    q = lambda h, y: [(-h[0], y, -h[1]+dz), (h[0], y, -h[1]+dz), (h[0], y, h[1]+dz), (-h[0], y, h[1]+dz)]; A_, B_ = q(a, y0), q(b, y1)
    for i in range(4): j = (i+1) % 4; quad(p, A_[i], B_[i], B_[j], A_[j], m)
    quad(p, B_[0], B_[3], B_[2], B_[1], m)
col("gran1", .315, .308, .292); col("gran2", .22, .216, .207); col("joint", .13, .127, .12); col("yi1", .245, .240, .228); col("yi2", .185, .180, .172); col("verd", .10, .115, .095, .5); I.update(C)
p = Part()
for k in range(3): p.box((0, .09+.18*k, .6), (6.2-.45*k, .09, 6.8-.45*k), I["gran2" if k % 2 else "gran1"], .01)
frus(p, .54, 11.1, (1.80, 2.0), (1.52, 1.70), I["yi1"]); p.box((0, 11.14, 0), (1.62, .06, 1.80), I["yi2"], .02)
for k in range(1, 7): y = .54+k*1.5; f = (y-.54)/10.56; p.box((0, y, 0), (1.802-.28*f, .012, 2.002-.30*f), I["joint"])
frus(p, .54, 3.3, (1.85, 1.5), (1.66, 1.15), I["yi1"], 2.8); p.box((0, 3.34, 2.8), (1.74, .06, 1.25), I["yi2"], .02)
# 거북선: 둥근 등과 용머리, 노
hull = [[(x*np.cos(a), 3.72+.42*np.sin(a)*(.8+.2*np.cos(x*2)), 3.0+.0*x+np.sin(a)*0+ .55*np.cos(a)*np.sqrt(max(0, 1-(x/1.45)**2))) for a in np.linspace(0, np.pi, 11)] for x in np.linspace(-1.44, 1.44, 17)]
hull = np.array(hull); hull[..., 0] = np.linspace(-1.44, 1.44, 17)[:, None]; p.grid(hull, I["verd"], flip=False, smooth=60); p.grid(hull, I["verd"], flip=True, smooth=60)
low = hull.copy(); low[..., 1] = 3.72-(low[..., 1]-3.72)*.7; p.grid(low, I["verd"], smooth=60); p.grid(low, I["verd"], flip=True, smooth=60); p.box((0, 3.72, 3.0), (1.42, .03, .50), I["verd"], .01)
p.tube([(-1.35, 3.80, 3.0), (-1.62, 3.98, 3.0), (-1.72, 4.12, 3.0), (-1.95, 4.10, 3.0)], [.10, .08, .10, .05], I["verd"], 8)
for k in range(8):
    for s_ in (-1, 1): p.tube([(-1.0+k*.28, 3.66, 3.0+s_*.42), (-1.0+k*.28, 3.45, 3.0+s_*.80)], .018, I["verd"], 4)
for s_ in (-1, 1): p.lathe([(-.62, .001), (-.62, .46), (-.3, .56), (.3, .56), (.62, .46), (.62, .001)], I["verd"], 20, axis=0, c=(s_*3.4, 1.12, 3.4)); p.box((s_*3.4, .62, 3.4), (.55, .10, .40), I["gran2"], .02)
for s_ in (-1, 1):
    for k in range(9): p.box((s_*4.95, .54+.45, -4.6+k*1.3), (.03, .45, .03), I["char"], .006)
    p.box((s_*4.95, 1.42, .6), (.03, .025, 5.2), I["char"], .008)
statue("yi", (.115, .11, .085), .62, p)
p = Part(); frus(p, 0, 3.15, (6.1, 5.9), (5.35, 5.15), I["gran1"]); p.box((0, 3.68, -.2), (3.35, .54, 3.0), I["gran2"], .02); p.box((0, 3.18, 0), (5.42, .05, 5.22), I["gran2"], .02)
for k in (1.05, 2.1): f = k/3.15; p.box((0, k, 0), (6.102-.75*f, .010, 5.902-.75*f), I["joint"])
for x in np.arange(-4.4, 4.5, 1.1): quad(p, (x-.01, .02, 5.91), (x+.01, .02, 5.91), (x*.88+.01, 3.12, 5.17), (x*.88-.01, 3.12, 5.17), I["joint"])
# 혼천의와 측우기, 해시계 받침
for r, ax in ((.62, 0), (.60, 1), (.58, 2)): p.tube([(4.3+r*(np.cos(a) if ax else 0), 1.25+r*np.sin(a)*(1 if ax != 1 else .35), 9.2+r*(np.cos(a) if not ax else (np.sin(a)*.94 if ax == 1 else 0))) for a in np.linspace(0, 2*np.pi, 33)], .030, I["verd"], 6)
p.lathe([(0, .55), (.10, .55), (.14, .16), (.5, .10), (.62, .20), (.66, .001)], I["verd"], 16, axis=1, c=(4.3, 0, 9.2)); p.box((-4.3, .45, 9.2), (.34, .45, .34), I["gran1"], .03); p.lathe([(.90, .14), (1.30, .14), (1.30, .115), (1.0, .11)], I["verd"], 18, axis=1, c=(-4.3, 0, 9.2))
statue("sejong", (.170, .118, .072), .55, p)
M = Part(); head_ = {"colors": T, "parts": {}}; blob = b""
for k, (v, i) in out.items():
    head_["parts"][k] = [len(blob), len(v), len(i)]; blob += v[:, :6].astype("<f4").tobytes()+v[:, 8].astype("u1").tobytes()+b"\0"*((-len(v)) % 4)+i.astype("<u4").tobytes(); print(f"{k:14s} 꼭짓점 {len(v):6d} 삼각형 {len(i)//3:6d} 크기 {np.ptp(v[:, :3], 0).round(2)}")
h = json.dumps(head_).encode(); h += b" "*((-len(h)-4) % 4); open(OUT, "wb").write(struct.pack("<I", len(h))+h+blob)
