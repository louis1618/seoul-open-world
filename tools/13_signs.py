"""실제 상호(Overture Places: CDLA-Permissive 2.0, Apache 2.0, CC0)를 건물에 나눠 싣고, 글자판(SDF)과 외벽 양식표를 만든다.
로고 그림은 쓰지 않는다. 상호는 글자로만, 널리 알려진 체인은 간판 바탕색만 맞춘다."""
import json, re, struct, sys, zlib, numpy as np, duckdb, shapely
from collections import Counter, defaultdict
from multiprocessing import Pool
sys.path.insert(0, "/home/user/seoul-open-world/tools")
from common import *
import looks
A = "/home/user/seoul-open-world/assets/"
NT = TX1-TX0
# 체인: (이름 정규식, 바탕색, 글자색)
B = [(r"^GS ?25|지에스25", (20,60,150), (255,255,255), "GS25"), (r"^CU\b|씨유|^CU", (110,40,140), (190,225,60), "CU"), (r"세븐일레븐|7-?eleven", (240,244,240), (10,120,70), "7-ELEVEN"), (r"이마트24|emart ?24", (250,190,20), (60,50,45), "emart24"), (r"미니스톱", (20,70,170), (250,210,40), "MINISTOP"),
 (r"스타벅스|starbucks", (18,60,44), (255,255,255), "STARBUCKS"), (r"이디야|ediya", (24,40,100), (255,255,255), "EDIYA COFFEE"), (r"투썸|twosome", (30,28,28), (230,40,50), "A TWOSOME PLACE"), (r"메가(MGC|커피)|mega ?(mgc|coffee)|메가엠지씨", (252,206,20), (40,30,25), "MEGA COFFEE"), (r"컴포즈|compose", (250,210,30), (30,30,30), "COMPOSE COFFEE"), (r"빽다방|paik", (252,214,20), (20,40,110), "빽다방"), (r"할리스|hollys", (190,30,40), (255,255,255), "HOLLYS"), (r"공차|gong ?cha", (150,20,40), (255,255,255), "Gong cha"), (r"커피빈|coffee ?bean", (60,30,70), (255,255,255), "The Coffee Bean"), (r"폴 ?바셋|paul ?bassett", (28,26,26), (255,255,255), "Paul Bassett"),
 (r"파리바게|paris ?bag", (18,60,140), (255,255,255), "PARIS BAGUETTE"), (r"뚜레쥬르|tous", (24,70,50), (245,235,205), "TOUS les JOURS"), (r"던킨|dunkin", (250,250,250), (240,100,20), "DUNKIN"), (r"배스킨|baskin", (250,120,170), (255,255,255), "baskin robbins"), (r"맥도날드|mcdonald", (190,20,20), (255,200,30), "McDonald's"), (r"롯데리아|lotteria", (225,30,40), (255,255,255), "LOTTERIA"), (r"버거킹|burger ?king", (245,235,215), (200,50,30), "BURGER KING"), (r"맘스터치", (250,190,30), (120,30,30), "맘스터치"), (r"써브웨이|서브웨이|subway(?! ?(st|역))", (20,110,60), (250,215,40), "SUBWAY"), (r"KFC", (200,20,30), (255,255,255), "KFC"),
 (r"올리브영|olive ?young", (250,250,250), (120,170,30), "OLIVE YOUNG"), (r"다이소|daiso", (215,30,45), (255,255,255), "DAISO"), (r"ABC ?마트|abc ?mart", (240,195,20), (190,20,30), "ABC MART"), (r"이니스프리", (30,90,50), (255,255,255), "innisfree"),
 (r"국민은행|KB ?국민", (105,92,72), (255,200,30), "KB국민은행"), (r"신한은행|shinhan", (20,60,170), (255,255,255), "신한은행"), (r"우리은행|woori", (20,90,180), (255,255,255), "우리은행"), (r"하나은행|keb|hana bank", (0,125,120), (255,255,255), "하나은행"), (r"농협|NH ?", (0,95,60), (250,215,30), "NH농협은행"), (r"기업은행|IBK", (15,60,150), (255,255,255), "IBK기업은행"), (r"새마을금고", (20,80,160), (255,255,255), "MG새마을금고"), (r"우체국", (200,25,35), (255,255,255), "우체국"),
 (r"^T ?world|티월드", (60,60,220), (255,255,255), "T world"), (r"올레|^KT ", (30,30,32), (230,30,45), "KT"), (r"교촌", (40,30,25), (230,170,50), "교촌치킨"), (r"BBQ|비비큐", (180,20,25), (255,255,255), "BBQ"), (r"BHC", (250,190,20), (30,30,30), "bhc"), (r"김밥천국", (240,110,20), (255,255,255), "김밥천국"), (r"본죽", (90,60,40), (255,255,255), "본죽")]
