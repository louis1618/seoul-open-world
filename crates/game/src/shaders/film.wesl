@if(NORMAL_PREPASS) import bevy_pbr::render::mesh_view_bindings::normal_prepass_texture;
// 비에 젖은 바닥의 비침: 화면을 덮은 막에서 깊이와 면 방향을 읽어 젖은 자리를 찾고, 간판과 차, 가로수를 거꾸로 비춘다. ext.x: 이보다 가까운 면은 건너뛴다(차 안)
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); var o: FragmentOutput; o.color = vec4(0.0);
    @if(DEPTH_PREPASS) { @if(NORMAL_PREPASS) {
        let at = vec2<i32>(vin.position.xy); let z = textureLoad(depth_prepass_texture, at, 0); let e = textureLoad(normal_prepass_texture, at, 0); let N = normalize(e.xyz * 2.0 - 1.0);
        if z <= 0.0 || e.a < 0.5 || N.y < 0.9 { return o; }
        let q = view.world_from_clip * vec4(((vin.position.xy - view.viewport.xy) / view.viewport.zw * 2.0 - 1.0) * vec2(1.0, -1.0), z, 1.0); let p = q.xyz / q.w; let to = view.world_position - p; let d = length(to); let V = to / d;
        if d < ext.x || d > 320.0 || V.y < 0.004 || p.y < -0.3 { return o; } // 깊이 그림에는 강물 대신 강바닥이 찍힌다: 물 위에 덧그리지 않는다
        let gp = p.xz + w.origin; let was = textureLoad(view_transmission_texture, at, 0).rgb; let lawn = smoothstep(1.06, 1.22, was.g / max(max(was.r, was.b), 1e-5));
        let pool = smoothstep(0.52, 0.66, fbm(gp * 0.21)); let seed = fract(w.time * 61.0) * 37.0; let j = fract(52.9829189 * fract(dot(vin.position.xy + seed, vec2(0.06711056, 0.00583715)))); let h = hash2(vin.position.xy * 0.713 + seed * 3.1);
        // 거친 아스팔트의 물막은 결마다 조금씩 기울어 불빛이 세로로 길게 번진다
        let a = mix(0.085, 0.004, pool); let sl = a * sqrt(h.x / (1.03 - h.x)); var n = vec2(cos(h.y * 6.2832), sin(h.y * 6.2832)) * sl;
        if pool * w.rain > 0.01 && d < 40.0 { let c = floor(gp * 2.2); let f = fract(gp * 2.2) - 0.5; let g = hash2(c); let t = fract(w.time * 1.3 + g.x * 7.0); let l = length(f - (g - 0.5) * 0.5); n += f * sin((l - t * 0.5) * 45.0) * smoothstep(0.10, 0.0, abs(l - t * 0.5)) * (1.0 - t) * 0.5 * pool * w.rain; }
        var R = reflect(-V, normalize(vec3(n.x, 1.0, n.y))); R = normalize(vec3(R.x, max(R.y, 0.015), R.z));
        let got = mirror(p + vec3(0.0, 0.02, 0.0), R, 0.30, j); let F = 0.02 + 0.98 * pow(1.0 - max(V.y, 0.0), 5.0);
        let k = got.a * w.wet * smoothstep(0.90, 0.97, N.y) * mix(0.50, 1.0, pool) * min(F, 0.75) * (1.0 - 0.85 * lawn) * smoothstep(320.0, 200.0, d);
        o.color = vec4(got.rgb * k, k * 0.85);
    } }
    return o;
}
