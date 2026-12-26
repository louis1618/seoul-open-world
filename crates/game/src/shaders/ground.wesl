struct Lay { c: vec3<f32>, layer: i32, scale: f32, rough: f32, green: f32 };
fn lay(k: u32, season: f32) -> Lay {
    var l: Lay; l.layer = 5; l.scale = 0.12; l.rough = 0.92; l.green = 0.0; l.c = vec3(0.33, 0.32, 0.30);
    // 계절: 0 봄 1 여름 2 가을 3 겨울
    let grass = mix(mix(vec3(0.135, 0.185, 0.065), vec3(0.10, 0.155, 0.055), clamp(season, 0.0, 1.0)), mix(vec3(0.20, 0.19, 0.07), vec3(0.27, 0.225, 0.13), clamp(season - 2.0, 0.0, 1.0)), clamp(season - 1.0, 0.0, 1.0));
    switch k {
        case 1u, 15u: { l.c = grass; l.layer = 2; l.scale = 0.22; l.green = 1.0; }
        case 2u: { l.c = mix(grass * 0.55, vec3(0.13, 0.095, 0.06), 0.45); l.layer = 3; l.scale = 0.3; l.green = 0.6; }
        case 3u: { l.c = vec3(0.48, 0.41, 0.30); l.layer = 4; l.scale = 0.2; }
        case 4u: { l.c = vec3(0.10, 0.105, 0.08); l.layer = 4; l.scale = 0.15; l.rough = 0.8; }
        case 5u: { l.c = mix(grass, vec3(0.30, 0.23, 0.14), 0.45); l.layer = 4; l.scale = 0.1; l.green = 0.5; }
        case 6u: { l.c = vec3(0.27, 0.262, 0.25); l.layer = 1; l.scale = 0.4; l.rough = 0.8; }
        case 7u: { l.c = vec3(0.24, 0.245, 0.20); l.layer = 0; l.scale = 0.25; }
        case 8u: { l.c = vec3(0.12, 0.12, 0.122); l.layer = 0; l.scale = 0.33; }
        case 9u: { l.c = vec3(0.28, 0.27, 0.255); l.layer = 1; l.scale = 0.42; }
        case 10u: { l.c = vec3(0.36, 0.17, 0.10); l.layer = 4; l.scale = 0.2; }
        case 11u: { l.c = vec3(0.27, 0.265, 0.255); l.layer = 5; }
        case 12u: { l.c = vec3(0.40, 0.33, 0.27); l.layer = 1; l.scale = 0.42; }
        case 13u: { l.c = vec3(0.38, 0.36, 0.33); l.layer = 7; }
        case 14u: { l.c = mix(grass, vec3(0.17, 0.15, 0.09), 0.5); l.layer = 2; l.scale = 0.2; l.green = 0.7; }
        case 16u: { l.c = vec3(0.34, 0.34, 0.335); l.layer = 5; l.scale = 0.1; }
        case 17u: { l.c = vec3(0.44, 0.35, 0.245); l.layer = 4; l.scale = 0.2; }
        case 18u: { l.c = vec3(0.23, 0.205, 0.18); l.layer = 7; l.scale = 0.3; }
        case 19u: { l.c = vec3(0.155, 0.125, 0.115); l.layer = 0; l.scale = 0.33; }
        case 20u: { l.c = vec3(0.30, 0.29, 0.27); l.layer = 7; }
        default: { l.c = vec3(0.235, 0.228, 0.215); l.layer = 5; l.scale = 0.21; }
    }
    return l;
}
fn cls(p: vec2<i32>, size: vec2<i32>) -> u32 {
    let v = textureLoad(cover, clamp(p, vec2(0), size - 1), 0).r;
    if (v & 128u) != 0u { return 20u; } if (v & 32u) != 0u && (v & 31u) != 16u { return 8u; }
    return v & 31u;
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let N = normalize(vin.world_normal); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    let dist = length(wp - view.world_position); let near = 1.0 - smoothstep(80.0, 500.0, dist);
    // ext.xy: 이 조각이 쓰는 지표 자료의 시작 좌표(월드), z: 칸 크기, w: 0=가까운 타일 1=전체 자료 2=자료 밖(산지)
    var c = vec3(0.0); var rough = 0.0; var green = 0.0; var layer = 3; var scale = 0.2;
    if ext.w > 1.5 {
        let slope = 1.0 - N.y; let l = lay(select(5u, 2u, slope > 0.004 || wp.y > 60.0), w.season);
        c = l.c; rough = l.rough; green = 1.0; layer = l.layer; scale = l.scale;
        if wp.y < 1.2 { c = vec3(0.045, 0.062, 0.062); rough = 0.25; }
    } else {
        let size = vec2<i32>(textureDimensions(cover)); let jit = (vec2(vnoise(gp * 0.55), vnoise(gp * 0.55 + 31.0)) - 0.5) * 1.1 * select(0.0, 1.0, ext.w < 0.5);
        let q = (gp - ext.xy) / ext.z - 0.5 + jit; let i = floor(q); let f = smoothstep(vec2(0.0), vec2(1.0), fract(q));
        var best = 0.0;
        for (var k = 0; k < 4; k++) {
            let o = vec2(f32(k & 1), f32(k >> 1u)); let a = mix(1.0 - f, f, o); let wt = a.x * a.y;
            let l = lay(cls(vec2<i32>(i + o), size), w.season); c += l.c * wt; rough += l.rough * wt; green += l.green * wt;
            if wt > best { best = wt; layer = l.layer; scale = l.scale; }
        }
        // 멀리서는 도시 바닥에 도로와 건물 색이 섞인 결이 보인다
        if ext.w > 0.5 && green < 0.5 { c *= 0.75 + 0.5 * vnoise(gp / 23.0); }
    }
    let dx = dpdx(gp) * scale; let dy = dpdy(gp) * scale;
    let t = texg(layer, gp * scale, dx, dy); let t2 = texg(layer, gp.yx * scale * 0.23 + 0.37, dx.yx * 0.23, dy.yx * 0.23);
    c *= mix(vec3(1.0), t, 0.35 + 0.4 * near) * mix(vec3(1.0), t2, 0.5);
    c *= 0.72 + 0.56 * fbm(gp * 0.021); c = mix(c, c * vec3(1.18, 1.02, 0.72), green * smoothstep(0.45, 0.75, fbm(gp * 0.06 + 9.0)) * 0.7);
    let b = bumpg(layer, gp * scale, dx, dy);
    var s = surf(c, clamp(rough * (0.6 + 0.5 * b.z), 0.3, 1.0), ground_normal(N, b.xy, 0.7 * near));
    s.refl = 0.35;
    let town = 1.0 - clamp(green, 0.0, 1.0);
    s.glow = c * street_glow(w, 0.0) * select(0.75 * town + 0.22, 0.03, ext.w > 1.5);
    // 먼 시가지의 불빛 알갱이
    if ext.w > 0.5 && ext.w < 1.5 && w.night > 0.0 { s.glow += SODIUM * town * w.night * step(0.86, hash1(floor(gp / 14.0))) * 9.0 * smoothstep(2500.0, 7000.0, dist); }
    return shade(vin, front, weather(s, w, gp, N.y, -0.2, N));
}
