// 하늘을 덮은 구름층: 눈에서 뻗은 선이 구름 높이와 만나는 곳의 밀도를 구한다
fn dens(p: vec2<f32>, cover: f32) -> f32 {
    let q = p / 2600.0; let warp = vec2(vnoise(q * 1.7 + 3.0), vnoise(q * 1.7 + 41.0)) - 0.5;
    let n = fbm(q + warp * 0.55); let big = vnoise(q * 0.31 + 7.0);
    let d = n * 0.72 + big * 0.28 - (1.0 - cover) * 0.74;
    return max(d, 0.0) * mix(6.5, 3.4, smoothstep(0.4, 0.9, cover));
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let eye = view.world_position; let V = normalize(vin.world_position.xyz - eye); var o: FragmentOutput;
    if ext.x > 0.5 { // 거울 속 하늘 바탕
        let e = exp(-max(V.y, 0.0) * 5.0); let l = dot(w.amb, vec3(0.33)); let up = dot(w.sun, vec3(0.33)) * 0.03 * (1.0 - w.cloud);
        o.color = vec4(mix(mix(w.amb * vec3(0.55, 0.80, 1.20), vec3(l) * vec3(1.0, 1.02, 1.04) + up, e), night_sky(w, V.y), w.night) * view.exposure * (1.0 - dusk_part(w)) + dusk(w, V) * dusk_part(w), 1.0); return o;
    }
    // 밤하늘에 번지는 도시의 불빛
    let dp = dusk_part(w); let glow = mix(night_sky(w, V.y), dusk(w, V) / view.exposure, dp); let va = max(w.night * 0.96, dp) * smoothstep(-0.10, 0.0, V.y);
    var a = 0.0; var c = vec3(0.0);
    let H = mix(2100.0, 1300.0, w.cloud); let up = H - eye.y; let t = up / V.y;
    if t > 0.0 && t < 90000.0 && abs(V.y) > 0.004 {
        let p = eye.xz + V.xz * t + w.origin + w.drift.xy; let fade = exp(-t / 21000.0) * smoothstep(0.004, 0.05, abs(V.y));
        let cover = mix(-0.07, 1.12, w.cloud) - 0.12 * (1.0 - w.cloud) * vnoise(p / 14000.0);
        let d = dens(p, cover);
        // 가장자리일수록 잘게 뜯긴다
        let q = p + (vec2(vnoise(p / 260.0), vnoise(p / 260.0 + 19.0)) - 0.5) * 260.0;
        let det = fbm(q / 620.0) * 0.62 + fbm(q / 150.0) * 0.38; let dd = max(d - max(0.78 - det, 0.0) * 2.6 * exp(-d * 0.9) * (1.0 - 0.75 * w.cloud), 0.0) * (0.55 + 0.9 * det);
        a = (1.0 - exp(-dd * mix(2.2, 5.0, w.cloud))) * fade;
        // 해 쪽으로 몇 걸음 나아가며 그늘을 잰다
        let L = w.drift.zw; var sh = 0.0;
        for (var i = 1; i <= 3; i++) { sh += dens(p + L * f32(i) * 300.0, cover); }
        let self_ = exp(-sh * 0.34) * exp(-dd * select(0.62, 0.12, up < 0.0));
        let cosv = dot(V.xz, normalize(L + vec2(1e-4))) * 0.5 + 0.5; let silver = pow(max(cosv, 0.0), 10.0) * exp(-dd * 1.6);
        let sun = w.sun * 0.36 * (self_ * (0.85 + 0.6 * silver) + 0.05) * (1.0 - 0.85 * w.cloud);
        let amb = w.amb * mix(1.3, mix(1.25, 0.62, clamp(dd * 0.45, 0.0, 1.0)), w.cloud);
        c = sun + amb + glow * mix(0.7 + 0.8 * det, 0.45 + 0.35 * det, dp) * w.night;
    }
    let oa = 1.0 - (1.0 - a) * (1.0 - va);
    o.color = vec4((c * a + glow * (1.0 - a) * va) / max(oa, 1e-4) * view.exposure, oa);
    return o;
}
