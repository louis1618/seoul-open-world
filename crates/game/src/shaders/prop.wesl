// 거리 시설. uv.x=재질 갈래(tools/15_street.py), uv.y=구석이 가려진 정도
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin; let N = normalize(vin.world_normal); let land = vin.uv.x > 900.0; let k = select(i32(round(vin.uv.x)), 0, land);
    let paint = vin.color.rgb; let occ = select(1.0 - 0.72 * vin.uv.y, 1.0, land);   // 유리 지붕과 벽이 되비추는 빛이 있어 구석도 새까맣지는 않다
     let up = abs(N.y) > 0.7; let T = normalize(vec2(-N.z, N.x) + vec2(1e-5, 0.0)); let q = select(vec2(dot(gp, T), wp.y), gp, up); let f = max(fwidth(q), vec2(1e-4)); let fw = max(f.x, f.y); let near = 1.0 - smoothstep(0.012, 0.06, fw);
    let cloud = 0.85 + 0.3 * vnoise(wp.xz * 3.0 + wp.y * 2.0); let run = fbm(vec2(q.x * 5.0, q.y * 0.45)); let drip = select(smoothstep(0.50, 0.80, run), 0.0, up); let grit = fbm(q * 2.3);
    var c = paint * cloud; var rough = mix(0.8, 0.42, vin.color.a); var metal = vin.color.a * 0.7; var n = N; var dirt = 0.16 * drip + 0.14 * smoothstep(0.5, 0.8, grit); var refl = 0.5;
    if k == 1 { // 화강석 통돌
        c = paint * mix(vec3(1.0), tex(9, q * 1.4), 0.85 * near) * (0.88 + 0.22 * grit); rough = 0.62;
    } else if k == 2 { // 화강석 판: 0.9 x 0.62 m, 판마다 색이 조금 다르고 줄눈이 파였다
        let s = q / vec2(0.90, 0.62); let h = hash1(floor(s)); let j = max(band(s.x, 0.0, 0.010, f.x / 0.90), band(s.y, 0.0, 0.014, f.y / 0.62)); c = paint * (0.90 + 0.18 * h) * mix(vec3(1.0), tex(9, q * 1.1 + h * 3.0), 0.8 * near) * (1.0 - 0.70 * j); rough = 0.40 + 0.25 * grit; dirt *= 1.4;
    } else if k == 3 { // 거칠게 다듬은 벽돌
        let s = q / vec2(0.60, 0.30); let h = hash1(floor(s)); let j = max(band(s.x, 0.0, 0.016, f.x / 0.60), band(s.y, 0.0, 0.03, f.y / 0.30)); let r = vnoise(q * 34.0) - 0.5; c = paint * (0.84 + 0.30 * h) * (1.0 + 0.5 * r * near) * mix(vec3(1.0), tex(9, q * 2.0), 0.7 * near) * (1.0 - 0.6 * j); rough = 0.85; n = normalize(N + vec3(T.x, 0.0, T.y) * r * 0.35 * near + vec3(0.0, (vnoise(q * 34.0 + 9.0) - 0.5) * 0.35 * near, 0.0)); dirt *= 1.6;
    } else if k == 4 || k == 5 { // 계단 벽의 타일
        let z = select(vec2(0.30, 0.15), vec2(0.10, 0.10), k == 4); let s = q / z; let h = hash2(floor(s)); let j = clamp(band(s.x, 0.0, 0.006 / z.x * 1.2, f.x / z.x) + band(s.y, 0.0, 0.006 / z.y * 1.2, f.y / z.y), 0.0, 1.0); c = paint * (0.86 + 0.22 * h.x) * mix(1.0, 0.42, j); rough = mix(0.20, 0.7, j); n = normalize(N + vec3(T.x * (h.x - 0.5), h.y - 0.5, T.y * (h.x - 0.5)) * 0.045 * near); dirt *= 1.3;
    } else if k == 6 { // 결이 난 스테인리스와 알루미늄: 이음매, 손자국, 물자국
        let g = vnoise(vec2(q.x * 2.0, q.y * 260.0)); let s = q.x / 1.30; let j = band(s, 0.0, 0.006, f.x / 1.30); c = paint * (0.92 + 0.14 * g * near) * (0.95 + 0.1 * hash1(vec2(floor(s), 2.0))) * (1.0 - 0.6 * j); rough = 0.26 + 0.10 * g + 0.22 * grit; metal = vin.color.a; dirt *= 0.8;
    } else if k == 7 { // 지붕 밑의 길쭉한 판
        let s = vec2(gp.x + gp.y * 0.0, gp.y) / 0.15; let j = max(band(s.y, 0.0, 0.05, f.y / 0.15) * abs(T.x) * 0.0 + band(s.x, 0.0, 0.05, f.x / 0.15), 0.0); c = paint * (0.95 + 0.08 * hash1(vec2(floor(s.x), 1.0))) * (1.0 - 0.55 * j); rough = 0.36; metal = 0.2; dirt *= 0.7;
    } else if k == 8 { // 점자블록: 30 cm 한 장에 돌기 36개
        let s = q / 0.30; let e = (fract(s * 6.0) - 0.5) / 6.0 * 0.30; let d = length(e); let dome = (1.0 - smoothstep(0.011, 0.016, d)) * near; let j = max(band(s.x, 0.0, 0.012, f.x / 0.3), band(s.y, 0.0, 0.012, f.y / 0.3)); c = paint * (0.86 + 0.2 * hash1(floor(s))) * (1.0 - 0.5 * j) * (0.84 + 0.24 * dome) * (0.75 + 0.45 * grit); let b = e / max(d, 1e-4) * smoothstep(0.004, 0.012, d) * dome; n = normalize(N + vec3(b.x, 0.0, b.y) * 0.8); rough = 0.75;
    } else if k == 11 { // 공동현관 유리: 안쪽의 환한 복도가 비친다
        c = paint * (0.9 + 0.2 * grit); rough = 0.05; refl = 1.3; dirt = 0.05 * smoothstep(0.55, 0.8, grit); n = normalize(N + vec3((vnoise(q * 0.7) - 0.5) * 0.012, (vnoise(q * 0.7 + 7.0) - 0.5) * 0.012, 0.0));
    } else if k == 9 { c = paint * mix(vec3(1.0), tex(10, q * 0.6), 0.8 * near) * (0.8 + 0.35 * grit); rough = 0.85; dirt *= 1.5;
    } else if k == 12 { // 잎과 꽃: 볕이 비쳐 든다
        c = paint * (0.80 + 0.45 * vnoise(wp.xz * 9.0 + wp.y * 7.0)); rough = 0.72; dirt = 0.0; refl = 0.25; if N.y < 0.0 { n = normalize(vec3(N.x, 0.25, N.z)); }
    } else if k == 13 { // 나무 판자: 0.14 m 폭, 판마다 빛깔이 다르고 결이 길게 흐른다
        let s = vec2(select(q.x, gp.x, up), select(q.y, gp.y, up)) / vec2(0.14, 1.0); let id = floor(s.x); let h = hash2(vec2(id, 3.0)); let j = band(s.x, 0.0, 0.035, max(f.x, f.y) / 0.14); let g = vnoise(vec2(s.x * 9.0 + h.x * 40.0, s.y * 1.3 + h.y * 9.0)); let knot = smoothstep(0.80, 0.92, vnoise(vec2(s.x * 1.4 + h.y * 30.0, s.y * 2.2 + h.x * 17.0)));
        c = paint * (0.70 + 0.62 * h.x) * mix(1.0, 0.72 + 0.56 * g, near * 0.8 + 0.2) * (1.0 - 0.45 * knot * near) * (1.0 - 0.72 * j); c = mix(c, vec3(dot(c, vec3(0.33))) * 1.15, 0.22 * h.y); rough = 0.70; dirt *= 0.6; refl = 0.35;
    } else if vin.color.a > 0.05 { // 칠한 쇠: 모서리의 벗겨짐
        let chip = smoothstep(0.70, 0.76, fbm(q * 9.0 + 3.0)) * near; c = mix(c, vec3(0.16, 0.085, 0.045), chip * 0.5); rough += chip * 0.3; }
    // 스캔한 겉결: 돌, 콘크리트와 플라스틱, 칠한 쇠. 물때와 긁힘은 옆면을 타고 흐른다
    if near > 0.01 && !land { let iron = vin.color.a > 0.05; let ml = select(select(26, 25, iron), 9, k >= 1 && k <= 3); let sc = scan(ml, q + paint.rg * 17.0, select(select(1.7, 1.1, iron), 0.8, ml == 9)); let bare = select(select(near, near * 0.35, k == 4 || k == 5 || k == 6 || k == 8), 0.0, k == 12 || k == 13);
        c *= mix(vec3(1.0), sc.c, bare * select(0.55, 0.30, ml == 9)); rough = clamp(rough + (sc.r - 0.55) * 0.5 * bare, 0.08, 1.0); let t3 = select(vec3(T.x, 0.0, T.y), vec3(1.0, 0.0, 0.0), up); let b3 = select(vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, 1.0), up); n = normalize(n + (t3 * sc.n.x - b3 * sc.n.y) * bare * select(0.60, 0.40, iron));
        let gr = grime(select(vec2(q.x / 1.9, -q.y / 2.3), q / 2.6, up)); dirt += (0.22 * gr.g * select(1.0, 0.3, up) + 0.16 * gr.b) * near * select(1.0, 0.0, k == 12); }
    c = mix(c, vec3(0.055, 0.048, 0.040), clamp(dirt + 0.30 * (1.0 - occ) * smoothstep(0.3, 0.6, grit), 0.0, 0.75) * (1.0 - select(0.0, 1.0, land)));
    var s = surf(c, rough, n); s.metal = metal; s.occ = occ; s.refl = refl;
    s.glow = c * street_glow(w, 2.0) * 0.8 * occ;
    if k == 12 { s.glow += c * vec3(1.0, 1.04, 0.86) * (w.amb * 0.45 + w.sun * vec3(1.0, 0.96, 0.88) * 0.020) * (1.0 - w.night); }
    if k == 11 { let hall = mix(vec3(0.42, 0.37, 0.30), vec3(0.60, 0.56, 0.48), smoothstep(0.35, 0.75, vnoise(vec2(q.x * 1.6, q.y * 0.5) + 3.0))) * (0.55 + 0.45 * smoothstep(0.0, 1.0, fract(q.y * 0.42))); s.glow = hall * (vec3(1.0, 0.86, 0.66) * 13.0 * w.night * step(0.22, hash1(floor(q.xx / 6.0))) + 0.16 * dot(w.amb, vec3(0.33)) * (1.0 - w.night)); }
    // 동상: 밤에는 발치의 투광등이 아래에서 비춘다
    if k == 10 { s.glow += c * vec3(1.0, 0.80, 0.56) * w.lamps * 30.0 * mix(0.45, 1.1, step(0.05, vin.color.a)) * (0.18 + 0.82 * clamp(0.60 - 0.70 * n.y, 0.0, 1.0)); }
    // 경관 조명을 받는 랜드마크와 다리
    if land { s.glow = (vin.color.rgb + 0.05) * mix(vec3(1.0, 0.72, 0.42), vec3(0.72, 0.88, 1.0), vin.uv.x - 1000.0) * vin.uv.y * w.lamps; }
    return shade(vin, front, weather(s, w, gp, N.y, -1.0, N));
}
