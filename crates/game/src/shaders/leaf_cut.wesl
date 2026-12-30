// 잎 그림을 자르는 규칙. 색 단계와 깊이 단계가 똑같이 써야 테두리가 남지 않는다
fn leaf_uv(uv: vec2<f32>, gp: vec2<f32>, time: f32, wind: f32) -> vec2<f32> {
    let a = sin(gp.x * 0.9 + time * 1.7) + sin(gp.y * 1.3 - time * 2.3) * 0.7;
    return uv + vec2(a, a * 0.5) * 0.0012 * (0.4 + wind);
}
// 눈앞을 가리는 잎과 옆날만 보이는 잎은 점점이 사라진다
// near: 숲 속 나무를 합친 메시인가. 가까운 것은 정밀한 나무가 대신 선다 (stream.rs grove)
// hide: 이 거리(m)보다 가까우면 지운다. 한 그루씩 세운 나무가 대신 서는 자리다 (lod.rs의 Cards)
fn leaf_gone(alpha: f32, uv: vec2<f32>, wp: vec3<f32>, eye: vec3<f32>, px: vec2<f32>, merged: bool, hide: f32) -> bool {
    let d = wp - eye; let l = max(length(d), 1e-3); if l < hide { return true; }
    if merged && smoothstep(30.0, 38.0, l) <= fract(52.9829189 * fract(dot(floor(px) + 17.0, vec2(0.06711056, 0.00583715)))) { return true; }
    if uv.x < 0.004 && uv.y < 0.008 { return false; } // 줄기
    let n = cross(dpdx(wp), dpdy(wp));
    let face = abs(dot(n, d)) / max(length(n) * l, 1e-12);
    // 숲 속 나무의 우듬지 판은 위에서 내려다볼 때만 쓴다. 옆에서는 납작한 모자처럼 보인다
    let lid = select(1.0, smoothstep(0.10, 0.36, abs(d.y) / l), merged && abs(n.y) > 0.62 * length(n));
    let keep = smoothstep(1.2, 2.4, l) * smoothstep(0.09, 0.17, face) * lid;
    let h = fract(52.9829189 * fract(dot(floor(px), vec2(0.06711056, 0.00583715))));
    return alpha < 0.42 || h > keep;
}
