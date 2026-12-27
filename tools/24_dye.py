"""사람 옷의 물들일 자리를 그림 한 점마다 정한다: 윗옷 255, 살갗·신발 215, 아래옷 175 (투명 그림의 몸 칸에 적는다).
꼭짓점마다 색으로 어림하던 방식은 갈색 외투를 살갗으로 잘못 알아 얼룩이 졌다. 그림 조각(옷본)이 어느 뼈에 붙었는지로 옷을 가른다.
사용: python3 -I tools/24_dye.py"""
import struct, json, os, numpy as np
from PIL import Image
from scipy import ndimage as nd
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from skimage.draw import polygon
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../assets/people/")
HAND, FOOT, ARM, LEG, TORSO = (9, 13), (16, 17, 20, 21), (6, 7, 8, 10, 11, 12), (0, 14, 15, 18, 19), (1, 2, 3, 4, 5)
# 옷감이 살빛과 비슷한 사람들: 긴소매라 팔과 가슴에 맨살이 없다 / 긴바지라 다리에 맨살이 없다 / 반바지라 허벅지는 옷이다
SLEEVED = "Female_Adult_05 Female_Adult_09 Business_Female_03 Male_Adult_02 Male_Adult_05".split(); LONG = ["Male_Adult_14"]; SHORTS = ["Male_Adult_01", "Female_Adult_12"]
def part(b, o, a, k):
    at, nv, ni = a["parts"][k]; p = o+a["at"]+at; F = np.frombuffer(b, "<f4", nv*8, p).reshape(nv, 8); J = np.frombuffer(b, np.uint8, nv*4, p+nv*35).reshape(nv, 4); W = np.frombuffer(b, np.uint8, nv*4, p+nv*39).reshape(nv, 4)
    q = at+nv*43; q += (-q) % 4; return F, J[np.arange(nv), W.argmax(1)].astype(int), np.frombuffer(b, "<u4", ni, o+a["at"]+q).reshape(-1, 3).astype(int)
