"""광화문광장과 큰길의 꽃과 나무 화분, 나무로 지은 매점, 가로등 배너 틀 (15_street.py가 부른다)
기준 사진: 이순신 장군 동상 앞 (참고 사진 목록의 광화문 s45). 자홍색 큰 화분의 원뿔 주목, 부직포를 두른 나무 화단, 배 모양의 검은 화분, 분홍 배롱나무."""
import numpy as np
from meshkit import Part
rng = np.random.default_rng(45)
def colors(col):
    for n, c in dict(lf0=(.020, .044, .014), lf1=(.042, .092, .022), lf2=(.074, .148, .032), lf3=(.105, .180, .034), lfp=(.060, .018, .040), my1=(.62, .085, .20), my2=(.74, .20, .34), my3=(.50, .045, .13),
                     mg=(.60, .012, .150), or_=(.80, .16, .012), re_=(.62, .018, .016), ye_=(.86, .52, .020), wh_=(.78, .76, .72), pu_=(.24, .050, .42), pk_=(.76, .10, .32)).items():
        col(n, *c, 0.0, 12 if n != "mg" else 0)
    col("pot_k", .020, .021, .023, .15); col("burlap", .135, .078, .046); col("cedar", .335, .150, .058, 0, 13); col("cedar_r", .270, .098, .046, 0, 13); col("cedar_d", .060, .034, .020, 0, 13); col("shut", .020, .016, .014, .3)
def tufts(p, P, N, r, mats, I, up=.5, w=.42, two=False):
    """잎 다발: 자리 P에서 N 쪽으로 뻗는 뾰족한 세모 두 장씩"""
    P, N = np.asarray(P, float), np.asarray(N, float); n = len(P); r = np.broadcast_to(r, (n,)); D = N+rng.normal(0, .45, (n, 3)); D[:, 1] += up; D /= np.linalg.norm(D, axis=1, keepdims=True)
    A = np.cross(D, rng.normal(0, 1, (n, 3))); A /= np.linalg.norm(A, axis=1, keepdims=True)+1e-9; B = np.cross(D, A); M = rng.choice([I[m] for m in mats], n)
    for S in (A, B):
        T = np.stack([P-S*r[:, None]*w, P+S*r[:, None]*w, P+D*r[:, None]], 1)
        for m in np.unique(M): k = M == m; p.tris(T[k], m, smooth=5); p.tris(T[k][:, ::-1], m, smooth=5)
def blossoms(p, P, r, mats, I):
    """꽃송이: 위를 보는 작은 여섯모"""
    n = len(P); a = np.linspace(0, 2*np.pi, 7)[:-1]; M = rng.choice([I[m] for m in mats], n)
    for m in np.unique(M):
        k = np.nonzero(M == m)[0]; c = np.asarray(P)[k]; R = (r*rng.uniform(.75, 1.25, len(k)))[:, None]; t = rng.normal(0, .35, (len(k), 2))
        ring = np.stack([np.stack([c[:, 0]+R[:, 0]*np.cos(q), c[:, 1]-R[:, 0]*.25+R[:, 0]*(t[:, 0]*np.cos(q)+t[:, 1]*np.sin(q)), c[:, 2]+R[:, 0]*np.sin(q)], -1) for q in a], 1)
        for j in range(6): p.tris(np.stack([c+[0, .012, 0], ring[:, (j+1) % 6], ring[:, j]], 1), m, smooth=60)
def cone(p, I, c, y0, h, r, n):
    """원뿔로 다듬은 주목: 아래가 조금 오므라든 배흘림"""
    f = lambda t: r*np.interp(t, [0, .05, .16, .5, .85, 1], [.70, .92, 1, .66, .24, .02])
    p.lathe([(y0+h*t, f(t)*.88) for t in np.linspace(0, 1, 10)], I["lf0"], 16, axis=1, c=(c[0], 0, c[1]))
    t = 1-np.sqrt(rng.uniform(0, 1, n)); a = rng.uniform(0, 2*np.pi, n); lump = 1+.05*np.sin(a*5+t*17)+rng.normal(0, .035, n); R = f(t)*.93*lump
    N = np.stack([np.cos(a), np.full(n, .35), np.sin(a)], 1); P = np.stack([c[0]+R*np.cos(a), y0+h*t, c[1]+R*np.sin(a)], 1); tufts(p, P, N, r*rng.uniform(.10, .20, n), ("lf1", "lf1", "lf2", "lf0", "lf2"), I)
def bed(p, I, inside, y, n, fl, h=(.10, .32), leaf=("lf1", "lf2", "lf3"), fn=0):
    """화단에 심은 풀과 꽃. inside: (n) → 자리"""
    P = inside(n); H = rng.uniform(*h, n); tufts(p, np.stack([P[:, 0], np.full(n, y), P[:, 1]], 1), np.tile([0, 1., 0], (n, 1)), H, leaf, I, 1.0, .20)
    Q = inside(fn); G = rng.uniform(h[0]*1.1, h[1]*.95, fn); blossoms(p, np.stack([Q[:, 0], y+G, Q[:, 1]], 1), .045, fl, I)
