struct Lay { c: vec3<f32>, layer: i32, scale: f32, rough: f32, green: f32, slab: f32 };
fn lay(k: u32, season: f32) -> Lay {
    var l: Lay; l.layer = 5; l.scale = 0.12; l.rough = 0.92; l.green = 0.0; l.slab = 0.0; l.c = vec3(0.33, 0.32, 0.30);
    // 계절: 0 봄 1 여름 2 가을 3 겨울
    let grass = mix(mix(vec3(0.140, 0.172, 0.078), vec3(0.108, 0.140, 0.064), clamp(season, 0.0, 1.0)), mix(vec3(0.18, 0.175, 0.075), vec3(0.215, 0.185, 0.125), clamp(season - 2.0, 0.0, 1.0)), clamp(season - 1.0, 0.0, 1.0));
    switch k {
        case 1u, 15u: { l.c = grass; l.layer = 2; l.scale = 0.22; l.green = 1.0; }
        case 2u: { l.c = mix(grass * 0.55, vec3(0.13, 0.095, 0.06), 0.45); l.layer = 3; l.scale = 0.3; l.green = 0.6; }
        case 3u: { l.c = vec3(0.48, 0.41, 0.30); l.layer = 4; l.scale = 0.2; }
        case 4u: { l.c = vec3(0.10, 0.105, 0.08); l.layer = 4; l.scale = 0.15; l.rough = 0.8; }
        case 5u: { l.c = mix(grass, vec3(0.30, 0.23, 0.14), 0.45); l.layer = 4; l.scale = 0.1; l.green = 0.5; }
        case 6u: { l.slab = 1.0; l.c = vec3(0.27, 0.262, 0.25); l.layer = 1; l.scale = 0.4; l.rough = 0.8; }
        case 7u: { l.c = vec3(0.24, 0.245, 0.20); l.layer = 0; l.scale = 0.25; }
        case 8u: { l.c = vec3(0.12, 0.12, 0.122); l.layer = 0; l.scale = 0.33; }
        case 9u: { l.slab = 1.0; l.c = vec3(0.28, 0.27, 0.255); l.layer = 1; l.scale = 0.42; }
        case 10u: { l.c = vec3(0.36, 0.17, 0.10); l.layer = 4; l.scale = 0.2; }
        case 11u: { l.c = vec3(0.27, 0.265, 0.255); l.layer = 5; }
        case 12u: { l.slab = 1.0; l.c = vec3(0.40, 0.33, 0.27); l.layer = 1; l.scale = 0.42; }
        case 13u: { l.c = vec3(0.235, 0.225, 0.205); l.layer = 7; }
        case 14u: { l.c = mix(grass, vec3(0.17, 0.15, 0.09), 0.5); l.layer = 2; l.scale = 0.2; l.green = 0.7; }
        case 16u: { l.c = vec3(0.34, 0.34, 0.335); l.layer = 5; l.scale = 0.1; }
        case 17u: { l.c = vec3(0.44, 0.35, 0.245); l.layer = 4; l.scale = 0.2; }
        case 18u: { l.c = vec3(0.23, 0.205, 0.18); l.layer = 7; l.scale = 0.3; }
        case 19u: { l.c = vec3(0.155, 0.125, 0.115); l.layer = 0; l.scale = 0.33; }
        default: { l.c = vec3(0.190, 0.187, 0.180); l.layer = 0; l.scale = 0.30; }
    }
    return l;
}
fn cls(p: vec2<i32>, size: vec2<i32>) -> u32 {
    let v = textureLoad(cover, clamp(p, vec2(0), size - 1), 0).r;
    if (v & 128u) != 0u { return 20u; } if (v & 32u) != 0u && (v & 31u) != 16u { return 8u; }
    return v & 31u;
}
// 나무를 세우지 않는 먼 숲: 나무 갓이 겹친 결을 바닥에 그린다. xyz=색, w=갓의 높이
fn canopy(p: vec2<f32>, w: World, fine: f32) -> vec4<f32> {
    let h = vnoise(p / 7.5) * 0.6 + vnoise(p / 17.0 + 3.0) * 0.4; let t = vnoise(p / 24.0 + 8.0); let mixp = smoothstep(0.42, 0.62, fbm(p / 90.0));
    let k = w.season + (t - 0.5) * 0.5; let green = mix(vec3(0.092, 0.112, 0.056), vec3(0.054, 0.070, 0.038), clamp(k, 0.0, 1.0)); let red = mix(vec3(0.150, 0.085, 0.036), vec3(0.165, 0.128, 0.045), t);
    var c = mix(mix(green, red, smoothstep(1.35, 1.95, k) * (0.45 + 0.4 * h)), vec3(0.112, 0.098, 0.082), smoothstep(2.4, 2.8, k)); c = mix(c, vec3(0.040, 0.052, 0.034), mixp * 0.8);
    c = mix(vec3(dot(c, vec3(0.3, 0.59, 0.11))), c, 0.76);
    return vec4(c * 0.46 * mix(1.0, 0.45 + 1.1 * h, fine) * (0.8 + 0.4 * t), h);
}
fn spline(t: f32) -> vec4<f32> { let u = 1.0 - t; return vec4(u * u * u, 3.0 * t * t * t - 6.0 * t * t + 4.0, 3.0 * u * u * u - 6.0 * u * u + 4.0, t * t * t) / 6.0; }
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let N = normalize(vin.world_normal); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    let dist = length(wp - view.world_position); let near = 1.0 - smoothstep(80.0, 500.0, dist);
    // ext.xy: 이 조각이 쓰는 지표 자료의 시작 좌표(월드), z: 칸 크기, w: 0=가까운 타일 1=전체 자료 2=자료 밖(산지)
    var c = vec3(0.0); var rough = 0.0; var green = 0.0; var layer = 3; var scale = 0.2; var wood = 0.0; var slab = 0.0; var edge = 0.0;
    if ext.w > 1.5 {
        let slope = 1.0 - N.y; let l = lay(select(5u, 2u, slope > 0.004 || wp.y > 60.0), w.season);
        c = l.c; rough = l.rough; green = 1.0; layer = l.layer; scale = l.scale; wood = smoothstep(0.003, 0.012, slope);
        if wp.y < 1.2 { c = vec3(0.045, 0.062, 0.062); rough = 0.25; wood = 0.0; }
    } else {
        let size = vec2<i32>(textureDimensions(cover)); let jit = (vec2(vnoise(gp * 0.55), vnoise(gp * 0.55 + 31.0)) - 0.5) * mix(1.1, 0.30, w.town) * select(0.0, 1.0, ext.w < 0.5);
        let q = (gp - ext.xy) / ext.z - 0.5 + jit; let i = floor(q); let f = smoothstep(vec2(0.0), vec2(1.0), fract(q));
        // 바위산: 화강암이 드러난 곳 사이사이를 숲이 메운다
        let tors = 1.0 - smoothstep(0.54, 0.60, fbm(gp / 21.0) * 0.62 + 0.38 * vnoise(gp * vec2(0.13, 0.05)));
        // 둘레 16칸을 매끄럽게 섞은 뒤 가장 짙은 두 종류만 남겨 또렷하게 가른다: 비스듬한 잔디밭 가장자리가 계단처럼 보이지 않는다
        var ids = array<u32, 4>(99u, 99u, 99u, 99u); var ws = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
        if ext.w < 0.5 && dist < 420.0 {
            let q3 = (gp - ext.xy) / ext.z - 0.5 + jit * mix(1.0, 0.30, w.town); let i3 = floor(q3); let bx = spline(q3.x - i3.x); let by = spline(q3.y - i3.y);
            for (var n = 0; n < 16; n++) {
                let o = vec2(n & 3, n >> 2u); let id = cls(vec2<i32>(i3) + o - 1, size); let wt = bx[o.x] * by[o.y] * select(1.0, 0.004, id == 20u);
                for (var k = 0; k < 4; k++) { if ids[k] == id || ids[k] == 99u { ids[k] = id; ws[k] += wt; break; } }
            }
            var a1 = 0; for (var k = 1; k < 4; k++) { if ws[k] > ws[a1] { a1 = k; } } var a2 = select(0, 1, a1 == 0); for (var k = 0; k < 4; k++) { if k != a1 && ws[k] > ws[a2] { a2 = k; } }
            let gap = (ws[a1] - ws[a2]) / max(ws[a1] + ws[a2], 1e-4); let l1 = lay(ids[a1], w.season); let l2 = lay(select(ids[a2], ids[a1], ids[a2] == 99u), w.season);
            let e = max(0.05, fwidth(q3.x) + fwidth(q3.y)); let m = 0.5 + 0.5 * clamp(gap / mix(e, max(e, 0.5), step(1.2, l1.green + l2.green)), 0.0, 1.0);
            for (var k = 0; k < 4; k++) { ws[k] = select(0.0, select(1.0 - m, m, k == a1), k == a1 || k == a2); }
            // 잔디와 포장이 만나는 자리의 낮은 돌 경계석
            edge = (1.0 - smoothstep(0.050, 0.050 + e, gap)) * step(0.5, abs(l1.green - l2.green)) * step(0.5, max(l1.slab, l2.slab)) * (1.0 - smoothstep(60.0, 160.0, dist));
        } else {
            for (var k = 0; k < 4; k++) { let o = vec2(f32(k & 1), f32(k >> 1u)); let a = mix(1.0 - f, f, o); ids[k] = cls(vec2<i32>(i + o), size); ws[k] = a.x * a.y * select(1.0, 0.004, ids[k] == 20u); } // 건물 발치는 둘레의 바닥을 따른다
        }
        var best = 0.0; var sum = 0.0;
        for (var k = 0; k < 4; k++) {
            let wt = ws[k]; let id = ids[k]; if wt <= 0.0 { continue; } sum += wt;
            let l = lay(id, w.season); wood += wt * select(select(0.0, tors, id == 13u), 1.0, id == 2u); c += l.c * wt; rough += l.rough * wt; green += l.green * wt; slab += l.slab * wt;
            if wt > best { best = wt; layer = l.layer; scale = l.scale; }
        }
        c /= sum; rough /= sum; green /= sum; slab /= sum; wood /= sum;
        // 멀리서는 도시 바닥에 도로와 건물 색이 섞인 결이 보인다
        if ext.w > 0.5 && green < 0.5 { c *= 0.75 + 0.5 * vnoise(gp / 23.0); }
    }
    let flag = pave(gp, vec2(0.6, 0.3)); slab = smoothstep(0.42, 0.58, slab);
    let dx = dpdx(gp) * scale; let dy = dpdy(gp) * scale;
    var t = texg(layer, gp * scale, dx, dy); var t2 = texg(layer, gp.yx * scale * 0.23 + 0.37, dx.yx * 0.23, dy.yx * 0.23);
    // 풀 사진의 얼룩덜룩한 색은 누르고 결만 쓴다
    t = mix(t, vec3(dot(t, vec3(0.333))), 0.70 * green); t2 = mix(t2, vec3(dot(t2, vec3(0.333))), 0.85 * green);
    c *= mix(vec3(1.0), t, 0.35 + 0.4 * near) * mix(vec3(1.0), t2, 0.5);
    c *= 0.72 + 0.56 * fbm(gp * 0.021); c = mix(c, c * vec3(1.18, 1.02, 0.72), green * smoothstep(0.45, 0.75, fbm(gp * 0.06 + 9.0)) * 0.7);
    c = mix(c, flag.c * 1.10, slab); rough = mix(rough, 0.98, slab);
    c = mix(c, vec3(0.42, 0.41, 0.39) * (0.80 + 0.3 * hash1(floor(gp / 1.0))), edge);
    let b = bumpg(layer, gp * scale, dx, dy);
    let fw = length(fwidth(gp)); wood = smoothstep(0.35, 0.65, wood + (vnoise(gp / 14.0) - 0.5) * 0.5) * select(1.0, 0.12 + 0.78 * smoothstep(60.0, 420.0, dist), ext.w < 0.5); var GN = ground_normal(N, mix(b.xy * 0.7 * near, flag.n, slab), 1.0);
    if wood > 0.0 {
        let fine = 1.0 - smoothstep(8.0, 28.0, fw); let q = canopy(gp, w, fine); c = mix(c, q.rgb * select(vec3(1.0), vec3(1.95, 1.90, 1.60), ext.w > 0.5), wood); // 먼 숲은 나무를 세운 가까운 숲과 밝기를 맞춘다
        let g = vec2(canopy(gp + vec2(2.5, 0.0), w, 0.0).w, canopy(gp + vec2(0.0, 2.5), w, 0.0).w) - q.w; GN = normalize(GN - vec3(g.x, 0.0, g.y) * 2.6 * fine * wood);
    }
    var s = surf(c, clamp(mix(rough * (0.6 + 0.5 * b.z), flag.rough, slab), 0.3, 1.0), GN);
    s.refl = 0.35;
    let town = (1.0 - clamp(green, 0.0, 1.0)) * (1.0 - smoothstep(0.025, 0.10, 1.0 - N.y));
    s.glow = c * street_glow(w, 0.0) * select(0.75 * town + 0.22 * (1.0 - smoothstep(0.025, 0.10, 1.0 - N.y)), 0.03, ext.w > 1.5) * (1.0 - 0.95 * wood);
    s.glow += c * lamp_hue(gp) * town * (1.0 - 0.95 * wood) * far_pool(gp, w, dist) * 42.0;
    // 먼 시가지의 불빛 알갱이
    if ext.w > 0.5 && ext.w < 1.5 && w.night > 0.0 { s.glow += lamp_hue(gp) * town * (1.0 - wood) * (1.0 - smoothstep(0.004, 0.02, 1.0 - N.y)) * w.night * step(0.84, hash1(floor(gp / 14.0))) * 22.0 * smoothstep(1200.0, 5000.0, dist); }
    return shade(vin, front, weather(s, w, gp, N.y, mix(-0.2, 0.05, slab), N));
}
