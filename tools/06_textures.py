"""간판(가상 상호), 나뭇잎, 바닥 재질 묶음을 만든다 → assets/textures"""
import numpy as np, colorsys, math, random
from PIL import Image, ImageDraw, ImageFont, ImageFilter
D = "/home/user/geo-raw/tex/"; O = "/home/user/seoul-open-world/assets/textures/"; F = "/home/user/geo-raw/font/package/dist/public/static/alternative/Pretendard-"
R = random.Random(11)
def ft(w, s): return ImageFont.truetype(F+w+".ttf", s)
# --- 바닥 재질: 평균을 회색으로 맞춘 색(실제 색은 셰이더가 정함) + 법선·거칠기 ---
L = ["clean_asphalt", "concrete_pavers", "leafy_grass", "forest_leaves_03", "coast_sand_01", "brushed_concrete", "red_brick_03", "concrete_floor_02"]
for i, n in enumerate(L):
    c = (np.asarray(Image.open(D+n+"_c.jpg").convert("RGB"), float)/255)**2.2; a = np.asarray(Image.open(D+n+"_a.jpg").convert("L").resize(c.shape[:2]), float)/255
    c *= (0.45+0.55*a)[..., None]; low = np.stack([np.asarray(Image.fromarray(c[..., k].astype(np.float32)).resize((8, 8), 4).resize(c.shape[:2], 3)) for k in range(3)], -1)
    c = c/np.maximum(low*0.6+c.mean((0, 1))*0.4, 1e-3)*0.22; Image.fromarray((np.clip(c, 0, 1)**(1/2.2)*255).astype(np.uint8)).save(f"{O}g{i}_c.jpg", quality=88)
    nm = np.asarray(Image.open(D+n+"_n.jpg").convert("RGB")).copy(); nm[..., 2] = np.asarray(Image.open(D+n+"_r.jpg").convert("L").resize(nm.shape[:2])); Image.fromarray(nm).save(f"{O}g{i}_n.jpg", quality=90, subsampling=0)
# --- 간판 ---
P = "새봄 달빛 골목 푸른솔 한마루 다온 은하수 모퉁이 늘해랑 구름 햇살 온새미 가람 버들 소담 너른들 별마루 도란 미리내 아름드리 나래 해오름 잔디 오솔길 큰나무 산들 느티 보람 하늬 단비 풀잎 바른 참좋은 우리동네 도담 해찬 여울 마루 솔향 새벽".split()
T = [("약국", "g"), ("치과", "b"), ("안과의원", "b"), ("정형외과", "b"), ("내과", "g"), ("한의원", "o"), ("카페", "k"), ("커피", "k"), ("분식", "r"), ("김밥", "r"), ("삼겹살", "r"), ("국밥", "r"), ("칼국수", "r"), ("치킨", "y"), ("호프", "y"), ("횟집", "b"), ("냉면", "b"), ("떡볶이", "r"), ("베이커리", "o"), ("꽃집", "g"), ("세탁소", "b"), ("미용실", "p"), ("헤어", "p"), ("네일", "p"), ("문구", "y"), ("서점", "g"), ("안경", "k"), ("부동산", "b"), ("공인중개사", "b"), ("수학학원", "b"), ("영어학원", "r"), ("태권도", "b"), ("피아노", "p"), ("독서실", "g"), ("PC방", "k"), ("노래연습장", "p"), ("당구장", "g"), ("편의점", "g"), ("마트", "r"), ("정육점", "r"), ("철물", "k"), ("인테리어", "o"), ("자전거", "g"), ("휴대폰", "b"), ("스터디카페", "k"), ("필라테스", "p"), ("동물병원", "g"), ("반찬", "o"), ("족발보쌈", "r"), ("곱창", "r"), ("돈까스", "o"), ("초밥", "b"), ("쌀국수", "g"), ("마라탕", "r"), ("파스타", "o")]
H = dict(g=.38, b=.60, r=.01, y=.13, o=.07, p=.86, k=0)
used = set()
def shop():
    while True:
        a, (t, k) = R.choice(P), R.choice(T); n = f"{a} {t}" if len(a+t) > 5 else a+t
        if n not in used: used.add(n); return n, k
