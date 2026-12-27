import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_functions, view_transformations::position_world_to_clip};
// 전선: 카메라를 마주 보는 띠. 굵기가 한 화소보다 가늘어지면 화소 폭을 지키고 그만큼 옅게 한다.
@vertex
fn vertex(vin: Vertex) -> VertexOutput {
    var o: VertexOutput; let v = decompress_vertex(vin, vin.instance_index); let m = mesh_functions::get_world_from_local(vin.instance_index);
    let c = mesh_functions::mesh_position_local_to_world(m, vec4(v.position, 1.0)).xyz; let to = view.world_position - c; let d = max(length(to), 0.01); let L = to / d;
    let t = normalize(mesh_functions::mesh_normal_local_to_world(v.normal, vin.instance_index)); let s = normalize(cross(t, L) + vec3(1e-5));
    let unit = 2.0 * d / (view.clip_from_view[1][1] * view.viewport.w); let half = max(v.uv.x, unit * 0.62); let a = v.uv.x / half * smoothstep(330.0, 180.0, d);
    let p = c + s * half * v.uv.y; o.world_position = vec4(p, 1.0); o.position = position_world_to_clip(p); o.world_normal = normalize(L + vec3(0.0, 0.35, 0.0)); o.uv = vec2(v.uv.y, half / unit); o.color = vec4(v.color.rgb, a);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX) { o.instance_index = vin.instance_index; }
    return o;
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); var s = surf(vin.color.rgb, 0.7, normalize(vin.world_normal)); s.refl = 0.3; s.glow = vin.color.rgb * street_glow(w, 7.0) * 0.6;
    var o = shade(vin, front, s); let edge = clamp((1.0 - abs(vin.uv.x)) * vin.uv.y + 0.35, 0.0, 1.0); o.color = vec4(o.color.rgb, vin.color.a * edge * 0.95); return o;
}
