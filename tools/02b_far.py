"""원경: GLO-90 자료로 반경 약 100 km 지형을 256 m 격자로 만든다."""
import numpy as np, rasterio, subprocess, os
from rasterio.merge import merge
from rasterio.warp import reproject, Resampling
from rasterio.transform import from_origin
from concurrent.futures import ThreadPoolExecutor
from common import *
names = [f"Copernicus_DSM_COG_30_N{a}_00_E{o}_00_DEM" for a in (36, 37, 38) for o in (125, 126, 127, 128)]
def get(n):
    f = f"{RAW}{n}.tif"
    if not os.path.exists(f): subprocess.run(["curl", "-sf", "-o", f, f"https://copernicus-dem-90m.s3.amazonaws.com/{n}/{n}.tif"])
    return f if os.path.exists(f) else None
fs = [f for f in ThreadPoolExecutor(6).map(get, names) if f]
print(len(fs), "tiles")
dem, dt = merge([rasterio.open(f) for f in fs], res=(1/1200, 1/1200), nodata=0); C, N = 256, 768
h = np.zeros((N, N), np.float32); R = C*(N-1)/2
reproject(dem[0], h, src_transform=dt, src_crs="EPSG:4326", dst_transform=from_origin(-R-C/2, R+C/2, C, C), dst_crs=PROJ, resampling=Resampling.average)
np.save(OUT+"far.npy", h); print(h.shape, h.max(), (h < 1).mean())
