import bevy_pbr::render::mesh_functions::get_tag;
// 유리 너머의 진짜 방 (tools/21_shops.py). uv_b.x = 갈래 x 8 + 전등이 비추는 몫, uv_b.y = 창으로 드는 하늘빛, 색.a = 그림 번호. 꼬리표: 씨앗 | 칸 << 8 | 업종 << 16
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let tag = get_tag(vin.instance_index); let seed = f32(tag & 255u) / 255.0; let trade = i32((tag >> 16u) & 15u); let t = till(w, seed, f32((tag >> 8u) & 255u), trade, 0.95);
    let kind = i32(floor(vin.uv_b.x / 8.0 + 0.001)); let e = max(vin.uv_b.x - f32(kind) * 8.0, 0.0); let win = vin.uv_b.y; let N = normalize(vin.world_normal); let V = normalize(view.world_position - vin.world_position.xyz);
    var c = textureSample(gcol, gsam, vin.uv, i32(round(vin.color.a * 255.0))).rgb * vin.color.rgb;
    if kind == 4 { let p = t.r.x * 9.0; let hue = select(select(select(select(select(vec3(1.0), vec3(1.04, 0.97, 0.86), p > 3.0), vec3(0.80, 0.90, 0.84), p > 5.0), vec3(0.80, 0.86, 0.95), p > 6.0), vec3(1.05, 0.84, 0.74), p > 7.0), vec3(0.62, 0.64, 0.66), p > 8.0); c *= hue; }
    var a = 1.0; @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { a = textureLoad(screen_space_ambient_occlusion_texture, vec2<i32>(vin.position.xy - view.viewport.xy), 0).r; }
    let on = t.on * w.night; let amb = dot(w.amb, vec3(0.33)); let day = 1.55 * amb * (1.0 - w.night) * select(1.0, 0.35, trade == 12); let lamp = t.tone * t.lum * 0.92 * on + mix(vec3(1.0), t.tone, 0.35) * day * 0.75;
    let sky = w.amb * (1.0 - w.night) * 0.75 + SODIUM * w.lamps * 1.6; let light = (lamp * e + sky * win) * mix(1.0, a, 0.6);
    var col = c * light;
    if kind == 1 { col = c * (t.tone * t.lum * 2.4 * on + vec3(1.0, 0.98, 0.95) * amb * 3.2 * (1.0 - w.night) * select(1.0, 0.0, trade == 12)) + c * light * 0.2; }
    if kind == 2 || kind == 3 { // 윤 나는 바닥과 병, 쇠: 천장 불빛과 창밖이 비친다
        let R = reflect(-V, N); let nv = clamp(dot(N, V), 0.0, 1.0); let f = 0.04 + 0.96 * pow(1.0 - nv, 5.0); let env = lamp * (0.25 + 0.75 * smoothstep(-0.1, 0.8, R.y)) * min(e + 0.25, 1.0) + sky * win * 0.8;
        if kind == 2 { col += f * env * 0.7; } else { col = c * env * (0.45 + 0.9 * smoothstep(-0.6, 1.0, R.y) + 0.4 * band(R.x * 3.0 + R.z * 2.0, 0.2, 0.5, 0.15)) + col * 0.3; } }
    var q = pbr_input_from_standard_material(vin, front); var o: FragmentOutput; o.color = main_pass_post_lighting_processing(q, vec4(col * view.exposure, 1.0)); return o;
}
