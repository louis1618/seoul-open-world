import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let gp = vin.world_position.xz + w.origin;
    let t = textureSample(base_color_texture, base_color_sampler, leaf_uv(vin.uv, gp, w.time, w.wind));
    let kind = i32(vin.color.r * 4.0); let seed = vin.color.a; let up = vin.color.b;
    if leaf_gone(t.a, vin.world_position.xyz, view.world_position, vin.position.xy) { discard; }
    let bark = t.g > 0.45;
    let pine = kind == 3;
    let r = hash1(floor(vin.uv * 64.0) + floor(seed * 99.0));
    // 0 느티나무 1 벚나무 2 은행나무 3 소나무
    var spring = vec3(0.125, 0.185, 0.050); var summer = vec3(0.065, 0.135, 0.032); var fall = mix(vec3(0.36, 0.13, 0.035), vec3(0.42, 0.24, 0.04), seed);
    if kind == 1 { spring = mix(vec3(0.80, 0.56, 0.60), vec3(0.90, 0.74, 0.76), t.b); fall = mix(vec3(0.42, 0.07, 0.03), vec3(0.45, 0.20, 0.04), seed); }
    if kind == 2 { summer = vec3(0.095, 0.165, 0.038); fall = mix(vec3(0.72, 0.46, 0.03), vec3(0.62, 0.42, 0.05), seed); }
    let k = w.season + (seed - 0.5) * 0.35;
    var c = mix(mix(spring, summer, clamp(k, 0.0, 1.0)), fall, smoothstep(1.35, 1.95, k));
    if pine { c = vec3(0.038, 0.082, 0.034) * (0.85 + 0.4 * seed); }
    c *= 1.55 * (0.45 + 1.1 * t.r) * vin.color.g * mix(0.72, 1.10, up) * (0.82 + 0.36 * t.b);
    if bark { c = vec3(0.13, 0.10, 0.08); }
    let N0 = normalize(vin.world_normal); let N = normalize(N0 * vec3(1.0, 0.8, 1.0) + vec3(0.0, 0.35, 0.0));
    var s = surf(c, 0.62, N); s.refl = 0.3; s.occ = mix(0.6, 1.0, up);
    s.glow = c * street_glow(w, 4.0) * select(0.9, 0.04, fract(vin.color.r * 4.0) > 0.5);
    s = weather(s, w, gp, up * 0.75, -1.0, N);
    var q = pbr_input_from_standard_material(vin, front);
    q.material.base_color = vec4(s.base, 1.0); q.material.perceptual_roughness = s.rough; q.material.metallic = 0.0; q.material.reflectance = vec3(0.3);
    q.material.emissive = vec4(s.glow, 1.0); q.material.diffuse_transmission = 0.32; q.N = N; q.specular_occlusion = 0.4;
    return finish(q, vin, w, s.occ);
}
