import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_functions, view_transformations::position_world_to_clip};
// 화면을 마주 보는 빛 점. 네 꼭짓점이 모두 등불 자리에 있고, 여기서 크기를 준다. 멀어도 화소 하나 아래로 작아지지 않는다.
// 색 a = (종류+0.5)/16, 법선 = 비추는 쪽 (위를 보면 사방)
//  0 가로등 1 활주로 2 진입등 3 항공 장애등 4 섬광등 5 항법등 6 차례로 달리는 섬광 7 유도로 8 착륙등
@vertex
fn vertex(vin: Vertex) -> VertexOutput {
    var o: VertexOutput; let v = decompress_vertex(vin, vin.instance_index); let w = world(); let k = i32(floor(v.color.a * 16.0));
    let c = mesh_functions::mesh_position_local_to_world(mesh_functions::get_world_from_local(vin.instance_index), vec4(v.position, 1.0)).xyz;
    if k == 9 || k == 10 { // 달리는 차의 불빛이 길에 드리운 자국: 앞은 희게 길고, 뒤는 붉게 짧다
        o.world_position = vec4(c, 1.0); o.position = position_world_to_clip(c); o.world_normal = vec3(0.0, 1.0, 0.0); o.uv = v.uv; let d0 = length(view.world_position - c);
        o.color = vec4(v.color.rgb * w.lamps * mix(1.0, 0.55, w.wet) * (1.0 - smoothstep(260.0, 420.0, d0)), select(3.0, 2.0, k == 9));
        @if(VERTEX_OUTPUT_INSTANCE_INDEX) { o.instance_index = vin.instance_index; }
        return o; }
    let to = view.world_position - c; let d = max(length(to), 0.01); let L = to / d; let n = normalize(mesh_functions::mesh_normal_local_to_world(v.normal, vin.instance_index));
    // 빛무리 반지름(m), 가장 작은 화소 반지름, 밝기, 멀 때 남는 밝기, 앞으로 당기는 비율
    var r = 0.9; var px = 1.25; var pow_ = 6.0; var keep = 0.30; var pull = 0.0; var on = w.lamps; var col = v.color.rgb;
    let dim = mix(0.35, 1.0, w.night);
    // 진입등은 낮이면 내려앉을 때만 보인다 (비·먼지에는 멀리서도)
    let haze = max(smoothstep(4200.0, 1400.0, d), 0.6 * step(0.8, w.cloud) * smoothstep(7000.0, 4000.0, d));
    if k == 1 { r = 0.75; px = 1.5; pow_ = 11.0; keep = 0.30; pull = 0.10; on = max(w.night, 0.25 * step(0.4, w.cloud)); }
    else if k == 2 { r = 1.1; px = 1.7; pow_ = 18.0; keep = 0.40; pull = 0.10; on = max(w.night, 0.18 * haze); }
    else if k == 3 { r = 2.4; px = 1.8; pow_ = 9.0; keep = 0.35; pull = 0.01; let p = fract(w.time * 0.55 + v.color.g); col = vec3(1.0, 0.06, 0.03); on = w.night * (0.12 + 0.88 * smoothstep(0.0, 0.18, p) * smoothstep(0.62, 0.42, p)); }
    else if k == 4 { r = 2.6; px = 2.4; pow_ = 30.0; keep = 0.45; let p = fract(w.time * 0.9 + v.color.g); col = vec3(0.9, 0.95, 1.0); on = dim * (step(p, 0.05) + step(abs(p - 0.13), 0.025)); }
    else if k == 5 { r = 0.5; px = 1.5; pow_ = 7.0; keep = 0.35; on = max(w.night, 0.10); }
    else if k == 6 { r = 2.0; px = 2.4; pow_ = 34.0; keep = 0.5; pull = 0.10; col = vec3(0.92, 0.96, 1.0); on = max(w.night, 0.22 * haze) * smoothstep(0.06, 0.0, abs(fract(w.time * 1.1) - v.color.g * 0.62)); }
    else if k == 7 { r = 0.45; px = 1.15; pow_ = 5.0; keep = 0.16; pull = 0.08; on = w.night; }
    else if k == 11 { r = 0.95; px = 1.1; pow_ = 7.0; keep = 0.22; }
    else if k == 12 { r = 0.55; px = 0.9; pow_ = 3.2; keep = 0.20; }
    else if k == 8 { r = 2.6; px = 2.6; pow_ = 40.0; keep = 0.6; on = max(w.night, 0.22); }
    // 내 비행기에 달린 등은 눈앞에서 화면을 덮지 않게
    if k == 3 || k == 4 || k == 8 { let s = mix(0.22, 1.0, smoothstep(14.0, 110.0, d)); r *= s; pow_ *= mix(0.45, 1.0, s); }
    if n.y < 0.9 { on *= smoothstep(0.02, 0.25, dot(n, L)); }
    let unit = 2.0 * d / (view.clip_from_view[1][1] * view.viewport.w); let R = max(r, unit * px); let small = clamp(r * r / (R * R), keep, 1.0);
    // 대기에 묻히는 거리
    let clear = mix(mix(26000.0, 9000.0, max(w.rain, w.snow)), 7000.0, clamp(w.cloud * 0.3, 0.0, 1.0)); let far = exp(-d / clear) * select(1.0, smoothstep(6800.0, 5000.0, d), k == 0);
    let gain = pow_ * on * small * far * smoothstep(0.3, 2.5, d);
    let q = v.uv * 2.0 - 1.0; var p = c + (view.world_from_view[0].xyz * q.x + view.world_from_view[1].xyz * q.y) * R;
    if gain < 0.004 { p = vec3(0.0, -1e5, 0.0); }
    let tug = min(d * pull + R, d * 0.6); p += L * tug * 1.0; let grow = (d - tug) / d; p = select(p, view.world_position - (view.world_position - (c + (view.world_from_view[0].xyz * q.x + view.world_from_view[1].xyz * q.y) * R)) * grow, gain >= 0.004);
    o.world_position = vec4(p, 1.0); o.position = position_world_to_clip(p); o.world_normal = n; o.uv = q; o.color = vec4(col * gain, clamp(r / R, 0.0, 1.0));
    @if(VERTEX_OUTPUT_INSTANCE_INDEX) { o.instance_index = vin.instance_index; }
    return o;
}
@fragment
fn fragment(vin: VertexOutput) -> FragmentOutput {
    if vin.color.a > 1.5 { var o: FragmentOutput; let x = vin.uv.x - 0.5; let y = vin.uv.y; var g = 0.0;
        if vin.color.a < 2.5 { let wide = 0.10 + 0.26 * y; let a = (abs(x) - 0.13 * (1.0 - 0.6 * y)) / wide; g = exp(-a * a * 1.6) * smoothstep(0.0, 0.16, y) * pow(max(1.0 - y, 0.0), 1.7) * smoothstep(0.5, 0.36, abs(x)); }
        else { let q = vec2(x * 2.0, y); g = exp(-dot(q, q) * 3.4) * smoothstep(1.0, 0.7, y) * smoothstep(0.5, 0.36, abs(x)); }
        o.color = vec4(vin.color.rgb * g, 0.0); return o; }
    let r2 = dot(vin.uv, vin.uv); let edge = max(1.0 - r2, 0.0);
    // 가까우면 작고 센 알맹이와 옅은 빛무리, 멀면 고른 점
    let near = exp(-r2 * 70.0) * 1.6 + 0.10 * edge * edge * exp(-r2 * 5.0); let g = mix(exp(-r2 * 3.0) * edge, near, smoothstep(0.35, 1.0, vin.color.a));
    var o: FragmentOutput; o.color = vec4(vin.color.rgb * g, 0.0); return o;
}
