"""메뉴 사진 배너판 → assets/textures/posters.jpg (4x4 칸) 과 출처 목록 docs/poster_sources.json.
사진은 모두 위키미디어 공용의 CC0. 상표와 사람이 보이지 않는 것만 골랐다."""
import json, hashlib, re
from PIL import Image, ImageDraw, ImageFont, ImageEnhance
R = "/home/user/geo-raw/food/"; G = "/home/user/geo-raw/font/g/"; d = json.load(open(R+"list.json")); T = sorted(d)
PICK = [(9, "치즈 떡볶이"), (15, "소갈비"), (16, "숯불 갈비"), (19, "떡볶이"), (42, "가래떡 떡볶이"), (32, "삼겹살"), (37, "양념구이"), (35, "모둠구이"), (8, "볶음 요리"), (44, "매콤 볶음"), (45, "철판 볶음"), (7, "떡볶이 세트"), (43, "국물 떡볶이"), (30, "버섯 피자"), (24, "수제 피자"), (18, "치즈 떡")]
o = Image.new("RGB", (2048, 2048)); src = []
for k, (i, name) in enumerate(PICK):
    t = T[i]; im = Image.open(R+"t/"+hashlib.md5(t.encode()).hexdigest()[:10]+".jpg").convert("RGB"); s = 512/min(im.size)*1.04; im = im.resize((round(im.width*s), round(im.height*s)), Image.LANCZOS); a, b = (im.width-512)//2, (im.height-512)//2; im = ImageEnhance.Color(im.crop((a, b, a+512, b+512))).enhance(1.12)
    D = ImageDraw.Draw(im, "RGBA"); f = ImageFont.truetype(G+["blackhansans_BlackHanSans-Regular.ttf", "dohyeon_DoHyeon-Regular.ttf", "jua_Jua-Regular.ttf"][k % 3], 54 if len(name) > 5 else 66); w = D.textlength(name, font=f); y = 405 if k % 2 else 62
    if k % 4 == 1: D.rounded_rectangle((256-w/2-16, y-8, 256+w/2+16, y+74), 10, fill=(190, 20, 24, 235))
    D.text((256-w/2, y), name, font=f, fill=[(255, 226, 60), (255, 255, 255)][k % 2], stroke_width=0 if k % 4 == 1 else 5, stroke_fill=(20, 12, 10)); o.paste(im, (k % 4*512, k//4*512)); src.append(dict(title=t, page=d[t]["page"], artist=re.sub("<.*?>", "", d[t]["artist"]).strip(), lic=d[t]["lic"]))
o.save("/home/user/seoul-open-world/assets/textures/posters.jpg", quality=88); json.dump(src, open("/home/user/seoul-open-world/docs/poster_sources.json", "w"), ensure_ascii=False, indent=1); print(len(src), {a["lic"] for a in src})
