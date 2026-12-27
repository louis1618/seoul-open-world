"""거리와 가게의 물건: Poly Haven의 CC0 스캔 모형을 게임에 맞게 줄이고 그림을 한 묶음으로 모은다.
받은 모형: /home/user/geo-raw/phm/{이름}/ (gltf 1k). 결과: geo-work/kit/items.pkl, assets/textures/kit.jpg (512 칸을 세로로 쌓은 배열)
W 전체 칸, Q 한 칸의 1/4을 쓰는 작은 물건. (이름, 남길 삼각형 수, 칸, 키(m) 또는 None, 고를 메시 이름의 일부)"""
import json, os, pickle, sys, numpy as np
from multiprocessing import Pool
from PIL import Image
RAW = "/home/user/geo-raw/phm/"; OUT = "/home/user/geo-work/kit/"; TEX = "/home/user/seoul-open-world/assets/textures/kit.jpg"; N = 512
ITEMS = [
 ("exterior_aircon_unit", 900, "W", None, None), ("korean_fire_extinguisher_01", 500, "Q", None, None), ("korean_public_payphone_01", 900, "Q", .74, None), ("plastic_monobloc_chair_01", 700, "Q", None, None), ("plastic_crate_01", 900, "Q", None, None),
 ("plastic_crate_02", 700, "Q", None, None), ("plastic_crate_03", 900, "Q", None, None), ("cardboard_box_01", 160, "Q", None, None), ("trashbag", 420, "Q", None, None), ("standing_chalkboard_01", 260, "Q", None, None), ("security_camera_01", 420, "Q", None, None),
 ("metal_trash_can", 700, "Q", None, None), ("utility_box_01", 420, "W", None, None), ("utility_box_02", 520, "W", None, None), ("power_box_01", 420, "Q", None, None), ("potted_plant_04", 900, "Q", None, None), ("planter_box_01", 260, "Q", None, None), ("planter_box_02", 300, "Q", None, None),
 ("planter_box_03", 360, "Q", None, None), ("small_lpg_tank", 500, "Q", None, None), ("propane_tank", 420, "Q", None, None), ("hand_truck", 800, "Q", None, None), ("outdoor_table_chair_set_01", 1800, "W", None, None), ("wooden_ladder", 500, "Q", None, None), ("CashRegister_01", 900, "Q", .34, None),
 ("bar_chair_round_01", 700, "Q", None, None), ("dining_chair_02", 800, "W", None, None), ("wooden_table_02", 196, "W", None, None), ("round_wooden_table_01", 500, "W", None, None), ("wooden_display_shelves_01", 700, "Q", None, None), ("steel_frame_shelves_03", 900, "W", None, None), ("croissant", 180, "Q", None, None),
 ("carrot_cake", 420, "Q", None, None), ("strawberry_chocolate_cake", 420, "Q", None, None), ("wine_bottles_01", 260, "Q", None, None), ("BarberShopChair_01", 1500, "W", None, None), ("ornate_mirror_01", 400, "Q", None, None), ("long_life_food", 260, "Q", None, None), ("multi_cleaner_bottle", 220, "Q", None, None),
 ("bleach_bottle", 200, "Q", None, None), ("all_purpose_cleaner", 240, "Q", None, None), ("book_encyclopedia_set_01", 480, "Q", None, None), ("medical_box", 200, "Q", None, None), ("classic_laptop", 420, "Q", .26, None), ("tea_set_01", 900, "Q", None, None), ("vintage_microwave", 300, "Q", .32, None), ("electric_stove", 700, "Q", None, None),
 ("modern_ceiling_lamp_01", 420, "Q", None, None), ("hanging_industrial_lamp", 420, "Q", None, None), ("mounted_fluorescent_lights", 300, "Q", None, None), ("bananas", 260, "Q", None, None), ("food_apple_01", 60, "Q", None, None), ("food_pears_asian_01", 60, "Q", None, None), ("food_lime_01", 48, "Q", None, None), ("lemon", 48, "Q", None, None),
 ("sweet_potato", 48, "Q", None, None), ("yellow_onion", 48, "Q", None, None), ("sofa_02", 800, "W", None, None), ("modern_arm_chair_01", 900, "Q", None, None), ("mid_century_lounge_chair", 900, "Q", None, None), ("metal_stool_01", 420, "Q", None, None), ("metal_stool_02", 420, "Q", None, None), ("wooden_stool_01", 420, "Q", None, None),
 ("metal_office_desk", 600, "W", None, None), ("clipboard", 120, "Q", None, None), ("wall_clock", 260, "Q", None, None), ("wicker_basket_01", 420, "Q", None, None), ("wicker_basket_02", 420, "Q", None, None), ("plastic_container", 300, "Q", None, None), ("industrial_pastic_container", 420, "Q", None, None), ("wooden_crate_01", 420, "Q", None, None),
 ("wooden_crate_02", 420, "Q", None, None), ("compost_bags", 700, "Q", None, None), ("plastic_broom", 300, "Q", None, None), ("ladder_sectioned_01", 700, "Q", None, None), ("modern_coffee_table_01", 300, "Q", None, None), ("coffee_table_round_01", 300, "Q", None, None), ("side_table_01", 200, "Q", None, None), ("desk_lamp_arm_01", 420, "Q", None, None),
 ("painted_wooden_bench", 300, "W", None, None), ("concrete_road_barrier", 420, "W", None, None), ("plastic_jerrycan", 300, "Q", None, None), ("ceramic_vase_01", 200, "Q", None, None), ("ceramic_vase_03", 200, "Q", None, None), ("hanging_picture_frame_01", 120, "Q", None, None), ("fancy_picture_frame_01", 120, "Q", None, None), ("throw_pillows_01", 300, "Q", None, None),
 ("tool_cart", 700, "Q", None, None), ("rollershutter_door", 420, "W", None, None), ("covered_car", 1500, "W", None, None), ("wooden_bookshelf_worn", 700, "Q", None, None), ("garden_hose_wall_mounted_01", 420, "Q", None, None), ("modern_wooden_cabinet", 500, "Q", None, None), ("russian_food_cans_01", 160, "Q", None, None), ("wooden_bowl_01", 160, "Q", None, None),
 ("pot_enamel_01", 300, "Q", None, None), ("plastic_bottle_gallon", 240, "Q", None, None), ("industrial_storage_cart", 900, "Q", None, None), ("drawer_cabinet", 500, "Q", None, None), ("spray_paint_bottles", 200, "Q", None, None), ("television_02", 260, "Q", None, None), ("WetFloorSign_01", 160, "Q", None, None)]

