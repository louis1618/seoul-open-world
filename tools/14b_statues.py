"""광화문광장의 두 동상을 거리장(SDF)으로 빚는다. 비례는 위키미디어 공용 사진에서 쟀다.
축: +x = 보는 사람의 오른쪽(동), +y = 위, +z = 앞(남). 결과는 15_street.py가 거리 시설 묶음에 넣는다."""
import sys, numpy as np, bpy
from common import OUT
from skimage import measure
R = 0.026 if len(sys.argv) < 2 else float(sys.argv[1])
def grid(x, y, z):
    g = [np.arange(a, b, R, dtype=np.float32) for a, b in (x, y, z)]; return np.meshgrid(*g, indexing="ij"), [a[0] for a in g]
V = lambda *a: np.array(a, np.float32)
def smin(a, b, k): h = np.clip(.5+.5*(b-a)/k, 0, 1); return b*(1-h)+a*h-k*h*(1-h)
def smax(a, b, k): return -smin(-a, -b, k)
def ball(P, c, r):   # 타원체
    r = np.broadcast_to(np.asarray(r, np.float32), (3,)); q = [(P[i]-c[i])/r[i] for i in range(3)]; k = np.sqrt(sum(a*a for a in q)); k2 = np.sqrt(sum((a/r[i])**2 for i, a in enumerate(q)))
    return k*(k-1)/np.maximum(k2, 1e-6)
def cone(P, a, b, ra, rb, sq=(1, 1, 1)):   # 굵기가 변하는 막대. sq: 축별 눌림
    a, b, sq = V(*a), V(*b), V(*sq); d = (b-a)/sq; q = [(P[i]-a[i])/sq[i] for i in range(3)]; t = np.clip(sum(q[i]*d[i] for i in range(3))/float(d@d), 0, 1)
    return (np.sqrt(sum((q[i]-d[i]*t)**2 for i in range(3)))-(ra+(rb-ra)*t))*float(sq.min())
def chain(P, pts, k=.06, **o):
    f = None
    for (a, ra), (b, rb) in zip(pts, pts[1:]): g = cone(P, a, b, ra, rb, **o); f = g if f is None else smin(f, g, k)
    return f
def box(P, c, h, r=.02, rot=None):
    q = [P[i]-c[i] for i in range(3)]
    if rot is not None: M = np.asarray(rot, np.float32); q = [sum(M[j][i]*q[j] for j in range(3)) for i in range(3)]
    d = [np.abs(q[i])-(h[i]-r) for i in range(3)]; return np.sqrt(sum(np.maximum(a, 0)**2 for a in d))+np.minimum(np.maximum(np.maximum(d[0], d[1]), d[2]), 0)-r
def loft(P, keys, n=2.4):   # 높이별 단면: (y, 중심x, 중심z, 반폭x, 반폭z)
    K = np.array(keys, np.float32); y = np.clip(P[1], K[0, 0], K[-1, 0]); from scipy.interpolate import PchipInterpolator as I
    ys = np.linspace(K[0, 0], K[-1, 0], 400); f = [np.interp(y, ys, I(K[:, 0], K[:, i])(ys)).astype(np.float32) for i in range(1, 5)]
    u, v = np.abs(P[0]-f[0])/f[2], np.abs(P[2]-f[1])/f[3]; k = (u**n+v**n)**(1/n); d = (k-1)*np.minimum(f[2], f[3])*.9
    return np.maximum(d, np.maximum(K[0, 0]-P[1], P[1]-K[-1, 0])), np.arctan2(P[2]-f[1], (P[0]-f[0])*f[3]/f[2])
