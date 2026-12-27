"""창고 외벽을 입은 큰 건물 가운데 공업지역, 철도, 공항이 아닌 곳에 있는 것을 도심 건물로 바꾼다.
지도에 용도가 적히지 않은 크고 낮은 건물을 04_tiles.py가 모두 창고(kind 6)로 두었기 때문이다. 04 다음에 한 번, 여러 번 돌려도 결과가 같다."""
import json, zlib, os, struct, sys
import numpy as np, shapely
from multiprocessing import get_context
sys.path.insert(0, os.path.dirname(__file__)); from common import load
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../assets/world/"); M = json.load(open(A+"world.json")); X0, X1, Z0, Z1 = M["tx0"], M["tx1"], M["tz0"], M["tz1"]; NX, NZ = X1-X0, Z1-Z0
IDX = np.fromfile(A+"tiles.idx", "<u4").reshape(-1, 2); BLOB = open(A+"tiles.bin", "rb").read(); N = 256
WORK = ("industrial", "works", "railway", "depot", "landfill", "port", "brownfield", "farmland", "farmyard", "greenhouse_horticulture", "military", "base", "airport", "aerodrome")
def job(a):
    lo, hi, polys = a; t = shapely.STRtree(shapely.from_wkb(polys)); out = {}; n = [0, 0]
    for k in range(lo, hi):
        o, l = IDX[k]; r = bytearray(zlib.decompress(BLOB[o:o+l])); nb = struct.unpack_from("<I", r, N*N)[0]; p = N*N+4; hit = False
        tx, tz = (k % NX+X0)*512.0, (k//NX+Z0)*512.0; crowd = nb*(3 if -12000 < tx < 18000 and -14000 < tz < 9000 else 1)   # 서울 안은 큰 건물 몇 채만 있는 타일도 도심이다
        for _ in range(nb):
            kd, fl, h, b, li, la, sd, m = struct.unpack_from("<BBHhHHBB", r, p)
            if kd == 6:
                n[0] += 1; q = np.frombuffer(r, "<i2", m*2, p+12).reshape(-1, 2).mean(0)/32.0
                # 둘레에 건물이 빽빽하고 공업지역에서 떨어진 것만
                if crowd > 45 and not len(t.query(shapely.Point(tx+q[0], tz+q[1]), predicate="dwithin", distance=90)): r[p] = 7 if sd % 10 < 6 else 5; n[1] += 1; hit = True
            p += 12+m*4
        if hit: out[k] = zlib.compress(bytes(r), 6)
    return out, n
if __name__ == "__main__":
    a, g = load("land_use", "true", "class"); w = [shapely.to_wkb(q) for q, c in zip(g, a["class"]) if c in WORK and q.area > 2500]
    rn = [shapely.to_wkb(shapely.LineString([r["a"], r["b"]]).buffer(1500)) for r in M["runways"]]; T = NX*NZ; cut = np.linspace(0, T, 25).astype(int); new = {}; tot = np.zeros(2, int)
    with get_context("fork").Pool(3) as p:
        for o, n in p.imap_unordered(job, [(cut[i], cut[i+1], w+rn) for i in range(24)]): new.update(o); tot += n
    blob = bytearray(); idx = np.zeros((T, 2), "<u4")
    for k in range(T): o, l = IDX[k]; z = new.get(k) or BLOB[o:o+l]; idx[k] = len(blob), len(z); blob += z
    open(A+"tiles.bin", "wb").write(blob); idx.tofile(A+"tiles.idx"); print("창고 건물", tot[0], "→ 도심 건물로", tot[1], "바뀐 타일", len(new))
