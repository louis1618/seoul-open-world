import bevy_pbr::render::mesh_functions::get_tag;
struct Lay { c: vec3<f32>, layer: i32, scale: f32, rough: f32, green: f32, slab: f32 };
fn lay(k: u32, season: f32) -> Lay {
    var l: Lay; l.layer = 5; l.scale = 0.12; l.rough = 0.92; l.green = 0.0; l.slab = 0.0; l.c = vec3(0.33, 0.32, 0.30);
    // 계절: 0 봄 1 여름 2 가을 3 겨울
    let grass = turf(season);
    switch k {
        case 1u, 15u: { l.c = grass; l.layer = 2; l.scale = 0.22; l.green = 1.0; }
        case 2u: { l.c = mix(grass * 0.40, vec3(0.092, 0.075, 0.060), 0.74); l.layer = 3; l.scale = 0.3; l.green = 0.35; }
        case 3u: { l.c = vec3(0.48, 0.41, 0.30); l.layer = 4; l.scale = 0.2; }
        case 4u: { l.c = mix(vec3(0.115, 0.105, 0.078), grass, 0.38); l.layer = 4; l.scale = 0.15; l.rough = 0.8; }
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
var<private> seat: vec2<i32>;
fn cls(p: vec2<i32>, size: vec2<i32>) -> u32 {
    let v = textureLoad(cover, seat + clamp(p, vec2(0), size - 1), 0).r;
    if (v & 128u) != 0u { return 20u; } if (v & 32u) != 0u && (v & 31u) != 16u { return 8u; }
    return v & 31u;
}
// 집과 집 사이의 바닥: 필지마다 콘크리트, 작은 블록, 타일, 아스팔트로 다르다. a=이 바닥이 덮는 정도
struct Lot { c: vec3<f32>, n: vec2<f32>, rough: f32, k: f32 };
fn lot(p: vec2<f32>) -> Lot {
    var o: Lot; let a = 0.31; let r = vec2(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a)) + (vec2(vnoise(p / 19.0), vnoise(p / 19.0 + 7.0)) - 0.5) * 7.0; let g = r / vec2(11.5, 9.5); let id = floor(g); let f = abs(fract(g) - 0.5); let h = hash2(id + 3.0); let fw = max(fwidth(p.x), fwidth(p.y)); let near = 1.0 - smoothstep(0.02, 0.12, fw);
    let rim = 1.0 - smoothstep(0.02 + fw, 0.07 + fw, min((0.5 - f.x) * 11.5, (0.5 - f.y) * 9.5)); let stain = fbm(p * 0.35 + 5.0); let moss = smoothstep(0.62, 0.80, fbm(p * 0.8 + 21.0)) * smoothstep(0.35, 0.05, vnoise(p * 0.23));
    o.k = 1.0; o.n = vec2(0.0); o.rough = 0.92;
    if h.x < 0.46 { // 막 바른 콘크리트: 3 m마다 줄눈, 실금, 땜질
        let q = r / 3.0; let e = fwidth(q); let j = max(band(q.x, 0.0, 0.006, e.x), band(q.y, 0.0, 0.006, e.y)); let sl = hash1(floor(q) + id); let crq = p * 0.6 + (vec2(vnoise(p * 1.7), vnoise(p * 1.7 + 9.0)) - 0.5) * 0.8; let cr = smoothstep(0.012 + fw, 0.0, abs(vnoise(crq) - 0.5)) * step(0.45, vnoise(p * 0.31 + 4.0));
        o.c = mix(vec3(0.255, 0.250, 0.236), vec3(0.320, 0.312, 0.292), h.y) * mix(vec3(1.0), tex(5, p * 0.45), 0.75) * (0.86 + 0.22 * sl) * (0.70 + 0.50 * stain) * (1.0 - 0.55 * j) * (1.0 - 0.45 * cr * near); o.n = bump(5, p * 0.45).xy * 0.5 * near;
    } else if h.x < 0.74 { // 작은 보도블록: 잿빛, 붉은빛
        let v = pave(r, vec2(0.20, 0.10)); let tint = select(vec3(1.06, 1.05, 1.02), vec3(1.28, 0.80, 0.62), h.y > 0.55); o.c = v.c * tint * (0.80 + 0.35 * stain); o.n = v.n; o.rough = v.rough;
    } else if h.x < 0.84 { // 마당 타일
        let q = r / 0.30; let e = fwidth(q); let j = max(band(q.x, 0.0, 0.02, e.x), band(q.y, 0.0, 0.02, e.y)); o.c = mix(vec3(0.30, 0.235, 0.185), vec3(0.235, 0.240, 0.235), step(0.5, h.y)) * (0.85 + 0.28 * mix(hash1(floor(q)), 0.5, smoothstep(0.2, 0.8, e.x))) * (1.0 - 0.4 * j) * (0.75 + 0.4 * stain); o.rough = 0.70;
    } else { o.k = 0.0; }
    o.c = mix(o.c, vec3(0.055, 0.066, 0.034), moss * 0.55 * near); o.c *= 1.0 - 0.45 * rim; return o;
}
// 한강 둔치의 비탈: 콘크리트 호안 블록을 깐 곳과 돌을 쌓은 곳이 번갈아 나온다. 자리는 grass.rs의 bank()와 같다
fn shore(p: vec2<f32>) -> f32 { return sin(p.x * 0.011) + sin(p.y * 0.013 + 1.7) + sin((p.x + p.y) * 0.0047); }
struct Bank { c: vec3<f32>, n: vec2<f32>, rough: f32, k: f32 };
fn bank(p: vec2<f32>, y: f32, N: vec3<f32>, turf: vec3<f32>) -> Bank {
    var o: Bank; let steep = smoothstep(0.022, 0.040, 1.0 - N.y); let h = y - 1.5; let q = floor(atan2(N.z, N.x) / 0.3927 + 0.5) * 0.3927; let u = dot(p, vec2(-sin(q), cos(q))); let fw = max(max(fwidth(p.x), fwidth(p.y)), 0.004);
    let r = vec2(u / 0.80, h / 0.17); let row = floor(r.y); let g = vec2(r.x + 0.5 * (row - 2.0 * floor(row * 0.5)), r.y); let f = abs(fract(g) - 0.5); let id = hash2(floor(g)); let gap = max(smoothstep(0.5 - 0.035 - fw * 1.3, 0.5 - 0.012, f.x), smoothstep(0.5 - 0.09 - fw * 3.0, 0.5 - 0.03, f.y)) * (1.0 - smoothstep(0.10, 0.35, fw)); let far_ = smoothstep(0.08, 0.30, fw);
    let grow = smoothstep(0.50, 0.72, fbm(p * 0.21 + 3.0)); let tide = smoothstep(0.75, 0.10, h + 0.35 * (vnoise(p * 0.7) - 0.5));
    let conc = vec3(0.300, 0.293, 0.272) * mix(0.80 + 0.36 * id.x, 0.98, far_) * mix(vec3(1.0), tex(5, p * 0.4), 0.6) * (0.68 + 0.55 * fbm(p * 0.13));
    var c = mix(conc, mix(vec3(0.075, 0.072, 0.062), turf * 0.8, 0.35 + 0.65 * grow), gap * 0.85); c = mix(c, turf * (0.7 + 0.5 * vnoise(p * 1.9)), grow * smoothstep(0.55, 0.75, vnoise(p * 0.9)) * 0.8);
    // 돌을 쌓은 비탈
    let sp = p * 1.15; var d1 = 9.0; var d2 = 9.0; var sid = vec2(0.0); for (var i = 0; i < 9; i++) { let cc = floor(sp) + vec2(f32(i % 3) - 1.0, f32(i / 3) - 1.0); let hh = hash2(cc + 17.0); let d = length(sp - cc - 0.15 - 0.7 * hh); if d < d1 { d2 = d1; d1 = d; sid = hh; } else if d < d2 { d2 = d; } }
    let crack = (1.0 - smoothstep(0.03, 0.20 + fw, d2 - d1)) * (1.0 - far_); let stone = mix(vec3(0.200, 0.192, 0.178), vec3(0.330, 0.315, 0.290), sid.x) * mix(vec3(1.0), tex(7, p * 0.35), 0.7) * (1.0 - 0.75 * crack); let rk = smoothstep(2.3, 1.5, h + 1.2 * (vnoise(p * 0.25) - 0.5));
    let sel = smoothstep(-0.10, 0.10, shore(p)); o.c = mix(stone, c, sel); o.c = mix(o.c, vec3(0.062, 0.066, 0.046), tide * 0.7); o.rough = mix(0.92, 0.5, tide);
    o.n = mix((sid - 0.5) * 0.7, (id - 0.5) * 0.10, sel) * (1.0 - far_); o.k = steep * mix(rk, smoothstep(5.2, 4.7, h), sel) * smoothstep(-1.2, -0.4, h); return o;
}
// 나무를 세우지 않는 먼 숲: 나무 갓이 겹친 결을 바닥에 그린다. xyz=색, w=갓의 높이
fn canopy(p: vec2<f32>, w: World, fine: f32) -> vec4<f32> {
    // fine은 바닥에서 한 점이 덮는 길이(m): 그보다 잔결은 평균으로 묻고, 큰 무리의 얼룩은 멀리서도 남긴다
    let f1 = 1.0 - smoothstep(3.0, 10.0, fine); let f2 = 1.0 - smoothstep(8.0, 26.0, fine); let f3 = 1.0 - smoothstep(24.0, 80.0, fine);
    let h = 0.5 + (vnoise(p / 7.5) - 0.5) * 0.62 * f1 + (vnoise(p / 17.0 + 3.0) - 0.5) * 0.55 * f2 + (vnoise(p / 46.0 + 5.0) - 0.5) * 0.50 * f3; let t = clamp(0.5 + (vnoise(p / 11.0 + 8.0) - 0.5) * 1.3 * f1 + (vnoise(p / 33.0 + 2.0) - 0.5) * 1.1 * f2, 0.0, 1.0); let mixp = smoothstep(0.42, 0.60, fbm(p / 90.0) + (vnoise(p / 19.0 + 11.0) - 0.5) * 0.35 * f2);
    let k = w.season + (t - 0.5) * 0.5; let green = mix(vec3(0.092, 0.112, 0.056), vec3(0.054, 0.070, 0.038), clamp(k, 0.0, 1.0)); let red = mix(mix(vec3(0.185, 0.078, 0.032), vec3(0.190, 0.140, 0.044), smoothstep(0.25, 0.75, t)), vec3(0.120, 0.080, 0.042), smoothstep(0.55, 0.85, vnoise(p / 61.0 + 17.0)));
    var c = mix(mix(green, red, smoothstep(1.35, 1.95, k) * (0.45 + 0.4 * h)), vec3(0.142, 0.120, 0.098), smoothstep(2.4, 2.8, k)); c = mix(c, vec3(0.040, 0.052, 0.034), mixp * mix(0.8, 0.46, smoothstep(2.4, 2.8, k)));
    c = mix(vec3(dot(c, vec3(0.3, 0.59, 0.11))), c, 0.76);
    return vec4(c * mix(0.46, 0.37, smoothstep(0.4, 1.0, w.cloud)) * (0.30 + 1.4 * smoothstep(0.05, 0.95, h)) * (0.8 + 0.4 * t), h);
}
fn spline(t: f32) -> vec4<f32> { let u = 1.0 - t; return vec4(u * u * u, 3.0 * t * t * t - 6.0 * t * t + 4.0, 3.0 * u * u * u - 6.0 * u * u + 4.0, t * t * t) / 6.0; }
// 잔디밭: 마르고 우거진 자리, 토끼풀, 밟혀 드러난 흙, 기계로 깎은 결이 섞인다. 멀어도 큰 얼룩은 남는다
struct Mead { c: vec3<f32>, n: vec2<f32>, bare: f32 };
fn mead(p: vec2<f32>, c0: vec3<f32>, season: f32, fw: f32) -> Mead {
    var o: Mead; let f1 = 1.0 - smoothstep(0.015, 0.07, fw); let f2 = 1.0 - smoothstep(0.08, 0.45, fw); let f3 = 1.0 - smoothstep(0.8, 5.0, fw);
    // 멀어서 보이지 않는 잔결은 셈하지 않는다
    var wp_ = p; var clump = 0.5; var tuft = 0.5; if f2 > 0.0 { wp_ += (vec2(vnoise(p * 0.31), vnoise(p * 0.31 + 19.0)) - 0.5) * 1.6; clump = vnoise(wp_ * 2.9); } if f1 > 0.0 { tuft = vnoise(p * 9.0 + clump * 2.0); } let mid = vnoise(p * 0.75 + 5.0);
    let dry = smoothstep(0.47, 0.68, fbm(p * 0.075 + 4.0) + (mid - 0.5) * 0.26 * f3); let lush = smoothstep(0.48, 0.66, fbm(p * 0.13 + 27.0) + (clump - 0.5) * 0.24 * f2); var clover = 0.0; if f2 > 0.0 { clover = smoothstep(0.585, 0.635, fbm(p * 0.36 + 61.0) + (tuft - 0.5) * 0.12 * f2) * f2; }
    o.bare = smoothstep(0.560, 0.655, fbm(p * 0.050 + 43.0) * 0.72 + 0.28 * mid + (tuft - 0.5) * 0.16 * f2 + (clump - 0.5) * 0.10 * f2) * 0.85;
    let warm = 1.0 - smoothstep(2.2, 2.8, season); var c = mix(c0, c0 * vec3(1.62, 1.30, 1.05), dry * 0.62); c = mix(c, c0 * vec3(0.76, 0.86, 0.74), lush * 0.75 * mix(0.4, 1.0, warm)); c = mix(c, c0 * vec3(0.72, 0.95, 0.86), clover * 0.70 * warm);
    let row = sin((p.x * 0.834 + p.y * 0.552) * 2.05); c *= 1.0 + 0.055 * clamp(row * 4.0, -1.0, 1.0) * (1.0 - smoothstep(0.25, 1.1, fw)) * smoothstep(0.40, 0.60, vnoise(p * 0.012 + 3.0));
    c *= mix(1.0, 0.66 + 0.68 * clump, 0.75 * f2) * mix(1.0, 0.70 + 0.60 * tuft, 0.8 * f1);
    c = mix(c, vec3(0.168, 0.132, 0.094) * (0.72 + 0.56 * tuft) * (0.80 + 0.4 * mid), o.bare);
    // 토끼풀꽃과 민들레
    if f1 > 0.0 && season < 1.7 { let g = p / 0.23; let h = hash2(floor(g)); let r = length((fract(g) - 0.5 - (h - 0.5) * 0.7) * 0.23); c = mix(c, select(vec3(0.62, 0.62, 0.56), vec3(0.62, 0.42, 0.03), h.y > 0.72), (1.0 - smoothstep(0.010, 0.010 + 0.007 + fw, r)) * step(hash1(floor(g) + 5.0), 0.05 + 0.50 * clover) * f1 * (1.0 - o.bare)); }
    let e = 0.09; o.n = vec2(0.0); if f2 > 0.05 { o.n = (vec2(vnoise(wp_ * 2.9 + vec2(e * 2.9, 0.0)), vnoise(wp_ * 2.9 + vec2(0.0, e * 2.9))) - clump) * vec2(-1.0) * 1.35 * f2 * (1.0 - 0.6 * o.bare); } o.c = c; return o;
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let N = normalize(vin.world_normal); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    let dist = length(wp - view.world_position); let near = 1.0 - smoothstep(80.0, 500.0, dist);
    // ext.xy: 지표 자료의 시작 좌표(월드), z: 칸 크기, w: 0=가까운 타일 1=전체 자료 2=자료 밖(산지)
    // 가까운 타일의 그림은 한 장에 모여 있다: 꼬리표에서 제자리와 타일 번호를 읽는다 (lod.rs)
    var org = ext.xy; var room = vec2<i32>(textureDimensions(cover));
    if ext.w < 0.5 { let tag = get_tag(vin.instance_index); room = vec2(264); seat = vec2<i32>(vec2(tag & 15u, (tag >> 4u) & 15u)) * 264; org = vec2<f32>(vec2<i32>(vec2((tag >> 8u) & 255u, (tag >> 16u) & 255u)) - 128) * 512.0 - 8.0; }
    var c = vec3(0.0); var rough = 0.0; var green = 0.0; var layer = 3; var scale = 0.2; var wood = 0.0; var slab = 0.0; var edge = 0.0; var yard = 0.0; var pitch = 0.0;
    if ext.w > 1.5 {
        let slope = 1.0 - N.y; let l = lay(select(5u, 2u, slope > 0.004 || wp.y > 60.0), w.season);
        c = l.c; rough = l.rough; green = 1.0; layer = l.layer; scale = l.scale; wood = smoothstep(0.003, 0.012, slope);
        if wp.y < 1.2 { c = vec3(0.045, 0.062, 0.062); rough = 0.25; wood = 0.0; }
    } else {
        let size = room; let jit = (vec2(vnoise(gp * 0.55), vnoise(gp * 0.55 + 31.0)) - 0.5) * mix(1.1, 0.30, w.town) * select(0.0, 1.0, ext.w < 0.5);
        let q = (gp - org) / ext.z - 0.5 + jit; let i = floor(q); let f = smoothstep(vec2(0.0), vec2(1.0), fract(q));
        // 바위산: 화강암이 드러난 곳 사이사이를 숲이 메운다
        let tors = 1.0 - smoothstep(0.54, 0.60, fbm(gp / 21.0) * 0.62 + 0.38 * vnoise(gp * vec2(0.13, 0.05)));
        // 둘레 16칸을 매끄럽게 섞은 뒤 가장 짙은 두 종류만 남겨 또렷하게 가른다: 비스듬한 잔디밭 가장자리가 계단처럼 보이지 않는다
        var ids = array<u32, 4>(99u, 99u, 99u, 99u); var ws = array<f32, 4>(0.0, 0.0, 0.0, 0.0);
        if ext.w < 0.5 && dist < 420.0 {
            // (사람이 낸 길과 잔디밭의 경계는 반듯하므로 여기서는 자리를 거의 흔들지 않는다)
            let q3 = (gp - org) / ext.z - 0.5 + jit * 0.10; let i3 = floor(q3); let bx = spline(q3.x - i3.x); let by = spline(q3.y - i3.y);
            var wide = false; @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { wide = dist < 180.0; }
            if wide { // 가까이는 둘레 36칸을 넓게 섞어, 비스듬한 산책로 가장자리가 물결치지 않게 한다 (그래픽 '낮음'에서는 16칸)
                let fr = q3 - i3; var gx: array<f32, 6>; var gy: array<f32, 6>;
                for (var n = 0; n < 6; n++) { let d = vec2(f32(n) - 2.0) - fr; let g = exp(-d * d * 0.60); gx[n] = g.x; gy[n] = g.y; }
                for (var n = 0; n < 36; n++) {
                    let o = vec2(n % 6, n / 6); let id = cls(vec2<i32>(i3) + o - 2, size); let wt = gx[o.x] * gy[o.y] * select(1.0, 0.004, id == 20u);
                    for (var k = 0; k < 4; k++) { if ids[k] == id || ids[k] == 99u { ids[k] = id; ws[k] += wt; break; } }
                }
            } else { for (var n = 0; n < 16; n++) {
                let o = vec2(n & 3, n >> 2u); let id = cls(vec2<i32>(i3) + o - 1, size); let wt = bx[o.x] * by[o.y] * select(1.0, 0.004, id == 20u);
                for (var k = 0; k < 4; k++) { if ids[k] == id || ids[k] == 99u { ids[k] = id; ws[k] += wt; break; } }
            } }
            var a1 = 0; for (var k = 1; k < 4; k++) { if ws[k] > ws[a1] { a1 = k; } } var a2 = select(0, 1, a1 == 0); for (var k = 0; k < 4; k++) { if k != a1 && ws[k] > ws[a2] { a2 = k; } }
            let l1 = lay(ids[a1], w.season); let l2 = lay(select(ids[a2], ids[a1], ids[a2] == 99u), w.season); let gap = clamp((ws[a1] - ws[a2]) / max(ws[a1] + ws[a2], 1e-4) + select((vnoise(gp * 0.9) - 0.5) * 0.45, 0.0, l1.slab + l2.slab > 0.5), 0.0, 1.0);
            let e = max(0.05, fwidth(q3.x) + fwidth(q3.y)); let ge = clamp(fwidth(gap) * 1.2, 0.03, e); let m = 0.5 + 0.5 * clamp(gap / mix(ge, max(e, 0.5), step(1.2, l1.green + l2.green)), 0.0, 1.0);
            for (var k = 0; k < 4; k++) { ws[k] = select(0.0, select(1.0 - m, m, k == a1), k == a1 || k == a2); }
            // 잔디와 포장이 만나는 자리의 낮은 돌 경계석
            edge = clamp((0.055 + ge * 0.5 - gap) / ge, 0.0, 1.0) * min(1.0, 0.13 / ge) * step(0.5, abs(l1.green - l2.green)) * step(0.5, max(l1.slab, l2.slab)) * (1.0 - smoothstep(60.0, 160.0, dist));
        } else {
            for (var k = 0; k < 4; k++) { let o = vec2(f32(k & 1), f32(k >> 1u)); let a = mix(1.0 - f, f, o); ids[k] = cls(vec2<i32>(i + o), size); ws[k] = a.x * a.y * select(1.0, 0.004, ids[k] == 20u); } // 건물 발치는 둘레의 바닥을 따른다
        }
        var best = 0.0; var sum = 0.0;
        for (var k = 0; k < 4; k++) {
            let wt = ws[k]; let id = ids[k]; if wt <= 0.0 { continue; } sum += wt;
            let l = lay(id, w.season); wood += wt * select(select(0.0, tors, id == 13u), 1.0, id == 2u); c += l.c * wt; rough += l.rough * wt; green += l.green * wt; slab += l.slab * wt; yard += select(0.0, wt, id == 0u || id == 7u); pitch += select(0.0, wt, id == 3u || id == 10u || id == 17u);
            if wt > best { best = wt; layer = l.layer; scale = l.scale; }
        }
        c /= sum; rough /= sum; green /= sum; slab /= sum; wood /= sum; yard /= sum; pitch /= sum;
        // 멀리서는 도시 바닥에 도로와 건물 색이 섞인 결이 보인다
        if ext.w > 0.5 && green < 0.5 { c *= 0.75 + 0.5 * vnoise(gp / 23.0); }
    }
    // 바닥 포장: 광화문광장은 밝은 화강석 판, 다른 공원과 광장은 자리마다 잿빛 블록, 물 빠지는 콘크리트, 붉은 벽돌 블록
    slab = smoothstep(0.42, 0.58, slab); let plaza = 1.0 - smoothstep(620.0, 760.0, length(gp - vec2(4627.0, -5300.0))); var flag: Pave; flag.c = vec3(0.24); flag.n = vec2(0.0); flag.rough = 0.8;
    if slab > 0.0 { // 포장이 있는 자리에서만 무늬를 셈한다
        if plaza > 0.01 { flag = pave(gp, vec2(0.6, 0.3)); }
        if plaza < 0.99 { var o = park_slab(gp); o.c = mix(o.c, flag.c, plaza); flag.c = o.c; flag.n = o.n; flag.rough = o.rough; }
    }
    let dx = dpdx(gp) * scale; let dy = dpdy(gp) * scale;
    var t = texg(layer, gp * scale, dx, dy); var t2 = texg(layer, gp.yx * scale * 0.23 + 0.37, dx.yx * 0.23, dy.yx * 0.23);
    // 풀 사진의 얼룩덜룩한 색은 누르고 결만 쓴다
    t = mix(t, vec3(dot(t, vec3(0.333))), 0.70 * green); t2 = mix(t2, vec3(dot(t2, vec3(0.333))), 0.85 * green);
    c *= mix(vec3(1.0), t, 0.35 + 0.4 * near) * mix(vec3(1.0), t2, 0.5);
    c *= 0.72 + 0.56 * fbm(gp * 0.021); c = mix(c, c * vec3(1.10, 1.01, 0.80), green * smoothstep(0.45, 0.75, fbm(gp * 0.06 + 9.0)) * mix(0.7, 0.25, clamp(w.season - 2.0, 0.0, 1.0)));
    let fine_ = length(fwidth(gp)); let lawn = clamp(green * 1.7 - 0.7, 0.0, 1.0) * (1.0 - wood) * select(1.0, 0.0, ext.w > 1.5); var mn = vec2(0.0); if lawn > 0.01 { let m = mead(gp, c, w.season, fine_); c = mix(c, m.c, lawn); mn = m.n * lawn; rough = mix(rough, 0.95, m.bare * lawn); }
    // 발밑의 잔디는 잎 하나하나가 드러난다
    let leafy = clamp(green * 1.5 - 0.5, 0.0, 1.0) * (1.0 - smoothstep(0.010, 0.045, length(fwidth(gp)))); c *= mix(1.0, 0.58 + 0.84 * mix(vnoise(gp * vec2(62.0, 31.0)), vnoise(gp.yx * vec2(97.0, 48.0) + 7.0), 0.5), leafy);
    var yn = vec2(0.0); if yard > 0.02 && w.town > 0.0 && ext.w < 0.5 && dist < 520.0 { let y = lot(gp); let k = yard * y.k * w.town * (1.0 - smoothstep(380.0, 520.0, dist)); c = mix(c, y.c, k); rough = mix(rough, y.rough, k); yn = y.n * k; yard = k; } else { yard = 0.0; }
    c = mix(c, flag.c * mix(1.0, 1.10, plaza), slab); rough = mix(rough, 0.98, slab);
    if ext.w < 0.5 && dist < 150.0 { let firm = max(slab, yard); if firm > 0.02 { c *= mix(1.0, trodden(gp, fine_), firm * (1.0 - smoothstep(100.0, 150.0, dist))); } }
    c = mix(c, vec3(0.31, 0.305, 0.29) * (0.80 + 0.3 * hash1(floor(gp / 1.0))), edge);
    if ext.w < 0.5 && dist < 320.0 && w.season > 1.4 { let l = litter(gp, w.season, fine_, mix(0.42, 0.85, clamp(green, 0.0, 1.0)) * (1.0 - 0.8 * pitch)); c = mix(c, l.rgb, l.a); rough = mix(rough, 0.85, l.a); }
    var bn = vec2(0.0); var bk = 0.0; if ext.w < 0.5 && wp.y < 6.9 && dist < 900.0 { let q = bank(gp, wp.y, N, c); bk = q.k; c = mix(c, q.c, bk); rough = mix(rough, q.rough, bk); bn = q.n * (1.0 - smoothstep(80.0, 260.0, dist)); }
    let b = bumpg(layer, gp * scale, dx, dy);
    let fw = length(fwidth(gp)); wood = smoothstep(0.35, 0.65, wood + (vnoise(gp / 14.0) - 0.5) * 0.5) * select(1.0, 0.12 + 0.78 * smoothstep(60.0, 420.0, dist), ext.w < 0.5); var GN = ground_normal(N, mix(mix(mix(b.xy * 0.7 * near + mn, yn, yard), flag.n, slab), bn, bk), 1.0);
    if wood > 0.0 {
        let fine = sqrt(length(dpdx(gp)) * length(dpdy(gp))) * 1.3; let q = canopy(gp, w, fine); let e = max(2.5, fine); c = mix(c, q.rgb * select(vec3(1.0), vec3(1.95, 1.90, 1.60), ext.w > 0.5) * mix(1.0, select(0.72, 0.40, ext.w > 0.5), smoothstep(0.4, 1.0, w.cloud)), wood); // 먼 숲은 나무를 세운 가까운 숲과 밝기를 맞춘다
        let g = (vec2(canopy(gp + vec2(e, 0.0), w, fine).w, canopy(gp + vec2(0.0, e), w, fine).w) - q.w) / e; GN = normalize(GN - vec3(g.x, 0.0, g.y) * 9.0 * wood);
    }
    c = pale(c, 0.55 * slab);
    var s = surf(c, clamp(mix(rough * (0.6 + 0.5 * b.z), flag.rough, slab), 0.3, 1.0), GN);
    s.refl = 0.35;
    let town = (1.0 - clamp(green, 0.0, 1.0)) * (1.0 - smoothstep(0.025, 0.10, 1.0 - N.y));
    s.glow = c * street_glow(w, 0.0) * select(0.75 * town + 0.22 * (1.0 - smoothstep(0.025, 0.10, 1.0 - N.y)), 0.03, ext.w > 1.5) * (1.0 - 0.95 * wood);
    s.glow += c * lamp_hue(gp) * town * (1.0 - 0.95 * wood) * (1.0 - 0.96 * pitch) * far_pool(gp, w, dist) * 27.0; // 밤의 운동장은 불이 꺼져 있다
    // 먼 시가지의 불빛 알갱이
    if ext.w > 0.5 && ext.w < 1.5 && w.night > 0.0 { s.glow += lamp_hue(gp) * town * (1.0 - wood) * (1.0 - smoothstep(0.004, 0.02, 1.0 - N.y)) * w.night * step(0.84, hash1(floor(gp / 14.0))) * 22.0 * smoothstep(1200.0, 5000.0, dist); }
    return shade(vin, front, slush(s, weather(s, w, gp, N.y, mix(-0.2, 0.05, slab), N), w, gp, (0.10 + 0.52 * smoothstep(0.34, 0.62, fbm(gp * 0.045) * 0.65 + fbm(gp * 0.23 + 9.0) * 0.35)) * slab * smoothstep(0.98, 0.995, N.y)));
}
