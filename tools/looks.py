"""건물 외벽 양식표. 색은 선형 반사율, 길이는 m. 광화문~종각의 이름난 건물은 현장 사진을 보고 하나씩 맞췄다."""
COLS = ["fh","gf","cw","x0","x1","y0","y1","dep", "wr","wg","wb","layer","scale","rough","jx","jy", "gr","gg","gb","mirror","fr","fg","fb","fw",
        "nx","ny","lit","office","ar","ag","ab","pat", "s0","s1","top","crown","gtype","ends","metal","col", "br","bg","bb","mot"]
BASE = dict(fh=3.6, gf=0, cw=3, x0=.2, x1=.8, y0=.28, y1=.8, dep=.16, wall=(.5,.5,.48), layer=5, scale=.3, rough=.8, jx=0, jy=0, glass=(.03,.036,.042), mirror=.25,
            frame=(.12,.12,.125), fw=.05, nx=1, ny=1, lit=.42, office=0, acc=(.3,.3,.3), pat=0, s0=0, s1=0, top=.6, crown=0, gtype=0, ends=0, metal=0, col=0, two=(.3,.3,.3), mot=0)
STYLES = []; NAME = {}
def S(name, **k):
    d = {**BASE, **k}; y = max(d["wall"]); d["wall"] = tuple(v*(min(y, .44)+(max(y, .44)-.44)*.5)/y for v in d["wall"])   # 때 탄 외벽은 새 칠보다 어둡다
    r = [d[c] for c in COLS[:8]]+list(d["wall"])+[d["layer"], d["scale"], d["rough"], d["jx"], d["jy"]]+list(d["glass"])+[d["mirror"]]+list(d["frame"])+[d["fw"]]
    r += [d["nx"], d["ny"], d["lit"], d["office"]]+list(d["acc"])+[d["pat"], d["s0"], d["s1"], d["top"], d["crown"], d["gtype"], d["ends"], d["metal"], d["col"]]+list(d["two"])+[d["mot"]]
    assert len(r) == len(COLS); NAME[name] = len(STYLES); STYLES.append([float(v) for v in r])
