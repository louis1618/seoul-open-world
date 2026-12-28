"""나뭇잎 그림 → assets/textures/leaves.png, twigs.png(겨울)
R 밝기, G 줄기 여부, B 색 변화, A 투명. 1024화소 칸 4x2:
윗줄 느티나무 가지, 은행 가지, 솔가지, 넓은잎 뭉치 / 아랫줄 벚나무 가지, 먼 은행나무, 먼 소나무, 먼 넓은잎나무.
가지 그림은 아래 가운데에서 위로 자란다. 맨 왼쪽 위 모서리는 줄기용 불투명 자리."""
import numpy as np, math
from multiprocessing import Pool
from PIL import Image, ImageDraw
O = "/home/user/seoul-open-world/assets/textures/"; N = 1024; S = 2; W = N*S
OVAL = [(0, 0), (.14, .42), (.36, .78), (.62, .70), (.84, .36), (1, 0), (.84, -.36), (.62, -.70), (.36, -.78), (.14, -.42)]
SAW = [(0, 0), (.12, .40), (.30, .72), (.42, .70), (.55, .74), (.66, .56), (.80, .44), (1, 0), (.80, -.44), (.66, -.56), (.55, -.74), (.42, -.70), (.30, -.72), (.12, -.40)]
FAN = [(0, 0), (.30, .05), (.55, .52), (.72, .98), (.86, .88), (.97, .60), (1.0, .30), (.80, .02), (1.0, -.30), (.97, -.60), (.86, -.88), (.72, -.98), (.55, -.52), (.30, -.05)]
class Pen:
    def __init__(s, seed, w=W, h=W): s.im = Image.new("RGBA", (w, h), (110, 0, 128, 0)); s.d = ImageDraw.Draw(s.im); s.q = np.random.default_rng(seed); s.w, s.h = w, h
    def leaf(s, x, y, a, l, w, v, hue, shape=OVAL, vein=True):
        """잎 한 장: 잎맥을 사이에 두고 밝기가 다르고, 기운 만큼 좁아 보인다"""
        c, n = math.cos(a), math.sin(a); f = lambda p, o: (x+p*l*c-o*w*n, y+p*l*n+o*w*c); pt = [f(*p) for p in shape]; k = len(pt)//2+1; col = lambda m: (int(min(max(v*m, .05), 1)*255), 0, int(hue*255), 255)
        s.d.polygon(pt[:k], fill=col(1.12)); s.d.polygon(pt[k-1:]+pt[:1], fill=col(.86))
        if vein and l > 14: s.d.line([f(0, 0), f(.92, 0)], fill=col(1.30), width=max(1, int(l*.045)))
    def twig(s, a, b, w0, w1, v=.40):
        k = max(2, int(math.hypot(b[0]-a[0], b[1]-a[1])/24))
        for i in range(k): t0, t1 = i/k, (i+1)/k; s.d.line([(a[0]+(b[0]-a[0])*t0, a[1]+(b[1]-a[1])*t0), (a[0]+(b[0]-a[0])*t1, a[1]+(b[1]-a[1])*t1)], fill=(int(v*255*(1+.2*s.q.normal(0, .5))), 255, 128, 255), width=max(2, int(w0+(w1-w0)*t0)))
def frame(p, spread, side, lean=.0):
    """가운데 가지와 옆가지들의 끝점"""
    q, W_ = p.q, p.w; out = []; x, y, a = W_/2, W_*.995, -math.pi/2+lean; pts = [(x, y)]
    for i in range(7): a += q.normal(0, .10); x += math.cos(a)*W_*.125; y += math.sin(a)*W_*.125; pts.append((x, y))
    for i in range(7): p.twig(pts[i], pts[i+1], 17-2*i, 15-2*i); 
    for i in range(side):
        t = .5+5.9*(i+.5)/side; k = int(t); f = t-k; bx = pts[k][0]+(pts[k+1][0]-pts[k][0])*f; by = pts[k][1]+(pts[k+1][1]-pts[k][1])*f; s = 1 if i % 2 else -1; L = W_*spread*(1-.55*(t/6.6)**1.4)*(.8+.35*q.random()); an = -math.pi/2+s*(.95-.45*t/6.6+q.normal(0, .12)); px, py = bx, by; seg = []
        for j in range(4): an += q.normal(0, .12)-s*.05; nx, ny = px+math.cos(an)*L/4, py+math.sin(an)*L/4; p.twig((px, py), (nx, ny), 9-1.6*j, 7.5-1.6*j); seg.append((px, py, nx, ny, an)); px, py = nx, ny
        out.append(seg)
    out.append([(*pts[i], *pts[i+1], math.atan2(pts[i+1][1]-pts[i][1], pts[i+1][0]-pts[i][0])) for i in range(2, 7)])
    return out
