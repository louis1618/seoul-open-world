"""궁궐과 절의 전각 → assets/world/halls.json (palace.rs의 jeon이 짓는다)
자리와 크기, 방향은 지도의 지붕 윤곽에서, 칸 수와 층수·지붕 갈래·월대는 널리 알려진 건축 사실에서 적었다. 월대와 기둥 높이의 수치는 짐작이 섞였다 (사진과 대조하지 못함).
칸: 이름, 지도 이름과 어림 자리, 앞쪽 방위(도, 0 북 90 동), 칸(정면, 측면), 층, 지붕(woo 우진각, pal 팔작, mat 맞배), 채움, 출목 단수, 기둥높이+공포, 그 밖"""
import json, sys, numpy as np, shapely
sys.path.insert(0, "/home/user/seoul-open-world/tools")
from common import *
OUT = "/home/user/seoul-open-world/assets/world/halls.json"
D2 = lambda w, b, f, h, s=3.2: [[w, -b, f, h], [w-s, -b+s*.7, f-s*1.4, h]]   # 두 단 월대: 반너비, 뒤, 앞, 단 높이
H = [
 # 창덕궁
 ("인정전", (5882, -5990), 180, (5, 4), 2, "pal", "lattice", 4, 7.0, dict(over=3.7, deck=D2(21.5, 16.5, 28, 1.15), court=(28.5, 32), rise=5.4, gold=1, sign="仁政殿")),
 ("돈화문", (5784, -5813), 180, (5, 2), 2, "woo", "door", 3, 6.4, dict(over=3.0, deck=[[17.5, -8.5, 13.0, .9]], sign="敦化門")),
 ("인정문", (5889, -5920), 180, (3, 2), 1, "pal", "door", 2, 5.4, dict(over=2.4, sign="仁政門")),
 ("진선문", (5829, -5886), 262, (3, 2), 1, "pal", "door", 2, 5.4, dict(over=2.6, sign="進善門")),
 ("숙장문", (5932, -5913), 262, (3, 2), 1, "pal", "door", 2, 5.2, dict(over=2.6, sign="肅章門")),
 ("선정전", (5938, -6015), 180, (3, 3), 1, "pal", "lattice", 3, 5.6, dict(over=2.8, tile=1, deck=[[9.6, -8, 11, .8]], sign="宣政殿")),
 ("희정당", (5992, -6025), 180, (11, 5), 1, "pal", "lattice", 2, 4.9, dict(over=2.2, sign="熙政堂")),
 ("대조전", (6003, -6070), 180, (9, 4), 1, "pal", "lattice", 2, 5.0, dict(over=2.3, flat=1, deck=[[14.5, -8, 12, .8]], sign="大造殿")),
 ("주합루", (6026, -6281), 160, (5, 4), 2, "pal", "lattice", 1, 4.2, dict(over=2.2, rise=3.6, same=1, sign="宙合樓")),
 # 창경궁
 ("홍화문", (6352, -5925), 90, (3, 2), 2, "woo", "door", 3, 5.4, dict(over=2.6, sign="弘化門")),
 ("명정전", (6221, -5914), 90, (5, 3), 1, "pal", "lattice", 3, 6.4, dict(over=3.0, deck=D2(17, 11, 20, .9, 2.6), court=(20.5, 24), sign="明政殿")),
 ("통명전", (6114, -6018), 180, (7, 4), 1, "pal", "lattice", 2, 5.0, dict(over=2.3, flat=1, deck=[[13.5, -8, 12.5, .8]], sign="通明殿")),
 # 경복궁의 나머지
 ("근정문", (4633, -5798), 180, (3, 2), 2, "woo", "door", 3, 5.6, dict(over=2.8, deck=[[12, -8.5, 10, 1.0]], sign="勤政門")),
 ("흥례문", (4629, -5712), 180, (3, 2), 2, "woo", "door", 3, 5.6, dict(over=2.8, deck=[[12.5, -9, 10.5, .7]], sign="興禮門")),
 ("사정전", (4638, -5947), 180, (5, 3), 1, "pal", "lattice", 3, 6.2, dict(over=2.7, deck=[[12.5, -9, 12.5, 1.0]], sign="思政殿")),
 ("강녕전", (4640, -5998), 180, (11, 5), 1, "pal", "lattice", 2, 5.6, dict(over=2.4, flat=1, deck=[[17.5, -10, 16, 1.0]], sign="康寧殿")),
 ("교태전", (4642, -6041), 180, (9, 4), 1, "pal", "lattice", 2, 5.4, dict(over=2.4, flat=1, sign="交泰殿")),
 ("수정전", (4545, -5936), 180, (10, 4), 1, "pal", "lattice", 2, 5.0, dict(over=2.2, deck=[[15.5, -8, 15, 1.0]], sign="修政殿")),
 ("경회루", (4546, -6022), 180, (7, 5), 1, "pal", "tower", 2, 5.4, dict(over=2.9, size=(37.9, 33.0), yaw=2.2, rise=8.6, sign="慶會樓")),
 ("건춘문", (4844, -5843), 90, (3, 2), 1, "woo", "gate", 2, 4.2, dict(over=2.2, size=(15.0, 9.8), stone=(16.4, 4.6, 6.6), sign="建春門")),
 ("영추문", (4378, -5913), 270, (3, 2), 1, "woo", "gate", 2, 4.2, dict(over=2.2, size=(15.0, 9.8), stone=(16.4, 4.6, 6.6), sign="迎秋門")),
 ("신무문", (4506, -6443), 0, (3, 2), 1, "woo", "gate", 2, 4.2, dict(over=2.2, size=(15.0, 9.8), stone=(16.4, 4.6, 6.4), sign="神武門")),
 ("동십자각", (4852, -5618), 180, (3, 3), 1, "sam", "gate", 2, 4.0, dict(over=1.9, size=(9.2, 9.2), stone=(5.4, 5.4, 5.6), solid=1)),
 # 덕수궁
 ("중화전", (4446, -4475), 180, (5, 4), 1, "pal", "lattice", 4, 7.2, dict(over=3.5, deck=D2(20.5, 14, 26, 1.05), court=(26.5, 26), rise=8.2, gold=1, sign="中和殿")),
 ("중화문", (4432, -4411), 180, (3, 2), 1, "pal", "door", 3, 5.8, dict(over=2.7, deck=[[11.5, -8, 9, .7]], sign="中和門")),
 ("대한문", (4598, -4389), 90, (3, 2), 1, "woo", "door", 3, 5.8, dict(over=2.7, deck=[[10.5, -5.4, 11.5, .55]], sign="大漢門")),
 ("함녕전", (4544, -4491), 180, (9, 4), 1, "pal", "lattice", 1, 4.6, dict(over=2.1, sign="咸寧殿")),
 ("석어당", (4477, -4511), 180, (8, 3), 2, "pal", "lattice", 1, 3.6, dict(over=1.5, plain=2, rise=2.6, same=1, sign="昔御堂")),
 ("즉조당", (4459, -4530), 180, (7, 4), 1, "pal", "lattice", 1, 4.4, dict(over=1.9, sign="卽阼堂")),
 ("준명당", (4440, -4534), 180, (6, 4), 1, "pal", "lattice", 1, 4.4, dict(over=1.9, sign="浚明堂")),
 # 종묘
 ("정전", (6137, -5485), 205, (25, 3), 1, "mat", "shrine", 1, 5.0, dict(id="종묘 정전", over=1.9, plain=1, rise=5.6, deck=[[54.5, -9.5, 60, .55], [52.5, -8.5, 13.5, .75]], wings=3)),
 ("영녕전", (6029, -5601), 210, (16, 3), 1, "mat", "shrine", 1, 4.6, dict(id="종묘 영녕전", over=1.8, plain=1, rise=5.2, deck=[[33.5, -10, 36, .5], [32.0, -9, 11, .65]], wings=6)),
 ("외대문", (6195, -5176), 180, (3, 2), 1, "mat", "door", 1, 4.2, dict(over=1.6, plain=2)),
 # 경희궁
 ("숭정전", (3849, -5099), 150, (5, 4), 1, "pal", "lattice", 3, 6.4, dict(over=3.0, deck=D2(18, 13, 23, 1.0, 2.8), court=(23.5, 26), sign="崇政殿")),
 ("흥화문", (3987, -4887), 145, (3, 2), 1, "woo", "door", 3, 5.6, dict(over=2.6, sign="興化門")),
 # 절
 ("대웅전", (5067, -5374), 180, (7, 4), 1, "pal", "lattice", 3, 7.2, dict(id="조계사 대웅전", over=3.0, rise=8.8, deck=[[21.5, -14, 15.5, 1.3]], sign="大雄殿")),
 ("보신각", (5228, -4917), 307, (5, 4), 1, "pal", "tower", 2, 4.6, dict(over=2.3, rise=6.2, bell=1, sign="普信閣")),
 ("봉은사 대웅전", (11741, 1095), 152, (5, 4), 1, "pal", "lattice", 3, 6.6, dict(over=3.0, deck=[[14, -12, 14, 1.6]], sign="大雄殿")),
 ("봉은사 법왕루", (11768, 1143), 152, (13, 5), 1, "pal", "lattice", 2, 6.0, dict(over=2.2, sign="法王樓")),
 ("봉은사 진여문", (11800, 1230), 166, (3, 3), 1, "pal", "door", 2, 5.6, dict(over=2.6, sign="眞如門")),
]
# 보신각은 지도에 이름이 없어 자리와 넓이로 찾는다
a, g = load("building", "names.primary is not null or (bbox.xmin > 126.98345 and bbox.xmax < 126.98398 and bbox.ymin > 37.56962 and bbox.ymax < 37.57003)", KO); nm = np.array([n or "" for n in a["nm"]], object); g = np.array(g, object); nm[[n == "" and abs(q.area-492) < 12 for n, q in zip(nm, g)]] = "보신각"
import zlib
m = json.load(open("/home/user/seoul-open-world/assets/world/world.json")); T = np.cumsum(np.frombuffer(zlib.decompress(open("/home/user/seoul-open-world/assets/world/terrain.bin", "rb").read()), "<i2").reshape(-1, m["nx"]).astype(float), 1)/32
def land(x, z):
    u, v = (x-X0)/CELL, (z-Z0)/CELL; i, j = int(u), int(v); p, q = u-i, v-j; return (T[j, i]*(1-p)+T[j, i+1]*p)*(1-q)+(T[j+1, i]*(1-p)+T[j+1, i+1]*p)*q
