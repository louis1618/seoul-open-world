"""나뭇잎 그림 → assets/textures/leaves.png
R 밝기, G 줄기 여부, B 색 변화, A 투명. 왼쪽부터 넓은잎 가지, 솔가지(위아래 두 가지씩), 멀리 보이는 넓은잎나무, 소나무."""
import numpy as np, math
from PIL import Image, ImageDraw, ImageFilter
O = "/home/user/seoul-open-world/assets/textures/"; S = 2; W, H = 1024*S, 512*S   # 한 칸은 가로로 두 배 촘촘하다
A = Image.new("RGBA", (W*4, H*2), (110, 0, 128, 0)); q = np.random.default_rng(5)
col = lambda v, h, g=0: (int(min(max(v, .06), 1)*255), g, int(h*255), 255)
OUT = [(0, 0), (.18, .62), (.42, 1), (.70, .72), (1, 0), (.70, -.72), (.42, -1), (.18, -.62)]
def leaf(d, x, y, a, l, w, v, h, sx=2.):
    """(x, y)는 세로 기준 단위. 가로는 sx배로 늘려 그린다"""
    c, s = math.cos(a), math.sin(a); pt = [((x+p*l*c-o*w*s)*sx, y+p*l*s+o*w*c) for p, o in OUT]; d.polygon(pt[:5], fill=col(v*1.10, h)); d.polygon(pt[4:]+pt[:1], fill=col(v*.88, h))
def broad(d):
    # 가지에서 잔가지, 잔가지에서 잎 뭉치가 퍼진다. 뒤쪽 잎은 어둡고 앞쪽 잎은 밝다
    tw = []
    for b in range(9):
        a = b/9*math.tau+q.random()*.5; r = H*(.27+.15*q.random()); ex, ey = H/2+math.cos(a)*r, H/2+math.sin(a)*r; d.line([(H, H/2), (ex*2, ey)], fill=(90, 255, 128, 255), width=7)
        for k in range(9):
            t = .22+.80*(k+q.random()*.6)/9; x, y = H/2+(ex-H/2)*t, H/2+(ey-H/2)*t; an = a+(1 if k % 2 else -1)*(.5+.5*q.random()); l = H*(.05+.07*q.random()); d.line([(x*2, y), ((x+math.cos(an)*l)*2, y+math.sin(an)*l)], fill=(80, 255, 128, 255), width=3); tw.append((x, y, an, l))
    for layer in range(3):
        for i in q.permutation(len(tw)):
            x, y, an, l = tw[i]
            for k in range(11):
                t = .1+1.05*q.random(); px, py = x+math.cos(an)*l*t+q.normal(0, H*.012), y+math.sin(an)*l*t+q.normal(0, H*.012); rr = math.hypot(px-H/2, py-H/2)
                if rr > H*.475: continue
                leaf(d, px, py, an+q.normal(0, .9), H*(.024+.012*q.random()), H*(.0075+.0035*q.random()), .26+.20*layer+.22*q.random(), q.random())
def pine(d):
    for b in range(10):
        a = b/10*math.tau+q.random()*.4; r = H*(.30+.14*q.random()); ex, ey = H/2+math.cos(a)*r, H/2+math.sin(a)*r; d.line([(H, H/2), (ex*2, ey)], fill=(80, 255, 128, 255), width=7)
        for k in range(26):
            t = .12+.88*k/26; x, y = H/2+(ex-H/2)*t, H/2+(ey-H/2)*t; an = a+(1 if k % 2 else -1)*(.4+.5*q.random()); l = H*(.03+.05*(1-t)+.02*q.random()); cx, cy = x+math.cos(an)*l, y+math.sin(an)*l
            for j in range(34): g = q.random(); u = an+q.normal(0, .75); n = H*(.022+.014*q.random()); px, py = x+(cx-x)*g, y+(cy-y)*g; d.line([(px*2, py), ((px+math.cos(u)*n)*2, py+math.sin(u)*n)], fill=col(.28+.55*q.random(), q.random()), width=3)
