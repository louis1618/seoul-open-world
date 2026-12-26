import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let t = textureSample(base_color_texture, base_color_sampler, vin.uv); if t.a < 0.4 { discard; }
    let N = normalize(vin.world_normal); let digit = vin.uv.y > 0.7188 && vin.uv.y < 0.75;
    let c = select(t.rgb * vin.color.rgb, vin.color.rgb, digit); var s = surf(c * 0.85, 0.45, N);
    let r = hash1(floor(vin.uv * vec2(8.0, 32.0)) + floor((vin.world_position.xz + w.origin) / 6.0));
    // 밤에는 글자와 바탕이 함께 빛나는 판형 간판
    s.glow = c * vin.color.a * w.night * step(r, 0.86) * mix(120.0, 420.0, r) + s.base * street_glow(w, 3.0) * 0.6;
    return shade(vin, front, weather(s, w, vin.uv * 50.0, 0.0, 0.0, N));
}
