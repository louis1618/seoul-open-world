"""모형의 면이 뒤집혔는지 검사: 바깥이나 운전석에서 광선을 쏘아 처음 닿은 면이 등을 보이면 재질별로 센다."""
import sys, struct, json, numpy as np, trimesh
from trimesh.ray.ray_pyembree import RayMeshIntersector as R
def load(path):
    b = open(path, "rb").read(); n = struct.unpack("<I", b[:4])[0]; h = json.loads(b[4:4+n]); B = b[4+n:]; veh = "parts" not in h; P = h if veh else h["parts"]; s = 32 if veh else 24
    for k, (o, nv, ni) in P.items():
        v = np.frombuffer(B[o:o+nv*s], "<f4").reshape(nv, -1); m = np.frombuffer(B[o+nv*s:o+nv*(s+1)], "u1"); i0 = o+((nv*(s+2)+3)//4)*4; yield k, v[:, :3].astype(float), np.frombuffer(B[i0:i0+ni*4], "<u4").reshape(-1, 3).astype(int), m
def look(v, f, m, eyes, n=3000):
    r = np.random.default_rng(1); tm = trimesh.Trimesh(v, f, process=False); ray = R(tm); c = {}
    for e in eyes:
        d = r.normal(size=(n, 3)); d /= np.linalg.norm(d, axis=1, keepdims=True); o = np.repeat([e], n, 0)
        if len(eyes) > 2: t = v[r.integers(0, len(v), n)]+r.normal(size=(n, 3))*.02; d = t-o; d /= np.linalg.norm(d, axis=1, keepdims=True)
        t = ray.intersects_first(o, d); k = t >= 0; fn = np.cross(v[f[:, 1]]-v[f[:, 0]], v[f[:, 2]]-v[f[:, 0]]); bad = (fn[t[k]]*d[k]).sum(1) > 0; mm = m[f[t[k], 0]]
        for a in np.unique(mm): q = c.setdefault(int(a), [0, 0]); q[0] += int(bad[mm == a].sum()); q[1] += int((mm == a).sum())
    return c
if __name__ == "__main__":
    for path in sys.argv[1:]:
        for k, v, f, m in load(path):
            if k.endswith(("_glass", "_g", "_l", "_mirror", "_low")): continue
            eyes = [(-.36, .62, .25), (0, .6, .3)] if k in ("sedan_in", "sport_in", "taxi_in") else [(-.25, .6, .1), (0, .6, .1)] if k == "plane_in" else [v.mean(0)+np.array(e)*np.ptp(v, 0).max()*1.3 for e in ((1, .4, 1), (-1, .3, 1), (1, .5, -1), (-1, .9, -1), (0, 1, .1), (1, .1, 0), (0, .1, 1), (0, .2, -1))]
            c = look(v, f, m, eyes); b = sum(a[0] for a in c.values()); t = sum(a[1] for a in c.values())
            if b > .02*t: print(f"{k:14s} 뒤집힘 {b/t:.0%}", {a: f"{q[0]}/{q[1]}" for a, q in c.items() if q[0] > .1*q[1]})
