"""정보가 없어 맨바닥으로 남은 땅을 실제 서울처럼 채운다: 강변과 산자락은 풀, 물가는 갈대, 아파트 둘레는 화단.
04_tiles.py 다음에 딱 한 번만 돌린다. 이미 채운 땅에 또 돌리면 풀이 더 번진다."""
import json, zlib, sys, os, struct
import numpy as np
from multiprocessing import get_context
from scipy import ndimage as nd
A = os.path.join(os.path.dirname(__file__), "../assets/world/"); M = json.load(open(A+"world.json")); X0, X1, Z0, Z1 = M["tx0"], M["tx1"], M["tz0"], M["tz1"]; NX, NZ = X1-X0, Z1-Z0
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from common import load_tiles, save_tiles
IDX = np.fromfile(A+"tiles.idx", "<u4").reshape(-1, 2); BLOB = load_tiles(A+"tiles.bin"); C16 = np.frombuffer(zlib.decompress(open(A+"cover16.bin", "rb").read()), np.uint8).reshape(NZ*32, NX*32)
N = 256; H = 48   # 둘레로 더 읽는 칸 (96 m)
def raw(i, j): o, l = IDX[j*NX+i]; return zlib.decompress(BLOB[o:o+l])
def cov(i, j): return np.frombuffer(raw(i, j), np.uint8, N*N).reshape(N, N)
lab, n = nd.label(C16 == 4); big = np.bincount(lab.ravel(), minlength=n+1) > 700; big[0] = False; RIVER = big[lab]; NEAR = nd.distance_transform_edt(~RIVER) if n else None   # 16 m 칸
def noise(i, j, cell, seed, n=N+2*H):
    """타일이 달라도 이어지는 값 잡음"""
    gx = (np.arange(n)-H+i*N)/cell; gz = (np.arange(n)-H+j*N)/cell; ix, iz = np.floor(gx).astype(np.int64), np.floor(gz).astype(np.int64); fx, fz = gx-ix, gz-iz; fx = fx*fx*(3-2*fx); fz = fz*fz*(3-2*fz)
    h = lambda a, b: (((a*374761393+b*668265263+seed*974711) ^ ((a*374761393+b*668265263+seed*974711) >> 13))*1274126177 & 0xFFFFFF)/0xFFFFFF
    v = lambda dx, dz: h((ix+dx)[None, :], (iz+dz)[:, None])
    a = v(0, 0)*(1-fx)+v(1, 0)*fx; b = v(0, 1)*(1-fx)+v(1, 1)*fx; return a*(1-fz[:, None])+b*fz[:, None]
def tall(r):
    """이 타일의 아파트(kind 3, 10) 외곽선"""
    nb = struct.unpack_from("<I", r, N*N)[0]; o = N*N+4; out = []
    for _ in range(nb):
        k, fl, h, b, li, la, sd, m = struct.unpack_from("<BBHhHHBB", r, o); o += 12; p = np.frombuffer(r, "<i2", m*2, o).reshape(-1, 2)/32.0; o += m*4
        if k in (3, 10) and h/16. > 15: out.append(p)
    return out
