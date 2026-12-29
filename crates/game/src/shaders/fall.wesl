// 눈 앞의 빗줄기와 눈송이: 카메라를 감싼 원통에 그린다. uv=(둘레 0~1, 높이 m), 색 r=반지름/16
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); var o: FragmentOutput; let rad = vin.color.r * 16.0; let snow = ext.x > 0.5; if rad < ext.w { discard; }
    let amount = select(w.rain, ext.y, snow);
    let arc = vin.uv.x * rad * 6.2832; let k = select(vec2(0.040 + rad * 0.008, 0.40 + rad * 0.075), vec2(0.13 + rad * 0.035), snow);
    var a = 0.0; let n = select(1, 2, snow);
    for (var i = 0; i < n; i++) {
        let col = floor(arc / k.x + f32(i) * 0.37); let h = hash2(vec2(col, rad * 3.0 + f32(i) * 17.0));
        let sp = select(9.0 + 3.0 * h.x, 1.1 + 0.8 * h.x, snow) + ext.z;
        var y = vin.uv.y + w.time * sp + h.y * 40.0; let row = floor(y / k.y); let r = hash2(vec2(row, col));
        var f = vec2(fract(arc / k.x + f32(i) * 0.37), fract(y / k.y));
        if snow {
            f.x += sin(w.time * 1.6 + r.x * 30.0) * 0.16; let c = vec2(0.3 + 0.4 * r.x, 0.3 + 0.4 * r.y); let sz = (0.0045 + 0.0085 * r.y * r.y + 0.0012 * rad) / k.x;
            a += (1.0 - smoothstep(sz * 0.4, sz, length(f - c))) * step(r.x, 0.75);
        } else {
            let thin = 1.0 - smoothstep(0.0, 0.055, abs(f.x - 0.2 - 0.6 * r.x)); a += thin * smoothstep(0.0, 0.5, f.y) * smoothstep(1.0, 0.75, f.y) * step(r.y, 0.46) * 0.30;
        }
    }
    let edge = smoothstep(1.0, 0.45, abs(vin.uv.y) / (rad * 1.6));
    let c = (w.amb * select(0.95, 1.5, snow) + SODIUM * w.lamps * 3.4) * view.exposure;
    o.color = vec4(c, clamp(a, 0.0, 1.0) * amount * edge * select(mix(0.22, 0.50, smoothstep(1.5, 9.0, rad)), 0.95, snow));
    return o;
}