def pal(k):
    h = (H[k]+R.uniform(-.03, .03)) % 1; s = 0 if k == "k" else R.uniform(.6, .9); m = R.random()
    rgb = lambda h, s, v: tuple(int(255*c) for c in colorsys.hsv_to_rgb(h, s, v))
    if m < .45: return rgb(h, s, R.uniform(.3, .75) if k != "k" else R.uniform(.06, .2)), (250, 250, 245)
    if m < .85: return (244, 243, 238), rgb(h, max(s, 0), R.uniform(.35, .7) if k != "k" else .1)
    return rgb((h+.5) % 1, .3, .16), rgb(h, .3 if s else 0, .98)
S = 2; im = Image.new("RGB", (2048*S, 2048*S), (30, 30, 32)); d = ImageDraw.Draw(im)
def fit(s, w, hmax, wt):
    z = hmax
    while z > 8:
        f = ft(wt, z); b = f.getbbox(s)
        if b[2]-b[0] <= w: return f, b
        z -= 2
    return f, b
for i in range(184):
    x, y = i % 8*256*S, i//8*64*S; n, k = shop(); bg, fg = pal(k); d.rectangle([x, y, x+256*S-1, y+64*S-1], fill=bg)
    if i % 8 == 7 and R.random() < .8: n = "임대 문의"; d.rectangle([x, y, x+256*S-1, y+64*S-1], fill=(250, 250, 250)); fg = (190, 20, 20)
    if R.random() < .3: d.rectangle([x, y, x+5*S, y+64*S-1], fill=fg); 
    sub = R.random() < .45; f, b = fit(n, 226*S, (40 if sub else 50)*S, R.choice(["ExtraBold", "SemiBold", "ExtraBold"]))
    d.text((x+128*S-(b[2]+b[0])/2, y+(26 if sub else 32)*S-(b[3]+b[1])/2), n, font=f, fill=fg)
    if sub:
        t = R.choice(["2F  ·  주차 가능", "since "+str(R.randint(1978, 2024)), "예약 환영", "포장 · 배달", "24시간", "연중무휴", "상담 환영", "3층 · 엘리베이터"]); f = ft("SemiBold", 11*S); b = f.getbbox(t); d.text((x+128*S-b[2]/2, y+48*S), t, font=f, fill=fg)
d.rectangle([0, 23*64*S, 2048*S, 24*64*S-1], fill=(0, 0, 0))
for i in range(10):
    f = ft("ExtraBold", 62*S); b = f.getbbox(str(i)); d.text((i*64*S+32*S-(b[2]+b[0])/2, 23*64*S+32*S-(b[3]+b[1])/2), str(i), font=f, fill=(255, 255, 255))
