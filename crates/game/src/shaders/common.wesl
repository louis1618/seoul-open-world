import bevy_pbr::render::mesh_view_bindings::{view_transmission_texture, view_transmission_sampler};
@if(DEPTH_PREPASS) import bevy_pbr::render::mesh_view_bindings::depth_prepass_texture;
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, lights},
    pbr_lighting::F_AB,
    pbr_types::PbrInput,
};
@if(SCREEN_SPACE_AMBIENT_OCCLUSION) import bevy_pbr::render::mesh_view_bindings::screen_space_ambient_occlusion_texture;

// 모든 재질이 함께 쓰는 세상 상태 (엔진에서 매 프레임 채운다)
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var par: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var gcol: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var gsam: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var gnor: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var cover: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<uniform> ext: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var lit: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var beam: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var warm: texture_2d_array<f32>;

// [잡음
// 화질 기법을 하나씩 끄고 켜며 견줄 때 쓰는 스위치 (gfx.rs의 fx). 보통은 모두 켜져 있다
fn fx(i: u32) -> bool { return ((FX >> i) & 1u) != 0u; }
struct World { time: f32, night: f32, wet: f32, snow: f32, origin: vec2<f32>, season: f32, signal: f32, rain: f32, sky: f32, wind: f32, lamps: f32, sun: vec3<f32>, cloud: f32, amb: vec3<f32>, high: f32, drift: vec4<f32>, town: f32, rt: f32, haze: f32, above: f32, deck: vec4<f32>, high_sun: vec3<f32>, dusk: f32, fill: f32 };
fn world() -> World {
    let a = textureLoad(par, vec2<i32>(0, 0), 0);
    let b = textureLoad(par, vec2<i32>(1, 0), 0);
    let c = textureLoad(par, vec2<i32>(2, 0), 0);
    let d = textureLoad(par, vec2<i32>(3, 0), 0);
    let e = textureLoad(par, vec2<i32>(4, 0), 0);
    var w: World;
    w.time = a.x; w.night = a.y; w.wet = a.z; w.snow = a.w;
    w.origin = b.xy; w.season = b.z; w.signal = b.w;
    w.rain = c.x; w.sky = c.y; w.wind = c.z; w.lamps = c.w;
    w.sun = d.xyz; w.cloud = d.w; w.amb = e.xyz; w.high = e.w; w.drift = textureLoad(par, vec2<i32>(5, 0), 0); w.town = textureLoad(par, vec2<i32>(8, 0), 0).x; let f = textureLoad(par, vec2<i32>(9, 0), 0); w.rt = f.x; w.haze = f.y; w.above = f.z; w.fill = f.w; w.deck = textureLoad(par, vec2<i32>(10, 0), 0); w.high_sun = textureLoad(par, vec2<i32>(11, 0), 0).xyz;
    // 해가 막 진 때에는 눈이 덜 열려 있어 등불이 묻힌다. 사진기가 저녁 불빛을 담듯 그동안만 등불을 돋운다
    w.dusk = pow(max(0.12 / max(view.exposure, 1e-6), 1.0), 0.80 * (1.0 - smoothstep(0.86, 1.0, w.night))); w.lamps *= w.dusk;
    return w;
}