def spray(p, spread, side, bare):
    """잔가지: 가운데 가지에서 옆가지가, 옆가지에서 다시 더 가는 가지가 갈라진다. 겨울에는 더 잘게 갈라진다"""
    q, W_ = p.q, p.w; out = []; x, y, a = W_/2, W_*.995, -math.pi/2; pts = [(x, y)]
    for i in range(7): a += q.normal(0, .12)-.25*(a+math.pi/2); x += math.cos(a)*W_*.128; y += math.sin(a)*W_*.128; pts.append((x, y))
    for i in range(7): p.twig(pts[i], pts[i+1], 13-1.5*i, 11.5-1.5*i)
    def go(px, py, an, L, w, n):
        seg = []; m = 4
        for j in range(m):
            an += q.normal(0, .13); nx, ny = px+math.cos(an)*L/m, py+math.sin(an)*L/m
            if not (W_*.03 < nx < W_*.97 and W_*.03 < ny < W_*.97): break
            p.twig((px, py), (nx, ny), w*(1-.16*j), w*(.84-.16*j)); seg.append((px, py, nx, ny, an)); px, py = nx, ny
            if n and q.random() < (.92 if bare else .70): go(px, py, an+(1 if j % 2 else -1)*(.45+.35*q.random()), L*(.42+.2*q.random())*(1-.12*j), max(w*.62, 3.0), n-1)
        if seg: out.append(seg)
    for i in range(side):
        t = .7+5.9*(i+.5)/side; k = min(int(t), 6); f = t-k; bx = pts[k][0]+(pts[k+1][0]-pts[k][0])*f; by = pts[k][1]+(pts[k+1][1]-pts[k][1])*f; g = 1 if i % 2 else -1
        go(bx, by, -math.pi/2+g*(1.02-.42*t/6.6+q.normal(0, .12)), W_*spread*(1-.50*(t/6.6)**1.5)*(.75+.45*q.random()), 7.5, 2 if bare else 1)
    out.append([(*pts[i], *pts[i+1], math.atan2(pts[i+1][1]-pts[i][1], pts[i+1][0]-pts[i][0])) for i in range(3, 7)])
    return out
def leaves(p, segs, per, size, wid, shape, tuft=1, droop=0., bare=False):
    q = p.q
    if bare: return
    spots = []
    for sg in segs:
        for x0, y0, x1, y1, a in sg:
            for k in range(per): t = (k+q.random())/per; spots.append((x0+(x1-x0)*t, y0+(y1-y0)*t, a+(1 if k % 2 else -1)*(.55+.5*q.random())))
    for layer in range(3):
        for i in q.permutation(len(spots)):
            if q.random() > .56: continue
            x, y, a = spots[i]
            for j in range(tuft):
                b = a+q.normal(0, .75) if tuft > 1 else a+q.normal(0, .35); b = b*(1-droop)+math.pi/2*droop if droop else b; l = size*W*(.72+.5*q.random()); w = l*wid*(.45+.6*q.random()); ox, oy = q.normal(0, size*W*.35, 2); X, Y = x+ox, y+oy
                ex, ey = X+math.cos(b)*l, Y+math.sin(b)*l
                if not (8 < ex < W-8 and 8 < ey < W-8 and 8 < X < W-8 and Y < W-8): continue
                p.leaf(X, Y, b, l, w, .34+.17*layer+.24*q.random(), q.random(), shape)
def zelkova(bare): p = Pen(3); leaves(p, spray(p, .52, 11, bare), 3, .043, .42, SAW, bare=bare); return p.im
def ginkgo(bare): p = Pen(4); leaves(p, spray(p, .48, 11, bare), 1, .036, .66, FAN, tuft=4, bare=bare); return p.im
def cherry(bare): p = Pen(5); leaves(p, spray(p, .52, 10, bare), 3, .050, .46, SAW, droop=.25, bare=bare); return p.im
def tuft(p, x, y, a, l, n, v, open_=1.25):
    """솔잎 다발: 가지 끝에서 앞쪽으로 둥글게 퍼진다. 속은 어둡고 끝은 밝다"""
    q = p.q
    for k in range(n):
        b = a+q.normal(0, open_*.62); L = l*(.62+.5*q.random())*(1-.22*abs(b-a)/2); s = v*(.72+.62*q.random()); w = 5 if q.random() < .5 else 4
        mx, my = x+math.cos(b)*L*.55, y+math.sin(b)*L*.55; c = lambda m: (int(min(max(s*m, .04), 1)*255), 0, int(255*q.random()), 255)
        p.d.line([(x, y), (mx, my)], fill=c(.72), width=w); p.d.line([(mx, my), (x+math.cos(b)*L, y+math.sin(b)*L)], fill=c(1.18), width=w-1)
