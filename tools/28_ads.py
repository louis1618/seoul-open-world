"""정류장 광고판의 포스터 → assets/textures/ads.jpg (4x2 칸, 한 칸 384x576).
그림은 이 게임에서 찍은 서울 풍경(geo-raw/ads/p*.png)과 메뉴 배너에 쓴 CC0 음식 사진(posters.jpg)뿐이다. 실제 광고와 상표는 싣지 않는다."""
from PIL import Image, ImageDraw, ImageFont, ImageEnhance, ImageFilter
import numpy as np
R = "/home/user/geo-raw/ads/"; G = "/home/user/geo-raw/font/g/"; P = "/home/user/geo-raw/font/package/dist/public/static/alternative/Pretendard-"; A = "/home/user/seoul-open-world/assets/textures/"
W, H = 768, 1152
f = lambda n, s: ImageFont.truetype(P+n+".ttf" if "/" not in n else G+n[1:], s)
def shot(n, s=1.08):
    im = Image.open(R+n+".png").convert("RGB"); k = max(W/im.width, H/im.height); im = im.resize((round(im.width*k), round(im.height*k)), Image.LANCZOS)
    x, y = (im.width-W)//2, (im.height-H)//2; return ImageEnhance.Color(im.crop((x, y, x+W, y+H))).enhance(s)
def fade(im, top=0.0, bottom=0.0, c=(8, 12, 22), t=.34):
    a = np.asarray(im).astype(float); y = np.linspace(0, 1, H)[:, None, None]; k = np.maximum(top*np.clip(1-y/t, 0, 1), bottom*np.clip((y-1+t)/t, 0, 1)); return Image.fromarray((a*(1-k)+np.array(c)*k).astype("uint8"))
def text(im, x, y, s, font, fill=(255, 255, 255), anchor="la", gap=1.22):
    d = ImageDraw.Draw(im)
    for i, l in enumerate(s.split("\n")): d.text((x, y+i*font.size*gap), l, font=font, fill=fill, anchor=anchor)
def grad(a, b): y = np.linspace(0, 1, H)[:, None, None]; return Image.fromarray(np.broadcast_to(np.array(a)*(1-y)+np.array(b)*y, (H, W, 3)).astype("uint8").copy())
def tower():
    im = fade(shot("p1"), .75, .55); text(im, 56, 70, "밤에 더\n빛나는 서울", f("Bold", 96)); text(im, 56, 330, "남산에서 만나는 서울의 야경", f("Medium", 36), (235, 225, 205)); text(im, 56, H-84, "서울 야경 여행", f("SemiBold", 34)); return im
def palace():
    im = fade(shot("p2"), 0, .35); text(im, W/2, 78, "고궁 산책", f("/songmyung_SongMyung-Regular.ttf" if False else "Bold", 104), (255, 255, 255), "ma"); text(im, W/2, 215, "봄날, 경복궁 한 바퀴", f("Medium", 40), (255, 255, 255), "ma"); return im
def river():
    im = fade(shot("p3"), .25, .72, (20, 14, 26)); text(im, 56, H-330, "한강에서\n쉬어 가요", f("Bold", 92)); text(im, 56, H-92, "해 질 녘, 강바람이 가장 좋은 시간", f("Medium", 34), (255, 226, 190)); return im
def walk():
    im = Image.new("RGB", (W, H), (250, 247, 238)); s = shot("p4", 1.12).crop((0, 190, W, 990)); im.paste(s, (0, 0)); d = ImageDraw.Draw(im); d.rectangle((0, 800, W, H), fill=(250, 247, 238)); d.rectangle((56, 850, 120, 858), fill=(214, 120, 28))
    text(im, 56, 884, "걷기 좋은 도시, 서울", f("Bold", 66), (42, 36, 30)); text(im, 56, 984, "가까운 거리는 걸어서.\n가을 길이 기다립니다.", f("Medium", 38), (96, 86, 74)); return im
def food():
    im = Image.open(A+"posters.jpg").convert("RGB").crop((1536, 0, 2048, 512)).crop((90, 0, 390, 371)).resize((W, 949), Image.LANCZOS); o = Image.new("RGB", (W, H), (196, 24, 26)); o.paste(im, (0, H-949)); d = ImageDraw.Draw(o); d.polygon([(0, 0), (W, 0), (W, 250), (0, 330)], fill=(196, 24, 26))
    d.text((W/2, 60), "오늘은", font=f("Bold", 58), fill=(255, 226, 90), anchor="ma"); d.text((W/2, 128), "매콤한 떡볶이", font=f("Black" if False else "Bold", 104), fill=(255, 255, 255), anchor="ma"); return o
def buslane():
    im = fade(shot("p7"), .0, .0); o = Image.new("RGB", (W, H), (18, 72, 158)); o.paste(im.crop((0, 300, W, 960)), (0, 492)); text(o, 56, 70, "버스전용차로,\n모두의 약속", f("Bold", 100)); text(o, 56, 340, "비어 보여도 잠시만 참아 주세요.\n먼저 가야 할 사람이 많이 타고 있습니다.", f("Medium", 36), (200, 220, 250), gap=1.4); return o
def night():
    im = fade(shot("p6"), .78, .30); text(im, W/2, 86, "광화문의 밤", f("Bold", 104), (255, 236, 200), "ma"); text(im, W/2, 226, "불 켜진 옛 문 앞에서", f("Medium", 40), (240, 220, 190), "ma"); return im
def concert():
    im = grad((250, 210, 120), (226, 92, 60)); d = ImageDraw.Draw(im, "RGBA"); rng = np.random.default_rng(4)
    for i in range(5): y = 560+i*34; d.line((0, y, W, y), fill=(255, 250, 235, 210), width=4)
    for i, (x, y, r, up) in enumerate([(120, 662, 34, 1), (250, 600, 34, 1), (380, 628, 34, 1), (500, 560, 34, 0), (640, 594, 34, 0)]):
        c = [(40, 38, 60), (255, 250, 240), (40, 38, 60), (150, 30, 50), (40, 38, 60)][i]; d.ellipse((x-r*1.25, y-r*.9, x+r*1.25, y+r*.9), fill=c); d.line((x+r*1.15, y, x+r*1.15, y-190) if up else (x-r*1.15, y, x-r*1.15, y+190), fill=c, width=10)
    text(im, 56, 80, "가을밤\n야외 음악회", f("Bold", 112), (46, 30, 44)); text(im, 56, H-210, "누구나 무료\n돗자리와 겉옷을 챙겨 오세요", f("SemiBold", 42), (255, 246, 232), gap=1.35); return im
o = Image.new("RGB", (384*4, 576*2))
for i, k in enumerate([tower, palace, river, walk, food, buslane, night, concert]): o.paste(k().resize((384, 576), Image.LANCZOS), (i % 4*384, i//4*576))
o.save(A+"ads.jpg", quality=90); print(o.size)
