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
sys.exit(bad)
P
