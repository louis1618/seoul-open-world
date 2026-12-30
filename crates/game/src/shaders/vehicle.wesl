import bevy_pbr::render::mesh_functions::{get_tag, get_world_from_local};
import bevy_pbr::render::pbr_bindings::{base_color_texture, base_color_sampler, emissive_texture, emissive_sampler, metallic_roughness_texture, metallic_roughness_sampler, occlusion_texture, occlusion_sampler};
// 단추 그림과 계기 눈금을 모은 판(dash.png, 2048칸). q는 판 위의 칸 위치
fn print_(q: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> { return textureSampleGrad(emissive_texture, emissive_sampler, q / 2048.0, dx / 2048.0, dy / 2048.0); }
struct Pen { p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32> };
fn cell(k: Pen, at: vec2<f32>, size: vec2<f32>, src: vec2<f32>, from_: vec2<f32>) -> f32 {
    let q = (k.p - at) / size; if q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0 { return 0.0; }
    let r = from_ / size; return print_(src + q * from_, k.dx * r, k.dy * r).a;
}
// 오른쪽 맞춤 숫자: at은 마지막 글자의 오른쪽 위, w는 글자 폭
fn number(k: Pen, at: vec2<f32>, w: f32, val: f32, n: i32, pad: bool) -> f32 {
    let adv = w * 0.86; let i = i32(floor((at.x - k.p.x) / adv)); if i < 0 || i >= n || k.p.y < at.y || k.p.y > at.y + w * 2.0 { return 0.0; }
    var v = i32(round(abs(val))); for (var j = 0; j < i; j++) { v /= 10; } if v == 0 && i > 0 && !pad { return 0.0; }
    let c = at.x - (f32(i) + 0.5) * adv; return cell(k, vec2(c - w * 0.5, at.y), vec2(w, w * 2.0), vec2(1024.0 + 64.0 * f32(v % 10), 0.0), vec2(64.0, 128.0));
}
fn hand(q: vec2<f32>, a: f32, tail: f32, l: f32, w: f32, e: f32) -> f32 {
    let d = vec2(sin(a), -cos(a)); let t = dot(q, d); let x = abs(q.x * d.y - q.y * d.x); let ww = w * (1.0 - 0.62 * clamp(t / l, 0.0, 1.0));
    return (1.0 - smoothstep(ww - e, ww + e, x)) * smoothstep(-tail - e, -tail + e, t) * (1.0 - smoothstep(l - e, l + e, t));
}
fn turn2(q: vec2<f32>, a: f32) -> vec2<f32> { let c = cos(a); let s = sin(a); return vec2(q.x * c - q.y * s, q.x * s + q.y * c); }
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
// 지도 화면: 가는 쪽이 위로 오게 돌리고 앞을 멀리 눕혀 본다. up은 화면 위쪽 1칸이 덮는 거리(m)
fn chart(p: vec2<f32>, w: World, aspect: f32, at: vec2<f32>, up: f32, tilt: f32, head: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let q = vec2((p.x - at.x) * aspect, at.y - p.y); let d = 1.0 / (1.0 - q.y * tilt); let m = q * d * up; let a = radians(head);
    let g = view.world_position.xz + w.origin + vec2(m.x * cos(a) + m.y * sin(a), m.x * sin(a) - m.y * cos(a)); let uv = (g - ext.yz) / max(ext.w, 1.0); let k = d * d * up / max(ext.w, 1.0);
    var c = vec3(0.010, 0.016, 0.024); if ext.w > 1.0 && uv.x > 0.0 && uv.x < 1.0 && uv.y > 0.0 && uv.y < 1.0 { c = textureSampleGrad(metallic_roughness_texture, metallic_roughness_sampler, uv, vec2(length(dx) * aspect * k, 0.0), vec2(0.0, length(dy) * k)).rgb; }
    return mix(c, vec3(0.010, 0.020, 0.034), smoothstep(0.52, 0.80, q.y) * step(0.01, tilt));
}
fn screen(uv: vec2<f32>, w: World, tag: u32) -> vec3<f32> {
    let a = textureLoad(par, vec2<i32>(6, 0), 0); let b = textureLoad(par, vec2<i32>(7, 0), 0); let f = textureLoad(par, vec2<i32>(8, 0), 0);
    let dx = dpdx(uv); let dy = dpdy(uv); let page = i32(floor(uv.x + 0.001)); let p = vec2(clamp(uv.x - f32(page), 0.0, 1.0), uv.y); let ink = vec3(0.90, 0.95, 1.0); let acc = vec3(0.10, 0.50, 1.0);
    let live = step(0.5, f.w); // 시동이 걸려 있을 때만 화면이 켜진다
    switch page {
        case 0: { // 자동차 계기판
            let z = vec2(1024.0, 384.0); let k = Pen(p * z, dx * z, dy * z); let e = max(length(k.dx), length(k.dy)) * 0.75; var c = print_(k.p, k.dx, k.dy).rgb;
            for (var i = 0; i < 2; i++) { // 회전계와 속도계 바늘
                let o = k.p - vec2(select(200.0, 824.0, i == 1), 176.0); let v = select(a.y * 6.4 / 8.0, a.x / 260.0, i == 1); let an = radians(-135.0 + 270.0 * clamp(v, 0.0, 1.0)); let r = length(o); let t = atan2(o.x, -o.y);
                c += acc * 0.42 * smoothstep(118.0, 150.0, r) * step(r, 152.0) * step(t, an) * step(radians(-135.0), t); // 지나온 만큼 빛나는 자취
                let nd = hand(o, an, 30.0, 138.0, 5.2, e); c = mix(c, vec3(1.0, 0.10, 0.045), nd); c = mix(c, vec3(0.045, 0.050, 0.058), 1.0 - smoothstep(24.0 - e, 24.0 + e, r)); c += vec3(0.16) * (1.0 - smoothstep(1.0, 2.0 + e, abs(r - 24.0)));
            }
            c += ink * number(k, vec2(582.0, 76.0), 56.0, a.x, 3, false); // 가운데 속도
            // 변속 단: 후진이면 R, 아니면 D와 단수
            let gear = select(3.0, 1.0, a.z < 0.5); c += vec3(0.30, 0.34, 0.38) * cell(k, vec2(424.0, 238.0), vec2(136.0, 34.0), vec2(1024.0, 384.0), vec2(256.0, 64.0)); let gx = 424.0 + 136.0 * (gear + 0.5) / 4.4 + 2.0;
            if abs(k.p.x - gx) < 15.0 { c += vec3(0.2, 0.9, 1.0) * cell(k, vec2(424.0, 238.0), vec2(136.0, 34.0), vec2(1024.0, 384.0), vec2(256.0, 64.0)); } if a.z > 0.5 { c += vec3(0.2, 0.9, 1.0) * number(k, vec2(596.0, 238.0), 17.0, a.z, 1, true); }
            // 시계와 바깥 온도
            let mn = floor(fract(w.sky) * 60.0); c += ink * 0.85 * (number(k, vec2(488.0, 22.0), 20.0, floor(w.sky), 2, true) + number(k, vec2(536.0, 22.0), 20.0, mn, 2, true) + cell(k, vec2(485.0, 21.0), vec2(20.0, 40.0), vec2(1664.0, 0.0), vec2(64.0, 128.0)));
            // 연료와 수온 막대
            c = mix(c, vec3(0.75, 0.86, 0.95), step(abs(k.p.y - 363.0), 3.0) * (step(114.0, k.p.x) * step(k.p.x, 198.0) + step(738.0, k.p.x) * step(k.p.x, 738.0 + 172.0 * 0.72)));
            // 등: 방향지시등, 전조등, 자동 정차
            let tick = step(0.45, fract(w.time * 1.45)); let g = vec3(0.08, 1.0, 0.25);
            c += g * tick * (f32((tag >> 18u) & 1u) * cell(k, vec2(352.0, 18.0), vec2(48.0), vec2(1472.0, 448.0), vec2(64.0)) + f32((tag >> 19u) & 1u) * cell(k, vec2(624.0, 18.0), vec2(48.0), vec2(1536.0, 448.0), vec2(64.0)));
            c += g * f32((tag >> 16u) & 1u) * cell(k, vec2(372.0, 300.0), vec2(34.0), vec2(1472.0, 320.0), vec2(64.0)); c += g * cell(k, vec2(622.0, 300.0), vec2(34.0), vec2(1984.0, 320.0), vec2(64.0)) * step(a.x, 0.6);
            return c * live; }
        case 1: { let z = vec2(512.0, 74.0); return print_(vec2(1536.0, 727.0) + p * z, dx * z, dy * z).rgb * live; }
        case 2: { // 가운데 화면: 실제 도로를 그리는 길 안내
            let as_ = 2.56; var c = chart(p, w, as_, vec2(0.655, 0.76), 118.0, 0.74, a.w, dx, dy); let q = vec2((p.x - 0.655) * as_, 0.76 - p.y); let e = length(dy) * 0.8;
            c *= 1.7; let s1 = max(abs(q.x) * 1.25 + q.y * 0.62 - 0.052, -(q.y + 0.048 - abs(q.x) * 0.55)); c = mix(c, vec3(0.95), 1.0 - smoothstep(0.012 - e, 0.012 + e, s1)); c = mix(c, vec3(0.02, 0.30, 1.0), 1.0 - smoothstep(-e, e, s1));
            let o = textureSampleGrad(occlusion_texture, occlusion_sampler, p, dx, dy); return (c * (1.0 - o.a) + o.rgb) * live; }
        case 3: { // 택시 요금
            let z = vec2(512.0, 256.0); let k = Pen(p * z, dx * z, dy * z); var c = print_(vec2(0.0, 640.0) + k.p, k.dx, k.dy).rgb; let red = vec3(1.0, 0.10, 0.04); let v = f.y;
            c += red * number(k, vec2(478.0, 78.0), 50.0, v % 1000.0, 3, true); c += red * number(k, vec2(334.0, 78.0), 50.0, floor(v / 1000.0), 3, false); c += red * cell(k, vec2(320.0, 80.0), vec2(48.0, 96.0), vec2(1984.0, 0.0), vec2(64.0, 128.0)); return c * live; }
        case 4: { let z = vec2(256.0); return print_(vec2(512.0, 640.0) + p * z, dx * z, dy * z).rgb * live; }
        case 5: { // 비행기 지도 화면
            let as_ = 1.6; var c = chart(p, w, as_, vec2(0.66, 0.60), 3600.0, 0.0, a.w, dx, dy) * 1.9; let q = vec2((p.x - 0.66) * as_, 0.60 - p.y); let e = length(dy) * 0.8; let r = length(q);
            c += vec3(0.30) * (1.0 - smoothstep(0.0015, 0.0015 + e, abs(r - 0.40))); let s1 = min(max(abs(q.x) - 0.006, abs(q.y + 0.005) - 0.045), min(max(abs(q.x) - 0.045, abs(q.y - 0.004) - 0.007), max(abs(q.x) - 0.018, abs(q.y + 0.042) - 0.005))); c = mix(c, vec3(1.0), 1.0 - smoothstep(0.0, e * 1.5, s1));
            let o = textureSampleGrad(occlusion_texture, occlusion_sampler, p, dx, dy); return (c * (1.0 - o.a) + o.rgb) * live; }
        case 6: { // 나침반: 방위띠가 옆으로 흐른다
            let q = vec2((p.x - 0.5) * 56.0, (p.y - 0.5) * 30.0); let k = Pen(vec2(q.x * 8.0, q.y * 8.0), dx * 448.0, dy * 240.0); let h = a.w + q.x / 28.0 * 38.0; let e = length(k.dx) * 0.75; let ink2 = vec3(0.92, 0.90, 0.80); var c = vec3(0.010);
            let t5 = abs(h - round(h / 5.0) * 5.0) / 38.0 * 224.0; let ten = i32(round(h / 5.0)) % 2 == 0; c = mix(c, ink2, (1.0 - smoothstep(1.4, 1.4 + e, t5)) * step(24.0, k.p.y) * step(k.p.y, select(44.0, 58.0, ten)));
            let c30 = round(h / 30.0) * 30.0; var n30 = i32(round(c30 / 10.0)) % 36; if n30 < 0 { n30 += 36; } if n30 == 0 { n30 = 36; } let mx = (c30 - a.w) / 38.0 * 224.0; c = mix(c, ink2, number(k, vec2(mx + select(16.0, 30.0, n30 > 9), -52.0), 34.0, f32(n30), 2, false));
            return mix(c, vec3(1.0, 0.45, 0.02), 1.0 - smoothstep(1.6, 1.6 + e, abs(k.p.x))); }
        default: {}
    }
    // 비행기 둥근 계기: 눈금은 그림판에서, 바늘은 여기서
    let g = clamp((page - 10) / 2, 0, 8); let g4 = select(g, 3, g == 8); let q = (p - 0.5) * 512.0; let k = Pen(q, dx * 512.0, dy * 512.0); let e = max(length(k.dx), length(k.dy)) * 0.75; let r = length(q); let white = vec3(0.93, 0.93, 0.88); let kt = a.x * 1.9438;
    let base = vec2(f32(g4 % 4) * 512.0, 1024.0 + f32(g4 / 4) * 512.0) + 256.0; var c = vec3(0.0); if r > 252.0 && g != 7 { return vec3(0.004); }
    if g == 4 { let t = turn2(q, radians(a.w)); c = print_(base + t, turn2(k.dx, radians(a.w)), turn2(k.dy, radians(a.w))).rgb; }
    else if g == 3 { // 자세계: 하늘과 땅
        let t = turn2(q, b.y); let y = t.y + degrees(b.x) * 6.2; c = mix(vec3(0.045, 0.20, 0.52), vec3(0.20, 0.10, 0.035), smoothstep(-e, e, y)); c = mix(c, white, 1.0 - smoothstep(1.6, 1.6 + e, abs(y)));
        let st = round(y / 31.0); let long = select(28.0, 58.0, i32(abs(st)) % 2 == 0); if abs(st) > 0.5 && abs(st) < 6.5 && r < 170.0 { c = mix(c, white, (1.0 - smoothstep(1.2, 1.2 + e, abs(y - st * 31.0))) * step(abs(t.x), long)); }
        let an = atan2(t.x, -t.y); if r > 196.0 { c = vec3(0.012); for (var i = -3; i <= 3; i++) { let v = f32(i) * 0.5236; c = mix(c, white, (1.0 - smoothstep(2.2, 2.2 + e, abs(an - v) * r)) * step(r, 226.0)); } }
        c = mix(c, vec3(1.0, 0.45, 0.02), 1.0 - smoothstep(0.0, e, max(abs(q.x) * 1.0 - (r - 180.0) * 0.0 - (196.0 + q.y) * 0.5 - 0.0, max(-196.0 - q.y, q.y + 172.0))));
        let wing = min(max(abs(abs(q.x) - 88.0) - 42.0, abs(q.y) - 4.5), max(abs(q.x) - 6.0, abs(q.y) - 6.0)); c = mix(c, vec3(1.0, 0.45, 0.02), 1.0 - smoothstep(0.0, e, wing)); }
    else { c = print_(base + q, k.dx, k.dy).rgb; }
    if g == 0 { c = mix(c, white, hand(q, radians(30.0 + clamp((kt - 40.0) / 160.0, -0.12, 1.02) * 300.0), 46.0, 196.0, 7.5, e)); }
    if g == 2 { let ft = b.z * 3.28084; let win = Pen(q - vec2(92.0, -22.0), k.dx, k.dy); c = mix(c, white, hand(q, ft / 10000.0 * 6.28319, 30.0, 118.0, 11.0, e)); c = mix(c, white, hand(q, ft / 1000.0 * 6.28319, 46.0, 200.0, 7.0, e)); }
    if g == 4 { let pl = min(max(abs(q.x) - 5.0, abs(q.y) - 62.0), min(max(abs(q.x) - 58.0, abs(q.y + 8.0) - 8.0), max(abs(q.x) - 24.0, abs(q.y - 50.0) - 6.0))); c = mix(c, vec3(1.0, 0.45, 0.02), 1.0 - smoothstep(0.0, e, pl)); c = mix(c, vec3(1.0, 0.45, 0.02), (1.0 - smoothstep(3.0, 3.0 + e, abs(q.x))) * step(q.y, -222.0)); }
    if g == 5 { c = mix(c, white, hand(q, radians(-90.0 + clamp(b.w * 196.85 / 2000.0, -1.0, 1.0) * 172.0), 46.0, 196.0, 7.5, e)); }
    if g == 6 { c = mix(c, white, hand(q, radians(-130.0 + clamp(a.y * 27.0 / 35.0, 0.0, 1.0) * 260.0), 46.0, 190.0, 7.5, e)); }
    if g == 8 { // 선회계: 날개가 선회율만큼 기울고 구슬은 미끄러진 쪽으로 간다
        let rate = degrees(9.81 * tan(clamp(b.y, -1.2, 1.2)) / max(a.x, 20.0)); let t = turn2(q - vec2(0.0, -20.0), clamp(-rate / 3.0, -2.0, 2.0) * radians(20.0)); let wing = min(max(abs(t.x) - 178.0, abs(t.y) - 5.0 + abs(t.x) * 0.012), min(length(t) - 17.0, max(abs(t.x) - 46.0, abs(t.y + 24.0) - 3.5)));
        c = mix(c, white, 1.0 - smoothstep(0.0, e, wing)); c = mix(c, vec3(0.012), 1.0 - smoothstep(15.0 - e, 15.0 + e, length(q - vec2(clamp(-f.z * 40.0, -86.0, 86.0), 121.0)))); }
    if g == 7 { // 연료 둘, 기름 온도와 압력
        for (var i = 0; i < 4; i++) { let o = q - vec2(select(-128.0, 128.0, i % 2 == 1), select(-128.0, 128.0, i > 1)) - vec2(-8.0, 22.0); let v = select(0.74 - 0.05 * f32(i), 0.35 + 0.22 * a.y, i > 1); c = mix(c, white, hand(o, radians(-55.0 + 110.0 * v), 8.0, 78.0, 4.0, e)); } }
    c = mix(c, vec3(0.03), select(0.0, 1.0 - smoothstep(20.0 - e, 20.0 + e, r), g < 7 && g != 3 && g != 4 && g != 1));
    return c;
}
// 결을 입힌 법선: 좌표가 바뀌는 방향으로 기울인다
fn relief(n: vec3<f32>, wp: vec3<f32>, uv: vec2<f32>, b: vec2<f32>, k: f32) -> vec3<f32> {
    let p1 = dpdx(wp); let p2 = dpdy(wp); let u1 = dpdx(uv); let u2 = dpdy(uv); let a = cross(p2, n); let c = cross(n, p1); let t = a * u1.x + c * u2.x; let s = a * u1.y + c * u2.y;
    let m = 1.0 / sqrt(max(max(dot(t, t), dot(s, s)), 1e-20)); return normalize(n + (t * b.x + s * b.y) * m * k);
}
fn unpack565(t: u32) -> vec3<f32> { return vec3(f32((t >> 11u) & 31u) / 31.0, f32((t >> 5u) & 63u) / 63.0, f32(t & 31u) / 31.0); }
// 유리 너머의 실내: 유리에 적힌 창턱·지붕·앞좌석 자리로 좌석과 운전자, 맞은편 창으로 드는 바깥빛을 그린다
fn round_(p: vec2<f32>, h: vec2<f32>, r: f32) -> f32 { let q = abs(p) - h + r; return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r; }
fn cab_room(uv: vec2<f32>, wp: vec3<f32>, inst: u32, tag: u32, w: World) -> vec3<f32> {
    let hi = floor(uv.x * 0.1 + 0.001); let top = hi * 0.01; let belt = uv.x - hi * 10.0; let zf = uv.y - 10.0; let M = get_world_from_local(inst); let R = mat3x3(normalize(M[0].xyz), normalize(M[1].xyz), normalize(M[2].xyz));
    let p = (wp - M[3].xyz) * R; let d0 = normalize((wp - view.world_position) * R); let d = select(d0, vec3(0.001), abs(d0) < vec3(0.001)); let day = (w.sun * 0.012 + dot(w.amb, vec3(0.34)) * 0.55) * (1.0 - w.night); let sky = day * vec3(0.95, 1.0, 1.05) * 0.62 + vec3(1.0, 0.76, 0.52) * select(0.75, 0.20, (tag & 0x100000u) != 0u) * w.lamps; let dark_ = day * 0.050 + 0.02 * w.lamps;
    let lorry = zf < -1.0; let back = select(1.75, 0.20, lorry); let tx = (sign(d.x) * 0.70 - p.x) / d.x; let ty = (select(belt - 0.20, top, d.y > 0.0) - p.y) / d.y; let tz = (select(zf - 1.35, zf + back, d.z > 0.0) - p.z) / d.z; let t = max(min(select(tx, 99.0, tx < 0.02), min(select(ty, 99.0, ty < 0.02), select(tz, 99.0, tz < 0.02))), 0.02); let q = p + d * t; let e = clamp(length(fwidth(wp)) * 1.5, 0.004, 0.10);
    var c = vec3(dark_); if t == ty && d.y > 0.0 { c = vec3(dark_ * 3.0); }
    if t == tx { let pil = smoothstep(0.045, 0.045 + e, abs(q.z - zf - 0.16)) * smoothstep(-e, e, zf + select(1.45, 0.02, lorry) - q.z) * smoothstep(-e, e, q.z - zf + 0.92 - (top - q.y) * 0.6); c = mix(c, sky, smoothstep(belt - e, belt + e, q.y) * (1.0 - smoothstep(top - 0.05 - e, top - 0.05 + e, q.y)) * pil); }
    if t == tz { c = mix(c, sky * 0.9, smoothstep(belt - e, belt + e, q.y) * (1.0 - smoothstep(top - 0.07 - e, top - 0.07 + e, q.y)) * (1.0 - smoothstep(0.55 - e, 0.55 + e, abs(q.x)))); }
    // 앞좌석과 뒷좌석, 운전자
    for (var i = 0; i < 2; i++) { let far = (i == 0) == (d.z > 0.0); let row = select(0.0, 0.88, far); if row > 0.5 && lorry { continue; }
        let ts = (zf + row - p.z) / d.z; if ts < 0.0 || ts > t { continue; } let s = p + d * ts; let x = abs(s.x) - 0.36; let seat = min(round_(vec2(x, s.y - belt + 0.12), vec2(0.235, 0.25), 0.09), min(round_(vec2(x, s.y - belt - 0.235), vec2(0.13, 0.085), 0.05), max(abs(x) - 0.05, abs(s.y - belt - 0.13) - 0.04)));
        c = mix(c, vec3(1.0, 0.98, 0.95) * day * 0.040 + 0.03 * w.lamps, 1.0 - smoothstep(-e, e, seat)); }
    if (tag & 0x100000u) == 0u { let ts = (zf - 0.16 - p.z) / d.z; if ts > 0.0 && ts < t { let s = p + d * ts - vec3(-0.36, belt, 0.0); let own = fract(f32(tag >> 24u) * 0.377); let hd = length(vec2(s.x, (s.y - 0.245) * 0.84)) - 0.092; let bd = round_(vec2(s.x, s.y + 0.20 + abs(s.x) * 0.35), vec2(0.235, 0.32), 0.12); let skin = step(s.y, 0.275) * step(d.z, 0.0) + step(s.y, 0.30) * step(0.0, d.z);
        let cloth = pick(vec3(0.05, 0.055, 0.07), vec3(0.34, 0.33, 0.31), vec3(0.10, 0.13, 0.20), vec3(0.17, 0.13, 0.10), own); c = mix(c, cloth * day * 0.55 + cloth * 0.4 * w.lamps, (1.0 - smoothstep(-e, e, bd)) * step(0.0, d.z)); c = mix(c, mix(vec3(0.020, 0.017, 0.015), vec3(0.36, 0.235, 0.175), skin * step(0.0, d.z)) * (day * 0.55 + 0.4 * w.lamps), 1.0 - smoothstep(-e, e, hd)); } }
    return c * vec3(0.80, 0.88, 0.86);
}
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let tag = get_tag(vin.instance_index); let m = i32(round(vin.color.r * 255.0)); let wp = vin.world_position.xyz; let gp = wp.xz + w.origin;
    var N = normalize(vin.world_normal); if !front { N = -N; }
    let V = normalize(view.world_position - wp); let sc = unpack565(tag & 0xffffu); let paint = faded(sc * sc * mix(1.0, 0.64, smoothstep(0.35, 0.80, min(sc.r * sc.r, sc.b * sc.b))), select(0.80, 0.66, sc.g > max(sc.r, sc.b))); let second = select(vec3(0.75), vec3(0.03, 0.12, 0.36), ((tag >> 23u) & 1u) != 0u);
    let low = (tag & 0x10000u) != 0u; let brake = (tag & 0x20000u) != 0u; let bl = (tag & 0x40000u) != 0u; let br = (tag & 0x80000u) != 0u; let sign = (tag & 0x200000u) != 0u; let tick = step(0.45, fract(w.time * 1.45));
    var s = surf(vec3(0.02), 0.5, N); let inside = vin.color.b > 0.5; let shut = vin.color.g; let uvd = fwidth(vin.uv); let grain = fwidth(vin.uv.x) + fwidth(vin.uv.y); let grime = fbm(wp.xy * 1.3 + wp.zz); var coat = 0.0; var crough = 0.06; var alpha = 1.0; let lit = dim(6500.0, 190.0, w.night);
    switch m {
        case 0, 16: { s.base = select(paint, second, m == 16); s.rough = 0.42; s.metal = 0.25; coat = 1.0; }
        case 1: { s.base = vec3(0.012); s.rough = 0.16; coat = 0.6; }
        case 2: { s.base = vec3(0.028); s.rough = 0.62; }
        case 3: { s.base = vec3(0.020) * (0.8 + 0.5 * grime); s.rough = 0.92; }
        case 4: { s.base = vec3(0.60, 0.61, 0.63); s.rough = 0.24; s.metal = 0.95; }
        case 5: { s.base = vec3(0.008, 0.011, 0.013); s.rough = 0.05; s.refl = 0.65; s.glow = vec3(0.35, 0.40, 0.5) * 0.2 * w.lamps; if vin.uv.y > 1.0 { s.glow = cab_room(vin.uv, wp, vin.instance_index, tag, w); } }
        case 41: { // 버스 창: 유리 너머로 밝은 천장 등과 손잡이, 앉고 선 승객의 그림자가 비친다. 밤에는 안이 환하다
            let M = get_world_from_local(vin.instance_index); let R = mat3x3(M[0].xyz, M[1].xyz, M[2].xyz); let lp = (wp - M[3].xyz) * R; let ld = normalize((wp - view.world_position) * R); let ax = max(abs(ld.x), 0.12); let flank = abs(lp.x) > 1.15;
            let t = select(1.1 / max(abs(ld.z), 0.2), 1.05 / ax, flank); let q = lp + ld * t; let far_ = smoothstep(0.02, 0.10, length(fwidth(wp))); var c = mix(vec3(0.30, 0.31, 0.32), vec3(0.62, 0.62, 0.60), smoothstep(1.3, 2.5, q.y));
            let row = q.z / 0.82; let id = floor(row) + f32(tag >> 24u); let x = fract(row) - 0.5; let h = hash2(vec2(id, 5.0)); // 의자와 사람: 머리는 둥글고 어깨가 넓다
            let seat = 1.0 - smoothstep(-0.02, 0.02, max(abs(x) - 0.30, q.y - 1.62)); c = mix(c, vec3(0.05, 0.12, 0.30), seat);
            let up = select(1.60, 1.98, h.y > 0.6); let head_ = length(vec2(x * 0.82 - (h.x - 0.5) * 0.10, q.y - up)) - 0.115; let body_ = max(abs(x * 0.82 - (h.x - 0.5) * 0.10) - 0.21 + 0.25 * max(q.y - up + 0.32, 0.0), q.y - up + 0.13); let who = (1.0 - smoothstep(-0.02, 0.02, min(head_, body_))) * step(h.x, 0.62);
            c = mix(c, mix(vec3(0.03, 0.025, 0.022), pick(vec3(0.10, 0.11, 0.14), vec3(0.30, 0.27, 0.22), vec3(0.24, 0.05, 0.05), vec3(0.06, 0.12, 0.20), h.y), step(head_, 0.0) * 0.0 + step(0.0, head_)), who); let bar = band(q.z / 1.1, 0.48, 0.52, 0.03) * step(1.2, q.y); c = mix(c, vec3(0.66, 0.50, 0.06), bar * 0.8);
            let tube_ = smoothstep(2.30, 2.42, q.y); let dim_ = max(seat, who);
            // 낮에는 맞은편 창으로 바깥빛이 들어와 의자와 승객이 그 앞에 검게 선다
            let day_ = (w.sun.g * 0.012 + dot(w.amb, vec3(0.33)) * 0.55) * (1.0 - w.night); let t2 = select(2.3 / max(abs(ld.z), 0.2), 2.25 / ax, flank); let q2 = lp + ld * t2; let ef = max(length(fwidth(wp)) * 2.0, 0.015);
            let pane = smoothstep(1.24 - ef, 1.24 + ef, q2.y) * (1.0 - smoothstep(2.34 - ef, 2.34 + ef, q2.y)) * smoothstep(0.06, 0.06 + ef, abs(fract(q2.z / 1.34) - 0.5) * -1.34 + 0.67) * step(abs(q2.z), 5.0); let through = day_ * (vec3(0.30, 0.335, 0.33) * pane * (1.0 - dim_) + c * 0.10 + tube_ * 0.05);
            c = mix(c, vec3(0.34, 0.34, 0.33), far_ * 0.6);
            s.base = vec3(0.010, 0.013, 0.015); s.rough = 0.05; s.refl = 0.65; s.glow = c * (vec3(1.0, 0.98, 0.92) * (3.4 + 8.0 * tube_) * w.lamps * w.night) + through * select(1.0, 0.6, abs(lp.x) < 1.15); }
        case 6: { s.base = vec3(0.036, 0.035, 0.034) * (0.85 + 0.3 * grime); s.rough = 0.72; s.occ = 0.6; }
        case 7: { s.base = vec3(0.34, 0.32, 0.29); s.rough = 0.8; s.occ = 0.6; }
        case 8: { s.base = vec3(0.75, 0.78, 0.80); s.rough = 0.12; s.refl = 0.7; s.glow = vec3(1.0, 0.95, 0.86) * select(dim(2600.0, 60.0, w.night), dim(9000.0, 520.0, w.night), low) * select(1.0, 0.0, (tag & 0x100000u) != 0u);
            if vin.uv.y > 1.9 { // 전조등 속: 은빛 반사판과 어두운 볼록 렌즈, 위쪽의 가는 낮등
                let asp = max(floor(vin.uv.y * 0.5) * 0.25, 0.25); let q = vec2(vin.uv.x, vin.uv.y - 2.0 * floor(vin.uv.y * 0.5)); let n = clamp(floor(asp / 1.15), 1.0, 4.0); let cw = asp / n; let i = floor(q.x / cw); let o = vec2(q.x - (i + 0.5) * cw, q.y - 0.54); let e = max(length(fwidth(q)), 0.004);
                let rad = length(o); let R = 0.33 * min(cw, 1.0); let bulb = 1.0 - smoothstep(R - e, R + e, rad); let ring = 1.0 - smoothstep(0.03, 0.03 + e, abs(rad - R - 0.03)); let rim = min(min(q.x, asp - q.x), min(q.y, 1.0 - q.y)); let drl = (1.0 - smoothstep(0.05, 0.05 + e, abs(q.y - 0.14))) * smoothstep(0.06, 0.06 + e, rim); let far_ = smoothstep(0.25, 0.8, e);
                let rib = fract(atan2(o.y, o.x) * 2.55); s.base = mix(vec3(0.50, 0.51, 0.53) * mix(0.35 + 0.65 * smoothstep(0.08, 0.5, rib) , 0.8, smoothstep(0.03, 0.12, e)) * mix(0.55, 1.0, smoothstep(R, 0.62, rad)), vec3(0.030, 0.034, 0.040), bulb * (1.0 - far_)); s.base = mix(s.base, vec3(0.66), ring * (1.0 - far_)); s.base *= mix(0.25, 1.0, smoothstep(0.0, 0.05, rim));
                s.metal = 0.75 * (1.0 - bulb); s.rough = mix(0.22, 0.06, bulb); coat = 1.0; crough = 0.03;
                let core = exp(-rad * rad / (R * R * 0.40)); s.glow *= mix(drl * select(1.0, 0.8, low) + select(0.012, 0.05 + 1.5 * core, low) , select(0.10, 0.55, low), far_); } }
        case 9: { s.base = vec3(0.32, 0.006, 0.006); s.rough = 0.15; s.glow = vec3(1.0, 0.03, 0.02) * (select(0.0, dim(1100.0, 42.0, w.night), low) + select(0.0, lit * 0.7, brake)); }
        case 10: { s.base = vec3(0.30, 0.006, 0.006); s.rough = 0.15; s.glow = vec3(1.0, 0.03, 0.02) * (select(0.0, dim(600.0, 22.0, w.night), low) + select(0.0, lit * 1.4, brake)); }
        case 11, 12: { s.base = vec3(0.50, 0.17, 0.01); s.rough = 0.15; let on = select(br, bl, m == 11); s.glow = vec3(1.0, 0.36, 0.02) * select(0.0, lit * 1.5 * tick, on); }
        case 13: { // 번호판: 가상 번호. 영업용은 노란 바탕에 아·바·사
            let id = (((tag >> 24u) * 397u + (tag & 0xffffu)) * 2654435761u) >> 8u; let cab = (tag & 0x400000u) != 0u; let u = vin.uv; let ink = plate(u, id, cab);
            let edge = min(min(u.x, 1.0 - u.x) * 4.7, min(u.y, 1.0 - u.y)); s.base = select(vec3(0.72, 0.73, 0.72), vec3(0.78, 0.50, 0.03), cab);
            if !cab { s.base = mix(s.base, vec3(0.02, 0.09, 0.42), step(u.x, 0.075)); }
            s.base = mix(s.base, vec3(0.012), max(ink, 1.0 - smoothstep(0.025, 0.05, edge))); s.rough = 0.45; s.refl = 0.5; s.glow = s.base * select(0.0, 9.0, low) * w.night; }
        case 14: { let c = screen(vin.uv, w, tag); s.base = vec3(0.006); s.rough = 0.20; s.glow = c * dim(9500.0, 15.0, w.night); }
        case 28, 29, 36, 38: { // 부드러운 대시보드, 검은 가죽, 갈색 가죽, 좌석 가죽
            let t = select(vin.uv * 3.4, vin.uv * 5.0, m == 28); let fade = 1.0 - smoothstep(0.004, 0.02, grain); let b = bump(11, t); let g = tex(11, t); var c = vec3(0.032, 0.032, 0.034); if m == 29 { c = vec3(0.025, 0.024, 0.024); } if m == 36 { c = vec3(0.115, 0.066, 0.040); } if m == 38 { c = vec3(0.150, 0.088, 0.054); }
            s.base = c * mix(1.0, clamp(g.r, 0.5, 1.4), 0.55 * fade); s.rough = select(0.50, 0.66, m == 28) + 0.10 * (b.z - 0.5); s.refl = 0.42; s.n = relief(N, wp, vin.uv, b.xy, 0.55 * fade); }
        case 30: { let b = bump(12, vin.uv * 5.0); let g = tex(12, vin.uv * 5.0); s.base = vec3(0.46, 0.44, 0.41) * mix(1.0, clamp(g.r, 0.6, 1.3), 0.5); s.rough = 0.95; s.refl = 0.2; s.n = relief(N, wp, vin.uv, b.xy, 0.4); }
        case 31: { let b = bump(13, vin.uv * 2.4); let g = tex(13, vin.uv * 2.4); s.base = vec3(0.020, 0.020, 0.022) * clamp(g.r, 0.4, 1.8); s.rough = 1.0; s.refl = 0.1; s.n = relief(N, wp, vin.uv, b.xy, 0.7); }
        case 32: { // 결이 가로로 난 짙은 알루미늄
            let f0 = 1.0 - smoothstep(0.0004, 0.0016, uvd.y); let l = vnoise(vec2(vin.uv.x * 9.0, vin.uv.y * 1500.0)) - 0.5; s.base = vec3(0.150, 0.152, 0.158) * (1.0 + 0.5 * l * f0); s.rough = 0.34 + 0.12 * l * f0; s.metal = 1.0; s.n = normalize(N + vec3(0.0, l * 0.06 * f0, 0.0)); }
        case 33: { s.base = vec3(0.40, 0.405, 0.42); s.rough = 0.30; s.metal = 1.0; }
        case 34: { // 인쇄: 글자 둘레는 비워 밑의 단추가 보이게 하고 밤에는 글자에 불이 든다
            let t = textureSample(emissive_texture, emissive_sampler, vin.uv); alpha = smoothstep(0.08, 0.80, t.a); s.base = t.rgb / max(t.a, 0.25) * 0.80; s.rough = 0.55; let lamp = step(t.a, 0.999) + step(0.45, max(t.r, max(t.g, t.b))); s.glow = t.rgb * t.a * vec3(1.0, 0.93, 0.82) * 3.4 * w.lamps * select(0.0, 1.0, lamp > 0.5); }
        case 35: { let g = fract(vin.uv.x / 0.0062); alpha = select(1.0, 0.0, g < 0.20 && uvd.x < 0.003); s.base = vec3(0.42, 0.33, 0.24) * (0.75 + 0.5 * abs(g - 0.6)); s.rough = 0.8; }
        case 37: { let g = length(fract(vin.uv / 0.0034) - 0.5); let f0 = smoothstep(0.0008, 0.0026, max(uvd.x, uvd.y)); let h = mix(1.0 - smoothstep(0.24, 0.32, g), 0.22, f0); s.base = mix(vec3(0.045, 0.045, 0.047), vec3(0.002), h); s.rough = 0.5; s.metal = 0.5 * (1.0 - h); }
        case 39: { let g = 0.5 + 0.5 * sin((vin.uv.x + vin.uv.y) * 2600.0); s.base = vec3(0.016, 0.016, 0.018) * mix(0.7 + 0.6 * g, 1.0, smoothstep(0.0006, 0.0014, grain)); s.rough = 0.62; }
        case 15: { s.base = select(vec3(0.72, 0.60, 0.16), vec3(0.78), false); s.rough = 0.4; s.glow = vec3(1.0, 0.78, 0.30) * select(0.0, dim(900.0, 34.0, w.night), sign || low); if vin.uv.x + vin.uv.y > 0.001 { let c = floor(vin.uv * vec2(56.0, 9.0)); let h = step(0.52, hash1(c + f32(tag >> 24u))) * step(1.0, c.y) * step(c.y, 7.0); s.base = vec3(0.02); s.glow = vec3(1.0, 0.62, 0.10) * h * dim(4200.0, 60.0, w.night); } }
        case 17: { s.base = vec3(0.60, 0.61, 0.62); s.rough = 0.35; coat = 0.6; }
        case 18: { s.base = vec3(0.20, 0.20, 0.21); s.rough = 0.35; s.metal = 0.8; }
        case 20: { s.base = vec3(0.02); s.glow = vec3(0.65, 0.8, 1.0) * dim(500.0, 12.0, w.night); }
        case 22: { let c = abs(fract(vin.uv.x) - 0.5); let o = step(c, 0.20) * step(0.14, vin.uv.y) * step(vin.uv.y, 0.86); s.base = mix(vec3(0.78, 0.79, 0.80), vec3(0.02, 0.03, 0.04), o); s.rough = mix(0.35, 0.08, o); s.glow = vec3(1.0, 0.86, 0.62) * o * 16.0 * w.lamps; }
        case 23: { s.base = vec3(0.45, 0.02, 0.015); s.rough = 0.35; coat = 0.6; }
        case 27: { // 여객기 동체 도색
            let z = (vin.uv.x - 0.5) * 42.0; let y = (vin.uv.y - 0.5) * 8.0; let e = max(fwidth(y), 0.004); let ez = max(fwidth(z), 0.004); let wave = 1.4 * smoothstep(-12.0, 13.0, z) * smoothstep(-12.0, 13.0, z);
            s.base = vec3(0.78, 0.79, 0.80); s.base = mix(s.base, second, 1.0 - smoothstep(-e, e, y + 0.78 - wave)); let tail = z - 9.2 - y * 1.7; s.base = mix(s.base, vec3(0.80), smoothstep(-ez, ez, tail + 0.55)); s.base = mix(s.base, paint, smoothstep(-ez, ez, tail));
            s.rough = 0.35; coat = 0.6; let fr = smoothstep(-17.95, -17.95 + ez, z) * (1.0 - smoothstep(-16.75, -16.75 + ez, z)); let gl = fr * smoothstep(0.22, 0.22 + e, y - (z + 17.95) * 0.10) * (1.0 - smoothstep(0.86, 0.86 + e, y - (z + 17.95) * 0.12)) * smoothstep(0.02, 0.05, abs(fract((z + 17.95) / 0.42) - 0.5) * -1.0 + 0.5);
            s.base = mix(s.base, vec3(0.008, 0.011, 0.013), gl); if gl > 0.5 { s.rough = 0.06; } let door = max(abs(abs(z + 14.6) - 0.42) - 0.0, 0.0); s.base *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.03 + ez, door)) * step(abs(y - 0.05), 0.95); }
        case 40: { s.base = vec3(0.150, 0.154, 0.160) * (0.9 + 0.12 * vnoise(wp.xy * 900.0)); s.rough = 0.62; s.refl = 0.35; } // 조종석의 회색 도장
        case 25: { // 진입각 지시등: 낮게 보면 빨강, 높게 보면 하양
            let to = view.world_position - wp; let e = degrees(atan2(to.y, max(length(to.xz), 1.0))); let k = f32(tag >> 24u);
            s.base = vec3(0.05); s.glow = mix(vec3(1.0, 0.03, 0.02), vec3(1.0, 0.95, 0.85), smoothstep(-0.05, 0.05, e - (2.5 + k * 0.333))) * dim(60000.0, 900.0, w.night); }
        case 24: { s.base = vec3(0.36, 0.24, 0.13) * (0.8 + 0.4 * grime); s.rough = 0.8; }
        default: {}
    }
    let up = N.y; s.glow += (s.base + 0.004) * street_glow(w, 2.5) * (0.35 + 0.65 * max(up, 0.0)) * select(1.0, 0.25, m == 6 || m == 7) * select(1.0, 0.55, inside) * shut; s.occ = shut;
    if inside { // 창으로 든 빛은 실내에서 여러 번 되비쳐 그늘까지 밝힌다. 밤에는 가로등빛과 은은한 실내등이 든다
        let bright = vin.color.b < 0.9; s.occ = pow(shut, select(0.75, 0.55, bright)); let soft = select(0.16 + 0.84 * shut, (0.34 + 0.66 * shut) * 1.7, bright); let day = w.sun * vec3(1.0, 0.96, 0.90) * 0.030 + w.amb * 0.55;
        s.glow += s.base * (1.0 - 0.5 * s.metal) * soft * (day * (1.0 - w.night) * 1.5 + vec3(1.0, 0.85, 0.66) * 6.0 * w.lamps); }
    // 달린 차의 때: 지붕과 보닛에는 고운 먼지, 옆 아래로는 튄 흙물, 군데군데 닦인 자국. 먼지 앉은 곳은 덜 번쩍인다
    if (coat > 0.0 || m == 5 || m == 4 || m == 2 || m == 41) && !inside && length(wp - view.world_position) < 90.0 {
        let M = get_world_from_local(vin.instance_index); let Rl = mat3x3(normalize(M[0].xyz), normalize(M[1].xyz), normalize(M[2].xyz)); let lp = (wp - M[3].xyz) * Rl; let ln = N * Rl; let own = fract(f32(tag >> 24u) * 0.387 + f32(tag & 0xffu) * 0.113);
        let uvl = select(select(lp.zy, lp.xy, abs(ln.z) > 0.7), lp.xz, abs(ln.y) > 0.6); let gr = textureSampleLevel(gcol, gsam, uvl * vec2(0.42, 0.55) + vec2(own * 7.0, own * 3.0), 16, max(log2(length(wp - view.world_position) * 420.0 / view.viewport.w), 0.0)).rgb; let flat_ = smoothstep(0.35, 0.85, ln.y); let low_ = exp(-max(lp.y - 0.22, 0.0) / 0.26) * (1.0 - flat_);
        let dirty = (0.35 + 0.9 * own) * (1.0 - 0.8 * w.rain); let film_ = clamp(low_ * (0.30 + 0.75 * gr.b + 0.4 * grime) + flat_ * (0.05 + 0.24 * gr.b) + 0.10 * gr.b * gr.g, 0.0, 0.8) * dirty;
        s.base = mix(s.base, vec3(0.19, 0.172, 0.148), film_ * select(0.42, 0.26, m == 5 || m == 41)); s.rough = mix(s.rough, 0.75, film_ * 0.8); crough = clamp(0.045 + 0.05 * gr.b + 0.55 * film_, 0.045, 0.7); coat *= 1.0 - 0.55 * film_; }
    if m != 6 && m != 7 && m != 14 && m != 20 && !inside { let q = weather(s, w, gp, up, -1.0, N); let keep = s.rough; s = q; if coat > 0.0 || m == 5 { s.rough = mix(min(keep, 0.33), 0.75, w.snow * step(0.7, up)); } }
    var q = pbr_input_from_standard_material(vin, front);
    q.material.base_color = vec4(max(s.base, vec3(0.0)), alpha); q.material.perceptual_roughness = clamp(s.rough, 0.045, 1.0); q.material.metallic = s.metal; q.material.reflectance = vec3(s.refl); q.material.emissive = vec4(s.glow, 1.0);
    q.material.clearcoat = coat * (1.0 - w.snow * step(0.7, up)); q.material.clearcoat_perceptual_roughness = crough; q.N = s.n; q.clearcoat_N = s.n; 
    if ext.x > 0.5 { // 비치는 유리
        let fr = pow(1.0 - abs(dot(N, V)), 4.0); q.material.base_color = vec4(vec3(0.012, 0.018, 0.018), clamp(0.10 + 0.75 * fr, 0.0, 0.92)); q.material.perceptual_roughness = 0.05; q.material.reflectance = vec3(0.6); q.material.clearcoat = 0.0; q.material.emissive = vec4(0.0);
        if m == 41 { let r = vin.uv.x; q.material.base_color = vec4(vec3(0.05, 0.05, 0.052), (0.06 + 0.07 * smoothstep(0.95, 0.3, r)) * smoothstep(0.955, 0.93, r)); q.material.reflectance = vec3(0.0); q.material.perceptual_roughness = 0.9; }
        else if w.rain > 0.05 { // 유리에 맺힌 빗방울
            let g = vec2(dot(wp, normalize(cross(N, vec3(0.0, 1.0, 0.01)))), wp.y) * 34.0; let c = floor(g); let h = hash2(c + floor(w.time * 0.7 + hash1(c) * 9.0)); let d = fract(g) - 0.25 - 0.5 * h; let r = 0.10 + 0.13 * h.x; let a = smoothstep(r, r * 0.6, length(d)) * step(h.y, 0.55 * w.rain);
            q.N = normalize(N + vec3(d.x, d.y, 0.0) * a * 2.2); q.material.base_color = mix(q.material.base_color, vec4(0.35, 0.38, 0.40, 0.42), a * 0.8);
        }
    }
    return finish_at(q, vin, w, s.occ, select(1.2, -99.0, inside));
}
