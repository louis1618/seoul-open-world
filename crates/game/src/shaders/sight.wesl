// 색각 보정: 잃어버리는 색 차이를 남은 축으로 옮긴다.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
struct Sight { kind: vec4<f32> };
@group(0) @binding(2) var<uniform> s: Sight;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureSample(screen, samp, in.uv);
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
