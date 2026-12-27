"""Blender(bpy)로 모형을 다듬는다: 맞닿은 점을 합치고, 꺾인 모서리를 깎고(bevel), 큰 면이 법선을 이끌게 한다(weighted normal)."""
import bpy, numpy as np
def refine(vi, width=.010, segments=2, angle=38, clamp=True):
    """(꼭짓점[위치, 법선, uv, 재질], 번호) → 같은 꼴. 얇은 면이 뒤집히지 않게 깎는 폭은 모서리 길이에 맞춰 줄어든다."""
    v, i = vi; key = np.round(v[:, :3]*2000).astype(np.int64); u, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True); inv = inv.ravel(); F = inv[i.reshape(-1, 3)]; M = v[i.reshape(-1, 3)[:, 0], 8].astype(int)
    ok = (F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2]); F, M = F[ok], M[ok]
    me = bpy.data.meshes.new("m"); me.from_pydata(v[first, :3].tolist(), [], F.tolist()); mats = np.unique(M)
    for m in mats: me.materials.append(bpy.data.materials.get(f"k{m}") or bpy.data.materials.new(f"k{m}"))
    me.polygons.foreach_set("material_index", np.searchsorted(mats, M).astype(np.int32)); me.polygons.foreach_set("use_smooth", np.ones(len(F), bool)); me.update()
    ob = bpy.data.objects.new("o", me); bpy.context.scene.collection.objects.link(ob); bpy.context.view_layer.objects.active = ob
    d = ob.modifiers.new("d", "DECIMATE"); d.decimate_type = "DISSOLVE"; d.angle_limit = np.radians(.5); d.delimit = {"MATERIAL"}
    b = ob.modifiers.new("b", "BEVEL"); b.width = width; b.segments = segments; b.limit_method = "ANGLE"; b.angle_limit = np.radians(angle); b.use_clamp_overlap = clamp; b.miter_outer = "MITER_ARC"; b.harden_normals = False
    ob.modifiers.new("t", "TRIANGULATE"); w = ob.modifiers.new("w", "WEIGHTED_NORMAL"); w.mode = "FACE_AREA"; w.keep_sharp = False
    e = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()); g = e.to_mesh(); n = len(g.vertices); co = np.empty(n*3); g.vertices.foreach_get("co", co); co = co.reshape(-1, 3); L = np.empty(len(g.loops), np.int32); g.loops.foreach_get("vertex_index", L)
    N = np.empty(len(g.loops)*3); g.corner_normals.foreach_get("vector", N); N = N.reshape(-1, 3); K = np.empty(len(g.polygons), np.int32); g.polygons.foreach_get("material_index", K); K = np.repeat(mats[K], 3)
    rec = np.column_stack([np.round(co[L], 4), np.round(N, 3), np.zeros((len(L), 2)), K]); u, iv = np.unique(rec, axis=0, return_inverse=True); e.to_mesh_clear(); bpy.data.objects.remove(ob); bpy.data.meshes.remove(me)
    return u.astype(np.float32), iv.ravel().astype(np.uint32)
