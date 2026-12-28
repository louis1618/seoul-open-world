"""잠실 롯데월드몰·백화점의 윤곽과 층 높이, 문 자리. 외벽(19_landmarks.py)과 실내(31_malls.py)가 함께 쓴다.
윤곽은 지도(Overture)의 건물, 층 높이와 문 자리는 사진(참고 사진 목록의 잠실)을 보고 어림한 것이다."""
import json, numpy as np, shapely
D = json.load(open("/home/user/geo-work/lottemall.json"))
def clean(P, r=3.0):
    g = shapely.Polygon(P).buffer(-r, join_style="mitre").buffer(r, join_style="mitre"); g = max(shapely.get_parts(g), key=lambda q: q.area); return shapely.simplify(g, .3)
WEST = clean(D["westb"]); HALL = clean(D["hall"], 1.0); DRUM = clean(D["drum"], 1.0); NORTH = clean(D["north"], 1.0); MALL = clean(D["mall"], 1.0); DEPT = clean(D["dept"], 1.0)
# 1층 바닥 (월드 높이, m)
Y = dict(west=12.55, mall=13.0, dept=14.60)
def edge(g, x, z):
    """점에 가장 가까운 변의 (자리, 진행 방향, 바깥)"""
    P = np.array(g.exterior.coords)[:-1]; P = P if np.sum(P[:, 0]*np.roll(P[:, 1], -1)-np.roll(P[:, 0], -1)*P[:, 1]) > 0 else P[::-1]; best = None
    for a, b in zip(P, np.roll(P, -1, 0)):
        t = (b-a)/np.hypot(*(b-a)); s = np.clip((np.array([x, z])-a)@t, 0, np.hypot(*(b-a))); q = a+t*s; d = np.hypot(*(q-[x, z]))
        if best is None or d < best[0]: best = (d, q, t, np.array([t[1], -t[0]]))
    return best[1:]
# 땅 위의 문: 건물 → [(x, z, 너비)]
DOORS = dict(west=[(15708., 1320.5, 8.0), (15695.5, 1463.3, 8.0), (15642.7, 1420.5, 6.0)], mall=[(15836., 1264.5, 9.0), (15838.5, 1337.5, 8.0), (15911., 1347.3, 8.0)], dept=[(15451.5, 1423.5, 7.0)])
G = dict(west=WEST, mall=MALL, dept=DEPT)
