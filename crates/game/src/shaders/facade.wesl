import bevy_pbr::render::shadows::fetch_directional_shadow;
// 외벽 양식은 tools/looks.py 의 표를 그대로 읽는다 (cover 자리에 실어 보낸 정수 텍스처)
struct Style { fh: f32, gf: f32, cw: f32, x0: f32, x1: f32, y0: f32, y1: f32, dep: f32, wall: vec3<f32>, layer: i32, scale: f32, rough: f32, jx: f32, jy: f32, glass: vec3<f32>, mirror: f32, frame: vec3<f32>, fw: f32,
    nx: f32, ny: f32, lit: f32, office: f32, acc: vec3<f32>, pat: i32, s0: f32, s1: f32, top: f32, crown: i32, gtype: i32, ends: f32, metal: f32, col: f32, two: vec3<f32>, mot: i32 };
fn cell4(i: i32, id: i32) -> vec4<f32> { return bitcast<vec4<f32>>(textureLoad(cover, vec2<i32>(i, id), 0)); }
fn style(id: i32) -> Style {
    let a = cell4(0, id); let b = cell4(1, id); let c = cell4(2, id); let d = cell4(3, id); let e = cell4(4, id); let f = cell4(5, id); let g = cell4(6, id); let h = cell4(7, id); let i = cell4(8, id); let j = cell4(9, id); let k = cell4(10, id);
    var t: Style; t.fh = a.x; t.gf = a.y; t.cw = a.z; t.x0 = a.w; t.x1 = b.x; t.y0 = b.y; t.y1 = b.z; t.dep = b.w; t.wall = c.xyz; t.layer = i32(c.w); t.scale = d.x; t.rough = d.y; t.jx = d.z; t.jy = d.w;
    t.glass = e.xyz; t.mirror = e.w; t.frame = f.xyz; t.fw = f.w; t.nx = g.x; t.ny = g.y; t.lit = g.z; t.office = g.w; t.acc = h.xyz; t.pat = i32(h.w); t.s0 = i.x; t.s1 = i.y; t.top = i.z; t.crown = i32(i.w); t.gtype = i32(j.x); t.ends = j.y; t.metal = j.z; t.two = k.xyz; t.mot = i32(k.w); t.col = j.w;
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
        } else {
            // 방바닥: 마루널이나 카펫 위에 놓인 책상·탁자와 깔개. 위에서 내려다보면 민무늬 판이 아니라 살림이 보인다
            let p2 = h.xz; let id = vec2(floor(p2.x / 0.13), floor(p2.y / 1.1 + fract(floor(p2.x / 0.13) * 0.37)));
            var c = select(mix(vec3(0.40, 0.29, 0.18), vec3(0.27, 0.185, 0.12), r.y) * (0.84 + 0.30 * hash1(id)), mix(vec3(0.21, 0.22, 0.24), vec3(0.33, 0.32, 0.29), r.x) * (0.94 + 0.10 * vnoise(p2 * 5.0)), office);
            let pitch = select(vec2(2.9, 2.6), vec2(1.9, 1.7), office); let g = p2 / pitch + r * 3.0; let k = hash2(floor(g) + r * 57.0); let b = (fract(g) - 0.5) * pitch; let half_ = select(mix(vec2(0.45, 0.35), vec2(0.95, 0.60), k), vec2(0.70, 0.36), office);
            let e = abs(b - (k - 0.5) * 0.35) - half_; let sd = max(e.x, e.y); let there = step(k.x, 0.74);
            c *= mix(1.0, mix(0.45, 1.0, smoothstep(0.0, 0.38, sd)), there);
            let top_ = mix(mix(vec3(0.52, 0.49, 0.43), vec3(0.23, 0.145, 0.09), step(0.45, k.y)), vec3(0.17, 0.20, 0.25), step(0.80, k.y)); let clutter = step(0.72, hash1(floor(b * 5.0) + floor(g) * 3.0));
            c = mix(c, mix(top_, vec3(0.62, 0.61, 0.58), clutter * 0.6), step(sd, 0.0) * there);
            c *= mix(0.62, 1.0, smoothstep(0.0, 0.55, min(min(h.x, size.x - h.x), depth - h.z))); o.col = c;
        }
    } else {
        // 옆벽: 옷장이나 책장, 액자. 구석은 어둡다
        let k = hash2(r * 91.0 + step(0.0, d.x)); let a = 0.7 + k.x * 1.4; let tall = select(0.9, 2.05, k.y > 0.45); o.col = wallc * mix(0.70, 1.0, smoothstep(0.0, 0.5, min(depth - h.z, h.y)));
        if h.z > a && h.z < a + 1.5 && h.y < tall { o.col = mix(vec3(0.44, 0.38, 0.30), vec3(0.25, 0.17, 0.11), k.x) * mix(1.0, 0.72, step(0.93, fract((h.z - a) / 0.5))) * mix(1.0, 0.78, step(0.94, fract(h.y / 0.42))); }
        else if abs(h.z - a - 2.4) < 0.36 && abs(h.y - 1.55) < 0.26 { o.col = mix(vec3(0.30, 0.34, 0.36), vec3(0.46, 0.36, 0.24), k.y) * (0.8 + 0.5 * vnoise(h.zy * 6.0 + k * 9.0)); }
    }
    return o;
}

