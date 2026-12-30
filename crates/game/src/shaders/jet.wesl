// 반포대교 분수: 노즐에서 뿜은 물줄기. uv.x=폭(-1~1), uv.y=흐른 시간(초)+번호*7, 색 r=무지개 차례
@fragment
fn fragment(vin: VertexOutput) -> FragmentOutput {
    let w = world(); var o: FragmentOutput; let t = vin.uv.y - 7.0 * floor(vin.uv.y / 7.0); let id = floor(vin.uv.y / 7.0);
    // 봄부터 가을까지, 비가 오지 않는 낮 12시와 저녁에 돈다
    if !fountain(w) { discard; }
    let d0 = length(vin.world_position.xyz - view.world_position);
    if vin.color.g > 0.5 { // 물줄기 사이를 채우는 얇은 물막과, 떨어지며 부서지는 물안개
        let tt = vin.uv.y; let g = vin.world_position.xz + w.origin; let s0 = on_banpo(g).x; let hang = smoothstep(1.2, 2.6, tt); let fine = vnoise(vec2(s0 * 1.6, (tt - w.time) * 4.0)) * 0.6 + vnoise(vec2(s0 * 4.1, (tt - w.time) * 9.0)) * 0.4; let puff = fbm(vec2(s0 * 0.20 + w.time * 0.35, vin.world_position.y * 0.32 + w.time * 0.6));
        let a = (0.30 * smoothstep(0.25, 0.8, fine) * smoothstep(0.0, 0.25, tt) * (1.0 - 0.4 * hang) + 0.42 * hang * smoothstep(0.32, 0.72, puff)) * smoothstep(290.0, 262.0, abs(s0)) * (1.0 - smoothstep(2.55, 2.9, tt) * 0.8);
        let day = (w.amb * 0.9 + w.sun * 0.16) * vec3(0.95, 0.98, 1.0) * 0.5; let night = rainbow((s0 + 285.0) / 144.0, w.time) * 7.0 * exp(-tt * 0.35) + vec3(0.5, 0.52, 0.6);
        o.color = vec4(mix(day, night, w.night) * view.exposure, a * exp(-d0 / 6000.0)); return o;
    }
    let x = vin.uv.x; let s = t - w.time * 1.0; let wide = 1.0 + t; let q = vec2((x + 3.0) * wide * 2.2 + id * 3.7, s * 9.0); let n = vnoise(q) * 0.6 + vnoise(q * vec2(2.7, 2.1) + 9.0) * 0.4;
    let core = exp(-x * x * mix(3.0, 1.6, clamp(t / 2.5, 0.0, 1.0))); let brk = smoothstep(mix(0.05, 0.42, clamp(t / 2.5, 0.0, 1.0)), 0.85, n * core + 0.25 * core); let a = brk * mix(0.75, 0.30, clamp(t / 2.4, 0.0, 1.0)) * smoothstep(0.0, 0.06, t);
    let d = length(vin.world_position.xyz - view.world_position); let hue = rainbow(vin.color.r, w.time);
    let day = (w.amb * 0.9 + w.sun * 0.16) * vec3(0.95, 0.98, 1.0); let night = (hue * 26.0 * exp(-t * 0.75) + vec3(1.6, 1.7, 2.0));
    o.color = vec4(mix(day * 0.5, night, w.night) * view.exposure, a * 0.62 * exp(-d / 6000.0)); return o;
}
