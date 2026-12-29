import bevy_pbr::render::mesh_functions::{get_tag, get_world_from_local};
import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler, emissive_texture, emissive_sampler};
// 지하철역과 열차 (depot.rs). 색.r = 재질, 색.gba = 빛깔이나 무늬, uv = m로 잰 자리, uv_b = (등 줄의 방향, 천장까지의 높이)
// 꼬리표: 노선 빛깔 rgb565 | 바깥 공기 << 16 | 열차 << 17. ext.w: 0 단단한 것, 2 글자, 3 유리, 4 비치는 바닥, 5 바닥 밑의 깊이 판
const LUX: f32 = 158.0; // 흰 종이가 역 안에서 내는 밝기에 가깝다 (노출 7.2에서 0.9)
struct Lamps { on: f32, wide: f32 };
// 천장 등의 배열: q의 둘레 blur m를 평균 낸 등의 몫. 0 대합실 1 승강장 2 통로 3 열차 4 없음
// hw: 섬식 승강장의 반너비 (아니면 0). 승강장은 끝에서 잰 거리로 센다
fn lamps(k: i32, q: vec2<f32>, blur: vec2<f32>, hw: f32) -> f32 {
    if k == 0 { // 짧은 줄 등과 그 사이의 둥근 매입등
        let p = vec2<f32>(3.6, 4.2); let u = q / p; let d = (fract(u) - 0.5) * p; let far = 0.0081 + dot(blur, blur) * 0.25; let e2 = abs(d) - p * 0.5;
        return band(u.x, 0.32, 0.68, blur.x / p.x) * band(u.y, 0.484, 0.516, blur.y / p.y) + 0.0081 / far * exp(-dot(e2, e2) / far); }
    if k == 1 { // 승강장 끝을 따라 두 줄, 안쪽에는 4 m마다 가로로 두 줄
        let v = select(q.y, hw - abs(q.y), hw > 0.0); let f = fract(q.x / 4.0) * 4.0; let a = (stripe(v, 0.87, 0.925, blur.y) + stripe(v, 1.005, 1.06, blur.y)) * band(q.x / 1.27, 0.02, 0.98, blur.x / 1.27);
        return a + (stripe(f, 1.90, 1.955, blur.x) + stripe(f, 2.045, 2.10, blur.x)) * (stripe(v, 2.15, 3.40, blur.y) + stripe(v, 4.60, 5.85, blur.y)); }
    if k == 2 { return stripe(q.y, -0.15, 0.15, blur.y) * band(q.x / 2.4, 0.22, 0.78, blur.x / 2.4); }
    if k == 3 { return (stripe(q.y, -0.80, -0.62, blur.y) + stripe(q.y, 0.62, 0.80, blur.y)) * band(q.x / 1.9, 0.012, 0.988, blur.x / 1.9); }
    return 0.0;
}
fn amount(k: i32) -> f32 { return select(select(select(0.0135, 0.031, k == 1), 0.09, k == 2), 0.13, k == 3); }
const WHITE: vec3<f32> = vec3<f32>(1.0, 0.985, 0.950);
// 매끈한 것에 비치는 방: 위로는 등 줄이 있는 천장, 옆으로는 벽, 아래로는 바닥
fn around(k: i32, q: vec2<f32>, R: vec2<f32>, ry: f32, up: f32, rough: f32, hw: f32) -> vec3<f32> {
    let wall = vec3(0.42, 0.415, 0.40); let y = clamp(ry, -1.0, 1.0);
    if y > 0.03 {
        let t = up / y; let hit = q + R * t; let blur = vec2(0.05) + (0.02 + rough * 1.1) * t * vec2(1.0, 1.0) + rough * t * 0.6 * abs(R); let far = exp(-t * 0.030);
        let l = lamps(k, hit, blur, hw); return mix(wall, vec3(0.40, 0.395, 0.38) + WHITE * select(11.0, 26.0, k < 2) * l, far * smoothstep(0.03, 0.16, y));
    }
    return mix(wall, vec3(0.25, 0.245, 0.235), smoothstep(0.05, 0.6, -y));
}
fn lit_by(k: i32, N: vec3<f32>, up: f32, q: vec2<f32>, hw: f32, flat_: bool) -> f32 {
    // 천장을 덮은 고른 등: 바닥은 위를 다 보고, 벽은 절반, 천장은 바닥에 되비친 빛만 받는다
    let top = max(N.y, 0.0); let low = max(-N.y, 0.0); let side = 1.0 - abs(N.y); var e = 0.86 * top + 0.62 * side + 0.44 * low;
    if flat_ && N.y > 0.0 { let g = min(lamps(k, q, vec2(up * 1.5 + 0.4), hw) / amount(k), 3.0); e *= mix(1.0, g, 0.22); }
    return e + side * 0.34 * exp(-max(up, 0.0) * 1.5);
}
// 돌림판 바닥: 60 cm 갈아 낸 화강석. 판마다 빛깔이 조금씩 다르고 자주 밟는 곳은 윤이 죽었다
struct Slab { c: vec3<f32>, r: f32, n: vec2<f32> };
fn slab(q: vec2<f32>, size: vec2<f32>, tone: vec3<f32>, spot: f32) -> Slab {
    var o: Slab; let e = max(fwidth(q), vec2(1e-4)); let u = q / size; let id = floor(u); let h = hash2(id); let far = smoothstep(0.3, 1.0, max(e.x / size.x, e.y / size.y)); let turn = select(q, q.yx, h.y > 0.5) + h * 7.0;
    // 화강석 알갱이: 5 mm와 9 mm의 희고 검은 점. 멀어지면 고르게 섞인다
    let s0 = hash2(floor(q / 0.0052) + 0.5); let s1 = hash2(floor((q + 3.7) / 0.0094) + 0.5); let near = 1.0 - smoothstep(0.35, 1.3, max(e.x, e.y) / 0.0075); let mid = vnoise(q * 46.0) * 0.6 + vnoise(q * 19.0) * 0.4;
    let grit = 1.0 + spot * ((step(0.80, s0.x) * 0.75 - step(s0.y, 0.17) * 0.62 + step(0.90, s1.x) * 0.55 - step(s1.y, 0.12) * 0.60) * near + (mid - 0.5) * 0.45 * (1.0 - smoothstep(0.25, 0.9, max(e.x, e.y) / 0.022)));
    let g = scan(9, turn, 0.55); let j = clamp(band(u.x, 0.0, 0.004 / size.x, e.x / size.x) + band(u.y, 0.0, 0.004 / size.y, e.y / size.y), 0.0, 1.0); let wear = fbm(q * 0.31); let scuff = smoothstep(0.62, 0.80, fbm(q * vec2(2.3, 1.7) + 11.0));
    o.c = tone * mix(0.94 + 0.12 * h.x, 1.0, far) * mix(vec3(1.0), g.c, 0.55 - 0.3 * spot) * max(grit, 0.2) * (1.0 - 0.55 * j) * (0.93 + 0.12 * wear) * (1.0 - 0.10 * scuff); o.r = 0.19 + 0.17 * wear * wear + 0.10 * scuff + 0.4 * j + (g.r - 0.55) * 0.10; o.n = (h - 0.5) * 0.0045 * (1.0 - far) + g.n * 0.012; return o;
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    if ext.w > 4.5 { var o: FragmentOutput; o.color = main_pass_post_lighting_processing(pbr_input_from_standard_material(vin, front), vec4(0.0, 0.0, 0.0, 1.0)); return o; } // 바닥 밑의 깊이 판
    let w = world(); let tag = get_tag(vin.instance_index); let kind = i32(round(vin.color.r * 255.0)); let par_ = vin.color.gba * 255.0; let airy = ((tag >> 16u) & 1u) == 1u; let car = ((tag >> 17u) & 1u) == 1u; let mall = ((tag >> 18u) & 1u) == 1u; let lux = LUX * select(1.0, 1.24 * pow(peek(view.exposure), 1.28), mall);
    let wp = vin.world_position.xyz; let q = vin.uv; let up = max(vin.uv_b.y, 0.02); var N = normalize(vin.world_normal); let geo = N; let V = normalize(view.world_position - wp); let ang = vin.uv_b.x; let dist = distance(view.world_position, wp);
    let M = get_world_from_local(vin.instance_index); let D = normalize(M[0].xz * cos(ang) + M[2].xz * sin(ang)); let S = vec2(-D.y, D.x); let e = max(fwidth(q), vec2(1e-4)); let line = vec3(f32((tag >> 11u) & 31u) / 31.0, f32((tag >> 5u) & 63u) / 63.0, f32(tag & 31u) / 31.0); let tint = pow(vin.color.gba, vec3(2.2));
    let T = normalize(select(vec3(-N.z, 0.0, N.x), vec3(D.x, 0.0, D.y), abs(N.y) > 0.7)); let B = cross(N, T);
    var c = tint; var rough = 0.5; var metal = 0.0; var glow = vec3(0.0); var occ = 1.0; var lk = i32(round(par_.x)); var isle = false; var hw = 0.0; var flat_ = false; var alpha = 1.0; var brushed = 0.0; var n2 = vec2(0.0); var flip = 1.0;
    let dirt = fbm(vec2(dot(wp.xz + w.origin, vec2(0.7, 0.7)), wp.y) * 1.3);
    if ext.w > 1.5 && ext.w < 2.5 { // 글자: 거리장
        let t = textureSample(base_color_texture, base_color_sampler, q); let px = length(vec2(length(dpdx(q)), length(dpdy(q)))) * 4096.0 * 0.7071; let on = clamp((t.x - 0.5) / clamp(px / 12.0, 0.004, 0.5) + 0.5, 0.0, 1.0); if on < 0.02 { discard; } alpha = on; rough = 0.35; lk = 4;
        if vin.uv_b.y > 50.0 { glow = tint * 1.6; } }
    else if ext.w > 2.5 && ext.w < 3.5 { // 유리: 비치는 것만 더한다
        let nv = abs(dot(N, V)); if dot(N, V) < 0.0 { N = -N; } let F = 0.04 + 0.96 * pow(1.0 - nv, 5.0); let R = reflect(-V, N); let smudge = smoothstep(0.45, 0.8, fbm(q * vec2(3.0, 2.2) + 5.0)); var env = around(1, vec2(0.0), vec2(dot(R.xz, D), dot(R.xz, S)), R.y, up, 0.06, 0.0) * lux;
        if airy { env = sky_at(w, R, 0.1); } var o: FragmentOutput; let a = clamp(F * 0.8 + 0.035 + 0.05 * smudge, 0.0, 0.9); let body = vec3(0.55, 0.62, 0.60) * lux * 0.30 * select(1.0, dot(w.amb, vec3(0.33)) / LUX, airy); let q0 = pbr_input_from_standard_material(vin, front);
        let shade_ = select(a, max(a, 0.46), lk == 1); // 스크린도어의 짙은 유리
        o.color = main_pass_post_lighting_processing(q0, vec4((env * F * 0.9 + body * (0.03 + 0.10 * smudge)) * view.exposure, shade_)); return o; }
    else if kind == 0 { // 바닥
        let kind_ = lk >> 3u; lk = lk & 7; flat_ = true; isle = par_.y > 0.5; if isle { hw = par_.z / 20.0; } else if par_.z > 0.5 { flip = -1.0; }
        var tone = vec3<f32>(0.50, 0.475, 0.435); var spot = 0.35; var size = 0.6; if kind_ == 1 { tone = vec3<f32>(0.50, 0.405, 0.325); spot = 1.0; size = 0.4; } if kind_ == 2 { tone = vec3<f32>(0.215, 0.212, 0.21); spot = 0.5; } if kind_ == 3 { tone = vec3<f32>(0.56, 0.555, 0.54); spot = 0.5; } if kind_ == 4 { tone = vec3<f32>(0.50, 0.42, 0.33); spot = 0.6; }
        if mall { size = 1.2; spot = 0.12; tone = vec3<f32>(0.66, 0.64, 0.60); if kind_ == 1 { tone = vec3<f32>(0.60, 0.54, 0.46); } if kind_ == 3 { tone = vec3<f32>(0.70, 0.685, 0.655); } if kind_ == 4 { tone = vec3<f32>(0.60, 0.47, 0.35); spot = 0.5; } if kind_ == 6 { tone = vec3<f32>(0.70, 0.63, 0.53); } }
        let s = slab(q, vec2(size), tone, spot); c = s.c; rough = s.r; n2 = s.n;
        if mall && (kind_ == 6 || kind_ == 3) { // 대리석: 판마다 방향이 조금씩 다른 결이 굽이치며 끊겼다 이어진다
            let o1 = hash2(floor(q / size)) * 9.0; let di = vec2(0.82, 0.57) * select(1.0, -1.0, o1.x > 4.5); let wv = fbm(q * 0.8 + o1) * 1.5 + fbm(q * 3.1 + o1.yx) * 0.34; let v1 = abs(fract(dot(q, di) * 0.42 + wv + o1.y) - 0.5) * 2.0; let v2 = abs(fract(dot(q, di.yx) * 0.95 + wv * 1.7 + o1.x) - 0.5) * 2.0;
            let on1 = smoothstep(0.42, 0.72, fbm(q * 0.7 + o1.yx + 4.0)); let on2 = smoothstep(0.45, 0.75, fbm(q * 1.3 + o1 + 8.0)); c *= 1.0 - (0.15 * smoothstep(0.050, 0.0, v1) + 0.07 * smoothstep(0.30, 0.0, v1)) * on1 - 0.08 * smoothstep(0.045, 0.0, v2) * on2; c *= 0.95 + 0.10 * fbm(q * 1.7 + o1); rough *= 0.62; }
        if kind_ == 5 { let cut_ = smoothstep(0.80, 0.93, fbm(q * vec2(0.9, 7.0) + 3.0)) + smoothstep(0.82, 0.95, fbm(q.yx * vec2(1.1, 8.0) + 21.0)); c = vec3(0.70, 0.76, 0.80) * (0.92 + 0.14 * fbm(q * 0.6)) + 0.10 * cut_; rough = 0.10 + 0.22 * cut_ + 0.10 * fbm(q * 2.0); n2 = vec2(0.0); }
        if lk == 1 { let v = select(q.y, abs(q.y), isle); let dark = stripe(v, -0.02, 0.30, e.y); if !isle { c = mix(c, c * vec3(0.36, 0.37, 0.40), dark); } } }
    else if kind == 1 { // 벽: 가로로 긴 판. 이음매는 3 mm, 판마다 휨이 달라 비친 빛이 어긋난다
        let u = q / vec2(1.2, 0.6); let id = floor(u); let h = hash2(id + 3.0); let j = clamp(band(u.x, 0.0, 0.004, e.x / 1.2) + band(u.y, 0.0, 0.007, e.y / 0.6), 0.0, 1.0); let g = scan(9, q + h, 0.8);
        c = tint * (0.955 + 0.07 * h.x) * mix(vec3(1.0), g.c, 0.14) * (1.0 - 0.60 * j); rough = 0.24 + 0.10 * dirt; n2 = (h - 0.5) * 0.010 + (fract(u) - 0.5) * vec2(0.006, 0.004) * smoothstep(0.03, 0.006, max(e.x, e.y)); lk = 0;
        let low = exp(-max(q.y, 0.0) * 3.2); c *= 1.0 - 0.22 * low * dirt; occ = (1.0 - 0.38 * exp(-max(q.y, 0.0) * 5.0)) * (1.0 - 0.30 * exp(-up * 5.0)); }
    else if kind == 2 { // 천장: 흰 금속판과 줄 등
        let kind_ = lk >> 3u; lk = lk & 7; flat_ = true; if par_.y > 0.5 { hw = par_.z / 20.0; } let p = select(select(vec2(1.2, 0.6), vec2(0.6, 1.2), lk == 2), vec2(3.0, 0.45), lk == 0); var u = q / p; if lk == 0 { u.x += 0.37 * floor(u.y); } let id = floor(u); let h = hash2(id + 7.0); let j = clamp(band(u.x, 0.0, 0.006, e.x / p.x) + band(u.y, 0.0, 0.011, e.y / p.y), 0.0, 1.0); c = select(vec3<f32>(0.80, 0.80, 0.785), vec3<f32>(0.70, 0.645, 0.565), kind_ == 0) * (0.95 + 0.08 * h.x) * (1.0 - 0.72 * j); rough = 0.42; isle = par_.y > 0.5; if kind_ == 2 { c = vec3(0.86); }
        let l = lamps(lk, q, e * 1.2, hw) * select(1.0, 0.0, lk == 1 && kind_ != 2 && select(q.y, hw - abs(q.y), hw > 0.0) < 1.2); glow = WHITE * select(7.5, 14.0, lk < 2) * min(l, 1.0); if airy && !car { occ = 0.42; } c = mix(c, vec3(0.9), l); n2 = (h - 0.5) * 0.006;
        let k7 = q / vec2(7.2, 4.2) + vec2(0.31, 0.27); let round_ = length((fract(k7) - 0.5) * vec2(7.2, 4.2)); c *= 1.0 - 0.45 * (smoothstep(0.075 + e.x, 0.070, round_) - smoothstep(0.055 + e.x, 0.050, round_));
        let grid = abs((fract(q / vec2(10.8, 8.4) + vec2(0.13, 0.41)) - 0.5) * vec2(10.8, 8.4)); if lk == 0 && max(grid.x, grid.y * 2.0) < 0.30 { c *= 0.30 + 0.55 * step(0.45, fract(q.y / 0.03)) * smoothstep(0.02, 0.008, e.y); } }
    else if kind == 3 { c = vec3(0.02); glow = tint * 3.2; lk = 4; } // 불빛
    else if kind == 4 { metal = 1.0; c = vec3(0.60, 0.605, 0.60); brushed = select(0.6, 1.0, lk == 1); rough = select(0.20, 0.30, lk == 1); let g = vnoise(vec2(q.x * 2.0, q.y * 420.0)); c *= 0.94 + 0.10 * mix(g, 0.5, smoothstep(0.001, 0.006, e.y)); c *= 1.0 - 0.10 * smoothstep(0.5, 0.8, dirt); lk = 0; }
    else if kind == 5 { rough = 0.38; c *= 0.96 + 0.06 * dirt; lk = 0; }
    else if kind == 6 { // 도상: 콘크리트(0, 1)나 자갈(2). 침목이 60 cm마다
        let hard = lk < 2; let v = q.x / 0.6; let s = scan(select(0, 7, hard), q * vec2(1.0, 1.0), select(1.1, 1.6, hard)); c = mix(vec3(0.20, 0.185, 0.17), vec3(0.24, 0.235, 0.225), select(0.0, 1.0, hard)) * s.c * (0.75 + 0.4 * dirt); rough = 0.9; n2 = s.n * 0.7;
        let tie = band(v, 0.28, 0.72, e.x / 0.6) * smoothstep(1.32, 1.28, q.y); c = mix(c, vec3(0.30, 0.29, 0.27) * s.c, tie * 0.85); let rust = exp(-abs(q.y - 0.7535) * 9.0); c = mix(c, vec3(0.13, 0.075, 0.045), rust * 0.6); lk = 4; }
    else if kind == 7 { metal = 1.0; c = select(vec3(0.17, 0.10, 0.07), vec3(0.62, 0.61, 0.60), lk == 1); rough = select(0.75, 0.17, lk == 1); metal = select(0.3, 1.0, lk == 1); brushed = 1.0; lk = 4; }
    else if kind == 8 { // 점자블록: 30 cm 판에 점 36개나 선
        let line_ = lk == 1; c = vec3(0.70, 0.43, 0.075) * (0.86 + 0.14 * dirt); let u = q / 0.05; let f = fract(u) - 0.5; let d = select(length(f), abs(f.y), line_) * 0.05; let k = 1.0 - smoothstep(0.003, 0.016, max(e.x, e.y)); let g = smoothstep(0.0165, 0.0115, d); n2 = select(normalize(f + 1e-4), vec2(0.0, sign(f.y)), line_) * smoothstep(0.004, 0.0, abs(d - 0.014)) * 0.9 * k; c *= 1.0 - 0.28 * smoothstep(0.004, 0.0, abs(d - 0.0165)) * k + 0.05 * g; let j = band(q.x / 0.3, 0.0, 0.012, e.x / 0.3); c *= 1.0 - 0.5 * j; rough = 0.45; lk = 0; }
    else if kind == 9 { // 콘크리트: 승강장 옆면, 터널 천장과 벽
        let s = scan(10, q, 2.4); let gr = grime(vec2(q.x / 5.0, -q.y / 5.2)); let deep = lk == 3 || lk == 4 || lk == 1; c = vec3(0.40, 0.392, 0.375) * s.c * (0.72 + 0.45 * dirt); c *= 1.0 - 0.45 * gr.r - 0.25 * gr.g; rough = 0.86; n2 = s.n * 0.6;
        if lk == 4 { let t = floor(q.x / 12.0); let f = fract(q.x / 12.0); let lp = smoothstep(0.035, 0.030, abs(f - 0.5)) * stripe(q.y, 2.98, 3.08, e.y); glow = WHITE * 3.0 * lp; occ = 0.05 + 0.60 * exp(-length(vec2((f - 0.5) * 12.0, (q.y - 2.6) * 0.8)) * 0.42); }
        else if lk == 3 { let f = fract(q.x / 12.0); occ = 0.04 + 0.16 * exp(-abs((f - 0.5) * 12.0) * 0.5) * exp(-q.y * 0.5); }
        else if lk == 1 { occ = 0.30; } else if lk == 2 { occ = 0.72; } else { occ = 0.42; } let ring = band(q.x / 1.5, 0.0, 0.010, e.x / 1.5); if deep { c *= 1.0 - 0.45 * ring; } lk = 4; }
    else if kind == 10 { // 화강석 계단
        let s = scan(9, q, 0.7); c = vec3(0.45, 0.44, 0.42) * s.c * select(1.0, 0.78, lk == 1) * (0.88 + 0.18 * dirt); rough = 0.42 + 0.2 * dirt; let e2 = band(q.x / 0.9, 0.0, 0.004, e.x / 0.9); c *= 1.0 - 0.3 * e2; lk = 2; }
    else if kind == 11 && lk >= 200 { // 노선도: 흰 종이
        c = textureSample(base_color_texture, base_color_sampler, q).rgb * 0.86; rough = 0.35; lk = 1; }
    else if kind == 21 { // 법랑 색판: 검은 이음매. uv.x가 10 언저리면 기둥의 한 면, 20 넘으면 이어진 띠
        var j = 0.0; let y = q.y; let w0 = 0.0055; if q.x < 5.0 { j = band(q.x / 0.88, 0.0, 0.0125, e.x / 0.88); } else if q.x < 15.0 { j = stripe(abs(q.x - 10.0), 0.235, 0.245, e.x) + stripe(abs(q.x - 10.0), 0.352, 0.372, e.x) * 0.5; } else { j = band(q.x / 2.4, 0.0, 0.0045, e.x / 2.4); }
        if q.x < 15.0 { j += stripe(y, 1.42 - w0, 1.42 + w0, e.y) + stripe(y, 2.36 - w0, 2.36 + w0, e.y) + stripe(y, 2.74 - w0, 2.74 + w0, e.y); } else { j += band(y / 0.19, 0.0, 0.020, e.y / 0.19) * 0.6; }
        let id = floor(vec2(q.x / 0.47, y / 0.95)); let h = hash2(id + 11.0); c = tint * (0.93 + 0.12 * h.x) * (1.0 - 0.18 * dirt) * (1.0 - 0.86 * clamp(j, 0.0, 1.0)); rough = 0.13 + 0.10 * dirt + 0.3 * j; n2 = (h - 0.5) * 0.012 + vec2(vnoise(q * 1.7) - 0.5, vnoise(q * 1.7 + 9.0) - 0.5) * 0.02; lk = 1; occ = 1.0 - 0.30 * exp(-max(q.y, 0.0) * 5.0) * step(q.x, 15.0); }
    else if kind == 11 { // 광고: 게임 안에서 찍은 서울 풍경 포스터
        let id = f32(lk % 8); let cell = vec2(id % 4.0, floor(id / 4.0)); let k = vec2(0.25, 0.5); let edge = max(abs(q.x - 0.5), abs(q.y - 0.5)); let t = textureSampleGrad(emissive_texture, emissive_sampler, (cell + clamp(q, vec2(0.004), vec2(0.996))) * k, dpdx(q) * k, dpdy(q) * k).rgb; let back = 0.90 + 0.10 * cos((q.y - 0.5) * 20.0); c = t * 0.35; glow = select(t, vec3(0.02), edge > 0.497) * back * 1.05; rough = 0.10; lk = 0; }
    else if kind == 22 { // 천창: 창틀 너머의 하늘. 낮에는 희게 넘치고 밤에는 방이 비친다
        let day = clamp(dot(w.amb, vec3(0.33)) / 9000.0, 0.0, 1.0) * (1.0 - w.night); let wide = select(1.6, 2.0, par_.x > 0.5); let u = q / wide; let j = clamp(band(u.x, 0.0, 0.05, e.x / wide) + band(u.y, 0.0, 0.05, e.y / wide), 0.0, 1.0); let h = hash2(floor(u)); let tone = w.amb / max(dot(w.amb, vec3(0.33)), 1.0);
        let R1 = reflect(-V, N); let inn = around(1, vec2(0.0), R1.xz, -abs(R1.y), 6.0, 0.05, 0.0); let nv1 = abs(dot(N, V)); let f1 = 0.05 + 0.6 * pow(1.0 - nv1, 4.0);
        glow = mix(vec3(0.010, 0.014, 0.026) + inn * f1 * (0.7 + 0.6 * h.x), mix(vec3(1.0), tone, 0.6) * 1.55 * day * (0.94 + 0.08 * h.x) + 0.02, clamp(day * 3.0, 0.0, 1.0)) * (1.0 - j); c = vec3(0.70) * j; rough = 0.4; lk = 4; }
    else if kind == 24 { // 멀리 있는 가게의 선반: 칸마다 다른 빛깔의 물건
        let row = floor(q.y / 0.42); let y = fract(q.y / 0.42); let sd = par_.z * 1.7; let run = floor(q.x / 0.9 + hash1(vec2(row, sd)) * 3.0); let hg = hash2(vec2(run + sd, row)); let iw = mix(0.09, 0.26, hg.x); let ix = q.x / iw; let hi = hash2(vec2(floor(ix) + sd, row + 5.0)); let tall = 0.42 + 0.48 * mix(hg.y, hi.x, 0.4); let far = smoothstep(0.35, 1.2, e.x / iw);
        // 가게마다 주된 빛깔이 하나 있고, 나머지는 흰빛·베이지·먹빛·남빛이다
        let own = clamp(abs(fract(hash1(vec2(sd, 3.0)) + (hg.y - 0.5) * 0.12 + vec3(0.0, 0.667, 0.333)) * 6.0 - 3.0) - 1.0, vec3(0.0), vec3(1.0)); let nk = fract(hg.x * 5.0 + sd); var it = select(select(vec3<f32>(0.66, 0.63, 0.57), vec3<f32>(0.40, 0.30, 0.20), nk > 0.40), select(vec3<f32>(0.045, 0.045, 0.052), vec3<f32>(0.10, 0.135, 0.21), nk > 0.80), nk > 0.62);
        it = mix(it, mix(vec3<f32>(0.40), own, 0.62) * 0.75, step(0.66, hg.y)) * (0.62 + 0.55 * hi.x); let on_ = step(y, tall) * step(0.08, fract(ix)) * step(0.10, y) * step(1.0, row) * step(row, 5.0); let wall_ = vec3(pow(par_.x / 255.0, 2.2)) * vec3(1.0, 0.95, 0.86);
        c = mix(wall_ * 0.62, it, mix(on_, tall * 0.7 * step(1.0, row) * step(row, 5.0), far)); c = mix(c, wall_, step(y, 0.09) * step(1.0, row)); occ = 0.82 + 0.18 * y; glow = c * 0.25; rough = 0.6; lk = 2; }
    else if kind == 23 { glow = tint * 1.15; c = tint * 0.3; rough = 0.25; lk = 1; } // 속에 불을 켠 간판
    else if kind == 13 { rough = 0.62; c *= 0.9 + 0.2 * dirt; lk = 0; }
    else if kind == 14 { // 열차 겉: 결이 있는 스테인리스에 노선 빛깔 띠
        metal = 1.0; brushed = 1.0; let rib = lk == 1; c = vec3(0.58, 0.585, 0.59); rough = 0.27; if rib { let f = fract(q.y / 0.055); n2 = vec2(0.0, (smoothstep(0.0, 0.25, f) - smoothstep(0.75, 1.0, f)) * 0.0 + sin(f * 6.2832) * 0.35 * (1.0 - smoothstep(0.01, 0.03, e.y))); }
        if lk == 2 { c = pow(line, vec3(2.2)); metal = 0.0; rough = 0.28; } if lk == 3 { c = vec3(0.015); metal = 0.0; rough = 0.08; } if lk == 4 { c = vec3(0.10, 0.10, 0.105); metal = 0.0; rough = 0.7; } if lk == 5 { c = vec3(0.86, 0.86, 0.85); metal = 0.0; rough = 0.25; }
        c *= 1.0 - 0.16 * smoothstep(0.45, 0.8, dirt); lk = 0; }
    else if kind == 15 { rough = 0.30; c *= 0.98; let j = band(q.x / 1.0, 0.0, 0.004, e.x); c *= 1.0 - 0.45 * j * step(0.5, par_.x / 255.0); lk = 3; } // 열차 안벽의 매끈한 판
    else if kind == 16 { // 의자 천: 보풀과 짜임
        let s = scan(12, q, 0.22); let t = vnoise(q * 260.0); c = tint * s.c * (0.90 + 0.2 * t) * (0.92 + 0.12 * dirt); rough = 0.92; n2 = s.n * 0.5; lk = 3; }
    else if kind == 17 && lk == 2 { // 매단 도착 안내 화면의 바탕: 노선 빛깔 머리띠, 갈라 놓은 줄, 아래의 노선 줄
        let lc = pow(line, vec3(2.2)); let head = smoothstep(0.158, 0.160, q.y); let rule = stripe(q.y, 0.028, 0.031, e.y) + stripe(q.y, -0.098, -0.095, e.y); let bar = stripe(q.y, -0.212, -0.194, e.y) * step(abs(q.x), 0.52);
        let dot_ = smoothstep(0.017, 0.013, length(vec2((fract(q.x / 0.26 + 0.5) - 0.5) * 0.26, q.y + 0.203))) * step(abs(q.x), 0.54); c = vec3(0.012); glow = mix(vec3(0.010, 0.014, 0.028), lc * 0.55, head) + vec3(0.10, 0.11, 0.14) * rule + lc * 0.9 * bar; glow = mix(glow, vec3(1.0), dot_); rough = 0.07; lk = 0; }
    else if kind == 17 && lk == 3 { // 발매기와 보관함의 만지는 화면: 머리띠와 큰 단추
        let u = fract(vec2(q.x, q.y - 1.05) / vec2(0.28, 0.12)) - 0.5; let id = floor(vec2(q.x, q.y - 1.05) / vec2(0.28, 0.12)); let b = step(max(abs(u.x) - 0.44, abs(u.y) - 0.40), 0.0); let h = hash2(id + 5.0); c = vec3(0.012);
        glow = mix(vec3(0.72, 0.80, 0.88), select(select(vec3(0.05, 0.28, 0.62), vec3(0.90, 0.46, 0.08), h.x > 0.66), vec3(0.10, 0.50, 0.30), h.x < 0.25), b) * 0.8; rough = 0.08; lk = 0; }
    else if kind == 17 { // 화면: 도착 안내, 노선 안내
        let r = floor(q.y * 5.0); let on = step(0.35, hash1(vec2(floor(q.x * 40.0), r + 3.0))) * step(0.3, fract(q.y * 5.0)); c = vec3(0.012); glow = mix(vec3(0.03, 0.05, 0.09), select(vec3(0.95, 0.96, 1.0), pow(line, vec3(2.2)) * 1.4, r < 1.0), on * 0.7) * 0.9; rough = 0.08; lk = 0; }
    else if kind == 19 { // 고가: 들보와 난간
        let s = scan(10, q, 3.1); let gr = grime(vec2(q.x / 6.0, -q.y / 6.5)); c = vec3(0.46, 0.455, 0.44) * s.c * (0.80 + 0.35 * dirt) * (1.0 - 0.40 * gr.r - 0.28 * gr.g); rough = 0.85; n2 = s.n * 0.6; let j = band(q.x / 3.0, 0.0, 0.006, e.x / 3.0); c *= 1.0 - 0.5 * j; if lk == 0 && geo.y < -0.5 { occ = 0.8; } lk = 4; }
    else if kind == 20 { // 열차 바닥: 알갱이가 박힌 고무판. 문 앞은 닳아 옅다
        flat_ = true; let sp = hash2(floor(q * 220.0)); let near = 1.0 - smoothstep(0.002, 0.008, max(e.x, e.y)); let fleck = (step(0.93, sp.x) * 0.9 - step(sp.y, 0.06) * 0.5) * near; c = vec3(0.235, 0.245, 0.25) * (1.0 + 0.35 * fleck) * (0.88 + 0.20 * fbm(q * 1.7)); rough = 0.34 + 0.18 * dirt; let j = band(q.x / 1.9, 0.0, 0.003, e.x / 1.9); c *= 1.0 - 0.4 * j; lk = 3; }
    else { lk = 0; }
    N = normalize(N + (T * n2.x + B * n2.y) * select(0.0, 1.0, fx(1u)));
    if airy { // 바깥 공기 속의 고가역과 열차: 햇빛과 하늘을 그대로 받는다
        let room = car && (kind == 2 || kind == 4 || kind == 15 || kind == 16 || kind == 17 || kind == 20); var s = surf(c, rough, N); s.metal = metal; s.occ = occ * select(1.0, 0.42, room); s.refl = 0.5; s.h = select(6.0, -60.0, room); s.glow = glow * mix(260.0, 24.0, w.night) + c * street_glow(w, 5.0) * occ * 0.5 + c * WHITE * 11.0 * max(w.night, select(0.0, 0.35, room)) * select(0.0, 1.0, room || kind == 0 || kind == 2 || kind == 5 || kind == 8);
        var o = shade(vin, front, weather(s, w, wp.xz + w.origin, geo.y * select(1.0, 0.0, kind == 0 || kind == 8 || room), -1.0, geo)); o.color = vec4(o.color.rgb, alpha); return o;
    }
    var a = 1.0; @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { if alpha > 0.99 && (ext.w < 1.5 || ext.w > 3.5) { a = textureLoad(screen_space_ambient_occlusion_texture, vec2<i32>(vin.position.xy - view.viewport.xy), 0).r; a = pow(clamp(a, 0.02, 1.0), 1.55); } }   // 고른 천장 등 아래에서는 물건이 닿은 자리의 그늘이 자리를 잡아 준다
    let R0 = reflect(-V, N); let R = vec3(dot(R0.xz, D), dot(R0.xz, S) * flip, R0.y); let nv = clamp(dot(N, V), 1e-3, 1.0); let ab = F_AB(rough, nv);
    var E = lit_by(select(lk, 1, lk == 4), N, up, q, hw, flat_) * occ; if car { E *= 1.10; }
    let bounce = vec3<f32>(1.018, 1.0, 0.97); var col = c * (1.0 - metal) * WHITE * bounce * E * mix(1.0, a, 0.85);
    let f0 = mix(vec3(0.045), c, metal); let F = f0 * ab.x + ab.y; var env: vec3<f32>;
    if brushed > 0.0 { // 결 따라 길게 번진 반사: 세로로 세 번 나눠 본다
        env = vec3(0.0); for (var i = -1; i <= 1; i++) { let y = clamp(R.z + f32(i) * 0.30 * brushed, -1.0, 1.0); env += around(1, vec2(q.x, 1.7), R.xy, y, up, rough, 0.0); } env /= 3.0; }
    else { env = around(select(lk, 1, lk == 4), select(vec2(q.x, 1.7), q, flat_), R.xy, R.z, up, rough, hw); }
    env *= mix(1.0, occ, 0.8) * mix(1.0, a, 0.6);
    var refl = F * env; var got = vec4(0.0);
    if ext.w > 3.5 && geo.y > 0.5 { // 갈아 낸 바닥에 비친 사람과 기둥: 화면에 이미 그려진 것을 읽는다
        let j2 = hash2(vin.position.xy + fract(w.time * 61.0) * 37.0) - 0.5; let Rj = normalize(R0 + vec3(j2.x, j2.y * 0.6, j2.y) * rough * rough * 1.6); if Rj.y > 0.01 { got = mirror(wp + vec3(0.0, 0.01, 0.0), Rj, 0.16, fract(52.9829189 * fract(dot(vin.position.xy + fract(w.time * 61.0) * 37.0, vec2(0.06711056, 0.00583715))))); } }
    got = vec4(got.rgb, got.w * (1.0 - smoothstep(0.85, 1.5, max(got.r, max(got.g, got.b))))); // 천장 등이 비친 자리는 화면 대신 셈으로 얻은 고른 빛을 쓴다: 모래처럼 튀지 않는다
    var rgb = (col + refl * (1.0 - got.w) + glow) * lux * view.exposure + F * got.rgb * got.w * mix(1.0, a, 0.5);
    let q0 = pbr_input_from_standard_material(vin, front); var o: FragmentOutput; o.color = main_pass_post_lighting_processing(q0, vec4(clamp(rgb, vec3(0.0), vec3(65000.0)), alpha)); return o;
}
