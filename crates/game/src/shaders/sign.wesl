import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
// 간판: 글자판은 거리장이라 가까이에서도 획이 또렷하다. ext.x=1이면 바탕 없는 글자
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let wp = vin.world_position.xyz; let N = normalize(vin.world_normal);
    let code = i32(round(vin.color.a * 255.0)); let font = code / 64; let ink = bitcast<vec4<f32>>(textureLoad(cover, vec2<i32>(0, 100 + code % 64), 0)).rgb;
    let t = textureSample(base_color_texture, base_color_sampler, vin.uv); let d = select(select(t.x, t.y, font == 1), select(t.z, t.w, font == 3), font >= 2);
    // 거리장 한 단위가 화면에서 차지하는 폭: 6화소 여백이 0.5
    let px = length(vec2(length(dpdx(vin.uv) * vec2(4096.0, 2048.0)), length(dpdy(vin.uv) * vec2(4096.0, 2048.0)))) * 0.7071; let aa = clamp(px / 12.0, 0.004, 0.5);
    let on = clamp((d - 0.5) / aa + 0.5, 0.0, 1.0);
    let mode = i32(round(vin.uv_b.x)); let r = vin.uv_b.y; let cut = ext.x > 0.5;
    if cut && on < 0.02 { discard; }
    let grit = fbm(wp.xy * 1.3 + wp.zz * 0.9); let bg = pow(vin.color.rgb, vec3(2.2)) * (0.82 + 0.25 * grit);
    var base = mix(bg, ink, on); if cut { base = select(ink, vec3(0.05), vin.color.r > 0.0); }
    var s = surf(base * 0.92, mix(0.42, 0.32, on), N); s.refl = 0.45;
    // 가게가 닫는 늦은 밤에는 하나씩 꺼진다
    let h = select(w.sky, w.sky + 24.0, w.sky < 5.0); let open = step(fract(r * 7.3) * 0.97, mix(0.14, 1.0, smoothstep(26.0, 22.6, h)) * smoothstep(5.0, 6.5, h)); let k = w.night * open * mix(0.65, 1.15, r);
    var glow = vec3(0.0);
    if mode == 1 { glow = mix(bg * 1.05 + 0.01, ink, on) * 15.0 * k; } // 판 전체가 빛나는 간판
    if mode == 2 { glow = ink * on * 27.0 * k + bg * exp2(-clamp((0.5 - d) * 11.0, 0.0, 9.0)) * 5.0 * k * (1.0 - on); } // 글자만 빛나고 바탕에 번진다
    s.glow = glow + base * street_glow(w, 3.0) * 0.6;
    var o = shade(vin, front, weather(s, w, vin.uv * 50.0, 0.0, 0.0, N));
    if cut { o.color = vec4(o.color.rgb, on); }
    return o;
}