# pat: 1 창 안쪽에 스팬드럴 판(s0~s1) 2 기둥 띠를 둘째 색으로 3 층 띠를 둘째 색으로 4 가로 루버 5 도톰한 정사각 창
# gtype: 0 창 그대로 1 가게 유리 2 높은 로비 유리 3 돌기둥과 그늘진 회랑. crown: 0 벽 1 둘째 색 2 설비 루버
W, G, B_, K = (.70,.69,.66), (.42,.41,.39), (.52,.45,.36), (.045,.047,.05)
S("blank", x0=.5, x1=.5, dep=0)
# --- 상가 (0) ---
S("shop_tile_white", wall=(.66,.65,.61), layer=8, scale=.5, rough=.35, fh=3.4, gf=3.4, cw=3.6, x0=.06, x1=.94, y0=.30, y1=.86, dep=.10, nx=3, ny=2, fw=.055, frame=(.55,.55,.54), gtype=1, lit=.5, ends=.35)
S("shop_tile_brown", wall=(.30,.20,.145), layer=8, scale=.5, rough=.4, fh=3.4, gf=3.4, cw=3.2, x0=.08, x1=.92, y0=.32, y1=.84, dep=.12, nx=2, ny=2, fw=.055, frame=(.10,.075,.06), gtype=1, lit=.5, ends=.4)
S("shop_granite", wall=(.44,.42,.40), layer=9, scale=1.15, rough=.45, fh=3.5, gf=3.6, cw=4.2, x0=.05, x1=.95, y0=.26, y1=.88, dep=.14, nx=4, ny=1, fw=.05, frame=(.07,.07,.075), jx=.9, jy=.6, gtype=1, lit=.5, ends=.5)
S("shop_brick", wall=(.34,.16,.105), layer=6, scale=.55, fh=3.3, gf=3.4, cw=3.0, x0=.16, x1=.84, y0=.30, y1=.80, dep=.18, nx=2, ny=1, fw=.06, frame=(.60,.60,.58), gtype=1, lit=.45, ends=.4)
S("shop_metal", wall=(.20,.205,.215), layer=5, scale=.2, rough=.38, metal=.6, fh=3.5, gf=3.6, cw=2.8, x0=.03, x1=.97, y0=.10, y1=.94, dep=.07, nx=2, ny=1, fw=.05, jx=1.4, jy=1.75, gtype=1, lit=.5, ends=.6)
S("shop_ribbon", wall=(.60,.57,.50), layer=5, scale=.3, fh=3.4, gf=3.4, cw=2.4, x0=0, x1=1, y0=.34, y1=.84, dep=.12, nx=2, ny=1, fw=.055, frame=(.50,.50,.49), gtype=1, lit=.5, ends=.3)
S("shop_glass", wall=(.10,.105,.11), layer=5, rough=.4, fh=3.6, gf=3.8, cw=1.5, x0=.03, x1=.97, y0=.02, y1=.98, dep=.05, glass=(.03,.045,.05), mirror=.4, pat=1, s0=.80, s1=.98, acc=(.05,.055,.06), gtype=1, lit=.5, ends=.2)
S("shop_conc_dark", wall=(.29,.285,.275), layer=10, scale=.28, fh=3.4, gf=3.5, cw=3.4, x0=.12, x1=.88, y0=.24, y1=.88, dep=.22, nx=2, ny=1, frame=(.05,.05,.05), jx=1.2, jy=1.7, gtype=1, lit=.45, ends=.5)
# --- 빌라 (1) 주택 (2) ---
S("villa_red", wall=(.285,.140,.100), layer=6, scale=.55, fh=2.9, cw=3.3, x0=.24, x1=.76, y0=.34, y1=.82, dep=.14, nx=2, frame=(.62,.62,.60), lit=.5, ends=.3)
S("villa_yellow", wall=(.43,.33,.225), layer=6, scale=.55, fh=2.9, cw=3.5, x0=.22, x1=.78, y0=.34, y1=.82, dep=.14, nx=2, frame=(.62,.62,.60), lit=.5, ends=.3)
S("villa_granite", wall=(.56,.52,.46), layer=9, scale=1.15, rough=.6, fh=2.95, cw=3.7, x0=.18, x1=.82, y0=.32, y1=.84, dep=.12, nx=3, frame=(.60,.60,.59), jx=.9, jy=.48, lit=.5, ends=.35)
S("villa_dark", wall=(.21,.12,.095), layer=6, scale=.55, fh=2.95, cw=3.3, x0=.22, x1=.78, y0=.32, y1=.84, dep=.14, nx=2, frame=(.09,.09,.09), lit=.5, ends=.35)
S("house_red", wall=(.28,.145,.105), layer=6, scale=.55, fh=2.9, cw=3.6, x0=.28, x1=.72, y0=.34, y1=.78, dep=.15, nx=2, frame=(.35,.22,.13), lit=.5, ends=.4)
S("house_stucco", wall=(.62,.585,.51), layer=5, scale=.4, fh=2.9, cw=3.8, x0=.28, x1=.72, y0=.34, y1=.78, dep=.12, nx=2, frame=(.60,.60,.58), lit=.5, ends=.4)
# --- 아파트 (3) 주상복합 (10) ---
S("apt_white", wall=(.70,.69,.66), layer=5, scale=.18, fh=2.85, cw=4.2, x0=.04, x1=.96, y0=.18, y1=.93, dep=.30, glass=(.04,.05,.055), nx=4, ny=1, fw=.05, frame=(.52,.52,.51), pat=3, acc=(.55,.545,.53), lit=.55, ends=.2, top=1.2)
S("apt_beige", wall=(.66,.60,.50), layer=5, scale=.18, fh=2.85, cw=4.0, x0=.05, x1=.95, y0=.20, y1=.92, dep=.26, glass=(.04,.05,.055), nx=4, fw=.05, frame=(.55,.55,.54), pat=3, acc=(.44,.37,.29), lit=.55, ends=.2, top=1.2)
S("apt_grey", wall=(.52,.53,.54), layer=5, scale=.18, fh=2.9, cw=3.8, x0=.05, x1=.95, y0=.14, y1=.94, dep=.14, glass=(.035,.046,.055), mirror=.3, nx=3, fw=.05, frame=(.20,.20,.21), pat=3, acc=(.24,.25,.27), lit=.55, ends=.4, top=1.2)
S("mixed_blue", wall=(.42,.43,.44), rough=.4, fh=3.1, cw=1.8, x0=.03, x1=.97, y0=.04, y1=.97, dep=.05, glass=(.022,.040,.055), mirror=.5, pat=1, s0=.0, s1=.26, acc=(.10,.13,.155), lit=.5, top=2.5, crown=2)
S("mixed_bronze", wall=(.34,.29,.245), rough=.45, fh=3.1, cw=3.2, x0=.08, x1=.92, y0=.08, y1=.95, dep=.10, glass=(.03,.034,.036), mirror=.4, nx=2, pat=1, s0=0, s1=.22, acc=(.14,.12,.10), lit=.5, top=2.5)
# --- 유리 사옥 (4) ---
S("curtain_blue", wall=(.30,.32,.33), rough=.35, metal=.7, fh=4.0, gf=4.8, cw=1.5, x0=.025, x1=.975, y0=0, y1=1, dep=.07, glass=(.020,.046,.065), mirror=.6, pat=1, s0=.76, s1=.99, acc=(.030,.060,.080), office=1, gtype=2, lit=.5, top=2.2, crown=1)
S("curtain_green", wall=(.24,.26,.255), rough=.35, metal=.6, fh=4.0, gf=4.8, cw=1.6, x0=.025, x1=.975, y0=0, y1=1, dep=.07, glass=(.020,.050,.046), mirror=.55, pat=1, s0=.74, s1=.99, acc=(.045,.080,.075), office=1, gtype=2, lit=.5, top=2.2, crown=1)
S("curtain_dark", wall=(.06,.062,.066), rough=.35, metal=.7, fh=4.0, gf=4.8, cw=1.5, x0=.03, x1=.97, y0=0, y1=1, dep=.12, glass=(.020,.024,.028), mirror=.5, pat=1, s0=.78, s1=.99, acc=(.022,.024,.027), office=1, gtype=2, lit=.5, top=2.2, crown=1)
S("curtain_fin", wall=(.62,.62,.61), rough=.35, metal=.5, fh=4.0, gf=5.0, cw=1.35, x0=.09, x1=.99, y0=0, y1=1, dep=.34, glass=(.026,.042,.050), mirror=.5, pat=1, s0=.80, s1=.99, acc=(.16,.17,.175), office=1, gtype=2, lit=.5, top=3.0, crown=2)
S("curtain_grid", wall=(.40,.40,.39), rough=.45, metal=.3, fh=4.0, gf=4.8, cw=3.0, x0=.06, x1=.94, y0=.10, y1=.95, dep=.22, glass=(.024,.038,.045), mirror=.5, nx=2, fw=.045, frame=(.13,.13,.135), office=1, gtype=2, lit=.5, top=2.5)
# --- 돌·콘크리트 사옥 (5) ---
S("stone_beige", wall=(.55,.475,.375), layer=9, scale=1.15, rough=.42, fh=3.8, gf=4.6, cw=2.7, x0=.16, x1=.84, y0=.24, y1=.84, dep=.24, nx=2, jx=1.35, jy=.95, mirror=.35, office=1, gtype=3, lit=.45, ends=.9, top=2.4, crown=2)
S("stone_grey", wall=(.42,.415,.40), layer=9, scale=1.15, rough=.45, fh=3.8, gf=4.6, cw=2.4, x0=.14, x1=.86, y0=.22, y1=.84, dep=.22, nx=1, jx=1.2, jy=.95, mirror=.35, office=1, gtype=3, lit=.45, ends=.8, top=2.4)
S("stone_white", wall=(.68,.665,.63), layer=9, scale=1.15, rough=.45, fh=3.7, gf=4.4, cw=3.0, x0=.12, x1=.88, y0=.26, y1=.84, dep=.26, nx=2, jx=1.5, jy=.92, mirror=.3, office=1, gtype=1, lit=.45, ends=.8, top=2.2)
S("ribbon_beige", wall=(.58,.52,.42), layer=5, scale=.25, rough=.6, fh=3.7, gf=4.2, cw=1.5, x0=0, x1=1, y0=.38, y1=.88, dep=.20, nx=1, fw=.06, mirror=.35, office=1, gtype=1, lit=.45, ends=1.0, jx=1.5, top=2.0)
S("ribbon_white", wall=(.72,.72,.70), layer=5, scale=.15, rough=.4, fh=3.8, gf=4.4, cw=1.5, x0=0, x1=1, y0=.40, y1=.94, dep=.12, glass=(.020,.040,.055), mirror=.5, nx=1, fw=.05, office=1, gtype=2, lit=.45, ends=.6, jx=1.5, top=2.0, metal=.2)
S("pier_brown", wall=(.25,.175,.13), layer=8, scale=.4, rough=.4, fh=3.7, gf=4.4, cw=1.9, x0=.26, x1=.92, y0=.0, y1=1, dep=.30, pat=1, s0=0, s1=.32, acc=(.12,.085,.065), mirror=.35, office=1, gtype=3, lit=.45, ends=.8, top=2.4)
S("conc_old", wall=(.40,.385,.355), layer=10, scale=.25, rough=.85, fh=3.6, gf=4.0, cw=3.2, x0=.10, x1=.90, y0=.32, y1=.82, dep=.28, nx=3, ny=1, frame=(.34,.34,.33), mirror=.25, office=1, gtype=1, lit=.4, ends=.6, top=1.6)
# --- 공장(6) 학교·공공(7) 교회(8) 온실(11) ---
S("plant", wall=(.58,.60,.61), layer=5, rough=.5, metal=.2, fh=5, cw=6, x0=.2, x1=.8, y0=.62, y1=.84, dep=.06, nx=4, lit=.15)
S("school", wall=(.58,.44,.32), layer=6, scale=.55, fh=3.6, cw=4.5, x0=.05, x1=.95, y0=.28, y1=.82, dep=.22, nx=4, ny=2, frame=(.60,.60,.58), lit=.12, ends=.8)
S("public", wall=(.60,.58,.53), layer=9, scale=1.15, rough=.5, fh=3.8, gf=4.2, cw=3.2, x0=.10, x1=.90, y0=.24, y1=.86, dep=.22, nx=2, jx=1.6, jy=.95, office=1, gtype=2, lit=.25, ends=.8, top=1.6)
S("church", wall=(.42,.22,.155), layer=6, scale=.55, fh=6.5, cw=3.4, x0=.34, x1=.66, y0=.16, y1=.84, dep=.30, nx=2, ny=4, lit=.35, ends=.6)
S("green", wall=(.70,.75,.75), rough=.3, fh=3, cw=1.2, x0=.5, x1=.5, dep=0)
# --- 랜드마크 유리 ---
S("gold63", wall=(.26,.165,.065), rough=.3, metal=.8, fh=3.9, cw=1.55, x0=.03, x1=.97, y0=0, y1=1, dep=.04, glass=(.20,.110,.032), mirror=.9, pat=1, s0=.78, s1=.99, acc=(.16,.09,.03), office=1, lit=.4)
S("parc1", wall=(.075,.08,.085), rough=.35, metal=.6, fh=4.1, cw=1.5, x0=.03, x1=.97, y0=0, y1=1, dep=.06, glass=(.030,.036,.042), mirror=.55, pat=1, s0=.8, s1=.99, acc=(.03,.034,.038), office=1, lit=.45)
S("lotte", wall=(.50,.53,.55), rough=.3, metal=.7, fh=4.2, cw=1.9, x0=.025, x1=.975, y0=0, y1=1, dep=.05, glass=(.075,.105,.125), mirror=.75, pat=1, s0=.82, s1=.99, acc=(.12,.15,.165), office=1, lit=.45)
# --- 광화문~종각: 사진을 보고 맞춘 건물 ---
S("kyobo", wall=(.225,.150,.105), layer=8, scale=.5, rough=.38, fh=3.92, gf=9.5, cw=1.55, x0=0, x1=1, y0=.40, y1=1, dep=.30, glass=(.020,.028,.034), mirror=.5, nx=1, fw=.05, frame=(.05,.04,.035), office=1, gtype=3, lit=.42, ends=3.2, jx=1.55, jy=.40, top=5.5, col=7.6)
S("kyobo_end", wall=(.075,.055,.045), layer=8, scale=.5, rough=.38, fh=3.92, gf=9.5, cw=1.5, x0=.03, x1=.97, y0=0, y1=1, dep=.10, glass=(.020,.038,.052), mirror=.65, pat=1, s0=0, s1=.24, acc=(.030,.050,.062), office=1, gtype=2, lit=.42, ends=2.6, top=5.5, frame=(.05,.045,.04))
S("kt_west", wall=(.62,.545,.455), layer=10, scale=.22, rough=.7, fh=3.75, gf=6.5, cw=3.6, x0=.03, x1=.97, y0=.42, y1=.90, dep=.75, glass=(.025,.030,.034), nx=2, fw=.06, office=1, gtype=2, lit=.42, ends=9.5, jx=1.8, jy=1.87, top=4.5)
S("kt_east", wall=(.74,.75,.75), rough=.3, metal=.3, fh=4.2, gf=9, cw=1.35, x0=.05, x1=.97, y0=0, y1=1, dep=.22, glass=(.045,.066,.075), mirror=.55, pat=1, s0=.72, s1=.99, acc=(.40,.43,.44), office=1, gtype=2, lit=.55, top=5, crown=2)
S("museum", wall=(.66,.69,.70), rough=.3, metal=.3, fh=4.0, gf=4.5, cw=2.0, x0=.03, x1=.97, y0=.03, y1=.97, dep=.12, glass=(.045,.085,.095), mirror=.5, nx=1, office=1, gtype=2, lit=.6, ends=.4, top=1.5)
S("four", wall=(.56,.50,.415), layer=9, scale=1.15, rough=.4, fh=3.7, gf=8, cw=3.7, x0=.13, x1=.87, y0=.06, y1=.92, dep=.24, glass=(.026,.036,.042), mirror=.45, nx=2, frame=(.10,.09,.08), jx=1.2, jy=.92, gtype=2, lit=.55, ends=1.6, top=5, crown=2)
S("hyundai_fire", wall=(.215,.222,.222), layer=9, scale=1.15, rough=.35, fh=3.7, gf=6, cw=1.9, x0=.10, x1=.90, y0=.16, y1=.90, dep=.20, glass=(.022,.034,.042), mirror=.5, jx=.95, jy=.92, office=1, gtype=2, lit=.42, ends=1.2, top=3)
S("dongwha", wall=(.10,.13,.145), rough=.3, metal=.5, fh=3.85, gf=5, cw=1.45, x0=.03, x1=.97, y0=0, y1=1, dep=.06, glass=(.018,.060,.080), mirror=.65, pat=1, s0=.70, s1=.99, acc=(.020,.052,.066), office=1, gtype=2, lit=.42, top=4, crown=1)
S("ilmin", wall=(.47,.385,.265), layer=8, scale=.55, rough=.5, fh=4.0, gf=4.4, cw=4.6, x0=.23, x1=.77, y0=.26, y1=.80, dep=.24, glass=(.03,.034,.036), nx=2, ny=2, fw=.075, frame=(.055,.05,.045), office=1, lit=.3, ends=1.4, top=2.4, col=9.2)
S("donga", wall=(.62,.65,.65), rough=.3, metal=.55, fh=3.95, gf=8, cw=1.7, x0=0, x1=1, y0=.17, y1=1, dep=.55, glass=(.030,.055,.055), mirror=.5, nx=1, fw=.04, frame=(.45,.47,.47), office=1, gtype=2, lit=.5, top=4)
S("post", wall=(.62,.64,.65), layer=5, scale=.12, rough=.3, metal=.2, fh=4.15, gf=7.5, cw=1.45, x0=0, x1=1, y0=.42, y1=1, dep=.10, glass=(.022,.070,.125), mirror=.5, nx=1, fw=.05, frame=(.32,.33,.34), office=1, gtype=2, lit=.42, ends=1.8, jx=1.45, top=5.5, col=8.7)
S("sk", wall=(.040,.038,.036), rough=.32, metal=.75, fh=4.25, gf=10, cw=1.5, x0=.10, x1=.90, y0=0, y1=1, dep=.24, glass=(.020,.021,.022), mirror=.5, pat=1, s0=.78, s1=.99, acc=(.026,.025,.024), office=1, gtype=2, lit=.45, top=8, crown=2)
S("youngpoong", wall=(.47,.385,.32), layer=9, scale=1.15, rough=.35, fh=3.75, gf=6, cw=3.1, x0=.10, x1=.90, y0=.30, y1=.88, dep=.20, glass=(.022,.030,.036), mirror=.4, nx=2, jx=1.55, jy=.75, office=1, gtype=3, lit=.42, ends=1.8, top=4, col=9.3)
S("sc", wall=(.60,.585,.545), layer=9, scale=1.15, rough=.45, fh=4.0, gf=12, cw=1.65, x0=.20, x1=.88, y0=0, y1=1, dep=.42, glass=(.022,.030,.036), mirror=.4, pat=1, s0=0, s1=.30, acc=(.26,.25,.235), office=1, gtype=3, lit=.42, ends=2.4, top=6)
S("dtower", wall=(.085,.068,.056), rough=.38, metal=.55, fh=3.9, gf=5.5, cw=1.95, x0=.16, x1=.84, y0=.24, y1=.78, dep=.42, glass=(.026,.026,.026), mirror=.45, pat=5, acc=(.47,.325,.225), office=1, gtype=1, lit=.5, ends=.6, top=2.2)
S("lemeil", wall=(.54,.52,.485), layer=9, scale=1.15, rough=.42, fh=3.75, gf=8, cw=3.3, x0=.09, x1=.91, y0=.16, y1=.90, dep=.20, glass=(.022,.036,.046), mirror=.5, nx=2, jx=1.1, jy=.94, gtype=1, lit=.5, ends=1.2, top=3.5, crown=2)
S("tower8", wall=(.70,.70,.69), rough=.3, metal=.35, fh=4.15, gf=10, cw=1.5, x0=.12, x1=.98, y0=0, y1=1, dep=.45, glass=(.024,.038,.046), mirror=.55, pat=1, s0=.80, s1=.99, acc=(.12,.13,.14), office=1, gtype=2, lit=.5, top=6, crown=2)
S("centro", wall=(.36,.26,.17), rough=.32, metal=.7, fh=4.2, gf=9, cw=1.5, x0=.07, x1=.98, y0=0, y1=1, dep=.36, glass=(.028,.040,.046), mirror=.6, pat=1, s0=.80, s1=.99, acc=(.10,.095,.085), office=1, gtype=2, lit=.55, top=5, crown=2)
S("sfc", wall=(.40,.325,.265), layer=9, scale=1.15, rough=.38, fh=3.95, gf=9, cw=3.0, x0=.18, x1=.82, y0=.10, y1=.90, dep=.26, glass=(.022,.026,.030), mirror=.45, nx=2, jx=1.0, jy=.98, office=1, gtype=3, lit=.42, ends=2.0, top=7, crown=0, col=9)
S("koreana", wall=(.70,.70,.69), layer=5, scale=.12, rough=.45, fh=3.4, gf=6, cw=3.3, x0=.20, x1=.80, y0=.26, y1=.82, dep=.14, nx=2, jx=1.1, jy=3.4, gtype=2, lit=.5, ends=9.5, top=6)
S("premier", wall=(.60,.59,.56), layer=9, scale=1.15, rough=.45, fh=3.7, gf=6, cw=2.1, x0=.34, x1=.98, y0=0, y1=1, dep=.55, glass=(.022,.026,.030), mirror=.4, pat=1, s0=0, s1=.26, acc=(.10,.10,.10), office=1, gtype=3, lit=.42, ends=2.0, top=6)
S("samil", wall=(.030,.028,.026), rough=.38, metal=.7, fh=3.55, gf=5.5, cw=1.55, x0=.07, x1=.93, y0=0, y1=1, dep=.20, glass=(.030,.026,.021), mirror=.55, pat=1, s0=0, s1=.27, acc=(.022,.021,.020), office=1, gtype=2, lit=.42, top=5, crown=2)
S("ktwin", wall=(.46,.48,.49), rough=.3, metal=.5, fh=4.0, gf=6, cw=1.4, x0=.04, x1=.96, y0=0, y1=1, dep=.16, glass=(.030,.056,.066), mirror=.65, pat=1, s0=.78, s1=.99, acc=(.08,.11,.12), office=1, gtype=2, lit=.5, top=3)
S("twintree", wall=(.050,.053,.057), rough=.22, metal=.4, fh=3.7, gf=5, cw=1.25, x0=.02, x1=.98, y0=.06, y1=1, dep=.05, glass=(.018,.024,.030), mirror=.7, pat=1, s0=.82, s1=.99, acc=(.022,.027,.032), office=1, gtype=2, lit=.42, top=2)
S("jtower", wall=(.40,.435,.44), rough=.3, metal=.6, fh=4.1, gf=9, cw=1.6, x0=.03, x1=.97, y0=0, y1=1, dep=.08, glass=(.022,.055,.055), mirror=.6, pat=1, s0=.76, s1=.99, acc=(.07,.105,.105), office=1, gtype=2, lit=.5, top=4, crown=1)
S("sejong", wall=(.60,.585,.55), layer=9, scale=1.15, rough=.6, fh=6.0, gf=0, cw=3.2, x0=.30, x1=.70, y0=.10, y1=.90, dep=.5, glass=(.025,.028,.03), nx=2, jx=1.6, jy=1.0, office=1, lit=.35, ends=2, top=2)
S("ymca", wall=(.40,.20,.13), layer=6, scale=.55, fh=3.7, gf=4.2, cw=3.0, x0=.18, x1=.82, y0=.28, y1=.84, dep=.22, nx=2, ny=2, frame=(.56,.56,.54), office=1, gtype=1, lit=.4, ends=1.0, top=1.6)
S("citi", wall=(.33,.30,.27), layer=9, scale=1.15, rough=.32, fh=4.0, gf=8, cw=1.55, x0=.05, x1=.95, y0=0, y1=1, dep=.12, glass=(.024,.034,.040), mirror=.55, pat=1, s0=0, s1=.34, acc=(.22,.20,.18), office=1, gtype=2, lit=.42, ends=2.0, top=5)
S("jt_base", wall=(.42,.46,.46), rough=.3, metal=.6, fh=4.1, gf=9, cw=1.5, x0=.03, x1=.97, y0=0, y1=1, dep=.10, glass=(.030,.078,.080), mirror=.6, pat=1, s0=.76, s1=.99, acc=(.075,.125,.125), office=1, gtype=2, lit=.5, top=2, crown=1)
S("jt_shaft", wall=(.50,.52,.53), rough=.34, metal=.7, fh=4.1, gf=0, cw=2.4, x0=.36, x1=.64, y0=.12, y1=.9, dep=.12, glass=(.03,.05,.055), mirror=.5, office=1, lit=.3, jx=1.2, jy=1.36, top=.5)
S("jt_ring", wall=(.56,.58,.59), rough=.34, metal=.6, fh=3.5, gf=0, cw=3.5, x0=.12, x1=.88, y0=.12, y1=.88, dep=.6, glass=(.035,.055,.06), mirror=.45, nx=2, ny=2, fw=.28, frame=(.50,.52,.53), lit=.5, top=.2)
S("gran", wall=(.66,.67,.67), rough=.32, metal=.4, fh=4.1, gf=9.5, cw=1.5, x0=.13, x1=.99, y0=0, y1=1, dep=.40, glass=(.024,.040,.050), mirror=.55, pat=1, s0=.80, s1=.99, acc=(.11,.125,.135), office=1, gtype=2, lit=.55, top=5, crown=2)
S("g1", wall=(.44,.37,.30), rough=.35, metal=.55, fh=4.1, gf=9.5, cw=1.5, x0=.10, x1=.99, y0=0, y1=1, dep=.34, glass=(.026,.042,.050), mirror=.6, pat=1, s0=.80, s1=.99, acc=(.10,.11,.115), office=1, gtype=2, lit=.55, top=5, crown=2)
# --- 담장 ---
S("fence_brick", wall=(.205,.085,.052), layer=6, scale=.55, x0=.5, x1=.5, dep=0, top=0)
S("fence_block", wall=(.43,.42,.395), layer=10, scale=.4, x0=.5, x1=.5, dep=0, top=0, jx=2.0, jy=.62)
S("fence_plain", wall=(.50,.48,.44), layer=5, scale=.35, x0=.5, x1=.5, dep=0, top=0)
S("fence_noise", wall=(.40,.47,.46), layer=5, scale=.1, rough=.45, metal=.35, x0=.5, x1=.5, dep=0, top=0, jx=4.0, jy=.5)
# --- 색이 있는 상가와 사옥: 종로3가, 종각, 을지로 사진에서 고른 외장 ---
S("shop_teal", wall=(.52,.55,.55), layer=5, rough=.32, metal=.55, fh=3.5, gf=3.7, cw=1.35, x0=.035, x1=.965, y0=.02, y1=.98, dep=.05, glass=(.018,.120,.112), mirror=.62, pat=1, s0=.78, s1=.98, acc=(.055,.150,.144), gtype=1, lit=.5, ends=.35, crown=1)
S("shop_orange", wall=(.52,.205,.090), layer=5, scale=.2, rough=.42, metal=.15, fh=3.4, gf=3.5, cw=2.9, x0=.14, x1=.86, y0=.32, y1=.82, dep=.10, nx=2, fw=.05, frame=(.60,.60,.59), jx=1.2, jy=.85, gtype=1, lit=.5, ends=.8)
S("shop_blue", wall=(.080,.148,.262), layer=5, scale=.2, rough=.38, metal=.35, fh=3.4, gf=3.5, cw=2.2, x0=0, x1=1, y0=.36, y1=.86, dep=.10, nx=2, fw=.05, frame=(.62,.62,.61), jx=1.1, jy=.62, gtype=1, lit=.5, ends=.6)
S("shop_ivory", wall=(.80,.70,.52), layer=8, scale=.5, rough=.35, fh=3.4, gf=3.4, cw=3.4, x0=.07, x1=.93, y0=.32, y1=.86, dep=.12, nx=4, ny=2, fw=.055, frame=(.16,.085,.045), gtype=1, lit=.5, ends=.35)
S("shop_brick_deep", wall=(.265,.092,.064), layer=6, scale=.55, fh=3.3, gf=3.4, cw=2.6, x0=.18, x1=.82, y0=.26, y1=.80, dep=.18, nx=2, ny=2, fw=.06, frame=(.70,.70,.68), gtype=1, lit=.45, ends=.5)
S("shop_black", wall=(.030,.031,.035), layer=5, scale=.2, rough=.34, metal=.45, fh=3.5, gf=3.7, cw=2.6, x0=.05, x1=.95, y0=.08, y1=.94, dep=.16, nx=2, fw=.06, frame=(.42,.25,.075), jx=1.3, jy=1.75, gtype=1, lit=.6, ends=.5)
S("shop_green", wall=(.088,.192,.136), layer=8, scale=.5, rough=.34, fh=3.4, gf=3.4, cw=3.0, x0=.10, x1=.90, y0=.32, y1=.84, dep=.12, nx=3, ny=1, fw=.055, frame=(.62,.62,.60), gtype=1, lit=.5, ends=.4)
S("shop_white_red", wall=(.86,.86,.84), layer=5, scale=.15, rough=.36, metal=.1, fh=3.4, gf=3.5, cw=2.4, x0=0, x1=1, y0=.36, y1=.90, dep=.10, nx=2, fw=.05, frame=(.08,.08,.085), pat=3, acc=(.56,.035,.040), jx=1.2, gtype=1, lit=.55, ends=.5, crown=1)
S("shop_white_yellow", wall=(.84,.80,.70), layer=5, scale=.18, rough=.5, fh=3.4, gf=3.4, cw=3.1, x0=.05, x1=.95, y0=.34, y1=.86, dep=.12, nx=3, ny=2, fw=.055, frame=(.55,.55,.54), pat=3, acc=(.74,.420,.045), gtype=1, lit=.5, ends=.4)
S("shop_pink_stone", wall=(.60,.350,.275), layer=9, scale=1.15, rough=.42, fh=3.5, gf=3.6, cw=3.3, x0=.10, x1=.90, y0=.28, y1=.86, dep=.16, nx=3, ny=1, fw=.05, frame=(.10,.075,.06), jx=.9, jy=.6, gtype=1, lit=.5, ends=.5)
S("shop_steel_grid", wall=(.62,.63,.64), layer=5, rough=.35, metal=.55, fh=3.5, gf=3.7, cw=2.8, x0=.02, x1=.98, y0=.04, y1=.97, dep=.09, glass=(.020,.040,.058), mirror=.55, nx=3, ny=3, fw=.075, frame=(.66,.67,.68), gtype=1, lit=.55, ends=.3)
S("shop_sky_tile", wall=(.32,.46,.55), layer=8, scale=.5, rough=.36, fh=3.3, gf=3.4, cw=3.2, x0=.08, x1=.92, y0=.34, y1=.84, dep=.10, nx=3, ny=2, fw=.055, frame=(.66,.66,.64), gtype=1, lit=.5, ends=.35)
S("shop_mint_tile", wall=(.400,.600,.470), layer=8, scale=.5, rough=.36, fh=3.3, gf=3.4, cw=3.4, x0=.07, x1=.93, y0=.34, y1=.84, dep=.10, nx=4, ny=1, fw=.055, frame=(.58,.58,.56), gtype=1, lit=.5, ends=.35)
S("shop_copper", wall=(.38,.198,.108), layer=5, scale=.2, rough=.36, metal=.6, fh=3.5, gf=3.7, cw=2.0, x0=.10, x1=.90, y0=.10, y1=.94, dep=.20, nx=1, fw=.05, frame=(.05,.045,.04), jx=.5, gtype=1, lit=.55, ends=.7)
S("curtain_teal", wall=(.42,.45,.45), rough=.32, metal=.7, fh=4.0, gf=4.8, cw=1.5, x0=.025, x1=.975, y0=0, y1=1, dep=.07, glass=(.016,.115,.105), mirror=.6, pat=1, s0=.74, s1=.99, acc=(.050,.132,.126), office=1, gtype=2, lit=.5, top=2.2, crown=1)
S("curtain_deepblue", wall=(.34,.38,.42), rough=.32, metal=.7, fh=4.0, gf=4.8, cw=1.5, x0=.025, x1=.975, y0=0, y1=1, dep=.07, glass=(.012,.050,.135), mirror=.62, pat=1, s0=.76, s1=.99, acc=(.020,.075,.190), office=1, gtype=2, lit=.5, top=2.2, crown=1)
S("stone_red", wall=(.300,.128,.094), layer=9, scale=1.15, rough=.40, fh=3.8, gf=4.6, cw=2.4, x0=.16, x1=.84, y0=.24, y1=.86, dep=.24, nx=2, jx=1.2, jy=.95, mirror=.35, office=1, gtype=1, lit=.45, ends=.9, top=2.4)
S("ribbon_green", wall=(.74,.74,.71), layer=5, scale=.15, rough=.42, fh=3.7, gf=4.2, cw=1.6, x0=0, x1=1, y0=.38, y1=.92, dep=.12, glass=(.018,.095,.080), mirror=.5, nx=1, fw=.05, office=1, gtype=1, lit=.45, ends=.7, jx=1.6, top=2.0)
# --- 아파트 단지 (3, 10): 지은 때마다 다른 옷. two = 단지의 색, mot = 칠하는 자리의 합 ---
TOP, LINE, CORE, BASE_, FIVE, MOSAIC, STRIPE, CROWN_, WAVE, FULL, HALL = (1 << i for i in range(11))   # 꼭대기 두 층, 집 사이 세로띠, 가운데 덩어리, 아래 돌 기단, 다섯 층마다 가로줄, 흩은 판, 측벽: 세로 두 줄, 머리, 물결, 전체, 복도식 뒷면
ROOF = lambda k: k*2048   # 옥상: 0 평지붕과 옥탑, 1 박공 장식, 2 테를 두른 옥탑, 3 얇은 차양
APT_OLD, APT_MID, APT_NEW, APT_TALL = [], [], [], []
def Apt(group, name, wall, acc, two, mot, **k):
    S(name, **{**dict(wall=wall, acc=acc, two=two, mot=mot, layer=5, scale=.18, fh=2.85, cw=4.1, x0=.045, x1=.955, y0=.37, y1=.90, dep=.30, glass=(.030,.038,.044), nx=4, fw=.055, frame=(.56,.56,.55), pat=3, lit=.55, ends=.2, top=1.2), **k}); [g.append(name) for g in group]
