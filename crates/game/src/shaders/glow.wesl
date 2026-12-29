import bevy_pbr::render::pbr_bindings::{emissive_texture, emissive_sampler};
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let c = vin.color; let N = normalize(vin.world_normal); var s = surf(vec3(0.03), 0.4, N);
    let k = i32(round(c.r * 4.0));
    if k == 0 { s.base = vec3(0.8); s.glow = SODIUM * 1700.0 * w.lamps; }
    else if k == 4 { // 안내판과 정류장 등: g=밝기 b=빛깔 (0.95면 도착 안내기)
        let wp = vin.world_position.xyz; let h = wp.xz + w.origin; let on = dim(260.0, 24.0, w.night) * c.g;
        if c.b > 0.4 && c.b < 0.6 { // 대형 전광판: 천천히 바뀌는 추상 화면과 LED 알갱이
            // 게임 안에서 찍은 서울 풍경과 음식 사진이 천천히 움직이며 넘어간다 (xy=칸, z=보여 줄 높이)
            let t = w.time * 0.13; let scene = floor(t); let ft = fract(t); let kk = i32(scene - 6.0 * floor(scene / 6.0));
            var reel = array<vec3<f32>, 6>(vec3(1.0, 0.0, 0.27), vec3(0.0, 1.0, 0.36), vec3(2.0, 0.0, 0.21), vec3(3.0, 0.0, 0.10), vec3(0.0, 1.0, 0.60), vec3(1.0, 1.0, 0.46)); let r = reel[kk];
            let q = vec2(vin.uv.x / 27.0, r.z + vin.uv.y / 27.0 * 0.6667); let z = 0.94 - 0.10 * ft; let q2 = vec2((q.x - 0.5) * z + 0.5 + 0.02 * ft, r.z + (q.y - r.z) * z + 0.02 * ft); let k42 = vec2(0.25, 0.5);
            var col = textureSampleGrad(emissive_texture, emissive_sampler, (r.xy + clamp(q2, vec2(0.004), vec2(0.994))) * k42, dpdx(vin.uv) / 27.0 * k42, dpdy(vin.uv) / 27.0 * k42).rgb; col = sqrt(max(col, vec3(0.0))) * 1.05;
            let g = abs(fract(vin.uv * 16.0) - 0.5); let far = smoothstep(0.3, 0.8, fwidth(vin.uv.x) * 16.0);
            s.base = vec3(0.02); s.glow = col * col * dim(2400.0, 60.0, w.night) * mix(1.9 * step(max(g.x, g.y), 0.36), 1.0, far); return shade(vin, front, s); }
        if c.b > 0.9 { let row = floor(wp.y / 0.085); let col = floor(dot(h, vec2(0.71, 0.71)) / 0.035); let t = step(0.42, hash1(vec2(col, row) + floor(h / 9.0))) * step(0.22, fract(wp.y / 0.085)); s.base = vec3(0.01); s.glow = mix(vec3(1.0, 0.42, 0.05), vec3(0.15, 1.0, 0.25), step(0.6, hash1(vec2(row, 3.0) + floor(h / 9.0)))) * t * on * 1.6; }
        else if c.b > 0.1 && c.b < 0.3 { // 정류장 광고판: 자리마다 다른 포스터가 안에서 비춰진다
            let T = normalize(cross(N, vec3(0.0, 1.0, 0.0)) + vec3(1e-5, 0.0, 0.0)); let mid = h + T.xz * (vin.uv.x - 0.5) * 1.12; let pick = floor(hash1(floor(mid * 0.23 + 0.37) + select(0.0, 5.0, dot(N.xz, vec2(0.71, 0.70)) > 0.0)) * 7.999);
            let q = (vin.uv - 0.5) * vec2(1.07, 1.045) + 0.5; let edge = max(abs(q.x - 0.5), abs(q.y - 0.5)); let cell = vec2(pick % 4.0, floor(pick / 4.0));
            let t = textureSampleGrad(emissive_texture, emissive_sampler, (cell + clamp(q, vec2(0.004), vec2(0.996))) / vec2(4.0, 2.0), dpdx(vin.uv) / vec2(4.0, 2.0), dpdy(vin.uv) / vec2(4.0, 2.0)).rgb;
            let back = 0.86 + 0.14 * cos((vin.uv.y - 0.5) * 18.0); let ink = select(t, vec3(0.02), edge > 0.5); s.base = ink * 0.55; s.rough = 0.12; s.glow = ink * back * on * 0.75; }
        else { s.base = vec3(0.75); s.glow = mix(vec3(0.90, 0.96, 1.0), vec3(1.0, 0.76, 0.46), c.b) * on * mix(0.5, 2.2, w.night); }
    }
    else {
        let t = fract(w.signal + c.g * 0.99609 + 0.5 * round(c.b)) * 104.0; let ped = c.a < 0.5; let arrow = c.a > 0.6 && c.a < 0.9; // 숫자는 props.rs의 signal_state와 같다
        let on = select(select(1, 2, (t >= 30.0 && t < 33.0) || (!ped && t >= 47.0 && t < 49.0)), 3, select((t < 30.0), ((t >= 35.0) && (t < 47.0)), arrow));
        let col = select(select(vec3(0.05, 1.0, 0.45), vec3(1.0, 0.55, 0.02), k == 2), vec3(1.0, 0.05, 0.03), k == 1);
        s.base = col * 0.05; s.glow = col * select(0.0, dim(24000.0, 240.0, w.night), on == k);
        if arrow { // 좌회전 화살표
            let u = vin.uv; let head = max(abs(u.y) - (u.x + 0.72) * 1.15, u.x + 0.12); let d = min(head, max(abs(u.y) - 0.13, abs(u.x - 0.22) - 0.42)); let e = max(fwidth(u.x), 0.02);
            s.base = vec3(0.012, 0.03, 0.02); s.glow *= 1.0 - smoothstep(-e, e, d); }
        if ped { // 보행 신호: 서 있는 사람과 걷는 사람. 차 신호가 노랑이면 초록이 깜박인다
            let u = vin.uv; let go = k == 3; let blink = go && on == 2; let lit = select(on == k, true, blink) && !(blink && fract(w.time * 1.1) > 0.5) && !(k == 1 && on == 2);
            var d = length(u - vec2(0.0, 0.62)) - 0.15; let b = max(abs(u.x) - 0.13, abs(u.y - 0.14) - 0.28); d = min(d, b);
            if go { let l = abs(u.x) - (0.10 + 0.30 * clamp((-0.10 - u.y) / 0.7, 0.0, 1.0)); d = min(d, max(abs(l) - 0.075, max(u.y + 0.08, -0.82 - u.y))); d = min(d, max(abs(abs(u.x) - 0.14 - 0.25 * clamp((0.36 - u.y) / 0.5, 0.0, 1.0)) - 0.05, max(u.y - 0.38, -0.10 - u.y))); }
            else { d = min(d, max(abs(abs(u.x) - 0.075) - 0.055, max(u.y + 0.10, -0.82 - u.y))); d = min(d, max(abs(abs(u.x) - 0.20) - 0.04, max(u.y - 0.40, -0.12 - u.y))); }
            let e = max(fwidth(u.x), 0.01); s.base = vec3(0.012); s.glow = col * select(0.0, dim(16000.0, 150.0, w.night), lit) * (1.0 - smoothstep(-e, e, d)); }
    }
    return shade(vin, front, s);
}
