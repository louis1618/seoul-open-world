"""지하철: 지도의 실제 선로 두 줄과 정차 위치를 노선마다 이어 붙이고, 땅속·고가의 높이를 푼다 → assets/world/metro.json.z
선로의 평면 위치와 역 순서는 지도(Overture/OSM) 그대로다. 땅속 깊이는 지도에 적힌 층수로 어림한다."""
import sys, os, json, zlib, pickle, re, collections, numpy as np, shapely, scipy.sparse as sp, scipy.sparse.linalg as sl
from scipy.spatial import cKDTree
sys.path.insert(0, os.path.dirname(__file__)); from common import *
H = np.load(OUT+"height.npy"); H = H.reshape(NZ, NX) if H.ndim == 1 else H
ground = Land()
# 이름, 영어, 색, 지도의 선로 이름들, 량 수, 우측통행, 고리
LINES = [
 ("1", "1호선", "Line 1", (0, 82, 164), ["서울 지하철 1호선", "경원선", "경부선", "경인선"], 10, False, "의정부 회룡 망월사 도봉산 도봉 방학 창동 녹천 월계 광운대 석계 신이문 외대앞 회기 청량리 제기동 신설동 동묘앞 동대문 종로5가 종로3가 종각 시청 서울역 남영 용산 노량진 대방 신길 영등포 신도림 구로 구일 개봉 오류동 온수 역곡 소사 부천 중동 송내 부개 부평 백운 동암 간석 주안 도화 제물포 도원 동인천 인천"),
 ("1s", "1호선", "Line 1", (0, 82, 164), ["경부선"], 10, False, "구로 가산디지털단지 독산 금천구청 석수 관악"),
 ("2", "2호선", "Line 2", (0, 166, 63), ["2호선"], 10, True, None), ("2a", "2호선", "Line 2", (0, 166, 63), ["성수지선"], 4, True, None), ("2b", "2호선", "Line 2", (0, 166, 63), ["신정지선"], 6, True, "신도림 도림천 양천구청 신정네거리 까치산"),
 ("3", "3호선", "Line 3", (239, 124, 28), ["3호선", "일산선"], 10, True, None), ("4", "4호선", "Line 4", (0, 160, 233), ["4호선", "진접선", "과천선"], 10, True, None),
 ("5", "5호선", "Line 5", (153, 108, 172), ["5호선", "하남선"], 8, True, None), ("5m", "5호선", "Line 5", (153, 108, 172), ["마천지선"], 8, True, None),
 ("6", "6호선", "Line 6", (205, 124, 47), ["6호선"], 8, True, ("신내 봉화산 화랑대 태릉입구 석계 돌곶이 상월곡 월곡 고려대 안암 보문 창신 동묘앞 신당 청구 약수 버티고개 한강진 이태원 녹사평 삼각지 효창공원앞 공덕 대흥 광흥창 상수 합정 망원 마포구청 월드컵경기장 디지털미디어시티 증산 새절 응암 역촌 불광 독바위 연신내 구산 응암", "응암 새절 증산 디지털미디어시티 월드컵경기장 마포구청 망원 합정 상수 광흥창 대흥 공덕 효창공원앞 삼각지 녹사평 이태원 한강진 버티고개 약수 청구 신당 동묘앞 창신 보문 안암 고려대 월곡 상월곡 돌곶이 석계 태릉입구 화랑대 봉화산 신내")), ("7", "7호선", "Line 7", (116, 127, 0), ["7호선"], 8, True, None), ("8", "8호선", "Line 8", (230, 24, 108), ["8호선", "별내선"], 6, True, None),
 ("9", "9호선", "Line 9", (189, 176, 146), ["9호선"], 6, True, "개화 김포공항 공항시장 신방화 마곡나루 양천향교 가양 증미 등촌 염창 신목동 선유도 당산 국회의사당 여의도 샛강 노량진 노들 흑석 동작 구반포 신반포 고속터미널 사평 신논현 언주 선정릉 삼성중앙 봉은사 종합운동장 삼전 석촌고분 석촌 송파나루 한성백제 올림픽공원 둔촌오륜 중앙보훈병원"),
 ("SB", "신분당선", "Shinbundang Line", (212, 0, 59), ["신분당선"], 6, True, None), ("BD", "수인분당선", "Suin–Bundang Line", (250, 190, 0), ["분당선"], 6, False, None),
 ("AR", "공항철도", "AREX", (0, 144, 210), ["인천국제공항선"], 6, True, None), ("UI", "우이신설선", "Ui–Sinseol Line", (176, 206, 24), ["우이신설선"], 2, True, None), ("SL", "신림선", "Sillim Line", (103, 137, 202), ["신림선"], 3, True, None),
 ("GJ", "경의중앙선", "Gyeongui–Jungang Line", (119, 196, 163), ["경의선", "경원선", "중앙선"], 8, False, "운정 야당 탄현 일산 풍산 백마 곡산 대곡 능곡 행신 강매 한국항공대 수색 디지털미디어시티 가좌 홍대입구 서강대 공덕 효창공원앞 용산 이촌 서빙고 한남 옥수 응봉 왕십리 청량리 회기 중랑 상봉 망우 양원 구리 도농 양정 덕소 도심"),
 ("GC", "경춘선", "Gyeongchun Line", (12, 142, 114), ["경춘선", "중앙선"], 8, False, "상봉 망우 신내 갈매 별내 퇴계원 사릉 금곡"),
 ("GX", "GTX-A", "GTX-A", (154, 98, 146), ["수도권광역급행철도에이선"], 8, True, None), ("GG", "김포골드라인", "Gimpo Goldline", (160, 125, 20), ["김포 골드라인"], 2, True, None)]