def rx(a): c, s = np.cos(a), np.sin(a); return [[1, 0, 0], [0, c, -s], [0, s, c]]
def rz(a): c, s = np.cos(a), np.sin(a); return [[c, -s, 0], [s, c, 0], [0, 0, 1]]
def ry(a): c, s = np.cos(a), np.sin(a); return [[c, 0, s], [0, 1, 0], [-s, 0, c]]
def mm(*m): r = np.eye(3); [r := r@np.array(k) for k in m]; return r
def head(P, c, s=1.0, beard=1.0):
    """얼굴: 이마, 눈두덩, 코, 광대, 수염. 특정인을 본뜨지 않은 전형적인 얼굴"""
    x, y, z = c; e = lambda *a: V(x+a[0]*s, y+a[1]*s, z+a[2]*s); r = lambda *a: V(*a)*s
    f = ball(P, e(0, .05, -.02), r(.255, .33, .30)); f = smin(f, ball(P, e(0, -.17, .06), r(.185, .20, .21)), .10*s)
    for k in (-1, 1):
        f = smin(f, ball(P, e(k*.125, -.045, .165), r(.085, .06, .075)), .05*s); f = smax(f, -ball(P, e(k*.108, .055, .285), r(.072, .040, .055)), .035*s)
        f = smin(f, ball(P, e(k*.105, .050, .225), r(.052, .026, .038)), .012*s); f = smin(f, cone(P, e(k*.035, .108, .272), e(k*.175, .112, .205), .022*s, .014*s), .02*s)
        f = smin(f, ball(P, e(k*.262, -.02, -.01), r(.035, .10, .055)), .02*s); f = smin(f, cone(P, e(k*.012, -.148, .285), e(k*.125, -.205, .215), .022*s, .008*s), .015*s)
    f = smin(f, cone(P, e(0, .085, .262), e(0, -.075, .325), .026*s, .044*s), .03*s); f = smin(f, ball(P, e(0, -.185, .262), r(.062, .016, .030)), .012*s)
    if beard: st = .010*s*np.sin((P[0]-x)*150/s+np.sin(P[1]*14)*1.4); f = smin(f, chain(P, [(e(0, -.27, .22), .085*s), (e(0, -.42, .23), .070*s), (e(0, -.42-.22*beard, .19), .012*s)], .05)+st, .04*s)
    return f
def hand(P, c, d, up, s=1.0, curl=.3, spread=.05, thumb=1):
    """c 손목, d 손끝 방향, up 손등 방향"""
    c, d, up = V(*c), V(*d), V(*up); d = d/np.linalg.norm(d); up = up-d*(up@d); up /= np.linalg.norm(up); si = np.cross(d, up)*thumb
    f = chain(P, [(c, .085*s), (c+d*.13*s, .10*s)], .04, sq=(1, 1, 1)); f = smin(f, chain(P, [(c+d*.10*s+si*.07*s, .07*s), (c+d*.20*s-si*.07*s, .07*s)], .03), .05*s)
    for i, k in enumerate((-.105, -.036, .034, .10)):
        L = (.20, .235, .225, .175)[i]*s; b = c+d*.20*s-si*k*s; m = b+(d*np.cos(curl)-up*np.sin(curl))*L*.55-si*k*spread*s; t = m+(d*np.cos(curl*2.1)-up*np.sin(curl*2.1))*L*.5
        f = smin(f, chain(P, [(b, .040*s), (m, .036*s), (t, .026*s)], .015), .018*s)
    b = c+d*.05*s+si*.09*s; m = b+(d*.7+si*.75-up*.2)*.12*s; return smin(f, chain(P, [(b, .048*s), (m, .042*s), (m+(d*.9+si*.15-up*.35)*.11*s, .03*s)], .015), .03*s)
def folds(a, y, n, amp, y0, y1, ph=0.0):   # 아래로 갈수록 깊어지는 옷 주름
    t = np.clip((y-y0)/(y1-y0), 0, 1); w = np.sin(a*n+ph+np.sin(a*2.3+1)*1.6); return amp*t**1.2*(np.abs(w)**.7*np.sign(w)+.35*np.sin(a*n*2.3+ph*2))
def scales(u, v, k): v = v/k; r = np.floor(v); a = (u/k+.5*(r % 2)) % 1-.5; b = v % 1; return np.clip(1-np.sqrt((a*1.9)**2+((b-.95)*1.05)**2), 0, 1)

