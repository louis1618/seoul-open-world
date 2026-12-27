"""간판 글자판: 글꼴 여덟 가지의 거리장(SDF). 64화소 칸, 글자 크기 52화소.
윗절반 R 프리텐다드 G 검은고딕 B 도현 A 나눔명조, 아랫절반 R 주아 G 구기 B 동해독도 A 연성. 모두 SIL OFL."""
import json, sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import distance_transform_edt as edt
from multiprocessing import Pool
sys.path.insert(0, "/home/user/seoul-open-world/tools")
from common import OUT
G = "/home/user/geo-raw/font/g/"; A = "/home/user/seoul-open-world/assets/"
G2 = "/home/user/geo-raw/font/g2/"
FONTS = ["/home/user/geo-raw/font/package/dist/public/static/alternative/Pretendard-ExtraBold.ttf", G+"blackhansans_BlackHanSans-Regular.ttf", G+"dohyeon_DoHyeon-Regular.ttf", G+"nanummyeongjo_NanumMyeongjo-ExtraBold.ttf",
    G+"jua_Jua-Regular.ttf", G+"gugi_Gugi-Regular.ttf", G2+"eastseadokdo_EastSeaDokdo-Regular.ttf", G2+"yeonsung_YeonSung-Regular.ttf"]
ZOOM = [1, 1, 1, 1, 1.04, 1, 1.34, 1.08]   # 붓글씨는 글꼴 자체가 작아서 키운다
HANJA = "/home/user/geo-raw/font/hanja/LXGWWenKaiTC-Bold.ttf"   # 현판과 비문의 해서체 한자
CELL, EM, K, W, H = 64, 52, 6, 4096, 2048; NX = W//CELL
CH = json.load(open(OUT+"chars.json"))
def one(fi):
    f = ImageFont.truetype(FONTS[fi], round(EM*K*ZOOM[fi])); f0 = ImageFont.truetype(FONTS[0], EM*K); fh = ImageFont.truetype(HANJA, EM*K); void = f.getmask("\uffff").getbbox(); im = np.zeros((H, W), np.uint8); adv = []; asc = {}
    cap = f.getbbox("한"); mid = (cap[1]+cap[3])/2; cap0 = f0.getbbox("한"); mid0 = (cap0[1]+cap0[3])/2; S = CELL*K
    caph = fh.getbbox("國"); midh = (caph[1]+caph[3])/2
    for i, c in enumerate(CH):
        m = f.getmask(c); ok = m.getbbox() is not None and not (m.getbbox() == void and bytes(m) == bytes(f.getmask("\uffff"))); g, md = (f, mid) if ok else (fh, midh) if "\u4e00" <= c <= "\u9fff" else (f0, mid0); a = g.getlength(c); t = Image.new("L", (S, S)); ImageDraw.Draw(t).text((S/2-a/2, S/2-md), c, font=g, fill=255)
        b = np.asarray(t) > 127; d = (edt(b)-edt(~b))/K; d = d.reshape(CELL, K, CELL, K).mean((1, 3)); y, x = i//NX*CELL, i % NX*CELL; im[y:y+CELL, x:x+CELL] = np.clip(127.5+d*127.5/6, 0, 255).astype(np.uint8); adv.append(round(a/(EM*K), 3))
    return im, adv
if __name__ == "__main__":
    assert len(CH) < NX*(H//CELL)-1; r = Pool(4).map(one, range(8)); Image.fromarray(np.concatenate([np.stack([a[0] for a in r[k:k+4]], -1) for k in (0, 4)]), "RGBA").save(A+"textures/glyphs.png", optimize=True)
    json.dump(dict(chars=CH, adv=[a[1] for a in r]), open(A+"world/glyphs.json", "w"), ensure_ascii=False, separators=(",", ":")); print(len(CH))