B = [(re.compile(p, re.I), b, f, n) for p, b, f, n in B]
NOSIGN = {"park","train_station","bus_station","transportation","historic_site","landmark_and_historical_building","neighborhood","mountain","river","bridge","street","apartment","residential_building","parking","airport","cemetery","embassy","government_office","police_station","military_base","travel_service","event_or_party_service","social_or_community_service","natural_feature","subway_station","topic","community_and_government","atm","stadium_arena","campground","shopping","media_service","corporate_or_business_office","arts_and_entertainment","hotel","technical_service"}
GROUND = {"convenience_store","coffee_shop","cafe","casual_eatery","fast_food_restaurant","bakery","pharmacy_and_drug_store","food_and_beverage_store","fashion_and_apparel_store","bank_or_credit_union","electronics_store","flowers_and_gifts_store","grocery_store","supermarket","non_alcoholic_beverage_venue","personal_care_and_beauty_store","books_music_and_video_store","specialty_store","arts_crafts_and_hobby_store"}
MID = {"restaurant":1,"bar":1}
# 가게 안 모습: 1 식료품 2 카페 3 빵집 4 식당 5 옷 6 약국·화장품 7 상담실 8 술집 9 미용실 10 전자 11 책·꽃·잡화 (12 빈 점포는 게임이 쓴다)
ROOM = {1: "convenience_store food_and_beverage_store grocery_store food_and_drink warehouse_club_store", 2: "cafe coffee_shop non_alcoholic_beverage_venue smoothie_juice_bar", 3: "bakery", 4: "restaurant casual_eatery fast_food_restaurant food_court", 5: "fashion_and_apparel_store sporting_goods_store second_hand_store laundry_service shopping",
 6: "pharmacy_and_drug_store personal_care_and_beauty_store vision_or_eye_care_clinic", 7: "bank_or_credit_union real_estate_service hospital dental_clinic surgery travel_service financial_service professional_service corporate_or_business_office specialty_school education tutoring_service health_care attorney_or_law_firm outpatient_care_facility complementary_and_alternative_medicine",
 8: "bar lounge music_venue dance_club alcoholic_beverage_venue brewery", 9: "personal_or_beauty_service wellness_service", 10: "electronics_store technical_service", 11: "flowers_and_gifts_store books_music_and_video_store hardware_home_and_garden_store arts_crafts_and_hobby_store toys_and_games_store specialty_store printing_service animal_and_pet_store animal_or_pet_service"}
ROOM = {c: k for k, v in ROOM.items() for c in v.split()}
WORD = [(r"은행|부동산|병원|의원|치과|한의원|학원|여행|증권|보험", 7), (r"약국|올리브|OLIVE|안경|innisfree|화장품", 6), (r"빵|베이커리|BAGUETTE|JOURS|제과|도넛|DUNKIN", 3), (r"커피|카페|COFFEE|STARBUCKS|TWOSOME|cafe|coffee|다방|티하우스", 2), (r"GS25|^CU$|ELEVEN|emart24|마트|편의점|슈퍼", 1), (r"호프|포차|맥주|주점|이자카야|펍|pub", 8), (r"헤어|미용|네일|살롱|바버", 9), (r"T world|^KT$|U\+|삼성스토어", 10), (r"서점|문고|꽃|플라워|문구|DAISO|책방", 11), (r"식당|국밥|김밥|분식|갈비|냉면|국수|칼국수|찌개|치킨|족발|곱창|고기|횟집|초밥|스시|피자|버거|돈까스|돈카츠|만두|설렁탕|해장국|BBQ|bhc", 4)]
WORD = [(re.compile(p, re.I), k) for p, k in WORD]
def inside(n, cat): return next((k for p, k in WORD if p.search(n)), 0) or ROOM.get(cat, 0)
OKC = re.compile(r"[^가-힣A-Za-z0-9&'.\-+ ]")
def clean(n):
    n = re.sub(r"주식회사|유한회사|농업회사법인|\(주\)|㈜|\(유\)", " ", n)
    n = re.sub(r"\(.*?\)|\[.*?\]|【.*?】|<.*?>", " ", n); n = re.split(r"[|/:~,_·–—]| - |｜", n)[0]; n = OKC.sub(" ", n); n = re.sub(r"\s+", " ", n).strip(" .-'")
    ko = re.findall(r"[가-힣]", n)
    if ko and re.search(r"[A-Za-z]{4}", n) and len(n) > 9: n = re.sub(r"\s+", " ", re.sub(r"[A-Za-z][A-Za-z'&. ]{2,}", " ", n)).strip()   # 한글과 영문이 겹치면 한글만
    m = re.match(r"^(.{2,}?) (\S{1,8}(?:점|지점|직영점|본점))$", n)
    if m: n = m[1]
    lim = 11 if ko else 18
    while len(n) > lim and " " in n: n = n.rsplit(" ", 1)[0]
    return n if 2 <= len(n) <= lim else None

