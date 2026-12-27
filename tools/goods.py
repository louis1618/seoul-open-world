"""가게 물건의 포장지와 벽에 붙는 그림 네 장(각 512 x 512). 상표 없이 품목 이름만 적는다. 음식 사진은 간판과 같은 자유 이용 사진(docs/참고 사진.txt)."""
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
R = "/home/user/seoul-open-world/"; N = 512
F = lambda s, w="SemiBold": ImageFont.truetype(f"{R}assets/fonts/Pretendard-{w}.ttf", s)
Z = 4   # 네 배로 그려 줄인다
def cell(w, h): im = Image.new("RGB", (w*Z, h*Z)); return im, ImageDraw.Draw(im)
def grad(w, h, a, b, turn=False):
    t = np.linspace(0, 1, (w if turn else h)*Z)[None, :, None] if turn else np.linspace(0, 1, h*Z)[:, None, None]; a, b = np.array(a), np.array(b); return Image.fromarray(np.broadcast_to((a*(1-t)+b*t), (h*Z, w*Z, 3)).astype("u1").copy())
def mid(d, x, y, t, f, c, s=0, sc=None): d.text((x, y), t, font=f, fill=c, anchor="mm", stroke_width=s, stroke_fill=sc)
FOOD = Image.open(R+"assets/textures/posters.jpg").convert("RGB"); PH = [FOOD.crop((x*512+60, y*512+(110 if k else 60), x*512+452, y*512+(400 if k else 380))) for y in range(4) for x in range(4) for k in [(x+y) % 2]]

