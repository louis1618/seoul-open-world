fn arrow(p: vec2<f32>, turn: f32) -> f32 {
    // p.x 차로 중심에서, p.y 진행 방향(0~5 m). turn -1 좌 0 직진 1 우
    let shaft = step(abs(p.x), 0.09) * step(0.0, p.y) * step(p.y, 3.2);
    if turn == 0.0 {
        let head = step(3.0, p.y) * step(abs(p.x), 0.42 * (1.0 - (p.y - 3.0) / 1.7));
        return max(shaft, head * step(p.y, 4.7));
    }
    let q = p.x * turn;
    let arm = step(0.0, q) * step(q, 0.55) * step(abs(p.y - 3.1), 0.12);
    let head = step(0.5, q) * step(q, 1.15) * step(abs(p.y - 3.1), 0.55 * (1.0 - (q - 0.5) / 0.65));
    return max(max(shaft, arm), head);
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world();
    let m = i32(round(vin.color.r * 16.0)); let lanes = round(vin.color.g * 16.0); let half = vin.color.b * 32.0; let fl = u32(round(vin.color.a * 255.0));
    let N = normalize(vin.world_normal); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    let x = vin.uv.x; let y = vin.uv.y; let sa = vin.uv_b.x; let sb = vin.uv_b.y;
    let dist = length(wp - view.world_position);
    let fx = min(length(vec2(dpdx(x), dpdy(x))), 20.0); let fy = min(length(vec2(dpdx(y), dpdy(y))), 60.0);
    let near = 1.0 - smoothstep(60.0, 220.0, dist);
    if m == 13 { var s = surf(vec3(0.9), 0.5, N); s.glow = SODIUM * 1600.0; return shade(vin, front, s); }
    if m == 14 { // 콘크리트 구조물
        let id = i32(round(half));
        let v = select(vec2(x, wp.y), gp, abs(N.y) > 0.6);
        var c = vec3(0.50, 0.49, 0.47) * mix(vec3(1.0), tex(5, v * 0.18), 0.6) * (0.78 + 0.34 * fbm(vec2(x * 0.3, wp.y * 0.9)));
        if id == 5 { c = mix(vec3(0.70, 0.71, 0.70), vec3(0.42, 0.46, 0.46), step(y, 1.1)); c *= 0.75 + 0.25 * fbm(vec2(x, y)); }
        if id == 6 { c = vec3(0.22, 0.22, 0.225); }
        if id == 7 { c = vec3(0.56, 0.555, 0.54) * (0.85 + 0.2 * band(x, 0.0, 0.02, fx)); }
        var s = surf(c, 0.85, N);
        if id == 5 || id == 6 { // 터널 안은 늘 켜져 있다
            s.glow = c * SODIUM * mix(9.0, 60.0, 1.0 - w.night) * (0.65 + 0.35 * cos(x * 0.52)); s.occ = 0.25;
            return shade(vin, front, s);
        }
        s.glow = c * street_glow(w, 2.0) * 0.6;
        return shade(vin, front, weather(s, w, gp, N.y, 0.0, N));
    }
    if m == 12 { // 보도 블록
        let kind = i32(lanes);
        if kind == 1 { // 노란 점자블록: 30 cm 판에 길게 솟은 줄 넷
            let e = vec2(fx, fy); let g = band(x / 0.075 + 0.25, 0.0, 0.5, e.x / 0.075) * band(y / 0.30, 0.05, 0.95, e.y / 0.30); let j = clamp(band(x / 0.30, 0.0, 0.03, e.x / 0.30) + band(y / 0.30, 0.0, 0.03, e.y / 0.30), 0.0, 1.0); let h = hash1(floor(vec2(x, y) / 0.30));
            var c = mix(vec3(0.52, 0.33, 0.055), vec3(0.62, 0.41, 0.075), g) * (0.80 + 0.28 * h) * (1.0 - 0.45 * j); c = mix(c, vec3(0.22, 0.20, 0.16), smoothstep(0.50, 0.80, fbm(gp * 1.1)) * 0.55);
            let sl = cos((x / 0.075 + 0.25) * 6.2832) * 0.35 * (1.0 - smoothstep(0.02, 0.05, fx)); var s = surf(c, 0.78, normalize(N + vec3(sl * 0.7, 0.0, sl * 0.7))); s.glow = c * street_glow(w, 0.0) * 1.2;
            return shade(vin, front, weather(s, w, gp, N.y, 0.0, N));
        }
        if kind == 2 { // 화강석 경계석
            let j = band(y / 1.0, 0.0, 0.012, fy); let c = vec3(0.40, 0.392, 0.375) * mix(vec3(1.0), tex(9, vec2(x, y) * 1.3), 0.7 * near) * (0.80 + 0.30 * fbm(gp * 0.7)) * (1.0 - 0.55 * j); var s = surf(c, 0.70, N); s.glow = c * street_glow(w, 0.0) * 1.2;
            return shade(vin, front, weather(s, w, gp, N.y, 0.0, N));
        }
        let f = pave(gp, vec2(0.6, 0.3)); var s = surf(f.c, f.rough, ground_normal(N, f.n, 1.0)); s.glow = f.c * street_glow(w, 0.0) * 1.2;
        return shade(vin, front, weather(s, w, gp, N.y, 0.0, N));
    }
    // --- 아스팔트 ---
    let t = gp * 0.33; let b = bump(0, t);
    let old = fbm(gp * 0.045); let big = m <= 4 || m == 11;
    // 볕에 바랜 아스팔트: 사진 속 큰길은 검정보다 옅은 잿빛에 가깝다
    var c = vec3(0.136, 0.137, 0.138) * mix(vec3(1.0), mix(tex(0, t), tex(15, gp * 0.21), 0.35), 0.8) * (0.74 + 0.52 * old);
    if m == 9 || (fl & 64u) != 0u { // 걷는 길: 두 가지 색 블록을 띠로 깐다
        let e9 = half - abs(x); let f = pave(vec2(y, x), vec2(0.6, 0.3)); let edge = stripe(e9, 0.28, 0.58, fx) + band(y / 9.0, 0.0, 0.034, fy / 9.0) * step(0.58, e9); let curb = stripe(e9, -0.1, 0.16, fx);
        let c9 = mix(f.c * mix(vec3(1.0), vec3(0.50, 0.50, 0.51), clamp(edge, 0.0, 1.0)), vec3(0.40, 0.392, 0.375) * (0.8 + 0.3 * fbm(gp * 0.7)), curb);
        var s9 = surf(c9, f.rough, ground_normal(N, f.n, 1.0)); s9.glow = c9 * street_glow(w, 0.0) * 1.3;
        return shade(vin, front, weather(s9, w, gp, N.y, 0.0, N));
    }
    if m == 6 || m == 7 { c = vec3(0.180, 0.176, 0.168) * mix(vec3(1.0), mix(tex(0, t), tex(15, gp * 0.21), 0.5), 0.85) * (0.7 + 0.6 * old); }
    // 바퀴 자국과 땜질
    let lw = 2.0 * half / max(lanes, 1.0); let lx = (x + half) / lw; let wlx = fx / lw;
    if big && m != 11 { c *= 1.0 - 0.16 * smoothstep(0.17, 0.0, abs(abs(fract(lx) - 0.5) - 0.25)) * near; }
    if near > 0.0 { let q = floor(vec2(lx, y / 7.0)); let h = hash1(q + floor(gp / 256.0)); c *= 1.0 - 0.18 * step(0.955, h) * near; }
    var rough_ = 0.88; var flat_n = 1.0; var glint = 0.0;
    if near > 0.0 && m >= 3 && m <= 7 {
        // 덧씌운 자리: 네모나게 새로 깔린 검은 아스팔트와 이음매
        let q = vec2(x / 3.1 + 11.0, y / 9.0); let id = floor(q) + floor(gp / 512.0); let h = hash2(id); let f = (fract(q) - 0.5) * vec2(3.1, 9.0); let r = vec2(0.35 + 0.65 * h.x, 0.6 + 2.2 * h.y);
        if hash1(id + 7.0) > 0.74 { let d = max(abs(f.x) - r.x, abs(f.y) - r.y); let fw = max(fx, fy); let inn = smoothstep(fw, -fw, d) * near; c = mix(c, c * (0.76 + 0.18 * h.y), inn); c *= 1.0 - 0.28 * smoothstep(0.03 + fw, 0.0, abs(d)) * near; }
        // 실금
        let wq = gp * 0.55 + (vec2(vnoise(gp * 1.3), vnoise(gp * 1.3 + 9.0)) - 0.5) * 0.9; let cr = abs(vnoise(wq) - 0.5); let where_ = smoothstep(0.52, 0.66, fbm(gp * 0.09 + 5.0));
        c *= 1.0 - 0.55 * where_ * smoothstep(0.012 + fx * 0.5, 0.0, cr) * near;
        // 맨홀 뚜껑
        let mq = vec2(x - (hash1(vec2(floor(y / 23.0), half)) - 0.5) * half * 0.9, (fract(y / 23.0) - 0.5) * 23.0); let mr = length(mq);
        if mr < 0.42 && hash1(vec2(floor(y / 23.0), half + 3.0)) > 0.35 {
            let cap = smoothstep(0.33 + fx, 0.33 - fx, mr); let rib_ = band(mq.x / 0.07, 0.0, 0.5, fx / 0.07) * band(mq.y / 0.07, 0.0, 0.5, fy / 0.07);
            c = mix(vec3(0.17, 0.165, 0.155), vec3(0.070, 0.066, 0.062) * (0.75 + 0.6 * rib_), cap) * (0.8 + 0.3 * old); rough_ = mix(0.8, 0.5, cap); flat_n = 0.2; glint = cap * 0.55;
        }
        // 길가의 콘크리트 물길과 빗물받이
        let e = half - abs(x);
        if m >= 4 && e < 0.42 && half > 1.9 {
            let g = smoothstep(0.40 + fx, 0.40 - fx, e); let joint = band(y / 1.0, 0.0, 0.025, fy); let grate = step(abs((fract(y / 17.0 + 0.3) - 0.5) * 17.0), 0.32) * stripe(e, 0.05, 0.37, fx);
            var gc = vec3(0.245, 0.240, 0.228) * mix(vec3(1.0), tex(5, gp * 0.5), 0.5) * (0.72 + 0.4 * fbm(gp * 0.8)) * (1.0 - 0.5 * joint);
            gc = mix(gc, vec3(0.075) * (0.35 + 1.1 * band(y / 0.06, 0.0, 0.5, fy / 0.06)), grate); c = mix(c, gc, g * near); flat_n = 1.0 - 0.6 * g;
        }
    }
    var s = surf(c, rough_, ground_normal(N, b.xy, 0.55 * near * flat_n)); s.refl = 0.42; s.metal = glint;
    var white = 0.0; var yellow = 0.0; var blue = 0.0; var other = vec3(0.0); var ok = 0.0;
    let oneway = (fl & 1u) != 0u; let link = (fl & 2u) != 0u; let sigA = (fl & 4u) != 0u; let sigB = (fl & 8u) != 0u; let bus = (fl & 32u) != 0u;
    let open = step(0.4, sa) * step(0.4, sb);
    let wear = 0.72 + 0.28 * smoothstep(0.25, 0.6, fbm(gp * 1.7));
    if m == 15 { // 횡단보도
        white = band(x / 0.95, 0.24, 0.76, fx / 0.95) * stripe(y, -2.05, 2.05, fy); s.glow = vec3(0.0);
    } else if m == 11 { // 활주로
        let total = sa + sb; let e = min(sa, sb); let small = half < 20.0; c = vec3(0.115, 0.115, 0.118) * mix(vec3(1.0), tex(0, t), 0.7) * (0.8 + 0.4 * old);
        let tire = exp(-pow((e - 420.0) / 230.0, 2.0)) * exp(-pow(abs(x) / 6.5, 2.0)) * (0.6 + 0.4 * vnoise(vec2(x * 3.0, y * 0.05)));
        c *= 1.0 - 0.65 * tire; s.base = c;
        white = stripe(abs(x), half - 1.6, half - 0.7, fx);
        white = max(white, stripe(abs(x), -0.45, 0.45, fx) * band(y / 60.0, 0.0, 0.58, fy / 60.0) * step(70.0, e));
        let bars = select(1.75, 1.6, small); let th = band(x / (bars * 2.0) + 0.25, 0.0, 0.5, fx / (bars * 2.0)) * step(1.6, abs(x)) * step(abs(x), half - 3.0);
        white = max(white, th * stripe(e, 6.0, select(36.0, 24.0, small), fy));
        let aim = select(400.0, 150.0, small); white = max(white, stripe(abs(x), half * 0.30, half * 0.30 + select(8.0, 3.5, small), fx) * stripe(e, aim - 22.0, aim + 22.0, fy));
        if !small { for (var i = 1; i < 5; i++) { let q = f32(i) * 150.0; white = max(white, stripe(abs(x), 9.0, 9.0 + 3.0 * f32(5 - i), fx) * band((abs(x) - 9.0) / 3.0, 0.0, 0.6, fx / 3.0) * stripe(e, q - 11.0, q + 11.0, fy) * step(1.0, abs(q - 450.0))); } }
        // 활주로 등
        let lit = stripe(abs(x), half - 0.45, half - 0.05, fx) * band(y / 60.0, 0.0, 0.006, fy / 60.0) + stripe(abs(x), -0.12, 0.12, fx) * band(y / 15.0, 0.0, 0.02, fy / 15.0) * f32(!small);
        s.glow = vec3(1.0, 0.95, 0.82) * lit * 3500.0 * w.night + vec3(0.1, 1.0, 0.4) * band(x / 3.0, 0.4, 0.6, fx / 3.0) * stripe(e, 0.0, 0.8, fy) * 1200.0 * w.night;
    } else if m == 10 { // 유도로
        yellow = stripe(x, -0.12, 0.12, fx); s.base = vec3(0.16, 0.16, 0.162) * mix(vec3(1.0), tex(0, t), 0.7) * (0.8 + 0.4 * old);
        blue = 0.0; s.glow = vec3(0.1, 0.3, 1.0) * stripe(abs(x), half - 0.5, half - 0.2, fx) * band(y / 25.0, 0.0, 0.012, fy / 25.0) * 1800.0 * w.night;
    } else if m == 8 { // 철길
        let sl = band(y / 0.62, 0.0, 0.42, fy / 0.62) * stripe(abs(x), -1.3, 1.3, fx);
        s.base = mix(vec3(0.21, 0.185, 0.16) * (0.6 + 0.8 * vnoise(gp * 14.0) * near + 0.3 * (1.0 - near)), vec3(0.38, 0.37, 0.35), sl);
        let rail = stripe(abs(x), 0.70, 0.78, fx); s.base = mix(s.base, vec3(0.45, 0.42, 0.40), rail); s.metal = rail * 0.8; s.rough = mix(0.95, 0.3, rail);
    } else if m <= 5 && lanes >= 1.0 {
        let e = half - 0.25;
        if oneway || lanes < 2.0 {
            white = stripe(x, e - 0.15, e, fx); yellow = stripe(x, -e, -e + 0.15, fx);
            if m > 3 { yellow = 0.0; white = 0.0; }
        } else {
            yellow = select(stripe(x, -0.075, 0.075, fx), stripe(abs(x), 0.09, 0.23, fx), lanes >= 4.0);
            if m <= 4 { white = stripe(abs(x), e - 0.15, e, fx); }
        }
        // 차로 구분선
        let near_stop = select(0.0, 1.0, (sigB && sb < 45.0 && (oneway || x > 0.0)) || (sigA && !oneway && sa < 45.0 && x < 0.0));
        if lanes >= 2.0 {
            let mid = step(0.6, abs(x)) + f32(oneway);
            let dash = mix(band(y / select(8.0, 20.0, m <= 1), 0.0, select(0.40, 0.45, m <= 1), fy / 8.0), 1.0, near_stop);
            let ln = band(lx + 0.5, 0.5 - 0.075 / lw, 0.5 + 0.075 / lw, wlx) * step(0.5, lx) * step(lx, lanes - 0.5) * min(mid, 1.0);
            white = max(white, ln * dash);
            if bus { // 중앙 버스전용차로
                blue = stripe(abs(x), lw - 0.075, lw + 0.075, fx); white *= 1.0 - stripe(abs(x), lw - 0.3, lw + 0.3, fx);
            }
        }
        // 정지선, 횡단보도, 노면 화살표
        for (var k = 0; k < 2; k++) {
            let on = select(sigA && !oneway, sigB, k == 1); if !on { continue; }
            let d = select(sa, sb, k == 1); let sx = select(-x, x, k == 1); let mine = select(step(0.15, sx), 1.0, oneway);
            if d > 40.0 || d < -1.0 { continue; }
            white = mix(white, 0.0, stripe(d, 0.5, 9.0, fy)); yellow = mix(yellow, 0.0, stripe(d, 0.5, 8.4, fy)); blue = mix(blue, 0.0, stripe(d, 0.5, 9.0, fy));
            white = max(white, stripe(d, 8.4, 9.0, fy) * mine * step(abs(x), e));
            white = max(white, band(x / 0.95, 0.24, 0.76, fx / 0.95) * stripe(d, 1.8, 6.0, fy) * step(abs(x), e));
            if d > 14.0 && d < 20.0 && mine > 0.5 && m <= 4 {
                let q = select(sx / lw, (sx + half) / lw, oneway || fract(lanes * 0.5) > 0.1); let id = floor(q); let n = select(floor(lanes * 0.5), lanes, oneway);
                let turn = select(select(0.0, 1.0, id >= n - 1.0 && n > 2.0), -1.0, id < 1.0 && n > 1.0);
                white = max(white, arrow(vec2((fract(q) - 0.5) * lw, 19.0 - d), turn));
            }
        }
        white *= open; yellow *= open; blue *= open;
    } else if m == 6 && half > 3.0 { white = stripe(abs(x), half - 0.55, half - 0.43, fx) * 0.6 * open; }
    let snowhide = 1.0 - w.snow * 0.85;
    s.base = mix(s.base, vec3(0.62, 0.62, 0.60), white * wear * snowhide);
    s.base = mix(s.base, vec3(0.62, 0.38, 0.045), yellow * wear * snowhide);
    s.base = mix(s.base, vec3(0.09, 0.42, 0.62), blue * wear * snowhide);
    s.rough = mix(s.rough, 0.6, max(white, yellow));
    // 가로등 빛 웅덩이: 등 간격 32 m, 두 방향 길은 좌우로 번갈아 선다
    if w.lamps > 0.0 && m >= 1 && m <= 5 {
        var g = 0.0; let k0 = round((y - 11.2) / 32.0);
        for (var i = -1; i < 2; i++) {
            let k = k0 + f32(i); let side = select(select(-1.0, 1.0, fract(k * 0.5) < 0.25), 1.0, oneway);
            let d = vec2(x - side * (half - 1.4), y - 11.2 - k * 32.0); let r = dot(d, d) / 75.0; g += 1.0 / ((1.0 + r) * (1.0 + r));
        }
        // 가까이는 빛 지도(town_light)가 실제 등 자리대로 비추므로 멀리서만 그린다
        s.glow += s.base * SODIUM * w.lamps * (1.0 + 14.0 * g * smoothstep(360.0, 500.0, dist)) * mix(1.0, select(5.5, 9.0, m <= 3), smoothstep(300.0, 800.0, dist));
    } else if m != 11 && m != 10 && m != 8 { s.glow += s.base * street_glow(w, 0.0) * select(0.7, 1.3, m == 15); }
    // 멀리 있는 큰길의 차들: 가까워지면 실제 교통으로 바뀐다
    if m <= 4 && lanes >= 1.0 && dist > 420.0 && w.snow < 2.0 {
        let id = floor(lx); let dir = select(select(-1.0, 1.0, x > 0.0), 1.0, oneway);
        let v = mix(9.0, 21.0, f32(4 - m) / 4.0) * (0.85 + 0.3 * hash1(vec2(id, 3.0)));
        let gap = mix(46.0, 27.0, step(f32(m), 2.5)); let q = (y - dir * v * w.time) / gap + hash1(vec2(id, half)) * 7.0;
        let c0 = floor(q); let h = hash2(vec2(c0, id + half * 3.0)); let off = (fract(q) - 0.2 - 0.6 * h.x) * gap * dir;
        let on = step(h.y, mix(0.62, 0.86, w.night)) * smoothstep(420.0, 520.0, dist); let ax = (fract(lx) - 0.5) * lw;
        let grow = max(fx, 0.0) * 0.6; let gy = fy * 0.6;
        let body = stripe(off, -2.3, 2.3, fy) * stripe(ax, -0.95, 0.95, fx) * on;
        let paint = select(select(vec3(0.62), vec3(0.03), h.x > 0.45), select(vec3(0.30, 0.31, 0.33), vec3(0.55, 0.28, 0.03), h.x > 0.90), h.x > 0.72);
        s.base = mix(s.base, paint, body * (1.0 - w.night)); s.rough = mix(s.rough, 0.35, body);
        // 다가오는 쪽은 전조등, 멀어지는 쪽은 미등
        let away = step(0.0, dot(vec2(dir, 0.0), vec2(dpdy(y) * -1.0, 0.0)));
        let dotl = stripe(off, -2.4 - gy, 2.4 + gy, fy) * stripe(abs(ax), 0.25 - grow, 0.85 + grow, fx);
        s.glow += mix(vec3(1.0, 0.90, 0.74) * 260.0, vec3(1.0, 0.05, 0.02) * 95.0, away) * dotl * on * w.lamps;
        s.glow += s.base * vec3(1.0, 0.92, 0.8) * stripe(off, 2.0, 16.0, fy) * on * 26.0 * w.lamps * (1.0 - away);
    }
    let rut = select(0.0, smoothstep(0.16, 0.0, abs(abs(fract(lx) - 0.5) - 0.25)), big);
    return shade(vin, front, weather(s, w, gp, N.y * select(1.0, 0.72, big && w.snow > 0.0 && rut > 0.2), rut * 0.6, N));
}