def tile_buildings(raw):
    o = 256*256; nb = struct.unpack_from("<I", raw, o)[0]; o += 4; r = []
    for _ in range(nb):
        k, fl, h, b, li, la, sd, n = struct.unpack_from("<BBHhHHBB", raw, o); o += 12; p = np.frombuffer(raw, "<i2", n*2, o).reshape(-1, 2)/32.0; o += n*4; r.append((k, fl, h/16., b/16., li/16., la, sd, p))
    return r
def work(a):
    """한 타일: 상호를 가장 가까운 건물에 배정"""
    raw, tx, tz, P, H = a; bs = tile_buildings(zlib.decompress(raw)); O = np.array([tx*TILE, tz*TILE]); geo = [shapely.Polygon(b[7]+O).buffer(0) if len(b[7]) > 2 else shapely.Point(0, 0) for b in bs]; tree = shapely.STRtree(geo); hero = []
    for x, z, st, h, sg in H:
        if st is None and h:   # 랜드마크 자리: 중심이 반지름 안에 드는 건물을 모두 지운다
            hero += [(i, None, None, sg) for i in range(len(bs)) if geo[i].area > 0 and geo[i].centroid.distance(shapely.Point(x, z)) < h]; continue
        pt = shapely.Point(x, z); c = [int(i) for i in tree.query(pt.buffer(14)) if geo[i].area > (20 if st is None else 60)]
        if c: i = min(c, key=lambda i: (geo[i].distance(pt)*20+geo[i].centroid.distance(pt))); hero.append((i, st, h, sg))
        else: print("못 찾음", st, x, z)
    out = []; cnt = Counter(); ids = {h[0] for h in hero}
    if P:
        q = shapely.points([[p[0], p[1]] for p in P]); ii, jj = tree.query(q, predicate="dwithin", distance=9.0) if len(geo) else ([], []); best = {}
        for i, j in zip(ii, jj):
            if bs[j][0] in (3, 6, 8, 9, 11, 12) and not (bs[j][0] == 9): continue
            d = geo[j].distance(q[i]); 
            if i not in best or d < best[i][0]: best[i] = (d, int(j))
        for i, (d, j) in sorted(best.items(), key=lambda t: -P[t[0]][5]):
            f = max(bs[j][1], 1); cap = 5+4*min(f, 5)
            if cnt[j] >= cap: continue
            cnt[j] += 1; out.append((j, P[i][2], P[i][3], P[i][4]))
    return tx, tz, hero, out

