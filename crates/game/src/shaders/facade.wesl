struct Style { fh: f32, cw: f32, x0: f32, x1: f32, y0: f32, y1: f32, wall: vec3<f32>, glass: vec3<f32>, layer: i32, scale: f32, rough: f32, lit: f32, pane: f32, curtain: f32 };
fn pick(a: vec3<f32>, b: vec3<f32>, c: vec3<f32>, d: vec3<f32>, s: f32) -> vec3<f32> {
    let k = s * 4.0;
    if k < 1.0 { return a; } if k < 2.0 { return b; } if k < 3.0 { return c; }
    return d;
}
fn style(kind: i32, s: f32, s2: f32) -> Style {
    var t: Style;
    t.fh = 3.3; t.cw = 3.0; t.x0 = 0.2; t.x1 = 0.8; t.y0 = 0.28; t.y1 = 0.80;
    t.wall = vec3(0.5); t.glass = vec3(0.028, 0.036, 0.042); t.layer = 5; t.scale = 0.3; t.rough = 0.82; t.lit = 0.45; t.pane = 2.0; t.curtain = 0.35;
    switch kind {
        case 0: { // 상가
            t.wall = pick(vec3(0.62, 0.60, 0.56), vec3(0.40, 0.38, 0.36), vec3(0.70, 0.69, 0.67), vec3(0.42, 0.27, 0.20), s);
            t.cw = mix(3.2, 4.6, s2); t.x0 = 0.07; t.x1 = 0.93; t.y0 = 0.30; t.y1 = 0.84; t.pane = 3.0; t.lit = 0.42; t.curtain = 0.2;
            if s > 0.75 { t.layer = 6; t.scale = 0.55; }
        }
        case 1: { // 빌라: 붉은 벽돌이 많다
            t.wall = pick(vec3(0.36, 0.165, 0.115), vec3(0.47, 0.30, 0.21), vec3(0.60, 0.56, 0.50), vec3(0.33, 0.20, 0.155), s);
            t.layer = 6; t.scale = 0.55; t.fh = 2.9; t.cw = mix(3.0, 4.0, s2); t.x0 = 0.24; t.x1 = 0.76; t.y0 = 0.34; t.y1 = 0.82;
            if s > 0.5 && s < 0.75 { t.layer = 5; }
        }
        case 2: { // 단독주택
            t.wall = pick(vec3(0.40, 0.20, 0.14), vec3(0.66, 0.62, 0.54), vec3(0.50, 0.33, 0.24), vec3(0.58, 0.57, 0.55), s);
            t.layer = select(5, 6, s < 0.25 || (s > 0.5 && s < 0.75)); t.scale = 0.55; t.fh = 2.9; t.cw = 3.6; t.x0 = 0.28; t.x1 = 0.72; t.y0 = 0.34; t.y1 = 0.78;
        }
        case 3: { // 판상형 아파트
            t.wall = pick(vec3(0.72, 0.71, 0.68), vec3(0.66, 0.65, 0.62), vec3(0.74, 0.70, 0.62), vec3(0.62, 0.64, 0.66), s);
            t.fh = 2.85; t.cw = 4.1; t.x0 = 0.05; t.x1 = 0.95; t.y0 = 0.26; t.y1 = 0.90; t.pane = 4.0; t.lit = 0.55; t.curtain = 0.45; t.glass = vec3(0.045, 0.055, 0.06);
        }
        case 4: { // 유리 사옥
            t.wall = pick(vec3(0.05, 0.06, 0.07), vec3(0.24, 0.26, 0.28), vec3(0.10, 0.13, 0.15), vec3(0.34, 0.33, 0.31), s);
            t.glass = pick(vec3(0.018, 0.040, 0.055), vec3(0.020, 0.045, 0.045), vec3(0.030, 0.034, 0.040), vec3(0.016, 0.030, 0.052), s2);
            t.fh = 3.9; t.cw = 1.6; t.x0 = 0.03; t.x1 = 0.97; t.y0 = 0.03; t.y1 = 0.97; t.pane = 1.0; t.lit = 0.34; t.curtain = 0.12; t.rough = 0.4;
        }
        case 5: { // 콘크리트·석재 사옥
            t.wall = pick(vec3(0.58, 0.54, 0.48), vec3(0.48, 0.48, 0.47), vec3(0.68, 0.66, 0.62), vec3(0.36, 0.32, 0.29), s);
            t.fh = 3.7; t.cw = mix(2.2, 3.4, s2); t.x0 = 0.14; t.x1 = 0.86; t.y0 = 0.24; t.y1 = 0.80; t.lit = 0.34; t.pane = 2.0; t.curtain = 0.2;
            if s2 > 0.6 { t.x0 = 0.0; t.x1 = 1.0; }
        }
        case 6: { // 공장·창고
            t.wall = pick(vec3(0.60, 0.62, 0.63), vec3(0.34, 0.44, 0.52), vec3(0.66, 0.64, 0.58), vec3(0.45, 0.48, 0.47), s);
            t.fh = 5.0; t.cw = 6.0; t.x0 = 0.2; t.x1 = 0.8; t.y0 = 0.62; t.y1 = 0.84; t.lit = 0.15; t.rough = 0.55;
        }
        case 7: { // 학교·공공
            t.wall = pick(vec3(0.62, 0.46, 0.34), vec3(0.66, 0.63, 0.56), vec3(0.50, 0.32, 0.24), vec3(0.62, 0.62, 0.60), s);
            t.layer = 6; t.scale = 0.55; t.fh = 3.6; t.cw = 4.5; t.x0 = 0.05; t.x1 = 0.95; t.y0 = 0.28; t.y1 = 0.80; t.pane = 4.0; t.lit = 0.12;
        }
        case 8: { // 교회
            t.wall = pick(vec3(0.42, 0.22, 0.16), vec3(0.64, 0.61, 0.56), vec3(0.50, 0.30, 0.22), vec3(0.58, 0.55, 0.50), s);
            t.layer = 6; t.scale = 0.55; t.fh = 6.5; t.cw = 3.4; t.x0 = 0.34; t.x1 = 0.66; t.y0 = 0.16; t.y1 = 0.84; t.lit = 0.4;
        }
        case 10: { // 주상복합
            t.wall = pick(vec3(0.50, 0.50, 0.49), vec3(0.62, 0.60, 0.56), vec3(0.30, 0.31, 0.33), vec3(0.44, 0.40, 0.36), s);
            t.glass = vec3(0.028, 0.045, 0.055); t.fh = 3.1; t.cw = 3.6; t.x0 = 0.06; t.x1 = 0.94; t.y0 = 0.10; t.y1 = 0.94; t.pane = 2.0; t.lit = 0.5; t.curtain = 0.35;
        }
        case 11: { t.wall = vec3(0.72, 0.76, 0.76); t.x0 = 0.5; t.x1 = 0.5; t.rough = 0.35; }
        default: { t.wall = vec3(0.55); t.x0 = 0.5; t.x1 = 0.5; }
    }
    t.wall *= 0.90 + 0.2 * hash1(vec2(s2 * 91.0, s * 37.0));
    return t;
}

