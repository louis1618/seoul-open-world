"""계기판·버튼 그림판 → assets/textures/dash.png (2048×2048).
색은 그대로 쓰고, 알파는 인쇄된 자리(밤에 뒤에서 비치는 자리)를 뜻한다. 자리표는 ICON으로 cabin.py와 함께 쓴다."""
import math, sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
A = Path(__file__).resolve().parent.parent / "assets"
N, Q = 2048, 3
# 이름: (칸 x, 칸 y, 칸 너비). 칸은 64픽셀, 아이콘판은 (1024,128)에서 시작한다
ROWS = [
    ["auto:2", "ac", "off", "front", "rear", "fan_up", "fan_dn", "recirc", "hazard", "mode", "sync:2", "temp_up", "temp_dn", "seat_h"],
    ["seat_v", "map:2", "nav:2", "media:2", "setup:2", "radio:2", "star", "vol", "tune:2"],
    ["phone", "voice", "vol_up", "vol_dn", "next", "prev", "mute", "cruise", "res", "set", "lane", "dist", "ok", "back", "wheel_h", "menu"],
    ["win", "win_lock", "lock", "unlock", "mirror", "fold", "light_o", "light_l", "light_h", "fog", "trunk", "usb", "volt", "sock", "parkb", "hold:1"],
    ["prnd:4", "start:2", "drive:2", "airbag:4", "m1", "m2", "mset", "sos"],
    ["mist", "woff", "int", "lo", "hi", "wash", "washr", "arr_l", "arr_r", "belt", "batt", "oil", "engine", "abs", "tpms", "brake"],
    ["lamp_l", "lamp_r", "sunroof", "mic", "pab:4", "etc:3", "rec", "park_s", "cam", "esc", "eco:1"],
]
ICON = {}
for j, r in enumerate(ROWS):
    x = 0
    for n in r:
        k, _, w = n.partition(":"); w = int(w or 1); ICON[k] = (x, j, w); x += w
    assert x <= 16, (j, x)
def uv(name, pad=0.0):
    """아이콘의 그림판 좌표 (u0, v0, u1, v1)"""
    x, y, w = ICON[name]; return ((1024+64*x+pad)/N, (128+64*y+pad)/N, (1024+64*(x+w)-pad)/N, (192+64*y-pad)/N)
