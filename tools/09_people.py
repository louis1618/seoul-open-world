"""Microsoft Rocketbox(MIT) 캐릭터와 동작을 게임용으로 줄인다.
사용: python3 -I 09_people.py avatar 이름 | anim | pack"""
import sys, os, json, struct, glob, numpy as np
RB = "/home/user/microsoft/microsoft-rocketbox/Assets"; WORK = "/home/user/geo-work/people"; OUT = "/home/user/seoul-open-world/assets/people"
WHO = "Female_Adult_01 Female_Adult_04 Female_Adult_08 Female_Adult_12 Female_Adult_15 Business_Female_01 Business_Female_03 Male_Adult_01 Male_Adult_05 Male_Adult_08 Male_Adult_12 Male_Adult_16 Business_Male_01 Business_Male_04 Delivery_Male_01 Female_Adult_02 Female_Adult_05 Female_Adult_07 Female_Adult_09 Female_Adult_14 Business_Female_02 Business_Female_04 Male_Adult_02 Male_Adult_06 Male_Adult_09 Male_Adult_10 Male_Adult_14 Business_Male_02 Business_Male_07".split()
BONES = ["Pelvis", "Spine", "Spine1", "Spine2", "Neck", "Head", "L Clavicle", "L UpperArm", "L Forearm", "L Hand", "R Clavicle", "R UpperArm", "R Forearm", "R Hand", "L Thigh", "L Calf", "L Foot", "L Toe0", "R Thigh", "R Calf", "R Foot", "R Toe0"]
PAR = [-1, 0, 1, 2, 3, 4, 4, 6, 7, 8, 4, 10, 11, 12, 1, 14, 15, 16, 1, 18, 19, 20]
CLIPS = [("walk", "xy", "walk_neutral"), ("walk2", "xy", "walk_neutral_02"), ("brisk", "xy", "walk_fast_01"), ("stroll", "xy", "walk_stroll_01"), ("run", "xy", "run_neutral"), ("jog", "xy", "run_slow_01"), ("idle", "static", "idle_neutral_01"), ("idle2", "static", "idle_neutral_04"), ("look", "static", "idle_look_around_01"), ("phone", "static", "cell_phone_textmessage"), ("umbrella", "static", "umbrella_idle_01"), ("sit", "static", "sit_chair_idle_neutral_01"), ("wave", "static", "wave_01")]
C = np.array([[-1, 0, 0, 0], [0, 0, 1, 0], [0, 1, 0, 0], [0, 0, 0, 1.0]])   # 블렌더 → 게임 좌표 (앞 -z, 오른쪽 +x)

def bone_index(n):
    n = n.replace("Bip01 ", "")
    if n in BONES: return BONES.index(n)
    if "Finger" in n: return BONES.index(n[0]+" Hand")
    return BONES.index("Head") if n not in ("Footsteps", "Bip01") else 0
def ortho(m):
    u, _, v = np.linalg.svd(m[:3, :3]); r = np.eye(4); r[:3, :3] = u @ v; r[:3, 3] = m[:3, 3]; return r
def load(path):
    import bpy; bpy.ops.wm.read_factory_settings(use_empty=True); bpy.ops.import_scene.fbx(filepath=path); return bpy
def pose_of(bpy, arm, names):
    W = np.array(arm.matrix_world); return {n: ortho(C @ W @ np.array(arm.pose.bones[n].matrix)) for n in names if n in arm.pose.bones}