ALIAS = {"당고개": "불암산", "뚝섬유원지": "자양", "Bomun": "보문", "삼양": "삼양"}
clean = lambda n: ALIAS.get(re.sub(r"\s*\(.*?\)", "", n or "").strip(), re.sub(r"\s*\(.*?\)", "", n or "").strip())
R, P = pickle.load(open(OUT+"metro/raw.pkl", "rb")); back = lambda g: shapely.transform(g, lambda p: np.stack(ll(p[:, 0]/88290+126.9245, -p[:, 1]/110950+37.5255), 1))
R = [(n, k, back(g), lv, fl) for n, k, g, lv, fl, _ in R if k != "unknown"]
stops = [(clean(p[1]), p[3], p[2], back(p[4])) for p in P if p[0] == "stop_position" and (p[3] or {}).get("railway") and p[1]]
en = {}; ref = collections.defaultdict(collections.Counter)
for p in P:
    t = p[3] or {}
    if p[1] and p[0] in ("subway_station", "railway_station", "stop_position"):
        for k in ("name:en", "official_name:en"):
            if t.get(k) and re.search("[A-Za-z]", t[k]): en.setdefault(clean(p[1]), re.sub(r"\s*\(.*?\)| Station$", "", t[k]))
        if t.get("ref"): ref[clean(p[1])][t["ref"]] += 1
def verts(i):
    """선로 하나의 점, 종류(0 땅 1 고가 2 굴), 층"""
    n, k, g, lv, fl = R[i]; xy = shapely.get_coordinates(g); s = np.r_[0, np.cumsum(np.hypot(*np.diff(xy, axis=0).T))]; cut = sorted({b for q in (lv or [])+(fl or []) for b in (q.get("between") or [])})
    ss = np.unique(np.round(np.r_[s, [c*s[-1] for c in cut], np.arange(0, s[-1], 12.0)], 2)); q = np.c_[np.interp(ss, s, xy[:, 0]), np.interp(ss, s, xy[:, 1])]; m = np.clip(ss/s[-1], 1e-6, 1-1e-6); t = np.zeros(len(ss), int); l = np.zeros(len(ss), int)
    for r in lv or []: a, b = r.get("between") or (0, 1); l[(m >= a) & (m <= b)] = r["value"]
    for r in fl or []:
        a, b = r.get("between") or (0, 1); w = (m >= a) & (m <= b)
        if "is_bridge" in r["values"]: t[w] = 1
        if "is_tunnel" in r["values"]: t[w] = 2
    t[(l > 0) & (t == 0)] = 1; t[(l < 0) & (t == 0)] = 2; return q, t, l
V = [verts(i) for i in range(len(R))]
def graph(names, extra):
    """이름 있는 선로를 잇는 그래프. extra: 이름 없는 짧은 이음 선로도 쓴다 (벌점)"""
    ids = {}; pts = []; ty = []; lv = []; A = []; B = []; W = []
    for i, (n, k, g, *_ ) in enumerate(R):
        ok = n in names
        if not ok and not (extra and n is None and g.length < 1500): continue
        q, t, l = V[i]; idx = []
        for p, a, b in zip(q, t, l):
            key = (round(p[0]*2), round(p[1]*2))
            if key not in ids: ids[key] = len(pts); pts.append(p); ty.append(a); lv.append(b)
            idx.append(ids[key])
        d = np.hypot(*np.diff(q, axis=0).T); A += idx[:-1]; B += idx[1:]; W += list(np.maximum(d, .01)*(1 if ok else 6))
    n = len(pts); M = sp.csr_matrix((W+W, (A+B, B+A)), shape=(n, n)); return np.array(pts), np.array(ty), np.array(lv), M
from scipy.sparse.csgraph import dijkstra
def route(names, seq, seq2=None):
    """역 차례대로 가장 짧은 선로를 잇되, 방향마다 다른 정차 위치를 쓴다"""
    pts, ty, lv, M = graph(names, True); T = cKDTree(pts); out = []; used = set()
    for seq in (seq, seq2 or seq[::-1]):
        cand = []
        for nm in seq:
            c = {}
            for n, t, l, g in stops:
                if n == nm: d, j = T.query((g.x, g.y)); c.setdefault(int(j), d) if d < 6 else None
            cand.append(list(c)[:14])
        miss = [n for n, c in zip(seq, cand) if not c]; seq = [n for n, c in zip(seq, cand) if c]; cand = [c for c in cand if c]
        if miss: print("   정차 위치를 못 찾은 역:", " ".join(miss))
        cost = [np.array([5e3*(j in used) for j in cand[0]], float)]; prev = []
        for a, b in zip(cand[:-1], cand[1:]):
            D = dijkstra(M, directed=False, indices=a, limit=14000)[:, b]; tot = cost[-1][:, None]+D+np.array([[5e3*(j in used) for j in b]]); prev.append(tot.argmin(0)); cost.append(np.minimum(tot.min(0), 1e9))
        k = int(cost[-1].argmin()); ch = [k]
        for p in prev[::-1]: k = int(p[k]); ch.append(k)
        nodes = [c[i] for c, i in zip(cand, ch[::-1])]; used |= set(nodes); path = [nodes[0]]; at = [0]
        for a, b in zip(nodes[:-1], nodes[1:]):
            d, pr = dijkstra(M, directed=False, indices=a, return_predecessors=True, limit=14000); q = [b]
            while q[-1] != a and pr[q[-1]] >= 0: q.append(pr[q[-1]])
            if q[-1] != a: print("   끊김", a, b); q.append(a)
            path += q[::-1][1:]; at.append(len(path)-1)
        out.append((pts[path], ty[path], lv[path], [(at[i], seq[i]) for i in range(len(seq))]))
    return out
