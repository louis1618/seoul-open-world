struct Lay { c: vec3<f32>, layer: i32, scale: f32, rough: f32, green: f32 };
fn lay(k: u32, season: f32) -> Lay {
    var l: Lay; l.layer = 5; l.scale = 0.12; l.rough = 0.92; l.green = 0.0; l.c = vec3(0.33, 0.32, 0.30);
    // 계절: 0 봄 1 여름 2 가을 3 겨울
    let grass = mix(mix(vec3(0.142, 0.188, 0.080), vec3(0.104, 0.150, 0.064), clamp(season, 0.0, 1.0)), mix(vec3(0.182, 0.172, 0.088), vec3(0.215, 0.185, 0.125), clamp(season - 2.0, 0.0, 1.0)), clamp(season - 1.0, 0.0, 1.0));
    switch k {
        case 1u, 15u: { l.c = grass; l.layer = 2; l.scale = 0.22; l.green = 1.0; }
        case 2u: { l.c = mix(grass * 0.55, vec3(0.13, 0.095, 0.06), 0.45); l.layer = 3; l.scale = 0.3; l.green = 0.6; }
        case 3u: { l.c = vec3(0.48, 0.41, 0.30); l.layer = 4; l.scale = 0.2; }
        case 4u: { l.c = vec3(0.10, 0.105, 0.08); l.layer = 4; l.scale = 0.15; l.rough = 0.8; }
        case 5u: { l.c = mix(grass, vec3(0.30, 0.23, 0.14), 0.45); l.layer = 4; l.scale = 0.1; l.green = 0.5; }
        case 6u: { l.c = vec3(0.42, 0.405, 0.38); l.layer = 1; l.scale = 0.4; l.rough = 0.8; }
        case 7u: { l.c = vec3(0.24, 0.245, 0.20); l.layer = 0; l.scale = 0.25; }
        case 8u: { l.c = vec3(0.12, 0.12, 0.122); l.layer = 0; l.scale = 0.33; }
        case 9u: { l.c = vec3(0.42, 0.40, 0.38); l.layer = 1; l.scale = 0.42; }
        case 10u: { l.c = vec3(0.36, 0.17, 0.10); l.layer = 4; l.scale = 0.2; }
        case 11u: { l.c = vec3(0.27, 0.265, 0.255); l.layer = 5; }
        case 12u: { l.c = vec3(0.40, 0.33, 0.27); l.layer = 1; l.scale = 0.42; }
        case 13u: { l.c = vec3(0.30, 0.285, 0.26); l.layer = 7; }
        case 14u: { l.c = mix(grass, vec3(0.17, 0.15, 0.09), 0.5); l.layer = 2; l.scale = 0.2; l.green = 0.7; }
        case 16u: { l.c = vec3(0.34, 0.34, 0.335); l.layer = 5; l.scale = 0.1; }
        case 17u: { l.c = vec3(0.44, 0.35, 0.245); l.layer = 4; l.scale = 0.2; }
        case 18u: { l.c = vec3(0.23, 0.205, 0.18); l.layer = 7; l.scale = 0.3; }
        case 19u: { l.c = vec3(0.26, 0.10, 0.08); l.layer = 0; l.scale = 0.33; }
        case 20u: { l.c = vec3(0.30, 0.29, 0.27); l.layer = 7; }
        default: { l.c = vec3(0.29, 0.285, 0.27); l.layer = 7; l.scale = 0.2; }
    }
    return l;
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let N = normalize(vin.world_normal); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    let q = (gp - ext.xy) / ext.z; let size = vec2<f32>(textureDimensions(cover));
    if q.x >= 0.0 && q.y >= 0.0 && q.x < size.x && q.y < size.y && textureLoad(cover, vec2<i32>(q), 0).r > 0u { discard; }
    // uv.x = 도시 정도, uv.y = 물
    let town = vin.uv.x; let slope = 1.0 - N.y; let wood = smoothstep(0.002, 0.02, slope + fbm(gp * 0.0013) * 0.012 - 0.004);
    let a = lay(5u, w.season); let b = lay(2u, w.season);
    var c = mix(mix(vec3(dot(a.c, vec3(0.33))), a.c, 0.6) * 0.62, mix(vec3(dot(b.c, vec3(0.33))), b.c, 0.7) * 0.50, wood);
    let cell = floor(gp / 34.0); let h2 = hash2(cell); let street_ = max(band(gp.x / 34.0, 0.0, 0.22, fwidth(gp.x) / 34.0), band(gp.y / 34.0, 0.0, 0.22, fwidth(gp.y) / 34.0));
    let house = pick(vec3(0.34, 0.335, 0.325), vec3(0.24, 0.24, 0.245), vec3(0.20, 0.215, 0.185), vec3(0.40, 0.39, 0.375), h2.x) * (0.75 + 0.5 * h2.y); let park = smoothstep(0.60, 0.68, fbm(gp / 420.0));
    c = mix(c, mix(mix(house, vec3(0.17, 0.172, 0.175), street_), vec3(0.075, 0.092, 0.052), park), town * (1.0 - wood));
    c *= 0.65 + 0.7 * fbm(gp * 0.004); var s = surf(c, 0.92, N); s.refl = 0.3;
    if vin.uv.y > 0.5 { s.base = vec3(0.030, 0.048, 0.050); s.rough = 0.20; s.n = vec3(0.0, 1.0, 0.0); s.refl = 0.5; }
    else { s.glow = lamp_hue(gp) * town * (1.0 - wood) * w.night * step(0.80, hash1(floor(gp / 40.0))) * 22.0; }
    return shade(vin, front, weather(s, w, gp, N.y, -0.5, N));
}