def anim():
    out = {}; blob = []
    for sx in "fm":
        for nm, kind, f in CLIPS:
            bpy = load(f"{RB}/Animations/all_animations_max_motextr_{kind}/{sx}_{f}.max.fbx"); arm = [o for o in bpy.data.objects if o.type == "ARMATURE"][0]; act = arm.animation_data.action; a, b = [int(round(v)) for v in act.frame_range]
            Q, P = [], []
            for fr in range(a, b+1):
                bpy.context.scene.frame_set(fr); g = pose_of(bpy, arm, ["Bip01 "+n for n in BONES]); M = [g["Bip01 "+n] for n in BONES]; L = [M[i] if PAR[i] < 0 else np.linalg.inv(M[PAR[i]]) @ M[i] for i in range(len(BONES))]
                from mathutils import Matrix
                Q.append([list(Matrix(l[:3, :3].tolist()).to_quaternion()) for l in L]); P.append(M[0][:3, 3])
            Q = np.array(Q)[..., [1, 2, 3, 0]]; P = np.array(P)
            for i in range(1, len(Q)): s = (Q[i]*Q[i-1]).sum(-1) < 0; Q[i][s] *= -1
            loop = kind == "xy"; n = len(P)-1; v = (P[-1]-P[0])/n if loop else np.zeros(3); v[1] = 0
            P = P-np.arange(len(P))[:, None]*v; P[:, [0, 2]] -= P[:, [0, 2]].mean(0) if loop else P[0, [0, 2]]
            if loop:   # 끝과 처음을 정확히 잇는다
                d = Q[0]*np.sign((Q[0]*Q[-1]).sum(-1, keepdims=True))-Q[-1]; w = np.linspace(0, 1, len(Q))[:, None, None]; Q = Q+d*w; Q /= np.linalg.norm(Q, axis=-1, keepdims=True); P = P+(P[0]-P[-1])*np.linspace(0, 1, len(P))[:, None]
            step = 1 if loop else 3; Q, P = Q[::step], P[::step]
            if nm in ("idle", "idle2", "look", "sit", "phone", "umbrella") : Q, P = Q[:220], P[:220]
            print(sx, nm, "프레임", len(Q), "속도 %.2f m/s" % (np.linalg.norm(v)*30), "골반 높이 %.2f" % P[:, 1].mean(), flush=True)
            out[f"{sx}_{nm}"] = dict(n=len(Q), fps=30/step, speed=float(np.linalg.norm(v)*30), loop=loop, at=sum(map(len, blob))); blob.append(np.concatenate([Q.reshape(len(Q), -1), P], 1).astype("<f4").tobytes())
    os.makedirs(WORK, exist_ok=True); json.dump(out, open(WORK+"/anim.json", "w")); open(WORK+"/anim.bin", "wb").write(b"".join(blob))

def skinlike(rgb):
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]; return ((r > g*1.12) & (g > b*1.02) & (r > .28) & (r-b > .10) & (r-b < .55) & (g > r*.52)).astype(float)

