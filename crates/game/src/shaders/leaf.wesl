import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let gp = vin.world_position.xz + w.origin;
    let t = textureSample(base_color_texture, base_color_sampler, leaf_uv(vin.uv, gp, w.time, w.wind));
    let kind = i32(vin.color.r * 4.0); let tag = get_tag(vin.instance_index); let seed = select(vin.color.a, f32(tag & 255u) / 255.0, tag != 0u); let up = vin.color.b;
    if leaf_gone(t.a, vin.uv, vin.world_position.xyz, view.world_position, vin.position.xy) { discard; }
    let bark = t.g > 0.45; let limb = vin.uv.x < 0.004 && vin.uv.y < 0.008;
    let pine = kind == 3;
    let r = hash1(floor(vin.uv * 64.0) + floor(seed * 99.0));
    // 0 느티나무 1 벚나무 2 은행나무 3 소나무
    var spring = vec3(0.125, 0.185, 0.050); var summer = vec3(0.065, 0.135, 0.032); var fall = mix(vec3(0.30, 0.130, 0.048), vec3(0.37, 0.235, 0.058), seed);
    if kind == 1 { spring = mix(vec3(0.80, 0.56, 0.60), vec3(0.90, 0.74, 0.76), t.b); fall = mix(vec3(0.32, 0.080, 0.042), vec3(0.37, 0.190, 0.055), seed); }
    if kind == 2 { summer = vec3(0.095, 0.165, 0.038); fall = mix(mix(vec3(0.49, 0.325, 0.030), vec3(0.40, 0.310, 0.045), seed), vec3(0.27, 0.27, 0.035), smoothstep(0.55, 0.95, t.b) * 0.45); }
    let k = w.season + (seed - 0.5) * 0.35;
    var c = mix(mix(spring, summer, clamp(k, 0.0, 1.0)), fall, smoothstep(1.35, 1.95, k));
    if pine { c = vec3(0.038, 0.082, 0.034) * (0.85 + 0.4 * seed); }
    c *= 1.45 * (0.30 + 1.25 * t.r) * vin.color.g * mix(0.70, 1.10, up) * (0.82 + 0.36 * t.b);
    if bark { c = select(vec3(0.17, 0.145, 0.120), vec3(0.19, 0.105, 0.070), pine) * (0.7 + 0.6 * t.r); }
    let N0 = normalize(vin.world_normal); let N = normalize(N0 * vec3(1.0, 0.8, 1.0) + vec3(0.0, 0.35, 0.0));
    var s = surf(c, 0.62, N); s.refl = 0.3; s.occ = mix(0.6, 1.0, up);
    if limb { // 줄기: 세로로 갈라진 껍질. 은행은 잿빛, 벚나무는 가로 줄무늬, 소나무는 붉은 거북등
        let wp = vin.world_position.xyz; let a = atan2(N0.z, N0.x); let q = select(vec2(a * 3.2, wp.y * 1.3), vec2(a * 1.6, wp.y * 5.0), kind == 1); let e = fwidth(q); let fade = 1.0 - smoothstep(0.3, 1.2, max(e.x, e.y));
        let n1 = vnoise(q * 2.0 + gp.yx * 0.5); let n2 = vnoise(q * 5.0 + 7.0); let crack = smoothstep(0.42, 0.18, n1 * 0.65 + n2 * 0.35) * fade;
        let tone = select(select(vec3(0.250, 0.225, 0.195), vec3(0.150, 0.115, 0.100), kind == 1), select(vec3(0.235, 0.215, 0.190), vec3(0.225, 0.120, 0.078), pine), kind >= 2);
        let c2 = tone * (0.72 + 0.5 * n2) * (1.0 - 0.62 * crack) * mix(0.75, 1.0, smoothstep(0.0, 1.2, wp.y - 0.0)) * (1.0 - 0.38 * w.wet); let g = vec2(dpdx(crack), dpdy(crack));
        s = surf(c2, 0.92, normalize(N0 + vec3(-N0.z, 0.0, N0.x) * (vnoise(q * 2.0 + vec2(0.25, 0.0) + gp.yx * 0.5) - n1) * 2.2 * fade)); s.refl = 0.25; s.occ = 0.85;
        s.glow = vec3(0.0); s.base *= mix(1.0, 0.50, w.night * step(0.5, w.lamps));
        return shade(vin, front, weather(s, w, gp, up * 0.2, -1.0, N0));
    }
    // 밤: 잎은 등을 마주 본 아래쪽만 은은하게 받는다 (스스로 빛나 보이지 않게)
    s.glow = c * street_glow(w, 5.0) * (0.055 + 0.15 * (1.0 - up) * clamp(0.5 - 0.5 * N0.y, 0.0, 1.0)) * select(1.0, 0.04, fract(vin.color.r * 4.0) > 0.5);
    s.base *= mix(1.0, 0.42, w.night * step(0.5, w.lamps));
    s = weather(s, w, gp, up * 0.75, -1.0, N); s.rough = max(s.rough, 0.68);
    var q = pbr_input_from_standard_material(vin, front);
    q.material.base_color = vec4(s.base, 1.0); q.material.perceptual_roughness = s.rough; q.material.metallic = 0.0; q.material.reflectance = vec3(0.17);
    q.material.emissive = vec4(s.glow, 1.0); q.material.diffuse_transmission = select(0.0, 0.36, fx(5u) && !bark); q.N = N; q.specular_occlusion = 0.4;
    return finish(q, vin, w, s.occ);
}
