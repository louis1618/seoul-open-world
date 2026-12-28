"""지하철 출입구 다섯 모양과 역 이름 기둥. 치수는 지도의 지붕 크기(종각 11.7×3.9 m)와 실제 사진(tools/exits.py)에 맞췄다.
+x로 내려가는 계단, 입구는 x=-3.2, 바닥 y=0. 글자는 street.rs가 붙인다."""
import numpy as np
from meshkit import Part
L, W = 3.2, 1.45
def build(I, quad, face):
    out = {}
    D_ = 19*.165; e = Part(); quad(e, (L+4, -D_, W), (L+4, -D_+2.5, W), (L+4, -D_+2.5, -W), (L+4, -D_, -W), I["tile_w"]); out["exit_end"] = (e, Part(), Part())   # 역 안으로 이어지지 않는 출구의 막다른 벽
    def stairs(p, l, tile, step=I["granite"]):
        n = 19; rise = .165; run = 2*L/n; D = n*rise
        for i in range(n):
            x0, y = -L+i*run, -i*rise; quad(p, (x0, y, W), (x0+run, y, W), (x0+run, y, -W), (x0, y, -W), step); quad(p, (x0+run, y, W), (x0+run, y-rise, W), (x0+run, y-rise, -W), (x0+run, y, -W), I["conc"]); p.box((x0+run-.03, y+.003, 0), (.022, .003, W-.05), I["tact"] if i == 0 else I["dark"])
        for s in (-1, 1):
            a = [(-L, 0, s*W), (L, 0, s*W), (L, -D-2.4, s*W), (-L, -D-2.4, s*W)]; quad(p, *(a[::-1] if s < 0 else a), tile)
            for h in (.92, .68): p.tube([(-L-.30, h-.06, s*(W-.09)), (-L-.18, h, s*(W-.09)), (-L+.1, h, s*(W-.09)), (L, h-D+.1, s*(W-.09))], .021, I["steel"], 8)
            for i in range(0, n, 4): x = -L+i*run+.1; p.tube([(x, -i*rise, s*(W-.09)), (x, .92-i*rise, s*(W-.09))], .015, I["steel"], 6)
        quad(p, (L, 0, W), (L, 0, -W), (L, -D+2.5, -W), (L, -D+2.5, W), tile); quad(p, (L, -D, W), (L+4, -D, W), (L+4, -D, -W), (L, -D, -W), step); quad(p, (L, -D+2.5, -W), (L+4, -D+2.5, -W), (L+4, -D+2.5, W), (L, -D+2.5, W), I["white"])
        for s in (-1, 1): a = [(L, -D+2.5, s*W), (L+4, -D+2.5, s*W), (L+4, -D, s*W), (L, -D, s*W)]; quad(p, *(a[::-1] if s < 0 else a), tile)
        for x in (L+.8, L+2.2): face(l, (x, -D+2.48, 0), (0, 0, W*.7), (.09, 0, 0), I["cool"])
        p.box((L-.03, -D+2.5+.42, 0), (.03, .20, W*.92), I["char"], .01)   # 계단 끝에 걸린 역 이름 띠
        # 점자블록과 낮은 턱
        p.box((-L-.32, .014, 0), (.15, .014, W-.12), I["tact"]); p.box((-L-.62, .009, 0), (.44, .009, W+.30), I["granite"])
    def pane(g, a, b, y0, y1, z, y1b=None):
        """옆 유리 한 장 (x a~b, 위쪽 높이 y1→y1b)"""
        e = y1 if y1b is None else y1b
        for o in (.006, -.006): q = [(a, y0, z+o), (b, y0, z+o), (b, e, z+o), (a, y1, z+o)]; quad(g, *(q if o > 0 else q[::-1]), I["white"])
    def cross(g, x, z0, z1, y0, y1):
        for o in (.006, -.006): q = [(x+o, y0, z0), (x+o, y0, z1), (x+o, y1, z1), (x+o, y1, z0)]; quad(g, *(q[::-1] if o > 0 else q), I["white"])
    def info(p, x, z):   # 편의시설 안내판이 붙는 회청색 판
        p.box((x, .98, z), (.012, .30, .20), I["slate"], .004)
    # ---------------- G: 화강석 기둥과 유리 벽, 납작한 지붕 (종각 7~10, 신촌, 서초, 시청 1)
    for tn in ("w", "b", "y"):
        p, g, l = Part(), Part(), Part(); stairs(p, l, I["tile_"+tn]); x0, x1, r0, r1, hz = -3.55, 6.95, -4.55, 7.15, 1.80; H = 3.08
        for s in (-1, 1):
            p.box(((x0+x1)/2, .24, s*hz), ((x1-x0)/2, .24, .14), I["gpan"]); p.box(((x0+x1)/2+.1, .50, s*hz), ((x1-x0)/2, .025, .17), I["granite"])
            p.box((x0, H/2, s*1.725), (.225, H/2, .225), I["gpost"]); p.box((x0, .40, s*1.725), (.250, .40, .250), I["gpan"]); p.box((x1-.12, H/2, s*1.76), (.13, H/2, .17), I["gpost"])
            X = np.linspace(x0+.225, x1-.25, 8)
            for a, b in zip(X[:-1], X[1:]): pane(g, a+.022, b-.022, .56, H-.09, s*hz)
            for x in X: p.box((x, (H+.52)/2, s*hz), (.018, (H-.52)/2, .035), I["steel"])
            for y in (.545, H-.05): p.box(((x0+x1)/2, y, s*hz), ((x1-x0)/2, .022, .030), I["steel"])
            p.box((x0+3.1, 1.52, s*(hz+.02)), (.42, .55, .012), I["paper"], .004) if s > 0 else None   # 유리에 붙은 안내도
        p.box((x1, .24, 0), (.14, .24, hz), I["gpan"]); p.box((x1, .50, 0), (.17, .025, hz+.05), I["granite"]); Z = np.linspace(-hz+.12, hz-.12, 4)
        for a, b in zip(Z[:-1], Z[1:]): cross(g, x1, a+.02, b-.02, .56, H-.09)
        for z in Z: p.box((x1, (H+.52)/2, z), (.03, (H-.52)/2, .018), I["steel"])
        c = (r0+r1)/2; h = (r1-r0)/2; p.box((c, H+.21, 0), (h, .21, 1.97), I["alum"]); p.box((c, H-.012, 0), (h-.10, .012, 1.87), I["ceil2"]); p.box((c, H+.425, 0), (h-.06, .012, 1.91), I["char"])
        p.box((r0-.008, H+.21, 0), (.012, .155, 1.86), I["band"]); p.box((c-3.2, H+.21, 1.976), (2.3, .155, .012), I["band"]); p.box((c-3.2, H+.21, -1.976), (2.3, .155, .012), I["band"])
        for k in range(9):
            for s in (-1, 1): x = r0+.75+k*1.27; face(l, (x, H-.034, s*1.05), (.30, 0, 0), (0, 0, .055), I["cool"]); p.box((x, H-.024, s*1.05), (.33, .006, .085), I["alum"])
        p.box((x0-.35, 2.74, 0), (.045, .22, .22), I["black"], .012); p.box((x0-.35, 3.0, 0), (.02, .06, .02), I["char"]); info(p, x0-.24, 1.725); p.box((x1-1.4, .24, hz+.30), (.42, .24, .15), I["gpan"])
        out["exit_G"+tn] = (p, g, l)
    # ---------------- C: 알루미늄 판 지붕과 강철 기둥 (1~4호선)
    def slab(p, x0, x1, hz, r, y0, y1, m, top, bot):
        c = []; n = 6
        for cx, cz, a in ((x1-r, hz-r, 0), (x0+r, hz-r, 90), (x0+r, -hz+r, 180), (x1-r, -hz+r, 270)): c += [(cx+r*np.cos(np.radians(a+t)), cz+r*np.sin(np.radians(a+t))) for t in np.linspace(0, 90, n)]
        c = np.array(c+[c[0]]); mid = np.array([(x0+x1)/2, 0]); A = [np.c_[c[:, 0], np.full(len(c), y), c[:, 1]] for y in (y0, y0+(y1-y0)*.12, y1-(y1-y0)*.12, y1)]
        k = lambda q, f: np.c_[mid[0]+(q[:, 0]-mid[0])*f, q[:, 1], q[:, 2]*f]; A[0] = k(A[0], .985); A[3] = k(A[3], .985); p.grid(np.array(A), m, flip=False, smooth=30)
        for y, f, mm in ((y1, 1, top), (y0, 0, bot)):
            q = k(np.c_[c[:, 0], np.full(len(c), y), c[:, 1]], .985); o = np.array([mid[0], y, 0]); p.tris([[o, q[i+1], q[i]] if f else [o, q[i], q[i+1]] for i in range(len(q)-1)], mm, smooth=10)
    for tn in ("w", "y", "b", "k"):
        p, g, l = Part(), Part(), Part(); stairs(p, l, I["tile_"+tn]); H = 2.92; hz = 1.66
        for s in (-1, 1): p.box((.05, .46, s*hz), (3.45, .46, .12), I["gblk"]); p.box((.05, .935, s*hz), (3.50, .022, .15), I["granite"]); p.box((-3.28, .54, s*hz), (.20, .54, .20), I["granite"], .02)
        p.box((3.42, .46, 0), (.12, .46, hz+.1), I["gblk"]); p.box((3.42, .935, 0), (.15, .022, hz+.13), I["granite"])
        for x in (-2.95, .20, 3.25):
            for s in (-1, 1):
                for d in (-.11, .11): p.lathe([(.95, .075), (.98, .055), (H-.06, .055), (H, .085)], I["steel"], 14, axis=1, c=(x+d, 0, s*hz))
                p.box((x, 1.02, s*hz), (.22, .04, .10), I["steel"], .01); p.lathe([(H-.42, .001), (H-.42, .07), (H-.18, .07), (H-.18, .001)], I["char"], 12, axis=1, c=(x+.0, 0, s*(hz-.18)))
        slab(p, -4.55, 4.25, 2.10, .42, H, H+.40, I["alum"], I["char"], I["ceil"])
        for y in (.13, .27): p.box((-.15, H+y, 0), (4.408, .006, 2.108), I["dark"]) if False else None
        p.box((-4.555, H+.20, 0), (.012, .15, 1.45), I["band"]); [p.box((-2.6, H+.20, s*2.105), (1.35, .15, .012), I["band"]) for s in (-1, 1)]
        for k in range(5):
            for s in (-1, 1): x = -3.9+k*1.85; face(l, (x, H-.006, s*.85), (.07, 0, 0), (0, 0, .07), I["cool"]); p.lathe([(H-.012, .10), (H-.012, .075), (H+.01, .075)], I["steel"], 12, axis=1, c=(x, 0, s*.85))
        info(p, -3.49, hz); out["exit_C"+tn] = (p, g, l)
    # ---------------- V: 둥근 유리 지붕
    for tn in ("w", "b", "y", "t"):
        p, g, l = Part(), Part(), Part(); stairs(p, l, I["tile_w" if tn == "t" else "tile_"+tn]); hz = 1.62; m = I["steel"]; y0 = 1.9; R = hz
        for s in (-1, 1): p.box((.05, .46, s*hz), (3.45, .46, .13), I["gblk"]); p.box((.05, .935, s*hz), (3.50, .022, .16), I["granite"]); p.box((-3.30, .56, s*hz), (.20, .56, .20), I["granite"], .02)
        p.box((3.42, .46, 0), (.13, .46, hz+.1), I["gblk"]); th = np.linspace(0, np.pi, 17); Y = lambda t: y0+R*.86*np.sin(t); Z = lambda t: -R*np.cos(t)
        for k, x in enumerate([-3.45, -3.22, -2.0, -.8, .4, 1.6, 2.8, 3.40]): p.tube([(x, .95, -hz)]+[(x, Y(t), Z(t)) for t in th]+[(x, .95, hz)], .055 if k < 2 else .036, m, 8)
        for t in (0, .55, 1.05, np.pi/2, np.pi-1.05, np.pi-.55, np.pi): p.tube([(-3.45, Y(t), Z(t)), (3.4, Y(t), Z(t))], .022, m, 6)
        for s in (-1, 1): p.tube([(-3.45, 1.35, s*hz), (3.4, 1.35, s*hz)], .020, m, 6); pane(g, -3.40, 3.4, 1.0, y0, s*hz)
        G = np.array([[(x, Y(t)+.03*np.sin(t), Z(t)*1.02) for t in th] for x in (-3.42, 0, 3.4)]); g.grid(G, I["white"]); g.grid(G, I["white"], flip=True); G = np.array([[(3.40, y0+(Y(t)-y0)*k, Z(t)*k) for t in th] for k in (0.0, 1.0)]); g.grid(G, I["white"]); g.grid(G, I["white"], flip=True)
        p.box((-3.55, y0+R*.86-.02, 0), (.07, .19, .72), I["black"], .02); info(p, -3.51, hz); out["exit_V"+tn] = (p, g, l)
    # ---------------- F: 계단을 따라 뒤로 낮아지는 유리 틀 (에스컬레이터 출입구)
    for tn in ("w", "b", "y", "t"):
        p, g, l = Part(), Part(), Part(); stairs(p, l, I["tile_w" if tn == "t" else "tile_"+tn]); hz = 1.66; m = I["sil2" if tn == "t" else "char"]; H = 3.05; ye = 1.25; xb = 3.45; roof = lambda x: H if x < -1.7 else H+(ye-H)*(x+1.7)/(xb+1.7)
        for s in (-1, 1):
            p.box((.05, .14, s*hz), (3.5, .14, .13), I["gpan"]); p.box((-3.45, H/2, s*hz), (.085, H/2, .085), m)
            P = [(-3.55, H, s*hz), (-1.7, H, s*hz), (xb, ye, s*hz)]
            for a, b in zip(P[:-1], P[1:]): a, b = np.array(a), np.array(b); c = (a+b)/2; d = b-a; n = np.linalg.norm(d); t = np.arctan2(d[1], d[0]); M = np.array([[np.cos(t), -np.sin(t), 0], [np.sin(t), np.cos(t), 0], [0, 0, 1]]); p.box(c, (n/2+.04, .075, .065), m, 0, M)
            X = np.linspace(-3.45, xb, 7)
            for x in X[1:]: p.box((x, (roof(x)+.28)/2, s*hz), (.032, (roof(x)-.28)/2, .045), m)
            for a, b in zip(X[:-1], X[1:]):
                if a < -1.7 < b: pane(g, a, -1.7, .30, roof(a), s*hz); pane(g, -1.7, b, .30, H, s*hz, roof(b))
                else: pane(g, a, b, .30, roof(a), s*hz, roof(b))
            p.box((0, 1.1, s*hz), (3.4, .018, .025), m); p.box((-3.42, .56, s*(hz+.36)), (.17, .56, .17), I["granite"], .03)
        for x in np.r_[-3.45, -2.6, -1.7, np.linspace(-1.7, xb, 6)[1:]]: p.box((x, roof(x), 0), (.045, .055, hz), m)
        for a, b in (((-3.45, H), (-1.7, H)), ((-1.7, H), (xb, ye))):
            for o, fl in ((.05, 0), (.045, 1)): q = [(a[0], a[1]+o, hz), (b[0], b[1]+o, hz), (b[0], b[1]+o, -hz), (a[0], a[1]+o, -hz)]; quad(g, *(q[::-1] if fl else q), I["white"])
        cross(g, xb, -hz, hz, .3, ye); p.box((-2.62, H-.30, 0), (.035, .17, 1.25), I["band"], .008); [face(l, (x, roof(x)-.075, 0), (.03, 0, 0), (0, 0, .62), I["cool"]) for x in (-2.95, -1.75, .3)]
        info(p, -3.60, hz+.36); out["exit_F"+tn] = (p, g, l)
    # ---------------- O: 지붕 없이 돌기둥과 검은 무늬 난간 (5~8호선)
    for tn in ("w", "y", "b", "k", "t"):
        p, l, o = Part(), Part(), Part(); stairs(p, l, I["tile_"+tn if tn != "t" else "tile_w"]); hz = 1.62; m = I["black"]
        for s in (-1, 1): p.box((.05, .20, s*hz), (3.35, .20, .13), I["gblk"]); p.box((.05, .415, s*hz), (3.40, .018, .16), I["granite"]); p.box((-3.42, .60, s*(hz+.02)), (.17, .60, .22), I["granite"], .06)
        p.box((3.40, .20, 0), (.13, .20, hz+.1), I["gblk"]); p.box((3.40, .415, 0), (.16, .018, hz+.13), I["granite"])
        def rail(a, b):
            a, b = np.array(a, float), np.array(b, float); d = (b-a); n = np.linalg.norm(d); d /= n; k = round(n/.23); q = np.array([-d[2], 0, d[0]])
            for y in (.50, 1.02, 1.12): c = (a+b)/2; o.box((c[0], y, c[2]), (abs(d[0])*n/2+.018, .016, abs(d[2])*n/2+.018), m)
            for i in range(k):
                c = a+d*(n*(i+.5)/k)+[0, .76, 0]; r = [c+d*(np.cos(t)*.105)+np.array([0, np.sin(t)*.235, 0]) for t in np.linspace(0, 2*np.pi, 11)]; o.tube(r, .010, m, 3); c2 = a+d*(n*i/k)+[0, .76, 0]; o.tube([c2-[0, .24, 0], c2+[0, .24, 0]], .009, m, 3)
            for i in range(0, k+1, 7): c = a+d*(n*i/k); o.box((c[0], .77, c[2]), (.028, .36, .028), m)
        rail((-3.2, 0, hz), (3.40, 0, hz)); rail((-3.2, 0, -hz), (3.40, 0, -hz)); rail((3.40, 0, -hz), (3.40, 0, hz)); info(p, -3.60, hz+.02); out["exit_O"+tn] = (p, None, l, o)
    # ---------------- 역 이름 기둥: 청록 판(기둥 위 상자)과 짙은 사각 기둥
    p, l = Part(), Part(); p.lathe([(0, .15), (.025, .15), (.04, .062), (2.1, .062)], I["char"], 14, axis=1); p.box((0, 3.05, 0), (.095, 1.05, .235), I["teal"], .035); p.box((0, 3.90, 0), (.097, .20, .237), I["yellow"], .035); p.box((0, 4.11, 0), (.10, .012, .24), I["sil"]); p.box((0, 1.99, 0), (.10, .012, .24), I["sil"]); out["exit_sign"] = (p, None, None)
    p, l = Part(), Part(); p.box((0, 1.45, 0), (.18, 1.45, .18), I["slate2"], .02); p.box((0, 3.18, 0), (.185, .27, .185), I["slate2"], .02); p.box((0, 3.37, 0), (.188, .09, .188), I["yellow"], .01); p.box((0, 2.905, 0), (.16, .012, .16), I["black"]); p.box((0, .04, 0), (.20, .04, .20), I["char"]); out["exit_mast"] = (p, None, None)
    return out
