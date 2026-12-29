"""담장, 성곽, 옹벽, 방음벽: 지도(Overture infrastructure = OpenStreetMap)의 실제 자리를 그대로 쓴다. 군사·보안 시설 안은 뺀다.

walls.tsv.z 한 줄: 종류 \t 높이 m \t x,z x,z … (월드 좌표 0.1 m)
종류: 0 궁궐 담 1 성곽 2 옹벽 3 방음벽 4 기와 담 5 벽돌·콘크리트 담"""
import sys, zlib, numpy as np, shapely, duckdb
sys.path.insert(0, "tools")
from common import ll
R, OUT = "/home/user/geo-raw/", "assets/world/"
c = duckdb.connect()
L2 = lambda g: shapely.transform(g, lambda p: np.stack(ll(p[:, 0], p[:, 1]), 1))
def geo(q): return [(r[:-1], L2(shapely.from_wkb(bytes(r[-1])))) for r in c.sql(q).fetchall()]
mil = [g for _, g in geo(f"select class, geometry from '{R}land_use.parquet' where class in ('military','base','barracks','range','training_area')")]
mil += [g for _, g in geo(f"select class, geometry from '{R}infrastructure.parquet' where class='military_airport'")]
mil += [shapely.Point(*map(float, ll(o, a))).buffer(r) for a, o, r in ((37.5866, 126.9748, 230), (37.5856, 126.9804, 60), (37.5398, 127.0073, 230))]
SEC = "국방부|국방시설|국방컨벤션|합동참모|사령부|대통령 ?(관저|안가|경호|집무)|대통령실|대통령비서실|구치소|교도소|국가정보원|용유기지"
mil += [g.buffer(150) for _, g in geo(f"select names.primary, geometry from '{R}building.parquet' where regexp_matches(coalesce(names.primary,''), '{SEC}')")]
mil += [g.buffer(20) for _, g in geo(f"select names.primary, geometry from '{R}land_use.parquet' where regexp_matches(coalesce(names.primary,''), '{SEC}') or class='prison'")]
MIL = shapely.union_all(shapely.make_valid(np.array(mil, object))); shapely.prepare(MIL)
PAL = shapely.union_all([shapely.Point(*map(float, ll(o, a))).buffer(r) for a, o, r in ((37.5790, 126.9770, 520), (37.5810, 126.9925, 430), (37.5790, 126.9955, 300), (37.5745, 126.9940, 330), (37.5658, 126.9750, 230), (37.5712, 126.9683, 210), (37.5764, 126.9870, 100))])
HAN = shapely.union_all([shapely.Point(*map(float, ll(o, a))).buffer(r) for a, o, r in ((37.5826, 126.9850, 420), (37.5770, 126.9715, 330), (37.5735, 126.9880, 200), (37.5590, 126.9935, 200), (37.6540, 126.9450, 500))])
import json
PITS = shapely.union_all([shapely.LineString([v["a"], v["b"]]).buffer(v["w"]+3, cap_style="flat") for v in (e.get("valley") for e in json.load(open(OUT+"monuments.json"))) if v])   # 땅을 갈라 낸 건물(ECC)은 유리벽이 제 벽이다
SNM, HALL = shapely.Point(4493.7, -3829.0), shapely.Point(4636.6, -5888.6)
out = []; n = [0]*6; km = [0.0]*6
for (cls, h, tags), g in geo(f"select class, height, source_tags, geometry from '{R}infrastructure.parquet' where class in ('wall','city_wall','retaining_wall')"):
    t = dict(tags or {}); noise = t.get("wall") == "noise_barrier"
    if t.get("landuse") or t.get("building") or t.get("indoor") or t.get("location") == "underground" or (t.get("level", "0") not in ("0", "")) or (t.get("layer", "0") != "0" and not noise): continue
    k = 3 if noise else 1 if cls == "city_wall" and not PAL.intersects(g) else 2 if cls == "retaining_wall" else 0 if PAL.intersects(g) else 4 if HAN.intersects(g) else 5
    if noise and t.get("layer", "0") != "0": continue
    try: h = float(h)
    except (TypeError, ValueError): h = 0
    h = min(h if h > .25 else {0: 2.6, 1: 4.0, 2: 1.3, 3: 4.0, 4: 2.0, 5: 1.9}[k], 7.0)
    if k == 0 and cls == "city_wall": h = max(h, 4.6)   # 경복궁 바깥담 (사진: 광화문 육축의 절반 남짓)
    lines = [shapely.LineString(r.coords) for p in shapely.get_parts(g) for r in ([p.exterior, *p.interiors] if p.geom_type == "Polygon" else [p])]
    for l in lines:
        l = shapely.simplify(shapely.difference(l, MIL), .12)
        if k == 2 and l.distance(HALL) < 40: continue   # 근정전 월대는 전각과 함께 따로 세운다 (palace.rs)
        l = shapely.difference(l, PITS)
        if l.distance(SNM) < 45: l = shapely.difference(l, SNM.buffer(18.5)); k, h = 1, 6.9   # 숭례문 양쪽에 되살린 성곽
        for s in shapely.get_parts(l):
            if s.geom_type != "LineString" or s.length < 1.5: continue
            q = shapely.get_coordinates(s); out.append(f"{k}\t{h:.1f}\t"+" ".join(f"{x:.1f},{z:.1f}" for x, z in q)); n[k] += 1; km[k] += s.length/1000
open(OUT+"walls.tsv.z", "wb").write(zlib.compress("\n".join(out).encode(), 9)); print(n, [round(v, 1) for v in km], len(out))