// 한낮의 거리에서 문 안을 들여다볼 때: 눈이 어두운 안쪽에도 얼마쯤 맞춰지는 만큼 밝힌다. 0.00567은 실내의 노출
fn peek(exposure: f32) -> f32 { return clamp(pow(0.00567 / max(exposure, 1e-7), 0.55), 1.0, 16.0); }
fn hash1(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn hash2(p: vec2<f32>) -> vec2<f32> {
    var q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}
fn vnoise(p: vec2<f32>) -> f32 {
    if !fx(0u) { return 0.5; }
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash1(i), hash1(i + vec2(1.0, 0.0)), u.x), mix(hash1(i + vec2(0.0, 1.0)), hash1(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn fbm(p: vec2<f32>) -> f32 {
    return vnoise(p) * 0.55 + vnoise(p * 2.13 + 17.0) * 0.28 + vnoise(p * 4.31 + 5.0) * 0.17;
}
// 주기 1의 띠 [a,b]를 화소 폭 w로 평균 낸 값: 멀리서도 창문이 자글거리지 않는다
fn pint(x: f32, a: f32, b: f32) -> f32 { return floor(x) * (b - a) + clamp(fract(x) - a, 0.0, b - a); }
fn band(x: f32, a: f32, b: f32, w: f32) -> f32 {
    let k = clamp(w, 1e-4, 8.0);
    return clamp((pint(x + k * 0.5, a, b) - pint(x - k * 0.5, a, b)) / k, 0.0, 1.0);
}
// 한 번만 있는 띠
fn stripe(x: f32, a: f32, b: f32, w: f32) -> f32 {
    let k = max(w, 1e-4);
    return clamp((min(x + k * 0.5, b) - max(x - k * 0.5, a)) / k, 0.0, 1.0);
}
fn pick(a: vec3<f32>, b: vec3<f32>, c: vec3<f32>, d: vec3<f32>, s: f32) -> vec3<f32> {
    let k = s * 4.0;
    if k < 1.0 { return a; } if k < 2.0 { return b; } if k < 3.0 { return c; }
    return d;
}
// 스스로 빛나는 것의 낮과 밤 밝기: 눈이 적응하는 것처럼 비율로 섞는다 (곧게 섞으면 해질녘에 하얗게 탄다)
fn dim(day: f32, night: f32, n: f32) -> f32 { return day * pow(night / day, n); }
// 잡음]
// 햇볕과 먼지에 바랜 칠: 채도에 위 끝을 둔다. 원색 그대로인 큰 벽은 장난감처럼 보인다
fn faded(c: vec3<f32>, lim: f32) -> vec3<f32> {
    let hi = max(c.r, max(c.g, c.b)); let lo = min(c.r, min(c.g, c.b)); let l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    // 섞은 뒤의 채도가 꼭 lim이 되는 몫. 파랑은 휘도가 낮아 그냥 비율로 섞으면 거의 줄지 않는다
    return mix(vec3(l), c, clamp(lim * l / max(hi - lo - lim * (hi - l), 1e-5), 0.0, 1.0));
}
// 사진 속 서울의 벽과 돌바닥은 거의 무채색이다(빨강/파랑 0.9~1.1): 누런 기운이 도는 색만 k만큼 회색 쪽으로 돌린다
fn pale(c: vec3<f32>, k: f32) -> vec3<f32> {
    let hi = max(c.r, max(c.g, c.b)); let warm = smoothstep(0.0, 0.16, (c.r - c.b) / max(hi, 0.001)); let l = dot(c, vec3(0.2126, 0.7152, 0.0722));
    return mix(c, l * vec3(1.012, 1.0, 0.985), k * warm);
}
fn tex(layer: i32, uv: vec2<f32>) -> vec3<f32> { return textureSample(gcol, gsam, uv, layer).rgb * 4.545; }
fn texg(layer: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> { return textureSampleGrad(gcol, gsam, uv, layer, dx, dy).rgb * 4.545; }
// 바닥(위를 보는 면)의 법선 지도: xy 기울기와 거칠기
fn bump(layer: i32, uv: vec2<f32>) -> vec3<f32> {
    let t = textureSample(gnor, gsam, uv, layer).rgb;
    return vec3((t.xy * 2.0 - 1.0) * select(0.0, 1.0, fx(1u)), t.b);
}
fn bumpg(layer: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let t = textureSampleGrad(gnor, gsam, uv, layer, dx, dy).rgb;
    return vec3((t.xy * 2.0 - 1.0) * select(0.0, 1.0, fx(1u)), t.b);
}
// 스캔 재질 한 벌: 색(평균 1), 요철 xy, 거칠기(평균 0.55). q는 m로 잰 자리, z는 한 장의 크기(m). 크기와 방향이 다른 두 장을 얼룩으로 섞어 되풀이가 보이지 않는다
struct Scan { c: vec3<f32>, n: vec2<f32>, r: f32 };
fn scan(layer: i32, q: vec2<f32>, z: f32) -> Scan {
    let u = q / z; let v = vec2(u.x * 0.545 - u.y * 0.480, u.x * 0.480 + u.y * 0.545) + 0.37; let m = smoothstep(0.35, 0.65, vnoise(u * 1.7 + 3.0) * 0.7 + vnoise(u * 5.3) * 0.3); let a = bump(layer, u); let b = bump(layer, v); var o: Scan;
    o.c = mix(tex(layer, u), tex(layer, v), m); o.n = mix(a.xy, vec2(b.x * 0.75 - b.y * 0.66, b.x * 0.66 + b.y * 0.75), m); o.r = mix(a.z, b.z, m); return o;
}
fn scang(layer: i32, q: vec2<f32>, z: f32, dx: vec2<f32>, dy: vec2<f32>) -> Scan { // 미분을 밖에서 구해 갈래 안에서도 쓰는 꼴
    let u = q / z; let v = vec2(u.x * 0.545 - u.y * 0.480, u.x * 0.480 + u.y * 0.545) + 0.37; let m = smoothstep(0.35, 0.65, vnoise(u * 1.7 + 3.0) * 0.7 + vnoise(u * 5.3) * 0.3); let x1 = dx / z; let y1 = dy / z; let x2 = x1 * 0.726; let y2 = y1 * 0.726; let a = bumpg(layer, u, x1, y1); let b = bumpg(layer, v, x2, y2); var o: Scan;
    o.c = mix(texg(layer, u, x1, y1), texg(layer, v, x2, y2), m); o.n = mix(a.xy, vec2(b.x * 0.75 - b.y * 0.66, b.x * 0.66 + b.y * 0.75), m); o.r = mix(a.z, b.z, m); return o;
}
// 결이 한 방향인 재질(나뭇결)은 돌리지 않고 자리만 옮긴다
fn grain(layer: i32, q: vec2<f32>, z: f32, seed: f32) -> Scan { let u = q / z + vec2(seed * 7.3, seed * 3.1); let b = bump(layer, u); var o: Scan; o.c = tex(layer, u); o.n = b.xy; o.r = b.z; return o; }
// 성돌 쌓기: 줄마다 높이가, 돌마다 길이와 빛깔이 다르다. q는 m(y는 땅에서 뜬 높이), old 0 새 돌 → 1 묵은 돌, wall 1 벽 0 윗면
struct Course { c: vec3<f32>, n: vec2<f32>, rough: f32, soot: f32, j: f32 };
fn courses(q: vec2<f32>, f: vec2<f32>, paint: vec3<f32>, old: f32, near: f32, wall: f32) -> Course {
    let grit = fbm(q * 0.55 + 7.0);
    let t = q.y / 1.62; let b = floor(t); let y = fract(t) * 1.62; let i = select(select(0.0, 1.0, y > 0.46), 2.0, y > 1.08); let y0 = select(select(0.0, 0.46, i > 0.5), 1.08, i > 1.5); let hh = select(select(0.46, 0.62, i > 0.5), 0.54, i > 1.5); let row = b * 3.0 + i; let rh = hash2(vec2(row, 17.0));
    let u0 = q.x / (0.92 + 0.55 * rh.x) + rh.y * 7.0; let u = u0 + 0.13 * sin(u0 * 2.4 + rh.x * 40.0) + 0.07 * sin(u0 * 5.1 + rh.y * 30.0); let ex = f.x / (0.92 + 0.55 * rh.x); let id = vec2(floor(u), row); let h = hash2(id); let far = smoothstep(0.35, 1.2, ex);
    let m = vec2(fract(u) * (0.92 + 0.55 * rh.x), y - y0); let z = vec2(0.92 + 0.55 * rh.x, hh); let c = z - m; let edge = min(min(m.x, c.x), min(m.y, c.y)) - 0.030 * old * vnoise(q * 5.0 + h * 9.0) * vnoise(q * 17.0); let e = max(f.x, f.y); let j = (1.0 - smoothstep(0.004, 0.010 + e, edge)) / (1.0 + e * 40.0);
    let hw = scan(24, q + h * 13.0, mix(1.9, 1.3, h.x)); let sc = scan(9, q + h * 5.0, 0.9); let gr = grime(vec2(q.x / 4.6, -q.y / 5.7)); let low = (smoothstep(0.075, 0.0, m.x) - smoothstep(0.075, 0.0, c.x)); let lowy = (smoothstep(0.075, 0.0, m.y) - smoothstep(0.075, 0.0, c.y));
    var c0 = paint * mix(mix(0.90, 0.75, old) + mix(0.18, 0.36, old) * h.x, mix(0.99, 0.93, old), far); let warm = mix(vec3(1.0), mix(vec3(0.93, 0.97, 1.02), vec3(1.03, 0.975, 0.91), smoothstep(0.30, 0.75, h.y)), mix(0.30, 1.0, old)); c0 *= mix(warm, vec3(1.03, 0.97, 0.88), far);
    c0 *= mix(vec3(1.0), mix(hw.c, vec3(dot(hw.c, vec3(0.3, 0.55, 0.15))), 0.60 * old), mix(0.55, 0.95, old)) * mix(vec3(1.0), sc.c, 0.45) * (0.84 + 0.30 * grit); let moss = smoothstep(0.50, 0.75, fbm(q * 1.3 + 21.0)) * (j * 0.8 + 0.7 * exp(-max(q.y, 0.0) * 1.1) * wall) * mix(0.35, 1.0, old); c0 = mix(c0, vec3(0.060, 0.070, 0.035), clamp(moss, 0.0, 0.8));
    var o: Course; o.j = j; o.c = c0 * (1.0 - 0.72 * j); o.rough = clamp(0.84 + (hw.r - 0.55) * 0.3, 0.5, 0.95); o.n = hw.n * mix(0.75, 1.25, old) + sc.n * 0.3 - vec2(low, -lowy) * 0.30 * near + (h - 0.5) * 0.06 * vec2(1.0, 1.0) * old;
    o.soot = (0.34 * gr.g * smoothstep(0.30, 0.65, grit) + 0.22 * gr.b + 0.45 * gr.r * smoothstep(4.6, 7.8, q.y)) * mix(0.75, 1.0, old) * wall + 0.30 * exp(-max(q.y, 0.0) * 2.0) * wall; return o;
}
// 스캔한 때를 벽에 바로 쓰는 꼴: v는 위에서 아래로
fn grime(uv: vec2<f32>) -> vec3<f32> { return textureSample(gcol, gsam, uv, 16).rgb; }
fn ground_normal(n: vec3<f32>, b: vec2<f32>, k: f32) -> vec3<f32> {
    return normalize(vec3(n.x + b.x * k, n.y, n.z - b.y * k));
}

// 화강석 판을 엇갈려 깐 보도: 60x30 cm, 판마다 잿빛이 조금씩 다르다
struct Pave { c: vec3<f32>, n: vec2<f32>, rough: f32 };
fn pave(p: vec2<f32>, size: vec2<f32>) -> Pave {
    var o: Pave; let e = min(fwidth(p), vec2(4.0)); let row = floor(p.y / size.y); let q = vec2(p.x / size.x + 0.5 * abs(row - 2.0 * floor(row * 0.5)), p.y / size.y); let id = vec2(floor(q.x), row); let far = smoothstep(0.25, 0.9, max(e.x / size.x, e.y / size.y));
    let h = hash2(id); let tone = mix(0.80 + 0.36 * h.x, 0.98, far) * mix(1.0, 0.76, step(0.90, h.y) * (1.0 - far)); let j = clamp(band(q.x, 0.0, 0.010 / size.x, e.x / size.x) + band(q.y, 0.0, 0.010 / size.y, e.y / size.y), 0.0, 1.0);
    o.c = vec3(0.246, 0.244, 0.238) * tone * mix(vec3(1.0), tex(9, p * 1.7), 0.75 * (1.0 - far)) * (1.0 - 0.62 * j) * (0.80 + 0.36 * fbm(p * 0.33)) * (1.0 - 0.16 * smoothstep(0.55, 0.75, fbm(p * 1.9 + 31.0)));
    // 돌 결의 요철과, 줄눈 쪽으로 깎인 모서리 1 cm
    let m = fract(q) * size; let c = size - m; let near = 1.0 - smoothstep(0.004, 0.014, max(e.x, e.y)); let edge = (smoothstep(vec2(0.022), vec2(0.008), c) - smoothstep(vec2(0.022), vec2(0.008), m)) * near * select(0.0, 0.30, fx(1u));
    o.n = (h - 0.5) * 0.030 * (1.0 - far) + bump(9, p * 1.7).xy * 0.55 * (1.0 - far) + vec2(edge.x, -edge.y); o.rough = 0.72 + 0.12 * h.x; return o;
}
// 공원과 광장의 포장: 자리마다 화강석 판, 세 빛깔을 섞은 작은 블록, 물 빠지는 콘크리트, 붉은 벽돌 블록. 산책로 노면(road.wesl)도 같은 것을 써서 둘레와 이어진다
fn park_slab(gp: vec2<f32>) -> Pave {
    let kind_ = vnoise(gp / 150.0 + 3.0); let civic = 1.0 - smoothstep(190.0, 230.0, length(gp - vec2(4690.0, -4440.0))); let fw = fwidth(gp); let fine = length(fw); var o: Pave;
    if civic > 0.5 || (kind_ > 0.42 && kind_ <= 0.56) { // 서울광장과 큰 광장: 밝은 화강석 판 사이로 짙은 돌띠가 지나간다
        o = pave(gp, vec2(0.9, 0.6)); let q = gp / vec2(9.0, 7.2); let e = fw / vec2(9.0, 7.2); let belt = max(band(q.x, 0.0, 0.05, e.x), band(q.y, 0.0, 0.042, e.y)); o.c *= mix(vec3(1.24, 1.215, 1.165), vec3(0.62, 0.62, 0.64), belt * 0.85);
    } else if kind_ > 0.66 { o = pave(gp, vec2(0.22, 0.11)); o.c *= vec3(0.92, 0.72, 0.61) * 0.84; let q = gp / 5.5; let e = fw / 5.5; o.c = mix(o.c, o.c * vec3(1.16, 1.42, 1.62), max(band(q.x, 0.0, 0.040, e.x), band(q.y, 0.0, 0.040, e.y))); }
    else if kind_ < 0.34 { let pc = tex(5, gp * 0.35); let g1 = vnoise(gp * 55.0) * (1.0 - smoothstep(0.01, 0.05, fine)); let q = gp / vec2(2.4, 1.8); let e = fw / vec2(2.4, 1.8); let seam_ = max(band(q.x, 0.0, 0.0035, e.x), band(q.y, 0.0, 0.0045, e.y)); let far = smoothstep(0.3, 1.0, max(e.x, e.y)); let h = mix(hash1(floor(q)), 0.5, far);
        o.c = vec3(0.222, 0.214, 0.198) * mix(vec3(1.0), pc, 0.45) * (0.90 + 0.20 * g1) * (0.84 + 0.30 * fbm(gp * 0.11)) * (1.0 - 0.55 * seam_) * (0.92 + 0.16 * h); o.n = bump(5, gp * 0.35).xy * 0.5; o.rough = 0.94; }
    else { // 짙은 돌빛, 옅은 돌빛, 모래빛 블록을 섞어 깔았다
        o = pave(gp, vec2(0.30, 0.15)); let row = floor(gp.y / 0.15); let id = vec2(floor(gp.x / 0.30 + 0.5 * abs(row - 2.0 * floor(row * 0.5))), row); let far = smoothstep(0.25, 0.9, max(fw.x / 0.30, fw.y / 0.15)); let h = hash1(id * 1.3 + 41.0); let mixc = select(select(vec3(0.92, 0.915, 0.90), vec3(1.10, 1.02, 0.88), h > 0.52), vec3(0.60, 0.605, 0.62), h > 0.80); o.c *= mix(mixc, vec3(0.92, 0.89, 0.85), far); }
    return o;
}
// 길에 떨어진 잎: 가을에는 은행·느티·단풍이 나무마다 한 빛깔로 모이고, 겨울에는 마른 갈색이 구석에 남는다. rgb=색, a=덮는 정도. fw=화소 하나의 크기(m)
fn litter(p: vec2<f32>, season: f32, fw: f32, thick: f32) -> vec4<f32> {
    let t = smoothstep(1.45, 1.95, season) * (1.0 - 0.70 * smoothstep(2.45, 2.95, season)) * thick; if t <= 0.005 { return vec4(0.0); }
    let den = t * smoothstep(0.36, 0.74, fbm(p * 0.17 + 70.0) * 0.72 + 0.28 * vnoise(p * 1.1 + 4.0)); let hue = vnoise(p * 0.045 + 11.0); let dead = smoothstep(2.3, 2.9, season);
    let a = mix(select(select(vec3(0.225, 0.070, 0.026), vec3(0.260, 0.120, 0.035), hue < 0.60), vec3(0.400, 0.265, 0.042), hue < 0.43), vec3(0.135, 0.085, 0.050), dead); let b = mix(vec3(0.150, 0.082, 0.040), vec3(0.100, 0.070, 0.046), dead);
    let far = smoothstep(0.012, 0.05, fw); var o = vec4(mix(a, b, 0.4) * 0.92, den * 0.42 * far); if far > 0.99 { return o; }
    for (var i = 0; i < 2; i++) {
        let z = 0.135 + 0.055 * f32(i); let c0 = 0.8 + 0.7 * f32(i); let g = vec2(p.x * cos(c0) - p.y * sin(c0), p.x * sin(c0) + p.y * cos(c0)) / z; let id = floor(g) + f32(i) * 57.0; let h = hash2(id); let h2 = hash2(id * 1.7 + 9.0);
        let q = (fract(g) - 0.5 - (h - 0.5) * 0.45) * z; let an = h2.x * 6.2832; let r = vec2(q.x * cos(an) - q.y * sin(an), q.x * sin(an) + q.y * cos(an)) / (mix(0.020, 0.040, h2.y) * vec2(1.25, 0.85 + 0.30 * sin(an * 3.0)));
        let l = length(r) + 0.16 * sin(atan2(r.y, r.x) * 5.0 + h.x * 6.0); let e = fw / 0.03; let k = (1.0 - smoothstep(0.92 - e, 1.0 + e, l)) * step(hash1(id + 3.0), den * 1.15) * (1.0 - far); let c = mix(a, b, step(0.62, h.y) * 0.85) * (0.62 + 0.62 * h.x) * mix(0.80, 1.06, smoothstep(-0.8, 0.8, r.x + r.y)) * mix(1.0, 0.72, 1.0 - smoothstep(0.05, 0.12, abs(r.y)));
        o = vec4(mix(o.rgb, c, k / max(k + o.a, 1e-3)), max(o.a, k));
    }
    return o;
}
// 오래 밟힌 포장: 껌 자국, 물이 흐르다 마른 자리, 기름때, 갈아 끼운 판. 바탕색에 곱한다
fn trodden(p: vec2<f32>, fw: f32) -> f32 {
    let near = 1.0 - smoothstep(0.012, 0.045, fw); let rough_ = vnoise(p * 1.7 + 5.0); var k = 1.0 - 0.17 * smoothstep(0.52, 0.74, vnoise(p * 0.42 + 80.0) * 0.68 + 0.32 * rough_) - 0.13 * smoothstep(0.58, 0.68, vnoise(p * vec2(0.9, 0.16) + 33.0) * 0.75 + 0.25 * rough_);
    if near > 0.0 { let g = p / 0.40; let h = hash2(floor(g)); let r = length((fract(g) - 0.5 - (h - 0.5) * 0.8) * 0.40) / mix(0.009, 0.021, h.y); k *= 1.0 - 0.42 * near * (1.0 - smoothstep(0.7, 1.2, r)) * step(h.x * 1.0, 0.42) * smoothstep(0.35, 0.6, vnoise(p * 0.21)); }
    return k;
}
// 스캔한 때: R 흘러내린 때(v 0이 위) G 가는 물줄기 B 긁힘과 얼룩
fn stains(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> { return textureSampleGrad(gcol, gsam, uv, 16, dx, dy).rgb; }
struct Surf { base: vec3<f32>, rough: f32, metal: f32, refl: f32, glow: vec3<f32>, n: vec3<f32>, occ: f32, h: f32 };
fn surf(base: vec3<f32>, rough: f32, n: vec3<f32>) -> Surf {
    var s: Surf;
    s.base = base; s.rough = rough; s.metal = 0.0; s.refl = 0.5; s.glow = vec3(0.0); s.n = n; s.occ = 1.0; s.h = 1.2;
    return s;
}
// 비에 젖은 정도와 쌓인 눈을 재질에 섞는다. up=위를 보는 정도, puddle=물 고임
fn weather(s0: Surf, w: World, p: vec2<f32>, up: f32, puddle: f32, geo: vec3<f32>) -> Surf {
    var s = s0;
    let wet = w.wet * smoothstep(0.1, 0.6, up);
    let any = max(wet, w.wet * 0.45);
    s.base *= mix(1.0, 0.52, any * (1.0 - s.metal));
    s.rough = mix(s.rough, min(s.rough, mix(0.46, 0.31, wet)), any); // 물막이 덮인 바닥은 벽보다 매끈하다
    let pool = wet * smoothstep(0.52, 0.66, fbm(p * 0.21) + puddle * 0.25);
    s.rough = mix(s.rough, 0.06, pool);
    s.n = normalize(mix(s.n, geo, max(pool * 0.95, wet * 0.72))); // 물막이 잔결을 메운다
    if pool * w.rain > 0.01 {
        // 빗방울 동심원
        let c = floor(p * 2.2); let f = fract(p * 2.2) - 0.5; let h = hash2(c);
        let t = fract(w.time * 1.3 + h.x * 7.0); let d = length(f - (h - 0.5) * 0.5);
        let r = sin((d - t * 0.5) * 45.0) * smoothstep(0.10, 0.0, abs(d - t * 0.5)) * (1.0 - t);
        s.n = normalize(s.n + vec3(f.x, 0.0, f.y) * r * 1.2 * pool * w.rain);
    }
    let sn = w.snow * smoothstep(0.35, 0.75, up + (fbm(p * 0.7) - 0.5) * 0.35) * smoothstep(0.05, 0.5, w.snow * 1.3 + fbm(p * 0.33) - 0.5);
    s.base = mix(s.base, vec3(0.86, 0.89, 0.94), sn);
    s.rough = mix(s.rough, 0.75, sn);
    s.metal *= 1.0 - sn;
    s.glow *= 1.0 - sn * 0.4;
    return s;
}
// 차가 달리고 사람이 밟은 눈: 많이 다닌 자리는 녹아 젖은 바닥이 드러나고, 그 둘레는 잿빛으로 질척인다. bare는 닳은 정도
fn slush(dry: Surf, snowy: Surf, w: World, p: vec2<f32>, bare: f32) -> Surf {
    var o = snowy; if w.snow < 0.02 { return o; } let b = clamp(bare + (fbm(p * 1.9) - 0.5) * 0.75 + (fbm(p * 7.0 + 3.0) - 0.5) * 0.30, 0.0, 1.0); let open = smoothstep(0.50, 0.82, b); let grey = smoothstep(0.12, 0.50, b);
    o.base = mix(mix(o.base, vec3(0.44, 0.44, 0.45) * (0.75 + 0.5 * fbm(p * 5.0)), grey * w.snow), dry.base * 0.46, open * w.snow); o.rough = mix(mix(o.rough, 0.55, grey), 0.24, open); o.glow = mix(o.glow, dry.glow, open); return o;
}
// [하늘
// 도시 불빛이 번진 밤하늘
fn night_sky(w: World, y: f32) -> vec3<f32> {
    return mix(mix(vec3(0.062, 0.074, 0.150), vec3(0.185, 0.172, 0.212), w.cloud), mix(vec3(0.54, 0.44, 0.43), vec3(0.86, 0.67, 0.64), w.cloud), exp(-max(y, 0.0) * 4.6)) * mix(vec3(1.0), vec3(1.10, 1.14, 1.24), w.cloud) * mix(1.0, 0.50, smoothstep(90.0, 320.0, view.world_position.y));
}
// 해가 진 뒤의 하늘: 위는 푸르고 해가 진 쪽 지평선만 붉다. 노출을 곱한 뒤의 밝기로 준다
fn dusk(w: World, d: vec3<f32>) -> vec3<f32> {
    let k = clamp(-w.high / 10.0, 0.0, 1.0); let y = max(d.y, 0.0); let side = dot(normalize(d.xz + vec2(1e-4, 0.0)), normalize(w.drift.zw + vec2(1e-4))) * 0.499 + 0.5;
    let top = mix(vec3(0.115, 0.205, 0.42), vec3(0.020, 0.040, 0.105), smoothstep(0.0, 0.85, k)); let away = mix(vec3(0.33, 0.325, 0.46), vec3(0.070, 0.082, 0.150), smoothstep(0.0, 0.75, k));
    let sunk = mix(vec3(1.05, 0.50, 0.22), vec3(0.24, 0.115, 0.095), smoothstep(0.1, 0.95, k)); let low = mix(away, sunk, pow(side, 2.2));
    let mid = mix(top, away, 0.45 + 0.25 * side); return mix(mix(top, mid, exp(-y * 3.2)), low, exp(-y * mix(8.0, 13.0, k)));
}
fn dusk_part(w: World) -> f32 { return smoothstep(0.5, -3.0, w.high) * smoothstep(-12.5, -7.0, w.high) * (1.0 - 0.85 * w.cloud); }
// 뿌연 공기의 빛깔과 짙기(1/m): 흐린 날, 비, 눈, 미세먼지
fn murk(w: World) -> vec4<f32> {
    let over = smoothstep(0.5, 0.86, w.cloud); let snowy = step(0.55, w.snow) * over; let dust = smoothstep(9.0, 30.0, w.haze) * (1.0 - smoothstep(0.25, 0.6, w.cloud));
    let c = mix(mix(vec3(0.70, 0.718, 0.740), vec3(0.36, 0.385, 0.415), w.rain), vec3(0.66, 0.675, 0.70), snowy) * w.amb * over + w.amb.b * vec3(2.72, 2.60, 2.26) * dust;
    return vec4(c / max(over + dust, 1e-3), over / mix(mix(11500.0, 3800.0, w.rain), 2100.0, snowy) + dust / 1500.0);
}
// 하늘]
// 엔진의 대기 안개는 불투명한 것에만 깔린다. 그 뒤에 그려지는 물은 같은 공기를 여기서 입는다. rgb=더해지는 빛 w=평균 투과
fn veil(w: World, wp: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
    let to = wp - view.world_position; let d = length(to); let a = view.world_position.y; let b = wp.y; let dy = b - a;
    let col = select((exp(-a / vec2(8000.0, 1500.0)) - exp(-b / vec2(8000.0, 1500.0))) * vec2(8000.0, 1500.0) / dy, exp(-a / vec2(8000.0, 1500.0)), abs(dy) < 1.0) * d;
    let shut = 1.0 - 0.88 * smoothstep(0.5, 0.86, w.cloud) * (1.0 - w.above); let br = vec3(5.802e-6, 13.558e-6, 33.1e-6) * shut; let bm = vec3(4.0e-6, 3.95e-6, 3.8e-6) * min(w.haze, 8.0) * shut; let tr = br * col.x; let tm = bm * col.y; let T = exp(-(tr + tm * 1.13));
    let el = radians(w.high); let L = normalize(vec3(w.drift.z * cos(el), sin(el), w.drift.w * cos(el)) + vec3(1e-5, 0.0, 0.0)); let m = dot(to / max(d, 1e-3), L); let g = 0.76;
    let mie = 0.0796 * (1.0 - g * g) / pow(max(1.0 + g * g - 2.0 * g * m, 1e-3), 1.5); let ray = 0.0597 * (1.0 + m * m);
    let src = (w.sun * (tr * ray + tm * mie) + w.amb * 0.85 * (tr + tm)) / max(tr + tm, vec3(1e-6));
    return c * T + src * (1.0 - T) * (1.0 - w.night) * view.exposure;
}
// 흐린 날과 밤에 반사로 보이는 하늘. 지평선 가까이는 건물에 가려 어둡다
fn sky_at(w: World, d: vec3<f32>, r: f32) -> vec3<f32> {
    let day = w.amb * mix(0.26, 0.95, smoothstep(-0.10, 0.50, d.y));
    let c = mix(mix(day, night_sky(w, d.y) * mix(0.35, 1.0, smoothstep(-0.05, 0.12, d.y)), w.night), dusk(w, d) * mix(0.35, 1.0, smoothstep(-0.05, 0.12, d.y)) / view.exposure, dusk_part(w) * w.night);
    // 거리에서는 매끈한 면에 둘레의 건물 줄과 불 켜진 창, 간판이 비친다
    let k = w.town * (1.0 - 0.45 * smoothstep(0.30, 0.80, r)); if k < 0.01 { return c; }
    // 한 바퀴가 꼭 35칸이라 정북에서도 이어진다
    let a = atan2(d.x, d.z) * 5.570423; let id = floor(a); let sharp = 1.0 - smoothstep(0.24, 0.32, r); let h = mix(vec2(0.45), hash2(vec2(id - 35.0 * floor(id / 35.0), 3.0)), sharp); let top = 0.26 + 0.42 * h.x; let soft = 0.02 + r * 0.5;
    // 불빛은 물결에 세로로 길게 번진다
    let u = a * 3.0 + h.y * 5.0; let ui = floor(u); let win = mix(vec2(0.5), hash2(vec2(ui - 105.0 * floor(ui / 105.0), 11.0)), sharp); let beam = smoothstep(0.5, 0.08, abs(fract(u) - 0.5)); let tone = mix(vec3(1.0, 0.86, 0.66), select(vec3(1.0, 0.35, 0.28), vec3(0.45, 0.85, 1.0), win.y > 0.5), step(0.62, fract(win.x * 7.0)) * 0.7);
    let shine = mix(0.16, beam * step(0.42, win.x), sharp) * (exp(-max(d.y, 0.0) * mix(2.6, 8.0, win.y)) * 17.0 + 0.4);
    let wall = w.amb * (0.12 + 0.16 * h.y) * (1.0 - w.night) + vec3(0.16, 0.14, 0.13) * w.night + tone * w.lamps * shine * smoothstep(0.45, 0.1, r);
    return mix(c, wall, smoothstep(top + soft, top - soft, d.y) * k);
}
// 화면에 이미 그려진 풍경을 물에 비춘다: 튕긴 선을 따라 점점 크게 걸으며 깊이 그림과 만나는 자리를 찾는다. w: 찾은 정도
fn mirror(p: vec3<f32>, R: vec3<f32>, ds0: f32, j: f32) -> vec4<f32> {
    @if(DEPTH_PREPASS) {
        var ds = ds0; var t = ds * (0.4 + j); var last = 0.0; var M = 18; @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { M = 30; } let grow = select(1.42, 1.24, M > 20); let near = view.clip_from_view[3][2];
        for (var i = 0; i < M; i++) {
            let c = view.clip_from_world * vec4(p + R * t, 1.0); if c.w < 0.2 { break; } let n = c.xy / c.w; if max(abs(n.x), abs(n.y)) > 1.0 { break; }
            let d = textureLoad(depth_prepass_texture, vec2<i32>((n * vec2(0.5, -0.5) + 0.5) * view.viewport.zw), 0);
            if d > c.z / c.w {
                var a = last; var b = t;
                for (var k = 0; k < 5; k++) { let m = (a + b) * 0.5; let e = view.clip_from_world * vec4(p + R * m, 1.0); let u = e.xy / e.w * vec2(0.5, -0.5) + 0.5; if textureLoad(depth_prepass_texture, vec2<i32>(u * view.viewport.zw), 0) > e.z / e.w { b = m; } else { a = m; } }
                let e = view.clip_from_world * vec4(p + R * b, 1.0); let u = e.xy / e.w * vec2(0.5, -0.5) + 0.5; let z = near / max(textureLoad(depth_prepass_texture, vec2<i32>(u * view.viewport.zw), 0), 1e-7);
                if e.w - z < ds0 * 1.1 + 0.03 * e.w {
                    let side = smoothstep(0.0, 0.10, min(u.x, 1.0 - u.x)) * smoothstep(0.0, 0.06, u.y); let col = textureSampleLevel(view_transmission_texture, view_transmission_sampler, u, 0.0).rgb;
                    return vec4(min(max(col, vec3(0.0)), vec3(12.0)), side);
                }
            }
            last = t; t += ds; ds *= grow;
        }
    }
    return vec4(0.0);
}
// 빛 계산의 마지막 단계. 정점 색은 표식으로 쓰므로 엔진이 그 색으로 구한 차폐를 버리고 다시 구한다
// 낮에 유리와 차체에 비치는 맞은편 거리. h는 땅에서 잰 높이. xyz=밝기 w=하늘을 가린 정도
fn street_mirror(w: World, p: vec3<f32>, h: f32, N: vec3<f32>, R: vec3<f32>, r: f32) -> vec4<f32> {
    let l = max(length(R.xz), 1e-3); let f = R.xz / l; let flat_ = abs(N.y) < 0.3; let n = normalize(N.xz + vec2(1e-5, 0.0)); let gp = p.xz + w.origin;
    // 벽면은 26 m 앞의 나란한 건물 줄을, 둥근 차체는 둘레 16 m의 건물 줄을 비춘다
    let t = select(select(16.0, 32.0, N.y > 0.85), 26.0 / max(dot(f, n), 0.10), flat_); let hit = gp + f * t; let u = select(atan2(f.x, f.y) * 16.774931 + dot(gp, vec2(0.5, 0.5)), dot(hit, vec2(n.y, -n.x)), flat_); let face_ = select(-f, -n, flat_);
    let v = h + R.y / l * t; let dist = length(p - view.world_position); let fine = (1.0 - smoothstep(60.0, 260.0, dist)) * (1.0 - smoothstep(0.10, 0.26, r)); let wetup = N.y > 0.85; let soft = 0.4 + r * 14.0 + dist * 0.006 + select(0.0, 5.0, wetup);
    // 둥근 차체와 젖은 바닥은 한 바퀴가 꼭 다섯 채라 정북에서도 이어진다
    let b = select(u / 21.08, u / 21.0 + 0.35 * sin(u * 0.05), flat_); let ib = floor(b); let id = select(ib - 5.0 * floor(ib / 5.0), ib, flat_); let id1 = select((id + 1.0) - 5.0 * floor((id + 1.0) / 5.0), ib + 1.0, flat_); let row = floor(dot(gp, select(vec2(0.6, 0.8), n, flat_)) / 90.0) + 3.0; var q = hash2(vec2(id, row)); if !flat_ { q = mix(q, hash2(vec2(id1, row)), smoothstep(0.15, 0.85, b - ib)); } let top = 9.0 + 58.0 * q.x * q.x; let k = select(4.0, floor(q.y * 5.0), flat_);
    var c = vec3(0.44, 0.425, 0.395); if k == 1.0 { c = vec3(0.27, 0.165, 0.125); } else if k == 2.0 { c = vec3(0.60, 0.59, 0.56); } else if k == 3.0 { c = vec3(0.12, 0.17, 0.20); } else if k == 4.0 { c = vec3(0.33, 0.33, 0.33); }
    if wetup { c = mix(vec3(dot(c, vec3(0.333))), c, 0.30); } // 젖은 바닥은 색보다 밝기만 비춘다
    let win = band(u / 3.1, 0.2, 0.8, 0.10 + soft / 9.0) * band(v / 3.7, 0.28, 0.82, 0.10 + soft / 9.0); c = mix(c * 0.62, mix(c, vec3(0.045, 0.055, 0.065), win), fine * select(select(0.22, 1.0, flat_), 0.0, wetup)); // 둥근 차체에서는 창 줄이 나뭇결처럼 겹쳐 보이지 않게 옅게
    @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { if fine > 0.02 && !wetup && v < 9.0 { // (그래픽 '낮음'에서는 건너뛴다) 맞은편 1층의 유리와 간판 띠, 가로수, 지나는 차
        let bay = floor(u / 4.2); let hb = hash2(vec2(bay, id + 3.0)); let e = 0.10 + soft * 0.4; let g = 1.0 - smoothstep(3.9 - e, 3.9 + e, v); let pier = band(u / 4.2, 0.0, 0.08, e / 4.2);
        var gc = mix(vec3(0.045, 0.05, 0.055), vec3(0.30, 0.29, 0.27), pier); let sg = smoothstep(3.0 - e, 3.0 + e, v); gc = mix(gc, mix(vec3(0.62), vec3(hb.x, hash2(vec2(bay, 41.0))) * 0.5, step(0.35, hb.y)), sg); c = mix(c, gc, g * fine);
        let tu = u / 7.4; let ti = floor(tu); let th = hash2(vec2(ti, 11.0)); let q2 = vec2((fract(tu) - 0.5) * 7.4 + (th.x - 0.5) * 1.6, v - 5.0 - th.y); let l = length(q2 * vec2(1.0, 0.85)) + (vnoise(vec2(u, v) * 1.7) - 0.5) * 1.5; let leaf = (1.0 - smoothstep(2.0 - e, 2.0 + e, l)) * step(0.25, th.y) * (1.0 - 0.75 * smoothstep(2.4, 2.8, w.season));
        c = mix(c, mix(vec3(0.045, 0.070, 0.026), vec3(0.22, 0.125, 0.030), smoothstep(1.4, 1.9, w.season)) * (0.6 + 0.9 * vnoise(vec2(u, v) * 3.1)), leaf * fine); c = mix(c, vec3(0.06, 0.05, 0.04), step(0.25, th.y) * (1.0 - smoothstep(0.10, 0.10 + e, abs(q2.x))) * step(v, 4.6) * fine);
        let cu = u / 6.4; let ch = hash2(vec2(floor(cu), 29.0)); let cx = abs(fract(cu) - 0.5) * 6.4; let car = (1.0 - smoothstep(2.1, 2.1 + e, cx)) * (1.0 - smoothstep(0.85, 0.85 + e, v)) + (1.0 - smoothstep(1.2, 1.2 + e, cx + max(v - 0.9, 0.0))) * (1.0 - smoothstep(1.4, 1.4 + e, v)); c = mix(c, vec3(0.03 + 0.62 * step(0.45, ch.y) * ch.y), clamp(car, 0.0, 1.0) * step(ch.x, 0.45) * fine);
    } }
    let L = lights.directional_lights[0].direction_to_light; let lit = max(dot(L.xz, face_), 0.0) * smoothstep(top * 0.10, top * 0.45, v + 6.0 * (q.y - 0.5)); let wall = c * (w.sun * lit * 0.318 + w.amb * (0.42 + 0.25 * smoothstep(0.0, top, v)) + w.sun * 0.012);
    let road = vec3(0.080, 0.080, 0.082) * (w.sun * max(L.y, 0.0) * 0.318 * 0.45 + w.amb * 0.6); let low = smoothstep(soft * 0.5, -soft * 0.5, v);
    return vec4(mix(wall, road, low), max(smoothstep(top + soft, top - soft, v), low)) * vec4(vec3(1.0), 1.0);
}
// 간판과 가게 창, 가로등이 이 자리에 뿌리는 빛 (흰 간판의 밝기를 1로 한 조도). w=지도가 있는 곳. p는 원점을 뺀 자리: 지도가 2048 m마다 되풀이되고 원점도 2048 m씩 옮긴다
fn town_light(p: vec2<f32>, N: vec3<f32>, high: f32) -> vec4<f32> {
    let uv = p / 2048.0; let k = 1.5 / 1024.0; let a = textureSampleLevel(lit, gsam, uv, 0.0); if a.w < 0.01 { return vec4(0.0); }
    var e = a.rgb * a.rgb * 4.0; let u = vec3(0.35, 0.5, 0.15); let l = dot(e, u); e = max(mix(vec3(l), e, 1.45), vec3(0.0)); let x = textureSampleLevel(lit, gsam, uv + vec2(k, 0.0), 0.0).rgb; let z = textureSampleLevel(lit, gsam, uv + vec2(0.0, k), 0.0).rgb;
    // 밝아지는 쪽이 빛이 오는 쪽이다
    let g = vec2(dot(x * x, u) * 4.0 - l, dot(z * z, u) * 4.0 - l) / (l + 0.02); let to = g / max(length(g), 0.25); let face = mix(0.80, 0.55 + 0.75 * dot(N.xz, to), 1.0 - 0.75 * abs(N.y)) + 0.95 * max(N.y, 0.0) * dot(N.xz, to); let rise = max(high - 3.0, 0.0);
    return vec4(e * max(face, 0.12) * exp(-rise / 10.0), a.w * (1.0 - smoothstep(380.0, 500.0, length(p - view.world_position.xz))));
}
// 광선으로 구한 반사 (rays.rs). rgb는 밝기에 덮인 정도를 곱한 값, w: 0 없음, 1 하늘만, 2 물건만. 거친 면은 위아래로 길게 번진 빛을 여러 점에서 모은다
fn traced(w: World, at: vec2<f32>, N: vec3<f32>, geo: vec3<f32>, r: f32) -> vec4<f32> {
    if ext.w > 6.5 { return vec4(0.0); }
    if w.rt < 1.0 || abs(w.rt - view.viewport.z) > 0.5 { return vec4(0.0); }
    let full = vec2<f32>(textureDimensions(beam)); let k = min(min(full.x / view.viewport.z, full.y / view.viewport.w), 1.0); let H = view.viewport.w; let dn = (view.view_from_world * vec4(N - geo, 0.0)).xy; let base = at + vec2(dn.x, -dn.y) * H * 0.55;
    let spread = H * r * r * 0.42; let n = select(1, 7, spread > 1.5); let j = fract(52.9829189 * fract(dot(at + fract(w.time * 61.0) * 37.0, vec2(0.06711056, 0.00583715)))); var c = vec4(0.0); var m = 0.0;
    for (var i = 0; i < n; i++) { let t = (f32(i) + j) / f32(n) * 2.0 - 1.0; let q = clamp(base + vec2(t * spread * 0.12 * (j - 0.5), t * spread) * f32(min(n - 1, 1)), vec2(0.5), view.viewport.zw - 1.0); let s = textureLoad(beam, vec2<i32>(q * k), 0); if s.a > 0.5 { let v = 1.0 - 0.7 * abs(t); let e = min(s.rgb, vec3(3.0e4)); c += vec4(e, s.a) * v; m += v; } }
    if m < 0.01 { return vec4(0.0); } return c / m;
}
// 거울 방향으로 뻗은 선이 구름층과 만나는 곳의 구름. rgb는 맑은 하늘보다 더 밝은 몫
fn mirrored_cloud(w: World, p: vec3<f32>, R: vec3<f32>, r: f32) -> vec4<f32> {
    if R.y < 0.035 { return vec4(0.0); }
    let t = max(w.deck.x + w.deck.y * 0.25 - p.y, 0.0) / R.y; let q = p.xz + R.xz * t + w.origin + w.drift.xy; let lod = log2(max(t * (0.0012 + r * r * 1.6) / R.y / 16.6, 1.0));
    let s = textureSampleLevel(gnor, gsam, q / 17000.0, 21, lod).r; let n = textureSampleLevel(gnor, gsam, q / 2900.0 + 0.3, 21, lod + 2.6).r; let c = smoothstep(0.05, 0.55, (s - 1.0 + w.deck.z) / (0.12 + w.deck.z * 0.70) + 0.10 + (n - 0.5) * 0.45);
    return vec4(max(w.sun * 0.17 * mix(1.0, 0.72, smoothstep(0.5, 1.0, c)) * mix(0.4, 1.0, smoothstep(1.0, 16.0, w.high)) - w.amb * 0.30, vec3(0.0)), c * exp(-pow(t / 30000.0, 1.25)));
}
// 역과 열차 안: 천장을 덮은 고른 형광등 아래의 물건 (hall.wesl과 같은 밝기)
fn indoor(q: PbrInput, vin: VertexOutput, occ: f32) -> FragmentOutput {
    var a = 1.0; @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { a = textureLoad(screen_space_ambient_occlusion_texture, vec2<i32>(vin.position.xy - view.viewport.xy), 0).r; }
    let N = q.N; let c = q.material.base_color.rgb; let m = q.material.metallic; let r = clamp(q.material.perceptual_roughness, 0.05, 1.0); let up = max(N.y, 0.0); let low = max(-N.y, 0.0); let side = 1.0 - abs(N.y);
    let E = (0.80 * up + 0.50 * side + 0.30 * low) * occ; let ab = F_AB(r, max(dot(N, q.V), 1e-3)); let f0 = mix(0.16 * q.material.reflectance * q.material.reflectance, c, m); let R = reflect(-q.V, N);
    let env = mix(vec3(0.30, 0.295, 0.28), vec3(0.98, 1.0, 0.98) * mix(1.5, 1.1, r), smoothstep(-0.2, 0.9, R.y)); let rgb = (c * (1.0 - m) * E * mix(1.0, a, 0.9) + (f0 * ab.x + ab.y) * env * a * 0.8) * 158.0 * view.exposure;
    var o: FragmentOutput; o.color = main_pass_post_lighting_processing(q, vec4(clamp(rgb, vec3(0.0), vec3(65000.0)), q.material.base_color.a)); return o;
}
// 카메라 둘레의 점들에서 구한 간접광 (bounce.rs): rgb는 N쪽 면이 받는 튕긴 빛, open은 그쪽에서 보이는 하늘의 몫, k는 자료가 있는 정도
struct Warm { e: vec3<f32>, open: f32, k: f32 };
fn warm_band(z: i32, p: vec3<f32>, N: vec3<f32>) -> Warm {
    let c = textureLoad(par, vec2<i32>(12 + z, 0), 0); let step_ = select(2.0, 8.0, z == 1); let far = max(abs(p.x - c.x), abs(p.z - c.y)) / step_;
    var o: Warm; o.k = c.z * (1.0 - smoothstep(47.0, 53.0, far)); if o.k < 0.01 { return o; }
    // 벽 속의 점을 읽지 않게 면에서 조금 떨어진 자리를 본다
    let uv = ((p.xz + N.xz * step_ * 0.7) / step_ + 0.5) / 128.0; let y = p.y - textureSampleLevel(warm, gsam, uv, z * 12 + 1, 0.0).w + N.y * 0.6;
    var i = 0; var f = 0.0; if y < 5.5 { f = (y - 1.3) / 4.2; } else if y < 13.0 { i = 1; f = (y - 5.5) / 7.5; } else { i = 2; f = (y - 13.0) / 17.0; } f = clamp(f, 0.0, 1.0);
    let b = (z * 4 + i) * 3; let s0 = mix(textureSampleLevel(warm, gsam, uv, b, 0.0), textureSampleLevel(warm, gsam, uv, b + 3, 0.0), f);
    let s1 = mix(textureSampleLevel(warm, gsam, uv, b + 1, 0.0).xyz, textureSampleLevel(warm, gsam, uv, b + 4, 0.0).xyz, f); let s2 = mix(textureSampleLevel(warm, gsam, uv, b + 2, 0.0).xyz, textureSampleLevel(warm, gsam, uv, b + 5, 0.0).xyz, f);
    o.e = s0.rgb * 3.1416 * max(1.0 + 2.0 * dot(s1, N) / max((s0.r + s0.g + s0.b) / 3.0, 1e-4), 0.0); o.open = clamp(s0.a + 2.0 * dot(s2, N), 0.0, 1.0); o.k *= 1.0 - smoothstep(36.0, 110.0, y);
    return o;
}
fn warm_at(p: vec3<f32>, N: vec3<f32>) -> Warm {
    var a = warm_band(0, p, N); if a.k > 0.995 { return a; }
    let b = warm_band(1, p, N); a.e = mix(b.e, a.e, a.k); a.open = mix(b.open, a.open, a.k); a.k = max(a.k, b.k); return a;
}
fn finish(q0: PbrInput, vin: VertexOutput, w: World, occ: f32) -> FragmentOutput { return finish_at(q0, vin, w, occ, 1.2); }
fn finish_at(q0: PbrInput, vin: VertexOutput, w: World, occ_: f32, high: f32) -> FragmentOutput {
    var q = q0; var a = 1.0; let occ = select(1.0, occ_, fx(3u));
    if !fx(2u) { q.material.perceptual_roughness = 0.6; }
    let pane = ext.w > 6.5; // 진짜 방 앞의 비치는 유리: 화면에 찍힌 깊이는 방 안의 것이라 쓰지 않는다
    @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { a = textureLoad(screen_space_ambient_occlusion_texture, vec2<i32>(vin.position.xy - view.viewport.xy), 0).r; }
    if !fx(3u) || pane || high == -7.0 { a = 1.0; } // 물 위에서는 물밑의 깊이로 잰 그늘을 쓰지 않는다 (다리 기초가 상자로 비친다)
    let c = q.material.base_color.rgb; let m = q.material.metallic;
    q.diffuse_occlusion = min(max(vec3(a), ((a * (2.0404 * c - 0.3324) + (-4.7951 * c + 0.6417)) * a + (2.7552 * c + 0.6903)) * a), vec3(occ));
    q.specular_occlusion = select(0.0, min(q.specular_occlusion, occ), fx(6u));
    // 고른 주변광은 비스듬한 면을 하늘보다 희게 만든다: 흐린 날과 밤에는 그 몫을 빼고 실제 하늘을 비춘다
    let k = max(clamp((w.cloud - 0.35) / 0.65, 0.0, 1.0), w.night);
    var glow_: Warm; if high > -5.0 && w.night < 0.97 && fx(12u) { glow_ = warm_at(vin.world_position.xyz, normalize(mix(normalize(vin.world_normal), q.N, 0.6))); }
    if high > -50.0 { // 자료가 없는 먼 곳의 볕 든 벽과 길이 되비추는 따뜻한 빛
        q.material.emissive = vec4(q.material.emissive.rgb + c * (1.0 - m) * w.sun * vec3(1.0, 0.97, 0.93) * 0.019 * w.town * (1.0 - k) * (1.0 - glow_.k) * min(vec3(occ), q.diffuse_occlusion) * q.material.base_color.a, 1.0); }
    // 건물에 가린 만큼 하늘빛이 줄고, 그 자리는 볕 든 벽과 바닥에서 튕겨 온 빛이 채운다
    let hug = q.diffuse_occlusion;
    q.diffuse_occlusion *= mix(1.0, clamp(pow(max(glow_.open, 0.0) / max(0.5 + 0.5 * q.N.y, 0.2), 0.62), 0.25, 1.1), glow_.k);
    q.diffuse_occlusion *= (1.0 + w.fill * (1.0 - k)) * mix(vec3(1.0), vec3(1.07, 1.0, 0.91), 1.0 - k); // 볕 든 벽과 땅에서 튄 빛이 푸른 그늘을 데운다
    let shiny = w.town * (1.0 - k) * max(1.0 - smoothstep(0.24, 0.42, q.material.perceptual_roughness), step(0.01, q.material.clearcoat));
    let mirror = select(0.0, 1.0, fx(6u)); let room = high < -50.0; // 실내에는 거리가 비치지 않는다
    let lake = high < -5.0; var hidden = 0.0; // 강물에는 맞은편 거리를 비추지 않는다
    if shiny > 0.01 && !room && !lake {
        let r = q.material.perceptual_roughness; let ab = F_AB(r, max(dot(q.N, q.V), 1e-4)); let f = mix(0.16 * q.material.reflectance * q.material.reflectance, c, m) * ab.x + ab.y; let so = min(occ, a);
        var g = street_mirror(w, vin.world_position.xyz, high, q.N, reflect(-q.V, q.N), r); let rt = traced(w, vin.position.xy, q.N, normalize(vin.world_normal), r); if rt.w > 0.5 { g = vec4(rt.rgb, rt.w - 1.0); } var add = f * g.rgb * g.w; var hide = g.w;
        if q.material.clearcoat > 0.0 { let cb = F_AB(0.08, max(dot(q.clearcoat_N, q.V), 1e-4)); var g2 = street_mirror(w, vin.world_position.xyz, high, q.clearcoat_N, reflect(-q.V, q.clearcoat_N), 0.06); if rt.w > 0.5 { g2 = vec4(rt.rgb, rt.w - 1.0); } add += q.material.clearcoat * (0.04 * cb.x + cb.y) * g2.rgb * g2.w; }
        q.material.emissive = vec4(q.material.emissive.rgb + add * so * shiny * mirror * q.material.base_color.a, 1.0); q.specular_occlusion *= 1.0 - hide * shiny; hidden = hide * shiny;
    }
    // 맑은 날 유리와 차체, 강물에 비친 뭉게구름
    if !room && w.cloud < 0.6 && w.night < 0.9 && w.above < 0.5 && (q.material.perceptual_roughness < 0.26 || q.material.clearcoat > 0.0) {
        let coat = q.material.clearcoat > 0.0; let r = select(q.material.perceptual_roughness, 0.06, coat); let n = select(q.N, q.clearcoat_N, coat); let g = mirrored_cloud(w, vin.world_position.xyz, reflect(-q.V, n), r);
        if g.w > 0.01 { let ab = F_AB(r, max(dot(n, q.V), 1e-4)); let f = select(mix(0.16 * q.material.reflectance * q.material.reflectance, c, m) * ab.x + ab.y, vec3(q.material.clearcoat * (0.04 * ab.x + ab.y)), coat);
            q.material.emissive = vec4(q.material.emissive.rgb + f * g.rgb * g.w * min(occ, a) * mirror * (1.0 - hidden) * (1.0 - k) * q.material.base_color.a, 1.0); }
    }
    if k > 0.0 {
        let nv = max(dot(q.N, q.V), 1e-4); let r = q.material.perceptual_roughness; let ab = F_AB(r, nv);
        let f0 = mix(0.16 * q.material.reflectance * q.material.reflectance, c, m); let f = f0 * ab.x + ab.y;
        let flat_ = f * clamp(dot(f0, vec3(16.5)), 0.0, 1.0) * lights.ambient_color.rgb * q.diffuse_occlusion;
        let so = min(occ, a); let D = normalize(mix(reflect(-q.V, q.N), q.N, r * r)); var env = sky_at(w, D, r) * select(1.0, 0.45, room);
        // 흐린 낮: 젖은 길과 유리에는 하늘보다 맞은편 건물이 먼저 비친다
        let near0 = 1.0 - smoothstep(30.0, 220.0, view.world_position.y - vin.world_position.y); if near0 > 0.01 && w.night < 0.99 && !room && !lake { let g = street_mirror(w, vin.world_position.xyz, high, q.N, D, max(r, 0.12)); env = mix(env, g.rgb, g.w * near0 * max(w.town, 0.7) * (1.0 - w.night)); }
        let rt = traced(w, vin.position.xy, q.N, normalize(vin.world_normal), r); if rt.w > 0.5 && !room { env = mix(env, rt.rgb, 1.0 - 0.6 * smoothstep(0.5, 0.95, r)); }
        var add = f * env * so * mirror - flat_;
        if q.material.clearcoat > 0.0 { let cb = F_AB(0.08, max(dot(q.clearcoat_N, q.V), 1e-4)); add += mirror * q.material.clearcoat * (0.04 * cb.x + cb.y) * select(sky_at(w, reflect(-q.V, q.clearcoat_N), 0.34), rt.rgb, rt.w > 0.5) * so; }
        q.material.emissive = vec4(q.material.emissive.rgb + add * k * q.material.base_color.a, 1.0); q.specular_occlusion *= 1.0 - k;
    }
    // 간접광: 햇빛이 땅과 맞은편 벽에 한 번 되비쳐 그늘로 들어온다. 아래를 보는 면은 땅빛을, 옆면은 벽빛을 더 받는다
    let near_ = w.town * (1.0 - smoothstep(30.0, 220.0, vin.world_position.y - view.world_position.y));
    let form = mix(0.30, 1.0, clamp(0.5 - 0.5 * q.N.y, 0.0, 1.0)); let bounce = w.sun * vec3(1.0, 0.95, 0.86) * 0.052 * form * near_ * (1.0 - w.night) * (1.0 - glow_.k) + (w.sun + w.amb * 2.2) * glow_.e * glow_.k * (1.0 - w.night);
    q.material.emissive = vec4(q.material.emissive.rgb + c * (1.0 - m) * bounce * hug / 3.1416, 1.0);
    // 밤거리의 간접광: 간판과 가게 불빛이 맞은편 벽과 길에 되비친다. 자리마다 빛깔이 조금씩 다르고 위로 갈수록 옅다
    if w.lamps > 0.01 && !room {
        let gp = vin.world_position.xz + w.origin; let hue = vnoise(gp * 0.055 + 7.0); let tint = mix(vec3(1.0, 0.80, 0.58), mix(vec3(0.80, 0.90, 1.0), vec3(1.0, 0.66, 0.66), step(0.72, vnoise(gp * 0.031))), smoothstep(0.35, 0.75, hue) * 0.8);
        let lift = (0.17 + 0.25 * exp(-max(high, 0.0) / 60.0) + 0.60 * exp(-max(high, 0.0) / 12.0)) * (0.45 + 1.1 * vnoise(gp * 0.10 + vin.world_position.y * 0.13)); let side = 0.62 + 0.38 * (1.0 - abs(q.N.y)) + 0.18 * max(-q.N.y, 0.0);
        let l = town_light(vin.world_position.xz, q.N, high); let far_ = tint * (0.62 + 6.4 * near_ * mix(1.0, 0.42, smoothstep(50.0, 220.0, view.world_position.y - vin.world_position.y))) * lift * side; let close = l.rgb * mix(27.0, 16.0, max(q.N.y, 0.0)) / (1.0 + dot(l.rgb, vec3(0.33)) * 1.3) + tint * (0.40 + 3.8 * near_) * lift * side;
        q.material.emissive = vec4(q.material.emissive.rgb + c * (1.0 - m) * w.lamps * mix(far_, close, l.w) * min(vec3(occ), q.diffuse_occlusion) * q.material.base_color.a, 1.0);
    }
    // 가로등이 고르게 비추는 몫도 구석에서는 어두워진다
    // (음수는 엔진이 더할 고른 반사를 미리 뺀 몫이라 그대로 둔다)
    let e_ = q.material.emissive.rgb; q.material.emissive = vec4(max(e_, vec3(0.0)) * mix(1.0, mix(a, 1.0, 0.15), w.night) + min(e_, vec3(0.0)), 1.0);
    var o: FragmentOutput;
    o.color = apply_pbr_lighting(q);
    // 그늘진 길과 벽에 내려앉은 하늘빛의 푸른 기를 사진기의 흰균형만큼 덜어 낸다. 볕이 든 곳은 그대로 둔다
    if !room && w.night < 0.9 && w.cloud < 0.7 && m < 0.5 && q.material.perceptual_roughness > 0.35 {
        let L = o.color.rgb / max(c, vec3(0.012)); let y_ = max(dot(L, vec3(0.2126, 0.7152, 0.0722)), 1e-6); let r_ = clamp(L / y_, vec3(0.5), vec3(2.0)); let blue = smoothstep(1.04, 1.45, r_.b / r_.r) * (1.0 - w.night) * (1.0 - smoothstep(0.35, 0.7, w.cloud));
        o.color = vec4(o.color.rgb * mix(vec3(1.0), pow(r_, vec3(-0.55)), blue), o.color.a);
    }
    // 밤공기: 비와 눈, 물기에 길가의 불빛이 번져 멀수록 뿌옇게 물든다. 지나온 길의 빛 지도를 세 곳에서 읽는다
    if w.lamps > 0.01 && !room && fx(7u) {
        let to = vin.world_position.xyz - view.world_position; let d = length(to); let air = (1.0 - exp(-min(d, 420.0) * (0.00045 + 0.0030 * w.rain + 0.0022 * step(0.55, w.snow)))) * w.town; let j = fract(52.9829189 * fract(dot(vin.position.xy + fract(w.time * 61.0) * 37.0, vec2(0.06711056, 0.00583715)))); var c0 = vec3(0.0);
        for (var i = 0; i < 3; i++) { let p = view.world_position + to * (f32(i) + j) / 3.0; let l = textureSampleLevel(lit, gsam, p.xz / 2048.0, 0.0).rgb; c0 += l * l * exp(-max(p.y - 3.0, 0.0) / 14.0); }
        o.color = vec4(o.color.rgb + ((c0 * 10.0 + vec3(0.62, 0.56, 0.52) * 1.6) * w.lamps * view.exposure - o.color.rgb * 0.55) * air * q.material.base_color.a, o.color.a);
    }
    // 흐린 날과 미세먼지 낀 날의 먼 풍경: 뿌연 공기가 쌓여 지평선 빛깔에 묻힌다 (맑은 날은 엔진의 대기가 맡는다)
    let mk = murk(w); if mk.w > 0.0 && !room && fx(7u) { let d = length(vin.world_position.xyz - view.world_position); let y0 = exp(-max(view.world_position.y, 0.0) / 1500.0); let y1 = exp(-max(vin.world_position.y, 0.0) / 1500.0);
        let air = (1.0 - exp(-max(d - mix(300.0, 60.0, smoothstep(9.0, 30.0, w.haze)), 0.0) * mk.w * 0.5 * (y0 + y1))) * (1.0 - w.night); o.color = vec4(mix(o.color.rgb, mk.rgb * view.exposure, air * q.material.base_color.a), o.color.a); }
    o.color = main_pass_post_lighting_processing(q, vec4(clamp(o.color.rgb, vec3(0.0), vec3(65000.0)), o.color.a)); // 한 점이라도 셈이 어긋나면 둘레까지 검게 번진다
    return o;
}
fn shade(vin: VertexOutput, front: bool, s: Surf) -> FragmentOutput {
    var q = pbr_input_from_standard_material(vin, front);
    q.material.base_color = vec4(max(s.base, vec3(0.0)), 1.0);
    q.material.perceptual_roughness = clamp(s.rough, 0.045, 1.0);
    q.material.metallic = s.metal;
    q.material.reflectance = vec3(s.refl); q.material.diffuse_transmission = 0.0; q.material.specular_transmission = 0.0;
    q.material.emissive = vec4(s.glow, 1.0);
    q.N = s.n;
    q.clearcoat_N = s.n;
    return finish_at(q, vin, world(), s.occ, s.h);
}
// 가로등이 도로변에 뿌리는 빛 (cd/m2 기준 반사 밝기의 근사)
const SODIUM: vec3<f32> = vec3<f32>(1.0, 0.82, 0.62);
// 빛 지도가 닿지 않는 먼 거리의 골목과 마당에 떨어지는 가로등 웅덩이. 화소보다 잘아지면 고른 밝기로 간다
fn far_pool(p: vec2<f32>, w: World, dist: f32) -> f32 {
    let k = smoothstep(360.0, 520.0, dist) * w.lamps; if k <= 0.0 { return 0.0; }
    let q = p / 23.0; let c = floor(q); let h = hash2(c); let d = (fract(q) - 0.5 - (h - 0.5) * 0.4) * 23.0; let f = max(fwidth(q.x), fwidth(q.y));
    return k * mix(exp(-dot(d, d) / 70.0) * step(h.x, 0.86), 0.34, smoothstep(0.3, 0.9, f));
}
// 동네마다 다른 가로등 빛깔: 오래된 골목은 주황, 큰길과 새 동네는 흰빛
fn lamp_hue(p: vec2<f32>) -> vec3<f32> { return mix(vec3(1.0, 0.60, 0.28), vec3(1.0, 0.90, 0.76), smoothstep(0.42, 0.58, vnoise(p / 340.0))); }
// 잔디 빛깔. 계절: 0 봄 1 여름 2 가을 3 겨울
fn turf(season: f32) -> vec3<f32> { return mix(mix(vec3(0.118, 0.140, 0.062), vec3(0.100, 0.122, 0.054), clamp(season, 0.0, 1.0)), mix(vec3(0.142, 0.134, 0.062), vec3(0.232, 0.204, 0.146), clamp(season - 2.0, 0.0, 1.0)), clamp(season - 1.0, 0.0, 1.0)); }
// 반포대교 달빛무지개분수: 봄부터 가을까지, 비가 오지 않는 낮 12시와 저녁에 돈다. 다리를 따라 s, 옆으로 b (tools/19_landmarks.py의 banpo와 같은 축)
fn fountain(w: World) -> bool { return w.season < 2.5 && w.rain < 0.2 && ((w.sky > 12.0 && w.sky < 12.7) || (w.sky > 19.4 && w.sky < 22.0)); }
fn on_banpo(p: vec2<f32>) -> vec2<f32> { let q = p - vec2(6356.9, 1189.6); return vec2(dot(q, vec2(0.3576, 0.9339)), dot(q, vec2(-0.9339, 0.3576))); }
fn rainbow(c: f32, t: f32) -> vec3<f32> { let h = 0.5 + 0.5 * cos(6.2832 * (c + t * 0.03 + vec3(0.0, 0.33, 0.67))); return h * h; }
// 분수의 색조명이 다리 옆면과 교각을 물들이는 빛
fn wash(w: World, p: vec2<f32>) -> vec3<f32> {
    if w.night < 0.05 || !fountain(w) { return vec3(0.0); }
    let q = on_banpo(p); if abs(q.x) > 300.0 || abs(q.y) > 20.0 { return vec3(0.0); }
    return rainbow((q.x + 285.0) / 144.0, w.time) * 3.6 * w.night * smoothstep(3.0, 9.0, abs(q.y));
}
fn street_glow(w: World, h: f32) -> vec3<f32> { return SODIUM * w.lamps * mix(2.0, 1.05, w.town) * exp(-max(h, 0.0) / 8.0); }
// 시각에 따라 불이 켜져 있는 비율: 집, 사무실, 가게
fn awake(h: f32, kind: i32) -> f32 {
    let t = select(h, h + 24.0, h < 5.0);
    if kind == 0 { return mix(0.06, 1.0, smoothstep(26.0, 22.5, t)) * smoothstep(4.5, 6.8, t) * mix(0.6, 1.0, smoothstep(17.0, 20.0, t)); }
    if kind == 1 { return mix(0.10, 1.35, smoothstep(24.5, 18.0, t)) * smoothstep(5.0, 8.0, t); }
    return mix(0.10, 1.0, smoothstep(25.5, 21.8, t)) * smoothstep(5.5, 9.0, t);
}
// 가게 한 칸의 불: 켜졌는지, 빛깔, 세기, 셔터를 내렸는지. 창 그림(facade.wesl)과 진짜 방(shop.wesl)이 함께 쓴다
struct Till { on: f32, tone: vec3<f32>, lum: f32, shut: f32, cc: vec2<f32>, r: vec2<f32>, wake: f32 };
fn till(w: World, seed: f32, cell: f32, trade: i32, lit_: f32) -> Till {
    var o: Till; o.cc = vec2(cell, -3.0) + vec2(floor(seed * 251.0), floor(fract(seed * 7.13 + 0.31) * 97.0)); o.r = hash2(o.cc); let r3 = hash1(o.cc * 1.7 + 9.0); o.wake = awake(w.sky, 2);
    o.on = select(step(o.r.x, lit_ * o.wake), 0.0, trade == 12); o.shut = step(hash1(o.cc * 3.1 + 1.0), 0.05 + 0.80 * (1.0 - clamp(o.wake, 0.0, 1.0)));
    o.tone = select(mix(vec3(1.0, 0.70, 0.40), vec3(1.0, 0.86, 0.68), o.r.y), mix(vec3(1.0, 0.92, 0.80), vec3(0.94, 0.97, 1.0), step(0.55, r3)), r3 > 0.45 || trade == 1 || trade == 6 || trade == 10); if trade == 8 { o.tone = vec3(1.0, 0.66, 0.36); }
    o.lum = 17.0 * mix(0.45, 1.2, o.r.y); return o;
}
