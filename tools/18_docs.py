"""문서 두 장을 만든다: 지하철 출구가 어떤 근거로 지어졌는지(사진 출처, 사진 없는 역), 실제 이름을 쓴 곳.
쓰는 법: 18_docs.py 출구목록.tsv 출구사진.json"""
import sys, json, re, html, ast
from collections import defaultdict, Counter
D = "/home/user/seoul-open-world/docs/"; W = "/home/user/seoul-open-world/assets/world/"
E = defaultdict(list)
for l in open(sys.argv[1]):
    a = l.rstrip("\n").split("\t"); m = ast.literal_eval(re.search(r"more: (\[.*?\])", a[8]).group(1)); roof = a[7] == "1"; s = m[5 if roof else 4]; E[a[0]].append((a[1], a[6] == "1", int(s[-1]) if s else 0))
num = lambda s: [int(t) if t.isdigit() else t for t in re.split(r"(\d+)", s)]
own = {k: sorted((e[0] for e in v if e[2] == 2), key=num) for k, v in E.items()}; own = {k: v for k, v in own.items() if v}
near = sorted(k for k, v in E.items() if k not in own and any(e[2] == 1 for e in v)); none = sorted(k for k, v in E.items() if all(e[2] == 0 for e in v)); ne = lambda q: sum(e[2] == q for v in E.values() for e in v)
o = ["지하철 출구", "", "", "출구의 모양과 표지는 실제 사진을 보고 다섯 갈래(화강석 유리 상자, 알루미늄 지붕, 둥근 유리 지붕, 계단을 따라 기운 유리 틀,", "지붕 없는 돌난간)로 만들었습니다. 역마다 맞는 갈래를 골라 역 이름, 영어·한자·가나, 노선, 번호를 넣었습니다.", "",
 f"게임에 세운 출구 {sum(map(len, E.values()))}곳 가운데", f"- 그 출구의 사진을 보고 만든 곳: {ne(2)}곳", f"- 같은 역 다른 출구의 사진에 맞춘 곳: {ne(1)}곳", f"- 사진을 구하지 못해 같은 노선에서 흔한 모양으로 세운 곳: {ne(0)}곳",
 f"- 계단까지 내려가는 곳은 {sum(e[1] for v in E.values() for e in v)}곳이고, 보도가 좁은 {sum(not e[1] for v in E.values() for e in v)}곳에는 역 이름 기둥만 세웠습니다.", "- 건물 안으로 들어가는 출구처럼 길에 자리가 없는 곳은 세우지 않았습니다.", "", "", "그 출구의 사진을 본 역 (괄호 안은 출구 번호)", ""]
def flow(l, w=52):
    r = [""]
    for s in l:
        if len(r[-1])+len(s) > w: r.append("")
        r[-1] += s+", "
    r[-1] = r[-1][:-2]; return r
o += flow([f"{k}({'·'.join(v)})" for k, v in sorted(own.items())]); o += ["", "", "사진을 구하지 못한 역 (흔한 모양으로 세웠으니 실제와 다를 수 있습니다)", ""]+flow(none)+["", "", "본 사진 (모두 위키미디어 공용, 게임에는 들어 있지 않습니다)", ""]
for i, (k, v) in enumerate(sorted(json.load(open(sys.argv[2])).items()), 1): o += [f"{i}. {k[5:]}", f"   {re.sub(r'\s+', ' ', html.unescape(re.sub('<[^>]+>', '', v['artist']))).strip()}, {v['lic']}", f"   {v['page']}"]
open(D+"지하철 출구.txt", "w").write("\n".join(o)+"\n"); print(o[6:11], "사진 없는 역", len(none))
# 실제 이름을 쓴 곳
sys.path.insert(0, "/home/user/seoul-open-world/tools"); import importlib, looks
B = sorted({t for _, _, _, t in importlib.import_module("13_signs").B}); H = sorted({s for h in looks.HERO for s in ([h[4]] if isinstance(h[4], str) else [q if isinstance(q, str) else q[0] for q in (h[4] or [])]) if s})
o = ["실제 이름을 쓴 곳", "", "", "널리 퍼뜨리거나 팔기 전에 상표와 저작권을 살펴볼 수 있게 적은 목록입니다. 모두 글자와 색으로만 적었고 상표 그림(로고)은", "쓰지 않았습니다. 이 게임은 아래 주인들과 관계가 없습니다.", "", "", "1. 가게 색까지 비슷하게 맞춘 이름 (서울 전역, 지도에 있는 자리)", ""]+flow(B)
o += ["", "", "2. 손으로 지은 건물에 단 이름 (광화문~종각)", ""]+flow(H)
o += ["", "", "3. 그 밖의 가게 이름", "", "   지도 자료(Overture Maps Places)에 있는 상호를 그 자리의 간판에 글자로 적었습니다. 서울 전역에 걸쳐 있어 하나하나 적지", "   못했습니다. 이름을 모르는 가게에는 '약국', '분식'처럼 업종만 적었습니다.", "", "", "4. 역과 정류장", "", "   지하철역 이름과 노선 색, 버스 정류장 이름, 따릉이 대여소는 실제 이름과 색입니다. 운영 기관의 마크는 넣지 않고", "   비슷한 자리에 단순한 표시를 넣었습니다.", "", "", "5. 동상과 건축물", "", "   세종대왕상, 이순신 장군상처럼 만든 이가 있는 조형물과 이름난 건물의 겉모습을 닮게 지었습니다. 널리 퍼뜨리거나 팔 때는", "   만든 이의 권리를 먼저 확인하세요."]
open(D+"실제 이름.txt", "w").write("\n".join(o)+"\n"); print(len(B), len(H), H[:40])
