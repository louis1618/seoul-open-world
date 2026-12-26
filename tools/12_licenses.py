"""배포판에 들어가는 라이브러리의 라이선스 원문을 한 파일로 모은다."""
import json, subprocess, os, re, sys, hashlib
out = sys.argv[1]
m = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-gnu"], capture_output=True, text=True, check=True).stdout)
tree = subprocess.run(["cargo", "tree", "-p", "seoul-open-world", "--target", "x86_64-pc-windows-gnu", "-e", "normal", "--prefix", "none", "-f", "{p}"], capture_output=True, text=True, check=True).stdout
used = {tuple(l.split()[:2]) for l in tree.splitlines() if l.strip()}
texts, rows = {}, []
for p in sorted(m["packages"], key=lambda p: p["name"].lower()):
    if (p["name"], "v"+p["version"]) not in used or p["source"] is None: continue
    d = os.path.dirname(p["manifest_path"]); rows.append((p["name"], p["version"], p["license"] or "라이선스 파일 참고", p["repository"] or ""))
    fs = [f for f in sorted(os.listdir(d)) if re.match(r"(?i)(licen[cs]e|copying|notice|unlicense)", f) and os.path.isfile(os.path.join(d, f))]
    for f in fs:
        t = open(os.path.join(d, f), encoding="utf8", errors="replace").read().strip(); k = hashlib.sha1(re.sub(r"\s+", " ", t).encode()).hexdigest(); texts.setdefault(k, (t, []))[1].append(f"{p['name']} {p['version']} ({f})")
with open(out, "w", encoding="utf-8-sig", newline="\r\n") as o:
    o.write("서울 오픈월드가 쓰는 오픈소스 라이브러리\n\n"); [o.write(f"{n} {v}  |  {l}  |  {r}\n") for n, v, l, r in rows]
    for t, who in texts.values(): o.write("\n\n"+"="*78+"\n"+"\n".join(who)+"\n"+"-"*78+"\n"+t+"\n")
print(len(rows), "개", len(texts), "가지 원문", os.path.getsize(out)//1024, "KB"); print(sorted({r[2] for r in rows}))
