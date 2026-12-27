import bevy_pbr::render::mesh_functions::get_tag;
// 젖은 길에서 바퀴가 올리는 물보라 (lens.rs). uv=(뒷바퀴 축에서 뒤로 잰 거리 m, 높이 몫), 색 r=좌우. 꼬리표: 세기 | 씨앗 << 8
@fragment
fn fragment(vin: VertexOutput) -> FragmentOutput {
    let w = world(); var o: FragmentOutput; let tag = get_tag(vin.instance_index); let force = f32(tag & 255u) / 255.0; let seed = f32((tag >> 8u) & 255u);
    let d = view.world_position - vin.world_position.xyz; let dist = length(d); let N = normalize(vin.world_normal); let face = smoothstep(0.12, 0.65, abs(dot(N, d / dist)));
    let z = vin.uv.x; let h = vin.uv.y; let x = vin.color.r * 2.0 - 1.0; let t = w.time;
    // 뒤로 밀려나며 흩어지는 덩어리
    let q = vec2(z * 1.5 - t * 7.0 + seed, h * 2.6 + x * 1.7 - t * 0.9); let n = vnoise(q) * 0.55 + vnoise(q * 2.3 + 7.0) * 0.30 + vnoise(q * 5.1 + 3.0) * 0.15;
    let track = exp(-pow((abs(x) - 0.55) * 3.2, 2.0)); let body = mix(track, 0.75, smoothstep(0.3, 3.0, z)) * smoothstep(1.15, 0.75, abs(x) * 0.95);
    let low = exp(-h * mix(3.4, 1.9, clamp(z / 5.0, 0.0, 1.0))) * smoothstep(1.0, 0.55, h); let fall = smoothstep(0.0, 0.25, z) * exp(-z * 0.42);
    let a = clamp((n - 0.24) * 2.1, 0.0, 1.0) * low * body * fall * force * face * smoothstep(0.6, 2.5, dist) * 0.62;
    if a < 0.004 { discard; }
    // 흐린 하늘빛에 뒷등의 붉은 기와 가로등이 섞인다
    let tail = vec3(1.0, 0.10, 0.05) * exp(-z * 0.8) * w.lamps * 2.6 * track; let col = (w.amb * 0.55 + w.sun * 0.05) * vec3(0.93, 0.97, 1.0) + SODIUM * w.lamps * 1.5 + tail;
    o.color = vec4(col * view.exposure, a); return o;
}
