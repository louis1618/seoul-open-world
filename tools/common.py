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
DST = "/home/user/seoul-open-world/assets/world/"
_t = pyproj.Transformer.from_crs("EPSG:4326", PROJ, always_xy=True)
_i = pyproj.Transformer.from_crs(PROJ, "EPSG:4326", always_xy=True)

def load_tiles(path):
    """tiles.bin 한 덩어리. 깃헙의 파일당 100 MB 제한 때문에 tiles.bin과 tiles.bin.2로 나누어 둔다."""
    import os
    b = open(path, "rb").read(); return b + open(path+".2", "rb").read() if os.path.exists(path+".2") else b

def save_tiles(path, b, cut=64 << 20):
    open(path, "wb").write(b[:cut]); open(path+".2", "wb").write(b[cut:])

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

class Land:
    """게임과 같은 땅 높이 (terrain.rs의 World::height): 16 m 격자의 이차 B-스플라인에, 길가를 고른 4 m 격자(03c_verge)를 더한다"""
    def __init__(self, fine=True, h=None):
        import os
        self.H = np.load(OUT+"height.npy") if h is None else h; self.H = self.H.reshape(NZ, NX); self.V = np.load(OUT+"verge.npy", mmap_mode="r") if fine and os.path.exists(OUT+"verge.npy") else None
    def __call__(self, x, z):
        x, z = np.asarray(x, float), np.asarray(z, float); u = np.clip((x-X0)/CELL, 1, NX-2.001); v = np.clip((z-Z0)/CELL, 1, NZ-2.001); i, j = np.rint(u).astype(int), np.rint(v).astype(int); k = lambda t: (.5*(.5-t)**2, .75-t*t, .5*(.5+t)**2); a, b = k(u-i), k(v-j)
        y = sum(self.H[j+q-1, i+p-1]*a[p]*b[q] for p in range(3) for q in range(3))
        if self.V is None: return y
        G = self.V; u = np.clip((x-X0)/4, 0, G.shape[1]-1.001); v = np.clip((z-Z0)/4, 0, G.shape[0]-1.001); i, j = u.astype(int), v.astype(int); a, b = u-i, v-j
        return y+.005*((G[j, i]*(1-a)+G[j, i+1]*a)*(1-b)+(G[j+1, i]*(1-a)+G[j+1, i+1]*a)*b)

KO = """coalesce(names.common['ko'], case when regexp_matches(names.primary, '[가-힣]') then names.primary end,
    list_filter(list_transform(coalesce(names.rules, []), lambda r: r.value), lambda v: regexp_matches(v, '[가-힣]'))[1], names.primary) nm"""   # 한국어 이름을 우선
