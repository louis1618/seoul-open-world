@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let c = vin.color; let N = normalize(vin.world_normal); var s = surf(vec3(0.03), 0.4, N);
    let k = i32(round(c.r * 4.0));
    if k == 0 { s.base = vec3(0.8); s.glow = SODIUM * 9000.0 * w.lamps; }
    else {
        let t = fract(w.signal + c.g * 0.99609 + 0.5 * round(c.b)) * 64.0; let on = select(select(3, 2, t < 29.5 && t >= 26.0), select(1, 3, t < 26.0), t < 26.0 || t >= 29.5);
        let col = select(select(vec3(0.05, 1.0, 0.45), vec3(1.0, 0.55, 0.02), k == 2), vec3(1.0, 0.05, 0.03), k == 1);
        s.base = col * 0.05; s.glow = col * select(0.0, mix(26000.0, 1500.0, w.night), on == k);
    }
    return shade(vin, front, s);
}
