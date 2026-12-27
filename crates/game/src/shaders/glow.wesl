@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let c = vin.color; let N = normalize(vin.world_normal); var s = surf(vec3(0.03), 0.4, N);
    let k = i32(round(c.r * 4.0));
    if k == 0 { s.base = vec3(0.8); s.glow = SODIUM * 1700.0 * w.lamps; }
    else if k == 4 { // 안내판과 정류장 등: g=밝기 b=빛깔 (0.95면 도착 안내기)
        let wp = vin.world_position.xyz; let h = wp.xz + w.origin; let on = dim(260.0, 24.0, w.night) * c.g;
        if c.b > 0.4 && c.b < 0.6 { // 대형 전광판: 천천히 바뀌는 추상 화면과 LED 알갱이
            let p = vin.uv / 9.0; let t = w.time * 0.10; let k = floor(t); let f = smoothstep(0.85, 1.0, fract(t)); let a = vec2(fbm(p * 1.3 + vec2(w.time * 0.05, k * 7.0)), fbm(p * 1.1 - vec2(0.0, w.time * 0.04) + k * 3.0));
            let h0 = 0.5 + 0.5 * cos(6.2832 * (hash1(vec2(k, 1.0)) + a.x * 0.8 + vec3(0.0, 0.22, 0.45))); let h1 = 0.5 + 0.5 * cos(6.2832 * (hash1(vec2(k + 1.0, 1.0)) + a.x * 0.8 + vec3(0.0, 0.22, 0.45)));
            var col = mix(h0, h1, f) * (0.35 + 0.9 * a.y); let r = abs(length(p - vec2(0.9 + 0.3 * sin(k), 1.3)) - 0.5 - 0.1 * sin(w.time * 0.4)); col += vec3(0.9) * smoothstep(0.03, 0.0, r); let g = abs(fract(vin.uv * 16.0) - 0.5); let far = smoothstep(0.3, 0.8, fwidth(vin.uv.x) * 16.0);
            s.base = vec3(0.02); s.glow = col * col * dim(2400.0, 60.0, w.night) * mix(1.9 * step(max(g.x, g.y), 0.36), 1.0, far); return shade(vin, front, s); }
        if c.b > 0.9 { let row = floor(wp.y / 0.085); let col = floor(dot(h, vec2(0.71, 0.71)) / 0.035); let t = step(0.42, hash1(vec2(col, row) + floor(h / 9.0))) * step(0.22, fract(wp.y / 0.085)); s.base = vec3(0.01); s.glow = mix(vec3(1.0, 0.42, 0.05), vec3(0.15, 1.0, 0.25), step(0.6, hash1(vec2(row, 3.0) + floor(h / 9.0)))) * t * on * 1.6; }
        else if c.b > 0.1 && c.b < 0.3 { // 광고판: 자리마다 다른 색면과 큰 도형, 글줄
            let id = floor(h / 3.0); let a = hash2(id); let b = hash2(id + 17.0); let y = wp.y; let q = dot(h - id * 3.0, vec2(0.7, 0.7)); let p0 = 0.5 + 0.5 * cos(6.2832 * (a.x + vec3(0.0, 0.33, 0.67))); let p1 = 0.5 + 0.5 * cos(6.2832 * (b.x + 0.5 + vec3(0.0, 0.2, 0.5)));
            var col = mix(p0 * 0.55 + 0.35, p1 * 0.45 + 0.1, smoothstep(0.4, 2.2, y + 0.4 * (a.y - 0.5) * q)); col = mix(col, p1 * 0.8 + 0.1, smoothstep(0.02, 0.0, length(vec2(q - 2.1 * b.y, y - 1.45)) - 0.34)); let ln = step(0.45, fract(y / 0.09)) * step(y, 0.78) * step(0.45, y); col = mix(col, vec3(0.93), ln * step(hash1(vec2(floor(q / 0.13), floor(y / 0.09)) + id), 0.72)); s.base = col * 0.5; s.glow = col * on * 0.9; }
        else { s.base = vec3(0.75); s.glow = mix(vec3(0.90, 0.96, 1.0), vec3(1.0, 0.76, 0.46), c.b) * on * mix(0.5, 2.2, w.night); }
    }
    else {
        let t = fract(w.signal + c.g * 0.99609 + 0.5 * round(c.b)) * 64.0; let on = select(select(3, 2, t < 29.5 && t >= 26.0), select(1, 3, t < 26.0), t < 26.0 || t >= 29.5);
        let col = select(select(vec3(0.05, 1.0, 0.45), vec3(1.0, 0.55, 0.02), k == 2), vec3(1.0, 0.05, 0.03), k == 1);
        s.base = col * 0.05; s.glow = col * select(0.0, dim(24000.0, 240.0, w.night), on == k);
        if c.a < 0.5 { // 보행 신호: 서 있는 사람과 걷는 사람. 차 신호가 노랑이면 초록이 깜박인다
            let u = vin.uv; let go = k == 3; let blink = go && on == 2; let lit = select(on == k, true, blink) && !(blink && fract(w.time * 1.1) > 0.5) && !(k == 1 && on == 2);
            var d = length(u - vec2(0.0, 0.62)) - 0.15; let b = max(abs(u.x) - 0.13, abs(u.y - 0.14) - 0.28); d = min(d, b);
            if go { let l = abs(u.x) - (0.10 + 0.30 * clamp((-0.10 - u.y) / 0.7, 0.0, 1.0)); d = min(d, max(abs(l) - 0.075, max(u.y + 0.08, -0.82 - u.y))); d = min(d, max(abs(abs(u.x) - 0.14 - 0.25 * clamp((0.36 - u.y) / 0.5, 0.0, 1.0)) - 0.05, max(u.y - 0.38, -0.10 - u.y))); }
            else { d = min(d, max(abs(abs(u.x) - 0.075) - 0.055, max(u.y + 0.10, -0.82 - u.y))); d = min(d, max(abs(abs(u.x) - 0.20) - 0.04, max(u.y - 0.40, -0.12 - u.y))); }
            let e = max(fwidth(u.x), 0.01); s.base = vec3(0.012); s.glow = col * select(0.0, dim(16000.0, 150.0, w.night), lit) * (1.0 - smoothstep(-e, e, d)); }
    }
    return shade(vin, front, s);
}
