// 랜드마크 모형(tools/19_landmarks.py). uv=면을 따라 잰 m, uv_b.x=재질 갈래, uv_b.y=하늘이 트인 정도(1 트임), 색 a=갈래마다 다른 값
struct Glz { size: vec2<f32>, frame: f32, fc: vec3<f32>, mirror: f32, metal: f32, floor_: f32, span: f32, lit: f32, tilt: f32 };
// 단청판(tools/26_dancheong.py, 22번 장). row=줄, u는 판 너비가 1, v는 위가 0. cell이 0 이상이면 넷째 줄의 한 칸
fn board(row: f32, uv: vec2<f32>, cell: f32) -> Scan {
    let one = cell >= 0.0; let v = clamp(select(uv.y, fract(uv.y), one), 0.015, 0.985); let u = select(uv.x, (cell + clamp(fract(uv.x), 0.015, 0.985)) * 0.125, one); let r = select(row, 4.0, one); let p = vec2(u, (r + v) * 0.125);
    var gx = dpdx(uv) * vec2(select(1.0, 0.125, one), 0.125); var gy = dpdy(uv) * vec2(select(1.0, 0.125, one), 0.125); let l = max(length(gx), length(gy)); let cut = min(1.0, 0.0156 / max(l, 1e-6)); gx *= cut; gy *= cut; let far = smoothstep(0.012, 0.05, l);
    let mean = textureSampleLevel(gcol, gsam, vec2(select(uv.x, (cell + 0.5) * 0.125, one), (r + 0.5) * 0.125), 22, 7.0).rgb; let n = textureSampleGrad(gnor, gsam, p, 22, gx, gy).rgb; var o: Scan;
    o.c = mix(textureSampleGrad(gcol, gsam, p, 22, gx, gy).rgb, mean, far); o.n = (n.xy * 2.0 - 1.0) * (1.0 - far); o.r = n.z; return o;
}
// 궁궐과 성문의 재질: 19 새 성돌 28 묵은 성돌 20~27 단청 줄 30~37 단청 칸 40 칠한 나무 41 널문 42 전돌 43 양성 회 44 기와 뭉치 45 널 천장 46 서까래 47 기둥머리 50 철엽 51 통돌
fn palace(s0: Surf, k: i32, q: vec2<f32>, f: vec2<f32>, paint: vec3<f32>, N: vec3<f32>, T: vec3<f32>, B: vec3<f32>, near: f32, w: World) -> Surf {
    var s = s0; var n2 = vec2(0.0); var soot = 0.0; let grit = fbm(q * 0.55 + 7.0); s.refl = 0.4;
    if k == 19 || k == 28 { // 성돌: 줄마다 높이가, 돌마다 길이와 빛깔이 다르다
        let m = courses(q, f, paint, select(0.0, 1.0, k == 28), near, step(abs(N.y), 0.7)); s.base = m.c; s.rough = m.rough; n2 = m.n; soot = m.soot;
    } else if k >= 20 && k < 40 { // 단청
        let one = k >= 30; let b = board(f32(k - 20), q, select(-1.0, f32(k - 30), one)); let wear = smoothstep(0.62, 0.80, fbm(q * vec2(select(9.0, 2.0, one), 3.0) + 5.0)); s.base = b.c * paint * (1.0 - 0.12 * wear); s.rough = b.r; n2 = vec2(b.n.x, -b.n.y) * 0.9; s.refl = 0.5;
    } else if k == 40 || k == 45 { // 칠한 나무: v가 결 방향. 45는 널을 댄 천장
        let id = floor(q.x / 0.24); let pl = select(0.0, 1.0, k == 45); let g = grain(23, q, 0.9, hash1(vec2(id, 3.0)) * pl); let j = band(q.x / 0.24, 0.0, 0.04, f.x / 0.24) * pl; let crack = smoothstep(0.80, 0.86, vnoise(vec2(q.x * 46.0, q.y * 0.8 + 3.0))) * near; let peel = smoothstep(0.66, 0.74, fbm(vec2(q.x * 7.0, q.y * 1.6)));
        s.base = paint * mix(vec3(1.0), g.c, 0.80) * (0.88 + 0.24 * grit) * (1.0 - 0.7 * j) * (1.0 - 0.55 * crack); s.base = mix(s.base, vec3(0.20, 0.155, 0.115) * g.c, peel * 0.22); s.rough = clamp(0.62 + (g.r - 0.55) * 0.5 + 0.15 * peel, 0.35, 0.95); n2 = g.n * 1.3 + vec2(crack * 0.3, 0.0);
    } else if k == 41 { // 두꺼운 널을 맞댄 문: 널마다 결이 다르고 줄지어 박은 쇠못
        let p = q.x / 0.31; let id = floor(p); let h = hash1(vec2(id, 9.0)); let g = grain(23, q + vec2(0.0, h * 5.0), 0.8, h); let j = band(p, 0.0, 0.035, f.x / 0.31); let c = vec2((fract(p) - 0.5) * 0.31, (fract(q.y / 0.52) - 0.5) * 0.52); let d = length(vec2(abs(c.x) - 0.075, c.y)); let stud = 1.0 - smoothstep(0.024, 0.030 + f.x, d);
        s.base = mix(paint * (0.80 + 0.34 * h) * mix(vec3(1.0), g.c, 0.9) * (1.0 - 0.75 * j), vec3(0.045, 0.042, 0.040), stud); s.rough = mix(clamp(0.66 + (g.r - 0.55) * 0.5, 0.35, 0.95), 0.45, stud); s.metal = stud * 0.7; n2 = g.n * 1.4 * (1.0 - stud) + vec2(sign(c.x) * (abs(c.x) - 0.075), -c.y) * stud * 26.0 * near; soot = 0.45 * exp(-max(q.y, 0.0) * 2.2);
    } else if k == 50 { // 철엽: 물고기 비늘처럼 겹쳐 박은 쇳조각
        let row = floor(q.y / 0.115); let p = vec2(q.x / 0.30 + 0.5 * (row - 2.0 * floor(row * 0.5)), q.y / 0.115); let h = hash2(vec2(floor(p.x), row)); let m = vec2(fract(p.x) * 0.30, fract(p.y) * 0.115); let sc = scan(25, q + h * 5.0, 0.8); let j = max(band(p.x, 0.0, 0.03, f.x / 0.30), band(p.y, 0.0, 0.09, f.y / 0.115)); let nail = 1.0 - smoothstep(0.008, 0.012 + f.x, min(length(m - vec2(0.04, 0.06)), length(m - vec2(0.26, 0.06))));
        s.base = mix(vec3(0.085, 0.080, 0.076), vec3(0.17, 0.080, 0.040), smoothstep(0.35, 0.8, h.x * 0.5 + grit * 0.6)) * sc.c * (0.7 + 0.5 * h.y) * (1.0 - 0.7 * j) * (1.0 + 0.6 * nail); s.rough = clamp(0.58 + (sc.r - 0.55) * 0.5, 0.3, 0.9); s.metal = 0.55; n2 = sc.n * 0.8 + vec2((h.x - 0.5) * 0.10, 0.10 * smoothstep(0.3, 1.0, fract(p.y))) * near;
    } else if k == 42 { // 전돌 담: 흰 줄눈
        let row = floor(q.y / 0.078); let p = vec2(q.x / 0.27 + 0.5 * (row - 2.0 * floor(row * 0.5)), q.y / 0.078); let h = hash1(vec2(floor(p.x), row)); let j = clamp(band(p.x, 0.0, 0.035, f.x / 0.27) + band(p.y, 0.0, 0.12, f.y / 0.078), 0.0, 1.0); let sc = scan(24, q + h * 5.0, 0.9); let gr = grime(vec2(q.x / 3.1, -q.y / 2.2));
        s.base = mix(paint * (0.65 + 0.75 * h) * sc.c, vec3(0.30, 0.29, 0.27) * (0.7 + 0.5 * grit), j * 0.75); s.rough = 0.86; n2 = sc.n * 0.8 * (1.0 - j); soot = 0.35 * gr.g + 0.2 * gr.b;
    } else if k == 43 { // 회를 바른 마루: 갈라지고 빗물에 검게 흐른 자국
        let sc = scan(26, q, 1.7); let gr = grime(vec2(q.y / 2.7, q.x / 1.1)); let cr = smoothstep(0.030, 0.0, abs(vnoise(q * 3.1 + 4.0) - 0.5)) * smoothstep(0.45, 0.6, vnoise(q * 0.8 + 9.0)) * near; s.base = paint * mix(vec3(1.0), sc.c, 0.60) * (0.80 + 0.34 * grit) * (1.0 - 0.5 * cr); s.rough = 0.88; n2 = sc.n * 0.8; soot = 0.38 * gr.g + 0.26 * smoothstep(0.42, 0.75, fbm(q * vec2(2.0, 0.7) + 40.0));
    } else if k == 44 { // 검은 기와를 쌓은 마루와 잡상
        let sc = scan(24, q, 0.7); let li = smoothstep(0.62, 0.72, fbm(q * 6.0 + 3.0)); s.base = mix(paint * sc.c * (0.75 + 0.5 * grit), vec3(0.20, 0.21, 0.17), li * 0.45); s.rough = clamp(0.62 + (sc.r - 0.55) * 0.4 + 0.2 * li, 0.35, 0.95); n2 = sc.n * 0.8;
    } else if k == 46 { // 서까래: u는 둘레(0~1), v는 끝에서 잰 m. 끝에 연꽃잎과 띠를 그렸다
        let y = q.y; let pet = abs(sin(q.x * 3.14159 * 5.0)); let ed = y - 0.115 * pow(pet, 0.55); let e = max(f.y, 0.002); let g = grain(23, vec2(q.x * 0.55, y), 0.8, 0.3);
        var c = vec3(0.012, 0.040, 0.034); c = mix(c, vec3(0.024, 0.105, 0.062), smoothstep(0.24 + e, 0.24, y)); c = mix(c, vec3(0.62, 0.60, 0.50), stripe(y, 0.228, 0.240, e)); c = mix(c, vec3(0.020, 0.060, 0.24), stripe(y, 0.185, 0.226, e)); c = mix(c, vec3(0.60, 0.58, 0.48), stripe(ed, 0.0, 0.014, e)); c = mix(c, vec3(0.50, 0.085, 0.032), smoothstep(e, 0.0, ed)); c = mix(c, vec3(0.62, 0.24, 0.13), smoothstep(e, 0.0, ed + 0.038)); 
        s.base = c * paint * mix(vec3(1.0), g.c, 0.6); s.rough = 0.62; n2 = g.n * 0.9;
    } else if k == 47 { // 기둥머리의 띠: v 0 아래 → 1 위
        let y = q.y + 0.055 * abs(sin(q.x * 3.14159 * 6.0)); let e = max(f.y, 0.004); let g = grain(23, q * vec2(1.6, 0.8), 0.9, 0.7); var c = paint; let red = vec3(0.40, 0.060, 0.026); let wh = vec3(0.62, 0.60, 0.50);
        c = mix(c, wh, smoothstep(0.08 - e, 0.08 + e, y)); c = mix(c, red, smoothstep(0.115 - e, 0.115 + e, y)); c = mix(c, vec3(0.62, 0.24, 0.13), smoothstep(0.24 - e, 0.24 + e, y)); c = mix(c, wh, smoothstep(0.31 - e, 0.31 + e, y)); c = mix(c, vec3(0.018, 0.062, 0.26), smoothstep(0.34 - e, 0.34 + e, y)); c = mix(c, vec3(0.13, 0.26, 0.52), smoothstep(0.47 - e, 0.47 + e, y)); c = mix(c, wh, smoothstep(0.55 - e, 0.55 + e, y));
        let v = board(0.0, vec2(q.x * 3.0, q.y * 2.2), 6.0); c = mix(c, v.c, smoothstep(0.58 - e, 0.58 + e, q.y)); c = mix(c, wh, stripe(q.y, 0.93, 0.95, e)); s.base = c * mix(vec3(1.0), g.c, 0.5); s.rough = 0.62; n2 = g.n * 0.9;
    } else if k == 48 { // 꽃살창: 풀빛 틀과 빗살, 그 안의 어둑한 창호지
        let p = q.x / 0.96; let x = fract(p) * 0.96; let e = max(f.x, f.y); let fr = max(max(1.0 - smoothstep(0.050, 0.055 + e, x), 1.0 - smoothstep(0.050, 0.055 + e, 0.96 - x)), max(stripe(q.y, 0.72, 0.80, f.y), 1.0 - smoothstep(0.10, 0.10 + f.y, q.y))); let d = vec2(q.x + q.y, q.x - q.y) / 0.155; let ed = e * 1.42 / 0.155;
        let la = clamp(band(d.x, 0.0, 0.24, ed) + band(d.y, 0.0, 0.24, ed) + band(q.y / 0.11, 0.0, 0.16, f.y / 0.11) * 0.0, 0.0, 1.0); let g = grain(23, q, 0.9, hash1(vec2(floor(p), 4.0))); let panel = 1.0 - smoothstep(0.72 - f.y, 0.72, q.y); let inn = mix(vec3(0.16, 0.145, 0.115), vec3(0.070, 0.064, 0.052), vnoise(vec2(floor(p) * 3.0, q.y * 0.5)));
        let post_ = max(band(q.x / 3.84, 0.0, 0.03, f.x / 3.84), stripe(q.y, 2.72, 2.96, f.y)); s.base = mix(inn, paint * mix(vec3(1.0), g.c, 0.7), max(max(fr, panel * 0.92), la)); s.base = mix(s.base, vec3(0.20, 0.045, 0.024) * g.c, max(post_, stripe(q.y, 0.72, 0.80, f.y) * 0.0)); s.rough = 0.62; n2 = g.n * 0.9;
    } else if k == 52 { // 박석: 거칠게 뜬 넓적한 돌, 틈에 잔디가 자란다
        let wq = q + (vec2(vnoise(q * 0.55), vnoise(q * 0.55 + 31.0)) - 0.5) * 0.55 + (vec2(vnoise(q * 2.1 + 9.0), vnoise(q * 2.1 + 71.0)) - 0.5) * 0.12; let m = courses(wq, f, paint, 1.0, near, 0.0); let t = smoothstep(0.35, 0.65, fbm(q * 0.35 + 3.0)); let gr_ = mix(vec3(0.16, 0.135, 0.090), vec3(0.085, 0.115, 0.035), t);
        s.base = mix(mix(m.c, vec3(dot(m.c, vec3(0.33))) * vec3(1.02, 0.98, 0.90), 0.45), gr_ * (0.6 + 0.8 * vnoise(q * 31.0)), max(m.j, 0.10 * t)); s.rough = 0.92; n2 = m.n;
    } else { // 51 다듬은 통돌: 난간과 계단
        let sc = scan(9, q, 0.8); let hw = scan(24, q, 1.1); let gr = grime(vec2(q.x / 2.1, -q.y / 1.9)); let li = smoothstep(0.60, 0.72, fbm(q * 4.0 + 11.0)); s.base = paint * sc.c * mix(vec3(1.0), hw.c, 0.45) * (0.82 + 0.32 * grit); s.base = mix(s.base, vec3(0.16, 0.165, 0.13), li * 0.30); s.rough = clamp(0.80 + (hw.r - 0.55) * 0.3, 0.5, 0.95); n2 = sc.n * 0.4 + hw.n * 0.55; soot = 0.30 * gr.g + 0.15 * gr.b;
    }
    s.n = normalize(N + T * n2.x - B * n2.y); s.base = mix(s.base, vec3(dot(s.base, vec3(0.33))) * vec3(0.50, 0.46, 0.40), clamp(soot, 0.0, 0.75)); return s;
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin; let N = normalize(vin.world_normal); let k = i32(round(vin.uv_b.x)); let occ = mix(0.30, 1.0, vin.uv_b.y);
    let paint = vin.color.rgb; let a = vin.color.a; let q = vin.uv; let f = max(fwidth(q), vec2(1e-4)); let fw = max(f.x, f.y); let near = 1.0 - smoothstep(0.012, 0.07, fw);
    let T = normalize(vec3(N.z, 0.0, -N.x) + vec3(1e-5, 0.0, 0.0)); let B = cross(N, T); let up = N.y > 0.7;
    let grit = fbm(q * 0.55 + 7.0); let run = fbm(vec2(q.x * 3.6, q.y * 0.16)); let drip = select(smoothstep(0.44, 0.78, run), 0.0, up);
    var s = surf(paint, 0.7, N); s.occ = occ; s.h = max(q.y, 1.0); var soot = 0.0; var puddle = -1.0;
    let V = normalize(wp - view.world_position);
    switch k {
        case 1, 2, 17: { // 다듬은 돌 쌓기: 1 매끈한 큰 돌, 2 거칠게 쪼은 돌, 17 넓은 돌판
            let z = select(select(vec2(1.25, 0.62), vec2(1.05, 0.46), k == 2), vec2(1.5, 1.5), k == 17); let row = floor(q.y / z.y); let p = vec2(q.x / z.x + 0.5 * (row - 2.0 * floor(row * 0.5)) * select(1.0, 0.0, k == 17), q.y / z.y); let id = vec2(floor(p.x), row); let h = hash2(id); let e = f / z;
            let far = smoothstep(0.3, 1.0, max(e.x, e.y)); let j = clamp(band(p.x, 0.0, 0.012, e.x) + band(p.y, 0.0, 0.022, e.y), 0.0, 1.0); let m = fract(p) * z; let c = z - m; let ed = (smoothstep(vec2(0.05), vec2(0.01), c) - smoothstep(vec2(0.05), vec2(0.01), m)) * near;
            let hew = select(0.0, 1.0, k == 2); let sc = scan(9, q + h * 5.0, 1.1); let hw = scan(24, q + h * 9.0, 1.5); let gr = grime(vec2(q.x / 4.3 + 0.13, -q.y / 5.1)); let chip = smoothstep(0.62, 0.80, vnoise(q * 7.0 + h * 3.0)) * (1.0 - smoothstep(0.02, 0.10, min(min(m.x, c.x), min(m.y, c.y)))) * near;
            var c0 = paint * mix(0.86 + 0.26 * h.x, 1.0, far) * mix(vec3(1.0), mix(sc.c, hw.c, hew * 0.8), 0.85) * (1.0 - 0.55 * j) * (0.86 + 0.26 * grit) * (1.0 - 0.30 * chip);
            c0 = mix(c0, c0 * vec3(1.10, 0.97, 0.84), h.y * 0.5 * (1.0 - far)); s.base = c0; s.rough = clamp(0.80 + (mix(sc.r, hw.r, hew) - 0.55) * 0.35, 0.4, 0.95); let gx = mix(sc.n * 0.55, hw.n * 1.10, hew) + vec2(hash1(vec2(floor(q.x * 24.0), floor(q.y * 24.0))) - 0.5, 0.0) * chip * 0.5;
            s.n = normalize(N + T * (ed.x * 0.30 + gx.x) + B * (ed.y * 0.30 - gx.y)); soot = select(0.24 * drip + 0.34 * gr.g * smoothstep(0.3, 0.7, grit), 0.0, up) + 0.14 * smoothstep(0.55, 0.8, grit) + 0.22 * gr.b + select(0.25 * exp(-max(q.y, 0.0) * 1.4), 0.0, up) + 0.2 * j; s.refl = 0.4; }
        case 3: { // 회칠, 콘크리트
            let sc = scan(26, q, 2.6); let gr = grime(vec2(q.x / 5.0, -q.y / 6.0)); let pit = scan(10, q, 1.3); s.base = paint * mix(vec3(1.0), sc.c, 0.55) * mix(vec3(1.0), pit.c, 0.35) * (0.86 + 0.26 * grit); s.rough = clamp(0.84 + (sc.r - 0.55) * 0.3, 0.5, 0.95); s.n = normalize(N + T * (sc.n.x * 0.5 + pit.n.x * 0.3) - B * (sc.n.y * 0.5 + pit.n.y * 0.3)); soot = select(0.24 * drip + 0.36 * gr.g + 0.16 * gr.b, 0.10, up); s.refl = 0.4; }
        case 4: { // 이음매를 세운 금속 지붕: u가 이음매를 가로지른다
            let p = q.x / 0.55; let j = band(p, 0.0, 0.09, f.x / 0.55); s.base = paint * (0.86 + 0.2 * hash1(vec2(floor(p), 3.0))) * (1.0 - 0.35 * j) * (0.80 + 0.36 * grit); let sc = scan(25, q + hash1(vec2(floor(p), 5.0)) * 9.0, 1.9); let mo = scan(26, q, 3.2); s.base *= sc.c * mix(vec3(1.0), mo.c, 0.45); s.rough = clamp(0.52 + (sc.r - 0.55) * 0.5 + (mo.r - 0.55) * 0.2, 0.25, 0.9); s.metal = a; let g = fract(p); s.n = normalize(N + T * ((smoothstep(0.90, 1.0, g) - smoothstep(0.10, 0.0, g)) * 0.35 * near + sc.n.x * 0.5 + (g - 0.5) * 0.05 * (hash1(vec2(floor(p), 8.0)) - 0.5)) - B * sc.n.y * 0.5); soot = 0.30 * drip; }
        case 5, 7, 8, 10, 11, 12: { // 유리벽
            var z: Glz; z.size = vec2(1.5, 1.95); z.frame = 0.055; z.fc = vec3(0.24, 0.25, 0.26); z.mirror = 0.7; z.metal = 0.0; z.floor_ = 3.9; z.span = 0.0; z.lit = 0.42; z.tilt = 0.010;
            if k == 7 { z.size = vec2(1.15, 0.92); z.frame = 0.05; z.fc = vec3(0.10, 0.15, 0.145); z.mirror = 0.75; z.lit = 0.16; z.tilt = 0.006; }
            if k == 8 { z.size = vec2(0.62, 0.78); z.frame = 0.05; z.fc = vec3(0.17, 0.21, 0.19); z.mirror = 0.35; z.floor_ = 4.2; z.lit = 0.35; z.tilt = 0.012; }
            if k == 10 { z.size = vec2(1.52, 1.30); z.frame = 0.045; z.fc = paint * 0.20; z.mirror = 1.0; z.metal = 0.90; z.span = 0.333; z.lit = 0.40; z.tilt = 0.005; }
            if k == 11 { z.size = vec2(1.55, 4.2); z.frame = 0.10; z.fc = vec3(0.56, 0.58, 0.59); z.mirror = 0.95; z.metal = 0.35; z.floor_ = 4.2; z.span = 0.22; z.lit = 0.42; z.tilt = 0.006; }
            if k == 12 { z.size = vec2(1.60, 3.9); z.frame = 0.16; z.fc = vec3(0.52, 0.52, 0.50); z.mirror = 0.58; z.metal = 0.30; z.span = 0.30; z.lit = 0.45; z.tilt = 0.006; }
            let p = q / z.size; let e = f / z.size; let far = smoothstep(0.35, 1.1, max(e.x, e.y)); let id = floor(p); let fl = floor(q.y / z.floor_ + 1e-3); let fy = fract(q.y / z.floor_ + 1e-3); let ef = f.y / z.floor_; let h = hash2(id + 3.0);
            var bar = clamp(band(p.x + 0.5 * z.frame / z.size.x, 0.0, z.frame / z.size.x, e.x) + band(p.y + 0.5 * z.frame / z.size.y, 0.0, z.frame / z.size.y * select(1.0, 1.6, k == 10), e.y), 0.0, 1.0); let sp = select(0.0, band(q.y / z.floor_ + 1e-3, 0.0, z.span, ef), z.span > 0.0);
            // 안쪽: 천장 조명 줄과 층 바닥이 어렴풋이 비친다
            let d = vec3(dot(V, T), V.y, max(-dot(V, N), 0.05)); let deep = 4.5; let hit = fy * z.floor_ + d.y / d.z * deep; let ceil_ = smoothstep(0.0, 0.4, hit - z.floor_ * 0.9); let bay = floor(q.x / 6.0); let rm = hash2(vec2(bay, fl) + 11.0);
            let inn = mix(vec3(0.16, 0.155, 0.145), vec3(0.34, 0.335, 0.32), ceil_) * (0.6 + 0.6 * rm.x);
            let gl = paint * mix(select(0.75 + 0.5 * h.x, 0.93 + 0.14 * h.x, k == 10), 1.0, far) * mix(1.0, select(0.55, 0.90, k == 10), sp) + inn * (1.0 - z.metal) * (1.0 - sp) * 0.10;
            s.base = mix(gl, z.fc, bar); s.rough = mix(mix(0.05 + 0.05 * h.y, 0.24, sp * select(0.6, 0.0, k == 10)), 0.42, bar); s.metal = mix(z.metal, 0.45, bar); s.refl = mix(0.5 + 1.05 * z.mirror, 0.5, bar);
            let wob = (vec2(vnoise(q * 0.45 + h * 9.0), vnoise(q.yx * 0.4 + 5.0)) - 0.5) * 0.0016; let fr = fract(p); let bow = (fr - 0.5) * (h.yx - 0.35) * z.tilt * 1.3; let tl = ((h - 0.5) * z.tilt + wob + bow) * (1.0 - far); let mt = scan(25, q + h * 7.0, 1.6); s.n = normalize(N + T * (tl.x + mt.n.x * 0.35 * bar) + B * (tl.y - mt.n.y * 0.35 * bar));
            let gr = grime(vec2(q.x / 3.7 + h.x, -q.y / 5.3)); let film = clamp(0.55 * gr.g + 0.40 * smoothstep(0.20, 0.0, fr.y) * (0.4 + 0.6 * gr.b) + 0.20 * gr.b + 0.25 * smoothstep(0.55, 0.9, grit), 0.0, 1.0) * (1.0 - bar) * mix(1.0, 0.5, far);
            s.base = mix(s.base, vec3(0.17, 0.165, 0.15), film * select(0.10, 0.20, z.metal < 0.5)) * mix(vec3(1.0), mt.c, bar * 0.8); s.rough += film * 0.045; s.refl *= 1.0 - 0.22 * film;
            let wake = clamp(1.0 - 0.75 * smoothstep(20.5, 24.5, select(w.sky, w.sky + 24.0, w.sky < 5.0)), 0.12, 1.0); let on0 = step(rm.y, z.lit * wake * mix(0.35, 1.7, step(0.5, hash1(vec2(fl, 7.0))))); let on = mix(on0, z.lit * wake, smoothstep(1.5, 5.0, f.x / 6.0));
            let tube_ = mix(0.65, 1.35, ceil_) * (0.55 + 0.6 * band(p.x, 0.12, 0.88, e.x)); s.glow = mix(vec3(1.0, 0.86, 0.66), vec3(0.95, 0.97, 1.0), step(0.45, rm.x)) * on * tube_ * w.night * (1.0 - sp) * (1.0 - bar) * select(15.0, 9.0, k == 10) * select(1.0, 0.7, k == 7); soot = 0.05 * drip; }
        case 6: { // 시청의 삼각 유리: uv는 비스듬한 격자의 자리(한 칸이 1)
            let c = floor(q); let g = q - c; let hi = step(1.0, g.x + g.y); let id = c * 2.0 + vec2(hi, 0.0); let h = hash2(id + 5.0); let e = f; let far = smoothstep(0.35, 1.1, max(e.x, e.y)); let t = 0.022;
            let bar = clamp(band(q.x + t * 0.5, 0.0, t, e.x) + band(q.y + t * 0.5, 0.0, t, e.y) + band(q.x + q.y + t * 0.6, 0.0, t * 1.2, fwidth(q.x + q.y)), 0.0, 1.0);
            // a는 유리가 맑은 정도: 아래 부푼 곳은 하늘빛, 위로 갈수록 검푸르다
            let pale = smoothstep(0.55, 0.98, h.x) * a; s.base = mix(mix(paint, paint * 0.55, h.y * 0.7), vec3(0.42, 0.50, 0.49), pale * 0.55); s.base = mix(s.base, vec3(0.15, 0.19, 0.185), bar); s.rough = mix(0.05 + 0.03 * h.y, 0.4, bar); s.refl = mix(mix(1.15, 1.55, h.x), 0.5, bar); s.metal = mix(0.0, 0.35, bar);
            let gr = grime(vec2(q.x / 2.6, -q.y / 3.4)); let film = (0.5 * gr.g + 0.4 * gr.b) * (1.0 - bar) * mix(1.0, 0.5, far); s.base = mix(s.base, vec3(0.17, 0.165, 0.15), film * 0.22); s.rough += film * 0.05; let tl = ((h - 0.5) * 0.085 + (g - 0.5) * (h.yx - 0.5) * 0.05) * (1.0 - far); s.n = normalize(N + T * tl.x + B * tl.y); let on = step(h.y, 0.30) * (1.0 - far) + 0.30 * far; s.glow = vec3(1.0, 0.90, 0.72) * on * w.night * 6.5 * (1.0 - bar) * (0.35 + a); }
        case 9: { // 휘어진 알루미늄 판: 판 한 장 1.6 x 1.2 m, 줄눈은 가늘고 군데군데 뚫린 구멍으로 빛이 샌다
            let z = vec2(1.6, 1.2); let p = q / z; let e = f / z; let c = floor(p); let h = hash1(c); let far = smoothstep(0.3, 1.0, max(e.x, e.y)); let seam = clamp(band(p.x, 0.0, 0.022, e.x) + band(p.y, 0.0, 0.028, e.y), 0.0, 1.0);
            let flow = fbm(vec2(q.x / 46.0 + q.y / 60.0, q.y / 17.0 - q.x / 90.0)); let holes = smoothstep(0.50, 0.60, flow + (h - 0.5) * 0.10); let g = fract(p * vec2(16.0, 12.0)) - 0.5; let ef = max(e.x * 16.0, e.y * 12.0); let dot_ = (1.0 - smoothstep(0.24, 0.34, length(g))) * holes * (1.0 - smoothstep(0.1, 0.5, ef));
            s.base = paint * mix(0.88 + 0.20 * h, 1.0, far) * (1.0 - 0.60 * seam) * (1.0 - 0.75 * dot_) * (1.0 - 0.13 * holes * smoothstep(0.1, 0.5, ef)); s.rough = 0.34 + 0.12 * h; s.metal = 0.72; let mt = scan(25, q + h * 11.0, 1.7); let gr = grime(vec2(q.x / 3.1, -q.y / 4.4 + h * 0.2)); let m2 = fract(p) * z; let lip = (smoothstep(vec2(0.045), vec2(0.0), z - m2) - smoothstep(vec2(0.045), vec2(0.0), m2)) * near * 0.22;
            s.base *= mix(vec3(1.0), mt.c, 0.75); s.rough = clamp(s.rough + (mt.r - 0.55) * 0.45 + 0.10 * gr.g, 0.18, 0.75); let tl = (hash2(c + 2.0) - 0.5) * 0.024 * (1.0 - far) + (fract(p) - 0.5) * (hash2(c + 5.0) - 0.4) * 0.018 * (1.0 - far); s.n = normalize(N + T * (tl.x + lip.x + mt.n.x * 0.30) + B * (tl.y + lip.y - mt.n.y * 0.30)); soot = 0.08 * drip + 0.20 * gr.g * smoothstep(0.35, 0.7, grit) + 0.10 * gr.b;
            let on = 0.03 + smoothstep(0.80, 0.97, hash1(c + 11.0)); s.glow = vec3(0.90, 0.94, 1.0) * w.lamps * (holes * on * mix(dot_ * 60.0, 6.5, smoothstep(0.1, 0.5, ef)) * (1.0 - seam) + a * (1.0 - 0.6 * seam) * 6.0); s.glow += s.base * (vec3(1.0, 0.90, 0.74) * 9.0 * smoothstep(0.35, -0.55, N.y) + vec3(0.62, 0.78, 1.0) * 3.4 * smoothstep(1.0, 0.1, N.y) + vec3(0.40, 0.55, 0.95) * 0.9) * w.lamps; }
        case 13: { // 영상 전광판: 가까이에서는 화소가 보이고, 색면이 천천히 흐른다
            let z = q / vec2(0.10, 0.10); let t = w.time * 0.10; let u = q * 0.045; let m = 0.5 + 0.5 * sin(vec3(0.0, 2.1, 4.2) + u.x * 2.2 + 1.7 * sin(u.y * 2.6 + t * 1.7) + t * 2.0 + 2.4 * fbm(u * 1.8 + vec2(t, -t * 0.6))); let l = smoothstep(0.35, 0.75, fbm(u * 2.6 - vec2(t * 1.4, t)));
            let img = mix(m * m * vec3(0.95, 0.80, 1.05), vec3(0.95, 0.97, 1.0), l * 0.55) * (0.35 + 0.8 * l); let px = mix(1.0, band(z.x, 0.12, 0.88, f.x / 0.1) * band(z.y, 0.12, 0.88, f.y / 0.1) * 1.7, 1.0 - smoothstep(0.02, 0.08, fw));
            s.base = vec3(0.022); s.rough = 0.35; s.glow = img * px * dim(1900.0, 30.0, w.night); }
        case 14: { s.base = paint * 0.6; s.rough = 0.4; s.glow = paint * a * dim(90.0, 60.0, w.night) * mix(0.25, 1.0, w.lamps); } // 등
        case 15: { // 밤에 조명을 받는 칠: a=밝기
            let sc = scan(26, q, 3.0); let gr = grime(vec2(q.x / 3.9, -q.y / 6.3)); s.base = paint * (0.90 + 0.18 * grit) * mix(vec3(1.0), sc.c, 0.30); s.rough = clamp(0.55 + (sc.r - 0.55) * 0.3, 0.3, 0.9); s.n = normalize(N + T * sc.n.x * 0.25 - B * sc.n.y * 0.25); soot = 0.16 * drip + 0.26 * gr.g + 0.10 * gr.b; let e = band(q.y / 3.0, 0.0, 0.012, f.y / 3.0); s.base *= 1.0 - 0.35 * e; s.glow = s.base * mix(vec3(1.0, 0.86, 0.68) * 34.0, select(mix(vec3(0.20, 0.55, 1.0), vec3(1.0, 0.20, 0.10), smoothstep(5.0, 14.0, w.haze)) * (0.35 + 0.65 * exp(-pow((fract(q.y / 34.0) - 0.05) * 2.2, 2.0))) * 46.0, vec3(0.72, 0.86, 1.0) * 34.0, a > 0.8), step(0.5, a)) * fract(a * 2.0) * w.lamps; // 남산타워 기둥은 맑으면 푸르게, 미세먼지가 짙으면 붉게
            }
        case 16: { // 청동 창살
            let sc = scan(25, q, 1.2); s.base = mix(paint * (0.8 + 0.4 * grit) * sc.c, vec3(0.10, 0.17, 0.13), 0.35 * smoothstep(0.55, 0.8, run)); s.rough = clamp(0.42 + (sc.r - 0.55) * 0.6, 0.2, 0.85); s.n = normalize(N + T * sc.n.x * 0.6 - B * sc.n.y * 0.6); s.metal = 0.7; }
        case 18: { // 뿌연 유리 섬(세빛섬): 밤에는 안에서 색이 돈다
            let z = vec2(2.4, 1.6); let p = q / z; let e = f / z; let c = floor(p); let h = hash2(c); let far = smoothstep(0.3, 1.0, max(e.x, e.y)); let bar = clamp(band(p.x, 0.0, 0.035, e.x) + band(p.y, 0.0, 0.05, e.y) + band(p.x + p.y, 0.0, 0.03, e.x + e.y), 0.0, 1.0); s.base = mix(paint * (0.85 + 0.3 * mix(h.x, 0.5, far)), vec3(0.62), bar); s.rough = mix(0.12, 0.4, bar); s.refl = 1.1;
            let hue = 0.5 + 0.5 * sin(vec3(0.0, 2.0, 4.1) + w.time * 0.18 + q.x * 0.03 + a * 6.0); s.glow = mix(hue, vec3(0.9, 0.95, 1.0), 0.35) * w.night * 24.0 * (1.0 - 0.7 * bar) * (0.6 + 0.6 * h.y); }
        case 60: { // 유리 원판을 비늘처럼 붙인 벽(갤러리아): 낮에는 보는 각도 따라 빛깔이 돌고 밤에는 원판마다 불이 든다
            let z = 0.90; let r = floor(q.y / (z * 0.866)); let x = q.x / z + 0.5 * (r - 2.0 * floor(r * 0.5)); let id = vec2(floor(x), r); let h = hash2(id + 7.0); let c = vec2(fract(x) - 0.5, (fract(q.y / (z * 0.866)) - 0.5) * 0.866); let l = length(c); let e = fw / z; let far = smoothstep(0.25, 0.9, e); let d = mix(1.0 - smoothstep(0.455 - e, 0.455 + e, l), 0.78, far); let rim = smoothstep(0.40, 0.45, l) * d * (1.0 - far);
            let g = 0.5 - 0.5 * dot(V, N) + h.x * 0.22 * (1.0 - far) + 0.12 * fbm(q * 0.06); let film = 0.5 + 0.5 * cos(6.2832 * (vec3<f32>(0.0, 0.30, 0.62) + g * 1.25)); s.base = mix(paint * 0.16, paint * mix(vec3(1.0), film * 1.5, 0.20) * (0.88 + 0.24 * h.y), d) * (1.0 - 0.35 * rim); s.rough = mix(0.55, 0.16 + 0.10 * h.x, d); s.refl = mix(0.4, 1.25, d); s.metal = 0.10 * d;
            s.n = normalize(N + (T * (c.x * 0.16 + (h.x - 0.5) * 0.05) + B * (c.y * 0.16 + 0.05 + (h.y - 0.5) * 0.05)) * (1.0 - far) * d); let t = w.time * 0.16; let m = 0.5 + 0.5 * sin(vec3<f32>(0.0, 2.1, 4.2) + id.x * 0.045 + 2.0 * sin(id.y * 0.10 + t) + t * 2.4); s.glow = mix(m * m, vec3<f32>(0.85, 0.92, 1.0), 0.18) * d * (0.55 + 0.45 * exp(-l * l * 9.0)) * 34.0 * w.night; soot = 0.06 * drip; }
        case 61: { // 둥근 구멍이 뚫린 흰 콘크리트 벽(어반하이브): 두께 0.4 m 뒤에 유리가 있다
            let z = vec2(1.42, 1.23); let r = floor(q.y / z.y); let x = q.x / z.x + 0.5 * (r - 2.0 * floor(r * 0.5)); let c = vec2((fract(x) - 0.5) * z.x, (fract(q.y / z.y) - 0.5) * z.y); let id = vec2(floor(x), r); let h = hash2(id + 3.0); let far = smoothstep(0.35, 1.2, fw / 0.5); let hole = mix(1.0 - smoothstep(0.525 - fw * 0.5, 0.525 + fw * 0.5, length(c)), 0.49, far);
            let vt = vec2(dot(V, T), dot(V, B)) / max(-dot(V, N), 0.08) * 0.40; let back = c + vt; let glass = mix(1.0 - smoothstep(0.505, 0.545, length(back)), 0.55, far); let sc = scan(26, q, 2.4); let gr = grime(vec2(q.x / 5.0, -q.y / 6.0)); let con = paint * mix(vec3(1.0), sc.c, 0.5) * (0.90 + 0.18 * grit);
            let pane = vec3<f32>(0.030, 0.036, 0.040) * (0.7 + 0.6 * h.x); s.base = mix(con, mix(con * 0.42, pane, glass), hole); s.rough = mix(0.82, mix(0.85, 0.07, glass), hole); s.refl = mix(0.4, 1.25, hole * glass); s.n = normalize(N + (T * sc.n.x * 0.4 - B * sc.n.y * 0.4) * (1.0 - hole)); soot = (0.26 * drip + 0.30 * gr.g) * (1.0 - hole);
            let on = mix(step(hash1(vec2(floor(q.y / 3.7), floor(q.x / 7.0))), 0.45), 0.45, far); s.glow = vec3<f32>(1.0, 0.88, 0.68) * on * hole * mix(0.35, 1.0, glass) * w.night * 15.0; }
        case 62: { // 붉은 벽돌 타일에 점점이 박은 조명(서울스퀘어): 밤에는 물결 그림이 벽 전체로 흐른다
            let row = floor(q.y / 0.105); let p = vec2(q.x / 0.31 + 0.5 * (row - 2.0 * floor(row * 0.5)), q.y / 0.105); let h = hash1(vec2(floor(p.x), row)); let e = f / vec2(0.31, 0.105); let j = clamp(band(p.x, 0.0, 0.03, e.x) + band(p.y, 0.0, 0.09, e.y), 0.0, 1.0); let sc = scan(24, q + h * 5.0, 1.0); let gr = grime(vec2(q.x / 4.1, -q.y / 5.2));
            s.base = mix(paint * mix(0.78 + 0.44 * h, 1.0, smoothstep(0.3, 1.0, max(e.x, e.y))) * sc.c, paint * 0.55, j * 0.7); s.rough = 0.62; s.n = normalize(N + (T * sc.n.x - B * sc.n.y) * 0.5 * (1.0 - j)); soot = 0.16 * drip + 0.24 * gr.g; let g = q / vec2(1.6, 1.2); let c = floor(g); let l = length((fract(g) - 0.5) * vec2(1.6, 1.2)); let far = smoothstep(0.1, 0.6, fw); let t = w.time * 0.5;
            let wave = sin(c.x * 0.16 + 1.6 * sin(c.y * 0.11 + t * 0.7) + t) + sin(c.y * 0.21 - t * 1.3 + c.x * 0.05); let lit = smoothstep(0.25, 0.9, wave); s.glow = mix(vec3<f32>(1.0, 0.93, 0.80), vec3<f32>(0.45, 0.70, 1.0), 0.5 + 0.5 * sin(c.x * 0.03 + t * 0.4)) * lit * mix(exp(-l * l * 60.0) * 120.0, 6.5, far) * a * w.night; }
        case 63: { // 흰 세로 살 뒤의 유리(아모레퍼시픽): 가까이는 모형의 살이 가리고, 모형이 사라지는 먼 곳에서는 살의 흰빛을 벽이 대신 낸다
            let p = q / vec2(1.5, 3.67); let id = floor(p); let h = hash2(id + 3.0); let far = smoothstep(0.35, 1.1, max(f.x / 1.5, f.y / 3.67)); let bar = clamp(band(p.y, 0.0, 0.10, f.y / 3.67) + band(p.x, 0.0, 0.04, f.x / 1.5), 0.0, 1.0); let tan_ = abs(dot(V, T)) / max(-dot(V, N), 0.06); let cover = clamp(0.52 + 0.62 * tan_, 0.0, 0.96) * smoothstep(780.0, 880.0, length(wp - view.world_position));
            s.base = mix(mix(paint * mix(0.75 + 0.5 * h.x, 1.0, far), vec3<f32>(0.34, 0.34, 0.33), bar), vec3<f32>(0.70, 0.70, 0.68), cover); s.rough = mix(mix(0.07, 0.4, bar), 0.5, cover); s.refl = mix(1.05, 0.5, max(bar, cover)); s.n = normalize(N + (T * (h.x - 0.5) + B * (h.y - 0.5)) * 0.008 * (1.0 - far));
            let on = mix(step(hash1(vec2(id.y, floor(q.x / 9.0))), 0.42), 0.42, far); s.glow = vec3<f32>(1.0, 0.92, 0.80) * on * (1.0 - bar) * (1.0 - 0.6 * cover) * w.night * 13.0; soot = 0.06 * drip; }
        case 0: { // 칠한 쇠와 그 밖: a=윤기. 이음새와 물길을 따라 녹이 배어 나온다
            let sc = scan(25, q, 1.4); let gr = grime(vec2(q.x / 2.9, -q.y / 4.7)); let chip = smoothstep(0.68, 0.74, fbm(q * 7.0 + 3.0)) * near * a; s.base = mix(paint * (0.90 + 0.18 * grit) * mix(vec3(1.0), sc.c, 0.8), vec3(0.15, 0.070, 0.035), clamp(chip * 0.6 + 0.30 * gr.g * smoothstep(0.45, 0.75, grit) * a, 0.0, 0.8)); s.rough = clamp(mix(0.78, 0.36, a) + (sc.r - 0.55) * 0.4 + chip * 0.3, 0.2, 0.95); s.metal = a * 0.6 * (1.0 - chip);
            s.n = normalize(N + T * sc.n.x * 0.5 - B * sc.n.y * 0.5); soot = 0.14 * drip + 0.16 * gr.g + 0.10 * gr.b; }
        default: { s = palace(s, k, q, f, paint, N, T, B, near, w); }
    }
    s.base = mix(s.base, vec3(dot(s.base, vec3(0.33))) * vec3(0.55, 0.51, 0.45), clamp(soot, 0.0, 0.7));
    if k == 19 || k == 28 || k == 51 || k == 42 { let spot = 0.55 + 0.45 * cos(q.x * 1.75); s.glow += s.base * vec3(1.0, 0.62, 0.29) * w.lamps * a * (22.0 * spot * exp(-max(q.y, 0.0) / 3.2) + 5.0 * exp(-max(q.y, 0.0) / 9.0)) * mix(0.55, 1.0, occ); }
    else if k >= 19 && k < 60 { s.glow += s.base * vec3(1.0, 0.93, 0.76) * w.lamps * a * 15.0 * (0.25 + 0.75 * clamp(0.62 - 0.65 * s.n.y, 0.0, 1.0)); }
    if k != 14 && k != 13 && k != 15 { s.glow += s.base * street_glow(w, min(max(q.y, 0.0), 30.0)) * 0.7 * occ; }
    // 돌로 지은 관청은 밤에 아래에서 비춘다
    if (k == 1 || k == 2 || k == 3 || k == 17) && a > 0.0 { s.glow += s.base * vec3(1.0, 0.82, 0.58) * w.lamps * a * 22.0 * (0.35 + 0.65 * exp(-max(q.y, 0.0) / 16.0)) * occ; }
    if k == 1 || k == 2 || k == 3 || k == 9 || k == 17 || k == 61 { s.base = pale(s.base, 0.45); }
    return shade(vin, front, weather(s, w, select(q, gp, up), N.y, puddle, N));
}