def yi():
    P, o = grid((-2.45, 2.05), (-.35, 6.65), (-1.35, 1.35)); x, y, z = P
    f, a = loft(P, [(.02, .06, .02, 1.22, .98), (.5, .06, 0, 1.12, .90), (1.4, .05, -.02, .98, .78), (2.4, .02, -.04, .86, .66), (3.05, -.02, -.05, .82, .62), (3.35, -.02, -.05, .76, .56)], 2.2)
    f -= folds(a, y, 9, .075, 2.6, .1); f = np.maximum(f, .16-y+.10*np.sin(a*3)); f = smax(f, -ball(P, (.0, .05, .95), (.30, .75, .5)), .15)
    for c, s in (((.66, 2.05, .3), 1), ((-.72, 2.08, .3), -1)):   # 비늘 갑옷 자락
        r = V(.66, 1.42, 1.9) if s > 0 else V(.54, 1.35, 1.9); g = ball(P, c, r); sk = scales(np.arctan2(x, z+.05)*.95, y, .175); h = np.maximum(np.maximum(g, -(f+.03)), f-.055-.035*sk); h = np.maximum(h, y-3.05); f0 = f; f = np.minimum(f, h)
        rim = np.maximum(np.maximum(np.abs(g+.02)-.045, f0-.115), -(f0+.03)); f = smin(f, np.maximum(rim, y-3.05), .015)
    t, b = loft(P, [(3.1, 0, -.04, .76, .56), (3.6, 0, -.04, .72, .52), (4.1, .02, -.05, .82, .56), (4.55, .04, -.08, .92, .50), (4.80, .04, -.10, .62, .38), (4.95, .03, -.10, .36, .30)], 2.3)
    t -= .012*np.sin(y*46)*(np.abs(x) < .62)*(y > 3.85)*(y < 4.5); f = smin(f, t, .06)
    for yy, rr, k in ((3.78, .085, .020), (3.60, .085, .020), (3.32, .10, .05)): f = np.minimum(f, np.maximum(t-k-.02, np.abs(y-yy)-rr))
    f = smin(f, chain(P, [((-.70, 3.25, .30), .06), ((-.1, 3.38, .58), .075), ((.45, 3.18, .55), .07), ((.76, 3.05, .35), .06)], .04), .03)
    f = smin(f, chain(P, [((.05, 3.02, .60), .09), ((.02, 2.3, .82), .05), ((-.06, 1.5, .88), .075), ((-.02, 1.3, .90), .02)], .04), .03)
    f = smin(f, chain(P, [((-.50, 4.72, .18), .10), ((-.12, 4.60, .42), .10), ((.35, 4.72, .34), .10), ((.62, 4.85, .05), .09)], .05), .05)   # 목도리 깃
    # 보는 쪽 왼팔: 칼을 짚은 손
    f = smin(f, chain(P, [((-.72, 4.42, -.05), .30), ((-1.02, 3.95, -.02), .27), ((-1.12, 3.42, .10), .23)], .08), .10); f = smin(f, chain(P, [((-1.10, 3.36, .12), .22), ((-1.42, 3.42, .34), .17), ((-1.68, 3.52, .44), .13)], .05), .06)
    sw = lambda t: V(-2.02+.80*t, 5.12-4.75*t, .48-.12*t); f = np.minimum(f, cone(P, sw(0), sw(.27), .115, .125)); g = cone(P, sw(0), sw(.27), .13, .14); f = np.minimum(f, np.maximum(g, np.sin(y*44)*.1))
    f = np.minimum(f, cone(P, sw(-.015), sw(0), .15, .15)); f = np.minimum(f, cone(P, sw(.285), sw(1), .125, .085))
    d = (sw(1)-sw(0)); d /= np.linalg.norm(d); q = [P[i]-sw(.272)[i] for i in range(3)]; h = sum(q[i]*d[i] for i in range(3)); r = np.sqrt(np.maximum(sum(q[i]**2 for i in range(3))-h*h, 0)); f = np.minimum(f, np.maximum(np.abs(h)-.028, r-.275))
    for t in (.42, .60, .97): c = sw(t); f = np.minimum(f, cone(P, c, c+d*.09, .15-.05*t, .15-.05*t))
    for i in range(4): c = sw(.312+.030*i); f = smin(f, chain(P, [(c+V(.16, 0, -.03), .06), (c+V(.05, 0, .155), .058), (c+V(-.12, 0, .10), .052), (c+V(-.155, 0, -.03), .045)], .02), .02)
    f = smin(f, chain(P, [(sw(.30)+V(.14, 0, .02), .06), (sw(.285)+V(.02, .02, .16), .055)], .02), .03); f = smin(f, ball(P, sw(.355)+V(.12, 0, -.02), (.11, .17, .13)), .05)
    # 보는 쪽 오른팔: 허리를 짚은 손
    f = smin(f, chain(P, [((.84, 4.50, -.10), .33), ((1.32, 4.12, -.16), .27), ((1.58, 3.80, -.14), .22)], .08), .10); g = chain(P, [((1.58, 3.80, -.14), .215), ((1.30, 3.36, .06), .165), ((1.05, 3.12, .22), .125)], .05); f = smin(f, g+.012*np.sin(y*30), .04)
    f = smin(f, hand(P, (1.05, 3.12, .22), (-.9, -.25, .55), (.3, .5, .8), 1.35, .75, thumb=-1), .04)
    for c, s in (((.98, 4.48, -.08), 1), ((-.80, 4.46, -.04), -1)):   # 어깨 갑옷
        g = ball(P, c, (.52, .50, .50) if s > 0 else (.42, .48, .46)); sk = scales(np.arctan2(z-c[2], (y-c[1]))*.5, x*s, .15); f = np.minimum(f, np.maximum(g-.025*sk, -(y-c[1]+.16+.55*(x-c[0])*s*-1)*.8)); f = smin(f, np.maximum(np.abs(g)-.05, np.abs(y-c[1]+.16-.55*(x-c[0])*s)-.05), .02)
    # 머리와 투구, 드림
    f = smin(f, cone(P, (.02, 4.75, -.05), (.0, 5.05, 0), .20, .20), .05); f = np.minimum(f, head(P, (-.01, 5.24, .08), 1.02, .75))
    dome = smax(ball(P, (-.01, 5.52, 0), (.375, .50, .40)), 5.42-y, .02); f = np.minimum(f, dome); f = np.minimum(f, np.maximum(np.abs(y-5.46)-.045, ball(P, (-.01, 5.46, .02), (.415, .3, .45)))); f = np.minimum(f, box(P, (-.01, 5.43, .40), (.24, .022, .10), .02, rx(.35)))
    for k in (-1, 1): f = np.minimum(f, np.maximum(np.maximum(dome-.018, np.abs(x+.01-k*.0)-.022), 5.45-y))
    c, a = loft(P, [(4.62, .02, -.12, .72, .50), (4.95, .0, -.10, .56, .44), (5.25, -.01, -.06, .43, .40), (5.46, -.01, -.02, .385, .39)], 2.2); sh = np.maximum(np.abs(c)-.032, -(.10-z)-.22*(5.5-y)*0); f = np.minimum(f, np.maximum(np.maximum(np.abs(c)-.034, z-.13-.12*(5.46-y)), np.maximum(y-5.46, 4.62-y)))
    f = np.minimum(f, chain(P, [((-.01, 6.0, 0), .10), ((-.01, 6.05, 0), .045), ((-.01, 6.16, 0), .085), ((-.01, 6.27, 0), .04), ((-.01, 6.36, 0), .028), ((-.01, 6.56, 0), .014)], .03)); [f := np.minimum(f, chain(P, [((-.01, 6.36, 0), .022), ((-.01+k*.10, 6.42, 0), .020), ((-.01+k*.115, 6.54, 0), .010)], .02)) for k in (-1, 1)]
    # 발
    for a_, b_ in (((-.95, .13, .35), (-1.28, .10, .78)), ((.98, .13, .30), (1.42, .10, .72))): f = smin(f, chain(P, [(a_, .20), (b_, .15), ((b_[0]*1.06, .15, b_[2]+.12), .09)], .05, sq=(1, .8, 1)), .05); f = np.minimum(f, chain(P, [(V(*a_)-V(0, .10, 0), .20), (V(*b_)-V(0, .07, 0), .17)], .05, sq=(1, .3, 1)))
    f = np.minimum(f, box(P, (.10, -.14, .05), (1.50, .15, 1.12), .03)); return f, o