// 한옥: 띠살창과 회벽, 사괴석, 기와와 서까래
fn lattice(p: vec2<f32>, size: vec2<f32>, f: vec2<f32>) -> f32 {
    let q = p * size; let a = 1.0 - smoothstep(0.05, 0.16, f.x); let v = band(q.x / 0.105, 0.0, 0.17, f.x / 0.105);
    let g = min(abs(p.y - 0.5), min(abs(p.y - 0.12), abs(p.y - 0.88))) * size.y; let h = band(q.y / 0.075, 0.0, 0.2, f.y / 0.075) * step(g, 0.15);
    let rim = max(step(min(q.x, size.x - q.x), 0.055), step(min(q.y, size.y - q.y), 0.06)); let leaf = stripe(abs(q.x - size.x * 0.5), 0.0, 0.035, f.x);
    return max(mix(0.28, max(v, h), a), max(rim, leaf));
}
fn grime_(q: vec2<f32>, f: vec2<f32>, seed: f32) -> vec3<f32> { return stains(vec2(q.x / 3.9 + seed * 5.0, q.y / 4.7), vec2(f.x / 3.9, 0.0), vec2(0.0, f.y / 4.7)); }
fn hanok(vin: VertexOutput, front: bool, w: World, N: vec3<f32>, part: i32, p: vec2<f32>, f: vec2<f32>, L: f32, H: f32, seed: f32) -> FragmentOutput {
    let u = p.x; let v = p.y; let wp = vin.world_position.xyz; let gp = wp.xz + w.origin; var s = surf(vec3(0.5), 0.8, N); let palace = H > 3.65; let n1 = fbm(vec2(u * 0.9 + seed * 50.0, v * 1.3)); var up = N.y; var glow = vec3(0.0);
    let wood = select(vec3(0.145, 0.080, 0.045), vec3(0.30, 0.060, 0.035), palace) * (0.80 + 0.4 * fbm(vec2(u * 14.0, v * 2.0))) * mix(vec3(1.0), tex(23, vec2(u, v) * 0.9), 0.75);
    if part <= 1 {
        let n = max(round(L / select(2.45, 3.2, palace)), 1.0); let bw = L / n; let bx = (u + L * 0.5) / bw; let k = floor(bx); let x = fract(bx); let top = H - 0.04; let r = hash1(vec2(k + seed * 311.0, L));
        let lime = scan(26, vec2(u, v) + seed * 40.0, 2.3); let gr = stains(vec2(u / 3.6 + seed * 9.0, -v / 3.4), vec2(f.x / 3.6, 0.0), vec2(0.0, f.y / 3.4)); var c = vec3(0.70, 0.675, 0.615) * (0.88 + 0.16 * n1) * mix(vec3(1.0), lime.c, 0.40) * (1.0 - 0.20 * gr.g - 0.12 * gr.b); s.rough = 0.88;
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
            let d = stripe(v, top - 0.62, top + 0.4, f.y); let y = v - top + 0.62; let lo_ = y < 0.36; let x1 = x * bw; let hd = 0.86; let uu = select(select(0.30 + (x1 - hd) / max(bw - 2.0 * hd, 0.1) * 0.40, x1 / 2.88, x1 < hd), 1.0 - (bw - x1) / 2.88, x1 > bw - hd);
            let q = vec2(select(u / 2.08, uu, lo_), (select(3.0, 0.0, lo_) + clamp(select(1.0 - (y - 0.36) / 0.26, 1.0 - y / 0.36, lo_), 0.02, 0.98)) * 0.125); let e = min(vec2(f.x / 2.6, f.y * 0.40), vec2(0.0156)); let t = textureSampleGrad(gcol, gsam, q, 22, vec2(e.x, 0.0), vec2(0.0, e.y)).rgb;
            c = mix(c, t, d); }
        // 기단: 다듬은 긴 돌
        let row = floor(v / 0.30); let q = vec2(u / 1.1 + 0.37 * row, v / 0.30); let jj = clamp(band(q.x, 0.0, 0.02, f.x / 1.1) + band(q.y, 0.0, 0.07, f.y / 0.30), 0.0, 1.0);
        c = mix(c, vec3(0.40, 0.385, 0.355) * (0.78 + 0.4 * hash1(vec2(floor(q.x), row))) * (1.0 - 0.5 * jj), stripe(v, -20.0, 0.26, f.y));
        let nT = normalize(vec3(N.z, 0.0, -N.x) + vec3(1e-5, 0.0, 0.0)); let nb = select(lime.n * 0.8, bump(23, vec2(u, v) * 0.9).xy * 1.2, max(post, beam) > 0.5); s.n = normalize(N + nT * nb.x - cross(N, nT) * nb.y);
        s.base = c; s.occ = mix(1.0, 0.45, smoothstep(top - 1.3, top, v)) * mix(0.75, 1.0, smoothstep(0.0, 0.6, v)); let quiet = select(1.0, 0.20, palace); s.glow = (s.base * street_glow(w, v) * 0.8 + glow * quiet) * quiet;
    } else if part == 2 { // 합각: 전돌에 흰 줄눈, 가운데 꽃담 무늬
        let row = floor(v / 0.085); let q = vec2(u / 0.26 + 0.5 * (row % 2.0), v / 0.085); let j = clamp(band(q.x, 0.0, 0.07, f.x / 0.26) + band(q.y, 0.0, 0.18, f.y / 0.085), 0.0, 1.0); let r = length(vec2(u, v - 0.42));
        s.base = mix(select(vec3(0.17, 0.165, 0.16), vec3(0.20, 0.085, 0.060), palace) * (0.8 + 0.35 * hash1(vec2(floor(q.x), row))), vec3(0.60, 0.58, 0.53), max(j * 0.45, step(abs(r - 0.20), 0.022))); s.occ = 0.7; s.glow = s.base * street_glow(w, 6.0) * 0.5;
    } else if part == 3 { // 기와: 둥근 수키와와 오목한 암키와
        let g = u / 0.30; let x = fract(g); let far = smoothstep(0.25, 0.7, f.x / 0.30); let on = band(g, 0.25, 0.75, f.x / 0.30); let row = band(v / 0.32, 0.0, 0.10, f.y / 0.32); let h = hash1(vec2(floor(g), floor(v / 0.32)));
        var c = vec3(0.150, 0.154, 0.160) * (0.78 + 0.40 * mix(h, 0.5, far)) * mix(0.55, 1.08, on) * (1.0 - 0.38 * row); c = mix(c, vec3(0.10, 0.115, 0.07), smoothstep(0.62, 0.85, fbm(gp * 0.7 + seed * 9.0)) * 0.45);
        let T = cross(dpdy(wp), N) * dpdx(u) + cross(N, dpdx(wp)) * dpdy(u); let k = select(-sin((x - 0.5) * 6.2832) * 0.55, sin((x - 0.5) * 6.2832) * 0.95, x > 0.25 && x < 0.75);
        let blue = step(0.982, seed) * step(seed, 0.987); c = mix(c, vec3(0.030, 0.135, 0.150) * (0.70 + 0.55 * hash1(vec2(floor(u / 0.30), floor(v / 0.32)))) * mix(0.6, 1.1, on), blue);   // 청기와
        let sc = scan(24, vec2(u, v) + seed * 30.0, 0.8); let ru = grime_(vec2(u, v), f, seed); let Tn = normalize(T + vec3(1e-6, 0.0, 0.0)); s = surf(c * mix(vec3(1.0), sc.c, 0.8) * (1.0 - 0.30 * ru.g) * (1.0 + 0.35 * ru.b * step(0.5, h)), mix(clamp(0.62 + (sc.r - 0.55) * 0.4, 0.35, 0.95), 0.22, blue), normalize(N + Tn * (k * (1.0 - far) + sc.n.x * 0.6) - cross(N, Tn) * (sc.n.y * 0.6 - 0.10 * smoothstep(0.75, 1.0, fract(v / 0.32)) * (1.0 - far)))); s.refl = 0.35; s.glow = c * street_glow(w, 5.0) * 0.6; return shade(vin, front, weather(s, w, gp, N.y, -1.0, N));
    } else if part == 4 { // 막새: 처마 끝의 둥근 기와
        // 수막새의 연꽃 무늬와 그 사이에 늘어진 암막새
        let q = vec2((fract(u / 0.30) - 0.5) * 0.30, v - 0.108); let r = length(q); let far = smoothstep(0.08, 0.2, f.x); let disc_ = 1.0 - smoothstep(0.070, 0.074, r); let m = (fract(u / 0.30 + 0.5) - 0.5) * 0.30; let lip = 0.014 + 2.2 * m * m; let fan = step(lip, v) * step(v, 0.150); let rim = step(v, lip + 0.010);
        let gx = vec2(f.x, 0.0) / 1.18; let gy = vec2(0.0, f.y) / 1.18; let art = textureSampleGrad(gcol, gsam, vec2((2.5 + q.x / 0.148) * 0.125, (4.5 - q.y / 0.148) * 0.125), 22, gx, gy).rgb; let wv = vnoise(vec2(m * 70.0, v * 60.0));
        var c = mix(vec3(0.040), vec3(0.235, 0.238, 0.240) * (0.62 + 0.6 * smoothstep(0.35, 0.65, wv)) * (1.0 + 0.4 * rim), fan); c = mix(c, art * 0.95, disc_); s.base = mix(c, vec3(0.155), far) * (0.8 + 0.4 * vnoise(vec2(floor(u / 0.30) * 3.1, seed * 9.0))); s.rough = 0.55; s.glow = s.base * street_glow(w, 4.0) * 0.7;
    } else if part == 5 { // 서까래와 그 사이 흰 앙토
        let q = abs(fract(u / 0.32) - 0.5) * 0.32; let on = 1.0 - smoothstep(0.058, 0.066, q); let far = smoothstep(0.1, 0.24, f.x); let raf = select(vec3(0.27, 0.155, 0.085), vec3(0.055, 0.170, 0.125), palace); let cap = step(v, 0.10);
        s.base = mix(mix(vec3(0.55, 0.52, 0.46) * 0.8, mix(raf, vec3(0.30, 0.075, 0.045), cap * select(0.0, 1.0, palace)) * (1.0 - 5.0 * q), on), raf * 0.9, far); s.occ = 0.55; s.glow = s.base * street_glow(w, 2.5);
    } else if part == 6 { // 마루: 기왓장을 쌓고 회를 바른 줄
        let q = v / 0.085; s.base = mix(vec3(0.13, 0.133, 0.138), vec3(0.34, 0.335, 0.32), band(q, 0.0, 0.22, f.y / 0.085)) * (0.8 + 0.3 * n1); s.glow = s.base * street_glow(w, 6.0) * 0.4;
    } else { s.base = wood * 1.2; s.glow = s.base * street_glow(w, 5.0) * 0.5; }
    return shade(vin, front, weather(s, w, vec2(u, v), up, 0.0, N));
}
// 큰 건물의 로비: 깊은 뒷벽(나무 살, 돌판, 흰 벽)에 승강기와 안내대, 그림이 이어지고 앞에 기둥과 화분, 긴 의자가 선다. u는 벽을 따라 잰 자리, a는 스스로 밝은 정도
fn lobby_in(u: f32, y: f32, d: vec3<f32>, H: f32, seed: f32, fw: f32) -> vec4<f32> {
    let e = max(fw, 0.004); let fine = 1.0 - smoothstep(0.03, 0.12, fw); let k0 = hash1(vec2(seed * 91.0, 4.0)); let dz = max(d.z, 1e-3); let D = 8.5; let warm = step(0.45, hash1(vec2(seed * 37.0, 9.0)));
    let tz = D / dz; let tf = select(1e4, y / max(-d.y, 1e-4), d.y < 0.0); let tc = select(1e4, (H - y) / max(d.y, 1e-4), d.y > 0.0); let t = min(tz, min(tf, tc)); let h = vec3(u, y, 0.0) + d * t; var lum = 1.0;
    // 뒷벽: 14 m마다 승강기 한 벌과 안내대 한 자리. 바닥에는 거울처럼 비친다
    let by = select(y + d.y * tz, -(y + d.y * tz), y + d.y * tz < 0.0); let bx = u + d.x * tz; let s0 = floor(bx / 14.0); let x = bx - s0 * 14.0; let hs = hash2(vec2(s0, floor(seed * 97.0)));
    let slat = band(bx / 0.16, 0.0, 0.32, e / 0.16) * fine; let pan = clamp(band(bx / 1.6, 0.0, 0.010, e / 1.6) + band(by / 1.2, 0.0, 0.012, e / 1.2), 0.0, 1.0);
    var wall = select(select(vec3(0.70, 0.68, 0.64) * (1.0 - 0.25 * pan), vec3(0.42, 0.39, 0.35) * (0.86 + 0.25 * fbm(vec2(bx, by) * 0.7)) * (1.0 - 0.45 * pan), k0 > 0.34), mix(vec3(0.40, 0.25, 0.14), vec3(0.24, 0.17, 0.12), step(0.5, hs.y)) * (1.0 - 0.72 * slat) * (0.85 + 0.3 * hash1(vec2(floor(bx / 0.16), 3.0))), k0 > 0.67);
    let lift = band(x / 1.75, 0.18, 0.82, e / 1.75) * step(x, 5.25); let gate = lift * stripe(by, 0.0, 2.25, e); wall = mix(wall, vec3(0.50, 0.50, 0.49) * (0.75 + 0.35 * by / 2.25) * (1.0 - 0.7 * band(x / 1.75, 0.495, 0.505, e / 1.75)), gate); wall = mix(wall, vec3(0.10), (band(x / 1.75, 0.13, 0.87, e / 1.75) * step(x, 5.25) * stripe(by, 0.0, 2.36, e) - gate) * fine);
    lum += 6.0 * stripe(x - floor(x / 1.75) * 1.75, 0.10, 0.16, e) * stripe(by, 1.25, 1.33, e) * step(x, 5.25) * fine; let art = stripe(x, 7.4, 12.2, e) * stripe(by, 1.55, 2.75, e) * step(0.35, hs.x); let hue = pick(vec3(0.10, 0.18, 0.26), vec3(0.62, 0.42, 0.16), vec3(0.55, 0.52, 0.46), vec3(0.30, 0.09, 0.07), hs.y); wall = mix(wall, mix(hue, hue.brg, smoothstep(0.35, 0.65, fbm(vec2(bx, by) * 1.1 + hs * 40.0))), art); lum += 0.5 * art;
    let desk = stripe(x, 8.0, 11.6, e) * stripe(by, 0.0, 1.08, e); wall = mix(wall, select(vec3(0.50, 0.47, 0.43), vec3(0.12, 0.115, 0.11), hs.y > 0.5) * (1.0 - 0.4 * step(1.02, by)), desk); lum += 2.2 * desk * stripe(by, 0.06, 0.12, e) * warm; lum += 0.45 * smoothstep(1.2, 0.0, H - by) * (1.0 - gate);
    var c = wall;
    if t == tf { let g = fract(h.xz / 1.2); let j = max(step(g.x, 0.012), step(g.y, 0.012)) * fine; let fr = 0.10 + 0.55 * pow(1.0 - clamp(-d.y / length(d), 0.0, 1.0), 4.0); c = mix(select(vec3(0.46, 0.44, 0.41), vec3(0.20, 0.195, 0.19), k0 < 0.34) * (0.88 + 0.2 * hash1(floor(h.xz / 1.2))) * (1.0 - 0.4 * j), wall * 1.1, fr); lum = mix(0.9, lum, fr); }
    if t == tc { let g = abs(fract(h.xz / vec2(2.4, 2.1)) - 0.5) * vec2(2.4, 2.1); let spot = 1.0 - smoothstep(0.07, 0.07 + e * 2.0, length(g)); let cove = stripe(h.z, D - 0.9, D - 0.6, e * 2.0); c = vec3(0.66, 0.65, 0.63); lum = 0.62 + (4.0 * spot * fine + 0.12 * (1.0 - fine)) + 2.4 * cove; }
    var o = vec4(c, lum * (1.0 - 0.22 * clamp(h.z / D, 0.0, 1.0)));
    // 앞에 선 것: 기둥(5 m 안), 긴 의자(3 m), 화분(1.6 m)
    let p5 = vec2(u, y) + d.xy * (5.0 / dz); if 5.0 / dz < t { let a = (fract(p5.x / 8.4 + hs.x * 0.0) - 0.5) * 8.4; let q = abs(a) / 0.42; if q < 1.0 && p5.y > 0.0 { o = vec4(vec3(0.62, 0.60, 0.57) * (0.55 + 0.45 * sqrt(1.0 - q * q)) * (1.0 - 0.3 * step(p5.y, 0.12)), 0.92); } }
    let p3 = vec2(u, y) + d.xy * (3.0 / dz); if 3.0 / dz < t { let id = floor(p3.x / 5.6); let a = (fract(p3.x / 5.6) - 0.5) * 5.6; if hash1(vec2(id, seed * 31.0)) > 0.42 && abs(a) < 0.95 && p3.y > 0.0 { let back = step(p3.y, 0.80) * step(0.38, p3.y); let seat = step(p3.y, 0.42) * step(0.12, p3.y); let leg = step(p3.y, 0.12) * step(0.80, abs(a)) * step(abs(a), 0.86); if back + seat + leg > 0.0 { o = vec4(pick(vec3(0.10, 0.105, 0.115), vec3(0.32, 0.26, 0.20), vec3(0.14, 0.19, 0.18), vec3(0.34, 0.33, 0.31), hash1(vec2(id, 7.0))) * select(1.0, 0.75, back > 0.0) * (1.0 - 0.3 * step(abs(abs(a) - 0.32), 0.012)), 0.9); } } }
    let p1 = vec2(u, y) + d.xy * (1.6 / dz); if 1.6 / dz < t { let id = floor(p1.x / 4.9); let a = (fract(p1.x / 4.9) - 0.5) * 4.9; let hh = hash2(vec2(id, floor(seed * 53.0))); if hh.x > 0.45 && p1.y > 0.0 {
        let tall = 1.5 + 0.7 * hh.y; let pot = step(p1.y, 0.46) * step(abs(a), 0.17 + 0.05 * p1.y); let r_ = length(vec2(a / 0.52, (p1.y - tall * 0.68) / (tall * 0.36))); let lf = step(r_ + 0.75 * (vnoise(vec2(a * 9.0 + hh.x * 30.0, p1.y * 7.0)) - 0.35), 0.86) * step(0.30, vnoise(vec2(a * 21.0 + p1.y * 9.0, p1.y * 17.0 - a * 11.0) + hh * 9.0)); let stem = step(abs(a), 0.018) * step(p1.y, tall * 0.6);
        if lf > 0.0 { o = vec4(vec3(0.075, 0.135, 0.045) * (0.6 + 0.9 * vnoise(vec2(a * 13.0, p1.y * 13.0))), 0.9); } else if pot > 0.0 { o = vec4(select(vec3(0.55, 0.53, 0.50), vec3(0.09), hh.y > 0.5), 0.9); } else if stem > 0.0 { o = vec4(vec3(0.14, 0.10, 0.06), 0.8); } } }
    return o;
}
// 점포 안: 벽을 따라 늘어선 진열장과 물건, 가운데 진열대, 밝은 바닥
fn shelves(rm: Room, size: vec2<f32>, cc: vec2<f32>, r: vec2<f32>, fw: f32) -> vec3<f32> {
    let h = rm.at; let y = h.y; if rm.face == 2 { if y > 1.0 { return rm.col; } let g = fract(h.xz / 0.6); return mix(vec3(0.56, 0.54, 0.50), vec3(0.62, 0.45, 0.28), step(0.5, r.x)) * (1.0 - 0.18 * max(step(g.x, 0.03), step(g.y, 0.03))); }
    let a = select(h.x, h.z + 20.0 * step(size.x * 0.5, h.x), rm.face == 1); let wallc = mix(vec3(0.80, 0.77, 0.70), mix(vec3(0.62, 0.70, 0.72), vec3(0.72, 0.56, 0.44), r.x), step(0.4, r.y));
    let unit = floor(a / 1.2); let has = step(0.22, hash1(vec2(unit, cc.x + 3.0))); if y > 2.05 || has < 0.5 { return wallc * (1.0 - 0.35 * step(abs(y - 2.05), 0.03) * has); }
    let row = floor(y / 0.38); let fy = fract(y / 0.38); let wide = 0.09 + 0.16 * hash1(vec2(row + unit * 7.0, cc.x)); let col = floor(a / wide); let k = vec2(col + cc.x * 13.0, row + unit * 5.0);
    let tall = 0.45 + 0.42 * hash1(k + 2.0); let on = step(fy, tall) * step(0.12, hash1(k + 9.0)) * step(0.06, fract(a / wide)); let hue = vec3(hash1(k), hash1(k * 1.3 + 1.0), hash1(k * 1.7 + 5.0));
    let thing = mix(vec3(dot(hue, vec3(0.33))), hue, 0.72) * mix(vec3(0.62, 0.50, 0.38), vec3(0.66, 0.64, 0.60), hash1(k + 4.0)) * (0.30 + 0.62 * hash1(k + 6.0)); let back = wallc * (0.42 + 0.35 * fy);
    let one = mix(back, clamp(thing, vec3(0.02), vec3(0.9)), on); let board = step(0.93, fy); let fine = 1.0 - smoothstep(0.05, 0.16, fw);
    return mix(vec3(0.42, 0.39, 0.35), mix(one, vec3(0.78, 0.76, 0.72), board), fine);
}
// 미용실: 벽을 따라 늘어선 거울과 의자, 밝은 띠조명
fn salon(rm: Room, size: vec2<f32>, r: vec2<f32>, fw: f32) -> vec3<f32> {
    let h = rm.at; if rm.face == 2 { return select(vec3(0.46, 0.44, 0.42), rm.col, h.y > 1.0); }
    let a = select(h.x, h.z, rm.face == 1); let e = max(fw, 0.004); let x = abs(fract(a / 1.35) - 0.5) * 1.35; let wallc = mix(vec3(0.84, 0.82, 0.79), vec3(0.50, 0.42, 0.36), step(0.6, r.x));
    var c = wallc; let m = stripe(x, -1.0, 0.34, e) * stripe(h.y, 0.95, 2.05, e); let rim = stripe(x, -1.0, 0.39, e) * stripe(h.y, 0.90, 2.10, e);
    c = mix(c, vec3(1.0, 0.95, 0.86), rim); c = mix(c, vec3(0.36, 0.40, 0.42) * (0.7 + 0.5 * h.y / 2.0), m); c = mix(c, vec3(0.55, 0.40, 0.28), stripe(h.y, 0.80, 0.86, e) * stripe(x, -1.0, 0.42, e));
    return mix(c, vec3(0.05), stripe(x, -1.0, 0.27, e) * stripe(h.y, 0.42, 1.05, e) + stripe(x, -1.0, 0.04, e) * stripe(h.y, 0.0, 0.42, e));
}
// 가게 안: 진열장, 카페, 식당, 옷가게, 밝은 상담실. 방 상자에 가구가 놓인 얇은 면을 앞뒤로 겹쳐 깊이를 낸다. a는 스스로 밝은 정도
fn store_in(p: vec2<f32>, d: vec3<f32>, rm: Room, size: vec2<f32>, cc: vec2<f32>, r: vec2<f32>, fw: f32, trade: i32) -> vec4<f32> {
    // 간판의 업종: 1 식료품 2 카페 3 빵집 4 식당 5 옷 6 약국 7 상담실 8 술집 9 미용실 10 전자 11 잡화 12 빈 점포, 13 시트지를 붙인 유리, 0은 모름
    var k = hash1(cc * 2.7 + 21.0);
    if trade == 12 || trade == 13 { return vec4(select(rm.col, vec3(0.30, 0.29, 0.28), rm.face == 2) * 0.5, 0.35); }
    if trade == 1 || trade == 6 || trade == 11 { k = 0.1; } else if trade == 2 || trade == 3 { k = 0.4; } else if trade == 4 || trade == 8 { k = 0.7; } else if trade == 5 { k = 0.85; } else if trade > 0 { k = 0.95; }
    if trade == 9 { return vec4(salon(rm, size, r, fw), 1.0); }
    if k < 0.26 { return vec4(shelves(rm, size, cc, r, fw) * select(1.0, 1.3, trade == 1 || trade == 6), 1.0); }
    let h = rm.at; let y = h.y; let fine = 1.0 - smoothstep(0.03, 0.12, fw); let e = max(fw, 0.004); var c = rm.col; var lum = 1.0;
    let cafe = k < 0.56; let food = k < 0.80; let wear = k < 0.90; let a = select(h.x, h.z + 20.0, rm.face == 1);
    let wood = mix(vec3(0.34, 0.21, 0.12), vec3(0.52, 0.37, 0.24), r.x) * (0.86 + 0.24 * hash1(vec2(floor(a / 0.14), 5.0)));
    if rm.face == 2 { if y > 1.0 { return vec4(rm.col * select(1.0, 0.45, cafe), 1.0); } let g = fract(h.xz / 0.6); c = select(vec3(0.58, 0.56, 0.52), wood, food) * (1.0 - 0.18 * max(step(g.x, 0.03), step(g.y, 0.03))); }
    else if cafe {
        let brick = 1.0 - 0.35 * max(band(y / 0.075, 0.0, 0.14, e / 0.075), 0.0) * fine; c = mix(vec3(0.62, 0.58, 0.52), vec3(0.42, 0.22, 0.15), step(0.5, r.y)) * brick;
        if rm.face == 0 {
            let m = stripe(y, 1.95, 2.55, e) * band(h.x / size.x, 0.12, 0.88, e / size.x); let col = floor(h.x / 0.62); let ln = band(y / 0.075, 0.3, 0.62, e / 0.075) * step(fract(h.x / 0.62), 0.25 + 0.6 * hash1(vec2(col, floor(y / 0.075)))) * step(0.08, fract(h.x / 0.62));
            c = mix(c, mix(vec3(0.035), vec3(0.85, 0.82, 0.74), ln * fine), m); lum = 1.0 + 0.6 * m;
            let sh = stripe(y, 1.25, 1.85, e); let cup = step(fract(y / 0.30), 0.55) * step(0.3, hash1(vec2(floor(h.x / 0.13), floor(y / 0.30)))) * step(0.15, fract(h.x / 0.13)); c = mix(c, mix(vec3(0.16, 0.10, 0.07), mix(vec3(0.75, 0.72, 0.66), vec3(0.55, 0.33, 0.18), hash1(vec2(floor(h.x / 0.13), 2.0))), cup * fine), sh * 0.9);
        }
    } else if food {
        c = mix(mix(vec3(0.80, 0.75, 0.62), vec3(0.72, 0.70, 0.66), step(0.5, r.y)), wood, stripe(y, 0.0, 1.05, e)); let q = vec2(a / 0.52, (y - 1.35) / 0.86); let id = floor(q); let f = fract(q);
        if id.y == 0.0 && hash1(id + cc) > 0.35 { let paper = step(0.10, f.x) * step(f.x, 0.86) * step(0.06, f.y) * step(f.y, 0.92); let hue = pick(vec3(0.86, 0.74, 0.20), vec3(0.88, 0.85, 0.78), vec3(0.74, 0.14, 0.10), vec3(0.90, 0.60, 0.24), hash1(id * 3.0 + cc)); let ink = band(f.y * 6.0, 0.35, 0.65, e * 7.0) * step(0.2, f.x) * step(f.x, 0.76); c = mix(c, hue * (1.0 - 0.7 * ink * fine), paper); }
    } else if wear {
        c = vec3(0.78, 0.76, 0.73); let rail = stripe(y, 0.75, 1.72, e); let w0 = floor(a / 0.045); let g = hash1(vec2(w0, cc.x)); let hue = pick(vec3(0.08, 0.09, 0.12), vec3(0.72, 0.68, 0.60), vec3(0.24, 0.30, 0.42), vec3(0.46, 0.30, 0.22), hash1(vec2(floor(a / 0.5), cc.x + 2.0))) * (0.6 + 0.8 * g);
        c = mix(c, mix(vec3(0.30), hue, fine), rail * step(0.95 - 0.35 * hash1(vec2(floor(a / 0.5), 8.0)), y) * step(0.18, hash1(vec2(floor(a / 1.5), cc.y + 4.0))));
    } else {
        // 전자 매장과 상담실: 벽에 줄지은 빛 광고판, 선반 진열장, 나무 벽
        let hue = pick(vec3(0.20, 0.44, 0.62), vec3(0.24, 0.52, 0.40), vec3(0.72, 0.36, 0.24), vec3(0.50, 0.42, 0.62), r.x); c = mix(vec3(0.70, 0.70, 0.69), wood * 1.1, step(0.5, r.y) * stripe(y, 0.0, 1.15, e));
        let pu = a / 1.25; let pi = floor(pu); let pf = fract(pu); let ph = hash2(vec2(pi, cc.x)); let ad = stripe(pf, 0.10, 0.90, e / 1.25) * stripe(y, 1.30, 2.35, e) * step(0.22, ph.x);
        let art = mix(mix(hue, vec3(0.92, 0.91, 0.88), step(0.55, ph.y)), hue * 0.35, smoothstep(0.30, 0.18, length(vec2(pf - 0.35 - 0.3 * ph.x, (y - 1.75) * 0.8)))); let ln = band(y / 0.11, 0.3, 0.6, e / 0.11) * stripe(y, 1.36, 1.62, e) * stripe(pf, 0.18, 0.5 + 0.3 * ph.y, e); c = mix(c, mix(art, vec3(0.05), ln * fine), ad); lum = mix(lum, 1.5, ad);
        let box_ = stripe(y, 0.35, 1.05, e) * stripe(pf, 0.05, 0.95, e) * f32(rm.face == 0); let it = hash2(floor(vec2(a / 0.16, y / 0.235))); c = mix(c, mix(vec3(0.16), vec3(it.x, hash1(it * 9.0), it.y) * 0.6 + 0.1, step(0.35, it.y) * step(fract(y / 0.235), 0.7) * step(0.15, fract(a / 0.16)) * fine), box_);
    }
    // 앞뒤로 놓인 가구: 가까운 면이 먼저 보인다
    for (var i = 2; i >= 0; i--) {
        let z = 1.15 + 1.55 * f32(i); if z > h.z { continue; } let q = p + d.xy * z / d.z; if q.x < 0.0 || q.x > size.x || q.y < 0.0 || q.y > size.y { continue; }
        if (!cafe && food) || (cafe && i < 2) {
            let u = q.x / 1.45 + 0.5 * f32(i) + r.x; let id = floor(u); if hash1(vec2(id, cc.x + f32(i))) < 0.2 { continue; } let x = abs(fract(u) - 0.5) * 1.45;
            let top = stripe(x, -1.0, 0.36, e) * stripe(q.y, 0.70, 0.745, e); let leg = stripe(x, -1.0, 0.03, e) * stripe(q.y, 0.0, 0.70, e); let seat = stripe(x, 0.44, 0.64, e) * stripe(q.y, 0.40, 0.46, e) + stripe(x, 0.60, 0.64, e) * stripe(q.y, 0.0, 0.92, e) + stripe(x, 0.45, 0.48, e) * stripe(q.y, 0.0, 0.42, e);
            let ware = (1.0 - step(0.5, abs(x - 0.18) / 0.05)) * stripe(q.y, 0.745, 0.90, e); c = mix(c, vec3(0.20, 0.14, 0.10), clamp(leg + seat, 0.0, 1.0)); c = mix(c, wood * 1.15, top); c = mix(c, vec3(0.70, 0.30, 0.20), ware * 0.8);
        } else if cafe || k >= 0.90 { // 계산대
            let on = stripe(q.x, size.x * 0.14, size.x * 0.86, e) * f32(i == 2); c = mix(c, select(vec3(0.80), wood * 0.8, cafe) * (0.8 + 0.2 * step(0.06, fract(q.x / 0.7))), on * stripe(q.y, 0.0, 1.0, e)); c = mix(c, vec3(0.86, 0.85, 0.82), on * stripe(q.y, 1.0, 1.05, e));
            c = mix(c, vec3(0.05), on * stripe(abs(q.x - size.x * 0.62), -1.0, 0.17, e) * stripe(q.y, 1.05, 1.33, e));
        }
        // 손님과 점원: 서거나 앉은 사람의 어렴풋한 모습 (얼굴은 없다)
        { let hu = q.x / 1.7 + 0.37 * f32(i) + r.y * 3.0; let hh = hash2(vec2(floor(hu), cc.x * 1.7 + f32(i) * 5.0 + cc.y)); if hh.x < 0.42 { let sit = select(0.0, 0.42, food && i < 2); let x = (fract(hu) - 0.5) * 1.7 + (hh.y - 0.5) * 0.7; let y2 = q.y + sit; let tall = 1.56 + 0.16 * hh.y;
            let head = 1.0 - smoothstep(0.095, 0.095 + e, length(vec2(x, (y2 - tall) * 0.82))); let wide = 0.215 * smoothstep(tall - 0.13, tall - 0.26, y2) * mix(1.0, 0.78, smoothstep(1.0, 0.55, y2)); let body = (1.0 - smoothstep(wide, wide + e, abs(x + 0.02 * sin(y2 * 5.0)))) * step(y2, tall - 0.13) * step(0.02, q.y);
            let coat = pick(vec3(0.045, 0.048, 0.055), vec3(0.50, 0.46, 0.40), vec3(0.10, 0.14, 0.24), vec3(0.30, 0.20, 0.14), fract(hh.y * 7.0)); c = mix(c, mix(coat, vec3(0.05, 0.055, 0.07), step(y2, 0.86)) * (0.75 + 0.35 * smoothstep(-0.2, 0.2, x)), body); c = mix(c, mix(vec3(0.035, 0.028, 0.024), vec3(0.44, 0.30, 0.22), step(x * (hh.y - 0.5), 0.004) * step(y2, tall + 0.02)), head); lum = mix(lum, 1.0, max(head, body)); } }
        if cafe || (food && r.y > 0.4) { // 매단 등
            let u = q.x / 1.1; let x = (fract(u) - 0.5) * 1.1; let l = length(vec2(x, (q.y - 2.22) * 1.3)); c = mix(c, vec3(0.03), stripe(abs(x), -1.0, 0.008, e) * stripe(q.y, 2.22, 3.2, e)); let on = smoothstep(0.12 + e, 0.12 - e, l); c = mix(c, vec3(1.0, 0.82, 0.55), on); lum = mix(lum, 5.0, on); lum += 0.5 * exp(-l * 3.0);
        }
    }
    return vec4(c, lum);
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
    // 양식 번호와 정확한 벽 길이·높이
    let pack = vin.uv_b.x; let id = i32(floor(pack + 1e-4));
    var st = style(select(id, 37 + raw - 14, special));
    if st.pat == 5 && v / max(vin.uv_b.y, 1.0) > 0.711 { st.pat = 1; st.x0 = 0.03; st.x1 = 0.97; st.y0 = 0.0; st.y1 = 1.0; st.dep = 0.08; st.s0 = 0.72; st.s1 = 0.99; st.acc = vec3(0.10, 0.13, 0.15); st.wall = vec3(0.42, 0.44, 0.45); st.glass = vec3(0.030, 0.050, 0.062); st.mirror = 0.6; }
    // 주택 양식이어도 가게가 든 앞면 1층은 유리 가게로 (city.rs의 layout과 같은 규칙)
    if part == 1 && st.gtype == 0 { st.gtype = 1; st.gf = 3.4; }
    // 같은 양식이라도 건물마다 창의 폭과 살, 창틀 색이 다르다. 이름난 건물은 표에 적은 대로 둔다
    let plain = !special && kind <= 5 && kind != 3 && (id < 37 || id > 76);
    if plain { let jh = hash2(vec2(seed * 173.0 + 5.0, s2 * 61.0)); if st.x0 > 0.02 && st.x1 < 0.98 && kind != 4 { let j = (jh.x - 0.45) * 0.15; st.x0 = clamp(st.x0 + j, 0.035, 0.40); st.x1 = clamp(st.x1 - j, 0.60, 0.965); }
        if kind <= 2 { st.nx = clamp(st.nx + floor(jh.y * 3.0) - 1.0, 1.0, 5.0); if jh.x > 0.35 { st.frame = pick(vec3(0.60, 0.60, 0.585), vec3(0.070, 0.070, 0.075), vec3(0.150, 0.080, 0.042), vec3(0.36, 0.37, 0.38), fract(jh.y * 7.3)); } } }
    if id == 0 || plain || kind == 3 || kind == 10 { let bk = st.layer == 6 || st.layer == 8; st.wall = faded(st.wall, select(0.60, mix(0.72, 0.46, smoothstep(0.55, 0.85, st.wall.g / max(st.wall.r, 0.01))), bk)) * select(1.0, 1.15, bk); st.acc = faded(st.acc, 0.70); st.two = faded(st.two, 0.74); st.frame = faded(st.frame, 0.74); }
    var s = surf(st.wall, st.rough, N);
    let vert = abs(N.y) < 0.6;
    let grime = 0.86 + 0.22 * fbm(vec2(u * 0.35 + seed * 50.0, v * 0.07));
    if raw == 21 { // 실외기: 앞은 팬과 격자, 옆은 흰 철판과 물때
        var c = vec3(0.60, 0.59, 0.55) * (0.72 + 0.4 * fbm(vec2(u * 4.0 + seed * 30.0, v * 2.0)));
        if part == 0 { let q = vec2(u + 0.12, v - 0.30); let l = length(q); let ring = band(l / 0.03, 0.0, 0.4, fu / 0.03) * step(l, 0.24); let hub = step(l, 0.05); let hole = step(l, 0.25);
            c = mix(c, vec3(0.045), hole * 0.92); c = mix(c, vec3(0.42), max(ring, hub) * (1.0 - smoothstep(0.02, 0.06, fu))); let ln = band((v - 0.08) / 0.05, 0.0, 0.3, fv / 0.05) * step(0.22, u); c *= 1.0 - 0.45 * ln; }
        s = surf(c, 0.55, N); s.glow = c * street_glow(w, 4.0) * 0.5; return shade(vin, front, weather(s, w, gp, N.y, 0.0, N));
    }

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
        s.glow = vec3(0.90, 0.95, 1.0) * w.lamps * (holes * on * mix(dot_ * 90.0, 13.0, far_) * 0.8 * (1.0 - seam) + (1.0 - 0.6 * seam) * 0.35) + vec3(1.0, 0.86, 0.64) * w.lamps * (1.0 - 0.6 * seam) * 17.0 * exp(-max(min(v, 80.0 - v), 0.0) / 6.0) * (0.65 + 0.35 * sin(u / 7.0)); // 발치를 비추는 등
        return shade(vin, front, weather(s, w, gp, N.y, -0.4, N));
    }
    if raw == 18 || raw == 19 { // 다듬은 돌
        let rh = select(0.62, 1.4, raw == 19); let row = floor(v / rh); let rl = select(1.35, 2.6, raw == 19);
        let q = vec2(u / rl + 0.5 * (row % 2.0) + 0.3 * hash1(vec2(row, 7.0)), v / rh); let e = vec2(fu / rl, fv / rh); let h = hash1(vec2(floor(q.x), row));
        let joint = clamp(band(q.x, 0.0, 0.02, e.x) + band(q.y, 0.0, 0.04, e.y), 0.0, 1.0);
        let slab_ = raw == 18 && part == 1; var c = select(mix(vec3(0.335, 0.325, 0.30) * mix(0.62, 1.0, smoothstep(0.24, 0.42, seed)), mix(vec3(0.56, 0.525, 0.455), vec3(0.385, 0.365, 0.330), step(0.97, seed)), smoothstep(0.45, 0.92, seed)), vec3(0.56, 0.54, 0.50), raw == 19) * (0.80 + 0.32 * h) * grime * (1.0 - 0.45 * joint);
        if raw == 18 && !slab_ { let fq = max(vec2(fu, fv), vec2(1e-4)); let fine_ = mix(1.0, 1.55, step(0.97, seed)); let m = courses(vec2(u, v) * fine_, fq * fine_, c / ((0.80 + 0.32 * h) * grime * (1.0 - 0.45 * joint)) * 1.12, 1.0 - smoothstep(0.30, 0.80, seed), 1.0 - smoothstep(0.012, 0.07, max(fq.x, fq.y)), select(0.0, 1.0, vert)); c = mix(m.c, vec3(dot(m.c, vec3(0.33))) * vec3(0.50, 0.46, 0.40), clamp(m.soot, 0.0, 0.75));
            let T = normalize(vec3(N.z, 0.0, -N.x) + vec3(1e-5, 0.0, 0.0)); s = surf(c, m.rough, normalize(N + T * m.n.x - cross(N, T) * m.n.y)); s.glow = c * vec3(1.0, 0.72, 0.42) * 14.0 * w.lamps * exp(-max(v, 0.0) / mix(14.0, 5.0, step(0.97, seed))) * mix(0.6, 0.20, step(0.97, seed)); return shade(vin, front, weather(s, w, vec2(u, v), N.y, 0.0, N)); }
        if slab_ { let j2 = band(u / 2.4, 0.0, 0.008, fu / 2.4); c = vec3(0.43, 0.42, 0.395) * (0.55 + seed) * (0.90 + 0.14 * hash1(vec2(floor(u / 2.4), 3.0))) * grime * (1.0 - 0.4 * j2); }
        let sc = scan(9, vec2(u, v), 1.2); let sp = scan(26, vec2(u, v), 3.1); let gr = stains(vec2(u / 4.4 + seed * 7.0, -v / 5.6), vec2(fu / 4.4, 0.0), vec2(0.0, fv / 5.6)); c *= sc.c * mix(vec3(1.0), sp.c, 0.45) * (1.0 - select(0.0, 0.30, vert) * gr.g); let T = normalize(vec3(N.z, 0.0, -N.x) + vec3(1e-5, 0.0, 0.0)); let nn = normalize(N + T * (sc.n.x * 0.35 + sp.n.x * 0.3) - cross(N, T) * (sc.n.y * 0.35 + sp.n.y * 0.3));
        if raw == 19 { let wn_ = band(u / 6.4, 0.30, 0.70, fu / 6.4) * band((v - 4.0) / 5.6, 0.16, 0.86, fv / 5.6); c = mix(c, vec3(0.05, 0.055, 0.06), wn_); s.glow = vec3(1.0, 0.84, 0.6) * wn_ * 16.0 * w.night * step(0.5, h); }
        let gl = s.glow; s = surf(c, 0.86, nn); s.glow = gl + c * vec3(1.0, 0.80, 0.55) * 14.0 * w.lamps * exp(-max(v, 0.0) / 14.0);
        return shade(vin, front, weather(s, w, vec2(u, v), N.y, 0.0, N));
    }
    if raw == 20 { return hanok(vin, front, w, N, part, vec2(u, v), vec2(fu, fv), L, H / 20.0, seed); }
    if part == 3 { // 지붕
        if kind == 9 || (kind == 2 && abs(N.y) < 0.985) {
            // 기와: 물매 방향으로 골이 진다
            let g = u / 0.30; let wx = fu / 0.30;
            let ridge = band(g, 0.22, 0.66, wx); let row = band(v / 0.34, 0.0, 0.12, fv / 0.34);
            var c = pick(vec3(0.21, 0.105, 0.080), vec3(0.10, 0.12, 0.15), vec3(0.16, 0.20, 0.17), vec3(0.17, 0.10, 0.085), s2);
            c *= 0.62 + 0.55 * ridge; c *= 1.0 - row * 0.3; c *= 0.8 + 0.4 * fbm(gp * 0.8);
            s = surf(c, 0.72, N);
        } else {
            // 옥상 방수 도장: 새것은 초록, 해가 지날수록 잿빛으로 바랜다. 나머지는 콘크리트, 우레탄, 붉은 기와빛 (항공 사진의 비율)
            let ro = select(select(9.0, s2 * 1.6, kind == 7), s2, kind <= 2); let worn = fract(seed * 17.3);
            var c = vec3(0.30, 0.295, 0.28) * (0.62 + 0.75 * seed);
            if ro < 0.34 { c = mix(vec3(0.085, 0.172, 0.115), vec3(0.195, 0.222, 0.192), sqrt(worn)) * (0.75 + 0.45 * seed); }
            else if ro < 0.44 { c = vec3(0.215, 0.115, 0.085) * (0.7 + 0.6 * worn); } else if ro < 0.50 { c = vec3(0.15, 0.20, 0.27) * (0.7 + 0.6 * worn); } else if ro < 0.62 { c = vec3(0.50, 0.50, 0.485) * (0.75 + 0.35 * worn); } else if ro < 0.74 { c = vec3(0.145, 0.15, 0.15) * (0.8 + 0.6 * worn); }
            if kind == 6 { c = pick(vec3(0.16, 0.28, 0.42), vec3(0.46, 0.47, 0.47), vec3(0.42, 0.20, 0.15), vec3(0.24, 0.36, 0.30), s2); c *= 0.85 + 0.25 * band(gp.x / 0.8, 0.0, 0.5, fwidth(gp.x) / 0.8); }
            if kind == 11 { c = vec3(0.70, 0.74, 0.74); }
            if kind == 12 { c = vec3(0.45, 0.47, 0.48); }
            c *= mix(vec3(1.0), tex(7, gp * 0.16), 0.55) * (0.72 + 0.5 * fbm(gp * 0.17 + seed * 40.0));
            // 사람이 발라 덧칠한 결, 물이 고였다 마른 테, 벗겨져 드러난 콘크리트
            let near_ = 1.0 - smoothstep(60.0, 180.0, length(vin.world_position.xyz - view.world_position)); var rr = 0.86;
            if kind != 6 && kind != 11 && kind != 12 { let pd = fbm(gp * 0.33 + seed * 17.0); let pool = smoothstep(0.52, 0.60, pd); let ringed = smoothstep(0.50, 0.545, pd) * (1.0 - smoothstep(0.545, 0.60, pd)); c *= 0.84 * (1.0 - 0.20 * pool) * (1.0 - 0.22 * ringed * near_);
                let lap = vnoise(vec2(gp.x * 0.35 + seed * 9.0, floor(gp.y / 0.9 + seed * 5.0) * 7.3)); c *= 1.0 + 0.16 * (lap - 0.5) * near_; let peel = smoothstep(0.70, 0.78, fbm(gp * 1.7 + seed * 61.0) * 0.8 + 0.2 * fbm(gp * 7.0) + 0.05 * worn) * smoothstep(0.45, 0.8, worn); if ro < 0.50 { c = mix(c, vec3(0.235, 0.230, 0.215) * 0.9, peel * 0.55); } rr = mix(0.80, 0.62, pool); }
            let b = bump(7, gp * 0.16);
            s = surf(c, rr, ground_normal(N, b.xy, 0.4));
        }
        s.glow = s.base * street_glow(w, 9.0) * 0.4;
        return shade(vin, front, weather(s, w, gp, N.y, 0.35, N));
    }
    if part == 4 && !special { // 옥탑과 기계실: 건물마다 칠이 다르고 빗물 자국이 흐른다. 한쪽에 철문, 다른 쪽에 환기창
        let pk = fract(seed * 53.7) * select(0.79, 1.0, kind <= 2); var c = pick(vec3(0.47, 0.455, 0.42), vec3(0.335, 0.33, 0.315), vec3(0.43, 0.405, 0.36), vec3(0.40, 0.415, 0.40), pk); var rgh = 0.86; let du = dpdx(vec2(u, v)); let dv = dpdy(vec2(u, v));
        if st.mot > 0 { c = select(st.wall, st.two * 1.05, vin.uv_b.y < 0.0) * (0.92 + 0.12 * vnoise(vec2(u, v) * 0.7)) * mix(vec3(1.0), texg(5, vec2(u, -v) * 0.35, du * vec2(1.0, -1.0) * 0.35, dv * vec2(1.0, -1.0) * 0.35), 0.35); }
        else if pk > 0.80 { let q = vec2(u, -v) * 0.55; let bt = texg(6, q, du * vec2(1.0, -1.0) * 0.55, dv * vec2(1.0, -1.0) * 0.55); c = vec3(0.265, 0.155, 0.115) * mix(bt, vec3(dot(bt, vec3(0.3333))), 0.45) * 1.15; } else { c *= mix(vec3(1.0), texg(5, vec2(u, -v) * 0.35, du * vec2(1.0, -1.0) * 0.35, dv * vec2(1.0, -1.0) * 0.35), 0.6); }
        let run = smoothstep(0.42, 0.78, fbm(vec2(u * 2.3 + seed * 40.0, v * 0.16))) * smoothstep(-0.6, 2.4, v); c *= grime * (1.0 - 0.24 * run) * (1.0 - 0.30 * smoothstep(0.45, 0.0, v)); var m = 0.0; var g = 0.0;
        let a = seed * 78.5; let face = dot(N.xz, vec2(cos(a), sin(a))); if vert && L < 4.6 {
            if face > 0.71 { let f = stripe(abs(u - 0.2), -1.0, 0.50, fu) * step(v, 2.06); let d = stripe(abs(u - 0.2), -1.0, 0.44, fu) * step(v, 2.0); c = mix(c, vec3(0.16), f * 0.8); c = mix(c, pick(vec3(0.33, 0.34, 0.34), vec3(0.17, 0.24, 0.30), vec3(0.26, 0.17, 0.12), vec3(0.45, 0.45, 0.43), s2) * (0.8 + 0.3 * vnoise(vec2(u, v) * 3.0)), d); rgh = mix(rgh, 0.45, d); m = 0.3 * d; }
            else if face < -0.71 { let f = stripe(abs(u), -1.0, 0.52, fu) * stripe(v, 1.18, 1.92, fv); let d = stripe(abs(u), -1.0, 0.46, fu) * stripe(v, 1.24, 1.86, fv); c = mix(c, vec3(0.55), f); c = mix(c, vec3(0.045, 0.055, 0.062), d); rgh = mix(rgh, 0.12, d); g = d * step(0.62, s2); }
        } else if vert { let lv = band(v / 0.16, 0.0, 0.5, fv / 0.16); let f = step(abs(fract(u / 3.4 + 0.5) - 0.5), 0.30) * stripe(v, 0.9, 2.5, fv) * step(0.35, s2); c = mix(c, vec3(0.30, 0.31, 0.31) * (0.55 + 0.6 * lv), f); rgh = mix(rgh, 0.5, f); }
        s = surf(c, rgh, N); s.metal = m; s.glow = c * street_glow(w, 9.0) * 0.4 + vec3(1.0, 0.80, 0.55) * g * 30.0 * w.night; return shade(vin, front, weather(s, w, gp, N.y, 0.2, N));
    }
    if part >= 5 { // 금속, 물탱크
        var c = mix(vec3(0.50, 0.52, 0.53), vec3(0.40, 0.41, 0.40), hash1(vec2(seed * 71.0, 2.0))); let run = smoothstep(0.45, 0.80, fbm(vec2(u * 2.1 + seed * 30.0, v * 0.22 + gp.x)));
        if part == 5 && vert && L > 0.9 { let lv = band(v / 0.13, 0.0, 0.42, fv / 0.13); let seam = band(u / 0.92 + 0.5, 0.0, 0.02, fu / 0.92); c *= (0.60 + 0.50 * lv) * (1.0 - 0.5 * seam); } if part == 5 && L < 0.05 { c = vec3(0.045); }
        c *= 1.0 - 0.30 * run; if part == 5 { c = mix(c, vec3(0.26, 0.13, 0.07), 0.55 * smoothstep(0.66, 0.84, fbm(vec2(u * 3.3 + gp.y, v * 0.9)))); }
        if part >= 6 { let pale = 0.25 + 0.45 * hash1(vec2(seed * 33.0, 8.0)); c = mix(select(vec3(0.70, 0.47, 0.06), vec3(0.05, 0.19, 0.44), part == 7), vec3(0.62, 0.60, 0.52), 0.35 * pale + 0.25 * max(N.y, 0.0)) * (1.0 - 0.28 * run) * (0.82 + 0.30 * vnoise(vec2(u * 7.0 + gp.x, v * 2.0))); }
        s = surf(c * grime, 0.45, N); s.metal = select(0.0, 0.6, part == 5);
        return shade(vin, front, weather(s, w, gp, N.y, 0.0, N));
    }

    // --- 벽 ---
    let LL = select(L, fract(pack + 1e-4) * 1024.0, id > 0); let HH = select(H, vin.uv_b.y, vin.uv_b.y > 0.0);
    let tone_ = 0.90 + 0.20 * hash1(vec2(s2 * 91.0, seed * 37.0));
    let T = normalize(vec3(N.z, 0.0, -N.x) + vec3(1e-5, 0.0, 0.0));
    let du = dpdx(vec2(u, v)); let dv = dpdy(vec2(u, v));
    let brick = st.layer == 6 || st.layer == 8;
    if st.layer == 6 { st.scale = 1.06; } // 벽돌 한 켜 67 mm: 열네 켜가 한 장
    var detail = texg(st.layer, vec2(u, -v) * st.scale, du * vec2(1.0, -1.0) * st.scale, dv * vec2(1.0, -1.0) * st.scale);
    let nb = bumpg(st.layer, vec2(u, -v) * st.scale, du * st.scale, dv * st.scale);
    // 벽돌 사진은 이미 붉다: 벽 색에 다시 곱하면 물감처럼 진해진다. 밝기와 벽돌마다의 차이만 쓰고 줄눈은 시멘트 색으로 둔다
    var mortar = 0.0;
    if st.layer == 6 { mortar = 1.0 - clamp((detail.r - detail.b) / max(detail.r, 0.05) / 0.62, 0.0, 1.0); let l6 = dot(detail, vec3(0.30, 0.45, 0.25)); detail = mix(vec3(clamp(l6 / 0.47, 0.45, 1.32)), detail / vec3(0.87, 0.36, 0.28), 0.16); }
    // 가까이에서만 보이는 무늬는 멀어지면 평균색으로 돌아간다
    var wall = st.wall * tone_ * mix(vec3(1.0), detail, select(select(0.55, 0.40, st.layer == 9), 0.9, brick));
    wall = mix(wall, vec3(0.235, 0.225, 0.208) * (0.8 + 0.4 * hash1(vec2(seed * 53.0, 3.0))), mortar * 0.92);
    var wrough = mix(st.rough, clamp(st.rough + (nb.z - 0.5) * 0.5, 0.05, 1.0), 0.6); var wmetal = st.metal;
    var wn = normalize(N + (T * nb.x + vec3(0.0, 1.0, 0.0) * nb.y) * select(0.14, 0.45, brick));
    let clean = clamp(st.metal * 1.3 + st.mirror * 0.4, 0.0, 0.85); // 금속과 유리 건물은 덜 더럽다
    // 가까이에서는 스캔한 겉결을 한 겹 더: 칠한 쇠판, 거친 돌, 미장과 콘크리트
    let near0 = 1.0 - smoothstep(0.012, 0.05, max(length(du), length(dv)));
    if near0 > 0.01 && !brick { let ml = select(select(26, 24, st.layer == 9), 25, st.metal > 0.3); let sc = scang(ml, vec2(u + seed * 31.0, v), select(select(2.6, 1.3, st.layer == 9), 1.7, st.metal > 0.3), du, dv); wall *= mix(vec3(1.0), sc.c, near0 * select(0.55, 0.40, ml == 24)); wrough = clamp(wrough + (sc.r - 0.55) * 0.45 * near0, 0.05, 1.0); wn = normalize(wn + (T * sc.n.x - cross(N, T) * sc.n.y) * near0 * select(0.55, 0.30, st.metal > 0.3)); }
    // 건물 모서리: 칼날 같은 선 대신 살짝 둥글게 빛을 받고, 부딪히고 바랜 자국이 남는다
    let nearc = 1.0 - smoothstep(0.006, 0.030, max(length(du), length(dv)));
    if nearc > 0.0 && id > 0 && part <= 1 {
        let ce = LL * 0.5 - abs(u); let rr = select(0.050, 0.020, brick); let ck = clamp(1.0 - ce / rr, 0.0, 1.0) * nearc; let tk = clamp(1.0 - (HH - v) / rr, 0.0, 1.0) * nearc * step(v, HH);
        wn = normalize(wn + T * sign(u) * ck * ck * 1.0 + vec3(0.0, tk * tk, 0.0));
        let chip = smoothstep(0.11, 0.01, min(ce, max(HH - v, 0.0))) * smoothstep(0.52, 0.74, vnoise(vec2(v * 8.0 + seed * 90.0, u * 17.0)) * 0.6 + 0.4 * vnoise(vec2(v * 31.0, u * 37.0 + s2 * 40.0))) * nearc * (1.0 - clean);
        wall = mix(wall, mix(vec3(dot(wall, vec3(0.33))), vec3(0.36, 0.35, 0.33), 0.55) * 1.05, chip * 0.75); wrough = mix(wrough, 0.95, chip);
    }
    if kind == 6 { let c = band(u / 0.25, 0.0, 0.5, fu / 0.25); wall *= 0.82 + 0.3 * c; }

    if vert && id > 0 && LL > 3.5 { let e1 = LL * 0.5 - abs(u); let e2 = HH - v; let wob = 0.030 + 0.030 * vnoise(vec2(v * 7.0 + u * 7.0, seed * 60.0)); let nr = 1.0 - smoothstep(0.012, 0.045, max(fu, fv)); let k1 = (1.0 - smoothstep(0.0, wob, e1)) * nr; let k2 = (1.0 - smoothstep(0.0, wob, e2)) * nr;
        wn = normalize(wn + T * sign(u) * k1 * 0.85 + vec3(0.0, k2 * 0.85, 0.0)); let worn_ = max(k1, k2) * (1.0 - st.metal); wall = mix(wall, wall * 1.12 + vec3(0.030, 0.029, 0.027), worn_ * 0.8); wrough = mix(wrough, 0.9, worn_ * 0.5); }
    // 층과 칸 나누기: city.rs 의 layout()과 같은 식
    let big = HH > 14.0; let top = min(st.top, HH * 0.2); let gfh = min(st.gf, HH - 0.25);
    let up_ = HH - top - gfh; var nf = floor(up_ / st.fh + 0.5); if gfh <= 0.0 { nf = max(nf, 1.0); } let fh = max(up_ / max(nf, 1.0), 1.8);
    let room_ = LL - 2.0 * st.ends; let shut = room_ < st.cw * 0.8 && st.ends > 0.7; let E = select(st.ends, 0.0, room_ < st.cw * 0.8);
    let W = LL - 2.0 * E; let nc = max(round(W / st.cw), 1.0); let cw = W / nc; let u0 = u + LL * 0.5 - E;
    let x = u0 / cw; let y = (v - gfh) / fh; let wx = fu / cw; let wy = fv / fh; let lod = max(wx, wy);
    let d = normalize(vec3(dot(V, T), V.y, max(-dot(V, N), 0.03)));

    // 아파트 단지: 앞은 베란다 창이 이어지고, 뒤는 계단실 창이나 긴 복도다. 한 집은 서너 칸이고 집 사이에는 벽기둥이 선다
    let apt = (kind == 3 || kind == 10) && st.mot > 0; let rear = apt && N.z < -0.30 && nc > 3.0; let ng = max(round(nc / 3.6), 1.0);
    // 열린 자리(창, 가게, 로비)를 하나의 틀로 다룬다: 칸 크기 size 안에서 lo~hi가 뚫려 있고 dep만큼 들어간다
    var size = vec2(cw, fh); var cell = vec2(floor(x), floor(y)); var pos = vec2(fract(x) * cw, fract(y) * fh); var lo = vec2(st.x0 * cw, st.y0 * fh); var hi = vec2(st.x1 * cw, st.y1 * fh);
    var dep = st.dep; var open = 0.0; var nx = st.nx; var ny = st.ny; var fw = st.fw; var lit = st.lit; var glass = st.glass; var office = st.office > 0.5; var mode = 0; var fcol = st.frame;
    let shop = part == 1; let door_side = hash1(vec2(seed * 91.0, cell.x));
    var free = vec2(st.x0 <= 0.0 && st.x1 >= 1.0, st.y0 <= 0.0 && st.y1 >= 1.0); // 옆이나 위아래로 이어진 창
    var back_door = 0.0; var back_rim = 0.0;
    let hu = floor((cell.x + 0.01) * ng / nc); let first_ = hu > floor((cell.x - 0.99) * ng / nc); let last_ = hu < floor((cell.x + 1.01) * ng / nc); var hall_ = false; var stair_ = false;
    let pier = select(0.0, select(0.26, 0.50, (st.mot & 2) != 0), apt && part <= 1) * (1.0 - smoothstep(0.8, 2.0, wx));
    if apt && part <= 1 && y >= 0.0 && y < nf {
        if first_ { lo.x = max(lo.x, pier); } if last_ { hi.x = min(hi.x, cw - pier); }
        if rear && (st.mot & 1024) != 0 { hall_ = true; free.x = true; lo = vec2(0.0, 0.41 * fh); hi = vec2(cw, 0.965 * fh); dep = 1.30; nx = 1.0; fw = 0.0; }
        else if rear { stair_ = cell.x == floor((hu + 0.5) * nc / ng); let k = 1.0 - smoothstep(1.0, 2.5, wx);
            if stair_ { lo = vec2(mix(0.20, 0.31, k) * cw, 0.05 * fh); hi = vec2(mix(0.80, 0.69, k) * cw, 0.40 * fh); nx = 2.0; dep = 0.16; }
            else { lo = vec2(max(0.16 * cw, lo.x), 0.40 * fh); hi = vec2(min(0.84 * cw, hi.x), 0.86 * fh); nx = 2.0; dep = 0.18; } }
    }
    if part <= 1 && kind != 11 && kind != 12 {
        if v > gfh && y < nf && u0 > 0.0 && u0 < W && !shut {
            if kind == 3 && !apt && nc > 7.0 && abs(fract((cell.x + 0.5) / 6.0) - 0.58) < 0.09 && lod < 0.6 { lo = vec2(0.36 * cw, 0.35 * fh); hi = vec2(0.64 * cw, 0.62 * fh); nx = 1.0; } // 계단실
            open = select(band(x, lo.x / cw, hi.x / cw, wx), 1.0, free.x) * select(band(y, lo.y / fh, hi.y / fh, wy), 1.0, free.y);
            if part == 2 { open = 0.0; }
        } else if v <= gfh && v > 0.0 && st.gtype > 0 {
            let gw = select(select(st.col, 6.4, st.col <= 0.0), 4.6, st.gtype == 1); let n = max(round(LL / gw), 1.0); let sw = LL / n; let sx = (u + LL * 0.5) / sw;
            size = vec2(sw, gfh); cell = vec2(floor(sx), -3.0); pos = vec2(fract(sx) * sw, v); free = vec2(false); mode = st.gtype; lit = 0.9; office = false;
            if mode == 1 && !shop { // 가게 건물의 옆과 뒤: 막힌 벽에 작은 창이나 철문이 드문드문 난다
                let b = hash1(cell + vec2(seed * 57.0, floor(LL))); mode = 0; dep = 0.13; nx = 2.0; ny = 1.0; fw = 0.045; lit = 0.35; let cx = sw * 0.5; lo = vec2(cx, 0.0); hi = lo;
                if b < 0.34 { lo = vec2(cx - 0.62, 1.15); hi = vec2(cx + 0.62, min(2.25, gfh - 0.3)); } else if b < 0.58 { back_door = stripe(pos.x, cx - 0.48, cx + 0.48, fu) * stripe(pos.y, 0.03, 2.08, fv); back_rim = stripe(pos.x, cx - 0.55, cx + 0.55, fu) * stripe(pos.y, 0.0, 2.15, fv) - back_door; } }
            else if mode == 1 { lo = vec2(0.16, 0.06); hi = vec2(sw - 0.16, min(2.78, gfh - 0.3)); dep = 0.30; nx = max(round((sw - 0.3) / 1.5), 1.0); ny = 1.0; fw = 0.055; lit = select(0.45, 0.95, shop); }
            else if mode == 2 { lo = vec2(0.02, 0.05); hi = vec2(sw - 0.02, gfh - 0.45); dep = 0.45; nx = max(round(sw / 1.6), 1.0); ny = max(round(gfh / 3.2), 1.0); fw = 0.06; }
            else { let c = 0.075 * sw + 0.22; lo = vec2(c, 0.0); hi = vec2(sw - c, gfh - 0.7); dep = 1.9; nx = max(round(sw / 1.9), 1.0); ny = max(round(gfh / 3.6), 1.0); fw = 0.065; }
            open = select(0.0, band(sx, lo.x / sw, hi.x / sw, fu / sw) * stripe(v, lo.y, hi.y, fv), hi.x > lo.x);
        }
    }
    if back_door + back_rim > 0.0 { // 칠한 철문: 문틀, 눌러 만든 판 두 장, 손잡이
        let dc = pick(vec3(0.30, 0.32, 0.33), vec3(0.12, 0.20, 0.17), vec3(0.42, 0.41, 0.38), vec3(0.20, 0.13, 0.10), hash1(vec2(seed * 31.0, cell.x))); let dp_ = vec2(pos.x - size.x * 0.5, pos.y);
        let pan = stripe(dp_.x, -0.33, 0.33, fu) * max(stripe(dp_.y, 0.22, 0.92, fv), stripe(dp_.y, 1.08, 1.90, fv)); let inn = stripe(dp_.x, -0.30, 0.30, fu) * max(stripe(dp_.y, 0.25, 0.89, fv), stripe(dp_.y, 1.11, 1.87, fv)); let knob = stripe(dp_.x, 0.37, 0.42, fu) * stripe(dp_.y, 0.96, 1.08, fv);
        wall = mix(wall, dc * (0.80 + 0.35 * fbm(vec2(u * 3.0, v * 1.2))) * (1.0 - 0.45 * (pan - inn)), back_door); wall = mix(wall, vec3(0.55), knob * back_door); wall = mix(wall, dc * 0.55, back_rim); wrough = mix(wrough, 0.42, back_door + back_rim); wn = normalize(mix(wn, N, back_door + back_rim)); }
    // 창틀 안쪽으로 들어간 깊이: 시선을 따라가 옆면에 닿는지 유리에 닿는지 가른다
    let shallow = 1.0 - smoothstep(0.12, 0.45, max(fu / size.x, fv / size.y)); let dp = dep * shallow;
    var q = pos + d.xy * dp / d.z; var side = 0.0; var sn = N; var depth = 0.0;
    let tx = select(select((lo.x - pos.x) / min(d.x, -1e-4), (hi.x - pos.x) / max(d.x, 1e-4), d.x > 0.0), 1e5, free.x);
    let ty = select(select((lo.y - pos.y) / min(d.y, -1e-4), (hi.y - pos.y) / max(d.y, 1e-4), d.y > 0.0), 1e5, free.y);
    let tz = dp / d.z; let edge = min(tx, ty);
    if open > 0.0 && dp > 0.005 { // 모서리는 한 화소 폭으로 부드럽게
        side = smoothstep(-0.5, 0.5, (tz - edge) * max(abs(d.x), abs(d.y)) / max(max(fu, fv), 1e-4)); depth = clamp(edge * d.z / dp, 0.0, 1.0);
        sn = select(vec3(0.0, -sign(d.y), 0.0), T * -sign(d.x), tx < ty);
    }
    if free.x { let k = floor(q.x / size.x); cell.x += k; q.x -= k * size.x; }
    if free.y { let k = floor(q.y / size.y); cell.y += k; q.y -= k * size.y; }
    let seen = open * (1.0 - side); // 유리면이 보이는 만큼
    q = clamp(q, select(lo, vec2(0.0), free), select(hi, size, free));
    let span = select(hi - lo, size, free); let g = q - select(lo, vec2(0.0), free);
    let wp_ = max(fu, 1e-4); let hp_ = max(fv, 1e-4);
    // 창틀과 살. 가게는 한쪽에 폭 1.12 m 문이 있고 (편의점은 왼쪽) 나머지를 고른 폭으로 나눈다
    var trade = 0; if part == 1 && mode == 1 && id > 0 { let two = i32(round(select(vin.color.b, vin.color.a, (i32(cell.x) & 2) != 0) * 255.0)); trade = select(two & 15, two >> 4u, (i32(cell.x) & 1) != 0); }
    let doors = mode == 1 && shop && span.x > 2.3; let dx_ = select(span.x - g.x, g.x, trade == 1); let leaf = doors && dx_ < 1.12; if doors { nx = max(round((span.x - 1.12) / 1.5), 1.0); }
    let pw = select(span.x / nx, (span.x - 1.12) / nx, doors); let gx_ = select(g.x, dx_ - 1.12, doors); let ph = span.y / ny; let ew = select(fw, fw * 0.5, free.x);
    var bar = max(select(band(gx_ / pw + 0.5 * fw / pw, 0.0, fw / pw, wp_ / pw), 0.0, leaf), select(band(g.y / ph + 0.5 * fw / ph, 0.0, fw / ph, hp_ / ph), 0.0, free.y && ny < 1.5));
    bar = max(bar, max(1.0 - stripe(g.x, ew, span.x - ew, wp_), (1.0 - stripe(g.y, fw, span.y - fw, hp_)) * select(1.0, 0.0, free.y)));
    var pull = 0.0;
    if leaf { // 문틀, 문 위의 가로대, 아래 굽도리와 손잡이
        bar = max(bar, max(1.0 - stripe(dx_, 0.10, 1.06, wp_), max(stripe(g.y, 2.10, 2.17, hp_), stripe(g.y, 0.0, 0.17, hp_)))); pull = stripe(dx_, 0.95, 0.985, wp_) * stripe(g.y, 0.72, 1.40, hp_) * (1.0 - bar); }
    // 층간 판
    var sp = 0.0; if st.pat == 1 && mode == 0 { sp = band(q.y / size.y, st.s0, st.s1, wy); let ln = band(q.y / size.y, st.s0 - 0.012, st.s0 + 0.012, wy) + band(q.y / size.y, st.s1 - 0.012, st.s1 + 0.012, wy); bar = max(bar, clamp(ln, 0.0, 1.0)); }

    // 벽 줄눈, 색띠, 빗물 자국
    var joint = 0.0;
    if st.jx > 0.0 { joint = band((u + LL * 0.5) / st.jx, 0.0, 0.014 / st.jx, fu / st.jx); } if st.jy > 0.0 { joint = max(joint, band((v - gfh) / st.jy, 0.0, 0.014 / st.jy, fv / st.jy)); }
    let pj = vec2(floor((u + LL * 0.5) / max(st.jx, 0.5)), floor((v - gfh) / max(st.jy, 0.5))); if st.jx > 0.0 { wall *= 0.94 + 0.12 * mix(hash1(pj + seed * 40.0), 0.5, smoothstep(0.2, 0.8, fu / st.jx)); }
    if st.pat == 3 && part <= 1 { wall = mix(wall, st.acc * tone_, band(y, st.y1 + 0.01, 1.0, wy) * step(gfh, v)); }
    if apt && part <= 1 { // 단지마다 다른 칠: 아래 돌 기단, 집 사이 세로띠, 가운데 덩어리, 다섯 층마다 가로줄, 흩은 판, 꼭대기 두 층
        let m = st.mot; let two = st.two * mix(1.0, tone_, 0.5); var k = 0.0; let fy = fract(y); let sill_ = 1.0 - smoothstep(lo.y / fh - wy, lo.y / fh + wy, fy);
        if (m & 2) != 0 { let e = min(select(1e3, pos.x, first_), select(1e3, cw - pos.x, last_)); k = max(k, mix(1.0 - smoothstep(0.46 - fu, 0.46 + fu, e), 0.92 * ng / W, smoothstep(0.7, 1.8, wx)) * step(gfh, v)); }
        if (m & 4) != 0 && nc > 4.0 { k = max(k, stripe(u, -LL * 0.17, LL * 0.17, fu) * stripe(v, 3.0 * fh, HH - top - fh, fv)); }
        if (m & 16) != 0 { k = max(k, band((y + 0.12) / 5.0, 0.0, 0.10, wy / 5.0) * step(fh * 2.0, v)); }
        if (m & 32) != 0 { k = max(k, mix(step(0.60, hash1(cell * 1.7 + vec2(seed * 91.0, 5.0))) * max(sill_, 0.0), 0.40 * lo.y / fh, smoothstep(0.7, 1.8, max(wx, wy)))); }
        if (m & 1) != 0 { k = max(k, stripe(v, HH - top - 2.0 * fh, HH + 2.0, fv)); }
        wall = mix(wall, two, k);
        if (m & 8) != 0 { let b_ = stripe(v, -9.0, min(2.0 * fh + 0.6, HH * 0.2), fv); let jn = max(band((u + LL * 0.5) / 0.9, 0.0, 0.016, fu / 0.9), band(v / 0.6, 0.0, 0.022, fv / 0.6)); wall = mix(wall, vec3(0.215, 0.205, 0.190) * (0.88 + 0.20 * hash1(floor(vec2(u / 0.9, v / 0.6)))) * (1.0 - 0.4 * jn), b_); wrough = mix(wrough, 0.45, b_); }
    }
    if st.pat == 5 && v > gfh { let k = v / HH; let low = k < 0.37; let mid = k < 0.71; // 층층이 쌓은 상자: 짙은 청동, 구리빛
        wall = select(st.acc, st.wall, low) * tone_ * (0.9 + 0.2 * hash1(pj)); wmetal = 0.45; wall *= 1.0 - 0.8 * (stripe(k, 0.368, 0.374, fv / HH) + stripe(k, 0.708, 0.714, fv / HH)); }
    let grit = fbm(vec2(u * 0.35 + seed * 50.0, v * 0.08)); let run = fbm(vec2(u * 5.0 + seed * 30.0, v * 0.22)); let old = (1.0 - clean) * mix(0.35, 1.0, s2) * select(1.0, 0.55, kind == 2 && st.wall.r > 0.5);
    if (kind == 1 || kind == 2) && part != 1 { // 빌라와 주택: 아래는 화강석이나 타일로 두르고, 층마다 콘크리트 띠가 지난다
        let h0 = hash1(vec2(seed * 71.0, 3.0)); let h1_ = hash1(vec2(seed * 37.0, 8.0)); let uu = u + LL * 0.5; let foot = step(h0, 0.66) * (1.0 - smoothstep(0.96 - fv, 0.96 + fv, v)); let id_ = vec2(floor(uu / 0.6), floor(v / 0.48));
        let seam_ = max(band(uu / 0.6, 0.0, 0.02, fu / 0.6), band(v / 0.48, 0.0, 0.025, fv / 0.48)); let speck = mix(0.80 + 0.40 * hash1(floor(vec2(u, v) * 260.0)), 1.0, smoothstep(0.001, 0.004, max(fu, fv)));
        let stone_ = pick(vec3(0.40, 0.39, 0.37), vec3(0.47, 0.41, 0.34), vec3(0.17, 0.165, 0.16), vec3(0.27, 0.19, 0.15), h1_) * speck * (0.92 + 0.16 * hash1(id_ + seed * 9.0)) * (1.0 - 0.45 * seam_);
        let vb = fract(v / fh) * fh; let belt = step(0.40, h0) * step(0.8, v) * stripe(vb, 0.0, 0.15, fv); let under = step(0.40, h0) * step(0.8, v) * stripe(vb, fh - 0.035, fh, fv);
        wall = mix(wall, vec3(0.46, 0.45, 0.42) * (0.90 + 0.18 * vnoise(vec2(u * 2.0, v * 9.0))), belt * 0.92) * (1.0 - 0.45 * under); wall = mix(wall, stone_, foot); wn = normalize(mix(wn, N, max(foot, belt))); wrough = mix(wrough, 0.42, foot); }
    var dirt = 0.22 * grit * old; let dt = max(HH + 0.9 - v, 0.0);
    dirt += old * 0.42 * smoothstep(0.42, 0.72, run) * exp(-dt / 3.2);
    if mode == 0 && open < 1.0 && y < nf && y > 0.0 && !free.x && lod < 0.5 { let bl = fract(y) * fh - lo.y; if bl < 0.0 { dirt += old * 0.45 * smoothstep(0.40, 0.70, run) * exp(bl / 0.7) * band(x, lo.x / cw, hi.x / cw, wx); } }
    dirt += (1.0 - clean) * 0.30 * exp(-max(v, 0.0) / 0.5) * (0.5 + grit);
    let gx = dpdx(vec2(u, v)); let gy = dpdy(vec2(u, v));
    if lod < 0.6 && clean < 0.98 { // 가까이에서는 스캔한 물때를 겹친다: 옥상 난간과 창턱 밑에서 흘러내린다
        let near_ = 1.0 - smoothstep(0.25, 0.6, lod); let sh = seed * 13.0;
        if dt < 4.5 { dirt += old * near_ * 0.75 * stains(vec2(u / 5.0 + sh, dt / 4.6), gx * vec2(0.2, 0.217), gy * vec2(0.2, 0.217)).r; }
        if mode == 0 && open < 1.0 && y < nf && y > 0.0 && !free.x { let bl = lo.y - fract(y) * fh; if bl > 0.0 && bl < 1.3 { dirt += old * near_ * 0.70 * step(0.25, hash1(cell + seed * 7.0)) * stains(vec2(u / 2.3 + sh + cell.y * 0.37, bl / 1.35), gx * vec2(0.43, 0.74), gy * vec2(0.43, 0.74)).r * band(x, lo.x / cw - 0.02, hi.x / cw + 0.02, wx); } }
        let g2 = stains(vec2(u / 3.1 + sh, -v / 3.1), gx / 3.1, gy / 3.1); dirt += old * near_ * (0.34 * g2.g + 0.22 * g2.b * step(0.2, grit)); wrough = min(wrough + 0.10 * g2.g, 0.95);
        // 길바닥에서 튄 흙물
        dirt += (1.0 - 0.6 * clean) * near_ * 0.55 * smoothstep(0.75, 0.0, v) * stains(vec2(u / 3.7 + sh, 1.0 - clamp(v, 0.0, 0.8) * 0.6), gx * vec2(0.27, 0.6), gy * vec2(0.27, 0.6)).r;
    }
    wall = mix(wall, vec3(dot(wall, vec3(0.33))) * vec3(0.62, 0.58, 0.52), clamp(dirt, 0.0, 0.75)) * (1.0 - 0.55 * joint);
    // 꼭대기 띠
    let vt = v - (HH - top);
    if vt > 0.0 && part <= 1 && st.crown > 0 && big { if st.crown == 1 { wall = st.acc * tone_ * 1.3; } else { let lv = band(v / 0.42, 0.0, 0.55, fv / 0.42); let post = band((u + LL * 0.5) / (cw * 2.0), 0.0, 0.05, fu / (cw * 2.0)); wall = mix(st.acc * 0.35, wall, max(lv, post)); wrough = 0.5; } }
    if part == 2 && apt { // 아파트 측벽: 세로 두 줄, 숫자가 앉는 머리, 물결, 통째로 칠한 벽
        let m = st.mot; let two = st.two * mix(1.0, tone_, 0.5); var k = 0.0; let un = u / max(LL, 1.0);
        if (m & 512) != 0 { k = stripe(u, -LL * 0.5 + 0.7, LL * 0.5 - 0.7, fu) * stripe(v, 0.0, HH - 0.8, fv); }
        if (m & 64) != 0 { k = max(k, stripe(un, -0.40, -0.24, fu / LL) + stripe(un, 0.24, 0.40, fu / LL)); }
        if (m & 128) != 0 { k = max(k, stripe(v, HH - 13.5, HH + 2.0, fv) + stripe(v, HH - 15.0, HH - 14.3, fv)); }
        if (m & 256) != 0 { let c0 = HH * (0.60 + 0.13 * sin(un * 4.2 + 0.7)); k = max(k, smoothstep(-fv, fv, v - c0) * (1.0 - 0.35 * smoothstep(-fv, fv, v - c0 - HH * 0.16)) + 0.8 * stripe(v - c0, -HH * 0.055, -HH * 0.030, fv)); }
        wall = mix(wall, two * (0.92 + 0.16 * grit), clamp(k, 0.0, 1.0) * 0.94); wall *= 1.0 - 0.16 * band(v / 2.85, 0.0, 0.018, fv / 2.85);
        if (m & 8) != 0 { let b_ = stripe(v, -9.0, min(2.0 * 2.85 + 0.6, HH * 0.2), fv); wall = mix(wall, vec3(0.215, 0.205, 0.190) * (0.88 + 0.20 * hash1(floor(vec2(u / 0.9, v / 0.6)))), b_); }
    } else if part == 2 && (kind == 3 || kind == 10) { // 아파트 측벽 색띠
        let hue = pick(vec3(0.16, 0.30, 0.42), vec3(0.42, 0.28, 0.16), vec3(0.22, 0.34, 0.24), vec3(0.36, 0.36, 0.38), s2);
        let c = stripe(u, -L * 0.5, -L * 0.5 + 1.8, fu) + stripe(u, L * 0.5 - 0.7, L * 0.5, fu);
        wall = mix(wall, hue * (0.9 + 0.2 * grit), clamp(c, 0.0, 1.0) * 0.85); wall *= 1.0 - 0.10 * band(v / 2.85, 0.0, 0.02, fv / 2.85);
    }
    if kind == 11 { wall = vec3(0.62, 0.66, 0.66) * (0.9 + 0.2 * band(u, 0.0, 0.06, fu)); }
    if mode == 1 && v > hi.y && shop { wall = mix(vec3(0.055, 0.056, 0.06), wall * 0.6, step(0.6, hash1(cell + seed))); wrough = 0.5; }

    wall = pale(wall, select(select(0.42, 0.58, plain || id == 0), 0.20, brick));
    s.base = wall; s.n = wn; s.rough = wrough; s.metal = wmetal; s.refl = 0.45; s.occ = 1.0 - 0.32 * exp(-max(v, 0.0) * 1.3);
    // 옆면: 안으로 갈수록 어둡다
    if side * open > 0.0 {
        let k = side * open; let deep = 1.0 - 0.55 * depth * (1.0 - open * 0.1);
        s.base = mix(s.base, wall * (0.80 + 0.2 * step(0.5, -sn.y)), k); s.n = normalize(mix(s.n, sn, k)); s.occ = mix(s.occ, s.occ * deep * select(0.62, 0.9, sn.y > 0.5 || sn.y > -0.5), k);
    }
    // 유리
    let far = smoothstep(0.35, 1.1, lod);
    let cc = cell + vec2(floor(seed * 251.0), floor(s2 * 97.0));
    let r = hash2(cc); let r3 = hash1(cc * 1.7 + 9.0);
    let use_ = select(select(0, 1, office), 2, mode == 1); let wake = awake(w.sky, use_);
    let fl = hash1(vec2(cc.y * 3.1, seed * 77.0)); // 사무실은 층 단위로도 불이 켜진다
    var on = step(r.x, lit * wake * select(1.0, mix(0.62, 1.85, step(0.45, fl)), office)); if mode == 2 || mode == 3 { on = 1.0; }
    let farlit = clamp(lit * wake, 0.0, 1.0) * select(1.0, mix(0.62, 1.75, step(0.45, fl)), office && wy < 0.7) * mix(1.0, 0.55 + 0.9 * hash1(floor(cc / vec2(3.0, 1.0)) + 3.0), 1.0 - smoothstep(0.8, 2.5, wx));
    // 한 칸이 화소보다 잘아져도 창이 한 덩어리로 뭉개지지 않게, 화소 크기에 맞춰 묶은 칸마다 켜고 끈다
    let lv = log2(max(vec2(wx, wy) * 1.5, vec2(1.0))); let l0 = floor(lv); let lt = smoothstep(0.35, 0.65, fract(max(lv.x, lv.y))); let few = clamp(farlit * 0.62, 0.0, 0.8);
    let sp0 = step(hash1(floor(cc / exp2(l0)) + l0 * 7.0), few); let sp1 = step(hash1(floor(cc / exp2(l0 + 1.0)) + (l0 + 1.0) * 7.0), few);
    let sparkle = mix(farlit, mix(sp0, sp1, lt) * 1.9, 0.80);
    let homes = mode == 0 && !office && (kind == 1 || kind == 2 || kind == 3 || kind == 10); let unit = vec2(select(floor(cell.x * 0.5), hu, apt), cell.y) + vec2(floor(seed * 251.0) + 31.0, floor(s2 * 97.0)); let hh = hash2(unit * 1.31);
    if homes { on = step(hh.x, lit * wake * 1.22) * step(hash1(cc * 2.3 + 1.0), 0.70); if stair_ { on = step(hash1(cc + 71.0), 0.30); } }
    let ten = hash2(vec2(floor(cell.x / 5.0 + fl * 3.0), cell.y) * 1.7 + vec2(seed * 217.0, s2 * 63.0)); if office && mode == 0 { on = step(r.x, lit * wake * mix(0.62, 1.85, step(0.45, fl)) * mix(0.35, 1.45, step(0.36, ten.y))); }
    on = mix(on, sparkle, far) * w.night * w.dusk;
    var tone0 = vec3(0.0); if mode == 1 { let ti = till(w, seed, cell.x, trade, lit); on = mix(ti.on, sparkle, far) * w.night * w.dusk * select(1.0, 0.0, trade == 12); tone0 = ti.tone; }
    var tone = select(mix(vec3(1.0, 0.70, 0.40), vec3(1.0, 0.86, 0.68), r.y), mix(vec3(1.0, 0.92, 0.80), vec3(0.94, 0.97, 1.0), step(0.55, r3)), office); if mode == 1 { tone = tone0; }
    // 집의 불빛은 흰 형광등과 LED가 반쯤, 나머지는 살구빛과 전구색이고 더러는 텔레비전 빛만 어른거린다. 사무실은 세 든 층마다 빛깔이 같다
    var dimmer = 1.0; let th = mix(select(fract(hh.y * 7.31 + step(0.78, r.y) * 0.41), 0.55, stair_), hash1(floor(cc / exp2(l0)) * 1.9 + 5.0), far);
    if homes { tone = select(select(select(vec3(0.36, 0.52, 1.0), vec3(1.0, 0.68, 0.37), th < 0.95), vec3(1.0, 0.89, 0.72), th < 0.63), vec3(0.80, 0.91, 1.0), th < 0.42); dimmer = select(select(1.0, 0.22, th >= 0.95), 0.34, stair_) * mix(0.62, 1.25, fract(hh.x * 19.7)); }
    else if office && mode == 0 { let to = mix(ten.x, hash1(floor(cc / exp2(l0)) * 1.9 + 5.0), far * 0.7); tone = select(select(vec3(0.84, 0.93, 1.0), vec3(1.0, 0.94, 0.83), to < 0.62), vec3(1.0, 0.77, 0.50), to < 0.22); dimmer = mix(0.55, 1.15, fract(ten.y * 13.1)); }
    var room_at = vec3(1.0, 1.0, 2.5); var room_face = 0; var inside_ = vec3(0.10); var il = 0.75; let store = mode == 1;
    if lod < 0.6 && seen > 0.0 {
        var rs = size; if store { rs = vec2(size.x, 2.9); } let rm = room(q, rs, d, select(select(4.2, 7.0, store || office), 11.0, mode >= 2), r, office || store || mode >= 2);
        inside_ = rm.col; il = rm.light; room_at = rm.at; room_face = rm.face;
        if store && trade != 14 { let o = store_in(q, d, rm, rs, cc, r, max(fu, fv), trade); inside_ = o.rgb; il *= o.a; }
        if mode >= 2 || trade == 14 { let o = lobby_in(u + LL * 0.5, q.y + cell.y * size.y * select(0.0, 1.0, free.y), d, select(max(gfh - 0.35, 2.9), 2.9, store), seed, max(fu, fv)); inside_ = o.rgb; il = 0.80 * o.a; }
    }
    // 낮빛: 창가는 하늘빛으로 밝고 안으로 갈수록 어둡다. 볕이 드는 쪽이면 창 모양의 볕 자국이 방바닥과 벽에 앉는다 (window-shader의 방법)
    var day_in = w.amb * 0.10;
    if lod < 0.6 && seen > 0.0 && w.night < 0.98 {
        let at = room_at; let sky_in = exp(-at.z / 2.3); day_in = w.amb * (0.045 + 0.34 * sky_in);
        let Ld = lights.directional_lights[0].direction_to_light; let L3 = vec3(dot(Ld, T), Ld.y, -dot(Ld, N));
        if L3.z < -0.03 { let k = at.z / -L3.z; let hq = at.xy + L3.xy * k; let gq = hq - select(lo, vec2(0.0), free);
            let inw = stripe(hq.x, lo.x, hi.x, 0.03 + at.z * 0.012) * stripe(hq.y, lo.y, hi.y, 0.03 + at.z * 0.012) * (1.0 - band(gq.x / (span.x / nx) + 0.04, 0.0, 0.08, 0.02 + at.z * 0.008));
            if inw > 0.01 { let vz = (view.view_from_world * vec4(wp, 1.0)).z; let sh = fetch_directional_shadow(0u, vec4(wp, 1.0), N, vz, vin.position.xy); let nn_ = select(select(abs(L3.x), abs(L3.y), room_face == 2), abs(L3.z), room_face == 0); day_in += w.sun * 0.318 * 0.72 * nn_ * inw * sh; } }
    }
    // 커튼·블라인드
    let curtain = select(select(select(0.42, 0.26, apt), 0.30, office), 0.0, mode > 0); let cy = q.y / size.y; let drawn = step(0.52, hash1(cc * 4.1 + 2.0)) * select(0.0, 1.0, homes && !stair_) * step(0.4, w.night);
    let cover_ = max(step(r3, curtain * 1.6) * step(mix(0.15, 0.75, r.y), cy), drawn) * (1.0 - sp);
    let cur = select(mix(vec3(0.60, 0.57, 0.50), vec3(0.42, 0.45, 0.48), r.y), pick(vec3(0.62, 0.57, 0.47), vec3(0.50, 0.52, 0.54), vec3(0.58, 0.44, 0.36), vec3(0.44, 0.50, 0.44), fract(r3 * 5.7)), homes) * (0.86 + 0.14 * select(sin(q.x * 42.0), sin(q.y * 120.0), office) * (1.0 - far));
    // 위층은 층마다 세 든 가게가 다르다: 색 시트지, 반쯤 내린 블라인드, 창마다 붙인 포스터
    var film = 0.0; var ftone = vec3(0.0);
    if plain && (kind == 0 || (kind == 5 && HH < 45.0)) && mode == 0 {
        let ft = hash2(vec2(cell.y * 7.7 + 3.0, seed * 133.0 + s2 * 17.0)); let qy = clamp((q.y - lo.y) / max(hi.y - lo.y, 0.1), 0.0, 1.0); let hc = fract(ft.y * 5.31); let many = select(1.0, 0.55, kind == 5);
        let hue = select(pick(vec3(0.40, 0.020, 0.025), vec3(0.020, 0.090, 0.380), vec3(0.62, 0.38, 0.020), vec3(0.020, 0.210, 0.090), hc * 2.0), pick(vec3(0.62, 0.170, 0.020), vec3(0.030, 0.270, 0.420), vec3(0.42, 0.030, 0.170), vec3(0.62, 0.62, 0.60), hc * 2.0 - 1.0), hc > 0.5);
        if ft.x < 0.07 * many { // 창 아래쪽에 붙인 색 띠: 바랜 빛깔에 흰 글자가 줄지어 있다
            let top_ = 0.18 + 0.14 * ft.y; let ink = step(0.42, vnoise(vec2(q.x * 7.0 + cc.x * 13.0, floor(ft.y * 40.0)))) * band(qy / top_, 0.30, 0.72, fv / max((hi.y - lo.y) * top_, 0.05)) * step(abs(fract(q.x / 0.30) - 0.5), 0.40);
            film = mix(step(qy, top_) * 0.86, 0.16, far); ftone = mix(faded(hue, 0.58) * (0.80 + 0.30 * vnoise(q * vec2(1.1, 3.0) + cc)), vec3(0.58, 0.57, 0.53), ink * 0.85 * (1.0 - far)); }
        else if ft.x < 0.10 * many { film = mix(step(0.62, hash1(cc * 2.7)) * 0.72, 0.18, far); ftone = faded(mix(hue, vec3(0.42), 0.45), 0.42) * (0.78 + 0.20 * step(0.5, fract(qy * 2.0 + 0.24)) + 0.14 * vnoise(q * 1.7 + cc)); }
        else if ft.x < 0.40 * many { film = mix(step(0.10 + 0.75 * hash1(cc * 5.3), qy), 0.5, far); ftone = mix(vec3(0.66, 0.64, 0.58), vec3(0.52, 0.56, 0.60), step(0.6, hc)) * (0.90 + 0.10 * sin(q.y * 130.0) * (1.0 - far)); }
        else if ft.x < 0.60 * many { // 창에 붙인 포스터: 유리 한 장보다 작은 종이가 비뚤게, 바랜 색과 글자 줄이 있다
            let hp = hash2(cc * 3.9 + 2.0); let wd = max(hi.x - lo.x, 0.2); let ht = max(hi.y - lo.y, 0.2); let sz = vec2(min(0.62 + 0.30 * hp.y, wd * 0.8), min(0.86 + 0.42 * hp.x, ht * 0.86)); var pq = vec2(q.x - lo.x - (wd - sz.x) * hp.x, q.y - lo.y - (ht - sz.y) * (0.25 + 0.5 * hp.y)); pq += vec2(-pq.y, pq.x) * (hp.y - 0.5) * 0.05; let pu = pq / sz;
            let on_ = step(0.70, hp.x) * stripe(pu.x, 0.0, 1.0, fu / sz.x) * stripe(pu.y, 0.0, 1.0, fv / sz.y); film = mix(on_, 0.06, far);
            let c1 = pick(vec3(0.46, 0.34, 0.060), vec3(0.32, 0.050, 0.050), vec3(0.060, 0.130, 0.300), vec3(0.56, 0.55, 0.51), hp.y); let c2 = pick(vec3(0.10), vec3(0.56, 0.54, 0.50), vec3(0.44, 0.160, 0.060), vec3(0.060, 0.170, 0.105), fract(hp.x * 9.1));
            let line_ = step(0.34, vnoise(vec2(pu.x * 17.0, floor(pu.y * 9.0) * 5.1) + cc)) * band(pu.y * 9.0, 0.30, 0.72, fv / sz.y * 9.0) * step(0.12, pu.x) * step(pu.x, 0.88); ftone = faded(mix(mix(c1, c2, smoothstep(0.44, 0.47, pu.y + 0.10 * sin(pu.x * 5.0 + hp.x * 40.0))), vec3(0.60, 0.59, 0.55), line_ * 0.7 * step(pu.y, 0.42)), 0.58) * (0.86 + 0.2 * vnoise(q * 2.1 + cc)); }
        film *= 1.0 - sp;
    }
    // 진짜 방이 놓인 칸: 24 m 안에서는 그린 방 대신 유리 너머가 비친다
    var clear = 0.0; if ext.w > 6.5 { let mid = wp - T * (pos.x - size.x * 0.5); clear = 1.0 - smoothstep(25.0, 32.0, length(mid.xz - view.world_position.xz)); }
    var see = mix(inside_, cur, cover_ * (1.0 - far) + curtain * 0.5 * far);
    var pane = glass * select(mix(0.42, 0.8, far), 0.05, store) + see * mix(select(select(0.055, 0.018, store), 0.030, mode >= 2), 0.04, w.night) + cur * mix(cover_, curtain * 0.8 * (1.0 - sp), smoothstep(0.08, 0.28, lod)) * 0.36 * (1.0 - 0.6 * far); var prough = 0.05; var pmetal = 0.0; var refl = 0.74 + 0.85 * st.mirror; var pn = N;
    if hall_ { // 복도식 뒷면: 난간 너머로 현관문과 부엌 창, 천장의 등이 보인다
        let dx = q.x / cw; let door = band(dx, 0.12, 0.36, wx) * step(q.y, fh * 0.80) * (1.0 - 0.0); let kit = band(dx, 0.50, 0.86, wx) * band(q.y / fh, 0.50, 0.80, wy); let dc = pick(vec3(0.15, 0.20, 0.20), vec3(0.24, 0.17, 0.13), vec3(0.30, 0.31, 0.32), vec3(0.13, 0.15, 0.21), fract(s2 * 3.7));
        pane = mix(mix(st.wall * 0.80, dc, door), vec3(0.075, 0.085, 0.09), kit) * mix(0.42, 0.62, smoothstep(0.35 * fh, 0.7 * fh, q.y)); prough = 0.8; refl = 0.30;
        let lamp_ = step(hash1(cc + 17.0), 0.55 + 0.35 * wake); see = mix(pane * 2.2, vec3(0.62, 0.60, 0.56), kit * on * 0.8); on = max(lamp_ * 0.30, kit * on) * w.night * w.dusk; tone = mix(vec3(0.90, 0.96, 1.0), tone, kit); bar = 0.0; il = 1.0; }
    if film > 0.0 { pane = mix(pane, ftone * 0.52, film); see = mix(see, ftone * 0.85, film * 0.9); } // 막은 유리 안쪽에 붙어 겉은 그대로 비친다
    pane = mix(pane, st.acc * tone_, sp); prough = mix(prough, 0.22, sp); refl = mix(refl, 0.5, sp); on *= 1.0 - sp;
    // 가게 유리에 붙은 전단과 색띠, 내려진 셔터
    var shutter = 0.0;
    if store {
        shutter = step(hash1(cc * 3.1 + 1.0), 0.05 + 0.80 * (1.0 - clamp(wake, 0.0, 1.0)));
        // 전단: A4에서 A3 크기의 흰 종이에 색 머리띠와 잔글씨. 비뚤게 붙은 것도 있다
        let gz = vec2(0.74, 0.62); let k = floor(q / gz); let h2 = hash2(k + cc * 5.0); let h3 = hash2(k * 1.7 + cc + 9.0); let zs = select(vec2(0.21, 0.30), vec2(0.30, 0.42), h2.y > 0.45); var pq = fract(q / gz) * gz - vec2(0.12 + 0.18 * h3.x, 0.08 + 0.08 * h3.y); pq += vec2(-pq.y, pq.x) * (h3.x - 0.5) * 0.07; let pu = pq / zs;
        let paper = step(h2.x, select(0.10, 0.0, trade == 7 || trade == 5)) * step(0.40, vnoise(k * 0.7 + cc * 3.0)) * stripe(pu.x, 0.0, 1.0, fu / zs.x) * stripe(pu.y, 0.0, 1.0, fv / zs.y) * step(q.y, 2.1) * step(0.7, q.y) * (1.0 - far) * (1.0 - bar);
        let tint_ = pick(vec3(0.50, 0.05, 0.05), vec3(0.05, 0.12, 0.38), vec3(0.62, 0.42, 0.03), vec3(0.04, 0.24, 0.12), h3.y); let words_ = step(0.30, vnoise(vec2(pu.x * 26.0, floor(pu.y * 11.0) * 7.3) + k)) * band(pu.y * 11.0, 0.35, 0.75, fv / zs.y * 11.0) * stripe(pu.x, 0.10, 0.62 + 0.28 * hash1(vec2(floor(pu.y * 11.0), k.x)), fu / zs.x); let head_ = step(0.74, pu.y);
        let sheet_ = mix(mix(vec3(0.66, 0.65, 0.61), tint_, head_ * step(0.25, h3.x)), vec3(0.09), words_ * (1.0 - head_) * 0.8) * mix(1.0, 0.55, head_ * 0.0); pane = mix(pane, sheet_, paper); prough = mix(prough, 0.75, paper); refl = mix(refl, 0.35, paper); on *= 1.0 - paper * 0.7;
        if trade == 13 { // 시트지: 뿌연 흰 막이나 짙은 색 막이 눈높이까지, 더러는 끝까지 덮는다. 이음매와 색 줄, 접힌 자국이 있다
            let fk = hash2(cc * 1.3 + 31.0); let top_ = select(select(1.55, 2.02, fk.x > 0.35), 9.0, fk.x > 0.72); let white = fk.y < 0.55; let edge = 1.0 - smoothstep(top_ - 0.006 - fv, top_ + 0.006 + fv, q.y);
            let hue = pick(vec3(0.060, 0.075, 0.095), vec3(0.20, 0.035, 0.030), vec3(0.030, 0.090, 0.065), vec3(0.080, 0.050, 0.032), fract(fk.y * 7.3)); let band_ = stripe(q.y, 1.02, 1.10, fv) + stripe(q.y, 1.14, 1.155, fv);
            let seam = 1.0 - 0.10 * band(q.x / 0.92 + fk.x, 0.0, 0.012, fu / 0.92); let wave = vnoise(q * vec2(1.3, 0.8) + cc); let dots = select(1.0, 0.93, white && fract(fk.y * 3.1) > 0.5 && length(fract(q / 0.055) - vec2(0.5)) < 0.24 && fv < 0.02);
            var fc = select(hue * (0.85 + 0.3 * wave), vec3(0.44, 0.455, 0.45) * (0.88 + 0.18 * wave), white) * seam * dots; fc = mix(fc, select(vec3(0.62, 0.60, 0.54), hue * 1.6, white), clamp(band_, 0.0, 1.0) * step(0.35, fract(fk.x * 5.7)));
            let k2 = edge * (1.0 - far) * (1.0 - paper) + edge * far * 0.7; pane = mix(pane, fc, k2); prough = mix(prough, select(0.28, 0.55, white), k2); refl = mix(refl, 0.5, k2);
            // 밤에는 안의 불빛이 흰 막에 고르게 번진다
            see = mix(see, vec3(select(0.012, 0.20, white)) * (0.8 + 0.4 * vnoise(q * 0.9 + cc)), k2); }
        let slat = fract(q.y / 0.085); let sl = 1.0 - smoothstep(0.25, 0.8, fv / 0.085); let dull = vec3(0.40, 0.41, 0.42) * mix(vec3(1.0), pick(vec3(1.0), vec3(1.1, 1.05, 0.9), vec3(0.62, 0.72, 0.80), vec3(0.85), r.x), 0.7) * (0.72 + 0.45 * fbm(q * vec2(2.0, 5.0) + cc * 7.0));
        pane = mix(pane, dull * (1.0 - 0.5 * sl * step(0.86, slat)), shutter); prough = mix(prough, 0.48, shutter); pmetal = 0.55 * shutter; pn = normalize(N + vec3(0.0, cos(slat * 6.2832) * 0.45 * sl, 0.0) * shutter); on *= 1.0 - shutter; bar *= 1.0 - shutter; clear *= (1.0 - paper) * (1.0 - shutter);
    }
    clear *= seen * (1.0 - bar); pane = mix(pane, vec3(0.0), clear);
    s.base = mix(s.base, pane, seen); s.base = mix(s.base, fcol, seen * bar); pull *= 1.0 - shutter; s.base = mix(s.base, vec3(0.62), seen * pull); clear *= 1.0 - pull;
    s.rough = mix(mix(s.rough, prough, seen), 0.42, seen * bar); s.metal = mix(mix(s.metal, pmetal, seen), 0.35, seen * bar); s.refl = mix(mix(s.refl, refl, seen), 0.5, seen * bar);
    { let rim_ = min(select(hi.y - q.y, 9.0, free.y), min(select(q.x - lo.x, 9.0, free.x), select(hi.x - q.x, 9.0, free.x)) * 1.6); let dk = clamp(dep * 1.3, 0.0, 0.5) * shallow; s.occ = mix(s.occ, s.occ * mix(1.0 - 0.62 * smoothstep(0.0, 0.12, dk), 1.0, smoothstep(0.0, dk + 0.02, rim_)), seen); }
    // 유리는 판마다 아주 조금 기울어 반사가 자연스럽게 갈라진다
    let pid = cc * 2.3 + floor(vec2(gx_ / max(pw, 1e-3), g.y / max(ph, 1e-3))) * 0.37; let tilt = (hash2(pid + 4.0) - 0.5) * 0.011 * (1.0 - far) + (vec2(vnoise(vec2(u, v) * 0.5 + cc), vnoise(vec2(v, u) * 0.4 + cc * 2.0)) - 0.5) * 0.0011 * (1.0 - far);
    if seen > 0.001 { s.n = normalize(mix(s.n, normalize(pn + T * tilt.x + vec3(0.0, tilt.y, 0.0)), clamp(seen * (1.0 - bar), 0.0, 1.0))); }
    s.occ = mix(s.occ, s.occ * mix(1.0, 0.80, clamp(dep * 2.0, 0.0, 1.0)) * select(1.0, 0.45, mode == 3), seen);
    // 가까이에서는 방 안이 보이도록 눈부심을 줄이고, 멀리서는 불빛 한 점으로 또렷하게
    let lum = dimmer * select(1.0, mix(1.0, 4.2, smoothstep(300.0, 720.0, dist)) * mix(1.0, 0.65, smoothstep(1300.0, 3000.0, dist)), homes) * select(select(mix(13.0, 23.0, far), mix(15.0, 27.0, far), office), select(mix(17.0, 42.0, far), 15.0, mode >= 2), mode > 0) * select(mix(0.16, 1.30, pow(fract(r.y * 0.62 + r3 * 0.71), 1.7)) * mix(0.62, 1.18, clamp(q.y / size.y, 0.0, 1.0)), mix(0.45, 1.2, r.y), mode > 0) * mix(1.0, 2.3, smoothstep(350.0, 1300.0, dist)) * mix(1.0, 2.8, smoothstep(0.9, 3.2, lod)); // 창마다 밝기가 크게 다르고, 천장 등에 가까운 위쪽이 밝다
    let dayin = (day_in * (1.0 - cover_) * (1.0 - film) + vec3(select(0.0, select(0.20, 1.45, store), store || mode >= 2) * (0.35 + 0.65 * il) * dot(w.amb, vec3(0.33)))) * (1.0 - w.night) * (1.0 - shutter); // 낮에도 가게 안은 조명과 하늘빛으로 어렴풋이 보인다
    s.glow = see * (tone * il * lum * on + dayin) * seen * (1.0 - bar) * (1.0 - clear) + s.base * street_glow(w, v) * (1.0 - seen) * (0.72 + 9.0 * far_pool(wp.xz + w.origin, w, dist));
    // 멀어서 따로 세우지 않는 간판의 불빛: 상가 아래쪽에 색색으로 흩어진다
    let fs = smoothstep(450.0, 1000.0, dist) * w.lamps;
    if fs > 0.0 && st.gtype == 1 { let cs = floor(vec2(u0 / 4.5, v / 3.2)); let hs = hash2(cs + floor(seed * 251.0)); let hue = pick(vec3(1.0, 0.13, 0.06), vec3(0.16, 0.50, 1.0), vec3(0.95, 0.95, 1.0), vec3(1.0, 0.70, 0.30), hs.x); s.glow += hue * step(hs.y, 0.34) * step(v, 13.0) * 30.0 * fs; }
    // 벽을 비추는 경관 조명: 기둥마다 아래에서 위로 쏘는 등과 꼭대기를 훑는 등. 건물마다 빛깔이 다르고, 반쯤은 끈 채다
    if part <= 1 && (kind == 0 || kind == 4 || kind == 5) && HH > 13.0 && w.lamps > 0.0 {
        let hf = hash2(vec2(floor(seed * 251.0) + 13.0, floor(s2 * 97.0))); let warm_ = pick(vec3(1.0, 0.72, 0.42), vec3(1.0, 0.86, 0.66), vec3(0.74, 0.86, 1.0), vec3(1.0, 0.62, 0.50), hf.y);
        let step_ = select(6.4, 4.2, kind == 0); let x_ = (fract(u0 / step_) - 0.5) * step_; let rise_ = max(v - 3.6, 0.0); let cone_ = exp(-x_ * x_ / (0.20 + 0.075 * rise_ * rise_)) / (1.0 + 0.055 * rise_ * rise_) * smoothstep(3.4, 4.2, v);
        let crown = exp(-max(HH - v, 0.0) / 3.2) * step(0.35, hf.y); let use2 = select(0.50, 0.34, kind == 0);
        s.glow += (s.base * (1.0 - s.metal) + 0.012) * warm_ * (cone_ * 26.0 + crown * 15.0) * step(hf.x, use2) * (1.0 - 0.85 * seen) * w.lamps * (1.0 - smoothstep(500.0, 1100.0, dist) * 0.6);
    }
    // 고층 사옥 상부 경관 조명
    if (kind == 4 || kind == 10) && HH > 90.0 && part <= 1 { s.glow += vec3(0.90, 0.92, 1.0) * stripe(v, HH - 1.0, HH - 0.5, fv) * 40.0 * w.night * step(0.45, seed); }
    s.h = max(v, 0.5); var out_ = shade(vin, front, weather(s, w, vec2(u, v), 0.0, 0.0, N));
    if ext.w > 6.5 { out_.color.a = 1.0 - 0.90 * clear; }
    return out_;
}