def gltf(n):
    """노드 자리까지 펼친 (위치, 법선, uv, 재질) 삼각형 목록"""
    d = f"{RAW}{n}/"; g = json.load(open(f"{d}{n}.gltf")); B = [open(d+b["uri"], "rb").read() for b in g["buffers"]]; A = g["accessors"]; V = g["bufferViews"]; TY = {5126: "<f4", 5125: "<u4", 5123: "<u2", 5121: "u1"}; K = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}
    def acc(i):
        a = A[i]; v = V[a["bufferView"]]; k = K[a["type"]]; t = np.dtype(TY[a["componentType"]]); o = v.get("byteOffset", 0)+a.get("byteOffset", 0); s = v.get("byteStride", t.itemsize*k); b = np.frombuffer(B[v["buffer"]], "u1", offset=o, count=min(s*a["count"], len(B[v["buffer"]])-o))
        if s == t.itemsize*k: return np.frombuffer(b.tobytes()[:s*a["count"]], t).reshape(-1, k)
        return np.stack([np.frombuffer(b[j*s:j*s+t.itemsize*k].tobytes(), t) for j in range(a["count"])])
    def mat(q):
        if "matrix" in q: return np.array(q["matrix"]).reshape(4, 4).T
        x, y, z, w = q.get("rotation", [0, 0, 0, 1]); R = np.array([[1-2*(y*y+z*z), 2*(x*y-z*w), 2*(x*z+y*w)], [2*(x*y+z*w), 1-2*(x*x+z*z), 2*(y*z-x*w)], [2*(x*z-y*w), 2*(y*z+x*w), 1-2*(x*x+y*y)]]); M = np.eye(4); M[:3, :3] = R*np.array(q.get("scale", [1, 1, 1])); M[:3, 3] = q.get("translation", [0, 0, 0]); return M
    out = []
    def walk(i, M):
        q = g["nodes"][i]; M = M@mat(q)
        if "mesh" in q:
            for p in g["meshes"][q["mesh"]]["primitives"]:
                a = p["attributes"]; P = acc(a["POSITION"])@M[:3, :3].T+M[:3, 3]; I = acc(p["indices"]).reshape(-1, 3).astype(int); I = I[:, ::-1] if np.linalg.det(M[:3, :3]) < 0 else I; out.append((q.get("name", ""), P, acc(a["TEXCOORD_0"]), I, p.get("material", 0)))
        for c in q.get("children", []): walk(c, M)
    for r in g["scenes"][g.get("scene", 0)]["nodes"]: walk(r, np.eye(4))
    def img(m):
        q = g["materials"][m]; b = q.get("pbrMetallicRoughness", {}); f = b.get("baseColorFactor", [1, 1, 1, 1]); r = b.get("roughnessFactor", 1.0); me = b.get("metallicFactor", 1.0); o = lambda k: Image.open(d+g["images"][g["textures"][k["index"]]["source"]]["uri"]).convert("RGB")
        c = o(b["baseColorTexture"]) if "baseColorTexture" in b else Image.new("RGB", (8, 8), tuple(int(255*(v**(1/2.2))) for v in f[:3])); mr = np.asarray(o(b["metallicRoughnessTexture"]).resize((64, 64)))/255. if "metallicRoughnessTexture" in b else np.ones((1, 1, 3)); return c, float(mr[..., 1].mean()*r), float(mr[..., 2].mean()*me)
    return out, img, len(g["materials"])