R = []
for k, (n, at, yaw, bays, fl, roof, fill, tiers, ht, o) in enumerate(H):
    c = [(np.hypot(shapely.centroid(q).x-at[0], shapely.centroid(q).y-at[1]), q) for q in g[nm == n]]; d, q = min(c, key=lambda t: t[0]); assert d < 6, (n, d)
    e = shapely.get_coordinates(shapely.oriented_envelope(q)); e0, e1 = e[1]-e[0], e[2]-e[1]; L = e0 if np.hypot(*e0) > np.hypot(*e1) else e1; ln, sh = max(np.hypot(*e0), np.hypot(*e1)), min(np.hypot(*e0), np.hypot(*e1)); L = L/np.hypot(*L)
    want = np.array([np.sin(np.radians(yaw)), -np.cos(np.radians(yaw))])
    if ln < sh*1.12 or "yaw" in o:   # 거의 네모난 채는 네 방향 가운데 가까운 쪽
        t = np.radians(o["yaw"]) if "yaw" in o else np.arctan2(L[1], L[0]); C = [np.array([np.cos(t+i*np.pi/2), np.sin(t+i*np.pi/2)]) for i in range(4)]; r = max(C, key=lambda v: v@want)
    else: r = np.array([-L[1], L[0]]); r = r if r@want > 0 else -r
    d = np.array([r[1], -r[0]])   # right(d) = r
    if "size" in o: ln, sh = o["size"]
    ct = shapely.centroid(shapely.oriented_envelope(q)); x, z = ct.x, ct.y; ov = o["over"]; w = [ln/2-ov, sh/2-ov]
    dk = o.get("deck", []); top = sum(v[3] for v in dk)
    # 땅: 월대 밑 가장 높은 데가 묻히지 않게
    b = dk[0] if dk else [w[0]+1, -w[1]-1, w[1]+1, 0]; hs = [land(x+d[0]*u+r[0]*v, z+d[1]*u+r[1]*v) for u in np.linspace(-b[0], b[0], 9) for v in np.linspace(b[1], b[2], 7)]; y = float(np.percentile(hs, 70)); print("%-10s 지붕 %.1f x %.1f 기둥 %.1f x %.1f 땅 %.2f (%.2f~%.2f)" % (o.get("id", n), ln, sh, 2*w[0], 2*w[1], y, min(hs), max(hs)))
    R.append(dict(id=101+k, name=o.get("id", n), x=round(x, 2), y=round(y, 2), z=round(z, 2), rect=[], hall=dict(d=[round(float(v), 4) for v in d], w=[round(float(v), 2) for v in w], n=list(bays), floors=fl, roof=roof, fill=fill, tiers=tiers, h=ht, over=ov, rise=o.get("rise", 0), same=bool(o.get("same")), tile=o.get("tile", 0), plain=o.get("plain", 0), flat=bool(o.get("flat")), deck=dk, court=list(o.get("court", (0, 0))), stone=list(o.get("stone", (0, 0, 0))), solid=bool(o.get("solid")), wings=o.get("wings", 0), sign=o.get("sign", ""), gold=bool(o.get("gold")), bell=bool(o.get("bell")))))
json.dump(R, open(OUT, "w"), ensure_ascii=False, separators=(",", ":")); print(len(R), "채", "".join(sorted({c for r in R for c in r["hall"]["sign"]})))