// 창 안쪽 방: 시선이 방 상자의 어느 면에 닿는지로 깊이를 만든다
struct Room { col: vec3<f32>, light: f32, at: vec3<f32>, face: i32 };
fn room(p: vec2<f32>, size: vec2<f32>, d: vec3<f32>, depth: f32, r: vec2<f32>, office: bool) -> Room {
    let tx = select(p.x / max(-d.x, 1e-4), (size.x - p.x) / max(d.x, 1e-4), d.x > 0.0);
    let ty = select(p.y / max(-d.y, 1e-4), (size.y - p.y) / max(d.y, 1e-4), d.y > 0.0);
    let tz = depth / max(d.z, 1e-3);
    let t = min(min(tx, ty), tz);
    let h = vec3(p, 0.0) + d * t;
    let wallc = mix(vec3(0.74, 0.70, 0.62), vec3(0.60, 0.66, 0.70), r.x);
    var o: Room; o.at = h; o.face = select(select(1, 2, t == ty), 0, t == tz);
    o.light = 1.0 - 0.45 * h.z / depth;
    if t == tz {
        o.col = wallc * 0.8;
        // 뒷벽 앞의 가구 실루엣
        let q = vec2(h.x / size.x, h.y / size.y);
        let f = step(q.y, 0.18 + 0.38 * hash1(floor(vec2(q.x * 4.0 + r.x * 9.0, r.y * 31.0))));
        o.col = mix(o.col, vec3(0.26, 0.19, 0.14) * (0.6 + r.y), f * 0.85);
    } else if t == ty {
        if d.y > 0.0 {
            let g = fract(vec2(h.x, h.z) / vec2(1.6, 1.8));
            let on = select(0.0, 1.0, abs(g.x - 0.5) < 0.38 && abs(g.y - 0.5) < 0.10);
            o.col = vec3(0.82); o.light += select(0.0, 2.6, office) * on;
        } else { o.col = vec3(0.34, 0.24, 0.16); }
    } else { o.col = wallc; }
    return o;
}

