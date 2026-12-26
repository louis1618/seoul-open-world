// 하늘을 덮은 구름층: 눈에서 뻗은 선이 구름 높이와 만나는 곳의 밀도를 구한다
fn dens(p: vec2<f32>, cover: f32) -> f32 {
    let q = p / 2600.0; let warp = vec2(vnoise(q * 1.7 + 3.0), vnoise(q * 1.7 + 41.0)) - 0.5;
    let n = fbm(q + warp * 0.55); let big = vnoise(q * 0.31 + 7.0);
    let d = n * 0.72 + big * 0.28 - (1.0 - cover) * 0.74;
    return max(d, 0.0) * 3.4;
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let eye = view.world_position; let V = normalize(vin.world_position.xyz - eye);
    var o: FragmentOutput; let H = mix(2100.0, 1300.0, w.cloud); let up = H - eye.y;
    let t = up / V.y;
    if t <= 0.0 || t > 90000.0 || abs(V.y) < 0.004 { o.color = vec4(0.0); return o; }
    let p = eye.xz + V.xz * t + w.origin + w.drift.xy; let fade = exp(-t / 21000.0) * smoothstep(0.004, 0.05, abs(V.y));
    let cover = mix(0.44, 1.12, w.cloud) - 0.10 * (1.0 - w.cloud) * vnoise(p / 14000.0);
    let d = dens(p, cover); let det = fbm(p / 420.0) - 0.45; let dd = max(d + det * 0.42 * smoothstep(0.0, 0.5, d), 0.0);
    let a = 1.0 - exp(-dd * mix(2.6, 5.0, w.cloud));
    // 해 쪽으로 몇 걸음 나아가며 그늘을 잰다
    let L = w.drift.zw; var sh = 0.0;
    for (var i = 1; i <= 3; i++) { sh += dens(p + L * f32(i) * 330.0, cover); }
    let self_ = exp(-sh * 0.62) * exp(-dd * select(0.75, 0.15, up < 0.0));
    let cosv = dot(V.xz, normalize(L + vec2(1e-4))) * 0.5 + 0.5; let silver = pow(max(cosv, 0.0), 10.0) * exp(-dd * 1.8);
    let sun = w.sun * 0.30 * (self_ * (0.85 + 0.6 * silver) + 0.05) * (1.0 - 0.80 * w.cloud);
    let amb = w.amb * mix(1.25, mix(1.25, 0.62, clamp(dd * 0.45, 0.0, 1.0)), w.cloud);
    let city = vec3(1.0, 0.62, 0.34) * 0.22 * w.night * (0.4 + w.cloud);
    o.color = vec4((sun + amb + city) * view.exposure, a * fade);
    return o;
}