def sejong():
    P, o = grid((-2.65, 2.75), (-.05, 6.35), (-1.75, 2.45)); x, y, z = P
    f, a = loft(P, [(3.0, 0, -.45, .82, .66), (3.4, 0, -.45, .80, .62), (3.9, 0, -.45, .98, .64), (4.25, 0, -.50, 1.18, .56), (4.52, 0, -.52, .92, .44), (4.72, 0, -.50, .40, .34), (4.86, 0, -.48, .29, .29)], 2.2); f += .012*np.sin(y*9+x*5)*(np.abs(x) > .5)
    # 가슴의 용무늬 보
    m = np.sqrt((x/.55)**2+((y-3.92)/.50)**2); em = np.clip(1-m, 0, 1)**.3*(.5+.5*np.sin(x*24+4*np.sin(y*19))*np.sin(y*26+4*np.sin(x*17))); f = f-.030*em*(z > 0)
    f = np.minimum(f, np.maximum(f-.03, np.abs(np.abs(y-3.25)-.085)-.014)); belt = np.maximum(f-.055, np.abs(y-3.25)-.085); f = np.minimum(f, belt); [f := np.minimum(f, box(P, (k*.27, 3.25, .235-.05*abs(k)*.8), (.085, .06, .05), .012)) for k in range(-2, 3)]
    f = smin(f, np.maximum(np.abs(np.abs(x)-.02-.30*(4.85-y))-.03, np.maximum(np.maximum(y-4.86, 4.42-y), np.abs(f)-.03)), .02)
    # 무릎에서 바닥까지 흐르는 옷자락
    kn = smin(chain(P, [((-.45, 2.72, -.2), .52), ((-.82, 2.58, 1.10), .47)], .1), chain(P, [((.45, 2.72, -.2), .52), ((.92, 2.58, 1.10), .47)], .1), .30); kn = smin(kn, chain(P, [((-.85, 2.50, 1.0), .42), ((0, 2.42, 1.02), .40), ((.95, 2.50, 1.0), .42)], .2), .35); kn = smin(kn, cone(P, (-.4, 2.62, .3), (.45, 2.62, .3), .42, .42), .3)
    sk, b = loft(P, [(.72, .14, .50, 1.66, 1.32), (1.1, .10, .48, 1.52, 1.20), (1.8, .06, .44, 1.36, 1.10), (2.5, .03, .38, 1.22, 1.06), (2.9, .0, .30, 1.0, .92)], 3.0); sk -= folds(b, y, 8, .050, 2.6, .7, .6); sk = smax(sk, -ball(P, (.05, 1.2, 2.15), (.62, 1.5, .62)), .25); f = smin(f, smin(sk, kn, .16), .16)
    f = np.maximum(f, np.where(y < .85, .76-y+.05*np.sin(b*6), -9)); f = smin(f, np.maximum(np.abs(x-.03)-.012, np.maximum(np.abs(f)-.012, np.abs(y-1.7)-.95)), .01)
    for k in (-.93, 1.16): f = np.minimum(f, chain(P, [((k, .88, 1.45), .20), ((k*1.03, .86, 1.88), .17), ((k*1.03, .92, 2.02), .10)], .05, sq=(1, .85, 1)))
    # 들어 올린 손 (보는 쪽 왼쪽): 넓은 소매
    f = smin(f, chain(P, [((-.92, 4.18, -.45), .36), ((-1.28, 3.60, -.20), .36), ((-1.36, 3.38, .06), .33)], .1), .10); sl = chain(P, [((-1.34, 3.42, .05), .34), ((-1.40, 3.85, .42), .33), ((-1.42, 4.02, .55), .30)], .08)
    sl = smin(sl, chain(P, [((-1.22, 3.20, .10), .20), ((-1.34, 3.55, .52), .20)], .08), .12)-.018*np.sin(y*17+x*9); f = smin(f, smax(sl, -cone(P, (-1.42, 3.98, .52), (-1.46, 4.30, .74), .20, .30), .03), .05); f = smin(f, cone(P, (-1.40, 3.85, .40), (-1.44, 4.20, .64), .115, .10), .02); f = smin(f, hand(P, (-1.44, 4.18, .63), (.05, .95, .28), (-.35, .15, -.9), 1.5, .22, .35, thumb=1), .03)
    # 책을 받친 손 (보는 쪽 오른쪽)
    f = smin(f, chain(P, [((.94, 4.16, -.45), .36), ((1.40, 3.62, -.22), .34), ((1.52, 3.28, .10), .30)], .1), .10); g = chain(P, [((1.50, 3.26, .05), .30), ((1.52, 3.12, .62), .26)], .08)-.016*np.sin(y*15+z*11); g = smin(g, chain(P, [((1.55, 2.95, .1), .22), ((1.62, 2.72, .55), .16)], .08), .1); f = smin(f, g, .06); f = smin(f, hand(P, (1.46, 3.14, .80), (-.35, .10, .92), (0, -1, 0), 1.4, .15, .1, thumb=-1), .03)
    M = mm(ry(-.38), rx(-.34), rz(.13)); q = [P[0]-1.28, P[1]-3.38, P[2]-1.12]; q = [sum(np.float32(M[j][i])*q[j] for j in range(3)) for i in range(3)]; bow = .085*(1-np.exp(-np.abs(q[0])*4.5))*1.0-.13*np.abs(q[0])**2
    bk = np.maximum(np.maximum(np.abs(q[1]-bow)-.055, np.abs(q[0])-.86), np.abs(q[2])-.52); bk = np.minimum(bk, np.maximum(np.maximum(np.abs(q[1]-bow+.055)-.016, np.abs(q[0])-.90), np.abs(q[2])-.56)); f = np.minimum(f, bk)
    # 머리와 익선관
    f = smin(f, cone(P, (0, 4.70, -.46), (0, 5.0, -.42), .19, .19), .05); f = np.minimum(f, head(P, (0, 5.16, -.36), 1.04, 1.25)); f = np.minimum(f, smax(ball(P, (0, 5.46, -.40), (.335, .32, .365)), 5.36-y, .02)); f = np.minimum(f, np.maximum(np.abs(y-5.41)-.05, ball(P, (0, 5.41, -.40), (.350, .3, .380)))); f = smin(f, smax(ball(P, (0, 5.70, -.56), (.285, .38, .23)), 5.4-y, .02), .02)
    for k in (-1, 1): f = np.minimum(f, chain(P, [((k*.17, 5.72, -.72), .06), ((k*.19, 5.98, -.72), .115), ((k*.17, 6.17, -.68), .05)], .04, sq=(1, 1, .45)))
    # 어좌: 등받이 병풍 모양, 돋을새김 판, 용머리 팔걸이
    X = np.abs(x-.03); th = np.minimum(box(P, (.03, 1.80, -1.42), (2.28, 1.80, .13), .04), box(P, (.03, 3.55, -1.42), (1.25, .75, .12), .05)); th = np.minimum(th, box([X, y, z], (2.24, 1.12, -.30), (.12, 1.10, 1.12), .03)); th = np.minimum(th, box([X, y, z], (2.24, 2.72, -.55), (.11, .62, .88), .04)); th = np.minimum(th, box(P, (.03, .36, .35), (1.72, .37, 1.95), .03)); th = np.minimum(th, box(P, (.03, .36, -.55), (2.34, .37, 1.02), .03)); th = np.minimum(th, box(P, (.03, 1.4, -.35), (2.1, .75, 1.0), .03))
    for yy in (.06, .70, 2.20): th = np.minimum(th, np.maximum(th-.035, np.abs(y-yy)-.045))
    def panel(u, v, p, q): a, b = np.abs((u/p) % 1-.5)*p, np.abs((v/q) % 1-.5)*q; d = np.maximum(a-(p*.5-.08), b-(q*.5-.08)); return np.where(np.abs(d+.03) < .022, .022, 0)+np.where(d < -.07, .026*(.5+.5*np.sin(u*31+3.2*np.sin(v*27))*np.sin(v*33+3.2*np.sin(u*24))), 0)
    front = panel(x+1.69+.03, y-.03, .86, .66)*(y < .72)*(z > 1.4); side = panel(z+1.42, y-.72+1.5, .74, 1.5)*(X > 2.2)*(y > .75); back = panel(x-.03+2.28, y-2.2, .912, 1.42)*(y > 2.2)*(z < -1.1)*(X < 2.2); fr2 = panel(y*0+X-1.72, y-.03, .56, .66)*(X > 1.75)*(z > .3)*(y < 2.2); th = th-front-side-back-fr2; f = np.minimum(f, th)
    Q = [X, y, z]; f = np.minimum(f, chain(Q, [((2.24, 3.38, -1.40), .11), ((2.24, 3.52, -.5), .10), ((2.26, 3.42, .20), .09), ((2.28, 3.58, .48), .10), ((2.30, 3.70, .62), .13)], .05)); hd = smin(chain(Q, [((2.30, 3.72, .60), .15), ((2.32, 3.72, .84), .11), ((2.33, 3.76, 1.02), .07)], .04), chain(Q, [((2.31, 3.62, .72), .07), ((2.32, 3.55, .96), .04)], .03), .02); [hd := smin(hd, chain(Q, [((2.30+k*.07, 3.84, .60), .05), ((2.30+k*.12, 3.98, .38), .015)], .02), .02) for k in (-1, 1)]; f = np.minimum(f, hd)
    f = np.minimum(f, chain(Q, [((1.30, 4.22, -1.40), .10), ((1.72, 4.16, -1.40), .085), ((1.98, 4.30, -1.40), .12), ((2.12, 4.30, -1.40), .06)], .04)); return f, o