// 한옥: 띠살창과 회벽, 사괴석, 기와와 서까래
fn lattice(p: vec2<f32>, size: vec2<f32>, f: vec2<f32>) -> f32 {
    let q = p * size; let a = 1.0 - smoothstep(0.05, 0.16, f.x); let v = band(q.x / 0.105, 0.0, 0.17, f.x / 0.105);
    let g = min(abs(p.y - 0.5), min(abs(p.y - 0.12), abs(p.y - 0.88))) * size.y; let h = band(q.y / 0.075, 0.0, 0.2, f.y / 0.075) * step(g, 0.15);
    let rim = max(step(min(q.x, size.x - q.x), 0.055), step(min(q.y, size.y - q.y), 0.06)); let leaf = stripe(abs(q.x - size.x * 0.5), 0.0, 0.035, f.x);
    return max(mix(0.28, max(v, h), a), max(rim, leaf));
}
fn hanok(vin: VertexOutput, front: bool, w: World, N: vec3<f32>, part: i32, p: vec2<f32>, f: vec2<f32>, L: f32, H: f32, seed: f32) -> FragmentOutput {
    let u = p.x; let v = p.y; let wp = vin.world_position.xyz; let gp = wp.xz + w.origin; var s = surf(vec3(0.5), 0.8, N); let palace = H > 3.65; let n1 = fbm(vec2(u * 0.9 + seed * 50.0, v * 1.3)); var up = N.y; var glow = vec3(0.0);
    let wood = select(vec3(0.145, 0.080, 0.045), vec3(0.30, 0.060, 0.035), palace) * (0.75 + 0.5 * fbm(vec2(u * 14.0, v * 2.0)));
    if part <= 1 {
        let n = max(round(L / select(2.45, 3.2, palace)), 1.0); let bw = L / n; let bx = (u + L * 0.5) / bw; let k = floor(bx); let x = fract(bx); let top = H - 0.04; let r = hash1(vec2(k + seed * 311.0, L));
        var c = vec3(0.70, 0.675, 0.615) * (0.86 + 0.2 * n1); s.rough = 0.88;
        let lo = select(0.86, 0.34, r > 0.70 || palace); let hi = select(2.25, top - 1.0, palace); let small = r < 0.36 && !palace;
        let x0 = select(0.10, 0.27, small); let y0 = select(lo, 1.62, small); let wx = band(bx, x0, 1.0 - x0, f.x / bw); let wn = wx * stripe(v, y0, hi, f.y);
        // 사괴석 담: 네모난 돌과 흰 줄눈
        if small { let row = floor(v / 0.23); let q = vec2(u / 0.25 + 0.5 * (row % 2.0), v / 0.23); let j = clamp(band(q.x, 0.0, 0.11, f.x / 0.25) + band(q.y, 0.0, 0.12, f.y / 0.23), 0.0, 1.0); let st = vec3(0.36, 0.345, 0.32) * (0.72 + 0.5 * hash1(vec2(floor(q.x), row + seed * 77.0)));
            c = mix(c, mix(st, vec3(0.62, 0.60, 0.56), j), stripe(v, -5.0, 1.42, f.y)); }
        if wn > 0.0 { let sz = vec2(bw * (1.0 - 2.0 * x0), hi - y0); let q = vec2((x - x0) / (1.0 - 2.0 * x0), (v - y0) / (hi - y0)); let g = lattice(q, sz, f); let frame = select(vec3(0.17, 0.095, 0.052), vec3(0.045, 0.150, 0.115), palace);
            c = mix(c, mix(vec3(0.64, 0.585, 0.48) * (0.92 + 0.12 * n1), frame, g), wn); glow = vec3(1.0, 0.70, 0.38) * 9.0 * (1.0 - g) * wn * w.night * step(hash1(vec2(k * 3.0 + 1.0, seed * 91.0)), 0.55); }
        // 기둥, 인방, 도리
        let post = clamp(band(bx, 0.0, 0.085 / bw, f.x / bw) + band(bx, 1.0 - 0.085 / bw, 1.0, f.x / bw), 0.0, 1.0); let beam = max(stripe(v, hi, hi + 0.16, f.y), max(stripe(v, top - 0.24, top + 0.4, f.y), stripe(v, y0 - 0.09, y0, f.y) * wx));
        c = mix(c, wood, max(post, beam) * stripe(v, 0.22, 99.0, f.y));
        if palace { // 단청
            let d = stripe(v, top - 0.62, top + 0.4, f.y); let m = fract(u / 0.9); let y = (v - top + 0.62) / 0.62; let ring = length(vec2((m - 0.5) * 0.9, (y - 0.45) * 0.62));
            var t = mix(vec3(0.050, 0.200, 0.150), vec3(0.050, 0.105, 0.260), step(0.5, fract(u / 1.8))); t = mix(t, vec3(0.62, 0.22, 0.10), step(ring, 0.17)); t = mix(t, vec3(0.70, 0.66, 0.56), step(abs(ring - 0.18), 0.016)); t = mix(t, vec3(0.45, 0.10, 0.05), step(0.90, y) + step(y, 0.08));
            c = mix(c, mix(t, vec3(0.13, 0.16, 0.15), smoothstep(0.08, 0.3, f.x)), d); }
        // 기단: 다듬은 긴 돌
        let row = floor(v / 0.30); let q = vec2(u / 1.1 + 0.37 * row, v / 0.30); let jj = clamp(band(q.x, 0.0, 0.02, f.x / 1.1) + band(q.y, 0.0, 0.07, f.y / 0.30), 0.0, 1.0);
        c = mix(c, vec3(0.40, 0.385, 0.355) * (0.78 + 0.4 * hash1(vec2(floor(q.x), row))) * (1.0 - 0.5 * jj), stripe(v, -20.0, 0.26, f.y));
        s.base = c; s.occ = mix(1.0, 0.45, smoothstep(top - 1.3, top, v)) * mix(0.75, 1.0, smoothstep(0.0, 0.6, v)); s.glow = s.base * street_glow(w, v) * 0.8 + glow;
    } else if part == 2 { // 합각: 전돌에 흰 줄눈, 가운데 꽃담 무늬
        let row = floor(v / 0.085); let q = vec2(u / 0.26 + 0.5 * (row % 2.0), v / 0.085); let j = clamp(band(q.x, 0.0, 0.07, f.x / 0.26) + band(q.y, 0.0, 0.18, f.y / 0.085), 0.0, 1.0); let r = length(vec2(u, v - 0.42));
        s.base = mix(select(vec3(0.17, 0.165, 0.16), vec3(0.34, 0.12, 0.075), palace) * (0.8 + 0.35 * hash1(vec2(floor(q.x), row))), vec3(0.60, 0.58, 0.53), max(j * 0.75, step(abs(r - 0.20), 0.022))); s.occ = 0.7; s.glow = s.base * street_glow(w, 6.0) * 0.5;
    } else if part == 3 { // 기와: 둥근 수키와와 오목한 암키와
        let g = u / 0.30; let x = fract(g); let far = smoothstep(0.25, 0.7, f.x / 0.30); let on = band(g, 0.25, 0.75, f.x / 0.30); let row = band(v / 0.32, 0.0, 0.10, f.y / 0.32); let h = hash1(vec2(floor(g), floor(v / 0.32)));
        var c = vec3(0.150, 0.154, 0.160) * (0.78 + 0.40 * mix(h, 0.5, far)) * mix(0.55, 1.08, on) * (1.0 - 0.38 * row); c = mix(c, vec3(0.10, 0.115, 0.07), smoothstep(0.62, 0.85, fbm(gp * 0.7 + seed * 9.0)) * 0.45);
        let T = cross(dpdy(wp), N) * dpdx(u) + cross(N, dpdx(wp)) * dpdy(u); let k = select(-sin((x - 0.5) * 6.2832) * 0.55, sin((x - 0.5) * 6.2832) * 0.95, x > 0.25 && x < 0.75);
        s = surf(c, 0.62, normalize(N + normalize(T + vec3(1e-6, 0.0, 0.0)) * k * (1.0 - far))); s.refl = 0.35; s.glow = c * street_glow(w, 5.0) * 0.6; return shade(vin, front, weather(s, w, gp, N.y, -1.0, N));
    } else if part == 4 { // 막새: 처마 끝의 둥근 기와
        let q = vec2((fract(u / 0.30) - 0.5) * 0.30, v - 0.095); let r = length(q); let far = smoothstep(0.08, 0.2, f.x); let disc_ = 1.0 - smoothstep(0.066, 0.074, r);
        s.base = mix(mix(vec3(0.045), vec3(0.21, 0.21, 0.205) * (1.0 - 0.45 * step(abs(r - 0.04), 0.010)), disc_), vec3(0.11), far); s.glow = s.base * street_glow(w, 4.0) * 0.7;
    } else if part == 5 { // 서까래와 그 사이 흰 앙토
        let q = abs(fract(u / 0.32) - 0.5) * 0.32; let on = 1.0 - smoothstep(0.058, 0.066, q); let far = smoothstep(0.1, 0.24, f.x); let raf = select(vec3(0.27, 0.155, 0.085), vec3(0.055, 0.170, 0.125), palace); let cap = step(v, 0.10);
        s.base = mix(mix(vec3(0.55, 0.52, 0.46) * 0.8, mix(raf, vec3(0.30, 0.075, 0.045), cap * select(0.0, 1.0, palace)) * (1.0 - 5.0 * q), on), raf * 0.9, far); s.occ = 0.55; s.glow = s.base * street_glow(w, 2.5);
    } else if part == 6 { // 마루: 기왓장을 쌓고 회를 바른 줄
        let q = v / 0.085; s.base = mix(vec3(0.13, 0.133, 0.138), vec3(0.34, 0.335, 0.32), band(q, 0.0, 0.22, f.y / 0.085)) * (0.8 + 0.3 * n1); s.glow = s.base * street_glow(w, 6.0) * 0.4;
    } else { s.base = wood * 1.2; s.glow = s.base * street_glow(w, 5.0) * 0.5; }
    return shade(vin, front, weather(s, w, vec2(u, v), up, 0.0, N));
}
// 점포 안: 벽을 따라 늘어선 진열장과 물건, 가운데 진열대, 밝은 바닥
fn shelves(rm: Room, size: vec2<f32>, cc: vec2<f32>, r: vec2<f32>, fw: f32) -> vec3<f32> {
    let h = rm.at; let y = h.y; if rm.face == 2 { if y > 1.0 { return rm.col; } let g = fract(h.xz / 0.6); return mix(vec3(0.56, 0.54, 0.50), vec3(0.62, 0.45, 0.28), step(0.5, r.x)) * (1.0 - 0.18 * max(step(g.x, 0.03), step(g.y, 0.03))); }
    let a = select(h.x, h.z + 20.0 * step(size.x * 0.5, h.x), rm.face == 1); let wallc = mix(vec3(0.80, 0.77, 0.70), mix(vec3(0.62, 0.70, 0.72), vec3(0.72, 0.56, 0.44), r.x), step(0.4, r.y));
    let unit = floor(a / 1.2); let has = step(0.22, hash1(vec2(unit, cc.x + 3.0))); if y > 2.05 || has < 0.5 { return wallc * (1.0 - 0.35 * step(abs(y - 2.05), 0.03) * has); }
    let row = floor(y / 0.38); let fy = fract(y / 0.38); let wide = 0.09 + 0.16 * hash1(vec2(row + unit * 7.0, cc.x)); let col = floor(a / wide); let k = vec2(col + cc.x * 13.0, row + unit * 5.0);
    let tall = 0.45 + 0.42 * hash1(k + 2.0); let on = step(fy, tall) * step(0.12, hash1(k + 9.0)) * step(0.06, fract(a / wide)); let hue = vec3(hash1(k), hash1(k * 1.3 + 1.0), hash1(k * 1.7 + 5.0));
    let thing = mix(vec3(dot(hue, vec3(0.33))), hue, 0.72) * mix(vec3(0.62, 0.50, 0.38), vec3(0.66, 0.64, 0.60), hash1(k + 4.0)) * (0.55 + 0.75 * hash1(k + 6.0)); let back = wallc * (0.42 + 0.35 * fy);
    let one = mix(back, clamp(thing, vec3(0.02), vec3(0.9)), on); let board = step(0.93, fy); let fine = 1.0 - smoothstep(0.05, 0.16, fw);
    return mix(vec3(0.42, 0.39, 0.35), mix(one, vec3(0.78, 0.76, 0.72), board), fine);
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world();
    let code = i32(round(vin.color.r * 255.0));
    let raw = code / 8; let part = code % 8;
    let special = raw >= 14 && raw <= 16; let kind = select(raw, 4, special);
    // 삼각형 안에서 값이 흔들리면 무늬가 갈라진다: 처음 넣은 값으로 되돌린다
    let seed = round(vin.color.g * 255.0) / 255.0; let s2 = fract(seed * 7.13 + 0.31);
    let H = round(vin.color.b * 255.0) * 2.0; let L = round(vin.color.a * 255.0) * 0.5;
    let N = normalize(vin.world_normal);
    let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    let u = vin.uv.x; let v = vin.uv.y;
    let V = normalize(wp - view.world_position);
    let dist = length(wp - view.world_position);
    let fu = min(length(vec2(dpdx(u), dpdy(u))), 40.0); let fv = min(length(vec2(dpdx(v), dpdy(v))), 40.0);
    var st = style(kind, seed, s2);
    // 랜드마크 유리: 금빛(63빌딩), 검은 유리(파크원), 은빛(롯데월드타워)
    if raw == 14 { st.glass = vec3(0.20, 0.110, 0.032); st.wall = vec3(0.26, 0.165, 0.065); st.cw = 1.55; st.fh = 3.9; }
    if raw == 15 { st.glass = vec3(0.030, 0.036, 0.042); st.wall = vec3(0.075, 0.08, 0.085); st.cw = 1.5; st.fh = 4.1; }
    if raw == 16 { st.glass = vec3(0.095, 0.125, 0.145); st.wall = vec3(0.50, 0.53, 0.55); st.cw = 1.9; st.fh = 4.2; st.lit = 0.42; }
    var s = surf(st.wall, st.rough, N);
    let vert = abs(N.y) < 0.6;
    let grime = 0.86 + 0.22 * fbm(vec2(u * 0.35 + seed * 50.0, v * 0.07)) ;

    if kind == 13 { // 붉은 십자가
        s = surf(vec3(0.5, 0.05, 0.05), 0.5, N);
        s.glow = vec3(1.0, 0.04, 0.03) * 70.0 * w.night;
        return shade(vin, front, s);
    }
    if raw == 17 { // 휘어진 알루미늄 판
        let q = vec2(u / 2.4, v / 1.5); let e = fwidth(q); let c = floor(q); let h = hash1(c);
        let seam = clamp(band(q.x, 0.0, 0.025, e.x) + band(q.y, 0.0, 0.035, e.y), 0.0, 1.0);
        let flow = fbm(vec2(u / 46.0 + v / 60.0, v / 17.0 - u / 90.0)); let holes = smoothstep(0.50, 0.60, flow + (h - 0.5) * 0.10); let g = fract(q * vec2(16.0, 10.0)) - 0.5;
        let dot_ = (1.0 - smoothstep(0.26, 0.34, length(g))) * holes * (1.0 - smoothstep(0.1, 0.5, max(e.x * 16.0, e.y * 10.0)));
        s = surf(vec3(0.60, 0.61, 0.62) * (0.90 + 0.16 * h) * (1.0 - 0.65 * seam) * (1.0 - 0.7 * dot_), 0.36 + 0.1 * h, N); s.metal = 0.75;
        let far_ = smoothstep(0.1, 0.5, max(e.x * 16.0, e.y * 10.0)); let on = 0.12 + 0.88 * smoothstep(0.1, 1.0, hash1(c + 11.0));
        s.glow = vec3(0.90, 0.95, 1.0) * w.lamps * (holes * on * mix(dot_ * 90.0, 13.0, far_) * 0.8 * (1.0 - seam) + (1.0 - 0.6 * seam) * (0.35 + 9.0 * exp(-max(v, 0.0) / 9.0) * (0.55 + 0.45 * sin(u / 7.0))));
        return shade(vin, front, weather(s, w, gp, N.y, -0.4, N));
    }
    if raw == 18 || raw == 19 { // 다듬은 돌
        let rh = select(0.62, 1.4, raw == 19); let row = floor(v / rh); let rl = select(1.35, 2.6, raw == 19);
        let q = vec2(u / rl + 0.5 * (row % 2.0) + 0.3 * hash1(vec2(row, 7.0)), v / rh); let e = vec2(fu / rl, fv / rh); let h = hash1(vec2(floor(q.x), row));
        let joint = clamp(band(q.x, 0.0, 0.02, e.x) + band(q.y, 0.0, 0.04, e.y), 0.0, 1.0);
        var c = select(vec3(0.42, 0.39, 0.345), vec3(0.56, 0.54, 0.50), raw == 19) * (0.80 + 0.32 * h) * grime * (1.0 - 0.45 * joint);
        c *= mix(vec3(1.0), tex(5, vec2(u, v) * 0.35), 0.5);
        if raw == 19 { let wn_ = band(u / 6.4, 0.30, 0.70, fu / 6.4) * band((v - 4.0) / 5.6, 0.16, 0.86, fv / 5.6); c = mix(c, vec3(0.05, 0.055, 0.06), wn_); s.glow = vec3(1.0, 0.84, 0.6) * wn_ * 16.0 * w.night * step(0.5, h); }
        let gl = s.glow; s = surf(c, 0.86, N); s.glow = gl + c * vec3(1.0, 0.80, 0.55) * 14.0 * w.lamps * exp(-max(v, 0.0) / 14.0);
        return shade(vin, front, weather(s, w, vec2(u, v), N.y, 0.0, N));
    }
    if raw == 20 { return hanok(vin, front, w, N, part, vec2(u, v), vec2(fu, fv), L, H / 20.0, seed); }
    if part == 3 { // 지붕
        if kind == 9 || (kind == 2 && abs(N.y) < 0.985) {
            // 기와: 물매 방향으로 골이 진다
            let g = u / 0.30; let wx = fu / 0.30;
            let ridge = band(g, 0.22, 0.66, wx); let row = band(v / 0.34, 0.0, 0.12, fv / 0.34);
            var c = pick(vec3(0.30, 0.13, 0.09), vec3(0.10, 0.12, 0.15), vec3(0.16, 0.20, 0.17), vec3(0.24, 0.11, 0.09), s2);
            c *= 0.62 + 0.55 * ridge; c *= 1.0 - row * 0.3; c *= 0.8 + 0.4 * fbm(gp * 0.8);
            s = surf(c, 0.72, N);
        } else {
            let green = (kind <= 2 && s2 < 0.62) || (kind == 7 && s2 < 0.35);
            var c = select(vec3(0.36, 0.355, 0.34) * (0.7 + 0.5 * seed), vec3(0.055, 0.215, 0.115) * (0.8 + 0.5 * seed), green);
            if kind == 6 { c = pick(vec3(0.16, 0.28, 0.42), vec3(0.46, 0.47, 0.47), vec3(0.42, 0.20, 0.15), vec3(0.24, 0.36, 0.30), s2); c *= 0.85 + 0.25 * band(gp.x / 0.8, 0.0, 0.5, fwidth(gp.x) / 0.8); }
            if kind == 11 { c = vec3(0.70, 0.74, 0.74); }
            if kind == 12 { c = vec3(0.45, 0.47, 0.48); }
            c *= mix(vec3(1.0), tex(7, gp * 0.16), 0.55) * (0.72 + 0.5 * fbm(gp * 0.17 + seed * 40.0));
            let b = bump(7, gp * 0.16);
            s = surf(c, 0.86, ground_normal(N, b.xy, 0.4));
        }
        s.glow = s.base * street_glow(w, 9.0) * 0.4;
        return shade(vin, front, weather(s, w, gp, N.y, 0.35, N));
    }
    if part >= 5 { // 금속, 물탱크
        var c = vec3(0.50, 0.52, 0.53);
        if part == 6 { c = vec3(0.78, 0.60, 0.10); } if part == 7 { c = vec3(0.08, 0.24, 0.50); }
        s = surf(c * grime, 0.45, N); s.metal = select(0.0, 0.6, part == 5);
        return shade(vin, front, weather(s, w, gp, N.y, 0.0, N));
    }

    // --- 벽 ---
    let T = normalize(vec3(N.z, 0.0, -N.x) + vec3(1e-5, 0.0, 0.0));
    let du = dpdx(vec2(u, v)); let dv = dpdy(vec2(u, v));
    let detail = texg(st.layer, vec2(u, -v) * st.scale, du * vec2(1.0, -1.0) * st.scale, dv * vec2(1.0, -1.0) * st.scale);
    var wall = st.wall * mix(vec3(1.0), detail, select(0.35, 0.85, st.layer == 6)) * grime;
    let nb = bumpg(st.layer, vec2(u, -v) * st.scale, du * st.scale, dv * st.scale).xy;
    let wn = normalize(N + (T * nb.x + vec3(0.0, 1.0, 0.0) * nb.y) * select(0.12, 0.45, st.layer == 6));
    if kind == 6 { let c = band(u / 0.25, 0.0, 0.5, fu / 0.25); wall *= 0.82 + 0.3 * c; }
    let shop = part == 1;
    let gf = select(0.0, 3.4, shop || kind == 4 || kind == 5);
    let nf = max(round((H - gf) / st.fh), 1.0); let fh = max((H - gf) / nf, 1.8);
    let nc = max(round(L / st.cw), 1.0); let cw = max(L / nc, 0.4);
    let y = (v - gf) / fh; let x = (u + L * 0.5) / cw;
    let wx = fu / cw; let wy = fv / fh; let lod = max(wx, wy);
    let bottom = exp(-max(v, 0.0) * 1.1) * 0.35;

    var win = 0.0; var frame = 0.0; var cell = vec2(floor(x), floor(y)); var size = vec2(cw, fh); var pos = vec2(fract(x) * cw, fract(y) * fh);
    var lit = st.lit; var glass = st.glass; var curtain = st.curtain; var office = kind == 4 || kind == 5 || (kind == 0 && s2 > 0.5);
    var store = false;
    if part == 0 || part == 1 {
        if v > gf && y < nf {
            var x0 = st.x0; var x1 = st.x1; var y0 = st.y0; var y1 = st.y1;
            if kind == 3 { // 계단실 자리는 작은 창
                let core = abs(fract(cell.x / 6.0) - 0.5) < 0.01 && nc > 7.0 && lod < 0.6;
                if core { x0 = 0.36; x1 = 0.64; y0 = 0.35; y1 = 0.62; }
            }
            win = band(x, x0, x1, wx) * band(y, y0, y1, wy);
            let tx = 0.055 / cw; let ty = 0.055 / fh;
            var inner = band(x, x0 + tx, x1 - tx, wx) * band(y, y0 + ty, y1 - ty, wy);
            let px = (fract(x) - x0) / (x1 - x0) * st.pane;
            if st.pane > 1.5 && lod < 0.4 { let pw = wx / (x1 - x0) * st.pane; inner *= 1.0 - band(px + 0.5, 0.5 - 0.02 * st.pane, 0.5 + 0.02 * st.pane, pw) * step(0.4, px) * step(px, st.pane - 0.4); }
            frame = win - inner; win = inner;
            // 층 사이 띠, 발코니 난간 그림자
            if kind == 3 { wall *= 1.0 - 0.22 * band(y, 0.0, 0.07, wy); }
            if kind == 4 { // 층간 스팬드럴
                let sp = band(y, 0.80, 0.985, wy); glass = mix(glass, glass * 0.55 + 0.012, sp); curtain *= 1.0 - sp; lit *= 1.0 - sp * 0.9;
            }
            wall *= 1.0 - 0.35 * (band(y, y1 - 0.02, y1 + 0.05, wy) * band(x, x0, x1, wx)); // 인방 그림자
        } else if v <= gf && v > 0.0 && (shop || kind == 4 || kind == 5) {
            // 1층 점포
            store = shop; let sw = max(L / max(round(L / 4.6), 1.0), 1.5); let sx = (u + L * 0.5) / sw; let wsx = fu / sw;
            cell = vec2(floor(sx), -3.0); size = vec2(sw, 2.75); pos = vec2(fract(sx) * sw, v);
            let door = band(sx, 0.04, 0.96, wsx) * stripe(v, 0.10, 2.70, fv);
            let mull = band(sx * 4.0, 0.485, 0.515, wsx * 4.0) + stripe(v, 2.1, 2.16, fv);
            win = door * (1.0 - clamp(mull, 0.0, 1.0)); frame = door - win; lit = select(0.55, 0.88, shop); curtain = 0.03; office = false;
            glass = vec3(0.03, 0.035, 0.04); wall = mix(wall, vec3(0.16, 0.16, 0.165), 0.5 * f32(shop));
        }
    }
    if part == 2 && (kind == 3 || kind == 10) { // 아파트 측벽 색띠
        let hue = pick(vec3(0.16, 0.30, 0.42), vec3(0.42, 0.28, 0.16), vec3(0.22, 0.34, 0.24), vec3(0.36, 0.36, 0.38), s2);
        let c = stripe(u, -L * 0.5, -L * 0.5 + 1.8, fu) + stripe(u, L * 0.5 - 0.7, L * 0.5, fu) + stripe(v, H - 5.0, H - 1.6, fv) * 0.0;
        wall = mix(wall, hue * grime, clamp(c, 0.0, 1.0) * 0.85);
        wall *= 1.0 - 0.10 * band(v / 2.85, 0.0, 0.02, fv / 2.85);
    }
    if kind == 11 { wall = vec3(0.62, 0.66, 0.66) * (0.9 + 0.2 * band(u, 0.0, 0.06, fu)); }

    s.base = wall; s.n = wn; s.occ = 1.0 - bottom;
    // 유리
    let far = smoothstep(0.35, 1.1, lod);
    let cc = cell + vec2(floor(seed * 251.0), floor(s2 * 97.0));
    let r = hash2(cc); let r3 = hash1(cc * 1.7 + 9.0);
    // 사무실은 층 단위로도 불이 켜진다
    let fl = hash1(vec2(cc.y * 3.1, seed * 77.0));
    var on = step(r.x, lit * select(1.0, mix(0.35, 1.7, step(0.55, fl)), kind == 4 || kind == 5));
    // 멀리서는 창 여러 개를 한 알로 묶어 반짝이게 한다: 평균을 내면 건물 전체가 뿌옇게 빛난다
    let grp = exp2(ceil(log2(max(vec2(wx, wy), vec2(1.0))))) * 1.0; let gh = hash1(floor(cc / grp) + grp * 7.0);
    let farlit = lit * mix(0.22, 0.16 + 3.6 * smoothstep(0.55, 0.98, gh), smoothstep(16.0, 5.0, max(grp.x, grp.y)) * 0.75 + 0.25);
    on = mix(on, farlit, far) * w.night;
    let tone = select(mix(vec3(1.0, 0.72, 0.42), vec3(1.0, 0.90, 0.76), r.y), vec3(0.92, 0.97, 1.0), office || r3 > 0.72);
    var inside_ = vec3(0.10); var il = 0.75;
    if lod < 0.6 && win > 0.0 {
        let d = normalize(vec3(dot(V, T), V.y, max(-dot(V, N), 0.02)));
        let rm = room(pos, size, d, select(4.2, 6.5, store || office), r, office || store);
        inside_ = rm.col; il = rm.light;
        if store { inside_ = shelves(rm, size, cc, r, max(fu, fv)); }
    }
    // 커튼·블라인드
    let cy = fract(y); let cover_ = step(r3, curtain * 1.6) * step(mix(0.15, 0.75, r.y), cy);
    let cur = mix(vec3(0.60, 0.57, 0.50), vec3(0.42, 0.45, 0.48), r.y) * (0.86 + 0.14 * sin(pos.x * 42.0) * (1.0 - far));
    let see = mix(inside_, cur, cover_ * (1.0 - far) + curtain * 0.5 * far);
    let gcolr = glass + see * 0.10 * (1.0 - w.night * 0.6) + cur * cover_ * 0.12 * (1.0 - far);
    s.base = mix(s.base, gcolr, win);
    s.base = mix(s.base, select(vec3(0.62, 0.62, 0.60), vec3(0.10, 0.10, 0.105), kind == 4 || kind == 5 || kind == 0 || seed > 0.6), frame);
    s.rough = mix(s.rough, select(0.09, 0.055, kind == 4), win);
    s.refl = mix(0.4, select(0.72, 0.95, kind == 4 || kind == 10), win);
    // 유리는 판마다 아주 조금 기울어 반사가 자연스럽게 갈라진다
    let tilt = (hash2(cc * 2.3 + 4.0) - 0.5) * select(0.012, 0.022, kind == 4) * (1.0 - far);
    s.n = normalize(mix(s.n, normalize(N + T * tilt.x + vec3(0.0, tilt.y, 0.0)), win));
    // 가까이에서는 방 안이 보이도록 눈부심을 줄이고, 멀리서는 불빛 한 점으로 또렷하게
    let lum = select(select(mix(12.0, 30.0, far), mix(13.0, 34.0, far), office), mix(17.0, 62.0, far), store) * mix(0.6, 1.25, r.y);
    s.glow = see * tone * il * lum * on * win + wall * (1.0 - win) * street_glow(w, v) * (1.0 - bottom);
    // 고층 사옥 상부 경관 조명
    if (kind == 4 || kind == 10) && H > 90.0 { s.glow += vec3(0.75, 0.88, 1.0) * stripe(v, H - 1.4, H - 0.5, fv) * 95.0 * w.night * step(0.45, seed); }
    return shade(vin, front, weather(s, w, vec2(u, v), 0.0, 0.0, N));
}
