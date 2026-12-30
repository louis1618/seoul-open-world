import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let gp = vin.world_position.xz + w.origin;
    let merged = fract(vin.color.r * 4.0) > 0.40;
    let t = textureSample(base_color_texture, base_color_sampler, leaf_uv(vin.uv, gp, w.time, w.wind));
    let kind = i32(vin.color.r * 4.0); let tag = get_tag(vin.instance_index); let cards = (tag & 512u) != 0u; let seed = select(vin.color.a, f32(tag & 255u) / 255.0, tag != 0u && !cards); let up = vin.color.b;
    if leaf_gone(t.a, vin.uv, vin.world_position.xyz, view.world_position, vin.position.xy, merged, f32(tag >> 16u)) { discard; }
    let wild = merged || (tag & 256u) != 0u;
    let bark = t.g > 0.45; let limb = vin.uv.x < 0.004 && vin.uv.y < 0.008;
    let pine = kind == 3;
    let r = hash1(floor(vin.uv * 64.0) + floor(seed * 99.0));
    // 0 느티나무 1 벚나무 2 은행나무 3 소나무
    var spring = vec3(0.096, 0.152, 0.047); var summer = mix(vec3(0.068, 0.114, 0.038), vec3(0.084, 0.118, 0.040), seed); var fall = mix(vec3(0.235, 0.122, 0.052), vec3(0.315, 0.215, 0.064), seed);
    if kind == 1 { spring = mix(vec3(0.80, 0.56, 0.60), vec3(0.90, 0.74, 0.76), t.b); fall = mix(vec3(0.265, 0.078, 0.042), vec3(0.300, 0.165, 0.055), seed); }
    if kind == 2 { summer = vec3(0.090, 0.140, 0.044); let turn = fract(seed * 5.7 + 0.21); fall = mix(mix(vec3(0.340, 0.246, 0.064), vec3(0.285, 0.238, 0.074), seed), vec3(0.165, 0.182, 0.056), clamp(smoothstep(0.55, 0.95, t.b) * 0.45 + 0.75 * smoothstep(0.62, 1.0, turn) * (1.15 - up), 0.0, 1.0)) * (0.84 + 0.26 * fract(seed * 13.0)); }
    // 산의 참나무는 황토색과 갈색으로 물들고, 아직 푸른 나무도 섞여 있다
    if wild && kind == 0 { fall = mix(mix(vec3(0.175, 0.112, 0.050), vec3(0.245, 0.190, 0.066), fract(seed * 7.0)), vec3(0.120, 0.135, 0.045), step(0.72, seed)); }
    let k = w.season + (seed - 0.5) * 0.35;
    var c = mix(mix(spring, summer, clamp(k * 1.25, 0.0, 1.0)), fall, smoothstep(1.35, 1.95, k));
    if pine { c = mix(vec3(0.050, 0.070, 0.036), vec3(0.062, 0.078, 0.038), t.b) * (0.85 + 0.4 * seed); }
    c *= (1.0 - 0.30 * w.rain) * select(1.72, 2.50, wild) * (0.30 + 1.25 * t.r) * vin.color.g * mix(0.70, 1.10, up) * (0.82 + 0.36 * t.b);
    // 사진 속 푸른 잎은 채도가 0.25~0.5로 옅고 밝다: 왁스 낀 잎이 하늘빛을 섞어 돌려보낸다
    if !bark { c = mix(vec3(dot(c, vec3(0.30, 0.59, 0.11))), c, select(0.80, 0.60, k < 1.6 && kind != 1 && !pine)) * select(1.10, 1.42, k < 1.6 && kind != 1 && !pine); }
    // 먼 숲은 판 두 장이라 제 그늘이 없다: 가까운 숲이 스스로 드리우는 그늘만큼 어둡게
    if fract(vin.color.r * 4.0) > 0.60 { c *= mix(0.30, 0.66, up) * mix(1.0, 0.62, smoothstep(0.4, 1.0, w.cloud)); }
    // 판 두 장짜리 간이 나무(0.82)는 겹친 잎의 그늘이 없어 하늘빛을 통째로 받는다: 흐린 날에는 더 줄인다
    let flat_ = fract(vin.color.r * 4.0) > 0.74; if flat_ { c *= mix(0.62, 0.36, smoothstep(0.4, 1.0, w.cloud)); }
    if bark { c = select(vec3(0.17, 0.145, 0.120), vec3(0.165, 0.112, 0.084), pine) * (0.7 + 0.6 * t.r); }
    let N0 = normalize(vin.world_normal); let N = normalize(N0 * vec3(1.0, 0.8, 1.0) + vec3(0.0, 0.35, 0.0));
    var s = surf(c, 0.62, N); s.refl = 0.3; s.occ = mix(0.85, 1.0, up);
    if limb { // 줄기: 나무마다 실제 껍질을 스캔한 재질을 둘레로 한 바퀴 두른다 (느티나무, 벚나무, 은행나무·참나무, 소나무)
        let wp = vin.world_position.xyz; let layer = select(select(select(17, 18, kind == 1), 19, kind == 2 || (wild && kind == 0)), 20, pine);
        let h2 = max(dot(N0.xz, N0.xz), 0.02); let lie = abs(N0.y) > 0.75; let q = select(vec2(atan2(N0.z, N0.x) / 6.2832 + seed * 5.0, -wp.y * 0.80 + seed * 3.0), wp.xz * 0.8, lie);
        let dn = dpdx(N0); let en = dpdy(N0); let dx = select(vec2((N0.x * dn.z - N0.z * dn.x) / h2 / 6.2832, -dpdx(wp.y) * 0.80), dpdx(wp.xz) * 0.8, lie); let dy = select(vec2((N0.x * en.z - N0.z * en.x) / h2 / 6.2832, -dpdy(wp.y) * 0.80), dpdy(wp.xz) * 0.8, lie);
        let g = texg(layer, q, dx, dy); let b = bumpg(layer, q, dx, dy);
        let tone = select(select(vec3(0.170, 0.150, 0.128), vec3(0.130, 0.102, 0.088), kind == 1), select(vec3(0.150, 0.136, 0.120), vec3(0.150, 0.098, 0.072), pine), kind >= 2);
        // 밑동은 흙물이 튀어 어둡고, 마을 나무는 이끼가 조금 끼었다
        let foot = smoothstep(0.0, 0.9, vin.color.b); let moss = smoothstep(0.55, 0.8, vnoise(vec2(atan2(N0.z, N0.x) * 1.3, wp.y * 0.9 + seed * 40.0))) * 0.35;
        var c2 = tone * mix(vec3(1.0), g, 0.92); c2 = mix(c2, vec3(0.062, 0.075, 0.034) * (0.6 + 0.6 * g.g), moss * select(1.0, 0.4, pine)) * mix(0.80, 1.0, foot) * (1.0 - 0.42 * w.wet);
        let T = normalize(vec3(-N0.z, 0.0, N0.x) + vec3(1e-4, 0.0, 0.0)); s = surf(c2, mix(0.80, 1.0, b.z) - 0.25 * w.wet, normalize(N0 + T * b.x * 1.25 + vec3(0.0, b.y * 1.25, 0.0))); s.refl = 0.30; s.occ = 0.92 * mix(0.55, 1.0, smoothstep(0.25, 0.9, g.g));
        s.glow = vec3(0.0); s.base *= mix(1.0, 0.50, w.night * step(0.5, w.lamps));
        return shade(vin, front, weather(s, w, gp, max(up * 0.2, clamp(N0.y * 1.5 + 0.30, 0.0, 1.0) * step(0.02, w.snow)), -1.0, N0));
    }
    // 밤: 잎은 등을 마주 본 아래쪽만 은은하게 받는다 (스스로 빛나 보이지 않게)
    s.glow = c * street_glow(w, 5.0) * (0.055 + 0.15 * (1.0 - up) * clamp(0.5 - 0.5 * N0.y, 0.0, 1.0)) * select(1.0, 0.04, wild);
    // 낮: 잎 사이로 스며 여러 번 튄 하늘빛. 그늘진 잎이 새까매지지 않는다
    s.glow += c * vec3(0.92, 1.05, 0.80) * w.amb * (1.0 - w.night) * mix(0.50, 0.42, up) * mix(1.0, 0.20, smoothstep(0.4, 0.9, w.cloud));
    s.glow += vec3(0.80, 0.93, 1.0) * w.amb * (1.0 - w.night) * select(select(0.010, 0.005, wild), 0.002, flat_) * (0.35 + 0.65 * up) * vin.color.g * mix(1.0, 0.35, smoothstep(0.4, 0.9, w.cloud)) * (1.0 - 0.7 * w.rain);
    // 흐린 날의 고른 하늘빛 아래에서는 잎이 짙어 보인다 (경의선숲길 사진)
    let dim = smoothstep(0.4, 1.0, w.cloud); s.base *= mix(1.0, 0.64, dim * select(1.0, 0.0, wild || bark));
    s.base *= mix(1.0, 0.34, w.night * step(0.5, w.lamps));
    s = weather(s, w, gp, up * 0.75, -1.0, N); s.rough = max(s.rough, 0.68); s.refl *= mix(1.0, 0.18, w.rain); s.base *= mix(1.0, 0.70, w.rain);   // 비 오는 날 흰 하늘이 비쳐 우듬지가 서리 앉은 듯 허예지지 않게
    var q = pbr_input_from_standard_material(vin, front);
    q.material.base_color = vec4(s.base, 1.0); q.material.perceptual_roughness = s.rough; q.material.metallic = 0.0; q.material.reflectance = vec3(0.17);
    q.material.emissive = vec4(s.glow, 1.0); q.material.diffuse_transmission = select(0.0, 0.36, fx(5u) && !bark) * mix(1.0, 0.5, dim); q.N = N; q.specular_occlusion = 0.4;
    return finish(q, vin, w, s.occ);
}
