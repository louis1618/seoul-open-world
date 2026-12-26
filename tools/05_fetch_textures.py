"""Poly Haven(CC0) 바닥·벽 재질을 받는다."""
import json, os, sys, urllib.request
from concurrent.futures import ThreadPoolExecutor
D = "/home/user/geo-raw/tex/"
def get(u): return urllib.request.urlopen(urllib.request.Request(u, headers={"User-Agent": "asset-fetch"}), timeout=60).read()
def one(n):
    f = json.loads(get(f"https://api.polyhaven.com/files/{n}")); r = []
    for k, s in (("Diffuse", "c"), ("nor_gl", "n"), ("Rough", "r"), ("AO", "a")):
        if k in f and not os.path.exists(f"{D}{n}_{s}.jpg"): open(f"{D}{n}_{s}.jpg", "wb").write(get(f[k]["1k"]["jpg"]["url"]))
        r.append(k in f)
    return n, r
for x in ThreadPoolExecutor(8).map(one, sys.argv[1:]): print(*x)
