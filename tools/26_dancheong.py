"""단청 무늬판 → assets/textures/g22_{c,n}.jpg. 숭례문·광화문 처마 사진을 보며 무늬의 짜임과 색을 맞춰 그린다(사진을 옮겨 쓰지 않는다).
줄(128 px)마다: 0 창방·도리(한 칸, 양 끝 머리초) 1 첨차·살미(두 가지) 2 붉은 장여 3 평방(매화점과 마름모) 4 칸무늬(서까래 끝 꽃, 부연 끝 매화, 막새, 소로, 살미 마구리, 화반)
5 포벽 6 궁창 7 추녀·난간"""
import math, numpy as np
from PIL import Image, ImageDraw, ImageFilter
from pathlib import Path
O = Path(__file__).resolve().parent.parent / 'assets/textures'
K = 4; N = 1024; H = 128
DK, NV, G, LG, B, LB, R, OR, PK, Y, W, BK = (24, 44, 42), (26, 41, 48), (30, 104, 74), (92, 160, 112), (36, 78, 156), (104, 146, 200), (150, 44, 30), (196, 78, 46), (226, 142, 108), (206, 158, 52), (228, 224, 208), (18, 21, 22)
im = Image.new('RGB', (N * K, N * K), DK); d = ImageDraw.Draw(im)
s = lambda *a: [v * K for v in a]
def rect(x0, y0, x1, y1, c): d.rectangle(s(x0, y0, x1, y1), fill=c)
def poly(p, c): d.polygon([(x * K, y * K) for x, y in p], fill=c)
def line(p, c, w): d.line([(x * K, y * K) for x, y in p], fill=c, width=max(int(w * K), 1), joint='curve')
def disc(x, y, r, c): d.ellipse(s(x - r, y - r, x + r, y + r), fill=c)
def flower(x, y, r, n, petal, edge, core, a0=0.0, inner=None):
    """가장자리에 흰 테를 두른 꽃"""
    for rr, c in ((r, edge), (r * 0.90, petal)):
        for i in range(n):
            t = a0 + i * math.tau / n; q = rr * 0.52; disc(x + math.cos(t) * (rr - q * 0.92), y + math.sin(t) * (rr - q * 0.92), q * 0.92 * min(1.0, 6.4 / n), c)
    if inner:
        for i in range(n): t = a0 + i * math.tau / n; line([(x + math.cos(t) * r * 0.30, y + math.sin(t) * r * 0.30), (x + math.cos(t) * r * 0.72, y + math.sin(t) * r * 0.72)], inner, r * 0.07)
    disc(x, y, r * 0.30, edge); disc(x, y, r * 0.24, core); disc(x, y, r * 0.09, Y)
def scroll(x, y, r, c, w, flip=1, turns=1.35):
    p = [(x + flip * math.cos(t) * r * (1 - t / (turns * math.tau) * 0.82), y + math.sin(t) * r * (1 - t / (turns * math.tau) * 0.82)) for t in np.linspace(0, turns * math.tau, 40)]; line(p, c, w)
def vine(x0, y0, x1, y1, ground, c, hi, step=17):
    """넝쿨 바탕: 엇갈린 고사리 무늬"""
    rect(x0, y0, x1, y1, ground)
    for j, y in enumerate(np.arange(y0 + step * 0.5, y1, step)):
        for i, x in enumerate(np.arange(x0 + step * (0.5 if j % 2 else 0.95), x1 - 2, step)):
            scroll(x, y, step * 0.42, c, 2.2, 1 if (i + j) % 2 else -1); scroll(x, y, step * 0.42, hi, 0.7, 1 if (i + j) % 2 else -1)

# 0 창방: 가운데는 검푸른 바탕, 양 끝은 층층이 물린 띠와 넝쿨, 맨 끝에 반쪽 연꽃
rect(0, 0, N, H, NV); m = lambda x, f: x if not f else N - x
for a, c in ((0, B), (9, W), (11, NV)): rect(0, a, N, H - a, c)
for f in (0, 1):
    P = lambda x, k: [(m(0, f), 2), (m(x - 18, f), 2), (m(x - 18, f), 26), (m(x, f), 40), (m(x, f), 88), (m(x - 18, f), 102), (m(x - 18, f), 126), (m(0, f), 126)]
    for x, c in ((292, W), (289, B), (276, LB), (270, G), (256, LG), (250, W), (247, DK), (232, G)): poly(P(x, 0), c)
    a, b = sorted((m(0, f), m(206, f))); vine(a, 4, b, 124, DK, G, LG, 24)
    for x, c in ((206, W), (203, R), (190, OR), (182, PK), (176, W), (173, DK)): d.pieslice(s(m(0, f) - x + 60, 64 - (x - 60) * 0.62, m(0, f) + x - 60, 64 + (x - 60) * 0.62), 0, 360, fill=c)
    for i in range(-3, 4):
        t = i * 0.40; q = (m(math.cos(t) * 84, f), 64 + math.sin(t) * 56); disc(*q, 19, W); disc(*q, 17, OR if i % 2 else R); disc(m(math.cos(t) * 90, f), 64 + math.sin(t) * 60, 9, PK)
    disc(m(0, f), 64, 58, W); disc(m(0, f), 64, 55, B); disc(m(0, f), 64, 44, LB); disc(m(0, f), 64, 38, W); disc(m(0, f), 64, 35, G); disc(m(0, f), 64, 18, Y)
