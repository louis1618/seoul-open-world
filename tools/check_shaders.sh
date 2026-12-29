#!/bin/bash
# WGSL에서 되풀이해 저지른 실수를 찾는다: 괄호 없이 && 와 || 를 섞으면 그 재질이 통째로 안 그려진다
cd "$(dirname "$0")/../crates/game/src/shaders" && python3 - <<'P'
import glob, re, sys
bad = 0
def flat(s):
    """같은 괄호 깊이에서 && 와 || 가 함께 나오는지"""
    st = [set()]; out = False
    for t in re.findall(r"&&|\|\||[(){};,\[\]]", s):
        if t in "([{": st.append(set())
        elif t in ")]}": st.pop() if len(st) > 1 else None
        elif t in ";,": st[-1] = set()
        else:
            st[-1].add(t); out |= len(st[-1]) > 1
    return out
for f in sorted(glob.glob("*.wesl")):
    for n, l in enumerate(open(f), 1):
        l = re.sub(r"//.*", "", l)
        for part in re.split(r"[;{}]", l):
            if flat(part): print(f"{f}:{n}: && 와 || 를 섞었다: {part.strip()[:120]}"); bad = 1
# 같은 자리에서 같은 이름을 두 번 만들면 그 재질이 통째로 안 그려진다
for f in sorted(glob.glob("*.wesl")):
    st = [set()]
    for n, l in enumerate(open(f), 1):
        for t in re.finditer(r"\b(?:let|var)(?:<[^>]*>)?\s+(\w+)\b|[{}]", re.sub(r"\bfor\s*\((?:var|let)", "for (", re.sub(r"//.*", "", l))):
            if t[0] == "{": st.append(set())
            elif t[0] == "}": st.pop() if len(st) > 1 else None
            elif t[1] in st[-1]: print(f"{f}:{n}: {t[1]} 를 두 번 만들었다"); bad = 1
            else: st[-1].add(t[1])
# "a < 1.0, b >= 2.0" 은 자료형 목록(<…>)으로 읽혀 그 재질이 통째로 안 그려진다: 견줌을 괄호로 묶는다
TYPES = set("vec2 vec3 vec4 mat2x2 mat3x3 mat4x4 mat2x3 mat3x2 mat3x4 mat4x3 array ptr atomic var bitcast texture_2d texture_2d_array texture_3d texture_cube texture_cube_array texture_storage_2d texture_storage_2d_array texture_storage_3d texture_multisampled_2d".split())
for f in sorted(glob.glob("*.wesl")):
    for n, l in enumerate(open(f), 1):
        l = re.sub(r"//.*", "", l)
        for t in re.finditer(r"\b([A-Za-z_]\w*)\s*<(?![<=])", l):
            if t[1] in TYPES: continue
            d = 0; comma = False; i = t.end()
            while i < len(l):
                c = l[i]
                if c in "([": d += 1
                elif c in ")]":
                    d -= 1
                    if d < 0: break
                elif d == 0:
                    if c in ";{}:" or l[i:i+2] in ("&&", "||"): break
                    if c == ",": comma = True
                    if c == ">" and l[i-1] != "-":
                        if comma: print(f"{f}:{n}: < 와 > 가 자료형 목록으로 읽힌다: {l[t.start():i+3].strip()[:100]}"); bad = 1
                        break
                i += 1
# 인자 수가 틀린 부르기도 실행할 때에야 드러난다
ARITY = dict(select=3, mix=3, clamp=3, smoothstep=3, step=2, pow=2, max=2, min=2, dot=2, cross=2, distance=2, length=1, normalize=1, fract=1, floor=1, abs=1, exp=1, sqrt=1, sin=1, cos=1, fwidth=1, reflect=2, textureSample=4)
src = {f: re.sub(r"//.*", "", open(f).read()) for f in glob.glob("*.wesl")}
def args(s, i):
    """s[i]가 여는 괄호일 때 맨 바깥 쉼표로 나눈 인자 수"""
    d = 0; n = 0; seen = False
    for j in range(i, len(s)):
        c = s[j]
        if c in "([{": d += 1
        elif c in ")]}":
            d -= 1
            if d == 0: return n+seen
        elif c == "," and d == 1: n += 1; seen = False
        elif not c.isspace(): seen = True
        if d and c in "([{" and j > i: seen = True
    return -1
for f, s in src.items():
    own = dict(ARITY); own.pop("textureSample", None)
    for g in ([f] if "fn " in s else [])+["common.wesl"]:
        for m in re.finditer(r"\bfn (\w+)\s*(\()", src.get(g, "")): own[m[1]] = args(src[g], m.start(2))
    for m in re.finditer(r"(?<!fn )(?<![\w.:])(\w+)\s*(\()", s):
        if m[1] in own and args(s, m.start(2)) != own[m[1]]: print(f"{f}:{s[:m.start()].count(chr(10))+1}: {m[1]} 인자 {args(s, m.start(2))}개 (바른 수 {own[m[1]]})"); bad = 1
sys.exit(bad)
P
