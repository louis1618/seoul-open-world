import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler};
// 계기판 글자: 일곱 획 숫자
fn seg7(q: vec2<f32>, d: i32) -> f32 {
    if q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0 { return 0.0; }
    var m = array<u32, 12>(0x3fu, 0x06u, 0x5bu, 0x4fu, 0x66u, 0x6du, 0x7du, 0x07u, 0x7fu, 0x6fu, 0x40u, 0x00u); let b = m[clamp(d, 0, 11)];
    let p = vec2(q.x * 0.62 + 0.0, q.y); let t = 0.085; var o = 0.0;
    let hz = step(0.07, q.x) * step(q.x, 0.93);
    if (b & 1u) != 0u { o = max(o, step(p.y, t) * hz); }
    if (b & 64u) != 0u { o = max(o, step(abs(p.y - 0.5), t * 0.5) * hz); }
    if (b & 8u) != 0u { o = max(o, step(1.0 - t, p.y) * hz); }
    let r = step(1.0 - t * 1.6, q.x); let l = step(q.x, t * 1.6); let up = step(p.y, 0.5) * step(0.03, p.y); let dn = step(0.5, p.y) * step(p.y, 0.97);
    if (b & 2u) != 0u { o = max(o, r * up); } if (b & 4u) != 0u { o = max(o, r * dn); }
    if (b & 16u) != 0u { o = max(o, l * dn); } if (b & 32u) != 0u { o = max(o, l * up); }
    return o;
}
// 오른쪽 맞춤 정수. p=왼쪽 위 기준, s=글자 크기
fn digits(p: vec2<f32>, at: vec2<f32>, s: vec2<f32>, val: f32, n: i32) -> f32 {
    let q = (p - at) / s; let adv = 1.28; if q.y < 0.0 || q.y > 1.0 || q.x < 0.0 || q.x > adv * f32(n) { return 0.0; }
    let i = i32(floor(q.x / adv)); let k = n - 1 - i; var v = i32(round(abs(val))); var pw = 1; for (var j = 0; j < k; j++) { pw *= 10; }
    if v < pw && k > 0 { return 0.0; }
    return seg7(vec2(fract(q.x / adv) * adv, q.y), (v / pw) % 10);
}
fn needle(p: vec2<f32>, a: f32, l: f32, w: f32) -> f32 { let d = vec2(sin(a), -cos(a)); let t = dot(p, d); let x = abs(p.x * d.y - p.y * d.x); return step(x, w * (1.0 - 0.6 * t / l)) * step(-0.06, t) * step(t, l); }
fn dial(p: vec2<f32>, a0: f32, a1: f32, n: f32) -> f32 {
    let r = length(p); let a = atan2(p.x, -p.y); let t = (a - a0) / (a1 - a0) * n; if a < a0 - 0.03 || a > a1 + 0.03 { return 0.0; }
    return step(abs(fract(t + 0.5) - 0.5) * (a1 - a0) / n * r, 0.012) * step(0.34, r) * step(r, 0.44);
}
// 번호판 글자: 숫자 셋, 한글 하나, 숫자 넷
fn glyph(u: vec2<f32>, x: f32, wd: f32, cell: vec4<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let q = vec2((u.x - x) / wd, (u.y - 0.14) / 0.72); if q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0 { return 0.0; }
    let k = vec2(cell.z / wd, cell.w / 0.72); return textureSampleGrad(base_color_texture, base_color_sampler, cell.xy + q * cell.zw, dx * k, dy * k).r;
}
fn plate(u: vec2<f32>, id: u32, cab: bool) -> f32 {
    let dx = dpdx(u); let dy = dpdy(u); var o = 0.0; let a = 100u + id % 899u; let b = 1000u + (id >> 7u) % 8999u;
    var da = array<u32, 3>(a / 100u, (a / 10u) % 10u, a % 10u); var db = array<u32, 4>(b / 1000u, (b / 100u) % 10u, (b / 10u) % 10u, b % 10u);
    for (var i = 0; i < 3; i++) { o = max(o, glyph(u, 0.105 + f32(i) * 0.088, 0.088, vec4(f32(da[i]) * 0.0625, 0.0, 0.0625, 0.5), dx, dy)); }
    for (var i = 0; i < 4; i++) { o = max(o, glyph(u, 0.565 + f32(i) * 0.098, 0.098, vec4(f32(db[i]) * 0.0625, 0.0, 0.0625, 0.5), dx, dy)); }
    let h = select(id % 5u, 5u + id % 3u, cab); return max(o, glyph(u, 0.392, 0.135, vec4(f32(h) * 0.125, 0.5, 0.125, 0.5), dx, dy));
}
struct Dash { speed: f32, rpm: f32, gear: f32, head: f32, pitch: f32, bank: f32, alt: f32, vs: f32 };
fn screen(uv: vec2<f32>, w: World) -> vec3<f32> {
    let a = textureLoad(par, vec2<i32>(6, 0), 0); let b = textureLoad(par, vec2<i32>(7, 0), 0);
    let page = i32(floor(uv.x + 0.001)); let p = vec2(clamp(uv.x - f32(page), 0.0, 1.0), uv.y); let ink = vec3(0.86, 0.94, 1.0); let acc = vec3(0.25, 0.75, 1.0);
    if page < 1 { // 자동차 계기판
        let q = (p - vec2(0.5, 0.52)) * vec2(2.9, 1.0); var c = vec3(0.012, 0.016, 0.022);
        c += ink * digits(p, vec2(0.345, 0.27), vec2(0.082, 0.40), a.x, 3);
        c += ink * 0.4 * step(abs(p.y - 0.80), 0.012) * step(abs(p.x - 0.5), 0.16);
        // 회전수 막대
        let t = (p.x - 0.06) / 0.88; let on = step(t, a.y); c += mix(acc, vec3(1.0, 0.16, 0.08), step(0.86, t)) * step(abs(p.y - 0.10), 0.035) * step(0.0, t) * step(t, 1.0) * mix(0.12, 1.0, on) * step(0.12, fract(t * 40.0));
        if a.z < 0.5 { c += vec3(1.0, 0.45, 0.2) * step(abs(p.x - 0.86), 0.035) * step(abs(p.y - 0.52), 0.16); } else { c += acc * digits(p, vec2(0.83, 0.36), vec2(0.055, 0.30), a.z, 1); }
        let h = floor(w.sky); let mn = floor(fract(w.sky) * 60.0); c += ink * 0.7 * (digits(p, vec2(0.06, 0.42), vec2(0.028, 0.18), h, 2) + digits(p, vec2(0.15, 0.42), vec2(0.028, 0.18), floor(mn / 10.0), 1) + digits(p, vec2(0.188, 0.42), vec2(0.028, 0.18), mn % 10.0, 1));
        return c;
    }
    if page < 10 { // 가운데 화면: 방위가 도는 간단한 지도
        let q = (p - vec2(0.5, 0.62)) * vec2(2.0, 1.0); let an = radians(a.w); let r = vec2(q.x * cos(an) - q.y * sin(an), q.x * sin(an) + q.y * cos(an)) * 340.0 + view.world_position.xz + w.origin;
        let g = abs(fract(r / 90.0 + 0.5 * vnoise(floor(r.yx / 90.0))) - 0.5); var c = vec3(0.03, 0.045, 0.06) + vec3(0.12, 0.15, 0.18) * step(min(g.x, g.y), 0.055);
        let tri = step(abs(q.x), (q.y + 0.07) * 0.5) * step(-0.07, q.y) * step(q.y, 0.05); return mix(c, acc, tri);
    }
    if page < 24 { // 비행기 둥근 계기
        let k = (page - 10) / 2; var q = p - 0.5; let r = length(q); if r > 0.47 { return vec3(0.02); } var c = vec3(0.010, 0.011, 0.013); let lit = vec3(0.92, 0.93, 0.88); let kt = a.x * 0.54;
        if k == 0 { c += lit * dial(q, 0.5, 5.6 - 6.2832 + 3.1415, 14.0) * 0.0; let t = clamp(kt / 180.0, 0.0, 1.0) * 5.4; c += lit * step(abs(fract(atan2(q.x, -q.y) / 0.45 + 0.5) - 0.5) * 0.45 * r, 0.010) * step(0.36, r) * step(r, 0.45); c += vec3(0.1, 0.8, 0.2) * step(abs(r - 0.33), 0.012) * step(fract(atan2(q.x, -q.y) / 6.2832 + 1.0) * 6.2832, 4.0) * step(1.5, fract(atan2(q.x, -q.y) / 6.2832 + 1.0) * 6.2832); c = mix(c, vec3(1.0), needle(q, t, 0.38, 0.018)); }
        if k == 1 { let cb = cos(b.y); let sb = sin(b.y); let z = vec2(q.x * cb - q.y * sb, q.x * sb + q.y * cb); let y = z.y + b.x * -0.9; c = select(vec3(0.30, 0.17, 0.07), vec3(0.08, 0.32, 0.72), y < 0.0); c = mix(c, vec3(1.0), step(abs(y), 0.006)); c = mix(c, vec3(0.9), step(abs(fract(y / 0.0785 + 0.5) - 0.5) * 0.0785, 0.003) * step(abs(z.x), 0.09) * step(abs(y), 0.25)); c = mix(c, vec3(1.0, 0.6, 0.0), step(abs(q.y), 0.012) * step(0.06, abs(q.x)) * step(abs(q.x), 0.22) + step(r, 0.014)); }
        if k == 2 { let ft = b.z * 3.28084; c += lit * step(abs(fract(atan2(q.x, -q.y) / 0.62832 + 0.5) - 0.5) * 0.62832 * r, 0.012) * step(0.36, r) * step(r, 0.45); c = mix(c, vec3(1.0), needle(q, ft / 1000.0 * 6.2832, 0.38, 0.016)); c = mix(c, vec3(1.0), needle(q, ft / 10000.0 * 6.2832, 0.24, 0.028)); c += vec3(1.0) * digits(p, vec2(0.40, 0.64), vec2(0.045, 0.08), ft, 4); }
        if k == 3 { let y = q.y * cos(b.y) + q.x * -sin(b.y); let x = q.x * cos(b.y) + q.y * sin(b.y); c = mix(c, vec3(1.0), step(abs(y), 0.014) * step(abs(x), 0.32) + step(length(vec2(x, y)), 0.05)); c += lit * step(abs(q.y + 0.0), 0.012) * step(0.36, abs(q.x)); }
        if k == 4 { let h = radians(a.w); let an = atan2(q.x, -q.y) + h; c += lit * step(abs(fract(an / 0.5236 + 0.5) - 0.5) * 0.5236 * r, 0.010) * step(0.36, r) * step(r, 0.45); c = mix(c, vec3(1.0, 0.25, 0.1), step(abs(fract(an / 6.2832 + 0.5) - 0.5) * 6.2832 * r, 0.03) * step(0.28, r) * step(r, 0.36)); c = mix(c, vec3(1.0, 0.7, 0.1), step(abs(q.x), 0.012) * step(abs(q.y), 0.16) + step(abs(q.y + 0.02), 0.014) * step(abs(q.x), 0.12)); }
        if k == 5 { c += lit * step(abs(fract(atan2(q.x, -q.y) / 0.5236 + 0.5) - 0.5) * 0.5236 * r, 0.010) * step(0.36, r) * step(r, 0.45); c = mix(c, vec3(1.0), needle(q, -1.5708 + clamp(b.w * 196.85 / 2000.0, -1.0, 1.0) * 2.7, 0.38, 0.018)); }
        return c;
    }
    var c = vec3(0.02, 0.05, 0.03); let g = abs(fract((p * 6.0 + (view.world_position.xz + w.origin) / 700.0)) - 0.5); c += vec3(0.05, 0.12, 0.08) * step(0.47, max(g.x, g.y)); c = mix(c, vec3(1.0), step(length(p - 0.5), 0.02)); return c + ink * (digits(p, vec2(0.04, 0.84), vec2(0.05, 0.12), a.w, 3) + digits(p, vec2(0.68, 0.84), vec2(0.05, 0.12), a.x * 0.54, 3));
}
fn unpack565(t: u32) -> vec3<f32> { return vec3(f32((t >> 11u) & 31u) / 31.0, f32((t >> 5u) & 63u) / 63.0, f32(t & 31u) / 31.0); }
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let tag = get_tag(vin.instance_index); let m = i32(round(vin.color.r * 255.0)); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    var N = normalize(vin.world_normal); if !front { N = -N; }
    let V = normalize(view.world_position - wp); let sc = unpack565(tag & 0xffffu); let paint = sc * sc; let second = select(vec3(0.75), vec3(0.03, 0.12, 0.36), ((tag >> 23u) & 1u) != 0u);
    let low = (tag & 0x10000u) != 0u; let brake = (tag & 0x20000u) != 0u; let bl = (tag & 0x40000u) != 0u; let br = (tag & 0x80000u) != 0u; let sign = (tag & 0x200000u) != 0u; let tick = step(0.45, fract(w.time * 1.45));
    var s = surf(vec3(0.02), 0.5, N); let grime = fbm(wp.xy * 1.3 + wp.zz); var coat = 0.0; let lit = dim(6500.0, 190.0, w.night);
    switch m {
        case 0, 16: { s.base = select(paint, second, m == 16); s.rough = 0.42; s.metal = 0.25; coat = 1.0; }
        case 1: { s.base = vec3(0.012); s.rough = 0.16; coat = 0.6; }
        case 2: { s.base = vec3(0.028); s.rough = 0.62; }
        case 3: { s.base = vec3(0.020) * (0.8 + 0.5 * grime); s.rough = 0.92; }
        case 4: { s.base = vec3(0.60, 0.61, 0.63); s.rough = 0.24; s.metal = 0.95; }
        case 5: { s.base = vec3(0.008, 0.011, 0.013); s.rough = 0.05; s.refl = 0.65; s.glow = vec3(0.35, 0.40, 0.5) * 0.2 * w.lamps; }
        case 6: { s.base = vec3(0.036, 0.035, 0.034) * (0.85 + 0.3 * grime); s.rough = 0.72; s.occ = 0.6; }
        case 7: { s.base = vec3(0.34, 0.32, 0.29); s.rough = 0.8; s.occ = 0.6; }
        case 8: { s.base = vec3(0.75, 0.78, 0.80); s.rough = 0.12; s.refl = 0.7; s.glow = vec3(1.0, 0.95, 0.86) * select(dim(2600.0, 60.0, w.night), dim(9000.0, 520.0, w.night), low); }
        case 9: { s.base = vec3(0.32, 0.006, 0.006); s.rough = 0.15; s.glow = vec3(1.0, 0.03, 0.02) * (select(0.0, dim(1100.0, 42.0, w.night), low) + select(0.0, lit * 0.7, brake)); }
        case 10: { s.base = vec3(0.30, 0.006, 0.006); s.rough = 0.15; s.glow = vec3(1.0, 0.03, 0.02) * (select(0.0, dim(600.0, 22.0, w.night), low) + select(0.0, lit * 1.4, brake)); }
        case 11, 12: { s.base = vec3(0.50, 0.17, 0.01); s.rough = 0.15; let on = select(br, bl, m == 11); s.glow = vec3(1.0, 0.36, 0.02) * select(0.0, lit * 1.5 * tick, on); }
        case 13: { // 번호판: 가상 번호. 영업용은 노란 바탕에 아·바·사
            let id = (((tag >> 24u) * 397u + (tag & 0xffffu)) * 2654435761u) >> 8u; let cab = (tag & 0x400000u) != 0u; let u = vin.uv; let ink = plate(u, id, cab);
            let edge = min(min(u.x, 1.0 - u.x) * 4.7, min(u.y, 1.0 - u.y)); s.base = select(vec3(0.72, 0.73, 0.72), vec3(0.78, 0.50, 0.03), cab);
            if !cab { s.base = mix(s.base, vec3(0.02, 0.09, 0.42), step(u.x, 0.075)); }
            s.base = mix(s.base, vec3(0.012), max(ink, 1.0 - smoothstep(0.025, 0.05, edge))); s.rough = 0.45; s.refl = 0.5; s.glow = s.base * select(0.0, 9.0, low) * w.night; }
        case 14: { let c = screen(vin.uv, w); s.base = vec3(0.01); s.rough = 0.12; s.glow = c * dim(5200.0, 16.0, w.night); }
        case 15: { s.base = select(vec3(0.72, 0.60, 0.16), vec3(0.78), false); s.rough = 0.4; s.glow = vec3(1.0, 0.78, 0.30) * select(0.0, dim(900.0, 34.0, w.night), sign || low); if vin.uv.x + vin.uv.y > 0.001 { let c = floor(vin.uv * vec2(56.0, 9.0)); let h = step(0.52, hash1(c + f32(tag >> 24u))) * step(1.0, c.y) * step(c.y, 7.0); s.base = vec3(0.02); s.glow = vec3(1.0, 0.62, 0.10) * h * dim(4200.0, 60.0, w.night); } }
        case 17: { s.base = vec3(0.78, 0.79, 0.80); s.rough = 0.35; coat = 0.6; }
        case 18: { s.base = vec3(0.20, 0.20, 0.21); s.rough = 0.35; s.metal = 0.8; }
        case 20: { s.base = vec3(0.02); s.glow = vec3(0.65, 0.8, 1.0) * dim(500.0, 12.0, w.night); }
        case 22: { let c = abs(fract(vin.uv.x) - 0.5); let o = step(c, 0.20) * step(0.14, vin.uv.y) * step(vin.uv.y, 0.86); s.base = mix(vec3(0.78, 0.79, 0.80), vec3(0.02, 0.03, 0.04), o); s.rough = mix(0.35, 0.08, o); s.glow = vec3(1.0, 0.86, 0.62) * o * 16.0 * w.lamps; }
        case 23: { s.base = vec3(0.45, 0.02, 0.015); s.rough = 0.35; coat = 0.6; }
        case 27: { // 여객기 동체 도색
            let z = (vin.uv.x - 0.5) * 42.0; let y = (vin.uv.y - 0.5) * 8.0; let e = max(fwidth(y), 0.004); let ez = max(fwidth(z), 0.004); let wave = 1.4 * smoothstep(-12.0, 13.0, z) * smoothstep(-12.0, 13.0, z);
            s.base = vec3(0.78, 0.79, 0.80); s.base = mix(s.base, second, 1.0 - smoothstep(-e, e, y + 0.78 - wave)); let tail = z - 9.2 - y * 1.7; s.base = mix(s.base, vec3(0.80), smoothstep(-ez, ez, tail + 0.55)); s.base = mix(s.base, paint, smoothstep(-ez, ez, tail));
            s.rough = 0.35; coat = 0.6; let fr = smoothstep(-17.95, -17.95 + ez, z) * (1.0 - smoothstep(-16.75, -16.75 + ez, z)); let gl = fr * smoothstep(0.22, 0.22 + e, y - (z + 17.95) * 0.10) * (1.0 - smoothstep(0.86, 0.86 + e, y - (z + 17.95) * 0.12)) * smoothstep(0.02, 0.05, abs(fract((z + 17.95) / 0.42) - 0.5) * -1.0 + 0.5);
            s.base = mix(s.base, vec3(0.008, 0.011, 0.013), gl); if gl > 0.5 { s.rough = 0.06; } let door = max(abs(abs(z + 14.6) - 0.42) - 0.0, 0.0); s.base *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.03 + ez, door)) * step(abs(y - 0.05), 0.95); }
        case 25: { // 진입각 지시등: 낮게 보면 빨강, 높게 보면 하양
            let to = view.world_position - wp; let e = degrees(atan2(to.y, max(length(to.xz), 1.0))); let k = f32(tag >> 24u);
            s.base = vec3(0.05); s.glow = mix(vec3(1.0, 0.03, 0.02), vec3(1.0, 0.95, 0.85), smoothstep(-0.05, 0.05, e - (2.5 + k * 0.333))) * dim(60000.0, 900.0, w.night); }
        case 24: { s.base = vec3(0.36, 0.24, 0.13) * (0.8 + 0.4 * grime); s.rough = 0.8; }
        default: {}
    }
    let up = N.y; s.glow += (s.base + 0.004) * street_glow(w, 2.5) * (0.35 + 0.65 * max(up, 0.0)) * select(1.0, 0.25, m == 6 || m == 7);
    if m != 6 && m != 7 && m != 14 && m != 20 { let q = weather(s, w, gp, up, -1.0, N); let keep = s.rough; s = q; if coat > 0.0 || m == 5 { s.rough = mix(min(keep, 0.33), 0.75, w.snow * step(0.7, up)); } }
    var q = pbr_input_from_standard_material(vin, front);
    q.material.base_color = vec4(max(s.base, vec3(0.0)), 1.0); q.material.perceptual_roughness = clamp(s.rough, 0.045, 1.0); q.material.metallic = s.metal; q.material.reflectance = vec3(s.refl); q.material.emissive = vec4(s.glow, 1.0);
    q.material.clearcoat = coat * (1.0 - w.snow * step(0.7, up)); q.material.clearcoat_perceptual_roughness = 0.06; q.N = s.n; q.clearcoat_N = s.n; 
    if ext.x > 0.5 { // 비치는 유리
        let fr = pow(1.0 - abs(dot(N, V)), 4.0); q.material.base_color = vec4(vec3(0.012, 0.018, 0.018), clamp(0.10 + 0.75 * fr, 0.0, 0.92)); q.material.perceptual_roughness = 0.05; q.material.reflectance = vec3(0.6); q.material.clearcoat = 0.0; q.material.emissive = vec4(0.0);
        if w.rain > 0.05 { // 유리에 맺힌 빗방울
            let g = vec2(dot(wp, normalize(cross(N, vec3(0.0, 1.0, 0.01)))), wp.y) * 34.0; let c = floor(g); let h = hash2(c + floor(w.time * 0.7 + hash1(c) * 9.0)); let d = fract(g) - 0.25 - 0.5 * h; let r = 0.10 + 0.13 * h.x; let a = smoothstep(r, r * 0.6, length(d)) * step(h.y, 0.55 * w.rain);
            q.N = normalize(N + vec3(d.x, d.y, 0.0) * a * 2.2); q.material.base_color = mix(q.material.base_color, vec4(0.35, 0.38, 0.40, 0.42), a * 0.8);
        }
    }
    return finish(q, vin, w, s.occ);
}
