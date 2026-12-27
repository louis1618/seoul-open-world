"""지하철 출입구(번호·역 이름·노선)와 버스 정류장(이름·가운데 차로) → assets/world/stops.tsv.z
자료: OpenStreetMap (ODbL). 출입구는 Overpass API, 정류장은 Overture infrastructure."""
import sys, json, re, zlib, duckdb, shapely, numpy as np
sys.path.insert(0, "/home/user/seoul-open-world/tools")
from common import *
from collections import Counter, defaultdict
R = RAW.rstrip("/")+"/infrastructure.parquet"; q = duckdb.connect().execute(f"select class, names.primary, geometry, to_json(source_tags) from '{R}' where class in ('bus_stop','stop_position','subway_station','railway_station')").fetchall()
st = []; bus = []; lines = defaultdict(set)
for k, n, g, t in q:
    p = shapely.from_wkb(bytes(g)).centroid; x, z = ll(p.x, p.y); t = json.loads(t or "{}")
    if not n: continue
    if k == "bus_stop":
        md = "(중)" in n or "중앙차로" in n; n = re.sub(r"\((중|경유|가상)\)|\s+", "", n); bus.append((x, z, n, md))
    else:
        s = re.sub(r"역$|\(.*\)", "", n).strip(); st.append((x, z, s)); r = t.get("ref", "")
        for c in re.split(r"[;,/ ]", r):
            if re.fullmatch(r"\d{3,4}(-\d)?", c) and (t.get("subway") == "yes" or t.get("station") == "subway" or k != "railway_station"): lines[s].add(c[0] if len(c.split("-")[0]) == 3 else "")
S = np.array([a[:2] for a in st]); out = []; inb = lambda x, z: TX0*512 < x < TX1*512 and TZ0*512 < z < TZ1*512
for e in json.load(open("/home/user/geo-raw/osm/ent.json"))["elements"]:
    t = e.get("tags", {})
    if t.get("railway") != "subway_entrance": continue
    x, z = ll(e["lon"], e["lat"]); no = re.sub(r"[^0-9A-Z\-]", "", t.get("ref", ""))[:4]; m = re.match(r"(.+?)역", t.get("description", "") or t.get("name", "")); d = np.hypot(*(S-[x, z]).T); i = int(d.argmin())
    n = m.group(1).split()[-1] if m else st[i][2] if d[i] < 500 else ""
    if inb(x, z) and n and no: out.append(("E", x, z, n, no, "".join(sorted(lines.get(n, set())))))
seen = set()
for x, z, n, md in bus:
    k = (round(x/6), round(z/6))
    if inb(x, z) and k not in seen: seen.add(k); out.append(("B", x, z, n, "c" if md else "", ""))
s = "\n".join("\t".join([a[0], f"{a[1]:.1f}", f"{a[2]:.1f}", *a[3:]]) for a in out); open("/home/user/seoul-open-world/assets/world/stops.tsv.z", "wb").write(zlib.compress(s.encode(), 9))
c = Counter("".join(a[3]+a[4] for a in out)); json.dump(c, open(OUT+"stop_chars.json", "w"), ensure_ascii=False); print(Counter(a[0]+a[4][:1] if a[0] == "B" else "E" for a in out), len(c), [a for a in out if a[0] == "E" and a[3] in ("종각", "광화문")][:6])
