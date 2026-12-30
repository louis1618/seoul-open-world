"""아파트 단지: 지도의 단지 땅과 이름으로 동을 묶고, 단지마다 지은 때에 맞는 외벽 양식을 하나씩 준다. 가까운 단지끼리는 다른 양식을 고른다.
out: assets/world/estates.json.z  {"e": [[양식 이름, 이름]], "t": {"tx,tz": [첫 꼭짓점 x, z, 단지, ...]}}"""
import os
from common import *
import shapely, zlib, struct, json, re, looks
from collections import defaultdict, Counter
from scipy.spatial import cKDTree
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../assets/world/"); M = json.load(open(A+"world.json")); X0, X1, Z0, Z1 = M["tx0"], M["tx1"], M["tz0"], M["tz1"]; NX, NZ = X1-X0, Z1-Z0
IDX = np.fromfile(A+"tiles.idx", "<u4").reshape(-1, 2); BLOB = open(A+"tiles.bin", "rb").read(); N = 256
B = []
for j in range(NZ):
    for i in range(NX):
        o, l = IDX[j*NX+i]
        if not l: continue
        r = zlib.decompress(BLOB[o:o+l]); nb = struct.unpack_from("<I", r, N*N)[0]; o = N*N+4
        for _ in range(nb):
            k, fl, h, b, li, la, sd, m = struct.unpack_from("<BBHhHHBB", r, o); o += 12
            if k in (3, 10): p = np.frombuffer(r, "<i2", m*2, o).reshape(-1, 2); c = p.mean(0)/32; B.append((i+X0, j+Z0, int(p[0, 0]), int(p[0, 1]), fl, h/16, c[0]+(i+X0)*512, c[1]+(j+Z0)*512))
            o += m*4
B = np.array(B); P = B[:, 6:8]; F = B[:, 4]; n = len(B)
# 이름 있는 단지 땅. 겹치면 작은 것이 이긴다
la, lg = load("land_use", "class='residential'", "names.primary nm"); nm = np.array([x or "" for x in la["nm"]], object); has = np.array([bool(x) for x in nm]); lg, nm = lg[has], nm[has]; ar = shapely.area(lg)
g = np.full(n, -1); pi, gi = shapely.STRtree(lg).query(shapely.points(P), predicate="dwithin", distance=12.0)
for p, q in zip(pi, gi):
    if ar[q] < 900000 and (g[p] < 0 or ar[q] < ar[g[p]]): g[p] = q
# 이름 없는 동은 45 m 안의 비슷한 높이끼리 묶는다
from scipy.sparse import coo_matrix; from scipy.sparse.csgraph import connected_components
free = np.nonzero(g < 0)[0]; pr = cKDTree(P[free]).query_pairs(75, output_type="ndarray"); ok = np.abs(F[free[pr[:, 0]]]-F[free[pr[:, 1]]]) <= 4; pr = pr[ok]
_, lab = connected_components(coo_matrix((np.ones(len(pr)), (pr[:, 0], pr[:, 1])), shape=(len(free), len(free)))); g[free] = len(lg)+lab
ids, g = np.unique(g, return_inverse=True); E = len(ids); cnt = np.bincount(g); cen = np.column_stack([np.bincount(g, P[:, k])/cnt for k in (0, 1)]); fl = np.array([np.median(F[g == e]) for e in range(E)])
def clean(t):
    """외벽에 쓰는 짧은 이름: 지도 이름에서 동네, 차수, '아파트'를 걷어 낸다"""
    t = re.sub(r"\(.*?\)|\d+\s*(단지|차|블록|BL).*$|아파트.*$|제?\d+$", "", t.strip()).strip(); t = re.sub(r"(제|[A-Z]\d*)$", "", t).strip()
    for b in BRAND:
        if b in t: return b
    t = t.split()[-1] if t else ""; return t if 2 <= len(t) <= 5 and re.fullmatch(r"[가-힣]+", t) and not re.search("마을$|단지$|동$|타운$|빌라$|주택$|목동$", t) else ""
BRAND = ["래미안", "자이", "푸르지오", "힐스테이트", "아이파크", "롯데캐슬", "더샵", "e편한세상", "위브", "센트레빌", "어울림", "데시앙", "리슈빌", "스위첸", "꿈에그린", "하늘채", "휴먼시아", "주공", "현대홈타운", "현대", "우성", "한신", "한양", "삼익", "신동아", "미도", "은마", "시영", "진주", "장미", "극동", "대림", "두산", "벽산", "삼성", "쌍용", "동아", "대우", "경남", "우방", "건영", "청구", "한진", "선경", "미성", "럭키", "동부", "금호", "코오롱", "성원", "신성", "임광", "신시가지"]
NEW = {"래미안", "자이", "푸르지오", "힐스테이트", "아이파크", "롯데캐슬", "더샵", "e편한세상", "위브", "센트레빌", "어울림", "데시앙", "리슈빌", "스위첸", "꿈에그린", "하늘채", "휴먼시아"}
raw = [nm[i] if i < len(lg) else "" for i in ids]; txt = [clean(t) for t in raw]
def pool(e):
    f = fl[e]; new = txt[e] in NEW or re.search("디에이치|아크로|써밋|센트럴|파크리오|엘스|리센츠|트리지움|레이크|헬리오|그라시움|아르테온|포레|리버|팰리스", raw[e])
    if f >= 26: return looks.APT_TALL
    if new: return looks.APT_NEW
    return looks.APT_OLD if f <= 15.5 else looks.APT_MID
# 큰 단지부터: 700 m 안에서 이미 쓴 양식을 멀리한다
rng = np.random.default_rng(11); st = [None]*E; T = cKDTree(cen); sib = defaultdict(list)
for e in np.argsort(-cnt*(1+.2*rng.random(E))):
    c = pool(e); near = [q for q in T.query_ball_point(cen[e], 900) if st[q]]; w = Counter()
    for q in near: w[st[q]] += min(cnt[q], 30)/(60+np.hypot(*(cen[q]-cen[e])))
    # 이름이 같은 이웃 단지(1차, 2차)는 같은 옷을 입는다
    twin = [st[q] for q in near if txt[q] and txt[q] == txt[e] and st[q] in c and np.hypot(*(cen[q]-cen[e])) < 450]
    st[e] = twin[0] if twin else min(c, key=lambda s: w[s]*(1.0+0.3*c.index(s)/len(c))+0.02*rng.random())
out = defaultdict(list)
for (tx, tz, x, z, *_), e in zip(B, g): out[f"{int(tx)},{int(tz)}"] += [int(x), int(z), int(e)]
z = zlib.compress(json.dumps(dict(e=[[s, t] for s, t in zip(st, txt)], t=out), ensure_ascii=False, separators=(",", ":")).encode(), 9); open(A+"estates.json.z", "wb").write(z)
print("동", n, "단지", E, "이름", sum(map(bool, txt)), len(z)//1024, "KB"); print(Counter(st)); print(Counter(t for t in txt if t).most_common(60))