def slim(P, U, I, want):
    """블렌더의 접기 줄이기: uv 이음새를 지키며 삼각형 수를 줄인다"""
    if len(I) <= want: return P, U, I
    import bpy
    bpy.ops.wm.read_factory_settings(use_empty=True); me = bpy.data.meshes.new("a"); key = np.round(P, 5); u, inv = np.unique(key, axis=0, return_inverse=True); F = inv.reshape(-1)[I]; ok = (F[:, 0] != F[:, 1])&(F[:, 1] != F[:, 2])&(F[:, 0] != F[:, 2]); F, I = F[ok], I[ok]
    me.vertices.add(len(u)); me.vertices.foreach_set("co", u.astype("f4").ravel()); me.loops.add(F.size); me.loops.foreach_set("vertex_index", F.astype("i4").ravel()); me.polygons.add(len(F)); me.polygons.foreach_set("loop_start", np.arange(0, F.size, 3, dtype="i4")); me.polygons.foreach_set("loop_total", np.full(len(F), 3, "i4"))
    l = me.uv_layers.new(name="uv"); l.data.foreach_set("uv", U[I].astype("f4").ravel()); me.update(); me.validate(); o = bpy.data.objects.new("a", me); bpy.context.scene.collection.objects.link(o); bpy.context.view_layer.objects.active = o; m = o.modifiers.new("d", "DECIMATE"); m.ratio = want/len(F); m.use_collapse_triangulate = True
    q = o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); q.calc_loop_triangles(); nl = len(q.loops); v = np.zeros(len(q.vertices)*3, "f4"); q.vertices.foreach_get("co", v); lv = np.zeros(nl, "i4"); q.loops.foreach_get("vertex_index", lv); uv = np.zeros(nl*2, "f4"); q.uv_layers[0].data.foreach_get("uv", uv); t = np.zeros(len(q.loop_triangles)*3, "i4"); q.loop_triangles.foreach_get("loops", t)
    return v.reshape(-1, 3)[lv].astype(float), uv.reshape(-1, 2).astype(float), t.reshape(-1, 3)