for i in range(64):
    x, y = i % 32*64*S, (1536+i//32*256)*S; n, k = next((a.replace(" ", ""), b) for a, b in iter(shop, None) if len(a.replace(" ", "")) <= 6); bg, fg = pal(k); d.rectangle([x, y, x+64*S-1, y+256*S-1], fill=bg); m = len(n); z = min(50, int(236/m)); f = ft("ExtraBold", z*S)
    for j, c in enumerate(n): b = f.getbbox(c); d.text((x+32*S-(b[2]+b[0])/2, y+128*S+(j-m/2+.5)*z*1.04*S-(b[3]+b[1])/2), c, font=f, fill=fg)
im.resize((2048, 2048), Image.LANCZOS).save(O+"signs.jpg", quality=92)
# --- 나뭇잎: R 밝기, G 줄기 여부, B 색 변화, A 투명 ---
N = 512; A = Image.new("RGBA", (N*4*2, N*2), (128, 0, 128, 0)); q = np.random.default_rng(5)
def leaf(d, x, y, a, l, w, v, h):
    c, s = math.cos(a), math.sin(a); pt = [(0, 0), (.25, .8), (.55, 1), (.85, .5), (1, 0), (.85, -.5), (.55, -1), (.25, -.8)]; d.polygon([(x+p*l*c-o*w*s, y+p*l*s+o*w*c) for p, o in pt], fill=(int(v*255), 0, int(h*255), 255))
    d.line([(x, y), (x+l*c, y+l*s)], fill=(int(min(v*1.25, 1)*255), 0, int(h*255), 255), width=2)
def tile(ix, iy, fn, w=N*2, h=N):
    t = Image.new("RGBA", (w, h), (110, 0, 128, 0)); fn(ImageDraw.Draw(t), w, h); A.paste(t, (ix, iy))
def broad(d, w, h):
    for b in range(11):
        a = b/11*math.tau+q.random()*.5; r = min(w, h)*(.26+.17*q.random()); ex, ey = w/2+math.cos(a)*r*w/h*.98, h/2+math.sin(a)*r; d.line([(w/2, h/2), (ex, ey)], fill=(90, 255, 128, 255), width=5)
        for k in range(80):
            t = .12+.9*k/38; s = q.normal(0, 16, 2); leaf(d, w/2+(ex-w/2)*t+s[0]*2, h/2+(ey-h/2)*t+s[1], q.random()*math.tau, 40+26*q.random(), 13+6*q.random(), .38+.5*q.random(), q.random())
def pine(d, w, h):
    for b in range(11):
        a = b/11*math.tau+q.random()*.4; r = min(w, h)*(.3+.14*q.random()); ex, ey = w/2+math.cos(a)*r*w/h*.95, h/2+math.sin(a)*r; d.line([(w/2, h/2), (ex, ey)], fill=(80, 255, 128, 255), width=6)
        for k in range(110):
            t = .1+.92*q.random(); x, y = w/2+(ex-w/2)*t, h/2+(ey-h/2)*t; an = a+q.normal(0, .8); l = 34+24*q.random(); v = .35+.5*q.random(); d.line([(x, y), (x+math.cos(an)*l*1.6, y+math.sin(an)*l)], fill=(int(v*255), 0, int(q.random()*255), 255), width=3)
def ibroad(d, w, h):
    d.line([(w/2, h), (w/2, h*.5)], fill=(80, 255, 128, 255), width=int(w*.05))
    for k in range(2600):
        a = q.random()*math.tau; r = math.sqrt(q.random()); x, y = w/2+math.cos(a)*r*w*.45*(1+.1*math.sin(a*5)), h*.40+math.sin(a)*r*h*.37; v = .30+.5*(1-(y/h)/.8)+.16*q.random()-(.1 if x > w/2 else 0); leaf(d, x, y, q.random()*math.tau, 26, 9, min(max(v, .1), 1), q.random())
def ipine(d, w, h):
    d.line([(w/2, h), (w*.52, h*.1)], fill=(80, 255, 128, 255), width=int(w*.035))
    for c in range(9):
        cy = h*(.08+.68*c/8); rw = w*(.14+.30*(c/8)**.7); cx = w/2+q.normal(0, .05)*w
        for k in range(1300): x = cx+q.uniform(-1, 1)*rw*(.6+.4*q.random()); y = cy+q.normal(0, .42)*h*.07; v = .3+.35*q.random()+.3*max(0, (cy-y)/(h*.07)); an = q.random()*math.tau; d.line([(x, y), (x+math.cos(an)*22, y+math.sin(an)*13)], fill=(int(min(v, 1)*255), 0, int(q.random()*255), 255), width=3)
for i in (0, 1): tile(0, i*N, broad); tile(N*2, i*N, pine)
tile(N*4, 0, ibroad, N*2, N*2); tile(N*6, 0, ipine, N*2, N*2)
A = A.resize((2048, 512), Image.LANCZOS); a = np.asarray(A).copy()
# 투명한 곳의 색을 주변 잎 색으로 채워 테두리가 어두워지지 않게
b = np.asarray(Image.fromarray(a).filter(ImageFilter.BoxBlur(6))).copy(); m = a[..., 3] < 20; a[m, :3] = (130, 0, 128); Image.fromarray(a).save(O+"leaves.png")
