"""역에 붙이는 수도권 노선도 그림을 게임의 노선 자료로 그린다.

실제 위치에서 출발해, 가운데를 넓히고 선을 여덟 방향에 가깝게 편 뒤 역 이름을 적는다.
"""
import json, math, zlib
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
W, H, K = 1440, 1720, 2
d = json.loads(zlib.decompress((ROOT / "assets/world/metro.json.z").read_bytes()))
stop, edges, raw = {}, {}, []
for l in d["lines"]:
    t = l["tracks"][0]
    # 자료는 앞 점과의 차이를 센티미터로 적었다
    x, z = np.cumsum(t["x"]) / 100, np.cumsum(t["z"]) / 100
    s = np.r_[0, np.cumsum(np.hypot(np.diff(x), np.diff(z)))]
    ids = []
    for at, name, *_ in t["stops"]:
        p = np.array([np.interp(at, s, x), np.interp(at, s, z)])
        stop.setdefault(name, []).append(p)
        ids.append(name)
    if l["loop"] and ids[0] != ids[-1]:
        ids.append(ids[0])
    raw.append((l, ids))
names = list(stop)
ix = {n: i for i, n in enumerate(names)}
P = np.array([np.mean(stop[n], 0) for n in names])
c = np.array([4800.0, -1500.0])
v = P - c
r = np.hypot(*v.T)
P = v / np.maximum(r, 1)[:, None] * (np.minimum(r, 26000)[:, None] ** 0.66)
P = (P - P.min(0)) / (P.max(0) - P.min(0)) * [W - 170, H - 330] + [85, 210]
E = np.array(sorted({tuple(sorted((ix[a], ix[b]))) for _, q in raw for a, b in zip(q, q[1:]) if a != b}))
P0 = P.copy()
for it in range(900):
    a, b = E.T
    e = P[b] - P[a]
    n = np.hypot(*e.T).clip(1e-3)
    g = np.round(np.arctan2(e[:, 1], e[:, 0]) / (math.pi / 4)) * (math.pi / 4)
    want = np.stack([np.cos(g), np.sin(g)], 1) * np.maximum(n, 30)[:, None]
    f = (want - e) * 0.22
    F = np.zeros_like(P)
    np.add.at(F, b, f)
    np.add.at(F, a, -f)
    q = P[:, None] - P[None]
    m = np.hypot(q[..., 0], q[..., 1] * 1.25) + np.eye(len(P)) * 1e6
    F += (q / m[..., None] * (np.maximum(33 - m, 0) * 0.30)[..., None]).sum(1)
    P += F.clip(-6, 6) + (P0 - P) * 0.004
P = P.clip([48, 190], [W - 48, H - 60])
im = Image.new("RGB", (W * K, H * K), (250, 250, 248))
g = ImageDraw.Draw(im)
font = lambda s: ImageFont.truetype(str(FONT), s * K)
FONT = next(p for p in sorted((ROOT / "assets/fonts").glob("*.*tf")))
g.rectangle([0, 0, W * K, 96 * K], fill=(28, 52, 104))
g.text((40 * K, 48 * K), "수도권 전철 노선도", font=font(50), fill="white", anchor="lm")
g.text((W * K - 40 * K, 48 * K), "Metropolitan Subway Lines", font=font(26), fill="white", anchor="rm")
# 한강
han = [(-0.02, .43), (.16, .50), (.30, .545), (.42, .60), (.52, .585), (.60, .555), (.70, .56), (.78, .60), (.86, .555), (.93, .49), (1.02, .47)]
g.line([(x * W * K, y * H * K) for x, y in han], fill=(206, 228, 242), width=26 * K, joint="curve")
seen = {}
for l, q in raw:
    col = tuple(l["color"])
    for a, b in zip(q, q[1:]):
        key = tuple(sorted((a, b)))
        k = seen.get(key, 0)
        seen[key] = k + 1
        p, r_ = P[ix[a]], P[ix[b]]
        n = r_ - p
        n = np.array([-n[1], n[0]]) / max(np.hypot(*n), 1) * 7 * k
        g.line([tuple((p + n) * K), tuple((r_ + n) * K)], fill=col, width=7 * K)
        for w in (p + n, r_ + n):
            g.ellipse([(w[0] - 3.4) * K, (w[1] - 3.4) * K, (w[0] + 3.4) * K, (w[1] + 3.4) * K], fill=col)
on = {}
for l, q in raw:
    for n in q:
        on.setdefault(n, {})[l["name"]] = tuple(l["color"])
for n in names:
    x, y = P[ix[n]]
    many = len(on[n]) > 1
    s = 8 if many else 4.2
    g.ellipse([(x - s) * K, (y - s) * K, (x + s) * K, (y + s) * K], fill="white", outline=(40, 40, 44) if many else next(iter(on[n].values())), width=2 * K)
box = []
for n in sorted(names, key=lambda n: -len(on[n])):
    x, y = P[ix[n]]
    f = font(13 if len(on[n]) > 1 else 11)
    w, h = g.textlength(n, font=f) / K, 13
    best = None
    for dx, dy, an in [(10, 0, "lm"), (-10, 0, "rm"), (0, 14, "mm"), (0, -14, "mm"), (9, 11, "lm"), (-9, 11, "rm"), (9, -11, "lm"), (-9, -11, "rm")]:
        u = x + dx + {"l": 0, "r": -w, "m": -w / 2}[an[0]]
        v_ = y + dy - h / 2
        cost = sum(max(0, min(u + w, b[2]) - max(u, b[0])) * max(0, min(v_ + h, b[3]) - max(v_, b[1])) for b in box)
        cost += 12 * sum(u - 3 < p[0] < u + w + 3 and v_ - 2 < p[1] < v_ + h + 2 for p in P) + (0 if u > 4 and u + w < W - 4 else 1e4)
        if best is None or cost < best[0] - 0.5:
            best = (cost, x + dx, y + dy, an, (u, v_, u + w, v_ + h))
    box.append(best[4])
    g.text((best[1] * K, best[2] * K), n, font=f, fill=(24, 24, 28), anchor=best[3], stroke_width=2 * K, stroke_fill=(250, 250, 248))
x, y, done = 40, 122, set()
for l, _ in raw:
    if l["name"] in done:
        continue
    done.add(l["name"])
    f = font(17)
    w = g.textlength(l["name"], font=f) / K + 26
    if x + w > W - 30:
        x, y = 40, y + 28
    g.rounded_rectangle([x * K, (y - 11) * K, (x + w - 8) * K, (y + 12) * K], 11 * K, fill=tuple(l["color"]))
    g.text(((x + w / 2 - 4) * K, y * K), l["name"], font=f, fill="white", anchor="mm")
    x += w
im.resize((W, H), Image.LANCZOS).save(ROOT / "assets/textures/metro_map.jpg", quality=90)
print(len(names), "역")