def mesh(name, F, tris, tone):
    f, o = F; v, t, _, _ = measure.marching_cubes(np.pad(f, 1, constant_values=1.0), 0.0); v = (v-1)*R+np.array(o); print(name, "처음 삼각형", len(t))
    # 빛이 드는 정도: 바깥으로 조금씩 나가며 거리장이 얼마나 열려 있는지 본다
    me = bpy.data.meshes.new(name); me.from_pydata(v.tolist(), [], t.tolist()); ob = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(ob); bpy.context.view_layer.objects.active = ob
    # 떨어진 부스러기는 버린다
    from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
    n, lab = connected_components(coo_matrix((np.ones(len(t)*2), (np.r_[t[:, 0], t[:, 1]], np.r_[t[:, 1], t[:, 2]])), shape=(len(v),)*2), directed=False); big = np.bincount(lab) > 400
    import bmesh; bm = bmesh.new(); bm.from_mesh(me); bm.verts.ensure_lookup_table(); bmesh.ops.delete(bm, geom=[bm.verts[i] for i in np.nonzero(~big[lab])[0]], context="VERTS"); bm.to_mesh(me); bm.free()
    s = ob.modifiers.new("s", "LAPLACIANSMOOTH"); s.lambda_factor = .15; s.iterations = 2; d = ob.modifiers.new("d", "DECIMATE"); d.ratio = min(1, tris/len(me.polygons))
    e = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); e.calc_loop_triangles(); n = len(e.vertices); p = np.zeros(n*3, np.float32); e.vertices.foreach_get("co", p); p = p.reshape(-1, 3); q = np.zeros(n*3, np.float32); e.vertices.foreach_get("normal", q); q = q.reshape(-1, 3); i = np.zeros(len(e.loop_triangles)*3, np.int32); e.loop_triangles.foreach_get("vertices", i)
    from scipy.ndimage import map_coordinates as mc; ao = np.zeros(n); out_ = mc(f, ((p+q*.05-np.array(o))/R).T, order=1, mode="nearest"); print('바깥을 보는 법선', (out_ > 0).mean().round(3)); assert (out_ > 0).mean() > .8
    for r in (.06, .14, .30): ao += np.clip(mc(f, ((p+q*r-np.array(o))/R).T, order=1, mode="nearest")/r, 0, 1)/3
    up = .85+.15*q[:, 1]; c = np.clip((ao*.8+.2)*up*8, 0, 7).round().astype(int); print(name, "꼭짓점", n, "삼각형", len(i)//3, p.min(0).round(2), p.max(0).round(2)); return p, q, i, c
bpy.ops.wm.read_factory_settings(use_empty=True); A = {}
for n, fn, k in (("yi", yi, 34000), ("sejong", sejong, 40000)): r = mesh(n, fn(), k, 0); [A.__setitem__(f"{n}_{s}", a) for s, a in zip("pnic", r)]
np.savez_compressed(OUT+"statues.npz", **A)
