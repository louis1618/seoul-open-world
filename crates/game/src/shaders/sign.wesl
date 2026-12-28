import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler, emissive_texture, emissive_sampler};
// 간판: 글자판은 거리장이라 가까이에서도 획이 또렷하다. ext.x=1이면 바탕 없는 글자
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin; let N = normalize(vin.world_normal); let mode = i32(round(vin.uv_b.x)); let r = vin.uv_b.y; let cut = ext.x > 0.5;
    let code = i32(round(vin.color.a * 255.0)); let font = code / 64; let ink = bitcast<vec4<f32>>(textureLoad(cover, vec2<i32>(0, 100 + code % 64), 0)).rgb;
    let t = textureSample(base_color_texture, base_color_sampler, vin.uv); let photo = textureSample(emissive_texture, emissive_sampler, vin.uv).rgb;
    let m = vin.uv * 8.0; let fm = max(max(fwidth(m.x), fwidth(m.y)), 1e-4); let fu = vec2(length(dpdx(vin.uv)), length(dpdy(vin.uv)));
    // 때: 위에서 흘러내린 물자국과 가장자리에 낀 먼지
    let along = dot(gp, normalize(vec2(-N.z, N.x) + vec2(1e-5, 0.0))); let run = fbm(vec2(along * 5.0 + r * 40.0, wp.y * 0.35)); let grit = fbm(vec2(along, wp.y) * 1.7 + r * 9.0); let old = fract(r * 5.7);
    let raw = pow(vin.color.rgb, vec3(2.2)); let bleached = faded(mix(raw, vec3(dot(raw, vec3(0.35, 0.5, 0.15))), 0.32 * old), 0.955);
    let bg = bleached * (0.80 + 0.28 * grit) * (1.0 - (0.10 + 0.34 * old) * smoothstep(0.46, 0.80, run));
    // 가게가 닫는 늦은 밤에는 하나씩 꺼진다. 열에 하나는 고장 나 어둡다
    let h = select(w.sky, w.sky + 24.0, w.sky < 5.0); let open = step(fract(r * 7.3) * 0.97, mix(0.14, 1.0, smoothstep(26.0, 22.6, h)) * smoothstep(5.0, 6.5, h)) * step(0.09, fract(r * 17.0));
    let k = w.night * w.dusk * open * mix(0.55, 1.30, fract(r * 3.1));
    var base = bg; var glow = vec3(0.0); var rough = 0.42; var metal = 0.0; var on = 0.0;
    if mode < 3 {
        // 거리장 한 단위가 화면에서 차지하는 폭: 6화소 여백이 0.5
        let d = select(select(t.x, t.y, font == 1), select(t.z, t.w, font == 3), font >= 2); let px = length(fu) * 4096.0 * 0.7071; let aa = clamp(px / 12.0, 0.004, 0.5); on = clamp((d - 0.5) / aa + 0.5, 0.0, 1.0);
        if cut && on < 0.02 { discard; }
        base = mix(bg, ink * (0.85 + 0.2 * grit), on); if cut { base = select(ink, vec3(0.05), vin.color.r > 0.0 && vin.color.g == 0.0); }
        rough = mix(0.34, 0.30, on);
        // 형광등이 든 판은 등이 있는 가운데가 밝고 가장자리가 어둡다
        let tube = 0.80 + 0.34 * vnoise(vec2(along * 1.6, wp.y * 1.1) + r * 50.0);
        if mode == 1 { glow = select(mix(bg * 1.1 + 0.012, ink * 0.9, on), ink * on, cut) * 20.0 * k * tube; }
        if mode == 2 { glow = ink * on * 34.0 * k + bg * exp2(-clamp((0.5 - d) * 11.0, 0.0, 9.0)) * 6.0 * k * (1.0 - on); }
        if cut && vin.color.r > 0.3 && mode == 2 { glow *= 0.55; } // 채널 글자의 안쪽 겹
    } else if mode == 3 { // LED 판: 줄마다 색이 다르고 물결치듯 흐른다
        let s = vec2(0.085, 0.13); let q = m / s; let id = floor(q); let f = (fract(q) - 0.5) * s; let far = smoothstep(0.02, 0.07, fm); let hue = hash1(vec2(id.y, floor(r * 97.0))); let step_ = floor(w.time * (1.5 + 2.0 * r)); let lit = step(0.32, fract(id.x * 0.25 + id.y * 0.37 + step_ * 0.25));
        let c = select(select(select(vec3(1.0, 0.10, 0.08), vec3(0.10, 0.45, 1.0), hue > 0.25), vec3(0.15, 1.0, 0.35), hue > 0.5), vec3(1.0, 0.75, 0.15), hue > 0.75); let dot_ = 1.0 - smoothstep(0.012, 0.012 + max(fm, 0.004), length(f));
        base = mix(vec3(0.012), vec3(0.10), dot_ * (1.0 - far)); glow = c * mix(dot_ * 95.0, 3.6, far) * lit * k; rough = 0.35;
    } else if mode == 4 { // 전구 줄: 한 칸 걸러 번갈아 켜진다
        let s = 0.15; let q = m.x / s; let id = floor(q); let f = vec2((fract(q) - 0.5) * s, m.y - 0.0375); let far = smoothstep(0.03, 0.10, fm); let run_ = 0.45 + 0.55 * step(0.5, fract(id * 0.3334 - floor(w.time * 3.0) * 0.3334 + 0.1)); let bulb = 1.0 - smoothstep(0.026, 0.026 + max(fm, 0.004), length(f));
        base = mix(vec3(0.10, 0.085, 0.06), vec3(0.75, 0.70, 0.60), bulb * (1.0 - far)); glow = raw * mix(bulb * 120.0 + 5.0 * exp(-length(f) * 26.0), 15.0, far) * run_ * k; rough = 0.3;
    } else if mode == 5 { base = raw * 0.6 + 0.2; glow = mix(raw, vec3(1.0), 0.35) * 62.0 * k; rough = 0.3; // 네온관
    } else if mode == 6 { base = photo * (0.80 + 0.2 * grit) * 0.85; glow = photo * 15.0 * k; rough = 0.38; // 사진 배너
    } else if mode == 8 { // 천막 차양: 햇볕과 가게 불빛이 천을 비쳐 나온다
        let sw_ = band(m.x / 0.44, 0.0, 0.5, fm / 0.44) * f32(code % 64 > 0); let fold = 0.88 + 0.18 * vnoise(vec2(m.x * 3.1 + r * 40.0, m.y * 1.3)); base = mix(raw * (1.0 - 0.18 * old), vec3(0.72, 0.70, 0.66), sw_) * fold * (1.0 - 0.22 * smoothstep(0.45, 0.80, grit) * old); base = mix(base, vec3(0.16, 0.15, 0.13), (0.10 + 0.34 * smoothstep(0.42, 0.78, vnoise(vec2(m.x * 6.5 + r * 90.0, m.y * 0.7)))) * (0.35 + 0.65 * old)); rough = 0.86; // 빗물이 끌고 내려온 때
        glow = base * (w.amb * 0.16 * (1.0 - w.night) + vec3(1.0, 0.82, 0.60) * 5.5 * k * select(0.55, 1.0, N.y < 0.2));
    } else { // 위쪽 등이 쓸어내리는 나무나 금속 판
        let slat = fract(m.y / 0.12); let wood = step(raw.b * 1.25, raw.r); let line_ = 1.0 - 0.5 * band(m.y / 0.12, 0.0, 0.12, fm / 0.12); base = bg * line_ * mix(1.0, 0.72 + 0.6 * fbm(vec2(m.x * 1.2 + floor(m.y / 0.12) * 7.0, m.y * 22.0)), wood); rough = mix(0.45, 0.6, wood); metal = 0.35 * (1.0 - wood);
        let spot = 0.35 + 0.65 * pow(0.5 + 0.5 * cos(m.x * 6.2832 / 1.3), 2.0); glow = (base + 0.004) * vec3(1.0, 0.86, 0.66) * 30.0 * k * spot * smoothstep(-0.2, 1.0, m.y);
    }
    var s = surf(base * 0.92, rough + 0.25 * old * smoothstep(0.4, 0.7, grit), N); s.refl = 0.45; s.metal = metal;
    s.glow = glow + base * street_glow(w, 3.0) * 0.6;
    var o = shade(vin, front, weather(s, w, vin.uv * 50.0, 0.0, 0.0, N));
    if cut { o.color = vec4(o.color.rgb, on); }
    return o;
}