def main():
    b = open(A+"people.bin", "rb").read(); n = struct.unpack("<I", b[:4])[0]; h = json.loads(b[4:4+n]); o = 4+n
    for a in h["who"]:
        name = a["name"]; F, B, I = part(b, o, a, "lod0"); tex = np.asarray(Image.open(A+name+"_c.jpg").convert("RGB")).astype(float)/255; al = np.asarray(Image.open(A+name+"_a.jpg").convert("L")).copy(); S = 1024
        body = (F[I][:, :, 7] < .6666).all(1); T = I[body]; key = np.column_stack([np.round(F[:, :3], 3), np.round(F[:, 6:8], 4)]); _, wv = np.unique(key, axis=0, return_inverse=True); wv = wv.ravel()
        e = np.r_[T[:, [0, 1]], T[:, [1, 2]]]; m = wv.max()+1; isl = connected_components(coo_matrix((np.ones(len(e)), (wv[e[:, 0]], wv[e[:, 1]])), (m, m)), directed=False)[1][wv]
        bone = np.full((S, S), -1); land = np.full((S, S), -1); X = np.zeros((S, S, 3))
        for t in T:
            uv = F[t][:, 6:8]*[1024, 1536]; r, c = polygon(uv[:, 1], uv[:, 0], (S, S))
            if len(r) == 0: continue
            M = np.array([[uv[0, 0]-uv[2, 0], uv[1, 0]-uv[2, 0]], [uv[0, 1]-uv[2, 1], uv[1, 1]-uv[2, 1]]]); d = np.linalg.det(M)
            if abs(d) < 1e-6: continue
            k = np.linalg.solve(M, np.stack([c-uv[2, 0], r-uv[2, 1]])); w = np.stack([k[0], k[1], 1-k.sum(0)]); bone[r, c] = B[t][w.argmax(0)]; land[r, c] = isl[t[0]]; X[r, c] = w.T@F[t][:, :3]
        on = land >= 0; px = tex[:S, :S]; hand = np.isin(bone, HAND) & on; med = np.median(px[hand], 0) if hand.sum() > 50 else np.array([.8, .6, .5])
        # 손의 살빛과 밝기, 빛깔이 가까운 점을 살갗으로 본다
        blur = nd.gaussian_filter(px, (3, 3, 0)); lum = blur.mean(-1); ch = blur/(lum[..., None]+1e-3); cm = med/med.mean(); skin = (np.abs(ch-cm).max(-1) < .16) & (lum > med.mean()*.50) & (lum < med.mean()*1.35)
        lab = np.zeros((S, S), np.uint8); info = []; top = F[:, 1].max()
        for i in np.unique(land[on]):
            k = land == i; f = {g: np.isin(bone[k], v).mean() for g, v in dict(h=HAND, f=FOOT, a=ARM, l=LEG, t=TORSO).items()}; y = X[k][:, 1]
            if f["h"] > .5: kind = 0
            elif f["f"] > .45 or (y.max() < .5 and f["f"] > .12 and skin[k].mean() < .5): kind = 0
            elif f["l"]+f["f"] > .55: kind = 2
            else: kind = 1
            lab[k] = kind; info.append((i, kind, int(k.sum()), np.median(px[k], 0), float(y.min()), float(y.max()))) if kind else None
        # 허리에 두른 좁은 조각(밑단, 띠)은 빛깔이 가까운 쪽 옷에 붙인다
        big_ = {g: max([q for q in info if q[1] == g], key=lambda q: q[2]) for g in (1, 2) if any(q[1] == g for q in info)}
        for q in info:
            if len(big_) == 2 and q[4] > .84 and q[5] < 1.2 and q[2] < 40000: lab[land == q[0]] = 1 if np.abs(q[3]-big_[1][3]).sum() < np.abs(q[3]-big_[2][3]).sum() else 2
        sk = np.zeros((S, S), bool)
        for g in ((7, 11), (8, 12), (14, 18), (15, 19)): # 팔다리: 그 마디의 살빛이 셋에 하나를 넘어야 맨살이다
            if (g[0] in (7, 8) and name in SLEEVED) or (g[0] in (14, 15) and name in LONG) or (g[0] == 14 and name in SHORTS): continue
            k = np.isin(bone, g) & on & (lab > 0)
            if k.sum() and (skin & k).sum()/k.sum() > .30: sk |= skin & k
        chest = on & (lab == 1) & np.isin(bone, (2, 3, 4, 5, 6, 10)) & (X[..., 1] > top*.70) & (np.abs(X[..., 0]) < .13) & (X[..., 2] < .02); chest &= skin & (nd.uniform_filter((skin & chest).astype(float), 25) > .45)
        lb, cn = nd.label(chest); mid = np.unique(lb[chest & (np.abs(X[..., 0]) < .012)]); sk |= np.isin(lb, mid[mid > 0]) & (name not in SLEEVED)
        wrist = np.isin(bone, HAND) & on; sk |= wrist & skin & (name not in SLEEVED); sk = nd.median_filter(sk.astype(np.uint8), 9) > 0; lab[sk & on] = 0
        near = nd.distance_transform_edt(~on, return_indices=True)[1]; lab = lab[near[0], near[1]]; val = np.array([215, 255, 175], np.uint8)[lab]
        al[:S, :S] = val; Image.fromarray(al).save(A+name+"_a.jpg", quality=92)
        # 조각 바깥의 검은 바탕은 가장 가까운 옷 빛깔로 채워 멀리서 솔기가 검게 비치지 않게 한다
        big = nd.binary_erosion(on, iterations=1); near = nd.distance_transform_edt(~big, return_indices=True)[1]; out = tex.copy(); fill = px[near[0], near[1]]; out[:S, :S] = np.where(on[..., None], px, fill); Image.fromarray((out*255+.5).astype(np.uint8)).save(A+name+"_c.jpg", quality=92)
        print(name, len(info), "살갗", round(float(sk.sum()/on.sum()), 2), flush=True)
main()