al = dict(frame=(.10,.10,.105), fw=.06)   # 짙은 창틀
Apt([APT_OLD], "old_cream", (.74,.67,.53), (.62,.55,.42), (.300,.150,.085), HALL|STRIPE|FIVE, cw=4.0)
Apt([APT_OLD], "old_blue", (.76,.76,.74), (.60,.62,.63), (.090,.215,.420), HALL|TOP|CROWN_, cw=4.2)
Apt([APT_OLD], "old_pink", (.72,.585,.50), (.60,.46,.38), (.400,.125,.090), LINE|STRIPE, cw=3.9)
Apt([APT_OLD], "old_green", (.75,.75,.70), (.58,.60,.54), (.075,.260,.160), HALL|TOP|STRIPE, cw=4.1)
Apt([APT_OLD], "old_sky", (.64,.66,.66), (.52,.55,.56), (.210,.430,.560), WAVE|FIVE, cw=4.3)
Apt([APT_OLD], "old_ochre", (.77,.69,.48), (.64,.55,.36), (.560,.290,.060), CORE|CROWN_, cw=4.0)
Apt([APT_OLD], "old_white", (.76,.755,.73), (.61,.60,.57), (.360,.350,.335), HALL|STRIPE, cw=4.2)
Apt([APT_MID], "mid_brown", (.72,.655,.545), (.58,.51,.41), (.205,.105,.062), LINE|BASE_|STRIPE|ROOF(1), cw=4.1)
Apt([APT_MID], "mid_orange", (.77,.75,.70), (.62,.59,.53), (.600,.225,.070), TOP|CROWN_|ROOF(1), cw=4.0)
Apt([APT_MID], "mid_teal", (.75,.74,.68), (.59,.59,.54), (.070,.290,.290), LINE|WAVE|ROOF(1), cw=4.2)
Apt([APT_MID], "mid_navy", (.67,.68,.68), (.53,.545,.555), (.045,.085,.215), CORE|STRIPE|ROOF(2), cw=4.0)
Apt([APT_MID], "mid_pinkgrey", (.70,.64,.60), (.56,.51,.48), (.310,.255,.245), LINE|FIVE|CROWN_|ROOF(1), cw=3.9)
Apt([APT_MID], "mid_olive", (.74,.70,.58), (.59,.555,.44), (.235,.270,.105), TOP|STRIPE|BASE_|ROOF(2), cw=4.1)
Apt([APT_NEW], "new_char", (.68,.68,.665), (.50,.50,.49), (.062,.066,.074), LINE|BASE_|CROWN_|ROOF(2), cw=3.9, y0=.24, y1=.92, dep=.16, nx=2, mirror=.35, **al)
Apt([APT_NEW], "new_brown", (.71,.665,.585), (.53,.49,.42), (.118,.074,.050), CORE|LINE|BASE_|STRIPE|ROOF(2), cw=4.0, y0=.22, y1=.92, dep=.18, nx=3, mirror=.35, **al)
Apt([APT_NEW], "new_copper", (.60,.60,.59), (.44,.44,.43), (.360,.165,.070), MOSAIC|BASE_|WAVE|ROOF(2), cw=3.7, y0=.22, y1=.93, dep=.16, nx=2, mirror=.35, **al)
Apt([APT_NEW], "new_white", (.80,.80,.785), (.56,.565,.57), (.215,.225,.240), MOSAIC|BASE_|FULL|ROOF(3), cw=3.8, y0=.18, y1=.93, dep=.14, nx=2, mirror=.4, **al)
Apt([APT_TALL], "tall_glass", (.44,.465,.49), (.30,.325,.35), (.74,.74,.73), LINE|BASE_|STRIPE|ROOF(3), fh=2.95, cw=3.4, rough=.45, metal=.35, y0=.10, y1=.95, dep=.10, glass=(.020,.034,.046), nx=2, mirror=.55, **al)
Apt([APT_TALL], "tall_dark", (.150,.155,.165), (.095,.10,.108), (.66,.655,.63), LINE|TOP|STRIPE|ROOF(3), fh=2.95, cw=3.6, y0=.14, y1=.94, dep=.12, glass=(.022,.032,.040), nx=2, mirror=.5, **al)
Apt([APT_TALL], "tall_white", (.79,.79,.775), (.55,.555,.56), (.085,.090,.100), MOSAIC|LINE|BASE_|CROWN_|ROOF(2), fh=2.95, cw=3.6, y0=.15, y1=.94, dep=.12, nx=2, mirror=.45, **al)
Apt([APT_TALL], "tall_bronze", (.58,.53,.45), (.40,.36,.30), (.165,.110,.068), CORE|LINE|BASE_|STRIPE|ROOF(2), fh=2.95, cw=3.5, y0=.14, y1=.94, dep=.12, nx=2, mirror=.45, **al)
# 종류별로 고를 수 있는 양식
KINDS = {0: ["shop_tile_white","shop_teal","shop_ivory","shop_brick","shop_orange","shop_white_red","shop_granite","shop_brick_deep","shop_steel_grid","shop_black","shop_sky_tile","shop_ribbon","shop_white_yellow","shop_tile_brown","shop_pink_stone","shop_blue","shop_glass","shop_copper","shop_mint_tile","shop_metal","shop_green","shop_ivory","shop_conc_dark"], 1: ["villa_red","villa_granite","villa_yellow","villa_granite","villa_dark"], 2: ["house_red","house_stucco","villa_yellow","house_stucco"],
    3: ["apt_white","apt_beige","apt_grey","apt_white"], 4: ["curtain_blue","curtain_teal","curtain_dark","curtain_fin","curtain_deepblue","curtain_green","curtain_grid"], 5: ["stone_beige","stone_red","stone_white","ribbon_green","stone_grey","ribbon_white","pier_brown","ribbon_beige","conc_old"],
    6: ["plant"], 7: ["school","public","public"], 8: ["church"], 9: ["blank"], 10: ["mixed_blue","mixed_bronze"], 11: ["green"], 12: ["blank"], 13: ["blank"]}
