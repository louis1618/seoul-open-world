"""게임에서 쓰는 활주로 목록 (군 공항 제외)."""
import numpy as np, shapely
from common import *
def runways():
    a, g = load("infrastructure", "class='runway'", "names.primary nm,source_tags st")
    out = []
    for i in range(len(g)):
        t = dict(a["st"][i] or []); ref = t.get("ref", ""); p = shapely.get_coordinates(g[i])
        if ref in ("16L/34R", "16R/34L", "15R/33L", "15L/33R"): ap = "인천국제공항"
        elif ref in ("14L/32R", "14R/32L"): ap = "김포국제공항"
        else: continue
        out.append(dict(ap=ap, ref=ref, a=p[0], b=p[-1], w=float(t.get("width", 60))))
    m1, m2 = np.array([-683.6, 328.9]), np.array([335.6, -466.6]); c = (m1+m2)/2; d = (m2-m1)/np.linalg.norm(m2-m1)
    out.append(dict(ap="여의도 활주로", ref="05/23", a=c-d*560, b=c+d*560, w=30.))
    return out
