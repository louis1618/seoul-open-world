import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::pbr_prepass_functions::calculate_motion_vector;
import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var par: texture_2d<f32>;
fn leaf_alpha(vin: VertexOutput) -> f32 {
    let time = textureLoad(par, vec2<i32>(0, 0), 0).x; let origin = textureLoad(par, vec2<i32>(1, 0), 0).xy; let wind = textureLoad(par, vec2<i32>(2, 0), 0).z;
    return textureSample(base_color_texture, base_color_sampler, leaf_uv(vin.uv, vin.world_position.xz + origin, time, wind)).a;
}
@if(PREPASS_FRAGMENT)
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    var out: FragmentOutput;
    let a = leaf_alpha(vin); if leaf_gone(a, vin.uv, vin.world_position.xyz, view.world_position, vin.position.xy, fract(vin.color.r * 4.0) > 0.40, f32(get_tag(vin.instance_index) >> 16u)) { discard; }
    @if(NORMAL_PREPASS) { out.normal = vec4(normalize(normalize(vin.world_normal) * vec3(1.0, 0.8, 1.0) + vec3(0.0, 0.35, 0.0)) * 0.5 + 0.5, 1.0); }
    @if(MOTION_VECTOR_PREPASS) { out.motion_vector = calculate_motion_vector(vin.world_position, vin.previous_world_position); }
    return out;
}
@else
@fragment
fn fragment(vin: VertexOutput) { if leaf_alpha(vin) < 0.42 { discard; } }