def pine(_):
    """소나무 가지: 구불구불한 잔가지 끝마다 솔잎 다발이 뭉쳐 달린다"""
    p = Pen(6); q = p.q; ends = []
    def go(x, y, a, l, w, n):
        for i in range(3):
            a += q.normal(0, .16); ex, ey = x+math.cos(a)*l/3, y+math.sin(a)*l/3; p.twig((x, y), (ex, ey), w, w*.86, .36); w *= .86; x, y = ex, ey
            if n <= 1 or i == 2: ends.append((x, y, a, n))
        if n:
            for s in (-1, 0, 1):
                if s or n > 1: go(x, y, a+s*(.42+.34*q.random())-.10*math.cos(a), l*(.58+.24*q.random()), w*.72, n-1)
    go(W*.5, W*.995, -math.pi/2, W*.24, 20, 3); go(W*.5, W*.86, -math.pi/2-.95, W*.20, 13, 2); go(W*.5, W*.84, -math.pi/2+.95, W*.20, 13, 2)
    ends = [e for e in ends if W*.07 < e[0] < W*.93 and W*.07 < e[1] < W*.93]
    for layer in range(3):
        for i in q.permutation(len(ends)):
            x, y, a, n = ends[i]
            if q.random() < .30: continue
            tuft(p, x+q.normal(0, W*.006), y+q.normal(0, W*.006), a+q.normal(0, .3), W*(.052+.016*q.random()), 58, .30+.20*layer+.12*(1-y/W))
    return p.im
def clump(bare):
    """중간 거리에서 쓰는 잎 뭉치: 잔가지 여러 개가 겹친 2.5 m 크기. 테두리는 들쭉날쭉하고 사이로 하늘이 비친다"""
    p = Pen(7); q = p.q; tips = []
    def go(x, y, a, l, w, n, sh):
        ex, ey = x+math.cos(a)*l, y+math.sin(a)*l
        if not (W*.07 < ex < W*.93 and W*.06 < ey): return
        k = 3 if bare else 2; p.twig((x, y), (ex, ey), max(w, k), max(w*.7, k), .32); tips.append((ex, ey, sh)); tips.append(((x+ex)/2, (y+ey)/2, sh-.06))
        if n:
            for s in (-1, 1):
                if q.random() < .90: go(ex, ey, a+s*(.20+.46*q.random()), l*(.62+.26*q.random()), w*.66, n-1, sh+q.normal(0, .035))
    for b in range(7): go(W/2, W*.99, -math.pi/2+(b-3)*.33+q.normal(0, .07), W*(.215+.06*q.random()-.012*abs(b-3)), 13, 6 if bare else 5, q.normal(0, .10))
    if bare: return p.im
    for layer in range(3):
        for i in q.permutation(len(tips)):
            if q.random() < .22: continue
            x0, y0, sh = tips[i]
            for j in range(4):
                x, y = x0+q.normal(0, W*.017), y0+q.normal(0, W*.017); l = W*(.021+.012*q.random())
                if W*.02 < x < W*.98 and W*.02 < y < W*.98: p.leaf(x, y, q.random()*math.tau, l, l*(.30+.22*q.random()), .26+.18*layer+.24*q.random()+sh-.22*(y/W-.4), q.random(), OVAL, False)
    return p.im
