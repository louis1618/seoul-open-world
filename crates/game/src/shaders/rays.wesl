import bevy_render::view::View;
import bevy_solari::scene::bindings::{trace_ray, load_vertices, geometry_ids, materials, material_ids};
enable wgpu_ray_query;
// 화소마다 거울 방향으로 광선을 하나 쏘아 비친 거리의 밝기(cd/m2)를 담는다. a: 0 쏘지 않음, 1 하늘, 2 물건에 닿음
@group(1) @binding(0) var<uniform> view: View;
@group(1) @binding(1) var depth: texture_depth_2d;
@group(1) @binding(2) var normals: texture_2d<f32>;
@group(1) @binding(3) var par: texture_2d<f32>;
@group(1) @binding(4) var looks: texture_2d<u32>;
@group(1) @binding(5) var glyphs: texture_2d<f32>;
@group(1) @binding(6) var gsam: sampler;
@group(1) @binding(7) var lit: texture_2d<f32>;
@group(1) @binding(8) var out: texture_storage_2d<rgba16float, write>;
// {잡음}
// {하늘}
fn cell4(i: i32, id: i32) -> vec4<f32> { return bitcast<vec4<f32>>(textureLoad(looks, vec2<i32>(i, id), 0)); }
fn awake(h: f32, kind: i32) -> f32 {
    let t = select(h, h + 24.0, h < 5.0);
    if kind == 0 { return mix(0.06, 1.0, smoothstep(26.0, 22.5, t)) * smoothstep(4.5, 6.8, t) * mix(0.6, 1.0, smoothstep(17.0, 20.0, t)); }
    if kind == 1 { return mix(0.10, 1.35, smoothstep(24.5, 18.0, t)) * smoothstep(5.0, 8.0, t); }
    return mix(0.10, 1.0, smoothstep(25.5, 21.8, t)) * smoothstep(5.5, 9.0, t);
}
// 구름과 땅거미를 넣은 하늘 (둘레 건물 줄은 광선이 직접 찾으므로 뺀다)
fn sky(w: World, d: vec3<f32>) -> vec3<f32> {
    let day = w.amb * mix(0.55, 0.95, smoothstep(-0.10, 0.50, d.y));
    return mix(mix(day, night_sky(w, d.y), w.night), dusk(w, d) / view.exposure, dusk_part(w) * w.night);
}
struct Skin { base: vec3<f32>, glow: vec3<f32>, glass: f32, high: f32 };
// 건물 벽: facade.wesl과 같은 식으로 층과 칸을 나눠 창의 자리와 불 켜진 창이 실제와 맞는다
fn wall(uv: vec2<f32>, e: vec2<f32>, col: vec4<f32>, w: World, t: f32) -> Skin {
    var k: Skin; k.glass = 0.0; k.high = max(uv.y, 0.0); k.glow = vec3(0.0);
    let code = i32(col.r); let raw = code / 8; let part = code % 8; let special = raw >= 14 && raw <= 16; let kind = select(raw, 4, special); let seed = col.g / 255.0; let s2 = fract(seed * 7.13 + 0.31);
    let id = i32(floor(e.x + 1e-4)); let sid = select(id, 37 + raw - 14, special);
    let a = cell4(0, sid); let b = cell4(1, sid); let c = cell4(2, sid); let d = cell4(4, sid); let g = cell4(6, sid); let h = cell4(7, sid); let i = cell4(8, sid); let j = cell4(9, sid);
    let tone = 0.90 + 0.20 * hash1(vec2(s2 * 91.0, seed * 37.0)); k.base = c.xyz * tone * 0.92;
    if part > 2 { k.base = select(k.base, vec3(0.14, 0.14, 0.15), part == 3); return k; }
    let HH = select(col.b * 2.0, e.y, e.y > 0.0); let LL = select(col.a * 0.5, fract(e.x + 1e-4) * 1024.0, id > 0);
    var gf = a.y; var gtype = i32(j.x); if part == 1 && gtype == 0 { gtype = 1; gf = 3.4; }
    let top = min(i.z, HH * 0.2); let gfh = min(gf, HH - 0.25); let up_ = HH - top - gfh; var nf = floor(up_ / a.x + 0.5); if gfh <= 0.0 { nf = max(nf, 1.0); } let fh = max(up_ / max(nf, 1.0), 1.8);
    let room_ = LL - 2.0 * j.y; let shut = room_ < a.z * 0.8 && j.y > 0.7; let E = select(j.y, 0.0, room_ < a.z * 0.8); let W = LL - 2.0 * E; let nc = max(round(W / a.z), 1.0); let cw = W / nc; let u0 = uv.x + LL * 0.5 - E;
    let x = u0 / cw; let y = (uv.y - gfh) / fh; var cell = vec2(floor(x), floor(y)); let f = vec2(fract(x), fract(y)); let soft = 0.02 + t * 0.0008;
    var open = 0.0; var store = false; var litp = g.z; let office = g.w > 0.5;
    if uv.y > gfh && y < nf && u0 > 0.0 && u0 < W && !shut && part != 2 { let ex = soft / cw; let ey = soft / fh; open = select(smoothstep(a.w - ex, a.w + ex, f.x) * smoothstep(b.x + ex, b.x - ex, f.x), 1.0, a.w <= 0.0 && b.x >= 1.0) * select(smoothstep(b.y - ey, b.y + ey, f.y) * smoothstep(b.z + ey, b.z - ey, f.y), 1.0, b.y <= 0.0 && b.z >= 1.0); }
    else if uv.y <= gfh && uv.y > 0.0 && gtype > 0 { let gw = select(select(j.w, 6.4, j.w <= 0.0), 4.6, gtype == 1); let n = max(round(LL / gw), 1.0); let sw = LL / n; let sx = (uv.x + LL * 0.5) / sw; cell = vec2(floor(sx), -3.0); let px = fract(sx) * sw; store = true; litp = select(0.45, 0.95, part == 1);
        open = step(0.16, px) * step(px, sw - 0.16) * step(0.06, uv.y) * step(uv.y, min(select(gfh - 0.45, 2.78, gtype == 1), gfh - 0.3)); }
    let cc = cell + vec2(floor(seed * 251.0), floor(s2 * 97.0)); let r = hash2(cc); let r3 = hash1(cc * 1.7 + 9.0); let wake = awake(w.sky, select(select(0, 1, office), 2, store)); let fl = hash1(vec2(cc.y * 3.1, seed * 77.0));
    var on = step(r.x, litp * wake * select(1.0, mix(0.30, 1.75, step(0.52, fl)), office && !store)); if gtype > 1 && store { on = 1.0; } if store { on *= 1.0 - step(hash1(cc * 3.1 + 1.0), 0.05 + 0.80 * (1.0 - clamp(wake, 0.0, 1.0))); }
    let hue = select(mix(vec3(1.0, 0.70, 0.40), vec3(1.0, 0.86, 0.68), r.y), mix(vec3(1.0, 0.92, 0.80), vec3(0.94, 0.97, 1.0), step(0.55, r3)), office || (store && r3 > 0.45));
    let lum = select(16.0, 24.0, store) * mix(0.45, 1.2, r.y) * 0.42; k.base = mix(k.base, d.xyz + vec3(0.02), open); k.glow = hue * lum * on * w.night * open; k.glass = open * (0.35 + 0.5 * d.w); return k;
}
fn sign(uv: vec2<f32>, e: vec2<f32>, col: vec4<f32>, w: World, t: f32) -> Skin {
    var k: Skin; k.glass = 0.0; k.high = 5.0; k.glow = vec3(0.0); let mode = i32(round(e.x)); let r = e.y; let raw = pow(col.rgb / 255.0, vec3(2.2)); k.base = raw * 0.85;
    let h = select(w.sky, w.sky + 24.0, w.sky < 5.0); let open = step(fract(r * 7.3) * 0.97, mix(0.14, 1.0, smoothstep(26.0, 22.6, h)) * smoothstep(5.0, 6.5, h)) * step(0.09, fract(r * 17.0)); let p = w.night * open * mix(0.55, 1.30, fract(r * 3.1));
    if mode < 3 { let code = i32(col.a); let font = code / 64; let ink = bitcast<vec4<f32>>(textureLoad(looks, vec2<i32>(0, 100 + code % 64), 0)).rgb; let s = textureSampleLevel(glyphs, gsam, uv, clamp(log2(max(t, 1.0) * 0.07), 0.0, 6.0)); let q = select(select(s.x, s.y, font == 1), select(s.z, s.w, font == 3), font >= 2); let on = smoothstep(0.42, 0.58, q);
        k.base = mix(k.base, ink * 0.85, on); if mode == 1 { k.glow = mix(raw * 1.1 + 0.012, ink * 0.9, on) * 20.0 * p; } if mode == 2 { k.glow = ink * on * 34.0 * p; } return k; }
    if mode == 3 { let id = floor(uv.y * 8.0 / 0.13); let c = hash1(vec2(id, floor(r * 97.0))); k.base = vec3(0.02); k.glow = select(select(select(vec3(1.0, 0.10, 0.08), vec3(0.10, 0.45, 1.0), c > 0.25), vec3(0.15, 1.0, 0.35), c > 0.5), vec3(1.0, 0.75, 0.15), c > 0.75) * 3.6 * p; return k; }
    if mode == 4 { k.glow = raw * 9.0 * p; return k; } if mode == 5 { k.glow = mix(raw, vec3(1.0), 0.35) * 62.0 * p; return k; } if mode == 6 { k.base = vec3(0.35, 0.22, 0.13); k.glow = k.base * 15.0 * p; return k; }
    k.glow = raw * 14.0 * p; return k;
}
fn car(part: i32, id: u32, w: World) -> Skin {
    var k: Skin; let m = materials[material_ids[id]]; k.base = m.base_color * 0.9; k.glow = vec3(0.0); k.glass = 0.25; k.high = 1.0; let low = m.metallic; let stop = m.perceptual_roughness;
    switch part { case 0: {} case 16: { k.base = vec3(0.7); } case 4, 33: { k.base = vec3(0.5); } case 5: { k.base = vec3(0.01); k.glass = 0.6; } case 13: { k.base = vec3(0.70); }
        case 8: { k.base = vec3(0.7); k.glow = vec3(1.0, 0.95, 0.86) * mix(dim(2600.0, 60.0, w.night), dim(9000.0, 520.0, w.night), low) * w.night; } case 9, 10: { k.base = vec3(0.3, 0.006, 0.006); k.glow = vec3(1.0, 0.03, 0.02) * (low * 42.0 * w.night + stop * dim(6500.0, 190.0, w.night)); } default: { k.base = vec3(0.03); } }
    return k;
}
@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) at: vec3<u32>) {
    let size = view.viewport.zw; let full = vec2<f32>(textureDimensions(out)); let k = min(min(full.x / size.x, full.y / size.y), 1.0); let px = (vec2<f32>(at.xy) + 0.5) / k; if any(px >= size) { return; }
    let pi = vec2<i32>(px); let z = textureLoad(depth, pi, 0); let w = world(); if z <= 0.0 { textureStore(out, at.xy, vec4(0.0)); return; }
    let ndc = vec2(px.x / size.x * 2.0 - 1.0, 1.0 - px.y / size.y * 2.0); let h = view.world_from_clip * vec4(ndc, z, 1.0); let p = h.xyz / h.w; let j = fract(w.time * 61.0) * 37.0;
    // 법선이 10비트로 담겨 굽은 차체의 반사에 층이 지므로, 한 눈금 안에서 흔들어 편다
    let dither = vec3(hash1(px + j), hash1(px + j + 91.7), hash1(px + j + 213.1)) - 0.5; let N = normalize((textureLoad(normals, pi, 0).xyz + dither / 1023.0) * 2.0 - 1.0); let to = p - view.world_position; let dist = length(to); let V = to / dist;
    // 마른 바닥은 비치지 않으므로 쏘지 않는다
    if dist > 420.0 || (N.y > 0.7 && w.wet < 0.03) || dist < 0.9 { textureStore(out, at.xy, vec4(0.0)); return; }
    let R = reflect(V, N); let o = p + N * (0.02 + dist * 0.0006); let hit = trace_ray(o, R, 0.01, 700.0, RAY_FLAG_NONE);
    let grey = max(max(w.cloud, w.night), 0.0); var c = sky(w, R); var a = 1.0;
    if hit.kind == RAY_QUERY_INTERSECTION_NONE {
        if R.y < -0.02 { c = vec3(0.10) * (w.sun * 0.10 + w.amb * 0.6 + vec3(1.0, 0.85, 0.7) * w.lamps * 0.8); a = 2.0; }
        textureStore(out, at.xy, vec4(c, a)); return;
    }
    if DBG == 1u { textureStore(out, at.xy, vec4(vec3(hit.t), 2.0)); return; }
    let id = hit.instance_custom_data; let vs = load_vertices(geometry_ids[id], hit.primitive_index); let b = vec3(1.0 - hit.barycentrics.x - hit.barycentrics.y, hit.barycentrics); let uv = vs[0].uv * b.x + vs[1].uv * b.y + vs[2].uv * b.z; let e = vs[0].tangent;
    let n24 = u32(e.z + 0.5); let last = u32(e.w + 0.5); let col = vec4<f32>(vec4(n24 & 255u, (n24 >> 8u) & 255u, n24 >> 16u, last & 255u)); let sort = i32(last >> 8u); let q = o + R * hit.t; let t = hit.t + dist;
    var n = normalize((hit.object_to_world * vec4(vs[0].normal * b.x + vs[1].normal * b.y + vs[2].normal * b.z, 0.0)).xyz); if dot(n, R) > 0.0 { n = -n; }
    var s: Skin; s.base = vec3(0.2); s.glow = vec3(0.0); s.glass = 0.0; s.high = max(q.y - p.y + 1.0, 0.0);
    if sort == 0 { s = wall(uv, e.xy, col, w, t); } else if sort == 1 { let m = i32(round(col.r / 255.0 * 16.0)); s.base = select(select(vec3(0.12), vec3(0.23), m == 12 || m == 9), vec3(0.40), m == 14); s.high = 0.0; } else if sort == 2 { s = sign(uv, e.xy, col, w, t); } else if sort == 5 { s = car(i32(col.r), id, w); } else { s.base = col.rgb / 255.0; }
    var E = w.amb * (0.42 + 0.25 * smoothstep(0.0, 25.0, s.high)) + w.sun * 0.012; let L = normalize(vec3(w.drift.z, 0.0, w.drift.w) + vec3(1e-4, 0.0, 0.0)); let hi = radians(w.high); let S = vec3(L.x * cos(hi), sin(hi), L.z * cos(hi)); let nl = dot(n, S);
    if nl > 0.0 && w.high > 0.5 { let sh = trace_ray(q + n * 0.04, S, 0.01, 900.0, RAY_FLAG_TERMINATE_ON_FIRST_HIT); if sh.kind == RAY_QUERY_INTERSECTION_NONE { E += w.sun * nl * 0.318; } }
    if w.lamps > 0.01 { let l = textureSampleLevel(lit, gsam, q.xz / 2048.0, 0.0); let fall = exp(-max(s.high - 3.0, 0.0) / 6.5); E += w.lamps * (l.rgb * l.rgb * 80.0 * fall * 0.8 + vec3(1.0, 0.84, 0.68) * (0.26 + 0.74 * exp(-s.high / 11.0))); }
    c = s.base * E + s.glow + sky(w, reflect(R, n)) * s.glass * 0.16;
    textureStore(out, at.xy, vec4(c, 2.0));
}