def chains(names):
    """이름 붙은 선로가 방향마다 한 줄로 이어진 노선"""
    m = shapely.line_merge(shapely.MultiLineString([R[i][2] for i in range(len(R)) if R[i][0] in names])); g = sorted(shapely.get_parts(m), key=lambda q: -q.length)[:2]
    Q = [V[i] for i in range(len(R)) if R[i][0] in names]; T = cKDTree(np.concatenate([q[0] for q in Q])); ty, lv = np.concatenate([q[1] for q in Q]), np.concatenate([q[2] for q in Q]); out = []
    for l in g: l = shapely.segmentize(l, 12.0); c = shapely.get_coordinates(l); k = T.query(c)[1]; out.append([c, ty[k], lv[k], None, bool(l.is_closed)])
    return out
def orient(tr, right):
    """나란한 두 선로에서 달리는 방향: 우측통행이면 맞은편 선로가 왼쪽에 있다"""
    for a in (0, 1):
        p, q = tr[a][0], tr[1-a][0]; T = cKDTree(q); m = np.arange(3, len(p)-3, 7); d, j = T.query(p[m]); f = p[m+2]-p[m-2]; r = q[j]-p[m]; ok = (d > 2.5) & (d < 26); side = np.sign(f[ok, 0]*r[ok, 1]-f[ok, 1]*r[ok, 0]).sum()   # z가 남쪽이라 +는 오른쪽
        if (side > 0) == right and ok.sum() > 5: tr[a] = flip(tr[a])
    return tr
def flip(t): n = len(t[0]); return [t[0][::-1], t[1][::-1], t[2][::-1], [(n-1-i, m) for i, m in t[3][::-1]]]+list(t[4:])
def main():
    SP = [(clean(p[1]), p[3] or {}, back(p[4]).centroid) for p in P if p[0] in ("subway_station", "railway_station") and p[1]]
    out = []; tree = shapely.STRtree([g for *_, g in stops])
    for lid, nm, e, col, names, cars, right, seq in LINES:
        if seq: tr = [list(t)+[False] for t in route(names, *[q.split() for q in ((seq,) if isinstance(seq, str) else seq)])]
        else:
            tr = chains(names)
            for t in tr:
                ls = shapely.LineString(t[0]); s = np.r_[0, np.cumsum(np.hypot(*np.diff(t[0], axis=0).T))]; hit = {}
                for i in tree.query(ls.buffer(2.5)):
                    n, tg, l, g = stops[i]; d = ls.distance(g)
                    if d < 2.0 and (lid, n) != ("BD", "대청"):
                        k = int(np.abs(s-ls.project(g)).argmin()); hit.setdefault(n, []).append((d, k))
                S_ = []
                for n, h in hit.items():
                    h.sort(key=lambda x: x[1]); grp = [[h[0]]]
                    for q in h[1:]: grp[-1].append(q) if s[q[1]]-s[grp[-1][-1][1]] < 250 else grp.append([q])
                    S_ += [(min(g_)[1], n) for g_ in grp]
                t[3] = sorted(S_)
            LEN = [np.hypot(*np.diff(t[0], axis=0).T).sum() for t in tr]
            if min(LEN) < .9*max(LEN) and lid != "5m":   # 한쪽 줄이 이음 선로에서 끊겼다: 역 차례로 다시 잇는다
                k = int(np.argmax(LEN)); tr = [list(q)+[False] for q in route(names, [n for _, n in tr[k][3]])]
        if not isinstance(seq, tuple): tr = orient(tr, right)
        inb = lambda p: (p[:, 0] > X0+300) & (p[:, 0] < X1-300) & (p[:, 1] > Z0+300) & (p[:, 1] < Z1-300)
        for t in tr:   # 지도 밖은 잘라 낸다
            ok = inb(t[0]); k = np.nonzero(ok)[0]; a, b = k[0], k[-1]
            if not ok[a:b+1].all(): j = np.nonzero(~ok[a:b+1])[0]; r = np.split(k, np.nonzero(np.diff(k) > 1)[0]+1); r = max(r, key=len); a, b = r[0], r[-1]
            t[0], t[1], t[2] = t[0][a:b+1], t[1][a:b+1], t[2][a:b+1]; t[3] = [(i-a, n) for i, n in t[3] if a <= i <= b]; t[4] = t[4] and len(t[0]) == len(ok)
        L_ = [np.hypot(*np.diff(t[0], axis=0).T).sum()/1000 for t in tr]; print(lid, nm, [round(x, 1) for x in L_], "역", [len(t[3]) for t in tr], "고리" if tr[0][4] else "", "|", " ".join(n for _, n in tr[0][3])[:260], flush=True)
        a, b = [set(n for _, n in t[3]) for t in tr]; own = collections.defaultdict(set)   # 이 노선의 정차 위치에 적힌 역 번호
        for t in tr:
            for i, n in t[3]:
                for m, tg, l_, g in stops:
                    if m == n and tg.get("ref") and np.hypot(g.x-t[0][i][0], g.y-t[0][i][1]) < 30: own[n].add(tg["ref"])
        for t in tr:
            for k, (i, n) in enumerate(t[3]):
                c = [g for m, tg, g in SP if m == n and tg.get("ref", "") in own.get(n, ())]
                if len(c) == 1:
                    q = np.array([c[0].x, c[0].y]); d0 = np.hypot(*(t[0][i]-q)); d = np.hypot(*(t[0]-q).T); j = int(d.argmin())
                    if d0 > 110 and d[j] < 60: t[3][k] = (j, n); print("   역 점으로 옮긴 정차 위치:", n, round(float(d0)), "m")
            t[3].sort()
        for n in (a ^ b) if lid not in ("6",) else ():   # 한쪽에만 적힌 정차 위치는 맞은편 선로에도 둔다
            u, w = (0, 1) if n in a else (1, 0); q = tr[u][0][[i for i, m in tr[u][3] if m == n][0]]; d = np.hypot(*(tr[w][0]-q).T); k = int(d.argmin()); tr[w][3] = sorted(tr[w][3]+[(k, n)]); print("   맞은편에 더한 역:", n, round(float(d[k]), 1), "m")
        out.append(dict(id=lid, name=nm, en=e, color=col, cars=cars, tr=tr))
    pickle.dump(out, open(OUT+"metro/plan.pkl", "wb")); return out