# 이름난 건물: (x, z, 양식, 높이 또는 None, [(간판 글자, 글자 높이 m, 색, 글꼴, 놓는 곳)])  놓는 곳: t 꼭대기, g 1층 위
WH, NV, GR, RD, BK, GD = (245,245,242), (20,48,120), (0,110,70), (196,24,32), (24,24,26), (214,170,90)
HERO = [
 (4724,-5049,"kyobo",92,[("교보생명",3.0,WH,0,"t"),("교보문고",1.5,WH,0,"g")]), (4715,-5179,"kt_west",62,[("kt",3.6,BK,0,"t"),("KT",1.4,WH,0,"g")]), (4802,-5162,"kt_east",110,[("kt",3.4,RD,0,"t")]),
 (4713,-5380,"museum",34,[("대한민국역사박물관",1.1,WH,0,"g")]), (4494,-5014,"four",101,[("FOUR SEASONS HOTEL",1.5,GD,3,"t")]), (4564,-5045,"hyundai_fire",68,[("현대해상",2.4,(240,120,20),0,"t")]),
 (4563,-4892,"dongwha",85,[("동화면세점",2.4,WH,0,"g")]), (4692,-4922,"ilmin",23,[("일민미술관",.8,WH,3,"g")]), (4723,-4887,"donga",94,[("동아일보",2.6,WH,3,"t"),("CHANNEL A",1.4,WH,0,"g")]),
 (4724,-4919,"post",51,[("광화문우체국",2.6,RD,0,"t")]), (4932,-4915,"sk",160,[("SK",4.0,RD,0,"t")]), (5097,-4904,"youngpoong",88,[("영풍문고",2.6,WH,0,"t"),("영풍문고",1.6,WH,0,"g")]),
 (5108,-5048,"sc",99,[("SC제일은행",3.0,(10,120,80),0,"t"),("SC제일은행",1.4,WH,0,"g")]), (4809,-5046,"dtower",105,[("D TOWER",1.6,WH,0,"g")]), (4893,-5035,"lemeil",87,[("르메이에르",1.6,WH,0,"g")]),
 (4947,-5011,"tower8",105,[("TOWER 8",1.6,WH,0,"g")]), (5209,-5127,"centro",120,[("CENTROPOLIS",1.4,WH,0,"g")]), (5270,-5090,"centro",120,[]), (4753,-4764,"sfc",124,[("SEOUL FINANCE CENTER",1.3,GD,3,"g")]),
 (4607,-4744,"koreana",84,[("조선일보",4.2,NV,3,"t"),("KOREANA HOTEL",1.4,NV,0,"g")]), (5533,-4787,"samil",111,[("삼일빌딩",1.2,WH,0,"g")]), (4816,-5463,"ktwin",64,[]), (4868,-5469,"ktwin",64,[]),
 (4949,-5549,"twintree",61,[]), (4883,-5545,"twintree",64,[]), (4516,-5224,"sejong",None,[]), (4524,-5156,"sejong",None,[]), (4563,-5143,"sejong",None,[]),
 (5373,-5005,"ymca",26,[("서울YMCA",1.5,WH,0,"t")]), (4920,-4784,"citi",106,[("citibank",2.4,WH,0,"t")]), (4970,-4780,"citi",102,[("예금보험공사",2.0,WH,0,"t")]), (4900,-5171,"curtain_fin",104,[("SIGNATURE TOWER",1.2,WH,0,"g")]),
 (4801,-4919,"stone_beige",70,[("한국무역보험공사",1.9,WH,0,"t")]), (5047,-4778,"stone_white",70,[("HiKR GROUND",1.4,WH,0,"g")]), (5022,-4867,"curtain_blue",82,[]), (5102,-4757,"curtain_green",68,[]), (4945,-5320,"pier_brown",50,[("코리안리",1.8,WH,0,"t")]),
 (4948,-5422,"stone_grey",69,[("연합뉴스",2.2,WH,0,"t")]), (5005,-5445,"curtain_dark",70,[]), (4812,-5375,"ribbon_beige",57,[("이마빌딩",1.4,WH,0,"g")]), (4815,-5331,"ribbon_white",52,[]), (5000,-5242,"stone_white",67,[("신라스테이",1.6,WH,0,"t")]),
 (5063,-5224,"mixed_bronze",45,[]), (5190,-4756,"stone_beige",52,[("신한은행",2.2,WH,0,"t")]), (5333,-5162,"stone_grey",50,[("태화빌딩",1.2,WH,0,"g")]), (4796,-4884,"ribbon_beige",72,[]), (4743,-4811,"premier",65,[]),
 (5030,-4919,"curtain_grid",80,[("서울글로벌센터",1.4,WH,0,"t")]), (5350,-4815,"mixed_blue",65,[]), (5215,-5438,"stone_white",45,[("NINE TREE",1.4,WH,0,"t")]), (5551,-5275,"mixed_bronze",91,[("ORAKAI",1.6,WH,0,"t")])]