def digit_uv(i): return ((1024+64*i)/N, 0, (1088+64*i)/N, 128/N)
PANEL = dict(taxi=(0, 640, 512, 256), card=(512, 640, 256, 256), radio=(0, 384, 512, 256), xpdr=(512, 384, 512, 128), audio=(512, 512, 512, 128), permit=(768, 640, 256, 256), brkr=(0, 896, 1024, 64), plac=(0, 960, 1024, 64), sw=(1024, 640, 1024, 64), trim=(1024, 704, 128, 256), flap=(1152, 704, 128, 256), hipass=(1280, 704, 256, 128), clim=(1536, 704, 512, 128), thr=(1280, 832, 384, 128), mag=(1664, 832, 192, 192), fuel=(1856, 832, 192, 192))
def puv(n): x, y, w, h = PANEL[n]; return (x/N, y/N, (x+w)/N, (y+h)/N)
def gauge_uv(k): x, y = 512*(k % 4), 1024+512*(k//4); return (x/N, y/N, (x+512)/N, (y+512)/N)

def main():
    im = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    font = lambda s, w="SemiBold": ImageFont.truetype(str(A / f"fonts/Pretendard-{w}.ttf"), int(s*Q))
    class Pen:
        """원점을 옮긴 확대 캔버스. 좌표는 완성 크기 기준."""
        def __init__(s, w, h, bg=(0, 0, 0, 0)): s.w, s.h = w, h; s.im = Image.new("RGBA", (w*Q, h*Q), bg); s.d = ImageDraw.Draw(s.im)
        def p(s, *q): return [(x*Q, y*Q) for x, y in q]
        def line(s, *q, w=3, c="#fff", close=False):
            q = list(q)+([q[0]] if close else []); s.d.line(s.p(*q), fill=c, width=int(w*Q), joint="curve")
            for x, y in q: r = w*Q/2-.5; s.d.ellipse([x*Q-r, y*Q-r, x*Q+r, y*Q+r], fill=c)
        def poly(s, *q, c="#fff"): s.d.polygon(s.p(*q), fill=c)
        def arc(s, x, y, r, a, b, w=3, c="#fff"): s.d.arc([(x-r)*Q, (y-r)*Q, (x+r)*Q, (y+r)*Q], a, b, fill=c, width=int(w*Q))
        def disc(s, x, y, r, c="#fff"): s.d.ellipse([(x-r)*Q, (y-r)*Q, (x+r)*Q, (y+r)*Q], fill=c)
        def ring(s, x, y, r, w=3, c="#fff"): s.d.ellipse([(x-r)*Q, (y-r)*Q, (x+r)*Q, (y+r)*Q], outline=c, width=int(w*Q))
        def rect(s, x0, y0, x1, y1, c="#fff", r=0, w=0): s.d.rounded_rectangle([x0*Q, y0*Q, x1*Q, y1*Q], r*Q, fill=None if w else c, outline=c if w else None, width=int(w*Q) if w else 1)
        def text(s, x, y, t, size, c="#fff", w="SemiBold", a="mm"): s.d.text((x*Q, y*Q), t, font=font(size, w), fill=c, anchor=a)
        def out(s, x, y): im.paste(s.im.resize((s.w, s.h), Image.LANCZOS), (x, y))
    pol = lambda x, y, r, deg: (x+r*math.sin(math.radians(deg)), y-r*math.cos(math.radians(deg)))

    # --- 자동차 계기판 바탕 1024×384: 왼쪽 회전수, 오른쪽 속도, 가운데 정보창 ---
    p = Pen(1024, 384, (4, 5, 7, 255)); W, G, C, R = "#f2f5f8", "#7d8894", "#4aa8ff", "#ff3b28"
    for cx, n, step, label, red, big in ((200, 8, 1, "", 6.5, 1), (824, 260, 20, "", 999, 1)):
        for i in range(60): p.arc(cx, 176, 155, 0, 360, .4, "#0a0d12")
        p.ring(cx, 176, 159, 1.6, "#5a6470"); p.ring(cx, 176, 153, 1, "#20262e"); p.disc(cx, 176, 86, "#0a0c10"); p.ring(cx, 176, 87, 1.2, "#39424c")
        a = lambda v: -135+270*v/n
        m = step/5 if n < 10 else step/4
        k = 0
        while k*m <= n+1e-6:
            v = k*m; major = abs(v/step-round(v/step)) < 1e-6; hot = v >= red; q = 147
            p.line(pol(cx, 176, q, a(v)), pol(cx, 176, q-(20 if major else 10), a(v)), w=3.2 if major else 1.5, c=R if hot else (W if major else G)); k += 1
            if major: x, y = pol(cx, 176, 111, a(v)); p.text(x, y, str(int(round(v))), 25 if n < 10 else 17.5, R if hot else W)
        if red < n: p.arc(cx, 176, 151, a(red)-90, a(n)-90, 5, R)
    p.text(200, 226, "×1000", 13, G); p.text(200, 243, "r/min", 15, G); p.text(824, 238, "km/h", 16, G)
    # 연료와 수온 눈금
    for x0, l, r_, ic in ((92, "C", "H", "수온"), (716, "E", "F", "연료")):
        p.rect(x0+20, 360, x0+196, 366, "#2a323b", 3); p.text(x0+6, 363, l, 15, G); p.text(x0+210, 363, r_, 15, G); p.text(x0+108, 347, ic, 12, G)
        for i in range(5): p.line((x0+20+i*44, 370), (x0+20+i*44, 376), w=1.5, c=G)
    p.line((404, 66), (620, 66), w=1.2, c="#303a45"); p.line((404, 300), (620, 300), w=1.2, c="#303a45")
    p.text(512, 176, "km/h", 15, G)
    p.text(430, 318, "주행가능거리", 14, G, a="lm"); p.text(430, 342, "누적거리", 14, G, a="lm"); p.text(596, 318, "486 km", 15, W, a="rm"); p.text(596, 342, "23,418 km", 15, W, a="rm")
    p.out(0, 0)
    # 큰 숫자 (속도, 시각, 온도)
    for i, ch in enumerate("0123456789:.-° ,"): p = Pen(64, 128); p.text(32, 66, ch, 104, w="SemiBold"); p.out(1024+64*i, 0)

    # --- 버튼 아이콘 ---
    def put(name, f): x, y, w = ICON[name]; p = Pen(64*w, 64); f(p, 32*w, 32); p.out(1024+64*x, 128+64*y)
    def T(name, t, s=21, c="#fff"): put(name, lambda p, x, y: p.text(x, y, t, s, c))
    for n, t, s in (("auto", "AUTO", 30), ("ac", "A/C", 25), ("off", "OFF", 24), ("sync", "SYNC", 28), ("map", "MAP", 30), ("nav", "NAV", 30), ("media", "MEDIA", 28), ("setup", "SETUP", 28), ("radio", "RADIO", 28), ("tune", "TUNE", 28), ("mode", "MODE", 18), ("res", "RES+", 21), ("set", "SET−", 21), ("ok", "OK", 26), ("mist", "MIST", 20), ("woff", "OFF", 22), ("int", "INT", 24), ("lo", "LO", 26), ("hi", "HI", 26), ("m1", "1", 32), ("m2", "2", 32), ("mset", "SET", 24), ("sos", "SOS", 26), ("volt", "12V", 26), ("airbag", "SRS AIRBAG", 34), ("abs", "ABS", 22), ("drive", "DRIVE", 28), ("pab", "PASS AIR BAG OFF", 22), ("etc", "하이패스", 36), ("rec", "REC", 24), ("eco", "ECO", 24), ("star", "★", 34)): T(n, t, s)
    T("prnd", "P   R   N   D", 40)
    put("hold", lambda p, x, y: (p.text(x, y-10, "AUTO", 18), p.text(x, y+11, "HOLD", 18)))
    put("start", lambda p, x, y: (p.text(x, y-18, "ENGINE", 15), p.text(x, y+1, "START", 20), p.text(x, y+20, "STOP", 15)))
    def wavy(p, x, y, flip=1):
        for k in (-10, 0, 10): p.line(*[(x+k+3.4*math.sin(t*.9)*flip, y+15-t*3.0) for t in range(0, 9)], w=2.6); p.poly((x+k-4.5, y-9), (x+k+5.5, y-9), (x+k+.5, y-16))
    put("front", lambda p, x, y: (p.line((x-22, y+18), (x-17, y-17), (x+17, y-17), (x+22, y+18), w=2.6, close=True), wavy(p, x, y+2)))
    put("rear", lambda p, x, y: (p.rect(x-21, y-19, x+21, y+19, r=5, w=2.6), wavy(p, x, y+1)))
    def fan(p, x, y, r=13):
        for k in range(4): a = 90*k+20; q = [pol(x, y, r*t, a+45*t*t) for t in (0, .3, .6, .85, 1)]+[pol(x, y, r*t, a+45+18*t) for t in (1, .7, .4)]; p.poly(*q)
        p.disc(x, y, 3.4)
    put("fan_up", lambda p, x, y: (fan(p, x-9, y, 16), p.line((x+17, y-8), (x+17, y+8), w=3), p.line((x+9, y), (x+25, y), w=3))); put("fan_dn", lambda p, x, y: (fan(p, x-9, y, 14), p.line((x+9, y), (x+25, y), w=3)))
    put("recirc", lambda p, x, y: (p.line((x-24, y+12), (x-24, y), (x-14, y-3), (x-6, y-13), (x+12, y-13), (x+20, y-2), (x+24, y), (x+24, y+12), w=2.6), p.arc(x+1, y+5, 9, 120, 400, 2.6), p.poly((x-8, y+7), (x+1, y+13), (x-7, y+18))))
    put("hazard", lambda p, x, y: (p.line((x, y-20), (x+22, y+17), (x-22, y+17), w=3.4, close=True, c="#ff4a35"), p.line((x, y-8), (x+11, y+10), (x-11, y+10), w=2.6, close=True, c="#ff4a35")))
    put("temp_up", lambda p, x, y: p.poly((x-13, y+9), (x+13, y+9), (x, y-12))); put("temp_dn", lambda p, x, y: p.poly((x-13, y-9), (x+13, y-9), (x, y+12)))
    def seat(p, x, y): p.line((x-11, y-19), (x-6, y+9), (x+13, y+9), w=5.5)
    put("seat_h", lambda p, x, y: (seat(p, x-5, y+3), [p.line(*[(x+2+k*8+2.4*math.sin(t), y+4-t*3.2) for t in range(7)], w=2) for k in range(3)])); put("seat_v", lambda p, x, y: (seat(p, x-7, y+3), fan(p, x+11, y-8, 11)))
    put("vol", lambda p, x, y: p.arc(x, y+2, 16, -60, 240, 3.4) or p.line((x, y-18), (x, y-2), w=3.4))
    put("phone", lambda p, x, y: (p.arc(x+15, y-15, 33, 96, 174, 8), p.poly((x-19, y-17), (x-9, y-20), (x-5, y-9), (x-14, y-4)), p.poly((x+17, y+19), (x+20, y+9), (x+9, y+5), (x+4, y+14))))
    put("voice", lambda p, x, y: (p.disc(x-9, y-9, 6), p.poly((x-19, y+18), (x-17, y+3), (x-1, y+3), (x+1, y+18)), [p.arc(x-2, y-5, 8+6*k, -45, 45, 2.6) for k in range(3)]))
    def spk(p, x, y): p.poly((x-16, y-6), (x-8, y-6), (x+1, y-14), (x+1, y+14), (x-8, y+6), (x-16, y+6))
    put("vol_up", lambda p, x, y: (spk(p, x-4, y), p.line((x+7, y), (x+21, y), w=3), p.line((x+14, y-7), (x+14, y+7), w=3))); put("vol_dn", lambda p, x, y: (spk(p, x-4, y), p.line((x+7, y), (x+21, y), w=3))); put("mute", lambda p, x, y: (spk(p, x-4, y), p.line((x+7, y-6), (x+19, y+6), w=3), p.line((x+19, y-6), (x+7, y+6), w=3)))
    put("next", lambda p, x, y: (p.poly((x-14, y-11), (x, y), (x-14, y+11)), p.poly((x, y-11), (x+14, y), (x, y+11)), p.line((x+17, y-10), (x+17, y+10), w=3))); put("prev", lambda p, x, y: (p.poly((x+14, y-11), (x, y), (x+14, y+11)), p.poly((x, y-11), (x-14, y), (x, y+11)), p.line((x-17, y-10), (x-17, y+10), w=3)))
    put("cruise", lambda p, x, y: (p.arc(x, y+4, 19, 170, 370, 3), p.line((x, y+4), (x+10, y-7), w=3.4), p.poly((x+22, y-6), (x+27, y-18), (x+14, y-15)), [p.line(pol(x, y+4, 15, a), pol(x, y+4, 19, a), w=2) for a in (-60, -30, 0, 30)]))
    put("lane", lambda p, x, y: (p.line((x-12, y-16), (x-20, y+16), w=3), p.line((x+12, y-16), (x+20, y+16), w=3), p.ring(x, y+2, 9, 2.8), p.line((x-8, y+2), (x+8, y+2), w=2.4), p.line((x, y+3), (x, y+10), w=2.4)))
    put("dist", lambda p, x, y: (p.rect(x-13, y-19, x+13, y-7, r=4, w=2.6), [p.line((x-14+k*2, y+1+k*7), (x+14-k*2, y+1+k*7), w=2.6) for k in range(3)])); put("back", lambda p, x, y: (p.line((x-12, y-6), (x+8, y-6), (x+14, y+1), (x+8, y+9), (x-6, y+9), w=3), p.poly((x-20, y-6), (x-9, y-14), (x-9, y+2)))); put("menu", lambda p, x, y: [p.line((x-14, y+k), (x+14, y+k), w=3) for k in (-9, 0, 9)])
    put("wheel_h", lambda p, x, y: (p.ring(x-5, y+2, 15, 3), p.line((x-18, y+2), (x+8, y+2), w=2.6), [p.line(*[(x+16+k*7+2*math.sin(t), y+9-t*3) for t in range(6)], w=2) for k in range(2)]))
    put("win", lambda p, x, y: (p.line((x-19, y+15), (x-19, y+2), (x-6, y-15), (x+19, y-15), (x+19, y+15), w=2.8, close=True), p.line((x, y+9), (x, y-6), w=2.8), p.poly((x-6, y-3), (x+6, y-3), (x, y-11)))); put("win_lock", lambda p, x, y: (p.line((x-19, y+15), (x-19, y+2), (x-6, y-15), (x+19, y-15), (x+19, y+15), w=2.8, close=True), p.line((x-12, y+18), (x+14, y-19), w=3)))
    def lock(p, x, y, o): p.rect(x-13, y-2, x+13, y+17, r=3); p.arc(x+(9 if o else 0), y-3, 9, 180, 360, 3.6)
    put("lock", lambda p, x, y: lock(p, x, y, 0)); put("unlock", lambda p, x, y: lock(p, x-5, y, 1)); put("mirror", lambda p, x, y: (p.line((x-20, y-10), (x+15, y-13), (x+18, y+7), (x-17, y+11), w=2.8, close=True), p.line((x+6, y+10), (x+12, y+18), w=4))); put("fold", lambda p, x, y: (p.line((x-17, y-9), (x+8, y-12), (x+10, y+6), (x-14, y+10), w=2.6, close=True), p.arc(x+4, y, 20, -40, 60, 2.6), p.poly((x+8, y+16), (x+20, y+20), (x+18, y+8))))
    def lamp(p, x, y, dy): p.arc(x+2, y, 15, -90, 90, 2.8); p.line((x+2, y-15), (x+2, y+15), w=2.8); [p.line((x-4, y-10+k*6.6), (x-21, y-10+k*6.6+dy), w=2.4) for k in range(4)]
    put("light_l", lambda p, x, y: lamp(p, x, y, 7)); put("light_h", lambda p, x, y: lamp(p, x, y, 0)); put("fog", lambda p, x, y: (lamp(p, x, y, 6), p.line((x-12, y-15), (x-9, y-6), (x-14, y+3), (x-10, y+14), w=2.4))); put("light_o", lambda p, x, y: (p.disc(x-10, y, 7), p.disc(x+10, y, 7), [p.line((x+s*20, y+k), (x+s*26, y+k*1.6), w=2.2) for s in (-1, 1) for k in (-7, 0, 7)]))
    put("trunk", lambda p, x, y: (p.line((x-24, y+10), (x-20, y+1), (x-8, y-2), (x-1, y-10), (x+13, y-10), (x+20, y+10), w=2.8, close=True), p.line((x+13, y-10), (x+22, y-20), w=2.8))); put("usb", lambda p, x, y: (p.line((x-20, y), (x+16, y), w=3), p.poly((x+15, y-6), (x+25, y), (x+15, y+6)), p.disc(x-20, y, 5), p.line((x-9, y), (x-2, y-10), (x+6, y-10), w=2.6), p.disc(x+7, y-10, 3.4), p.line((x-4, y), (x+3, y+10), (x+9, y+10), w=2.6), p.rect(x+8, y+7, x+14, y+13)))
    put("sock", lambda p, x, y: (p.rect(x-9, y-14, x+9, y+3, r=3, w=3), p.line((x-4, y-14), (x-4, y-21), w=3), p.line((x+4, y-14), (x+4, y-21), w=3), p.line((x, y+3), (x, y+18), w=3))); put("parkb", lambda p, x, y: (p.ring(x, y, 12, 3), p.text(x, y, "P", 17), p.arc(x, y, 19, 125, 235, 3), p.arc(x, y, 19, -55, 55, 3)))
    put("wash", lambda p, x, y: (p.line((x-21, y+14), (x-15, y-6), (x+15, y-6), (x+21, y+14), w=2.6, close=True), [p.line((x+k*7, y-10), (x+k*10, y-19), w=2.4) for k in (-1, 0, 1)])); put("washr", lambda p, x, y: (p.rect(x-18, y-8, x+18, y+15, r=4, w=2.6), [p.line((x+k*7, y-12), (x+k*10, y-20), w=2.4) for k in (-1, 0, 1)]))
    put("arr_l", lambda p, x, y: p.poly((x-24, y), (x-2, y-19), (x-2, y-9), (x+22, y-9), (x+22, y+9), (x-2, y+9), (x-2, y+19))); put("arr_r", lambda p, x, y: p.poly((x+24, y), (x+2, y-19), (x+2, y-9), (x-22, y-9), (x-22, y+9), (x+2, y+9), (x+2, y+19)))
    put("belt", lambda p, x, y: (p.disc(x, y-14, 6), p.line((x-9, y+18), (x-8, y-1), (x+8, y-1), (x+9, y+18), w=4), p.line((x-9, y-3), (x+9, y+16), w=3.6))); put("batt", lambda p, x, y: (p.rect(x-20, y-9, x+20, y+14, r=2, w=2.8), p.rect(x-14, y-15, x-6, y-9), p.rect(x+6, y-15, x+14, y-9), p.line((x-14, y+2), (x-6, y+2), w=2.6), p.line((x+6, y+2), (x+14, y+2), w=2.6), p.line((x+10, y-2), (x+10, y+6), w=2.6)))
    put("oil", lambda p, x, y: (p.line((x-13, y-2), (x+10, y-2), (x+23, y-10), (x+13, y+11), (x-13, y+11), w=2.8, close=True), p.line((x-13, y), (x-22, y-7), w=2.8), p.line((x-2, y-2), (x-2, y-10), w=2.8), p.line((x-8, y-10), (x+4, y-10), w=2.8), p.disc(x+25, y+4, 3))); put("engine", lambda p, x, y: p.line((x-10, y-12), (x+8, y-12), (x+8, y-6), (x+14, y-6), (x+14, y-1), (x+20, y-1), (x+20, y+13), (x+9, y+13), (x+4, y+17), (x-10, y+17), (x-16, y+9), (x-22, y+9), (x-22, y-6), (x-10, y-6), w=2.8, close=True))
    put("tpms", lambda p, x, y: (p.arc(x, y, 18, -250, 70, 3), p.line((x-10, y+16), (x+10, y+16), w=3), p.line((x, y-8), (x, y+4), w=3.4), p.disc(x, y+10, 2))); put("brake", lambda p, x, y: (p.ring(x, y, 13, 3), p.line((x, y-7), (x, y+2), w=3.4), p.disc(x, y+7, 2), p.arc(x, y, 20, 125, 235, 3), p.arc(x, y, 20, -55, 55, 3)))
    for n, s in (("lamp_l", -1), ("lamp_r", 1)): put(n, lambda p, x, y, s=s: (p.disc(x-s*8, y-10, 7), [p.line((x-s*8+k*4, y), (x-s*8+k*13+s*8, y+18), w=2.4) for k in (-1, 0, 1)]))
    put("sunroof", lambda p, x, y: (p.line((x-22, y+12), (x-14, y-10), (x+14, y-10), (x+22, y+12), w=2.6, close=True), p.line((x-9, y+4), (x+9, y+4), w=2.6))); put("mic", lambda p, x, y: [p.disc(x+i*8, y+j*8, 2.4) for i in range(-2, 3) for j in range(-2, 3)]); put("park_s", lambda p, x, y: (p.text(x-7, y, "P", 32), [p.arc(x-2, y, 14+6*k, -40, 40, 2.6) for k in range(2)])); put("cam", lambda p, x, y: (p.rect(x-20, y-9, x+8, y+12, r=4, w=2.8), p.poly((x+10, y-1), (x+22, y-9), (x+22, y+12), (x+10, y+4)))); put("esc", lambda p, x, y: (p.rect(x-13, y-16, x+13, y-2, r=4, w=2.8), [p.line(*[(x+s*9+4*math.sin(t*1.1), y+2+t*2.4) for t in range(7)], w=2.6) for s in (-1, 1)]))

    # --- 판: 택시미터, 카드 단말기, 자격증명, 무전기, 하이패스, 공조 표시창 ---
    def panel(n, f, bg=(8, 9, 11, 255)): x, y, w, h = PANEL[n]; p = Pen(w, h, bg); f(p, w, h); p.out(x, y)
    panel("taxi", lambda p, w, h: (p.rect(8, 8, w-8, h-8, "#101418", 10), p.text(24, 34, "주행", 22, "#ff5040", a="lm"), p.text(92, 34, "할증", 22, "#3a2020", a="lm"), p.text(160, 34, "시계외", 22, "#3a2020", a="lm"), p.text(w-28, 34, "요금(원)", 20, "#9aa4ae", a="rm"), p.line((20, 58), (w-20, 58), w=1.5, c="#2c343c"), [p.rect(22+i*96, 196, 106+i*96, 236, "#2b333b", 6) for i in range(5)], [p.text(64+i*96, 216, t, 18, "#dfe6ec") for i, t in enumerate(("빈차", "주행", "할증", "지불", "호출"))]))
    panel("card", lambda p, w, h: (p.rect(10, 10, w-10, h-10, "#1a2230", 14), p.text(w/2, 52, "카드를 대 주세요", 25), [p.arc(w/2-30, 140, 18+16*k, -45, 45, 6, "#58b4ff") for k in range(4)], p.text(w/2, 218, "교통카드 · 신용카드", 18, "#93a4b5")))
    panel("permit", lambda p, w, h: (p.rect(4, 4, w-4, h-4, "#f4f1e6", 6), p.rect(4, 4, w-4, 52, "#1c4f8f", 6), p.text(w/2, 28, "택시운전자격증명", 24, "#ffffff"), p.rect(18, 70, 108, 186, "#cfd3d6", 4), p.text(63, 128, "사진", 20, "#8b9298"), [p.rect(126, 78+k*30, 232-(k % 2)*26, 86+k*30, "#a9adb0", 2) for k in range(4)], p.text(w/2, 218, "서울특별시 택시", 20, "#333333")), (0, 0, 0, 0))
    panel("hipass", lambda p, w, h: (p.rect(4, 4, w-4, h-4, "#0c0f13", 10), p.text(w/2, 46, "hi-pass 단말기", 25, "#dfe6ec"), p.disc(40, 92, 7, "#30e070"), p.text(58, 92, "전원", 18, "#93a4b5", a="lm"), p.text(w-20, 92, "카드 정상", 18, "#93a4b5", a="rm")))
    panel("clim", lambda p, w, h: (p.text(40, 98, "운전석", 17, "#7d8894"), p.text(w-40, 98, "동승석", 17, "#7d8894"), p.text(w/2-34, 28, "AUTO", 20, "#4aa8ff"), [p.rect(w/2-62+k*18, 92-k*5, w/2-50+k*18, 104, "#dfe6ec" if k < 4 else "#333c46", 1) for k in range(7)], p.text(82, 44, "22.0", 50), p.text(w-82, 44, "22.0", 50), p.text(w/2+34, 28, "14°C", 18, "#93a4b5")))

    # --- 비행기 계기 512×512 여덟 장 ---
    gx = lambda k: (512*(k % 4), 1024+512*(k//4)); LG = "#eceadf"
    def face(k, f, bg=(9, 9, 10, 255)): p = Pen(512, 512, bg); f(p); p.out(*gx(k))
    def ticks(p, a0, a1, v0, v1, minor, major, num, r=226, size=38, fmt=str, l=(18, 34), nr=None):
        n = round((v1-v0)/minor)
        for i in range(n+1):
            v = v0+i*minor; a = a0+(a1-a0)*(v-v0)/(v1-v0); M = abs(v/major-round(v/major)) < 1e-6; p.line(pol(256, 256, r, a), pol(256, 256, r-(l[1] if M else l[0]), a), w=6 if M else 3, c=LG)
            if num and abs(v/num-round(v/num)) < 1e-6 and not (abs(a1-a0) >= 359 and i == n): x, y = pol(256, 256, nr or r-60, a); p.text(x, y, fmt(int(round(v))), size, LG)
    def airspeed(p):
        a = lambda v: 30+(v-40)/160*300
        for v0, v1, r, w, c in ((48, 85, 200, 9, "#e8e6da"), (55, 129, 222, 11, "#2fae4a"), (129, 163, 222, 11, "#e8c21e")): p.arc(256, 256, r, a(v0)-90, a(v1)-90, w, c)
        p.line(pol(256, 256, 232, a(163)), pol(256, 256, 188, a(163)), w=9, c="#e02818"); ticks(p, 30, 330, 40, 200, 5, 10, 20, 212, nr=146); p.text(256, 196, "AIRSPEED", 23, LG); p.text(256, 352, "KNOTS", 28, LG)
    def alt(p): ticks(p, 0, 360, 0, 10, .2, 1, 1, 236, 52); p.text(256, 176, "ALT", 32, LG); p.text(256, 206, "100 FEET", 17, LG); p.rect(286, 232, 402, 280, "#1a1a1c", 4); p.rect(286, 232, 402, 280, "#77756c", 4, w=2)
    def turn(p):
        p.text(256, 96, "TURN COORDINATOR", 24, LG)
        for s in (-1, 1): p.line(pol(256, 236, 226, s*90), pol(256, 236, 190, s*90), w=8, c=LG); p.line(pol(256, 236, 226, s*110), pol(256, 236, 190, s*110), w=8, c=LG)
        p.text(66, 352, "L", 34, LG); p.text(446, 352, "R", 34, LG); p.text(256, 440, "2 MIN", 26, LG); p.text(256, 470, "NO PITCH INFORMATION", 17, LG); p.rect(146, 356, 366, 398, "#c9c7b4", 20); p.line((234, 352), (234, 402), w=4, c="#111"); p.line((278, 352), (278, 402), w=4, c="#111")
    def heading(p):
        for d in range(0, 360, 5): M = d % 10 == 0; p.line(pol(256, 256, 214, d), pol(256, 256, 214-(26 if M else 15), d), w=5 if M else 3, c=LG)
        for d in range(0, 360, 30):
            t = {0: "N", 90: "E", 180: "S", 270: "W"}.get(d, str(d//10)); q = Image.new("RGBA", (120*Q, 120*Q), (0, 0, 0, 0)); ImageDraw.Draw(q).text((60*Q, 60*Q), t, font=font(44), fill=LG, anchor="mm"); q = q.rotate(-d, Image.BICUBIC); x, y = pol(256, 256, 156, d); p.im.alpha_composite(q, (int((x-60)*Q), int((y-60)*Q)))
    def vsi(p):
        for v in range(0, 21):
            for s in (-1, 1): a = -90+s*v/20*165; M = v % 5 == 0; p.line(pol(256, 256, 226, a), pol(256, 256, 226-(36 if M else 18), a), w=6 if M else 3, c=LG)
        for v in (0, 5, 10, 15, 20):
            for s in ((-1, 1) if 0 < v < 20 else (1,)): x, y = pol(256, 256, 162, -90+s*v/20*165 if v < 20 else 90); p.text(x, y, str(v), 42, LG)
        p.text(268, 196, "VERTICAL SPEED", 21, LG); p.text(268, 322, "100 FT PER MIN", 19, LG); p.text(118, 206, "UP", 22, LG); p.text(118, 306, "DN", 22, LG)
    def tach(p):
        a = lambda v: -130+260*v/35; p.arc(256, 256, 222, a(21)-90, a(27)-90, 12, "#2fae4a"); p.line(pol(256, 256, 234, a(27)), pol(256, 256, 190, a(27)), w=9, c="#e02818"); ticks(p, -130, 130, 0, 35, 1, 5, 5, 214, 44); p.text(256, 170, "RPM", 34, LG); p.text(256, 330, "HUNDREDS", 21, LG); p.rect(196, 372, 316, 408, "#e8e6da", 3); p.text(256, 390, "1 2 8 4 . 6", 26, "#111")
    def engine(p):
        for i, (t, l, r) in enumerate((("LEFT FUEL", "E", "F"), ("RIGHT FUEL", "E", "F"), ("OIL TEMP", "100", "245"), ("OIL PRESS", "0", "115"))):
            x, y = 128+256*(i % 2), 128+256*(i//2); p.rect(x-120, y-120, x+120, y+120, "#0f0f11", 14); p.rect(x-120, y-120, x+120, y+120, "#3a3a3c", 14, w=3); p.arc(x, y+56, 96, 215, 325, 5, LG)
            if i > 1: p.arc(x, y+56, 88, 240, 300, 9, "#2fae4a")
            else: p.arc(x, y+56, 88, 215, 226, 9, "#e02818")
            for k in range(5): q = -55+27.5*k; p.line(pol(x, y+56, 98, q), pol(x, y+56, 80, q), w=4, c=LG)
            p.text(x-84, y+26, l, 24, LG); p.text(x+84, y+26, r, 24, LG); p.text(x, y+86, t, 25, LG)
    def vor(p):
        for d in range(0, 360, 5): M = d % 10 == 0; p.line(pol(256, 256, 236, d), pol(256, 256, 236-(24 if M else 13), d), w=5 if M else 3, c=LG)
        for d in range(0, 360, 30): x, y = pol(256, 256, 184, d); p.text(x, y, str(d//10), 34, LG)
        p.ring(256, 256, 22, 4, LG)
        for k in range(-5, 6):
            if k: p.disc(256+k*22, 256, 5, LG); p.disc(256, 256+k*22, 5, LG)
        p.text(330, 214, "NAV", 22, "#e02818"); p.text(330, 306, "TO", 24, LG)
    for k, f in enumerate((airspeed, lambda p: None, alt, turn, heading, vsi, tach, engine)): face(k, f)
    # 인공수평의는 셰이더가 그리므로 그 칸에는 방위 지시기(VOR)를 둔다
    face(1, vor)
    # 무전기와 스위치 이름
    def radio(p, w, h):
        for j, (t, a, b) in enumerate((("COM 1", "118.10", "121.50"), ("NAV 1", "113.60", "110.10"))):
            y = 10+j*124; p.rect(6, y, w-6, y+112, "#15171a", 8); p.rect(96, y+16, 398, y+72, "#1a0a06", 4); p.text(48, y+44, t, 21, LG); p.text(172, y+45, a, 42, "#ff7a2a"); p.text(322, y+45, b, 42, "#c8551a"); p.text(172, y+90, "USE", 16, LG); p.text(322, y+90, "STBY", 16, LG); p.disc(452, y+56, 34, "#26282c"); p.ring(452, y+56, 34, 2, "#5b5e63")
    panel("radio", radio)
    panel("xpdr", lambda p, w, h: (p.rect(4, 4, w-4, h-4, "#15171a", 8), p.text(56, 40, "XPDR", 24, LG), p.rect(110, 18, 280, 66, "#1a0a06", 4), p.text(195, 43, "1200", 42, "#ff7a2a"), p.text(330, 43, "ALT", 24, "#ff7a2a"), [p.rect(24+i*58, 82, 70+i*58, 116, "#2a2d31", 4) or p.text(47+i*58, 99, str(i), 20, LG) for i in range(8)]))
    panel("audio", lambda p, w, h: (p.rect(4, 4, w-4, h-4, "#15171a", 8), [(p.rect(20+i*68, 40, 76+i*68, 104, "#2a2d31", 5), p.text(48+i*68, 72, t, 18, LG)) for i, t in enumerate(("COM1", "COM2", "NAV1", "ADF", "DME", "MKR", "SPKR"))], p.text(w/2, 22, "AUDIO PANEL", 18, LG)))
    panel("brkr", lambda p, w, h: [p.text(32+i*64, 32, t, 15, LG) for i, t in enumerate(("FLAP", "INST", "LDG LT", "NAV LT", "BCN", "STROBE", "PITOT", "TURN C", "RAD 1", "RAD 2", "XPDR", "INTLK", "FUEL", "ALT", "BAT", "GPS"))], (0, 0, 0, 0))
    panel("sw", lambda p, w, h: [p.text(64+i*128, 32, t, 25, LG) for i, t in enumerate(("BAT", "ALT", "FUEL PUMP", "BCN", "LAND", "TAXI", "NAV", "STROBE"))], (0, 0, 0, 0))
    panel("plac", lambda p, w, h: (p.text(256, 20, "MANEUVERING SPEED 105 KIAS · NO SMOKING", 21, LG), p.text(256, 46, "THIS AIRCRAFT IS OPERATED IN NORMAL CATEGORY", 17, LG), p.text(768, 32, "AVIONICS MASTER", 30, LG)), (0, 0, 0, 0))
    panel("trim", lambda p, w, h: (p.text(64, 28, "NOSE", 20, LG), p.text(64, 50, "DN", 20, LG), p.line((64, 70), (64, 190), w=4, c=LG), [p.line((48, 80+k*20), (80, 80+k*20), w=3, c=LG) for k in range(6)], p.text(64, 210, "NOSE", 20, LG), p.text(64, 232, "UP", 20, LG)), (0, 0, 0, 0))
    panel("flap", lambda p, w, h: (p.text(64, 24, "FLAPS", 22, LG), [(p.line((30, 62+k*52), (62, 62+k*52), w=4, c=LG), p.text(92, 62+k*52, t, 24, LG)) for k, t in enumerate(("UP", "10°", "20°", "FULL"))], p.line((30, 62), (30, 218), w=4, c=LG)), (0, 0, 0, 0))
    panel("thr", lambda p, w, h: [(p.text(64+i*128, 34, a, 21, LG), p.text(64+i*128, 62, b, 19, LG), p.text(64+i*128, 98, c, 18, "#e8c21e")) for i, (a, b, c) in enumerate((("CARB HEAT", "PULL ON", ""), ("THROTTLE", "PUSH OPEN", ""), ("MIXTURE", "PULL LEAN", "")))], (0, 0, 0, 0))
    panel("mag", lambda p, w, h: (p.text(96, 180, "MAGNETOS", 18, LG), [p.text(*pol(96, 100, 74, a), t, 18, LG) for a, t in ((-78, "OFF"), (-40, "R"), (0, "L"), (40, "BOTH"), (80, "START"))]), (0, 0, 0, 0))
    panel("fuel", lambda p, w, h: (p.text(96, 12, "FUEL SELECTOR", 17, LG), p.text(26, 96, "LEFT", 19, LG), p.text(163, 96, "RIGHT", 19, LG), p.text(96, 34, "BOTH", 20, LG), p.text(96, 166, "OFF", 20, "#e02818")), (0, 0, 0, 0))
    im.save(A / "textures/dash.png", optimize=True); print("dash.png", (A / "textures/dash.png").stat().st_size//1024, "KB")
if __name__ == "__main__": main()
