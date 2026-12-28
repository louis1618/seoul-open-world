// 화면의 마지막 손질. 꽉 찬 원색을 실제 사진만큼 누르고, 색각 보정은 잃어버리는 색 차이를 남은 축으로 옮긴다.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
struct Sight { kind: vec4<f32> };
@group(0) @binding(2) var<uniform> s: Sight;

// 사진에는 채도가 끝까지 찬 색이 거의 없다: 한계에 가까운 색만 부드럽게 안쪽으로 당기고 밝기는 지킨다
fn ripe(c: vec3<f32>) -> vec3<f32> {
    let g = pow(max(c, vec3(0.0)), vec3(0.4545)); let mx = max(g.r, max(g.g, g.b)); let mn = min(g.r, min(g.g, g.b)); let s = (mx - mn) / max(mx, 1e-4);
    if s < 0.55 { return c; }
    let t = (s - 0.55) / 0.45; let k = (0.55 + 0.29 * (1.0 - exp(-1.55 * t)) / (1.0 - exp(-1.55))) / s;
    let o = pow(vec3(mx) - (vec3(mx) - g) * k, vec3(2.2)); let y = vec3(0.2126, 0.7152, 0.0722);
    return o * mix(1.0, dot(c, y) / max(dot(o, y), 1e-5), 0.75);
}
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let q0 = textureSample(screen, samp, in.uv); let c = vec4(ripe(q0.rgb), q0.a);
    if s.kind.x < 0.5 { return c; }
    let lms = mat3x3(vec3(17.8824, 3.45565, 0.0299566), vec3(43.5161, 27.1554, 0.184309), vec3(4.11935, 3.86714, 1.46709)) * c.rgb;
    var q = lms;
    if s.kind.x < 1.5 { q.x = 2.02344 * lms.y - 2.52581 * lms.z; }
    else if s.kind.x < 2.5 { q.y = 0.494207 * lms.x + 1.24827 * lms.z; }
    else { q.z = -0.395913 * lms.x + 0.801109 * lms.y; }
    let sim = mat3x3(vec3(0.0809444479, -0.0102485335, -0.000365296938), vec3(-0.130504409, 0.0540193266, -0.00412161469), vec3(0.116721066, -0.113614708, 0.693511405)) * q;
    let e = c.rgb - sim;
    var o = c.rgb;
    if s.kind.x < 2.5 { o += vec3(0.0, 0.7 * e.r + e.g, 0.7 * e.r + e.b); } else { o += vec3(e.r + 0.7 * e.b, e.g + 0.7 * e.b, 0.0); }
    return vec4(clamp(o, vec3(0.0), vec3(1.0)), c.a);
}
