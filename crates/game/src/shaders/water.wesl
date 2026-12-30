fn wave(p: vec2<f32>, t: f32, d: vec2<f32>, l: f32, a: f32) -> vec2<f32> {
    let k = 6.2832 / l; let ph = dot(p, d) * k + t * sqrt(9.8 * k);
    return d * k * a * cos(ph);
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let wp = vin.world_position.xyz; let p = wp.xz + w.origin; let V = view.world_position - wp; let dist = length(V);
    let brook = vin.color.r < 0.5; let t = w.time * select(0.7, 1.0, brook); let g = 0.55 + 0.9 * w.wind; let fw = max(fwidth(p.x), fwidth(p.y)); let px = dpdx(p); let py = dpdy(p);
    var n = vec2(0.0);
    if brook {
        // 얕은 개울: 바닥의 돌을 넘으며 잘게 부서지는 물결이 하류(동쪽)로 흐른다
        let f1 = vec2(p.x * 0.9 - w.time * 0.95, p.y * 2.1); let f2 = vec2(p.x * 2.3 - w.time * 1.5, p.y * 4.4 + 3.0); let e0 = 0.12; let near_ = smoothstep(0.6, 0.12, fw);
        n += (vec2(vnoise(f1 + vec2(e0, 0.0)), vnoise(f1 + vec2(0.0, e0))) - vnoise(f1)) / e0 * vec2(0.050, 0.085) * near_;
        n += (vec2(vnoise(f2 + vec2(e0, 0.0)), vnoise(f2 + vec2(0.0, e0))) - vnoise(f2)) / e0 * vec2(0.035, 0.050) * near_;
    } else {
    // 바람 쪽으로 몰린 여러 갈래의 물결을 포갠다. 물결마다 센 곳과 잔 곳이 따로 떠다녀 같은 무늬가 이어지지 않는다
    let warp = (vec2(vnoise(p * 0.021 + t * 0.02), vnoise(p * 0.021 + 40.0 - t * 0.015)) - 0.5) * 7.0 + (vec2(vnoise(p * 0.13), vnoise(p * 0.13 + 71.0)) - 0.5) * 2.2; let q = p + warp;
    var l = 6.2; for (var i = 0; i < 10; i++) {
        let fi = f32(i); let ang = 0.62 + (fract(fi * 0.618 + 0.35) - 0.5) * (2.3 + 0.35 * fi); let packet = smoothstep(0.25, 0.80, vnoise(p / (l * 2.4) + fi * 17.3 + vec2(t * 0.03, -t * 0.02))); let dir = vec2(cos(ang), sin(ang)); let keep = smoothstep(0.34, 0.09, (abs(dot(px, dir)) + abs(dot(py, dir))) / l);
        if keep > 0.0 { n += wave(q, t + fi * 9.0, dir, l, l * 0.0034 * (0.30 + 0.52 * fi)) * keep * (0.15 + 1.25 * packet); } l *= 0.66; }
    }
    let e = 0.09; let d1 = p * 1.9 + vec2(t * 0.55, t * 0.3); let d2 = p * 3.7 - vec2(t * 0.6, -t * 0.4);
    let micro = smoothstep(0.5, 0.12, fw);
    if micro > 0.0 {
        n += (vec2(vnoise(d1 + vec2(e, 0.0)), vnoise(d1 + vec2(0.0, e))) - vnoise(d1)) / e * 0.055 * micro;
        n += (vec2(vnoise(d2 + vec2(e, 0.0)), vnoise(d2 + vec2(0.0, e))) - vnoise(d2)) / e * 0.044 * micro;
        // 바람에 쓸린 잔물결: 센 바람 자국 안에서만 까끌하게 인다
        if !brook { let fine = smoothstep(0.11, 0.03, fw) * (0.35 + 1.1 * smoothstep(0.35, 0.7, vnoise(p * 0.06 + t * 0.05))); if fine > 0.0 { let d3 = mat2x2(0.81, 0.58, -0.58, 0.81) * p * vec2(5.2, 9.0) + vec2(t * 1.3, -t * 0.9); n += (vec2(vnoise(d3 + vec2(e, 0.0)), vnoise(d3 + vec2(0.0, e))) - vnoise(d3)) / e * 0.075 * fine; } }
    }
    if w.rain > 0.0 && micro > 0.0 { let c = floor(p * 3.0); let f = fract(p * 3.0) - 0.5; let h = hash2(c); let tt = fract(w.time * 1.6 + h.x * 9.0); let d = length(f - (h - 0.5) * 0.5); n += f * sin((d - tt * 0.5) * 40.0) * smoothstep(0.12, 0.0, abs(d - tt * 0.5)) * (1.0 - tt) * 2.0 * w.rain * micro; }
    let gust = select(0.55 + 0.9 * fbm(p * 0.009 + t * 0.01), 1.0 / g, brook); var N = normalize(vec3(-n.x * g * gust, 1.0, -n.y * g * gust));
    // 멀리서는 이쪽으로 기운 물결면이 더 많이 보인다: 물가의 하늘이 아니라 조금 높은 하늘이 비친다
    { let tilt = select(0.230, 0.110, brook) * g * gust * mix(select(0.55, 0.0, brook), 1.0, smoothstep(0.01, 0.35, fw)) * (1.0 - smoothstep(0.10, 0.45, V.y / dist)); N = normalize(N + vec3(V.x, 0.0, V.z) / dist * tilt); }
    let murk = fbm(p * 0.004); var c = mix(vec3(0.026, 0.040, 0.036), vec3(0.044, 0.056, 0.042), murk);
    if brook { let bed = fbm(p * vec2(0.55, 1.1) + n * 0.5); c = mix(vec3(0.012, 0.016, 0.011), vec3(0.040, 0.040, 0.026), smoothstep(0.30, 0.70, bed)) * (0.7 + 0.6 * vnoise(p * 3.0 + n)); }
    // 보이지 않게 된 잔물결은 거칠기로 옮긴다
    var s = surf(c, mix(0.075, 0.24, smoothstep(0.1, 5.0, fw)) * mix(0.85, 1.25, gust - 0.55) + 0.10 * w.rain, N); s.refl = select(mix(0.36, 0.62, max(smoothstep(0.3, 4.0, fw), smoothstep(14.0, 3.0, w.high))), 0.50, brook); s.h = -7.0;
    // 수중보를 넘는 물: 흐름을 따라 늘어진 흰 물줄기와 아래에서 끓는 물거품
    let foam = select(clamp(1.0 - vin.color.b, 0.0, 1.0), 0.0, brook);
    if foam > 0.002 {
        let al = dot(p, vec2(0.5261, 0.8504)); let dn = dot(p, vec2(-0.8504, 0.5261)); let steep = smoothstep(0.995, 0.94, normalize(vin.world_normal).y);
        let run = fbm(vec2(al * 1.9, dn * 0.22 - w.time * 0.9)) * 0.6 + vnoise(vec2(al * 6.5, dn * 0.7 - w.time * 2.6)) * 0.4; let boil = fbm(p * 0.75 + vec2(w.time * 0.35, -w.time * 0.22)) * 0.6 + vnoise(p * 3.1 - vec2(w.time * 0.8, w.time * 0.5)) * 0.4;
        let white = smoothstep(0.92 - 0.75 * foam, 1.12 - 0.55 * foam, mix(boil, run, max(steep, 0.35)) + 0.22 * foam);
        s.base = mix(s.base, vec3(0.50, 0.56, 0.575) * (0.72 + 0.42 * run), white * 0.86); s.rough = mix(s.rough, 0.75, white); s.n = normalize(mix(N, normalize(vin.world_normal) + vec3(run - 0.5, 0.0, boil - 0.5) * 0.7, clamp(foam * 1.4, 0.0, 1.0)));
    }
    // 강변의 등불이 물에 길게 늘어진다
    s.glow = c * SODIUM * w.lamps * 0.6;
    if w.lamps > 0.0 {
        let V1 = normalize(V); let R = reflect(-V1, N); let az = atan2(R.x, R.z) * 34.0; let el = max(R.y, 0.0); var lit = vec3(0.0);
        for (var i = 0; i < 2; i++) {
            let u = az * (1.0 + f32(i) * 1.37) + f32(i) * 3.7; let id = floor(u); let h = hash2(vec2(id, 7.0 + f32(i))); let d = abs(fract(u) - 0.3 - 0.4 * h.x);
            let tone = mix(mix(SODIUM, vec3(1.0, 0.93, 0.84), step(0.45, h.y)), select(vec3(1.0, 0.25, 0.18), vec3(0.45, 0.75, 1.0), h.x > 0.5), step(0.88, h.y));
            lit += tone * smoothstep(0.30, 0.02, d) * step(0.35, h.y) * exp(-el * mix(9.0, 26.0, h.x)) * (0.4 + 1.4 * h.x);
        }
        s.glow += lit * w.lamps * 3.4 * pow(1.0 - max(dot(N, V1), 0.0), 3.0);
    }
    // 달빛무지개분수가 물에 비친다: 물줄기를 다리에서 26 m 떨어진 빛의 장막으로 보고 되비친 눈길이 닿는 색을 얹는다
    if !brook && w.night > 0.05 && fountain(w) {
        let at = on_banpo(p); if abs(at.x) < 900.0 && abs(at.y) < 700.0 {
            let V1 = V / dist; let R = reflect(-V1, N); let r2 = on_banpo(R.xz + vec2(6356.9, 1189.6)); let to = -r2.y * sign(at.y); let F1 = pow(1.0 - max(dot(N, V1), 0.0), 3.0); var g2 = vec3(0.0);
            if abs(at.y) > 26.0 && to > 0.02 { let k = (abs(at.y) - 26.0) / to; let hs = at.x + k * r2.x; let hy = k * max(R.y, 0.0); g2 = rainbow((hs + 285.0) / 144.0, w.time) * smoothstep(23.0, 13.0, hy) * smoothstep(300.0, 275.0, abs(hs)) * 8.0 * F1; }
            // 물줄기가 떨어지는 자리의 물보라
            g2 += rainbow((at.x + 285.0) / 144.0, w.time) * exp(-abs(abs(at.y) - 40.0) / 7.0) * smoothstep(295.0, 280.0, abs(at.x)) * (0.20 + 0.80 * smoothstep(0.45, 0.8, vnoise(p * 1.7 + w.time * 2.0)));
            s.glow += g2 * w.night;
        }
    }
    // 다리와 건물, 강가의 숲이 비친다
    var got = vec4(0.0); var F = 0.0;
    if dist > select(3.0, 1.2, brook) {
        let V1 = V / dist; let k = g * gust * mix(1.0, 0.30, smoothstep(0.04, 0.9, fw)) * (1.0 + 1.6 * w.rain); let rnd = fract(52.9829189 * fract(dot(vin.position.yx + fract(w.time * 43.0) * 53.0, vec2(0.06711056, 0.00583715)))) - 0.5; let smear = rnd * 0.085 * g * gust * smoothstep(0.03, 0.40, fw); let Nr = normalize(vec3(-n.x * k + V1.x * smear, 1.0, -n.y * k + V1.z * smear)); var R = reflect(-V1, Nr); R = normalize(vec3(R.x, max(R.y, 0.012), R.z));
        got = mirror(wp, R, 1.4, fract(52.9829189 * fract(dot(vin.position.xy + fract(w.time * 61.0) * 37.0, vec2(0.06711056, 0.00583715))))); F = min(0.02 + 0.98 * pow(1.0 - max(dot(N, V1), 0.0), 5.0), 0.70);
        F *= 1.0 - 0.85 * smoothstep(0.1, 0.8, foam); s.refl *= 1.0 - got.a;
    }
    // 강물의 빛깔은 물속에서 흩어져 나온 빛이라 구름 그림자가 또렷한 얼룩으로 지지 않는다
    let soak = 0.72 * (1.0 - clamp(foam * 1.4, 0.0, 1.0)) * (1.0 - w.night) * select(1.0, 0.0, brook); let Lw = lights.directional_lights[0].direction_to_light; s.glow += s.base * soak * w.sun * max(Lw.y, 0.0) * 0.318 * 0.80 * (1.0 - 0.8 * w.cloud); s.base *= 1.0 - soak * (1.0 - 0.8 * w.cloud);
    s.base = mix(s.base, vec3(0.75, 0.80, 0.85), w.snow * 0.25 * smoothstep(0.55, 0.7, fbm(p * 0.05)));
    var o = shade(vin, front, s); o.color = vec4(veil(w, wp, o.color.rgb + got.rgb * got.a * F * 0.80), o.color.a); return o;
}