def avatar(name):
    from PIL import Image, ImageFilter
    base = glob.glob(f"{RB}/Avatars/*/{name}")[0]; bpy = load(f"{base}/Export/{name}.fbx"); arm = [o for o in bpy.data.objects if o.type == "ARMATURE"][0]; W = np.array(arm.matrix_world); rest = {b.name: ortho(C @ W @ np.array(b.matrix_local)) for b in arm.data.bones}
    obs = [o for o in bpy.data.objects if o.type == "MESH"]; R = [rest["Bip01 "+b] for b in BONES]
    # 손가락은 자연스럽게 굽힌 자세로 굳힌다
    curl = {}
    for sd, sgn in (("L", 1), ("R", -1)):
        H = rest[f"Bip01 {sd} Hand"]
        for f in range(1, 5):
            M = np.eye(4); prev = None
            for j, ang in (("", .42), ("1", .50), ("2", .35)):
                nm = f"Bip01 {sd} Finger{f}{j}"
                if nm not in rest: continue
                B = rest[nm]; o = B[:3, 3]; d = (rest.get(nm+"1", B)[:3, 3]-o) if not j else B[:3, 3]-prev; prev = o; d = d/(np.linalg.norm(d)+1e-9); ax = np.cross(d, np.array([-sgn*(-1.0), -.35, .0])); ax /= np.linalg.norm(ax)+1e-9; K = np.array([[0, -ax[2], ax[1]], [ax[2], 0, -ax[0]], [-ax[1], ax[0], 0]]); r = np.eye(3)+np.sin(ang*.6)*K+(1-np.cos(ang*.6))*K@K; T = np.eye(4); T[:3, :3] = r; T[:3, 3] = o-r@o; M = M @ T; curl[nm] = M.copy()
    # 핸들을 쥔 손: 마디마다 굽혀 지름 3.3cm 테를 감싼다. 쥔 자리(가운데, 엄지 쪽, 손바닥 쪽, 손끝 쪽)를 손뼈 좌표로 적어 둔다
    hold = {}; grips = []
    def spin(ax, a, o): K = np.array([[0, -ax[2], ax[1]], [ax[2], 0, -ax[0]], [-ax[1], ax[0], 0]]); M = np.eye(4); M[:3, :3] = np.eye(3)+np.sin(a)*K+(1-np.cos(a))*K@K; M[:3, 3] = o-M[:3, :3]@o; return M
    unit = lambda v: v/(np.linalg.norm(v)+1e-9)
    for sd in "LR":
        H = rest[f"Bip01 {sd} Hand"]; at = lambda n: rest[f"Bip01 {sd} Finger{n}"][:3, 3]; fs = [f for f in range(1, 5) if f"Bip01 {sd} Finger{f}" in rest]; base_ = np.mean([at(f) for f in fs], 0); f_ = unit(np.mean([unit(at(f"{f}2")-at(f)) for f in fs], 0)); t_ = at(fs[0])-at(fs[-1]); t_ = unit(t_-f_*(t_@f_)); p_ = np.cross(t_, f_)*(1 if sd == "R" else -1)   # 손바닥 쪽
        ax = np.cross(f_, p_); ctr = base_+f_*(-.004)+p_*.033
        for f in fs:
            M = np.eye(4)
            for j, a in (("", .92), ("1", 1.20), ("2", .82)):
                nm = f"Bip01 {sd} Finger{f}{j}"; o = M @ np.r_[rest[nm][:3, 3], 1]; M = spin(ax, a, o[:3]) @ M; hold[nm] = M; hold[nm+"Nub"] = M
        o = at("0"); tip = at("02")+unit(at("02")-at("01"))*.026; goal = ctr-f_*.034+t_*.040+p_*.006; d0, d1 = unit(tip-o), unit(goal-o); M = spin(unit(np.cross(d0, d1)), np.arccos(np.clip(d0@d1, -1, 1)), o)
        for j in ("0", "01", "02"): hold[f"Bip01 {sd} Finger{j}"] = M
        hold[f"Bip01 {sd} Finger0Nub"] = M; Hi = H[:3, :3].T; grips.append([(Hi @ (ctr-H[:3, 3])).tolist(), (Hi @ t_).tolist(), (Hi @ p_).tolist(), (Hi @ f_).tolist()])
    tex = {}
    for p in glob.glob(base+"/Textures/*.tga"):
        k = os.path.basename(p).split("_", 1)[1][:-4]; tex[k] = Image.open(p)
    rects = dict(body=(0, 0, 1024, 1024), head=(0, 1024, 512, 512), opacity=(512, 1024, 512, 512)); parts = []
    low = min((C @ W @ np.array(arm.matrix_world.inverted()) @ np.c_[np.array([o.matrix_world @ v.co for v in o.data.vertices]), np.ones(len(o.data.vertices))].T)[1].min() if False else np.array([(o.matrix_world @ v.co)[2] for v in o.data.vertices]).min() for o in obs)
    def grab(o, me):
        """삼각형 꼭짓점 단위로 뽑는다"""
        me.calc_loop_triangles(); mw = np.array(o.matrix_world); X = C @ mw; V = np.c_[np.array([v.co for v in me.vertices]), np.ones(len(me.vertices))] @ X.T; V = V[:, :3]; J = np.zeros((len(V), len(BONES))); gn = [g.name for g in o.vertex_groups]; Vn = V.copy(); acc = np.zeros(len(V)); D = np.zeros_like(V); G = np.zeros_like(V); TW = np.zeros((len(V), 3, 3)); TW[:] = np.eye(3)
        for i, v in enumerate(me.vertices):
            for g in v.groups:
                n = gn[g.group]; J[i, bone_index(n)] += g.weight
                if n in hold: G[i] += g.weight*((hold[n][:3, :3] @ V[i]+hold[n][:3, 3])-V[i]); TW[i] += g.weight*(hold[n][:3, :3]-np.eye(3))
                if n in curl: D[i] += g.weight*((curl[n][:3, :3] @ V[i]+curl[n][:3, 3])-V[i])
        VG = V+G; V = V+D; J /= J.sum(1, keepdims=True)+1e-9; uv = me.uv_layers[0].data; nrm = X[:3, :3]; cn = np.array([c.vector for c in me.corner_normals]) @ nrm.T; cn /= np.linalg.norm(cn, axis=1, keepdims=True)+1e-9; T = []
        for t in me.loop_triangles:
            mn = o.material_slots[t.material_index].material.name.split("_", 1)[1].lower()
            if "glasses" in mn: continue
            mn = "head" if "head" in mn else "opacity" if "opacity" in mn else "body"
            for l, vi in zip(t.loops, t.vertices): T.append((vi, l, ("body", "head", "opacity").index(mn)))
        T = np.array(T); U = np.array([uv[l].uv[:] for l in T[:, 1]]); ng = np.einsum('nij,nj->ni', TW[T[:, 0]], cn[T[:, 1]]); ng /= np.linalg.norm(ng, axis=1, keepdims=True)+1e-9; return V[T[:, 0]], cn[T[:, 1]], U, J[T[:, 0]], T[:, 2], VG[T[:, 0]], ng
    lods = []
    for ratio in (1.0, .30, .10):
        acc = []
        for o in obs:
            if ratio < 1: m = o.modifiers.get("dec") or o.modifiers.new("dec", "DECIMATE"); m.ratio = ratio; 
            for m in o.modifiers:
                if m.type == "ARMATURE": m.show_viewport = False
            ev = o.evaluated_get(bpy.context.evaluated_depsgraph_get()); me = ev.to_mesh(preserve_all_data_layers=True, depsgraph=bpy.context.evaluated_depsgraph_get()); acc.append(grab(o, me)); ev.to_mesh_clear()
        lods.append([np.concatenate(x) for x in zip(*acc)])
    acc = []   # 눈앞에서 보이는 손과 팔은 면을 한 번 더 나눠 둥글게 한다
    for o in obs:
        for m in list(o.modifiers):
            if m.type == "DECIMATE": o.modifiers.remove(m)
        q = o.modifiers.new("sub", "SUBSURF"); q.levels = q.render_levels = 1; dg = bpy.context.evaluated_depsgraph_get(); ev = o.evaluated_get(dg); me = ev.to_mesh(preserve_all_data_layers=True, depsgraph=dg); acc.append(grab(o, me)); ev.to_mesh_clear(); o.modifiers.remove(q)
    near = [np.concatenate(x) for x in zip(*acc)]; near[5][:, 1] -= low; lods = [l[:5] for l in lods]
    for l in lods: l[0][:, 1] -= low
    for m in R: m[1, 3] -= low
    V, N, U, J, M = lods[0]; Hd = R[5][:3, 3]
    # ---- 그림 한 장으로 모으기, 머리카락 색 바꾸기
    col = Image.new("RGB", (1024, 1536)); alpha = Image.new("L", (1024, 1536), 255); nor = Image.new("RGB", (512, 768), (128, 128, 255)); fem = name.find("Female") >= 0; tone = {"Female_Adult_01": (.17, .115, .085), "Female_Adult_12": (.10, .08, .075), "Male_Adult_16": (.115, .085, .07), "Female_Adult_15": (.20, .13, .09)}.get(name, (.085, .072, .066))
    hm = np.zeros((512, 512)); from PIL import ImageDraw
    hd = Image.new("L", (512, 512)); dr = ImageDraw.Draw(hd); k = np.nonzero(M.reshape(-1, 3)[:, 0] == 1)[0]; tv = V.reshape(-1, 3, 3); tu = U.reshape(-1, 3, 2); eye = rest["Bip01 REye"][:3, 3]-[0, low, 0]; ear = Hd[2]
    for t in k:
        c = tv[t].mean(0); up = c[1]-eye[1]; back = c[2]-(eye[2]+.0); h = np.clip((up-.045+back*.55)/.018, 0, 1) if back < .10 else np.clip((up+.055+(back-.10)*.8+max(back-.15, 0)*9)/.02, 0, 1)
        if h > 0: dr.polygon([(u*512, (1-v)*512) for u, v in tu[t] % 1.0000001], fill=int(h*255))
    print(name, 'uv', tu[k].min((0,1)), tu[k].max((0,1)), 'eye', eye, 'hair', np.asarray(hd).mean(), 'low', low)
    hm = np.asarray(hd.filter(ImageFilter.GaussianBlur(5)))/255.
    if name in ("Business_Male_04", "Delivery_Male_01"): hm = hm*0
    for kn, (x, y, w, h) in rects.items():
        im = tex.get(kn+"_color")
        if im is None: continue
        im = im.convert("RGBA" if kn == "opacity" else "RGB").resize((w, h), Image.LANCZOS)
        if kn == "opacity": alpha.paste(im.getchannel("A"), (x, y)); im = im.convert("RGB")
        a = np.asarray(im)/255.; lum = (a @ [.3, .59, .11])[..., None]; sel = (np.asarray(alpha.crop((x, y, x+w, y+h))) > 128) if kn == 'opacity' else hm > .6 if kn == 'head' else np.zeros(lum.shape[:2], bool); mean = max(lum[..., 0][sel].mean() if sel.any() else .3, .06); hair = np.clip((lum/mean)**1.1, .3, 2.2)*np.array(tone)*1.25
        if kn == "opacity": a = hair
        if kn == "head": a = a+(hair-a)*np.clip(hm*1.15, 0, 1)[..., None]
        col.paste(Image.fromarray((np.clip(a, 0, 1)*255).astype("u1")), (x, y)); nn = tex.get(kn+"_normal")
        if nn is not None: nor.paste(nn.convert("RGB").resize((w//2, h//2), Image.LANCZOS), (x//2, y//2))
    os.makedirs(OUT, exist_ok=True); col.save(f"{OUT}/{name}_c.jpg", quality=88); alpha.save(f"{OUT}/{name}_a.jpg", quality=85); nor.save(f"{OUT}/{name}_n.jpg", quality=86); cpx = np.asarray(col)/255.
    def finish(V, N, U, J, M):
        """그림 좌표를 모은 그림에 맞추고, 옷인지 살갗인지 꼭짓점에 적는다"""
        U = U.copy(); U = np.clip(np.where((U < -.001) | (U > 1.001), U % 1, U), .002, .998); r = np.array([rects["body"], rects["head"], rects["opacity"]], float)[M]; P = np.c_[(r[:, 0]+U[:, 0]*r[:, 2])/1024, (r[:, 1]+(1-U[:, 1])*r[:, 3])/1536]; px = cpx[np.clip((P[:, 1]*1536).astype(int), 0, 1535), np.clip((P[:, 0]*1024).astype(int), 0, 1023)]
        cloth = np.where(M == 0, 1-skinlike(px), 0.); b = J.argmax(1); hand = np.isin(b, [9, 13]); cloth[hand & (M == 0)] *= .15; cloth[np.isin(b, [16, 17, 20, 21])] *= .0; o = np.argsort(-J, 1)[:, :4]; w = np.take_along_axis(J, o, 1); w /= w.sum(1, keepdims=True)+1e-9
        low_ = np.where(np.isin(b, [0, 14, 15, 18, 19]) & (V[:, 1] < R[0][1, 3]-.02), 1., 0.); return P, cloth, low_, o, w
    def pack(V, N, U, J, M, kind=0):
        P, cl, lo, o, w = finish(V, N, U, J, M) if kind == 0 else (np.full((len(V), 2), -1.0) if U is None else U, np.ones(len(V))*1.0, np.zeros(len(V)), np.argsort(-J, 1)[:, :4], None)
        if w is None: w = np.take_along_axis(J, o, 1); w /= w.sum(1, keepdims=True)+1e-9
        rec = np.column_stack([np.round(V, 4), np.round(N, 3), np.round(P, 5), cl, lo, np.full(len(V), kind), o, np.round(w, 3)]); u, iv = np.unique(rec, axis=0, return_inverse=True); return u, iv.ravel()
    res = {}
    for i, l in enumerate(lods): res[f"lod{i}"] = pack(*l)
    res["grip"] = pack(near[5], near[6], near[2], near[3], near[4])
    # ---- 마스크: 코와 입 둘레 얼굴 면을 살짝 띄운다
    T = V.reshape(-1, 3, 3); c = T.mean(1); f = (M.reshape(-1, 3)[:, 0] == 1) & (c[:, 1] < eye[1]-.022) & (c[:, 1] > eye[1]-.118) & (c[:, 2] < eye[2]+.055); nt = N.reshape(-1, 3, 3)[f]; vt = T[f]; q = eye+np.array([0, -.062, .055])-np.array([eye[0], 0, 0]); d = vt-q; d /= np.linalg.norm(d, axis=-1, keepdims=True); vm = vt*.55+(q+d*.088*np.array([.82, .78, 1.02]))*.45+d*.006; jm = np.zeros((len(vm)*3, len(BONES))); jm[:, 5] = 1; res["mask"] = pack(vm.reshape(-1, 3), (d*.8+nt*.2).reshape(-1, 3), None, jm, None, 1)
    # ---- 롱패딩: 몸통을 감싸는 통과 소매
    rng = np.random.default_rng(1)
    def cloud(k):
        t = k.reshape(-1, 3).all(1); a = V.reshape(-1, 3, 3)[t]; ar = np.linalg.norm(np.cross(a[:, 1]-a[:, 0], a[:, 2]-a[:, 0]), axis=1); i = rng.choice(len(a), 30000, p=ar/ar.sum()); u = rng.dirichlet([1, 1, 1], 30000); return (a[i]*u[..., None]).sum(1)
    def ring_shell(cen, ax, ex, ey, hs, pts, pad, n=28):
        """축을 따라 단면마다 바깥 윤곽(받침 함수)을 구해 통을 만든다"""
        th = np.linspace(0, 2*np.pi, n+1)[:-1]; D = np.stack([np.cos(th), np.sin(th)], 1); out = []; s = (pts-cen)@ax; pl = np.c_[(pts-cen)@ex, (pts-cen)@ey]
        for h in hs:
            k = np.abs(s-h) < .035; q = pl[k]
            if len(q) < 5: k = np.argsort(np.abs(s-h))[:40]; q = pl[k]
            m = (q.max(0)+q.min(0))/2; sup = ((q-m)@D.T).max(0); sup = (np.roll(sup, 1)+sup*2+np.roll(sup, -1))/4; e = np.hypot((D[:, 0]/max(np.ptp(q[:, 0])/2+pad, .03)), D[:, 1]/max(np.ptp(q[:, 1])/2+pad, .03)); r = .45/e+.55*(sup+pad); out.append(cen+ax*h+(m[:, None]*np.array([ex, ey]).reshape(2, 3)).sum(0)+(D*r[:, None])@np.array([ex, ey]))
        return np.array(out)
    bi = J.argmax(1); sm = lambda a: np.apply_along_axis(lambda v: np.convolve(np.r_[v[0], v, v[-1]], [.25, .5, .25], "valid"), 0, a); vs, ns, js = [], [], []
    def emit(P, JJ, cap=False):
        G = np.concatenate([P, P[:, :1]], 1); du = np.gradient(P, axis=0); dv = np.roll(P, -1, 1)-np.roll(P, 1, 1); nn = np.cross(dv, du); ce = P.mean(1, keepdims=True); s = np.sign((nn*(P-ce)).sum(-1).mean()); nn = nn*s/(np.linalg.norm(nn, axis=-1, keepdims=True)+1e-9); NN = np.concatenate([nn, nn[:, :1]], 1); JG = np.concatenate([JJ, JJ[:, :1]], 1); a, b_ = P.shape[0]-1, P.shape[1]
        for i in range(a):
            for j in range(b_):
                t = [(i, j), (i, j+1), (i+1, j+1), (i, j), (i+1, j+1), (i+1, j)]; e = np.cross(G[i, j+1]-G[i, j], G[i+1, j+1]-G[i, j]); 
                if e @ NN[i, j] < 0: t = [t[0], t[2], t[1], t[3], t[5], t[4]]
                for k in t: vs.append(G[k]); ns.append(NN[k]); js.append(JG[k])
    knee = (R[15][1, 3]+R[19][1, 3])/2-.06; shd = (R[7][1, 3]+R[11][1, 3])/2; body = (M == 0) & np.isin(bi, [0, 1, 2, 3, 4, 6, 10, 14, 15, 18, 19]) & (np.abs(V[:, 0]) < abs(R[7][0, 3])+.02); hs = np.arange(knee-.04, shd+.095, .018); X, Y, Z = np.eye(3); Bd = ring_shell(np.zeros(3), Y, X, Z, hs, cloud(body), .024)
    for _ in range(5):
        for ax_ in (0, 2): Bd[..., ax_] = sm(Bd[..., ax_])
    t = np.clip((hs-(shd-.03))/.12, 0, 1)[:, None]; nk = R[4][:3, 3]; sh = np.clip(1-t**1.6*.74, .2, 1); Bd[..., 0] = nk[0]+(Bd[..., 0]-nk[0])*sh; Bd[..., 2] = nk[2]+(Bd[..., 2]-nk[2])*np.clip(1-t**2*.45, .3, 1)
    puff = .008*np.abs(np.sin((hs-knee)/.105*np.pi))[:, None]**.6*(hs < shd-.02)[:, None]; ce = Bd.mean(1, keepdims=True); d = Bd-ce; d[..., 1] = 0; Bd = Bd+d/np.linalg.norm(d, axis=-1, keepdims=True)*puff[..., None]
    fl = np.clip((R[0][1, 3]-hs)/(R[0][1, 3]-knee), 0, 1)[:, None, None]; Bd = ce+(Bd-ce)*(1+np.array([.10, 0, .34])*fl); hip = R[0][1, 3]; JB = np.zeros(Bd.shape[:2]+(len(BONES),)); keys = [(knee-.05, 14), (hip-.10, 14), (hip+.06, 0), (R[1][1, 3]+.04, 1), (R[2][1, 3]+.04, 2), (R[3][1, 3]+.04, 3), (shd+.10, 3), (shd+.2, 3)]
    for i, h in enumerate(hs):
        a = max([k for k in range(len(keys)-1) if keys[k][0] <= h] or [0]); w = np.clip((h-keys[a][0])/(keys[a+1][0]-keys[a][0]), 0, 1); w = w*w*(3-2*w)
        for (hh, b), ww in ((keys[a], 1-w), (keys[a+1], w)):
            if b == 14: x = np.clip(Bd[i, :, 0]/.24*.5+.5, 0, 1); x = x*x*(3-2*x); JB[i, :, 18] += ww*x*.56; JB[i, :, 14] += ww*(1-x)*.56; JB[i, :, 0] += ww*.44
            else: JB[i, :, b] += ww
    emit(Bd, JB); 
    for (u_, f_, h_) in ((7, 8, 9), (11, 12, 13)):
        for a, b, na, nb in ((u_, f_, 7, 8), (f_, h_, 6, 7)):
            p0, p1 = R[a][:3, 3], R[b][:3, 3]; L = np.linalg.norm(p1-p0); ax = (p1-p0)/L; ex = np.cross(ax, Z); ex /= np.linalg.norm(ex); ey = np.cross(ax, ex); pt = (M == 0) & np.isin(bi, [a, b] if a == u_ else [a]); hh = np.linspace(.0 if a == u_ else -.03, L+(.03 if a == u_ else -.005), 15); S = ring_shell(p0, ax, ex, ey, hh, cloud(pt), .020 if a == u_ else .012, 16); S = np.stack([sm(sm(S[..., k])) for k in range(3)], -1); S = S.mean(1, keepdims=True)+(S-S.mean(1, keepdims=True))*(np.interp(hh, [0, .04, .11], [.35, .80, 1.0]) if a == u_ else np.interp(hh, [L-.05, L-.005], [1.0, .74]))[:, None, None]; pf = .006*np.abs(np.sin((hh+.05)/.075*np.pi))[:, None]**.6; ce = S.mean(1, keepdims=True); d = S-ce; S = S+d/np.linalg.norm(d, axis=-1, keepdims=True)*pf[..., None]
            JS = np.zeros(S.shape[:2]+(len(BONES),)); q = np.clip((hh-(L-.05))/.10, 0, 1) if a == u_ else np.zeros(15); q0 = np.clip(1-hh/.12, 0, 1)*.62 if a == u_ else np.clip(1-(hh+.05)/.10, 0, 1); JS[..., a] = (1-q-q0)[:, None]; JS[..., b] += q[:, None]; JS[..., (a-1)] += q0[:, None]; emit(S, JS)
    uv = np.c_[np.full(len(vs), -1.), np.zeros(len(vs))]; res["coat"] = pack(np.array(vs), np.array(ns), uv, np.array(js), None, 2)
    # 패딩 안에 가려지는 몸은 뺀다
    keep = ~((M == 0) & np.isin(bi, [0, 1, 2, 3, 6, 10, 7, 8, 11, 12, 14, 18]) & (V[:, 1] > knee+.015)) ; kt = keep.reshape(-1, 3).any(1).repeat(3); res["under"] = pack(tuck(V[kt], bi[kt], R, knee), N[kt], U[kt], J[kt], M[kt])
    loc = []
    for i in range(len(BONES)): m = R[i] if PAR[i] < 0 else np.linalg.inv(R[PAR[i]]) @ R[i]; loc.append(m[:3, 3].tolist())
    head = dict(tuck=1, grip=grips, name=name, female=fem, hip=float(R[0][1, 3]), height=float(V[:, 1].max()), offs=loc, ibm=[np.linalg.inv(m).T.ravel().tolist() for m in R], parts={}); blob = b""
    for k, (v, i) in res.items():
        head["parts"][k] = [len(blob), len(v), len(i)]; blob += v[:, :8].astype("<f4").tobytes()+np.clip(v[:, 8:11]*[255, 255, 1], 0, 255).astype("u1").tobytes()+v[:, 11:15].astype("u1").tobytes()+np.round(v[:, 15:19]*255).astype("u1").tobytes(); blob += b"\0"*((-len(blob)) % 4)+i.astype("<u4").tobytes(); print(name, k, len(v), len(i)//3, v[:, :3].min(0).round(2), v[:, :3].max(0).round(2), flush=True)
    json.dump(head, open(f"{WORK}/{name}.json", "w")); open(f"{WORK}/{name}.bin", "wb").write(blob)

def tuck(V, bone, R, knee):
    """패딩 밑단 언저리의 다리를 안으로 좁힌다. 걸을 때 바지가 외투를 뚫고 나오지 않게"""
    V = V.copy()
    for a, b in ((14, 15), (18, 19)):
        k = np.isin(bone, (a, b)) & (V[:, 1] > knee-.07); p, q = R[a][:3, 3], R[b][:3, 3]; f = np.clip((V[k, 1]-q[1])/(p[1]-q[1]), 0, 1)[:, None]; c = q+(p-q)*f; s = 1-.50*np.clip((V[k, 1]-(knee-.07))/.09, 0, 1); V[k, 0] = c[:, 0]+(V[k, 0]-c[:, 0])*s; V[k, 2] = c[:, 2]+(V[k, 2]-c[:, 2])*s
    return V
def retuck():
    """이미 만든 사람들에게 tuck만 다시 입힌다 (한 번만)"""
    for n in WHO:
        h = json.load(open(f"{WORK}/{n}.json")); 
        if h.get("tuck"): continue
        b = bytearray(open(f"{WORK}/{n}.bin", "rb").read()); R = [np.linalg.inv(np.array(m).reshape(4, 4).T) for m in h["ibm"]]; at, nv, _ = h["parts"]["under"]
        P = np.frombuffer(b, "<f4", nv*8, at).reshape(nv, 8).copy(); J = np.frombuffer(b, np.uint8, nv*4, at+nv*35).reshape(nv, 4); w = np.frombuffer(b, np.uint8, nv*4, at+nv*39).reshape(nv, 4); old = P.copy()
        P[:, :3] = tuck(P[:, :3], J[np.arange(nv), w.argmax(1)], R, (R[15][1, 3]+R[19][1, 3])/2-.06); b[at:at+nv*32] = P.astype("<f4").tobytes(); h["tuck"] = 1
        open(f"{WORK}/{n}.bin", "wb").write(b); json.dump(h, open(f"{WORK}/{n}.json", "w")); print(n, "옮긴 점", int((np.abs(P-old).sum(1) > 1e-5).sum()), "가장 멀리", float(np.abs(P[:, :3]-old[:, :3]).max().round(3)))
def pack_all():
    h = dict(bones=BONES, parents=PAR, clips=json.load(open(WORK+"/anim.json")), who=[]); blob = open(WORK+"/anim.bin", "rb").read()
    for n in WHO: a = json.load(open(f"{WORK}/{n}.json")); a["at"] = len(blob); blob += open(f"{WORK}/{n}.bin", "rb").read(); h["who"].append(a)
    j = json.dumps(h).encode(); open(OUT+"/people.bin", "wb").write(struct.pack("<I", len(j))+j+blob); print("people.bin", len(blob)//1024, "KB")
if __name__ == "__main__":
    a = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else sys.argv[1:]; {"avatar": lambda: avatar(a[1]), "anim": anim, "pack": pack_all, "retuck": retuck}[a[0]]()
