@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let gp = vin.world_position.xz + w.origin; let N = normalize(vin.world_normal);
    var s = surf(vin.color.rgb * (0.85 + 0.3 * vnoise(vin.world_position.xz * 3.0 + vin.world_position.y * 2.0)), mix(0.8, 0.42, vin.color.a), N); s.metal = vin.color.a * 0.7;
    s.glow = vin.color.rgb * street_glow(w, 2.0) * 0.8;
    return shade(vin, front, weather(s, w, gp, N.y, -1.0, N));
}