def work(a):
    n, want, slot, tall, pick = a; c = f"{OUT}{n}_{want}.pkl"
    if os.path.exists(c): return n, pickle.load(open(c, "rb"))
    try:
        parts, img, nm = gltf(n); tot = sum(len(p[3]) for p in parts); P, U, I, M, o = [], [], [], [], 0
        used = sorted({p[4] for p in parts}); 
        for name, p, u, i, m in parts:
            p2, u2, i2 = slim(p, u, i, max(int(want*len(i)/tot), 8)); P.append(p2); U.append(u2); I.append(i2+o); M.append(np.full(len(p2), used.index(m))); o += len(p2)
        P, U, I, M = np.concatenate(P), np.concatenate(U), np.concatenate(I), np.concatenate(M); P = P[I]; U = U[I]; M = M[I[:, 0]]   # (삼각형, 3, …)
        P = P-[(P[..., 0].min()+P[..., 0].max())/2, P[..., 1].min(), (P[..., 2].min()+P[..., 2].max())/2]
        if tall: P = P*tall/P[..., 1].max()
        ims = [img(m) for m in used]; k = 1 if len(ims) == 1 else 2 if len(ims) <= 4 else 4; sheet = Image.new("RGB", (N, N)); s = N//k; R = np.zeros(len(P)); ME = np.zeros(len(P))
        for j, (im, ro, me) in enumerate(ims[:k*k]): sheet.paste(im.resize((s, s), Image.LANCZOS), (j % k*s, j//k*s))
        for j, (im, ro, me) in enumerate(ims): q = M == j; R[q] = ro; ME[q] = me
        span = np.ptp(U, axis=1).max(); U = U-np.floor(U.mean(1, keepdims=True)); over = float((U.min() < -.02) or (U.max() > 1.02)); U = np.clip(U, 0, 1); e = 1.5/s; U = U*(1-2*e)+e; j = np.minimum(M, k*k-1); U = (U+np.stack([j % k, j//k], -1)[:, None])/k
        n_ = np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0]); A = np.linalg.norm(n_, axis=1); g = A > 1e-9; P, U, R, ME = P[g], U[g], R[g], ME[g]
        r = dict(P=P.astype("f4"), U=U.astype("f4"), R=R, M=ME, img=np.asarray(sheet), slot=slot, over=over, tri=(tot, len(P))); pickle.dump(r, open(c, "wb")); return n, r
    except Exception as e: import traceback; traceback.print_exc(); return n, None

def main():
    import goods
    with Pool(4) as p: R = dict(p.map(work, ITEMS, 1))
    layers = [Image.fromarray(a) for a in goods.sheets()]; items = {}; quad = None; q = 4
    for n, *_ in ITEMS:
        r = R[n]
        if r is None: print("빠짐", n); continue
        im = Image.fromarray(r["img"])
        if r["slot"] == "W": layers.append(im); at = (len(layers)-1, 0, 0, 1.)
        else:
            if q == 4: layers.append(Image.new("RGB", (N, N))); quad = len(layers)-1; q = 0
            layers[quad].paste(im.resize((N//2, N//2), Image.LANCZOS), (q % 2*N//2, q//2*N//2)); at = (quad, q % 2*.5, q//2*.5, .5); q += 1
        U = np.clip(r["U"], .004, .996)*at[3]+[at[1], at[2]] if at[3] < 1 else r["U"]; items[n] = dict(P=r["P"], U=U.astype("f4"), L=at[0], R=r["R"], M=r["M"]); print(n, r["tri"], "칸", at[0], "넘침" if r["over"] else "", r["P"].reshape(-1, 3).max(0).round(2))
    big = Image.new("RGB", (N, N*len(layers))); [big.paste(l, (0, i*N)) for i, l in enumerate(layers)]; big.save(TEX, quality=90); pickle.dump(items, open(OUT+"items.pkl", "wb")); print(len(layers), "칸", os.path.getsize(TEX)//1024, "KB")
if __name__ == "__main__": main()