# 지도에 층수가 없을 때 쓰는 노선마다의 선로 깊이(m), 깊기로 알려진 역
DEEP = {"1": 12, "1s": 12, "2": 12.5, "2a": 13, "2b": 15, "3": 16, "4": 15.5, "5": 20, "5m": 18, "6": 20, "7": 20, "8": 18, "9": 20, "SB": 27, "BD": 22, "AR": 32, "UI": 16, "SL": 21, "GJ": 16, "GC": 12, "GX": 46, "GG": 20}
LEVEL = {1: 8.5, 2: 12.5, 3: 18, 4: 24, 5: 30, 6: 36, 7: 42, 8: 46}
SPECIAL = {("8", "산성"): 53, ("7", "숭실대입구"): 44, ("5", "신금호"): 42, ("6", "버티고개"): 42, ("5", "여의나루"): 27, ("4", "남태령"): 30, ("GX", "서울역"): 48,
 # 갈아타는 역: 어느 노선이 더 깊은지 (층 표시와 알려진 구조로 정한 값)
 ("9", "종합운동장"): 27, ("2", "종합운동장"): 13, ("9", "여의도"): 31, ("5", "여의도"): 22, ("7", "군자"): 28, ("5", "군자"): 19, ("6", "청구"): 29, ("5", "청구"): 20, ("6", "공덕"): 28, ("5", "공덕"): 19, ("GJ", "공덕"): 11, ("AR", "공덕"): 42, ("UI", "성신여대입구"): 25, ("4", "성신여대입구"): 16,
 ("BD", "강남구청"): 28, ("7", "강남구청"): 19, ("8", "천호"): 15, ("5", "천호"): 24, ("4", "충무로"): 25, ("3", "충무로"): 16, ("5", "동대문역사문화공원"): 30, ("4", "동대문역사문화공원"): 21, ("2", "동대문역사문화공원"): 12.5, ("5", "김포공항"): 29, ("9", "김포공항"): 20, ("AR", "김포공항"): 20, ("SL", "보라매"): 28, ("BD", "선정릉"): 29, ("9", "선정릉"): 20,
 ("9", "석촌"): 27, ("7", "고속터미널"): 24, ("9", "고속터미널"): 32, ("1", "시청"): 11.5, ("2", "시청"): 19, ("5m", "오금"): 24, ("3", "오금"): 15.5, ("7", "총신대입구"): 23}
OWN = {"2", "2a", "2b", "3", "4", "5", "5m", "6", "7", "8", "9", "SB", "BD", "AR", "UI", "SL", "GG"}   # 고가와 땅 위 선로까지 스스로 그리는 노선 (나머지는 철도 노선이라 타일의 선로 위를 달린다)
def sag(D, up):
    """고가 선로가 짧게 꺼졌다 솟는 자리를 메운다 (240 m보다 좁은 골)"""
    from scipy.ndimage import grey_closing, gaussian_filter1d
    i = np.nonzero(up)[0]
    for r in np.split(i, np.nonzero(np.diff(i) > 1)[0]+1) if len(i) else []:
        s, y = D["s"][r], D["y"][r]
        if len(r) < 8 or s[-1]-s[0] < 120: continue
        q = np.arange(s[0], s[-1], 5.0); v = np.interp(q, s, y); c = grey_closing(np.pad(v, 48, mode="edge"), 48)[48:-48]; e = np.clip(np.minimum(q-q[0], q[-1]-q)/80, 0, 1)
        D["y"][r] = np.interp(s, q, np.maximum(gaussian_filter1d(c, 5), v)*e+v*(1-e))
