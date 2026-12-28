import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
import bevy_pbr::render::mesh_functions::{get_tag, get_world_from_local};
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let tag = get_tag(vin.instance_index); let gp = vin.world_position.xz + w.origin; var q = pbr_input_from_standard_material(vin, front);
    let kind = i32(round(vin.color.b * 2.0)); let tx = textureSample(base_color_texture, base_color_sampler, vin.uv); var c = tx.rgb;
    var up = array<vec3<f32>, 8>(vec3(1.0), vec3(0.12, 0.13, 0.15), vec3(0.80, 0.78, 0.74), vec3(0.20, 0.28, 0.42), vec3(0.36, 0.33, 0.28), vec3(0.42, 0.16, 0.14), vec3(0.18, 0.27, 0.20), vec3(0.55, 0.44, 0.34));
    var dn = array<vec3<f32>, 4>(vec3(1.0), vec3(0.075, 0.08, 0.095), vec3(0.40, 0.36, 0.29), vec3(0.12, 0.17, 0.27));
    var coat = array<vec3<f32>, 8>(vec3(0.034, 0.036, 0.040), vec3(0.075, 0.080, 0.088), vec3(0.62, 0.60, 0.55), vec3(0.42, 0.31, 0.19), vec3(0.035, 0.055, 0.120), vec3(0.115, 0.130, 0.080), vec3(0.27, 0.27, 0.28), vec3(0.24, 0.055, 0.060));
    var um = tx.a; var quilt = 0.0; var cl = vin.color.r;
    if kind == 0 {
        // 같은 사람이라도 옷 색을 달리한다. 물들일 자리는 몸 칸의 투명값에 적혀 있다: 윗옷 1.0, 살갗 0.84, 아래옷 0.69
        var lo = vin.color.g; if vin.uv.y < 0.66667 { cl = smoothstep(0.04, 0.10, abs(um - 0.843)); lo = step(um, 0.843); um = 1.0; }
        let lum = dot(c, vec3(0.3, 0.59, 0.11)); let a = up[tag & 7u]; let b = dn[(tag >> 3u) & 3u];
        if (tag & 7u) != 0u { c = mix(c, a * (0.35 + lum * 2.6), cl * (1.0 - lo) * 0.88); }
        if ((tag >> 3u) & 3u) != 0u { c = mix(c, b * (0.45 + lum * 2.2), cl * lo * 0.88); }
        // 가을부터 겨울까지, 그리고 눈 오는 날에는 드러난 다리에 긴 바지나 두꺼운 스타킹을 입힌다
        if w.season > 1.5 || w.snow > 0.3 { let skin = max(1.0 - cl, smoothstep(1.32, 1.50, tx.r / max(tx.g, 1e-3)) * step(0.10, tx.r)); let leg = skin * step(vin.world_position.y - get_world_from_local(vin.instance_index)[3].y, 0.66); let j = select(b, vec3(0.045, 0.046, 0.052), ((tag >> 3u) & 3u) == 0u); c = mix(c, j * (0.62 + 0.5 * lum), leg); cl = max(cl, leg); }
        q.material.base_color = vec4(c, um); q.material.perceptual_roughness = mix(0.52, 0.86, cl); q.material.reflectance = vec3(mix(0.42, 0.3, cl));
        q.material.base_color = alpha_discard(q.material.flags, q.material.alpha_cutoff, q.material.base_color);
        let g0 = dot(q.material.base_color.rgb, vec3(0.3, 0.59, 0.11)); q.material.base_color = vec4(mix(q.material.base_color.rgb, vec3(g0) * vec3(1.06, 1.0, 0.93), (1.0 - cl) * 0.26), q.material.base_color.a);
    } else if kind == 1 { c = select(vec3(0.80, 0.82, 0.84), vec3(0.02), ((tag >> 8u) & 1u) != 0u); q.material.base_color = vec4(c, 1.0); q.material.perceptual_roughness = 0.9; }
    else { c = coat[(tag >> 5u) & 7u]; q.material.base_color = vec4(c * (0.8 + 0.3 * vnoise(vec2(vin.world_position.y * 30.0, gp.x * 14.0))), 1.0); q.material.perceptual_roughness = 0.52; quilt = select(0.0, 1.0, (tag & 1u) != 0u); }
    // 누빔 패딩: 솜이 든 가로 칸이 부풀고 바늘땀 자리는 들어간다
    if quilt > 0.0 { let s = vin.uv.y / 0.105; let f = fract(s); let near = 1.0 - smoothstep(0.012, 0.05, fwidth(vin.world_position.y)); let puff = (f - 0.5) * (1.0 + 0.5 * vnoise(vec2(gp.x + gp.y, vin.world_position.y) * 22.0)); q.N = normalize(q.N + vec3(0.0, puff * 0.75 * near, 0.0)); q.material.base_color = vec4(q.material.base_color.rgb * (1.0 - 0.30 * near * (1.0 - smoothstep(0.0, 0.14, min(f, 1.0 - f)))), 1.0); }
    let N = q.N; let base = q.material.base_color.rgb;
    q.material.metallic = 0.0;
    // 살갗은 빛이 스며 그늘 경계가 붉고 부드럽다
    var glow = base * street_glow(w, 1.2) * (0.45 + 0.55 * max(N.y, 0.0));
    if kind == 0 && fx(5u) { let sk = 1.0 - cl; q.N = normalize(mix(N, normalize(vin.world_normal) * select(-1.0, 1.0, front), sk * 0.25)); glow += base * vec3(0.10, 0.03, 0.015) * sk * dot(w.amb, vec3(0.33)) * 0.5; }
    let sn = w.snow * step(0.55, w.snow) * smoothstep(0.55, 0.9, N.y) * 0.5 * step(1.0, f32(kind)); q.material.base_color = vec4(mix(q.material.base_color.rgb, vec3(0.85), sn), q.material.base_color.a);
    q.material.emissive = vec4(glow, 1.0);
    if (tag >> 31u) == 1u { return indoor(q, vin, 1.0); }
    return finish(q, vin, w, 1.0);
}