def far(kind, bare):
    """먼 나무 한 그루: 잎 뭉치가 모인 덩어리. 위가 밝고 아래와 속이 어둡다"""
    p = Pen(8+kind); q = p.q; w = h = W; p.twig((w/2, h), (w/2, h*.30), w*.030, w*.010, .34); cl = []
    if bare and kind != 1:
        def go(x, y, a, l, wd, n):
            ex, ey = x+math.cos(a)*l, y+math.sin(a)*l; p.twig((x, y), (ex, ey), wd, wd*.7, .32)
            if n:
                for s in (-1, 1): go(ex, ey, a+s*(.2+.32*q.random()), l*(.66+.18*q.random()), wd*.62, n-1)
        for i in range(9): go(w/2, h*(.72-.045*i), -math.pi/2+(1 if i % 2 else -1)*(.95-.08*i)+q.normal(0, .06), h*.16, 15, 5)
        return p.im
    if kind == 1: # 소나무: 굽은 줄기 위에 납작한 솔잎 구름이 층층이 얹힌다
        tr = [(w*.5, h)]; a = -math.pi/2
        for i in range(8): a += q.normal(0, .17)-.30*(a+math.pi/2); tr.append((tr[-1][0]+math.cos(a)*h*.098, tr[-1][1]+math.sin(a)*h*.098))
        p.im = Image.new("RGBA", (w, h), (110, 0, 128, 0)); p.d = ImageDraw.Draw(p.im); pads = []
        for i in range(8): p.twig(tr[i], tr[i+1], w*(.030-.0026*i), w*(.0275-.0026*i), .36)
        for i in range(13):
            t = .44+.56*((i+q.random())/13)**.85; k = min(int(t*8), 7); f = t*8-k; bx = tr[k][0]+(tr[k+1][0]-tr[k][0])*f; by = tr[k][1]+(tr[k+1][1]-tr[k][1])*f; s = q.choice((-1, 1)) if i % 3 else (1 if i % 2 else -1)
            r = w*(.34*math.sin(math.pi*min(1, .30+.62*(t-.44)/.56)))*(.35+.75*q.random()); ex, ey = bx+s*r, by-h*(.01+.07*q.random()); p.twig((bx, by), (ex, ey), w*.012, w*.006, .34); n = int(q.integers(4, 8)); R = w*(.10+.06*q.random())
            for j in range(n): pads.append((ex+q.normal(0, .62)*R-s*R*.35, ey+q.normal(0, .26)*R, R*(.38+.40*q.random())))
        for j in range(7): pads.append((tr[8][0]+q.normal(0, w*.065), tr[8][1]+h*(.02+.07*q.random()), w*(.055+.04*q.random())))
        pads.sort(key=lambda c: -c[1])
        for x, y, r in pads:
            for k in range(int(110*(r/(w*.08))**1.6)):
                a = q.random()*math.tau; g = math.sqrt(q.random()); X, Y = x+math.cos(a)*g*r, y+math.sin(a)*g*r*.62
                if 40 < X < w-40 and 40 < Y: tuft(p, X, Y, -math.pi/2+q.normal(0, .8), w*.020, 8, .20+.42*(.5-.5*math.sin(a)*g)+.18*(1-Y/h), 1.4)
        return p.im
    for i in range(170):
        t = q.random(); a = q.random()*math.tau; r = math.sqrt(q.random())
        if kind == 0: cy = .10+.62*t; rx = .30*math.sin(math.pi*min(1, .16+.80*t))**.8; cl.append((.5+math.cos(a)*r*rx, cy+math.sin(a)*.03, .050+.030*q.random()))   # 은행: 위로 긴 달걀꼴
        else: g = r*(.80+.30*math.sin(a*3+1.3)*math.sin(a*5)+.12*q.random()); cl.append((.5+math.cos(a)*g*(.41+.04*math.sin(a)), .40+math.sin(a)*g*.33, .042+.042*q.random()))
    cl.sort(key=lambda c: -c[1])
    for x, y, r in cl:
        for k in range(300): a = q.random()*math.tau; g = math.sqrt(q.random())*r; ox, oy = math.cos(a)*g, math.sin(a)*g*.8; v = .24+.34*(1-(y-.08)/.66)+.36*(-oy/r)+.18*q.random(); p.leaf((x+ox)*w, (y+oy)*h, q.random()*math.tau, 24, 10, v, q.random(), OVAL, False)
    return p.im
CELLS = [(0, 0, zelkova, ()), (1, 0, ginkgo, ()), (2, 0, pine, ()), (3, 0, clump, ()), (0, 1, cherry, ()), (1, 1, far, (0,)), (2, 1, far, (1,)), (3, 1, far, (2,))]
def one(a): i, bare = a; x, y, f, k = CELLS[i]; return f(*k, bare).resize((N, N), Image.LANCZOS)
if __name__ == "__main__":
    with Pool(4) as pool: r = pool.map(one, [(i, b) for b in (False, True) for i in range(8)])
    for b, nm in ((0, "leaves.png"), (1, "twigs.png")):
        A = np.zeros((2*N, 4*N, 4), np.uint8)
        for i, c in enumerate(CELLS):
            t = np.asarray(r[b*8+i]).copy(); m = t[..., 3] < 20; t[m, :3] = (130, 255 if (~m).any() and t[~m][:, 1].mean() > 200 else 0, 128); A[c[1]*N:(c[1]+1)*N, c[0]*N:(c[0]+1)*N] = t
        A[:16, :16] = (128, 255, 128, 255); Image.fromarray(A).save(O+nm, optimize=True)