def across(l, xy, ty, s, hg, cap, low, RD, RG, rtree, tops):
    """땅에 깔린 선로가 찻길과 같은 높이로 엇갈리는 자리: 굴 어귀가 가까우면 굴을 길 너머까지 늘이고, 아니면 고가로 넘는다"""
    G = shapely.linestrings(np.stack([xy[:-1], xy[1:]], 1)); A, B = rtree.query(G, "intersects"); tun = np.nonzero(ty == 2)[0]; o = ty.copy(); done = []
    for turn, i, e in [(t, i, e) for t in (0, 1) for i, e in zip(A, B)]:   # 위로 지나는 길부터 본다
        if ty[i] == 2: continue
        q = shapely.get_geometry(shapely.intersection(G[i], RG[e]), 0)
        if q.geom_type != "Point": continue
        r = RD[e]; c = np.r_[0, np.cumsum(np.hypot(np.diff(r["x"].astype(float)), np.diff(r["z"].astype(float))))]; m = RG[e].project(q); j = min(np.searchsorted(c, m), len(c)-1)
        if np.asarray(r["tun"])[j] or np.asarray(r["tun"])[max(j-1, 0)]: continue
        y = float(np.interp(m, c, r["y"])); w = float(np.interp(m, c, r["wv"]))/2+5
        if y > hg[i]+(2.6 if ty[i] == 0 else 8.5) and not (ty[i] == 1 and tops(e, xy[i])):   # 길이 위로 지난다
            if ty[i] == 0 and turn == 0: cap[np.abs(s-s[i]) < w] = np.fmin(cap[np.abs(s-s[i]) < w], y-5.6)
            continue
        if ty[i] == 1 or turn == 0: continue
        d2 = np.abs(s[tun]-s[i]).min() if len(tun) else 1e9; ov = np.nonzero(ty == 1)[0]; d1 = np.abs(s[ov]-s[i]).min() if len(ov) else 1e9; near = np.abs(s-s[i]) < w
        t = tun[np.abs(s[tun]-s[i]).argmin()] if len(tun) else 0
        if d2 < min(d1, 170) or d2 < 600 and np.isfinite(cap[min(i, t):max(i, t)+1]).any():
            lo, hi = sorted((s[t], s[i]+(w if s[i] > s[t] else -w))); o[(s >= lo) & (s <= hi)] = 2; cap[near] = np.fmin(cap[near], y-5.6); done.append(("굴", *xy[i].round().astype(int).tolist()))
        else: low[near] = np.fmax(low[near], y+6.2); done.append(("고가", *xy[i].round().astype(int).tolist()))
    if done: print(l["name"], "찻길과 엇갈리던 자리", len(done), done[:12])
    return o