def job(j):
    from PIL import Image, ImageDraw
    out = []; got = np.zeros(4, int); cache = {}
    def get(i, k):
        if (i, k) not in cache: cache[i, k] = cov(i, k) if 0 <= i < NX and 0 <= k < NZ else np.full((N, N), 2, np.uint8)
        return cache[i, k]
    for i in range(NX):
        r = raw(i, j); c = np.frombuffer(r, np.uint8, N*N).reshape(N, N)
        for k in [k for k in cache if k[0] < i-1]: del cache[k]
        free = ((c & 160) == 0) & (((c & 31) == 0) | ((c & 31) == 7))
        if not free.any(): out.append(None); continue
        w = np.vstack([np.hstack([get(i+a, j+b)[(-H if b < 0 else 0):(H if b > 0 else None), (-H if a < 0 else 0):(H if a > 0 else None)] for a in (-1, 0, 1)]) for b in (-1, 0, 1)])
        bld = (w & 128) > 0; road = (w & 160) == 32; k = w & 31; empty = ((w & 160) == 0) & (k == 0)
        db = nd.distance_transform_edt(~bld)*2; dr = nd.distance_transform_edt(~road)*2; new = w.copy(); n1 = noise(i, j, 11, 1); n2 = noise(i, j, 3.5, 2)
        y0, x0 = j*32-H//8, i*32-H//8; ys = np.clip(np.arange(N+2*H)//8+y0, 0, NZ*32-1); xs = np.clip(np.arange(N+2*H)//8+x0, 0, NX*32-1); river = NEAR[np.ix_(ys, xs)]*16
        # 1) 한강과 큰 하천 가: 잔디, 물가 6~14 m는 갈대
        bank = empty & (river < 150) & (db > 8+6*n1); new[bank] = 1
        wet = ((w & 160) == 0) & (k == 4); dw = nd.distance_transform_edt(~wet)*2; reed = (new == 1) & (river < 60) & (dw < 3+12*n1) & (dr > 5); new[reed] = 14
        # 2) 둘레가 거의 풀과 숲인 빈터와 산자락: 풀밭, 드문드문 덤불
        soft = np.isin(k, (1, 2, 5, 14)) & ((w & 160) == 0); firm = ((w & 160) == 0) & (k != 0) | bld
        s = nd.uniform_filter(soft.astype(np.float32), 41); f = nd.uniform_filter((firm & ~soft).astype(np.float32), 41)
        wild = (new == 0) & (s > 0.16) & (s > 2.6*f) & (db > 5) & (dr > 1); new[wild] = np.where(n1[wild] > 0.58, 5, 1)
        # 3) 넓은 빈터의 안쪽(건물과 길에서 멀다)은 풀이 덮는다
        yard = (new == 0) & (db > 24+12*n1) & (dr > 15+8*n1); new[yard] = np.where(n1[yard] > 0.62, 5, 1)
        # 4) 고층 아파트 둘레의 화단: 벽에서 6 m 안쪽, 드나드는 문 앞은 비운다
        im = Image.new("L", (N+2*H, N+2*H)); d = ImageDraw.Draw(im); any_ = False
        for p in tall(r):
            any_ = True; d.polygon([(float(a)/2+H, float(b)/2+H) for a, b in p], fill=1, outline=1)
        if any_:
            da = nd.distance_transform_edt(np.asarray(im) == 0)*2; bed = np.isin(new, (0, 7)) & ((w & 160) == 0) & (da > 0) & (da < 5.5+5*n1) & (dr > 2) & (noise(i, j, 7, 3) > 0.30); new[bed] = 1; got[3] += bed[H:-H, H:-H].sum()
        # 5) 숭례문 둘레의 마사토는 실제로 깔린 잿빛 판석으로
        gx = (np.arange(N+2*H)-H+(i+X0)*N)*2+1-4490; gz = (np.arange(N+2*H)-H+(j+Z0)*N)*2+1+3820
        if np.abs(gx).min() < 75 and np.abs(gz).min() < 75: sand = ((new & 31) == 3) & (np.hypot(gx[None, :], gz[:, None]) < 75); new[sand] = new[sand]-3+6
        # 6) 풀밭을 비스듬히 가로지르는 한 칸짜리 오솔길은 끊겨 보인다: 두 칸으로 넓힌다
        flat = (new & 160) == 0; k2 = new & 31; way = flat & (k2 == 12); thin = way & ~nd.binary_opening(way, np.ones((2, 2))); wide = nd.binary_dilation(thin, np.ones((2, 2)), origin=(-1, -1)) & flat & np.isin(k2, (1, 5, 14)); new[wide] = 12
        cut = slice(H, -H); got[:3] += [m[cut, cut].sum() for m in (bank, wild, yard)]; q = new[cut, cut]
        out.append(None if (q == c).all() else q.astype(np.uint8))
    rows = [out[i].tobytes() if out[i] is not None else None for i in range(NX)]
    z = [None if q is None else zlib.compress(q+raw(i, j)[N*N:], 6) for i, q in enumerate(rows)]
    low = C16[j*32:j*32+32].copy()
    for i, q in enumerate(out):
        if q is not None: l = q[4::8, 4::8]; low[:, i*32:i*32+32] = np.where(l & 128, 20, l & 63)
    return j, z, low, got
if __name__ == "__main__":
    dst = sys.argv[1] if len(sys.argv) > 1 else A
    with get_context("fork").Pool(4) as pool: res = {j: v for j, *v in pool.imap_unordered(job, range(NZ))}
    blob = []; idx = []; off = 0; got = sum(res[j][2] for j in range(NZ))
    for j in range(NZ):
        for i in range(NX):
            c = res[j][0][i]; o, l = IDX[j*NX+i]; c = BLOB[o:o+l] if c is None else c; idx.append((off, len(c))); blob.append(c); off += len(c)
    save_tiles(dst+"/tiles.bin", b"".join(blob)); open(dst+"/tiles.idx", "wb").write(np.array(idx, "<u4").tobytes()); open(dst+"/cover16.bin", "wb").write(zlib.compress(np.vstack([res[j][1] for j in range(NZ)]).tobytes(), 9))
    print("채운 넓이(km²): 물가 %.1f, 산자락 %.1f, 빈터 %.1f, 화단 %.1f" % tuple(got*4/1e6), "크기", off)
