"""학교·대학·병원·공원 부지의 윤곽 → assets/world/campus.json. 이 안에 있는 쓰임을 모르는 건물은 상가나 빌라 대신 학교·공공 건물로 짓는다"""
import json, numpy as np, shapely, duckdb
from common import ll
q = duckdb.connect().sql("select class, geometry from '/home/user/geo-raw/land_use.parquet' where class in ('school','university','college','hospital','park')").fetchall(); R = []
for c, g in q:
    g = shapely.transform(shapely.from_wkb(bytes(g)), lambda p: np.stack(ll(p[:, 0], p[:, 1]), 1))
    for p in shapely.get_parts(shapely.make_valid(g)):
        if p.geom_type != "Polygon" or not (15000 < p.area < 3e6 if c == "park" else p.area > 3000): continue
        r = np.array(shapely.simplify(shapely.Polygon(p.exterior), 2.5).exterior.coords)[:-1]; R.append(np.round(r, 1).tolist())
json.dump(R, open("/home/user/seoul-open-world/assets/world/campus.json", "w"), separators=(",", ":")); print(len(R), "곳", sum(map(len, R)), "점")
