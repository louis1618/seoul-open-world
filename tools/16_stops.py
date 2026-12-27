"""지하철 출입구(번호·역 이름·노선)와 버스 정류장(이름·가운데 차로) → assets/world/stops.tsv.z
자료: OpenStreetMap (ODbL). 출입구는 Overpass API, 정류장은 Overture infrastructure."""
import sys, json, re, zlib, duckdb, shapely, numpy as np
sys.path.insert(0, "/home/user/seoul-open-world/tools")
from common import *
import exits
from collections import Counter, defaultdict
R = RAW.rstrip("/")+"/infrastructure.parquet"; q = duckdb.connect().execute(f"select class, names.primary, geometry, to_json(source_tags), to_json(names.common) from '{R}' where class in ('bus_stop','stop_position','subway_station','railway_station')").fetchall()
st = []; info = {}; codes = defaultdict(set); bus = []; lines = defaultdict(set)
for k, n, g, t, nm in q:
    p = shapely.from_wkb(bytes(g)).centroid; x, z = ll(p.x, p.y); t = json.loads(t or "{}")
    if not n: continue
    if k == "bus_stop":
        md = "(중)" in n or "중앙차로" in n; n = re.sub(r"\((중|경유|가상)\)|\s+", "", n); bus.append((x, z, n, md))
    else:
        s = re.sub(r"역$|\(.*\)", "", n).strip(); st.append((x, z, s)); r = t.get("ref", ""); nm = json.loads(nm or "{}"); kana = re.sub(r"[\(（\[].*", "", nm.get("ja", "")).strip()
        if s not in info or (k != "stop_position" and nm.get("zh")): info[s] = [re.sub(r" Station$| ?\(.*", "", nm.get("en", "")), nm.get("zh", ""), kana if re.search("[ァ-ヶ]", kana) else ""]
        for c in re.split(r"[;,/ ]", r):
            if re.fullmatch(r"\d{3,4}(-\d)?", c) and (t.get("subway") == "yes" or t.get("station") == "subway" or k != "railway_station"): lines[s].add(c[0] if len(c.split("-")[0]) == 3 else ""); codes[s].add(c)
bad = {s: (sorted(codes[s]), exits.REF[s]) for s in exits.REF if s in codes and {c for c in codes[s] if re.fullmatch(r"[1-9]\d\d", c)}-set(exits.REF[s])}; print("번호가 다른 역", bad)
for s, r in exits.REF.items(): codes[s] = set(r); lines[s] |= {"5" if c[0] == "P" else c[0] for c in r}
S = np.array([a[:2] for a in st]); out = []; inb = lambda x, z: TX0*512 < x < TX1*512 and TZ0*512 < z < TZ1*512
for e in json.load(open("/home/user/geo-raw/osm/ent.json"))["elements"]:
    t = e.get("tags", {})
    if t.get("railway") != "subway_entrance": continue
    x, z = ll(e["lon"], e["lat"]); no = re.sub(r"[^0-9A-Z\-]", "", t.get("ref", ""))[:4]; m = re.match(r"(.+?)역(?!사)", t.get("description", "") or t.get("name", "")); d = np.hypot(*(S-[x, z]).T); i = int(d.argmin())
    n = m.group(1).split()[-1] if m else st[i][2] if d[i] < 500 else ""
    n = re.sub(r"\(.*", "", exits.FIX.get(n, n))
    # 경의중앙선 신촌역은 2호선 신촌역과 이름만 같다
    own = n != "신촌" or x < 1400; nm = info.get(n, ["", "", ""]); nm = [nm[0] or exits.EN.get(n, ""), *nm[1:]]
    if inb(x, z) and n and no: out.append(("E", x, z, n, no, "".join(sorted(lines.get(n, set()))) if own else "", *nm, "" if not own else " ".join(sorted(c for c in codes.get(n, ()) if n in exits.REF or len(c.split("-")[0]) == 3))))
seen = set()
for x, z, n, md in bus:
    k = (round(x/6), round(z/6))
    if inb(x, z) and k not in seen: seen.add(k); out.append(("B", x, z, n, "c" if md else "", ""))
out = [(*a, *("".join(map(str, exits.style(a[3], a[4], a[5], r))) for r in (False, True))) if a[0] == "E" else a for a in out]
s = "\n".join("\t".join([a[0], f"{a[1]:.1f}", f"{a[2]:.1f}", *a[3:]]) for a in out); open("/home/user/seoul-open-world/assets/world/stops.tsv.z", "wb").write(zlib.compress(s.encode(), 9))
c = Counter("".join(a[3]+a[4] for a in out)); c.update("".join("".join(a[6:9]) for a in out if a[0] == "E")); json.dump(c, open(OUT+"stop_chars.json", "w"), ensure_ascii=False); print(Counter(a[0]+a[4][:1] if a[0] == "B" else "E" for a in out), len(c), [a for a in out if a[0] == "E" and a[3] in ("종각", "광화문")][:6])