def build(put, I):
    rect = lambda a, b: lambda n: np.stack([rng.uniform(-a, a, n), rng.uniform(-b, b, n)], 1)
    def oval(a, b):
        def f(n): t = rng.uniform(0, 2*np.pi, n); q = np.sqrt(rng.uniform(0, 1, n)); return np.stack([a*q*np.cos(t), b*q*np.sin(t)], 1)
        return f
    # 자홍색 큰 화분의 주목 (전체 3.6 m)
    p = Part(); p.lathe([(0, .001), (0, .44), (.06, .46), (.92, .62), (.94, .70), (1.08, .72), (1.10, .69), (1.02, .64), (.98, .001)], I["mg"], 28, axis=1); p.box((.0, .72, -.585), (.13, .085, .006), I["wh_"], 0)
    cone(p, I, (0, 0), 1.0, 2.65, .98, 2600); put("yew_pot", p)
    # 부직포를 두른 나무 화단: 작은 측백과 갖은 꽃
    p = Part(); p.box((0, .25, 0), (.92, .25, .58), I["burlap"], .03); p.box((0, .505, 0), (.86, .01, .52), I["soil"]); p.box((.1, .30, -.588), (.15, .09, .006), I["wh_"], 0); cone(p, I, (.12, .10), .45, 1.05, .30, 700)
    bed(p, I, rect(.84, .50), .50, 520, ("or_", "re_", "ye_", "wh_"), (.10, .42), fn=95); put("flower_box", p)
    # 배 모양의 검은 화분 셋 (꽃만 다르다)
    for k, (fl, leaf) in enumerate(((("mg", "pk_", "re_"), ("lfp", "lf1", "lfp")), (("pu_", "wh_", "pk_"), ("lf0", "lfp", "lf1")), (("ye_", "ye_", "wh_"), ("lf3", "lf2", "lf3")))):
        p = Part(); th = np.linspace(0, 2*np.pi, 33); prof = [(0, .72), (.03, .76), (.44, .98), (.50, 1.0), (.52, .985), (.52, .94), (.40, .90)]
        G = np.array([[(1.72*q*np.cos(t), y, .62*q*np.sin(t)) for t in th] for y, q in prof]); p.grid(G, I["pot_k"], flip=True); i = len(p.t)-1; p.orient(i, np.array([0, -3., 0])) if False else None
        p.grid(np.array([[(0, .44, 0)]*33, [(1.55*np.cos(t), .42, .55*np.sin(t)) for t in th]]), I["soil"], flip=True)
        bed(p, I, oval(1.50, .52), .42, 620, fl, (.10, .26), leaf, 330); put(f"trough{k}", p)
    # 배롱나무: 나무 화단에 심은 여러 줄기, 위를 덮은 분홍 꽃
    p = Part(); p.box((0, .36, 0), (.85, .36, .85), I["cedar"], .02); p.box((0, .73, 0), (.88, .02, .88), I["cedar_d"], .008); p.box((0, .74, 0), (.76, .015, .76), I["soil"]); bed(p, I, rect(.72, .72), .74, 160, ("wh_", "ye_"), (.10, .22), fn=20)
    tips = []
    for k in range(5):
        a = k*1.257+.3; b = np.array([.10*np.cos(a), .72, .10*np.sin(a)]); m = b+[.28*np.cos(a), 1.0, .28*np.sin(a)]; t = b+[.72*np.cos(a), 1.75+.2*np.sin(k*2.1), .72*np.sin(a)]; p.tube([b, m, t], [.042, .034, .020], I["burlap"], 6); tips.append(t)
        for j in range(3): q = a+(j-1)*.8; e = t+[.55*np.cos(q), .35+.15*j, .55*np.sin(q)]; p.tube([t, e], [.018, .008], I["burlap"], 4); tips.append(e)
    n = 2600; a = rng.uniform(0, 2*np.pi, n); s = np.sqrt(rng.uniform(.25, 1, n)); u = rng.uniform(-.45, 1, n); R = 1.42*np.sqrt(np.clip(1-u*u, 0, 1))*s*(1+.12*np.sin(a*4+1)); P = np.stack([R*np.cos(a), 2.95+.95*u*s, R*np.sin(a)], 1); N = np.stack([np.cos(a), u+.3, np.sin(a)], 1)
    top = (s > .80) & (u > -.05) & (rng.uniform(0, 1, n) < .72); tufts(p, P[~top], N[~top], .19, ("lf1", "lf2", "lf2", "lf3"), I, .2, .55); tufts(p, P[top], N[top], .20, ("my1", "my2", "my1", "my3"), I, .8, .60); put("myrtle", p)
    # 큰길가 배너 틀 (천은 코드에서)
    p = Part(); [p.tube([(s_*.05, y, 0), (s_*.78, y, 0)], .014, I["char"], 6) for s_ in (-1, 1) for y in (3.05, 4.98)]; put("banner_arm", p)
    # 나무로 지은 매점: 길이 13 m(x), 폭 4.6 m(z), 용마루 5 m. 앞은 -z
    p, g, l = Part(), Part(), Part(); L, W, H, T = 6.5, 2.3, 3.0, 4.9
    p.box((0, .06, 0), (L+.25, .06, W+.25), I["conc"], .01); quadp = lambda P_, m, q=p: (q.tris([[P_[0], P_[1], P_[2]], [P_[0], P_[2], P_[3]]], m, smooth=10))
    def both(P_, m, q=p): quadp(P_, m, q); quadp(P_[::-1], m, q)
    both([(-L, .1, W), (L-2.4, .1, W), (L-2.4, H, W), (-L, H, W)], I["cedar"]); both([(-L, .1, -W), (-1.0, .1, -W), (-1.0, H, -W), (-L, H, -W)], I["cedar"]); both([(-L, .1, -W), (-L, .1, W), (-L, H, W), (-L, H, -W)], I["cedar"])
    both([(-1.0, H-.55, -W), (L, H-.55, -W), (L, H, -W), (-1.0, H, -W)], I["cedar"]); both([(L-2.4, H-.55, W), (L, H-.55, W), (L, H, W), (L-2.4, H, W)], I["cedar"])
    for x in (-L, L): p.tris([[(x, H, -W), (x, T, 0), (x, H, W)], [(x, H, W), (x, T, 0), (x, H, -W)]], I["cedar"], smooth=10)
    e, o = .42, .30; y = lambda z: T+.10-(abs(z)/W)*(T-H)
    for s_ in (-1, 1):
        A = [(-L-o, y(0), 0), (L+o, y(0), 0), (L+o, y(W+e), s_*(W+e)), (-L-o, y(W+e), s_*(W+e))]; both(A, I["cedar_r"]); B = [tuple(np.array(q)-[0, .12, 0]) for q in A]; both(B, I["cedar_d"])
        for i, j in ((0, 3), (1, 2), (3, 2)): both([A[i], A[j], B[j], B[i]], I["cedar_d"])
    for x in np.arange(-L, L+.01, .62): p.box((x, 1.55, W+.02), (.022, 1.45, .022), I["cedar_d"]); (x < -1.0) and p.box((x, 1.55, -W-.02), (.022, 1.45, .022), I["cedar_d"])
    for x in np.r_[np.arange(-1.0, L+.1, 1.25)]: p.box((x, 1.30, -W), (.035, 1.25, .035), I["shut"], .006)
    for x in (L-2.4, L-1.2, L): p.box((x, 1.30, W), (.035, 1.25, .035), I["shut"], .006)
    for z in (-1.15, 0, 1.15): p.box((L, 1.55, z), (.035, 1.45, .035), I["shut"], .006)
    for P_ in ([(-1.0, .1, -W), (L, .1, -W), (L, H-.55, -W), (-1.0, H-.55, -W)], [(L-2.4, .1, W), (L, .1, W), (L, H-.55, W), (L-2.4, H-.55, W)], [(L, .1, -W), (L, .1, W), (L, H, W), (L, H, -W)]): both(P_, I["white"], g)
    p.box((1.8, .55, .75), (2.0, .55, .30), I["cream"], .02); p.box((1.8, 1.12, .75), (2.05, .02, .35), I["cedar_d"], .01); p.box((-.96, 1.5, 0), (.04, 1.4, W-.05), I["cream"]); p.box((2.7, .13, 0), (3.7, .02, W-.05), I["wood"])
    for k in range(9): p.box((-.2+k*.42, 1.24, .78), (.07, .10+.03*(k % 3), .07), I[("or_", "mg", "ye_", "re_", "green", "wh_")[k % 6]], .01)
    for y_ in (1.65, 2.05): p.box((-.80, y_, .1), (.14, .012, 1.7), I["wood"]); [p.box((-.80, y_+.10, -1.5+j*.24), (.06, .085, .06), I[("re_", "ye_", "blue", "or_", "green", "pk_", "wh_")[(j*3+int(y_*9)) % 7]], .01) for j in range(14)]
    for x in (.6, 2.6, 4.6): p.lathe([(2.25, .16), (2.45, .10), (2.50, .02)], I["shut"], 12, axis=1, c=(x, 0, .3)); th = np.linspace(0, 2*np.pi, 9); [l.tris([[(x, 2.26, .3), (x+.14*np.cos(th[i]), 2.26, .3+.14*np.sin(th[i])), (x+.14*np.cos(th[i+1]), 2.26, .3+.14*np.sin(th[i+1]))]], I["warm"], smooth=5) for i in range(8)]
    put("hut", p, g, l)
