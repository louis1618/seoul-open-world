"""공통 좌표계와 격자. x=동쪽(m), z=남쪽(m), 원점=여의도."""
import numpy as np, pyproj, duckdb
LAT0, LON0 = 37.5255, 126.9245
PROJ = f"+proj=tmerc +lat_0={LAT0} +lon_0={LON0} +k=1 +ellps=WGS84 +units=m +no_defs"
TILE = 512
TX0, TX1 = -92, 53      # 타일 열 범위 [TX0, TX1)
TZ0, TZ1 = -40, 24      # 타일 행 범위 (z=남쪽이 +)
X0, X1, Z0, Z1 = TX0*TILE, TX1*TILE, TZ0*TILE, TZ1*TILE
CELL = 16
NX, NZ = (X1-X0)//CELL + 1, (Z1-Z0)//CELL + 1
RAW, OUT = "/home/user/geo-raw/", "/home/user/geo-work/"
_t = pyproj.Transformer.from_crs("EPSG:4326", PROJ, always_xy=True)
_i = pyproj.Transformer.from_crs(PROJ, "EPSG:4326", always_xy=True)

def ll(lon, lat):
    e, n = _t.transform(lon, lat); return e, -np.asarray(n)

def to_ll(x, z): return _i.transform(x, -np.asarray(z))

def load(file, where="true", cols="", area=False):
    """parquet → (속성 dict 목록, shapely 도형 배열[x,z])"""
    import shapely
    c = duckdb.connect(); c.execute("LOAD spatial")
    sel = "ST_AsWKB(geometry) g" + (", " + cols if cols else "")
    t = c.sql(f"select {sel} from '{RAW}{file}.parquet' where {where}").to_arrow_table()
    g = shapely.from_wkb(np.array(t["g"].to_pylist(), dtype=object))
    def f(a):
        x, z = ll(a[:, 0], a[:, 1]); return np.column_stack([x, z])
    g = shapely.transform(g, f)
    return {k: t[k].to_pylist() for k in t.column_names if k != "g"}, g

KO = """coalesce(names.common['ko'], case when regexp_matches(names.primary, '[가-힣]') then names.primary end,
    list_filter(list_transform(coalesce(names.rules, []), lambda r: r.value), lambda v: regexp_matches(v, '[가-힣]'))[1], names.primary) nm"""   # 한국어 이름을 우선