def bags():
    """봉지 과자, 라면, 상자 과자 16칸 (128 x 128)"""
    L = [("감자칩", (240,190,30), (214,120,16), "chip"), ("새우맛칩", (214,40,40), (150,16,24), "chip"), ("초코과자", (92,48,28), (52,24,14), "ring"), ("고구마칩", (150,70,140), (96,34,92), "chip"), ("매운라면", (206,26,30), (120,8,14), "bowl"), ("해물라면", (28,96,170), (12,48,110), "bowl"), ("옥수수콘", (250,214,60), (236,160,20), "dot"), ("김부각", (24,70,50), (10,38,28), "leaf"),
         ("쌀과자", (240,236,224), (214,204,180), "ring"), ("버터쿠키", (232,196,120), (190,130,60), "ring"), ("젤리", (236,80,130), (180,30,90), "dot"), ("견과", (120,84,50), (76,48,26), "dot"), ("치즈볼", (250,150,30), (224,96,10), "dot"), ("누룽지", (206,168,110), (150,108,60), "chip"), ("딸기웨하스", (246,170,186), (222,96,130), "ring"), ("녹차과자", (120,160,70), (66,104,34), "leaf")]
    out = Image.new("RGB", (N, N)); r = np.random.default_rng(4)
    for i, (t, a, b, k) in enumerate(L):
        im = grad(128, 128, a, b); d = ImageDraw.Draw(im); W = 128*Z
        for _ in range(26):
            x, y, s = r.uniform(0, W), r.uniform(W*.44, W), r.uniform(16, 34); c = {"chip": (244,206,110), "ring": (190,130,70), "bowl": (238,120,40), "dot": (250,220,130), "leaf": (90,130,50)}[k]; c = tuple(int(v*r.uniform(.8, 1.08)) if v*1.08 < 255 else 250 for v in c)
            if k == "ring": d.ellipse([x-s, y-s, x+s, y+s], outline=c, width=int(s*.55))
            else: d.ellipse([x-s, y-s*.62, x+s, y+s*.62], fill=c, outline=tuple(int(v*.7) for v in c), width=3)
        if k == "bowl": q = PH[[4, 9][i % 2]].resize((int(W*.86), int(W*.5))); im.paste(q, (int(W*.07), int(W*.48)))
        d.rounded_rectangle([W*.08, W*.12, W*.92, W*.42], 24, fill=(252,250,244) if sum(a) < 520 else (150,24,30)); mid(d, W/2, W*.27, t, F(96 if len(t) < 4 else 80, "ExtraBold"), tuple(int(v*.7) for v in b) if sum(a) < 520 else (255,250,240)); d.rectangle([0, 0, W, W*.05], fill=(210,210,206)); d.rectangle([0, W*.95, W, W], fill=(200,200,196)); mid(d, W*.80, W*.88, "120g", F(36), (250,250,250))
        out.paste(im.resize((128, 128), Image.LANCZOS), (i % 4*128, i//4*128))
    return out
def drinks():
    """병과 캔 32칸 (64 x 128): 위아래로 뚜껑과 몸통을 함께 그린다"""
    L = [("생수", (214,232,244), (120,180,224)), ("녹차", (60,120,50), (30,76,28)), ("보리차", (170,110,50), (110,62,24)), ("우유", (246,248,250), (40,110,200)), ("커피", (70,42,28), (34,20,14)), ("탄산", (200,20,34), (130,8,18)), ("사이다", (30,140,80), (10,90,50)), ("오렌지", (250,150,20), (226,100,10)), ("포도", (100,40,120), (60,18,80)), ("복숭아", (250,190,160), (236,130,110)), ("이온음료", (40,110,220), (240,246,250)), ("두유", (236,222,190), (150,100,50)), ("맥주", (232,196,80), (250,250,244)), ("소주", (40,140,90), (18,96,58)), ("막걸리", (244,240,226), (190,180,150)), ("식혜", (230,200,130), (180,130,60))]
    out = Image.new("RGB", (N, N))
    for i in range(32):
        t, a, b = L[i % 16]; can = i >= 16; im = grad(64, 128, a, a if can else tuple(int(v*.85) for v in a)); d = ImageDraw.Draw(im); W, H = 64*Z, 128*Z
        if can: d.rectangle([0, 0, W, H*.07], fill=(196,198,200)); d.rectangle([0, H*.94, W, H], fill=(186,188,190)); d.polygon([(0, H*.60), (W, H*.42), (W, H*.62), (0, H*.80)], fill=b)
        else: d.rectangle([0, 0, W, H*.10], fill=(245,245,245) if sum(b) > 500 else b); d.rectangle([0, H*.34, W, H*.78], fill=b if sum(b) < 640 else (250,250,250)); d.rectangle([0, H*.34, W, H*.36], fill=(250,246,236))
        dark = sum(b if not can else a) < 480
        for j, ch in enumerate(t if len(t) < 4 else t[:2]): mid(d, W/2, H*((.46 if len(t) < 3 else .42)+.13*j), ch, F(72, "ExtraBold"), (252,250,246) if dark else (40,44,60), 3, (0,0,0) if dark and can else None)
        k = np.linspace(-1, 1, W); sh = (1-.45*np.abs(k)**3+.20*np.exp(-((k+.35)/.12)**2))[None, :, None]; im = Image.fromarray(np.clip(np.asarray(im)*sh, 0, 255).astype("u1")); out.paste(im.resize((64, 128), Image.LANCZOS), (i % 8*64, i//8*128))
    return out
def posters():
    """벽에 붙는 그림 16칸: 음식 사진 차림표, 글씨 차림표, 포스터, 달력, 지도"""
    out = Image.new("RGB", (N, N)); W = 128*Z; r = np.random.default_rng(9)
    M = [("김치찌개", "9,000"), ("된장찌개", "9,000"), ("제육볶음", "10,000"), ("비빔밥", "9,500"), ("칼국수", "9,000"), ("파전", "15,000"), ("공기밥", "1,000")]; K = [("아메리카노", "4,500"), ("카페라떼", "5,000"), ("바닐라라떼", "5,500"), ("카푸치노", "5,000"), ("콜드브루", "5,000"), ("유자차", "5,500"), ("녹차라떼", "5,800")]; B = [("커트", "20,000"), ("펌", "80,000~"), ("염색", "70,000~"), ("클리닉", "50,000"), ("드라이", "20,000"), ("두피관리", "60,000"), ("앞머리", "5,000")]
    def menu(L, bg, ink, t, hot): 
        im, d = cell(128, 128); d.rectangle([0, 0, W, W], fill=bg); mid(d, W/2, W*.10, t, F(58, "ExtraBold"), hot)
        for j, (a, b) in enumerate(L): y = W*(.24+.105*j); d.text((W*.08, y), a, font=F(40), fill=ink, anchor="lm"); d.text((W*.92, y), b, font=F(38), fill=ink, anchor="rm")
        return im
    def shot(i, t, c=(190,20,30)): im = PH[i].resize((W, W)); d = ImageDraw.Draw(im); d.rectangle([0, W*.78, W, W], fill=c); mid(d, W/2, W*.885, t, F(74, "ExtraBold"), (255,250,236)); return im
    def art(k):
        im = grad(128, 128, *[((236,226,208), (206,186,160)), ((40,60,80), (120,140,150)), ((244,238,230), (230,190,170)), ((226,232,236), (150,176,196))][k]); d = ImageDraw.Draw(im)
        for _ in range(9): x, y, s = r.uniform(0, W), r.uniform(0, W), r.uniform(40, 150); c = [(188,96,60), (236,214,180), (120,140,96), (214,90,80), (60,80,110)][int(r.integers(5))]; (d.ellipse if r.random() < .6 else d.rectangle)([x-s, y-s, x+s, y+s*.8], fill=c)
        im = im.filter(ImageFilter.GaussianBlur(2)); return im
    def cal(): im, d = cell(128, 128); d.rectangle([0, 0, W, W], fill=(248,247,243)); mid(d, W/2, W*.13, "10월", F(80, "ExtraBold"), (190,30,34)); [mid(d, W*(.10+.133*(j % 7)), W*(.32+.13*(j//7)), str(j+1), F(34), (200,40,40) if j % 7 == 0 else (50,60,150) if j % 7 == 6 else (40,40,44)) for j in range(31)]; return im
    def maps(): 
        im, d = cell(128, 128); d.rectangle([0, 0, W, W], fill=(236,232,218)); d.line([(0, W*.7), (W*.4, W*.58), (W, W*.76)], fill=(150,190,216), width=46)
        for _ in range(16): a = r.uniform(0, W, 2); b = r.uniform(0, W, 2); d.line([tuple(a), tuple(b)], fill=[(250,214,110), (255,255,255), (240,160,120)][int(r.integers(3))], width=int(r.integers(5, 14)))
        return im
    def ad(t, u, a, b, ink): im = grad(128, 128, a, b); d = ImageDraw.Draw(im); mid(d, W/2, W*.30, t, F(84, "ExtraBold"), ink); mid(d, W/2, W*.46, u, F(46), ink); d.ellipse([W*.30, W*.56, W*.70, W*.96], fill=tuple(int(v*.6+90) for v in b)); return im
    A = [shot(0, "치즈 떡볶이"), shot(5, "삼겹살"), shot(8, "볶음 요리", (30,70,40)), shot(14, "수제 피자", (30,30,34)), menu(M, (250,246,232), (40,30,24), "차 림 표", (180,24,28)), menu(K, (30,30,30), (240,234,220), "MENU", (250,200,110)), menu(B, (250,250,250), (50,50,56), "시술 가격", (150,60,90)), menu(M[::-1], (120,20,24), (255,244,214), "오늘의 식사", (255,214,90)),
         art(0), art(1), art(2), art(3), cal(), maps(), ad("신제품", "지금 만나보세요", (246,240,250), (200,170,226), (90,50,130)), ad("SALE", "전 품목 할인", (220,30,40), (150,10,24), (255,250,240))]
    for i, im in enumerate(A): out.paste(im.resize((128, 128), Image.LANCZOS), (i % 4*128, i//4*128))
    return out
def stuff():
    """0 흰 바탕 1 나무 2 밝은 나무 3 천(직물) 4 책등 5 담뱃갑 6 약 상자 7 화장품 8 흰 타일 9 짙은 나무 10 콘크리트 11 개어 놓은 옷 12 책등2 13 계산기 화면 14 벽돌 15 전자 화면"""
    out = Image.new("RGB", (N, N), (255, 255, 255)); r = np.random.default_rng(6); W = 128*Z; T = R+"assets/textures/"
    def put(i, im): out.paste(im.resize((128, 128), Image.LANCZOS), (i % 4*128, i//4*128))
    def wood(a, n): 
        im = np.zeros((W, W, 3)); w = W//n
        for j in range(n): x = np.linspace(0, 6, W); y = np.linspace(0, 1, w); g = np.sin(18*y[:, None]+2.2*np.sin(x*r.uniform(.6, 1.4)+r.uniform(0, 6))[None]+r.uniform(0, 6))*.06+r.normal(0, .018, (w, W)); im[j*w:(j+1)*w] = np.array(a)*(r.uniform(.84, 1.1)+g)[..., None]; im[j*w:j*w+5] *= .55
        return Image.fromarray(np.clip(im, 0, 255).astype("u1"))
    def rows(n, m, f): 
        im, d = cell(128, 128)
        for a in range(n):
            x = 0
            while x < W: w = f(d, a, x, W/n, r) if m == 0 else m; x += w
        return im
    def book(d, a, x, h, r): w = r.uniform(20, 46); c = tuple(int(v) for v in r.choice([(150,40,36), (30,60,110), (220,210,190), (40,90,70), (200,150,60), (60,60,66), (236,234,228), (120,80,110)])); t = r.uniform(.02, .16)*h; d.rectangle([x, a*h, x+w, (a+1)*h], fill=(36,30,26)); d.rectangle([x+1, a*h+t, x+w-2, (a+1)*h-5], fill=c); d.rectangle([x+w*.3, a*h+h*.35, x+w*.7, a*h+h*.75], fill=tuple(int(v*.6+90) for v in c)); return w
    def smoke(d, a, x, h, r): w = W/14; c = tuple(int(v) for v in r.choice([(236,236,234), (30,50,120), (180,30,36), (40,40,44), (210,180,90), (60,130,150)])); d.rectangle([x+2, a*h+8, x+w-2, (a+1)*h-10], fill=c); d.rectangle([x+2, a*h+h*.55, x+w-2, (a+1)*h-10], fill=(70,60,56)); d.rectangle([x, (a+1)*h-8, x+w, (a+1)*h], fill=(200,200,200)); return w
    def pill(d, a, x, h, r): w = r.uniform(.8, 1.5)*W/9; c = tuple(int(v) for v in r.choice([(250,250,250), (240,248,250), (252,246,230)])); k = tuple(int(v) for v in r.choice([(30,120,190), (220,60,60), (50,150,90), (240,150,40), (120,80,160)])); t = h*r.uniform(.12, .4); d.rectangle([x, a*h, x+w, (a+1)*h], fill=(206,208,206)); d.rectangle([x+3, a*h+t, x+w-3, (a+1)*h-9], fill=c); d.rectangle([x+3, a*h+h*.62, x+w-3, a*h+h*.80], fill=k); d.rectangle([x+10, a*h+h*.48, x+w-14, a*h+h*.53], fill=(80,80,90)); return w
    def cos(d, a, x, h, r): w = r.uniform(.6, 1.2)*W/11; c = tuple(int(v) for v in r.choice([(246,214,214), (236,232,224), (190,150,130), (224,190,110), (150,180,170), (60,50,60)])); t = h*r.uniform(.15, .5); d.rectangle([x, a*h, x+w, (a+1)*h], fill=(246,240,236)); d.rounded_rectangle([x+4, a*h+t, x+w-4, (a+1)*h-9], 6, fill=c); d.rectangle([x+w*.35, a*h+t-18, x+w*.65, a*h+t], fill=(210,180,120)); return w
    def fold(d, a, x, h, r):
        w = W/3; d.rectangle([x, a*h, x+w, (a+1)*h], fill=(214,204,190)); y = (a+1)*h-6
        for _ in range(int(r.integers(3, 6))): c = tuple(int(v) for v in r.choice([(40,46,60), (210,204,192), (120,90,70), (170,60,60), (90,110,90), (240,238,232), (70,90,130)])); d.rounded_rectangle([x+10, y-h*.15, x+w-10, y], 8, fill=c); d.line([(x+14, y-h*.07), (x+w-14, y-h*.08)], fill=tuple(int(v*.7) for v in c), width=4); y -= h*.155
        return w
    put(1, wood((150, 100, 62), 6)); put(2, wood((206, 172, 128), 6)); q = r.normal(0, 9, (W, W, 3)).mean(2)[..., None]; g = 6*np.sin(np.arange(W)*1.2)[None, :, None]+6*np.sin(np.arange(W)*1.2)[:, None, None]; put(3, Image.fromarray(np.clip(214+q+g, 0, 255).astype("u1").repeat(3, 2))); put(4, rows(4, 0, book)); put(5, rows(6, 0, smoke)); put(6, rows(5, 0, pill)); put(7, rows(5, 0, cos))
    im, d = cell(128, 128); d.rectangle([0, 0, W, W], fill=(236,236,232)); [(d.line([(0, k*W/4), (W, k*W/4)], fill=(188,186,180), width=5), d.line([(k*W/4, 0), (k*W/4, W)], fill=(188,186,180), width=5)) for k in range(5)]; put(8, im); put(9, wood((84, 54, 36), 6)); put(10, Image.open(T+"g10_c.jpg").convert("RGB").resize((W, W)).point(lambda v: min(int(v*1.9), 255))); put(11, rows(3, 0, fold)); put(12, rows(4, 0, book))
    im, d = cell(128, 128); d.rectangle([0, 0, W, W], fill=(24,50,90)); [d.rounded_rectangle([W*(.04+.24*i), W*(.30+.22*j), W*(.24+.24*i), W*(.48+.22*j)], 10, fill=[(230,120,60), (60,150,200), (236,200,80), (110,180,110)][(i+j*2) % 4]) for i in range(4) for j in range(3)]; mid(d, W/2, W*.14, "합계  12,500원", F(60), (250,250,250)); put(13, im)
    im, d = cell(128, 128); d.rectangle([0, 0, W, W], fill=(150,140,128)); 
    for j in range(8):
        for i in range(-1, 4): c = np.array((150,74,52))*r.uniform(.72, 1.15); x = (i+(j % 2)*.5)*W/3; d.rectangle([x+5, j*W/8+5, x+W/3-5, (j+1)*W/8-5], fill=tuple(int(v) for v in c))
    put(14, im.filter(ImageFilter.GaussianBlur(1.5))); im = grad(128, 128, (30,60,140), (210,90,160)); d = ImageDraw.Draw(im); [d.rounded_rectangle([W*(.1+.22*i), W*(.2+.2*j), W*(.24+.22*i), W*(.34+.2*j)], 14, fill=(250,250,250)) for i in range(4) for j in range(3)]; put(15, im)
    return out
def sheets(): return [np.asarray(f()) for f in (bags, drinks, posters, stuff)]
if __name__ == "__main__":
    import sys; o = Image.new("RGB", (1024, 1024)); [o.paste(Image.fromarray(a), (i % 2*512, i//2*512)) for i, a in enumerate(sheets())]; o.save(sys.argv[1], quality=92)