# 1 첨차·살미: 풀빛 테, 흰 줄, 검은 속, 끝의 넝쿨
for k, (E, L) in enumerate(((G, LG), (B, LB))):
    x0 = k * 512; rect(x0, H, x0 + 512, 2 * H, E); rect(x0 + 8, H + 14, x0 + 504, 2 * H - 14, L); rect(x0 + 13, H + 20, x0 + 499, 2 * H - 20, E); rect(x0 + 96, H + 28, x0 + 416, 2 * H - 28, W); rect(x0 + 100, H + 33, x0 + 412, 2 * H - 33, DK)
    for x in (x0 + 52, x0 + 460):
        disc(x, H + 64, 40, W); disc(x, H + 64, 37, DK); scroll(x, H + 64, 30, L, 6, 1 if x < x0 + 256 else -1, 1.6); scroll(x, H + 64, 30, W, 1.4, 1 if x < x0 + 256 else -1, 1.6)
    rect(x0 + 120, H + 60, x0 + 392, H + 68, G if k else B)
# 2 붉은 장여: 위아래 어두운 띠와 가운데 밝은 줄, 마디마다 흰 매듭
rect(0, 2 * H, N, 3 * H, R)
for y, h, c in ((0, 10, DK), (10, 3, W), (26, 22, OR), (34, 5, PK), (100, 8, (112, 30, 22)), (115, 3, W), (118, 10, DK)): rect(0, 2 * H + y, N, 2 * H + y + h, c)
for i in range(4):
    x = i * 256
    for a, c in ((18, W), (14, G), (8, LG), (3, W)): rect(x - a, 2 * H, x + a, 3 * H, c); rect(x + 256 - a, 2 * H, x + 256 + a, 3 * H, c)
# 3 평방: 풀빛 바탕에 매화점 네모와 붉은 눈꼴
y = 3 * H; rect(0, y, N, y + H, G); rect(0, y, N, y + 12, DK); rect(0, y + 12, N, y + 15, W); rect(0, y + H - 15, N, y + H - 12, W); rect(0, y + H - 12, N, y + H, DK)
for i in range(4):
    x = i * 256 + 64
    for a, c in ((42, LG), (37, BK)): rect(x - a, y + 64 - a, x + a, y + 64 + a, c)
    flower(x, y + 64, 26, 5, W, W, (150, 60, 40), -math.pi / 2)
    x += 128
    for a, h, c in ((66, 36, LG), (60, 31, BK), (52, 25, W), (47, 21, OR), (30, 12, PK), (16, 6, R)): d.ellipse(s(x - a, y + 64 - h, x + a, y + 64 + h), fill=c)
