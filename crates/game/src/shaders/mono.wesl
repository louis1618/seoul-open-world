// 랜드마크 모형(tools/19_landmarks.py). uv=면을 따라 잰 m, uv_b.x=재질 갈래, uv_b.y=하늘이 트인 정도(1 트임), 색 a=갈래마다 다른 값
struct Glz { size: vec2<f32>, frame: f32, fc: vec3<f32>, mirror: f32, metal: f32, floor_: f32, span: f32, lit: f32, tilt: f32 };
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
            let r1 = vnoise(q * 9.0) - 0.5; let r2 = vnoise(q * 27.0 + 9.0) - 0.5; let hew = select(0.0, 1.0, k == 2) * near;
            var c0 = paint * mix(0.86 + 0.26 * h.x, 1.0, far) * mix(vec3(1.0), tex(9, q * 0.9 + h * 3.0), 0.75 * near) * (1.0 - 0.55 * j) * (0.86 + 0.26 * grit); c0 *= 1.0 + (r1 * 0.45 + r2 * 0.35) * hew;
            c0 = mix(c0, c0 * vec3(1.10, 0.97, 0.84), h.y * 0.5 * (1.0 - far)); s.base = c0; s.rough = 0.82; let gx = vec2(vnoise(q * 9.0 + vec2(0.25, 0.0)) - 0.5 - r1, vnoise(q * 9.0 + vec2(0.0, 0.25)) - 0.5 - r1);
            s.n = normalize(N + T * (ed.x * 0.30 - gx.x * 1.9 * hew) + B * (ed.y * 0.30 - gx.y * 1.9 * hew)); soot = 0.42 * drip + 0.18 * smoothstep(0.55, 0.8, grit) + 0.25 * exp(-max(q.y, 0.0) * 1.4); s.refl = 0.4; }
        case 3: { // 회칠, 콘크리트
            s.base = paint * mix(vec3(1.0), tex(10, q * 0.35), 0.55 * near) * (0.84 + 0.30 * grit); s.rough = 0.85; soot = 0.46 * drip; s.refl = 0.4; }
        case 4: { // 이음매를 세운 금속 지붕: u가 이음매를 가로지른다
            let p = q.x / 0.55; let j = band(p, 0.0, 0.09, f.x / 0.55); s.base = paint * (0.86 + 0.2 * hash1(vec2(floor(p), 3.0))) * (1.0 - 0.35 * j) * (0.80 + 0.36 * grit); s.rough = 0.55; s.metal = a; let g = fract(p); s.n = normalize(N + T * (smoothstep(0.90, 1.0, g) - smoothstep(0.10, 0.0, g)) * 0.35 * near); soot = 0.30 * drip; }
        case 5, 7, 8, 10, 11, 12: { // 유리벽
            var z: Glz; z.size = vec2(1.5, 1.95); z.frame = 0.055; z.fc = vec3(0.24, 0.25, 0.26); z.mirror = 0.7; z.metal = 0.0; z.floor_ = 3.9; z.span = 0.0; z.lit = 0.42; z.tilt = 0.010;
            if k == 7 { z.size = vec2(1.15, 0.92); z.frame = 0.05; z.fc = vec3(0.10, 0.15, 0.145); z.mirror = 0.75; z.lit = 0.16; z.tilt = 0.006; }
            if k == 8 { z.size = vec2(0.62, 0.78); z.frame = 0.05; z.fc = vec3(0.17, 0.21, 0.19); z.mirror = 0.35; z.floor_ = 4.2; z.lit = 0.35; z.tilt = 0.012; }
            if k == 10 { z.size = vec2(1.52, 1.30); z.frame = 0.045; z.fc = paint * 0.42; z.mirror = 1.0; z.metal = 0.92; z.span = 0.333; z.lit = 0.40; z.tilt = 0.005; }
            if k == 11 { z.size = vec2(1.55, 4.2); z.frame = 0.10; z.fc = vec3(0.56, 0.58, 0.59); z.mirror = 0.95; z.metal = 0.35; z.floor_ = 4.2; z.span = 0.22; z.lit = 0.42; z.tilt = 0.006; }
            if k == 12 { z.size = vec2(1.60, 3.9); z.frame = 0.16; z.fc = vec3(0.52, 0.52, 0.50); z.mirror = 0.95; z.metal = 0.35; z.span = 0.30; z.lit = 0.45; z.tilt = 0.006; }
            let p = q / z.size; let e = f / z.size; let far = smoothstep(0.35, 1.1, max(e.x, e.y)); let id = floor(p); let fl = floor(q.y / z.floor_ + 1e-3); let fy = fract(q.y / z.floor_ + 1e-3); let ef = f.y / z.floor_; let h = hash2(id + 3.0);
            var bar = clamp(band(p.x + 0.5 * z.frame / z.size.x, 0.0, z.frame / z.size.x, e.x) + band(p.y + 0.5 * z.frame / z.size.y, 0.0, z.frame / z.size.y * select(1.0, 1.6, k == 10), e.y), 0.0, 1.0); let sp = select(0.0, band(q.y / z.floor_ + 1e-3, 0.0, z.span, ef), z.span > 0.0);
            // 안쪽: 천장 조명 줄과 층 바닥이 어렴풋이 비친다
            let d = vec3(dot(V, T), V.y, max(-dot(V, N), 0.05)); let deep = 4.5; let hit = fy * z.floor_ + d.y / d.z * deep; let ceil_ = smoothstep(0.0, 0.4, hit - z.floor_ * 0.9); let bay = floor(q.x / 6.0); let rm = hash2(vec2(bay, fl) + 11.0);
            let inn = mix(vec3(0.16, 0.155, 0.145), vec3(0.34, 0.335, 0.32), ceil_) * (0.6 + 0.6 * rm.x);
            let gl = paint * mix(0.75 + 0.5 * h.x, 1.0, far) * mix(1.0, 0.55, sp) + inn * (1.0 - z.metal) * (1.0 - sp) * 0.10;
            s.base = mix(gl, z.fc, bar); s.rough = mix(mix(0.05 + 0.05 * h.y, 0.24, sp * 0.6), 0.42, bar); s.metal = mix(z.metal, 0.45, bar); s.refl = mix(0.5 + 1.05 * z.mirror, 0.5, bar);
            let wob = (vec2(vnoise(q * 0.45 + h * 9.0), vnoise(q.yx * 0.4 + 5.0)) - 0.5) * 0.0016; let tl = ((h - 0.5) * z.tilt + wob) * (1.0 - far); s.n = normalize(N + T * tl.x + B * tl.y);
            let wake = clamp(1.0 - 0.75 * smoothstep(20.5, 24.5, select(w.sky, w.sky + 24.0, w.sky < 5.0)), 0.12, 1.0); let on0 = step(rm.y, z.lit * wake * mix(0.35, 1.7, step(0.5, hash1(vec2(fl, 7.0))))); let on = mix(on0, z.lit * wake, smoothstep(1.5, 5.0, f.x / 6.0));
            let tube_ = mix(0.65, 1.35, ceil_) * (0.55 + 0.6 * band(p.x, 0.12, 0.88, e.x)); s.glow = mix(vec3(1.0, 0.86, 0.66), vec3(0.95, 0.97, 1.0), step(0.45, rm.x)) * on * tube_ * w.night * (1.0 - sp) * (1.0 - bar) * select(15.0, 9.0, k == 10) * select(1.0, 0.7, k == 7); soot = 0.05 * drip; }
        case 6: { // 시청의 삼각 유리: uv는 비스듬한 격자의 자리(한 칸이 1)
            let c = floor(q); let g = q - c; let hi = step(1.0, g.x + g.y); let id = c * 2.0 + vec2(hi, 0.0); let h = hash2(id + 5.0); let e = f; let far = smoothstep(0.35, 1.1, max(e.x, e.y)); let t = 0.022;
            let bar = clamp(band(q.x + t * 0.5, 0.0, t, e.x) + band(q.y + t * 0.5, 0.0, t, e.y) + band(q.x + q.y + t * 0.6, 0.0, t * 1.2, fwidth(q.x + q.y)), 0.0, 1.0);
            // a는 유리가 맑은 정도: 아래 부푼 곳은 하늘빛, 위로 갈수록 검푸르다
            let pale = smoothstep(0.55, 0.98, h.x) * a; s.base = mix(mix(paint, paint * 0.55, h.y * 0.7), vec3(0.42, 0.50, 0.49), pale * 0.55); s.base = mix(s.base, vec3(0.15, 0.19, 0.185), bar); s.rough = mix(0.05 + 0.03 * h.y, 0.4, bar); s.refl = mix(mix(1.15, 1.55, h.x), 0.5, bar); s.metal = mix(0.0, 0.35, bar);
            let tl = (h - 0.5) * 0.085 * (1.0 - far); s.n = normalize(N + T * tl.x + B * tl.y); let on = step(h.y, 0.30) * (1.0 - far) + 0.30 * far; s.glow = vec3(1.0, 0.90, 0.72) * on * w.night * 6.5 * (1.0 - bar) * (0.35 + a); }
        case 9: { // 휘어진 알루미늄 판: 판 한 장 1.6 x 1.2 m, 줄눈은 가늘고 군데군데 뚫린 구멍으로 빛이 샌다
            let z = vec2(1.6, 1.2); let p = q / z; let e = f / z; let c = floor(p); let h = hash1(c); let far = smoothstep(0.3, 1.0, max(e.x, e.y)); let seam = clamp(band(p.x, 0.0, 0.022, e.x) + band(p.y, 0.0, 0.028, e.y), 0.0, 1.0);
            let flow = fbm(vec2(q.x / 46.0 + q.y / 60.0, q.y / 17.0 - q.x / 90.0)); let holes = smoothstep(0.50, 0.60, flow + (h - 0.5) * 0.10); let g = fract(p * vec2(16.0, 12.0)) - 0.5; let ef = max(e.x * 16.0, e.y * 12.0); let dot_ = (1.0 - smoothstep(0.24, 0.34, length(g))) * holes * (1.0 - smoothstep(0.1, 0.5, ef));
            s.base = paint * mix(0.88 + 0.20 * h, 1.0, far) * (1.0 - 0.60 * seam) * (1.0 - 0.75 * dot_) * (1.0 - 0.13 * holes * smoothstep(0.1, 0.5, ef)); s.rough = 0.34 + 0.12 * h; s.metal = 0.72; let tl = (hash2(c + 2.0) - 0.5) * 0.020 * (1.0 - far); s.n = normalize(N + T * tl.x + B * tl.y); soot = 0.10 * drip;
            let on = 0.10 + 0.90 * smoothstep(0.15, 1.0, hash1(c + 11.0)); s.glow = vec3(0.86, 0.93, 1.0) * w.lamps * (holes * on * mix(dot_ * 80.0, 9.5, smoothstep(0.1, 0.5, ef)) * (1.0 - seam) + a * (1.0 - 0.6 * seam) * 5.0); }
        case 13: { // 영상 전광판: 가까이에서는 화소가 보이고, 색면이 천천히 흐른다
            let z = q / vec2(0.10, 0.10); let t = w.time * 0.10; let u = q * 0.045; let m = 0.5 + 0.5 * sin(vec3(0.0, 2.1, 4.2) + u.x * 2.2 + 1.7 * sin(u.y * 2.6 + t * 1.7) + t * 2.0 + 2.4 * fbm(u * 1.8 + vec2(t, -t * 0.6))); let l = smoothstep(0.35, 0.75, fbm(u * 2.6 - vec2(t * 1.4, t)));
            let img = mix(m * m * vec3(0.95, 0.80, 1.05), vec3(0.95, 0.97, 1.0), l * 0.55) * (0.35 + 0.8 * l); let px = mix(1.0, band(z.x, 0.12, 0.88, f.x / 0.1) * band(z.y, 0.12, 0.88, f.y / 0.1) * 1.7, 1.0 - smoothstep(0.02, 0.08, fw));
            s.base = vec3(0.022); s.rough = 0.35; s.glow = img * px * dim(1900.0, 52.0, w.night); }
        case 14: { s.base = paint * 0.6; s.rough = 0.4; s.glow = paint * a * dim(90.0, 60.0, w.night) * mix(0.25, 1.0, w.lamps); } // 등
        case 15: { // 밤에 조명을 받는 칠: a=밝기
            s.base = paint * (0.90 + 0.18 * grit); s.rough = 0.55; soot = 0.28 * drip; let e = band(q.y / 3.0, 0.0, 0.012, f.y / 3.0); s.base *= 1.0 - 0.35 * e; s.glow = s.base * mix(vec3(1.0, 0.86, 0.68), vec3(0.72, 0.86, 1.0), step(0.5, a)) * fract(a * 2.0) * 34.0 * w.lamps; }
        case 16: { // 청동 창살
            s.base = paint * (0.8 + 0.4 * grit); s.rough = 0.42; s.metal = 0.7; }
        case 18: { // 뿌연 유리 섬(세빛섬): 밤에는 안에서 색이 돈다
            let z = vec2(2.4, 1.6); let p = q / z; let e = f / z; let c = floor(p); let h = hash2(c); let far = smoothstep(0.3, 1.0, max(e.x, e.y)); let bar = clamp(band(p.x, 0.0, 0.035, e.x) + band(p.y, 0.0, 0.05, e.y) + band(p.x + p.y, 0.0, 0.03, e.x + e.y), 0.0, 1.0); s.base = mix(paint * (0.85 + 0.3 * mix(h.x, 0.5, far)), vec3(0.62), bar); s.rough = mix(0.12, 0.4, bar); s.refl = 1.1;
            let hue = 0.5 + 0.5 * sin(vec3(0.0, 2.0, 4.1) + w.time * 0.18 + q.x * 0.03 + a * 6.0); s.glow = mix(hue, vec3(0.9, 0.95, 1.0), 0.35) * w.night * 24.0 * (1.0 - 0.7 * bar) * (0.6 + 0.6 * h.y); }
        default: { // 칠한 쇠와 그 밖: a=윤기
            s.base = paint * (0.90 + 0.18 * grit); s.rough = mix(0.78, 0.36, a); s.metal = a * 0.6; soot = 0.22 * drip; }
    }
    s.base = mix(s.base, vec3(dot(s.base, vec3(0.33))) * vec3(0.55, 0.51, 0.45), clamp(soot, 0.0, 0.7));
    if k != 14 && k != 13 && k != 15 { s.glow += s.base * street_glow(w, min(max(q.y, 0.0), 30.0)) * 0.7 * occ; }
    // 돌로 지은 관청은 밤에 아래에서 비춘다
    if (k == 1 || k == 2 || k == 3 || k == 17) && a > 0.0 { s.glow += s.base * vec3(1.0, 0.82, 0.58) * w.lamps * a * 22.0 * (0.35 + 0.65 * exp(-max(q.y, 0.0) / 16.0)) * occ; }
    return shade(vin, front, weather(s, w, select(q, gp, up), N.y, puddle, N));
}
