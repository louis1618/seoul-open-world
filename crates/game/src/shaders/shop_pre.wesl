import bevy_pbr::render::pbr_prepass_functions::calculate_motion_vector;
import bevy_pbr::prepass::io::{VertexOutput, FragmentOutput};
// 가게 안은 비에 젖지 않는다: 면 방향의 네 번째 칸에 0을 적어 둔다 (film.wesl)
@if(PREPASS_FRAGMENT)
@fragment
fn fragment(vin: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    @if(NORMAL_PREPASS) { out.normal = vec4(normalize(vin.world_normal) * 0.5 + 0.5, 0.0); }
    @if(MOTION_VECTOR_PREPASS) { out.motion_vector = calculate_motion_vector(vin.world_position, vin.previous_world_position); }
    return out;
}
@else
@fragment
fn fragment(vin: VertexOutput) {}