# 지도 자료에 아직 없는 건물 (꼭짓점 [x,z], 양식, 높이, 뜬 높이, 간판). 터는 둘레 길에서 쟀고, G1서울의 층수와 높이(25층 104 m, 12층)는 준공 보도와 서울시 자료를 따랐다
def R4(x, z, w, d, a=0.0):
    import math; c, s_ = math.cos(a), math.sin(a); return [[round(x+u*c-v*s_, 2), round(z+u*s_+v*c, 2)] for u, v in ((-w/2, -d/2), (w/2, -d/2), (w/2, d/2), (-w/2, d/2))]
EXTRA = [(R4(5042, -5014, 78, 37), "gran", 106, 0, [("GRAN SEOUL", 1.5, WH, 0, "g")]), (R4(5024, -5086, 72, 37), "gran", 106, 0, []), (R4(5033, -5050, 40, 36), "gran", 92, 14, []),
 (R4(5449, -5043, 66, 58), "g1", 104, 0, [("G1 SEOUL", 1.5, WH, 0, "g")]), (R4(5539, -5044, 38, 42), "g1", 52, 0, [])]
# 앞쪽 글자색 차례는 게임 안의 배색표(city.rs)가 쓴다
INK = [(250,250,246), (22,22,24), (196,24,32), (20,56,130), (10,104,66), (240,196,40), (236,110,30), (70,44,30), (226,206,164), (120,60,150), (90,200,220), (60,66,74)]
# 자료에는 건물로 적혀 있지만 실제로는 건물이 아닌 것: 세종대왕상 받침, 광장 시설 (동상은 landmarks.rs가 세운다)
REMOVE = [(4630,-5263), (4636,-5307), (4635,-5347)]
# 직접 만든 랜드마크 모형(tools/19_landmarks.py)이 대신 서는 자리 (x, z, 반지름): 지도의 건물 조각이 여럿이라 범위로 지운다
CLEAR = [(4764,-4574,45), (4714,-4532,16), (5563,-2849,14), (12066,1677,38), (11908,1515,70), (11994,1705,25), (6319,1445,30), (6219,1437,25), (6228,1528,25), (15516,1826,104), (15364,1561,12), (15368,1560,12)]
HERO += [(x, z, None, r, []) for x, z, r in CLEAR]
HERO += [(x, z, None, None, []) for x, z in REMOVE]
# 간판에 덧붙이는 업종 말 (상호가 아니라 흔한 업종 이름과 안내 글이다). city.rs의 표와 짝이다
WORDS = ["숯불구이 전문","생맥주 치킨","커피 디저트","24시 영업","점심특선","단체석 완비","국산 생맥주","모임 회식 환영","포장 배달","신메뉴 출시","어학원 영어 중국어 일본어 토익","편입 공무원 자격증","피부과 성형외과 치과 한의원 정형외과 안과 이비인후과 내과 약국 보청기",
 "노래방 노래타운 코인노래","당구장 스크린골프 볼링","PC방 만화카페 보드게임","공인중개사 임대 매매","네일 속눈썹 왁싱","안주 세트 소주 막걸리 하이볼 칵테일 와인","원조 할매 이모네","맛집 참숯 곱창 막창 삼겹살 갈비 족발 보쌈 감자탕 닭갈비 찜닭 쭈꾸미 낙지 조개구이 횟집 초밥 이자카야 라멘 우동 양꼬치 마라탕 훠궈","층 지하 옥상 루프탑 테라스","오늘도 수고했어요 어서오세요","사주 타로 궁합","귀금속 금 은 시계 순금 매입 예물","헬스 필라테스 요가 PT","고시원 원룸텔 호텔 모텔 게스트하우스","인쇄 복사 제본 명함","젊음의거리 관철동 먹자골목","환영 할인 세일 정품 전문점 직영 본점","휴대폰 성지 번호이동 기기변경","↑↓←→①②③④⑤⑥⑦⑧⑨⑩%~!?:/()","火鍋串酒面麵館美味","지하철 타는곳 나가는곳 출구 번 호선 역 방면 갈아타는곳 엘리베이터 화장실"]
