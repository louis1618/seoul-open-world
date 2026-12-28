import bevy_pbr::render::mesh_functions::get_tag;
// 발밑의 풀잎 (grass.rs). uv=(잎마다 다른 값, 높이 몫). 꼬리표: 씨앗 | 지표 갈래 << 8. 색은 ground.wesl의 잔디와 이어진다
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let tag = get_tag(vin.instance_index); let k = (tag >> 8u) & 31u; let gp = vin.world_position.xz + w.origin; let id = vin.uv.x; let h = vin.uv.y; let season = w.season;
    if w.snow > 0.20 + 0.75 * hash1(vec2(id * 53.0, 1.0)) { discard; } // 눈에 묻힌 풀
    var c = mix(mix(vec3(0.140, 0.172, 0.078), vec3(0.108, 0.140, 0.064), clamp(season, 0.0, 1.0)), mix(vec3(0.18, 0.175, 0.075), vec3(0.215, 0.185, 0.125), clamp(season - 2.0, 0.0, 1.0)), clamp(season - 1.0, 0.0, 1.0));
    let dry = vec3(0.27, 0.225, 0.125); if k == 14u || k == 5u { c = mix(c, dry, 0.25 + 0.35 * hash1(vec2(id * 91.0, 3.0))); } if k == 2u { c = mix(c * 0.6, dry * 0.7, 0.35); }
    c *= 0.72 + 0.56 * fbm(gp * 0.021); c = mix(c, c * vec3(1.18, 1.02, 0.72), smoothstep(0.45, 0.75, fbm(gp * 0.06 + 9.0)) * 0.7);
    // 잎마다 빛깔이 조금씩 다르고 더러는 마른 잎이 섞인다
    let q = hash2(vec2(id * 177.0, 5.0)); c *= 0.78 + 0.50 * q.x; c = mix(c, dry * (0.7 + 0.5 * q.x), step(0.90, q.y)); c *= mix(0.84, 1.16, h);
    var s = surf(c, 0.62, normalize(vin.world_normal)); s.occ = mix(0.70, 1.0, h); s.refl = 0.35; s.glow = c * street_glow(w, 0.0) * 0.22;
    // 얇은 잎은 둘레의 빛이 비쳐 조금 밝다
    s.glow += c * w.amb * 0.10 * h * (1.0 - w.night);
    return shade(vin, true, weather(s, w, gp, 0.6, -0.2, s.n));
}