def heights(L):
    ALL = pickle.load(open(OUT+"roads.pkl", "rb"))["E"]; E = [e for e in ALL if e["k"] == 8]; R2 = pickle.load(open(OUT+"roads2.pkl", "rb"))["E"]; RD = [e for e in R2 if e["k"] <= 7 and len(e["x"]) > 1 and not (np.asarray(e["tun"]) > 0).all()]   # 찻길은 다듬은 뒤의 높이로 본다
    for e in RD: e["y"] = np.where(np.isfinite(e["y"]), e["y"], ground(e["x"].astype(float), e["z"].astype(float))+.05)
    RG = [shapely.LineString(np.c_[e["x"], e["z"]]) for e in RD]; rtree = shapely.STRtree(RG); G = [shapely.LineString(np.c_[e["x"], e["z"]]) for e in E]; tree = shapely.STRtree(G); es = [np.r_[0, np.cumsum(np.hypot(np.diff(e["x"]), np.diff(e["z"])))] for e in E]
    # 지도에 철길이 위라고 적힌 엇갈림: 찻길이 아무리 높이 떠 있어도 선로가 그 위로 지난다 (찻길 번호 → 자리들)
    BK = pickle.load(open(OUT+"layers.pkl", "rb"))["cross"]; OVER = collections.defaultdict(list)
    for i, j, u, x, z in BK:
        if ALL[i]["k"] == 8 and u > 0 and ALL[j]["k"] <= 7: OVER[j].append((x, z))
        elif ALL[j]["k"] == 8 and u < 0 and ALL[i]["k"] <= 7: OVER[i].append((x, z))
    tops = lambda e, p: any(abs(x-p[0]) < 30 and abs(z-p[1]) < 30 for x, z in OVER.get(RD[e].get("src", -1), ()))
    # 땅 밑으로 내려간 지하차도의 자리 (x, z, 노면 높이, 반폭): 지하철 굴과 대합실은 그 아래로 지난다
    ug = []
    for e in R2:
        if not e.get("ug"): continue
        t = np.asarray(e["tun"]).astype(bool); c = np.r_[0, np.cumsum(np.hypot(np.diff(e["x"].astype(float)), np.diff(e["z"].astype(float))))]; q = np.linspace(0, c[-1], int(c[-1]/4)+2); f = lambda v: np.interp(q, c, np.asarray(v, float)); p = np.c_[f(e["x"]), f(e["z"]), f(e["y"]), f(e["wv"])/2]; ug.append(p[(f(t) > .5) & (p[:, 2] < ground(p[:, 0], p[:, 1])-.8)])
    ug = np.concatenate(ug) if ug else np.zeros((0, 4)); np.save(OUT+"ug.npy", ug.astype("f4")); utree = cKDTree(ug[:, :2]) if len(ug) else None
    lvl = collections.defaultdict(list)
    for p in P:
        l = (p[3] or {}).get("level")
        if p[1] and l and re.fullmatch(r"-?\d+", l) and int(l) < 0: lvl[clean(p[1])].append((-int(l), (p[3] or {}).get("ref"), back(p[4]).centroid))
    X = []; Yc = {}
    for li, l in enumerate(L):
        for ti, tr in enumerate(l["tr"]):
            xy, ty = tr[0], tr[1]; n = len(xy); s = np.r_[0, np.cumsum(np.hypot(*np.diff(xy, axis=0).T))]; hg = ground(xy[:, 0], xy[:, 1]); fix = np.full(n, np.nan)
            up = np.nonzero(ty != 2)[0]; pt = shapely.points(xy[up]); a, b = tree.query(pt, "dwithin", 1.2)
            cap = np.full(n, np.nan); low0 = np.full(n, np.nan)
            if l["id"] in OWN: ty = tr[1] = across(l, xy, ty.copy(), s, hg, cap, low0, RD, RG, rtree, tops)
            if utree is not None and (ty == 2).any():   # 지하차도 밑을 지나는 굴
                k = np.nonzero(ty == 2)[0]
                for q, L_ in zip(k, utree.query_ball_point(xy[k], 16.0)):
                    L_ = [j for j in L_ if np.hypot(*(ug[j, :2]-xy[q])) < ug[j, 3]+3.2]
                    if L_: cap[q] = np.fmin(cap[q], float(ug[L_, 2].min())-6.0)
            low = np.full(n, np.nan)   # 고가의 아래 한계: 밑을 지나는 길 위로 차가 지날 만큼 띄운다
            if l["id"] in OWN:
                a = b = []; k = np.nonzero(ty == 1)[0]
                if len(k):
                    dg = np.nonzero(ty != 1)[0]; dq = np.abs(s[k][:, None]-s[dg][None]).min(1) if len(dg) else np.full(len(k), 1e9); low[k] = np.maximum(hg[k], 1.5)+np.clip(dq*.03, 0, 7.4)
                    A_, B_ = rtree.query(shapely.points(xy[k]), "dwithin", 7.0)
                    for q, e in zip(A_, B_):
                        m = RG[e].project(shapely.Point(xy[k[q]])); c_ = np.r_[0, np.cumsum(np.hypot(np.diff(RD[e]["x"]), np.diff(RD[e]["z"])))]; yr = np.interp(m, c_, RD[e]["y"])
                        if (yr < max(hg[k[q]], 1.5)+8.5 or tops(e, xy[k[q]])) and dq[q] > 25: low[k[q]] = max(low[k[q]], yr+5.4+min(1.2, (dq[q]-25)*.03))   # 개천을 건너는 낮은 다리도 고가 선로보다는 아래다
                    # 강을 건너는 곳: 지도에 있던 철길이나 나란한 다리의 상판 높이에 맞춘다. 7호선 청담대교와 공항철도 영종대교는 찻길 아래층이다
                    for q in np.nonzero(hg[k] < 1.0)[0]:
                        c_ = shapely.Point(xy[k[q]]); near = [np.interp(G[e].project(c_), es[e], E[e]["y"])+.4 for e in tree.query(c_, "dwithin", 8.0)] if l["id"] != "7" else []
                        if not near and l["id"] not in ("7", "AR"): near = [np.interp(RG[e].project(c_), np.r_[0, np.cumsum(np.hypot(np.diff(RD[e]["x"]), np.diff(RD[e]["z"])))], RD[e]["y"])+.3 for e in rtree.query(c_, "dwithin", 20.0)]
                        if l["id"] != "7": low[k[q]] = max(low[k[q]], float(np.mean(near)) if near else 17.0)
            low = np.fmax(low, low0)
            for q, e in zip(a, b):
                if np.isfinite(fix[up[q]]): continue
                fix[up[q]] = np.interp(G[e].project(pt[q]), es[e], E[e]["y"])
            tr[4] = dict(s=s, hg=hg, fix=fix, low=low, cap=cap, loop=tr[4]); X.append((li, ti))
    n0 = {}; N = 0
    for li, ti in X: n0[li, ti] = N; N += len(L[li]["tr"][ti][0])
    def solve(extra):
        r = []; c = []; v = []; b = []; k = 0
        def row(ix, w, y):
            nonlocal k
            for i, a in ix: r.append(k); c.append(i); v.append(a)
            b.append(y); k += 1
        hard = []   # (번호, 위 한계)
        for li, ti in X:
            l = L[li]; xy, ty, lv, stp, D = l["tr"][ti]; o = n0[li, ti]; s, hg, fix = D["s"], D["hg"], D["fix"]; n = len(xy); h = np.maximum(np.diff(s), .5)
            for i in range(1, n-1):
                if np.isfinite(fix[i-1:i+2]).all(): continue
                w = 60.0; row([(o+i-1, w/h[i-1]), (o+i, -w/h[i-1]-w/h[i]), (o+i+1, w/h[i])], 1, 0.0)
            for i in np.nonzero(np.isfinite(fix))[0]: row([(o+i, 30.0)], 1, 30.0*fix[i])
            above = np.nonzero(ty != 2)[0]; dp = np.abs(s[:, None]-s[above][None]).min(1) if len(above) and n*len(above) < 4e7 else (np.interp(s, s[above], s[above])*0+np.minimum(np.abs(s-s[above][np.clip(np.searchsorted(s[above], s), 0, len(above)-1)]), np.abs(s-s[above][np.clip(np.searchsorted(s[above], s)-1, 0, len(above)-1)])) if len(above) else np.full(n, 1e9))
            for i in range(n):
                if ty[i] == 0 and not np.isfinite(fix[i]): row([(o+i, .25)], 1, .25*(hg[i]+.3))
                if ty[i] == 1 and not np.isfinite(fix[i]): row([(o+i, .3)], 1, .3*max(max(hg[i], 4.5)+9.2, D["low"][i] if np.isfinite(D["low"][i]) else -99))
                if ty[i] == 2: hard.append((o+i, float(np.fmin((hg[i] if hg[i] > .5 else -3.5)-np.clip(dp[i]*.032-.4, 0, 8.2), D["cap"][i]))))
                elif np.isfinite(D["cap"][i]): hard.append((o+i, float(D["cap"][i])))
            half = l["cars"]*10+15
            for i, nm in stp:
                if ty[i] != 2:
                    j = np.nonzero(np.abs(s-s[i]) < half)[0]
                    for q in j:   # 땅 위 역은 선로가 평평하다
                        if not np.isfinite(fix[q]): row([(o+q, .6), (o+i, -.6)], 1, 0)
                    continue
                key = (l["id"], nm); near = [q for q in lvl.get(nm, []) if q[2].distance(shapely.Point(xy[i])) < 60]
                d = SPECIAL.get(key) or (LEVEL[min(max(q[0] for q in near), 8)] if near else DEEP[l["id"]]); j = np.nonzero(np.abs(s-s[i]) < half)[0]; y = min(hg[i]-d, hg[j].min()-8.8)
                if key in Yc: y = Yc[key]
                Yc.setdefault(key, y)
                for q in j: row([(o+q, 1.5)], 1, 1.5*y)
        # 두 방향의 선로는 나란한 곳에서 같은 높이다
        for li, l in enumerate(L):
            p, q = l["tr"][0][0], l["tr"][1][0]; d, j = cKDTree(q).query(p); a, b_ = n0[li, 0], n0[li, 1]
            for i in np.nonzero(d < 24)[0]: row([(a+i, 1.2), (b_+j[i], -1.2)], 1, 0)
        for i, y, w in extra: row([(i, w)], 1, w*y)
        A = sp.csr_matrix((v, (r, c)), shape=(k, N)); B = np.array(b); hi = np.array([i for i, _ in hard]); hy = np.array([y for _, y in hard]); act = np.zeros(len(hi), bool)
        for it in range(9):
            q = np.nonzero(act)[0]; J = sp.csr_matrix((np.full(len(q), 6.0), (np.arange(len(q)), hi[q])), shape=(len(q), N)); M = sp.vstack([A, J]); b2 = np.r_[B, 6.0*(hy[q]-.15)]
            y = sl.spsolve((M.T@M+sp.eye(N)*1e-9).tocsc(), M.T@b2); new = act | (y[hi] > hy+.05)
            if (new == act).all(): break
            act = new
        return y, dict(zip(hi.tolist(), hy.tolist()))
    # 기울기 한계: 역 안은 평평하고 역 사이는 3.4 %를 넘지 않는다
    ea, eb, ew = [], [], []; FX = np.full(N, np.nan); LW = np.full(N, np.nan)
    for li, ti in X:
        l = L[li]; tr = l["tr"][ti]; D = tr[4]; o = n0[li, ti]; n = len(tr[0]); s = D["s"]; g_ = np.full(n-1, .034); FX[o:o+n] = D["fix"]; LW[o:o+n] = D["low"]
        for i, _ in tr[3]: g_[np.abs((s[1:]+s[:-1])/2-s[i]) < l["cars"]*10+12] = .0025
        w = np.maximum(g_*np.maximum(np.diff(s), .3), 1e-3); f = D["fix"]; w = np.where(np.isfinite(f[1:]) & np.isfinite(f[:-1]), np.maximum(w, np.abs(np.diff(f))+1e-3), w); ea.append(np.arange(o, o+n-1)); eb.append(np.arange(o+1, o+n)); ew.append(w)
    for li, l in enumerate(L):
        p, q = l["tr"][0][0], l["tr"][1][0]; d, j = cKDTree(q).query(p); i = np.nonzero(d < 24)[0]; a_, b_ = n0[li, 0]+i, n0[li, 1]+j[i]; df = np.abs(FX[a_]-FX[b_]); ea.append(a_); eb.append(b_); ew.append(np.where(np.isfinite(df), df, 0)+.08)
    ea, eb, ew = map(np.concatenate, (ea, eb, ew))
    def cone(val):
        u = np.nonzero(np.isfinite(val))[0]; m = val[u].min()-1; g = sp.csr_matrix((np.r_[ew, ew, val[u]-m], (np.r_[ea, eb, np.full(len(u), N)], np.r_[eb, ea, u])), shape=(N+1, N+1)); return dijkstra(g, indices=N)[:N]+m
    def limit(y, hard):
        U = FX.copy(); k = np.array(list(hard)); U[k] = np.where(np.isfinite(U[k]), U[k], np.array(list(hard.values()))); u = cone(U); lo = -cone(-np.where(np.isfinite(FX), FX, LW)); e = (cone(y)-cone(-y))/2; return np.where(np.isfinite(FX), FX, np.maximum(np.minimum(e, u), np.where(np.isfinite(lo), lo, -1e9)))
    allp = np.concatenate([L[li]["tr"][ti][0] for li, ti in X]); who = np.concatenate([np.full(len(L[li]["tr"][ti][0]), li) for li, ti in X]); ty = np.concatenate([L[li]["tr"][ti][1] for li, ti in X]); extra = []; T = cKDTree(allp)
    pairs = np.array(sorted(T.query_pairs(9.0))); nmz = np.array([l["name"] for l in L], object); a, b = pairs.T; ok = (nmz[who[a]] != nmz[who[b]]) & (ty[a] == 2) & (ty[b] == 2); a, b = a[ok], b[ok]; deep = np.array([DEEP[l["id"]] for l in L])
    for it in range(7):
        y, hard = solve(extra); y = limit(y, hard); bad = np.abs(y[a]-y[b]) < 6.2; print("높이 풀이", it, "엇갈리는 굴", bad.sum(), flush=True)
        if bad.sum() == 0: break
        # 가까운 쌍을 한 무리로 묶어 한쪽만 내린다
        g = sp.coo_matrix((np.ones(bad.sum()), (a[bad], b[bad])), shape=(N, N)); near = np.array(sorted(T.query_pairs(30.0))) if it == 0 else near; inv = np.zeros(N, bool); inv[a[bad]] = inv[b[bad]] = True; m = inv[near[:, 0]] & inv[near[:, 1]]; g = g+sp.coo_matrix((np.ones(m.sum()), (near[m, 0], near[m, 1])), shape=(N, N)); lab = sp.csgraph.connected_components(g, directed=False)[1]
        for c in np.unique(lab[a[bad]]):
            q = bad & (lab[a] == c); ia, ib = a[q], b[q]; pa, pb = who[ia[0]], who[ib[0]]; ya, yb = y[ia].mean(), y[ib].mean(); low_a = ya < yb-2 or (abs(ya-yb) <= 2 and deep[pa] >= deep[pb]); up_, lo_ = (ib, ia) if low_a else (ia, ib)
            for u, w in zip(up_, lo_): extra.append((w, y[u]-7.6, 2.5+it)); extra.append((u, y[u], 1.0))
    for li, ti in X:
        o = n0[li, ti]; t = L[li]["tr"][ti]; n = len(t[0]); D = t[4]; D["y"] = np.where(np.isfinite(D["fix"]), D["fix"], y[o:o+n]); sag(D, t[1] == 1) if L[li]["id"] in OWN else None; t[1] = np.where((t[1] == 0) & (D["y"] > D["hg"]+2.2), 1, t[1]) if L[li]["id"] in OWN else t[1]; g_ = np.abs(np.diff(D["y"]))/np.maximum(np.diff(D["s"]), .5)
        # 굴로 들어가는 비탈: 굴이라고 적혔어도 땅 위로 솟은 데까지는 고가와 지상 선로로 그린다. 그러지 않으면 열차가 선로 없이 떠서 캄캄하게 지나간다
        out = (t[1] == 2) & (D["y"] > D["hg"]-.3); k = np.flatnonzero(out)
        for q, e in zip(*rtree.query(shapely.points(t[0][k]), "dwithin", 9.0)) if len(k) else ():   # 찻길과 같은 높이로 겹치는 토막은 그대로 둔다: 차도 한가운데에 선로 바닥이 놓이면 안 된다
            r = RD[e]; c_ = shapely.Point(t[0][k[q]]); m = RG[e].project(c_); u = np.r_[0, np.cumsum(np.hypot(np.diff(r["x"]), np.diff(r["z"])))]
            if RG[e].distance(c_) < r["w"]/2+1.2 and np.interp(m, u, np.asarray(r["tun"], float)) < .5 and -4.8 < np.interp(m, u, r["y"])-D["y"][k[q]] < 5.0: out[k[q]] = False
        t[1] = np.where(out, np.where(D["y"] > D["hg"]+2.2, 1, 0), t[1])
        w = np.nonzero((g_ > .045) & ~(np.isfinite(D["fix"][1:]) & np.isfinite(D["fix"][:-1])))[0]
        if len(w): print(L[li]["id"], ti, "가파른 곳", len(w), round(float(g_[w].max()), 3), [tuple(t[0][i].round().astype(int).tolist()) for i in w[:3]])
    return L
if __name__ == "__main__":
    L = main() if "--keep" not in sys.argv else pickle.load(open(OUT+"metro/plan.pkl", "rb")); L = heights(L); pickle.dump(L, open(OUT+"metro/deep.pkl", "wb"))