# 4 칸무늬
y = 4 * H; cx = lambda i: (i * H + 64, y + 64); rect(0, y, N, y + H, DK)
x, v = cx(0); disc(x, v, 64, G); flower(x, v, 58, 6, OR, W, (24, 70, 60), 0.0, R)                                                    # 서까래 끝
x, v = cx(1); rect(x - 64, v - 64, x + 64, v + 64, G); rect(x - 52, v - 52, x + 52, v + 52, W); rect(x - 48, v - 48, x + 48, v + 48, BK); flower(x, v, 40, 5, W, W, (150, 60, 40), -math.pi / 2)  # 부연 끝
x, v = cx(2)                                                                                                                          # 수막새
rect(x - 64, v - 64, x + 64, v + 64, (110, 112, 114))
for r, c in ((62, (176, 178, 180)), (54, (92, 94, 96)), (50, (150, 152, 154))): disc(x, v, r, c)
for i in range(8): t = i * math.tau / 8; disc(x + math.cos(t) * 28, v + math.sin(t) * 28, 13, (190, 192, 194)); disc(x + math.cos(t) * 28 + 2, v + math.sin(t) * 28 + 2, 10, (128, 130, 132))
disc(x, v, 13, (196, 198, 200))
x, v = cx(3); rect(x - 64, v - 64, x + 64, v + 64, G); rect(x - 56, v - 56, x + 56, v + 56, DK); flower(x, v, 42, 8, W, W, BK, 0.0)        # 소로
x, v = cx(4); rect(x - 64, v - 64, x + 64, v + 64, B); rect(x - 54, v - 54, x + 54, v + 54, W); rect(x - 50, v - 50, x + 50, v + 50, G); scroll(x, v, 38, W, 6, 1, 1.7); scroll(x, v, 38, LG, 3, 1, 1.7)
x, v = cx(5); rect(x - 64, v - 64, x + 64, v + 64, (150, 60, 40)); rect(x - 56, v - 56, x + 56, v + 56, W); rect(x - 52, v - 52, x + 52, v + 52, R); flower(x, v, 44, 8, PK, W, G, 0.2, OR)
x, v = cx(6); vine(x - 64, v - 64, x + 64, v + 64, DK, G, LG, 32)
x, v = cx(7); vine(x - 64, v - 64, x + 64, v + 64, (92, 30, 22), OR, PK, 42)
# 5 포벽: 석간주 바탕에 연꽃 넝쿨, 6 궁창: 풀빛 틀 안의 붉은 널에 연꽃
y = 5 * H; rect(0, y, N, y + H, (118, 40, 26))
for i in range(4):
    x = i * 256 + 128; line([(x + t, y + 70 + 26 * math.sin(t * math.tau / 256)) for t in range(-128, 129, 4)], G, 7); line([(x + t, y + 70 + 26 * math.sin(t * math.tau / 256)) for t in range(-128, 129, 4)], LG, 2)
    for k in (-64, 64): scroll(x + k, y + 64 - k * 0.35, 20, G, 6, 1 if k > 0 else -1); scroll(x + k, y + 64 - k * 0.35, 20, LG, 2, 1 if k > 0 else -1)
    flower(x, y + 62, 40, 8, PK, W, G, 0.0, OR)
y = 6 * H; rect(0, y, N, y + H, G)
for i in range(4):
    x = i * 256
    for a, c in ((8, W), (11, (128, 40, 28))): rect(x + a, y + a, x + 256 - a, y + H - a, c)
    flower(x + 128, y + 66, 42, 8, PK, W, G, 0.0, OR)
    for k in (-1, 1): scroll(x + 128 + k * 74, y + 66, 26, G, 7, k); scroll(x + 128 + k * 74, y + 66, 26, LG, 2, k)
# 7 추녀·난간: 풀빛에 청·백 줄
y = 7 * H; rect(0, y, N, y + H, G)
for a, h, c in ((0, 14, DK), (14, 4, W), (18, 10, B), (28, 5, LB), (95, 5, LB), (100, 10, B), (110, 4, W), (114, 14, DK)): rect(0, y + a, N, y + a + h, c)

flat = im.resize((N, N), Image.LANCZOS); rng = np.random.default_rng(5)
c = np.asarray(flat, float) / 255
# 붓질과 나뭇결, 바랜 색: 칠이 닳은 곳은 허옇게 뜬다
from scipy.ndimage import gaussian_filter
g1 = gaussian_filter(rng.normal(size=(N, N)), (1.2, 26), mode='wrap'); g1 /= g1.std(); g2 = gaussian_filter(rng.normal(size=(N, N)), 22, mode='wrap'); g2 /= g2.std()
c = c * (1 + 0.045 * g1 + 0.05 * g2)[..., None]; gray = c.mean(-1, keepdims=True); k = np.clip(0.10 + 0.06 * g2, 0, 0.3)[..., None]; c = c * (1 - k) + (gray * 0.6 + 0.16) * k
Image.fromarray((np.clip(c, 0, 1) * 255).astype(np.uint8)).save(O / 'g22_c.jpg', quality=93, subsampling=0)
h = gaussian_filter(np.asarray(flat.convert('L'), float) / 255, 0.8) * 1.2 + g1 * 0.10; gy, gx = np.gradient(h); nx, ny = -gx * 1.4, gy * 1.4; z = np.sqrt(nx ** 2 + ny ** 2 + 1)
n = np.stack([nx / z * 0.5 + 0.5, ny / z * 0.5 + 0.5, np.clip(0.62 + 0.05 * g2, 0, 1)], -1); Image.fromarray((n * 255).astype(np.uint8)).save(O / 'g22_n.jpg', quality=93, subsampling=0)