# 멀리서 보는 나무: 잎 뭉치 여러 개가 모인 덩어리. 뭉치마다 위가 밝고 아래가 어둡다
def ibroad(d):
    w, h = W, H*2; d.line([(w/2, h), (w/2, h*.45)], fill=(80, 255, 128, 255), width=int(w*.035)); cl = []
    for i in range(6): a = -math.pi*(.12+.76*i/5); d.line([(w/2, h*.62), (w/2+math.cos(a)*w*.30, h*.45+math.sin(a)*h*.24)], fill=(80, 255, 128, 255), width=int(w*.012))
    for i in range(80):
        a = q.random()*math.tau; r = math.sqrt(q.random()); cl.append((.5+math.cos(a)*r*(.37+.05*math.sin(a)), .41+math.sin(a)*r*.32, .070+.045*q.random()))
    cl.sort(key=lambda c: -c[1])
    for x, y, r in cl:
        for k in range(330):
            a = q.random()*math.tau; g = math.sqrt(q.random())*r; ox, oy = math.cos(a)*g, math.sin(a)*g*.8; v = .30+.34*(1-(y-.08)/.66)+.34*(-oy/r)+.16*q.random(); leaf(d, (x+ox)*w, (y+oy)*h, q.random()*math.tau, 27, 10, v, q.random(), 1.)
def ipine(d):
    w, h = W, H*2; d.line([(w/2, h), (w*.52, h*.08)], fill=(80, 255, 128, 255), width=int(w*.028))
    for c in range(10):
        cy = h*(.07+.68*c/9); rw = w*(.10+.32*(c/9)**.75); cx = w/2+q.normal(0, .035)*w
        for k in range(5200):
            u = q.uniform(-1, 1); x = cx+u*rw*(.75+.25*q.random()); y = cy+abs(u)*h*.035+q.normal(0, .50)*h*.05; v = .26+.30*q.random()+.34*max(0, (cy+abs(u)*h*.035-y)/(h*.05)); an = q.random()*math.tau; d.line([(x, y), (x+math.cos(an)*24, y+math.sin(an)*15)], fill=col(v, q.random()), width=3)
def put(x, y, w, h, fn): t = Image.new("RGBA", (w, h), (110, 0, 128, 0)); fn(ImageDraw.Draw(t)); A.paste(t, (x, y))
for i in (0, 1): put(0, i*H, W, H, broad); put(W, i*H, W, H, pine)
put(W*2, 0, W, H*2, ibroad); put(W*3, 0, W, H*2, ipine)
# 겨울: 넓은잎나무는 잔가지만 남는다
def twigs(d, x, y, a, l, w, n, sx):
    """갈라지는 가지"""
    ex, ey = x+math.cos(a)*l, y+math.sin(a)*l; d.line([(x*sx, y), (ex*sx, ey)], fill=(int(60+60*q.random()), 255, 128, 255), width=max(int(w), 2))
    if n > 0:
        for s in (-1, 1): twigs(d, ex, ey, a+s*(.22+.35*q.random()), l*(.62+.2*q.random()), w*.66, n-1, sx)
        if q.random() < .6: m_ = .4+.4*q.random(); twigs(d, x+(ex-x)*m_, y+(ey-y)*m_, a+(1 if q.random() < .5 else -1)*(.5+.4*q.random()), l*.6, w*.55, n-1, sx)
def bbroad(d):
    for b in range(7): twigs(d, H/2, H/2, b/7*math.tau+q.random()*.5, H*.15, 9, 4, 2.)
def bibroad(d):
    w, h = W, H*2; d.line([(w/2, h), (w/2, h*.62)], fill=(80, 255, 128, 255), width=int(w*.035))
    for i in range(7): twigs(d, w/2, h*(.62+.04*q.random()), -math.pi*(.18+.64*i/6)+q.normal(0, .05), h*.145, 18, 6, 1.)
def save(A, nm): A = A.resize((4096, 1024), Image.LANCZOS); a = np.asarray(A).copy(); m = a[..., 3] < 20; a[m, :3] = (130, a[~m][:, 1].mean() > 200 and 255 or 0, 128); Image.fromarray(a).save(O+nm)
B = A.copy()
def putb(x, y, w, h, fn): t = Image.new("RGBA", (w, h), (90, 255, 128, 0)); fn(ImageDraw.Draw(t)); B.paste(t, (x, y))
for i in (0, 1): putb(0, i*H, W, H, bbroad)
putb(W*2, 0, W, H*2, bibroad); save(B, "twigs.png")
# 투명한 곳의 색을 주변 잎 색으로 채워 테두리가 어두워지지 않게
A = A.resize((4096, 1024), Image.LANCZOS); a = np.asarray(A).copy(); m = a[..., 3] < 20; a[m, :3] = (130, 0, 128); Image.fromarray(a).save(O+"leaves.png")
