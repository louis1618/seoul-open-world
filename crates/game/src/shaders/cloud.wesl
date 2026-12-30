import bevy_pbr::render::view_transformations::depth_ndc_to_view_z;
@if(DEPTH_PREPASS) import bevy_pbr::prepass::utils::prepass_depth;
// 입체 구름: 눈에서 뻗은 선을 따라 구름층을 걸으며 밀도와 받은 빛을 쌓는다.
// 구름층의 높이와 두께, 덮은 정도는 clouds.rs가 정해 w.deck으로 보낸다. 거리에 드리우는 그림자도 같은 자리 지도에서 나온다
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var vol: texture_3d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var seat: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var csam: sampler;
const TILE: f32 = 17000.0; // 자리 지도 한 변 (clouds.rs의 TILE과 같다)
struct Puff { d: f32, h: f32, c: f32 };
fn vol3(p: vec3<f32>) -> vec4<f32> { return textureSampleLevel(vol, csam, p, 0.0); }
// p.xz는 지도에 붙은 좌표, p.y는 높이. fine이면 가장자리를 잘게 뜯는다
fn puff(p: vec3<f32>, w: World, fine: bool) -> Puff {
    var o = Puff(0.0, (p.y - w.deck.x) / w.deck.y, 0.0); if o.h <= 0.0 || o.h >= 1.0 { return o; }
    let over = smoothstep(0.45, 0.90, w.cloud); let s = textureSampleLevel(seat, csam, p.xz / TILE, 0.0).rg;
    if over < 0.99 { o = heap(p, w, fine, s, o.h); }
    if over > 0.01 { let q = pall(p, w, fine, s, o.h); o.d = mix(o.d, q.d, over); o.c = mix(o.c, q.c, over); }
    return o;
}
// 맑은 날의 뭉게구름: 바닥은 평평하고, 넓은 구름일수록 위로 솟고, 가장자리와 작은 조각은 실처럼 풀어져 하늘이 비친다
fn heap(p: vec3<f32>, w: World, fine: bool, s: vec2<f32>, h: f32) -> Puff {
    var o = Puff(0.0, h, 0.0); let m0 = (s.r - (1.0 - w.deck.z)) / (0.12 + w.deck.z * 0.70) + 0.10; if m0 <= -0.45 { return o; }
    let turn = vec3(0.0, w.time, 0.0); let wv = vol3(p / vec3(1500.0, 900.0, 1500.0) + vec3(0.2, 0.0, 0.7) + turn * 0.0004); let q = p + (wv.gbr - 0.5) * vec3(230.0, 80.0, 230.0); let n2 = vol3(q / vec3(980.0, 560.0, 980.0) + vec3(0.31, 0.0, 0.67) + turn * 0.0006);
    // 자리 지도의 매끈한 윤곽을 크고 작은 결로 흔들어, 어디서 보아도 둥근 덩이로 끊기지 않는다
    let m = clamp(m0 + (wv.r - 0.5) * 0.90 + (n2.a - 0.5) * 0.50, 0.0, 1.0); if m <= 0.0 { return o; } o.c = m;
    let body = smoothstep(0.10, 0.48, m); let top = 0.03 + 0.97 * pow(m, 0.80) * (0.06 + 0.94 * s.g * s.g);
    let k = smoothstep(-0.01, 0.07, h) * (1.0 - smoothstep(top * 0.40, top, h)) * mix(0.34, 1.0, body); if k <= 0.01 { return o; }
    let n = vol3(q / vec3(2900.0, 1500.0, 2900.0)).r * 0.40 + dot(n2.rg, vec2(0.16, 0.44)) + (0.115 * (1.0 - smoothstep(0.04, 0.34, h)) - 0.035) * smoothstep(0.12, 0.45, m);
    var d = clamp((n - (1.0 - k) * 0.94) / max(k * 1.10, 0.16), 0.0, 1.0); if d <= 0.0 { return o; } let up = smoothstep(0.08, 0.30, h) * smoothstep(0.2, 0.6, m); var veil_ = 0.0;
    if fine {
        let e = vol3(q / vec3(400.0, 290.0, 400.0) + turn * vec3(0.0, -0.0014, 0.0)); let e2 = vol3(q / vec3(112.0, 88.0, 112.0) + vec3(0.4, 0.0, 0.0));
        // 아래와 가장자리는 실처럼 찢기고, 위는 뭉글뭉글 피어오른다
        let b = mix(1.0 - (e.a * 0.6 + e2.a * 0.4), 1.0 - (e.g * 0.60 + e2.g * 0.40), up * 0.80); let cut = min(max(mix(1.0, 0.84, up) * (1.0 - smoothstep(0.0, mix(1.0, 0.92, up), d)) * b, (1.0 - smoothstep(0.04, 0.70, m)) * 1.215 * b), 0.97); veil_ = smoothstep(0.02, 0.30, d) * smoothstep(0.40, 0.74, e.a * 0.55 + e2.a * 0.45) * mix(0.060, 0.022, up); d = clamp((d - cut) / (1.0 - cut), 0.0, 1.0);
    } else { d *= 0.8; }
    o.d = mix(min(d * d * (1.2 + 1.8 * d), 1.0), smoothstep(0.0, 0.70, d), up * 0.38) * mix(0.05, 1.0, body); let thin = smoothstep(0.0, 0.78, m); o.d = max(o.d * mix(0.07, 0.92, thin * thin), veil_ * 1.5); return o;
}
// 하늘을 덮은 비구름: 바닥이 늘어져 고르지 않다
fn pall(p: vec3<f32>, w: World, fine: bool, s: vec2<f32>, h: f32) -> Puff {
    let shut = max(w.rain, step(0.55, w.snow)); var o = Puff(0.0, h, mix(smoothstep(1.0 - w.deck.z, 1.35 - w.deck.z, s.r), 1.0, 0.62 * shut)); if o.c <= 0.0 { return o; } let top = 0.46 + 0.50 * s.g;
    let k = smoothstep(0.0, 0.30, h) * (1.0 - smoothstep(top * 0.45, top, h)) * (0.35 + 0.65 * o.c); if k <= 0.01 { return o; }
    let wv = vol3(p / vec3(1500.0, 900.0, 1500.0) + vec3(0.2, w.time * 0.0004, 0.7)); let q = p + (wv.gbr - 0.5) * vec3(300.0, 90.0, 300.0); let up = smoothstep(0.30, 0.60, h);
    let n0 = vol3(q / vec3(3600.0, 1800.0, 3600.0) + vec3(0.0, w.time * 0.0004, 0.0)); let n1 = vol3(q / vec3(1700.0, 850.0, 1700.0) + vec3(0.31, w.time * 0.0007, 0.67));
    let n = n0.r * 0.52 + n1.r * 0.18 + n1.g * 0.42; o.d = clamp(clamp((n - (1.0 - k)) / max(k, 0.05), 0.0, 1.0) * 0.95, 0.0, 0.72);
    if fine && o.d > 0.0 {
        let e = vol3(p / vec3(760.0, 380.0, 760.0) + vec3(w.time * 0.0011, -w.time * 0.0016, 0.0)); let b = 0.55 * e.a + 0.45 * (1.0 - e.g); let cut = 0.36 * (1.0 - o.d * 0.55) * b; o.d = clamp((o.d - cut) / (1.0 - cut), 0.0, 1.0);
        if up > 0.0 && o.d > 0.0 { let e1 = vol3(q / vec3(400.0, 290.0, 400.0)); let e2 = vol3(q / vec3(118.0, 92.0, 118.0) + vec3(0.4, 0.0, 0.0)); let c2 = up * 0.85 * (1.0 - smoothstep(0.0, 0.70, o.d)) * mix(1.0 - (e1.a * 0.6 + e2.a * 0.4), 1.0 - (e1.g * 0.6 + e2.g * 0.4), 0.5); o.d = clamp((o.d - c2) / (1.0 - c2), 0.0, 1.0); }
    }
    o.d = max(o.d, shut * (0.22 + 0.30 * n1.g) * smoothstep(0.03, 0.20, h) * (1.0 - smoothstep(0.26, 0.40 + 0.22 * s.g, h)));
    return o;
}
fn hg(c: f32, g: f32) -> f32 { let g2 = g * g; return (1.0 - g2) / pow(1.0 + g2 - 2.0 * g * c, 1.5); } // 고르게 퍼질 때 1
@fragment
fn fragment(vin: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let w = world(); let eye = view.world_position; let V = normalize(vin.world_position.xyz - eye); var o: FragmentOutput; let sea = smoothstep(0.45, 0.90, w.cloud); let over = sea * (1.0 - w.above); // sea: 구름층이 이어진 정도 (위에서 보아도 같다)
    if ext.x > 0.5 { // 거울 속 하늘 바탕
        let e = exp(-max(V.y, 0.0) * 5.0); let l = dot(w.amb, vec3(0.33)); let up = dot(w.sun, vec3(0.33)) * 0.03 * (1.0 - w.cloud);
        o.color = vec4(mix(mix(w.amb * vec3(0.55, 0.80, 1.20), vec3(l) * vec3(1.0, 1.02, 1.04) + up, e), night_sky(w, V.y), w.night) * view.exposure * (1.0 - dusk_part(w)) + dusk(w, V) * dusk_part(w), 1.0); return o;
    }
    // 앞을 가린 물체까지의 거리. 구름 속이나 위에서는 물체 앞의 구름만 쌓는다
    var far = 1e9; var open = 1.0;
    @if(DEPTH_PREPASS) { let z = prepass_depth(vin.position, 0u); if z > 0.0 { let ahead = -vec3(view.world_from_view[2].xyz); far = -depth_ndc_to_view_z(z) / max(dot(V, ahead), 0.05); open = 0.0; } }
    // 밤하늘에 번지는 도시의 불빛
    let dp = dusk_part(w); let glow = mix(night_sky(w, V.y), dusk(w, V) / view.exposure, dp); let va = max(w.night * 0.96, dp) * smoothstep(-0.10, 0.0, V.y);
    // 흐린 낮에는 구름 밑의 뿌연 공기가, 맑은 낮에는 지평선으로 갈수록 두꺼워지는 옅은 먼지층이 하늘 바탕에 깔린다
    let mk = murk(w); let vy = max(V.y, 0.012); let day = (1.0 - va) * smoothstep(-0.05, 0.0, V.y) * (1.0 - w.night) * exp(-max(eye.y, 0.0) / 1600.0); let ob = over * day; let grey = mk.rgb * mix(1.0 + 0.34 * w.rain * smoothstep(60.0, 260.0, eye.y), 1.42, smoothstep(0.0, 0.35, V.y));
    let dusty = (1.0 - exp(-1500.0 * mk.w / vy)) * (1.0 - over) * day; let pale = (1.0 - exp(-0.075 / max(vy, 0.05))) * smoothstep(3.0, 14.0, w.high) * (1.0 - over) * day * (1.0 - dusty);
    var back = vec4(glow * va + grey * ob + mk.rgb * mix(1.0, 1.12, V.y) * dusty + w.amb * vec3(2.35, 2.20, 2.02) * pale, va + ob + dusty + pale) * open; // 미리 곱한 색
    let clear = mix(21000.0, 34000.0, over) / (1.0 + max(w.haze - 2.7, 0.0) * 0.13); // 구름이 뿌연 공기에 묻히는 거리
    let Ls = normalize(vec3(w.drift.z, 0.0, w.drift.w) + vec3(1e-5, 0.0, 0.0)); let el = radians(w.high); let L = vec3(Ls.x * cos(el), sin(el), Ls.z * cos(el)); let cosv = dot(V, L); let side = dot(normalize(V.xz + vec2(1e-5)), Ls.xz) * 0.499 + 0.5;
    let at = w.origin + w.drift.xy;
    // 새털구름과 비늘구름: 7~8 km 높이의 얼음 결
    if V.y > 0.015 && open > 0.5 && eye.y < 7000.0 && over < 0.98 {
        let t = (7800.0 - eye.y) / V.y; let p = eye.xz + V.xz * t + w.origin + w.drift.xy * 1.7; let r = mat2x2(0.86, -0.51, 0.51, 0.86) * p; let lod = log2(max(t * 0.0009 / V.y / 90.0, 1.0));
        let a1 = textureSampleLevel(seat, csam, r / 46000.0 + 0.13, lod).b; let a2 = textureSampleLevel(seat, csam, (mat2x2(0.94, 0.34, -0.34, 0.94) * r) / vec2(15000.0, 9300.0) + vec2(0.37, 0.71), lod).b; let a3 = textureSampleLevel(seat, csam, r / 21000.0, lod).a;
        let much = textureSampleLevel(seat, csam, p / 210000.0 + 0.4, 0.0).r; let au = select(0.45, 0.60, w.season > 1.5 && w.season < 2.5);
        var a = (pow(a1, 1.15) * (0.70 + 0.75 * a2) * mix(0.35, 1.05, much) + a3 * (0.25 + 1.5 * a1) * 0.6 * au * smoothstep(0.35, 0.8, 1.0 - much)) * (1.0 - 0.8 * smoothstep(8.0, 30.0, w.haze)) * exp(-t / 90000.0) * smoothstep(0.015, 0.09, V.y) * (1.0 - over);
        a = 1.0 - exp(-a * 1.15); let ph = 0.62 + 0.25 * hg(cosv, 0.72) * 0.45;
        // 해가 진 뒤에도 높은 구름은 한동안 붉게 탄다
        let low = smoothstep(-6.5, -2.0, w.high) * smoothstep(3.5, -1.0, w.high); let fire = mix(vec3(0.62, 0.34, 0.36), vec3(1.20, 0.46, 0.20), pow(side, 1.6)) * low / view.exposure;
        let c = w.high_sun * mix(0.05, 0.155, smoothstep(1.0, 16.0, w.high)) * ph * (1.0 - dp) + w.amb * 0.55 * (1.0 - w.night) + fire * mix(0.55, 1.0, dp) + glow * 1.25 * w.night * (1.0 - low);
        back = vec4(c * a + back.rgb * (1.0 - a), a + back.a * (1.0 - a));
    }
    // 뭉게구름과 비구름
    var T = 1.0; var S = vec3(0.0); var dist = 0.0; var seen = 0.0;
    let lo = w.deck.x; let hi = lo + w.deck.y; let iy = select(1.0 / V.y, 1e5, abs(V.y) < 1e-5); let ta = (lo - eye.y) * iy; let tb = (hi - eye.y) * iy; let t0 = max(min(ta, tb), 0.0); let t1 = min(min(max(ta, tb), far), t0 + 26000.0);
    if t1 > t0 && t0 < 70000.0 && w.deck.z > 0.0 {
        var G = mix(0.034, 0.075, sea); var M = 72; @if(SCREEN_SPACE_AMBIENT_OCCLUSION) { G = mix(0.020, 0.050, sea); M = 128; } let cut_ = 0.34;
        // 한 걸음은 거리에 비례한다: 멀수록 구름이 작게 보이므로 성기게 걸어도 된다
        var ds = clamp(t0 * G, 24.0, 700.0); let j = fract(52.9829189 * fract(dot(vin.position.xy + fract(w.time * 61.0) * 37.0, vec2(0.06711056, 0.00583715))));
        let sun = w.sun * (1.0 - 0.85 * smoothstep(0.32, 1.0, w.cloud) * (1.0 - w.above)) * mix(0.34, 1.0, smoothstep(1.0, 16.0, w.high)); let snowy = step(0.55, w.snow) * over; let heavy = w.rain * over; let sig = w.deck.w;
        let ph1 = 0.75 * hg(cosv, 0.55) + 0.25 * hg(cosv, -0.25); let ph2 = 0.6 + 0.4 * hg(cosv, 0.25);
        // 해가 지평선에 걸리면 구름 밑이 붉게 물든다
        let low = smoothstep(-5.0, -1.2, w.high) * smoothstep(3.0, -0.5, w.high) * (1.0 - over); let fire = mix(vec3(0.46, 0.33, 0.38), vec3(1.02, 0.44, 0.22), pow(side, 1.8)) * low / view.exposure;
        let warm = mix(night_sky(w, 0.05) * mix(1.15, 0.75, over), dusk(w, vec3(V.x, 0.18, V.z)) * vec3(0.62, 0.62, 0.66) / view.exposure, dp);
        var t = t0 + ds * j; var fine = false; var miss = 0; var tone = vec3(0.0);
        for (var i = 0; i < M; i++) {
            if t > t1 || T < 0.02 { break; } let late = f32(i) / f32(M); ds = clamp(t * G * (1.0 + 1.5 * late * sea), mix(24.0, 24.0 + 90.0 * late, sea), 900.0);
            let p = eye + V * t; let q = vec3(p.x + at.x, p.y, p.z + at.y); let u = puff(q, w, fine);
            if !fine { if u.d > 0.0 { fine = true; miss = 0; t = max(t - ds, t0 + ds * cut_ * j); } else { t += ds; } continue; }
            let step_ = ds * mix(cut_, 0.7, late * sea);
            if u.d > 0.004 {
                miss = 0; let k = u.d * sig; var tau = 0.0; var sd = 26.0; var sl = 0.0;
                for (var n = 0; n < 4; n++) { let g = q + L * (sl + sd * 0.5); tau += puff(g, w, n < 2).d * sd; sl += sd; sd *= 2.3; }
                tau *= sig * mix(2.0, 1.0, over);
                // 여러 번 튄 빛: 깊이 들어갈수록 고르게 퍼진 빛만 남는다
                let direct = exp(-tau) * ph1 * mix(0.112, 0.105, over) + exp(-tau * mix(0.20, 0.30, over)) * ph2 * mix(0.094, 0.095, over) + exp(-tau * mix(0.030, 0.065, over)) * mix(0.078, 0.075, over) + (1.0 - over) * 0.020 * (1.0 - u.h); let powder = 1.0 - 0.30 * exp(-u.d * 4.0) * (1.0 - clamp(cosv, 0.0, 1.0)) * (1.0 - over);
                let roof = clamp((1.0 - u.h) * mix(0.75, 0.9 * u.c, over), 0.0, 1.0); let amb = w.amb * mix(vec3(1.0), mix(vec3(0.86, 0.87, 0.90), mix(vec3(0.50, 0.515, 0.54), vec3(0.30, 0.315, 0.34), heavy), over), roof) * (1.0 + 0.35 * over * (1.0 - u.d)) * mix(1.0, 0.62, heavy) * mix(1.0, 1.18, snowy);
                let city = warm * w.night * mix(1.0, 0.42, smoothstep(0.0, 0.8, u.h)) * (0.72 + 0.55 * u.d) * mix(mix(0.92, 0.62, dp), 1.0, over);
                let c = sun * direct * powder * mix(0.88, 1.0, over) + amb * (1.0 - w.night) + city + fire * mix(1.0, 0.45, u.h) * (0.5 + 0.5 * exp(-tau * 0.25));
                let a = 1.0 - exp(-k * step_); tone = c; S += T * a * c; dist += T * a * t; seen += T * a; T *= 1.0 - a;
            } else { miss++; if miss > 4 { fine = false; } }
            t += step_;
        }
        // 구름 속이나 구름바다 위에서 걸음이 다하면 그 너머도 같은 구름으로 덮여 있다고 본다
        if t < t1 && T > 0.02 && sea > 0.0 && seen > 0.05 { let a = sea * smoothstep(0.05, 0.5, seen); S += T * a * tone; dist += T * a * t; seen += T * a; T *= 1.0 - a; }
        // 멀리 있는 구름은 공기에 묻혀 옅어진다
        let f = exp(-pow(dist / max(seen, 1e-4) / clear, 1.25)); S *= f; T = 1.0 - (1.0 - T) * f;
    }
    let a = 1.0 - T; let oa = a + back.a * T;
    o.color = vec4((S + back.rgb * T) / max(oa, 1e-4) * view.exposure, clamp(oa, 0.0, 1.0));
    return o;
}