if __name__ == "__main__":
    c = duckdb.connect(); c.execute("LOAD spatial"); r = c.sql(f"select ST_X(geometry) lo, ST_Y(geometry) la, {KO}, basic_category cat, confidence cf, operating_status os from '{RAW}place.parquet' where confidence>0.72").fetchall()
    X, Z = ll(np.array([a[0] for a in r]), np.array([a[1] for a in r])); same = Counter((round(x), round(z)) for x, z in zip(X, Z)); T = defaultdict(list); seen = set(); brand = Counter()
    for (lo, la, nm, cat, cf, os_), x, z in zip(r, X, Z):
        if os_ == "permanently_closed" or same[(round(x), round(z))] > 14 or not nm or (cat in NOSIGN): continue
        bi = 255; n = None
        for k, (p, _, _, t) in enumerate(B):
            if p.search(nm): bi, n = k, t; brand[t] += 1; break
        n = n or clean(nm)
        if not n or re.search(r"역$|동$|구청|사거리|입구$|아파트|빌딩$|주차장|공원$|Seoul|Korea", n): continue
        key = (round(x/12), round(z/12), n)
        if key in seen: continue
        seen.add(key); fl = 0 if cat in GROUND or bi < 255 else 1 if cat in MID else 2; fl |= inside(n, cat) << 2; T[(int(x//TILE), int(z//TILE))].append((float(x), float(z), n, bi, fl, cf))
    print("상호", sum(map(len, T.values())), brand.most_common(12))
    H = defaultdict(list)
    for x, z, st, h, sg in looks.HERO: H[(int(x//TILE), int(z//TILE))].append((x, z, st, h, sg))
    idx = np.fromfile(A+"world/tiles.idx", "<u4").reshape(-1, 2); blob = open(A+"world/tiles.bin", "rb").read(); jobs = []
    for k in set(T) | set(H):
        i = (k[1]-TZ0)*NT+k[0]-TX0
        if TX0 <= k[0] < TX1 and TZ0 <= k[1] < TZ1: o, l = idx[i]; jobs.append((blob[o:o+l], *k, T.get(k, []), H.get(k, [])))
    chars = Counter(); out = np.zeros((len(idx), 2), "<u4"); data = b""; PAL = []; pal = lambda c: (PAL.append(tuple(c)) or len(PAL)-1) if tuple(c) not in PAL else PAL.index(tuple(c))
    for c in looks.INK: pal(c)
    BR = [[b, pal(f)] for _, b, f, _ in B]; total = 0; s_ = lambda t: bytes([len(t.encode())])+t.encode()
    with Pool(4) as p:
        for tx, tz, hero, sg in p.imap_unordered(work, jobs, 16):
            sg.sort(key=lambda a: (a[0], a[3])); b = struct.pack("<H", len(hero))
            for i, st, h, t in hero:
                b += struct.pack("<HBHB", i, 255 if st is None else looks.NAME[st], int((h or 0)*16), len(t))
                for tt, sz, col, ft, wh in t: b += struct.pack("<BBBB", int(sz*20), pal(col), ft, "tg".index(wh))+s_(tt); chars.update((ch, ft) for ch in tt)
            b += struct.pack("<H", len(sg))
            for i, n, bi, fl in sg: b += struct.pack("<HBB", i, bi, fl)+s_(n); chars.update(set(n)); total += 1
            z = zlib.compress(b, 9); out[(tz-TZ0)*NT+tx-TX0] = len(data), len(z); data += z
    open(A+"world/signs.bin", "wb").write(out.tobytes()+data); assert len(PAL) <= 64; print("색", len(PAL), "간판", total, len(data)//1024, "KB")
    EX = [dict(p=q, s=looks.NAME[st], h=h, lift=lf, m=[[t, sz, pal(c), f, wh == "t"] for t, sz, c, f, wh in m]) for q, st, h, lf, m in looks.EXTRA]
    json.dump(dict(extra=EX, cols=looks.COLS, rows=looks.STYLES, names=looks.NAME, kinds={k: [looks.NAME[n] for n in v] for k, v in looks.KINDS.items()}, brands=BR, inks=PAL), open(A+"world/looks.json", "w"), ensure_ascii=False, separators=(",", ":"))
    ch = {a for a in chars if isinstance(a, str)} | set("".join(t[0] for h in looks.HERO+looks.EXTRA for t in h[4])) | set("0123456789동호점임대문의-·.ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz&'+ 번출구역버스정류장종로광화문시청세종대로사거리입구방면중앙관훈인사동안국을지로가주차금지") | {c for c in "층약국편의점커피치킨부동산미용실노래방학원의원"}
    sc = json.load(open(OUT+"stop_chars.json")); names = json.load(open(A+"world/world.json"))["names"]; ch |= {a for a in sc} | set("".join(n for n in names if len(n) <= 10)) | set("政敦進善肅章熙造宙樓通勤思康寧交修慶會迎秋神中和咸昔御卽阼浚雄法王眞如普信閣小希東橋禿葉蒼忠武公李舜臣將軍像光化門紀念碑殿崇禮興仁之↑←→번출구지하철따릉이호선충무공이순신장군상세종대왕타워커피호프노래방당구장부동산미용실김밥치킨분식약국학원세탁소식당포차국수만두꽃집안경열쇠인쇄사진관스크린골프마사지네일헤어모텔만화카페피시방고기집횟집족발보쌈순대국해장국칼국수냉면돈까스떡볶이문구철물점임대문의"); [chars.update({a: n}) for a, n in sc.items()]
    cnt = Counter(); [cnt.update({a: n}) for a, n in chars.items() if isinstance(a, str)]; ch.discard(" "); must = set("".join(looks.WORDS)); ch = sorted(ch | must, key=lambda a: (a not in must, -cnt[a])); ch = ch[:2040]; print("글자", len(ch)); json.dump("".join(ch), open(OUT+"chars.json", "w"), ensure_ascii=False)
