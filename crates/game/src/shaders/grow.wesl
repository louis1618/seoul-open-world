// 낮은 해상도로 조금씩 어긋나게 그린 화면을 여러 프레임에 걸쳐 쌓아 모니터 해상도로 되살린다. 100%로 그릴 때는 계단 없애기만 맡는다.
struct Set {
    low: vec2<f32>,     // 그린 크기
    full: vec2<f32>,    // 모니터 크기
    jit: vec2<f32>,     // 이번 프레임에 어긋난 거리(그린 화소)
    fresh: f32,         // 1이면 지난 그림을 버린다
    open: f32,          // 셔터가 열린 몫
    n: f32,             // 번짐 표본 수
    frame: f32,
    pad: vec2<f32>,
}
@group(0) @binding(0) var now: texture_2d<f32>;
@group(0) @binding(1) var past: texture_2d<f32>;
@group(0) @binding(2) var motion: texture_2d<f32>;
@group(0) @binding(3) var depth: texture_depth_2d;
@group(0) @binding(4) var lin: sampler;
@group(0) @binding(5) var<uniform> s: Set;

struct Out {
    @location(0) seen: vec4<f32>,
    @location(1) kept: vec4<f32>,
}
fn top(c: vec3<f32>) -> f32 { return max(c.r, max(c.g, c.b)); }
fn squeeze(c: vec3<f32>) -> vec3<f32> { return c / (top(c) + 1.0); }
fn spread(c: vec3<f32>) -> vec3<f32> { return c / max(1.0 - top(c), 1e-4); }
fn to_y(c: vec3<f32>) -> vec3<f32> { return vec3(c.r * 0.25 + c.g * 0.5 + c.b * 0.25, c.r * 0.5 - c.b * 0.5, -c.r * 0.25 + c.g * 0.5 - c.b * 0.25); }
fn to_rgb(c: vec3<f32>) -> vec3<f32> { return clamp(vec3(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z), vec3(0.0), vec3(0.9999)); }

@fragment
fn grow(@builtin(position) at: vec4<f32>) -> Out {
    let edge = vec2<i32>(s.low) - 1;
    let k = s.full / s.low;
    // 이 화소의 한가운데가 그린 그림에서 어디인가. 그린 화소 i는 화면의 (i + 0.5 - jit)를 본 것이다
    let q = at.xy / k + s.jit;
    let c = vec2<i32>(floor(q));
    var sum = vec3(0.0); var w = 0.0; var peak = 0.0; var smooth_ = vec3(0.0); var w_ = 0.0;
    var m1 = vec3(0.0); var m2 = vec3(0.0);
    var near = -1.0; var where_ = c;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let i = clamp(c + vec2(x, y), vec2(0), edge);
            let v = to_y(squeeze(max(textureLoad(now, i, 0).rgb, vec3(0.0))));
            let far_ = vec2<f32>(c + vec2(x, y)) + 0.5 - q; let d = far_ * mix(k, vec2(1.0), 0.35);
            let g = exp(-2.29 * dot(d, d)); let h = exp(-1.7 * dot(far_, far_));
            sum += v * g; w += g; peak = max(peak, g); smooth_ += v * h; w_ += h;
            m1 += v; m2 += v * v;
            let z = textureLoad(depth, i, 0);
            if z > near { near = z; where_ = i; }
        }
    }
    // 쌓인 그림이 없는 자리에서는 넓게 섞은 색을 써서 계단이 드러나지 않게 한다
    let wide = smooth_ / max(w_, 1e-4); var cur = wide;
    let mv = textureLoad(motion, where_, 0).rg;
    let uv = at.xy / s.full;
    let old = uv - mv;
    let speed = length(mv * s.full);
    var trust = 1.0;
    if s.fresh < 0.5 && all(old >= vec2(0.0)) && all(old <= vec2(1.0)) {
        // 지난 그림은 다섯 번 읽는 Catmull-Rom으로 옮긴다 (흐려지지 않게)
        let p = old * s.full; let o = floor(p - 0.5) + 0.5; let f = p - o; let t = 1.0 / s.full;
        let w0 = f * (-0.5 + f * (1.0 - 0.5 * f)); let w1 = 1.0 + f * f * (-2.5 + 1.5 * f); let w2 = f * (0.5 + f * (2.0 - 1.5 * f)); let w3 = f * f * (-0.5 + 0.5 * f);
        let w12 = w1 + w2; let a = (o - 1.0) * t; let b = (o + 2.0) * t; let h = (o + w2 / w12) * t;
        var e = textureSampleLevel(past, lin, vec2(h.x, a.y), 0.0) * (w12.x * w0.y);
        e += textureSampleLevel(past, lin, vec2(a.x, h.y), 0.0) * (w0.x * w12.y);
        e += textureSampleLevel(past, lin, h, 0.0) * (w12.x * w12.y);
        e += textureSampleLevel(past, lin, vec2(b.x, h.y), 0.0) * (w3.x * w12.y);
        e += textureSampleLevel(past, lin, vec2(h.x, b.y), 0.0) * (w12.x * w3.y);
        let all_ = w12.x * w0.y + w0.x * w12.y + w12.x * w12.y + w3.x * w12.y + w12.x * w3.y;
        var was = to_y(max(e.rgb / all_, vec3(0.0)));
        // 이웃 아홉 화소의 색 범위를 벗어난 지난 색은 잔상이다. 가만히 있는 곳은 가는 선이 깜박이지 않게 조금 넓게 본다
        let mean = m1 / 9.0; let still = 1.0 - smoothstep(0.02, 0.6, speed);
        let dev = sqrt(max(m2 / 9.0 - mean * mean, vec3(0.0))) * mix(1.0, 1.0 + 0.9 * min(k.x - 1.0, 1.0), still) + 1e-5;
        let u = abs((was - mean) / dev); let far = max(u.x, max(u.y, u.z));
        if far > 1.0 { was = mean + (was - mean) / far; }
        let seen = textureSampleLevel(past, lin, uv, 0.0).a;
        trust = select(1.0, min(seen + 10.0, 100.0), speed < 0.01);
        cur = mix(mix(wide, sum / max(w, 1e-4), 0.35), sum / max(w, 1e-4), still);
        // 이 화소 가까이에 떨어진 표본일수록 더 믿는다
        let rate = clamp(1.0 / trust, 0.015, 0.1) * clamp(peak * 1.5, 0.12, 1.0) * mix(1.0, 1.35, 1.0 - still);
        cur = mix(was, cur, rate);
    }
    let rgb = to_rgb(cur);
    var out: Out;
    out.kept = vec4(rgb, trust);
    out.seen = vec4(spread(rgb), 1.0);
    return out;
}

fn noise(p: vec2<f32>, f: f32) -> f32 { let q = p + 5.588238 * (f % 64.0); return fract(52.9829189 * fract(0.06711056 * q.x + 0.00583715 * q.y)); }
// 셔터가 열린 동안의 번짐
@fragment
fn smear(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = at.xy / s.full; let edge = vec2<i32>(s.low) - 1;
    let base = textureLoad(now, vec2<i32>(at.xy), 0);
    let i = clamp(vec2<i32>(uv * s.low), vec2(0), edge);
    let mv = textureLoad(motion, i, 0).rg; let z = textureLoad(depth, i, 0);
    if dot(mv * s.full, mv * s.full) < 1.0 { return base; }
    let go = s.open * mv; let n = i32(s.n); let j = noise(floor(at.xy), s.frame);
    var sum = vec4(0.0); var w = 0.0;
    for (var a = -n; a < n; a++) {
        let step_ = 0.5 * go * (f32(a) + j) / f32(n); let p = uv + step_;
        if any(p < vec2(0.0)) || any(p > vec2(1.0)) { continue; }
        let q = clamp(vec2<i32>(p * s.low), vec2(0), edge); let y = textureLoad(depth, q, 0);
        var g = 1.0;
        // 앞에 멈춰 있는 것이 뒤의 번짐에 끌려가지 않게 한다
        if y != 0.0 && y >= z {
            let v = textureLoad(motion, q, 0).rg; let l = length(step_); let r = length(v) * 0.5;
            if r * clamp(abs(dot(step_, v) / max(l * r * 2.0, 1e-9)), 0.0, 1.0) < l { g = 0.0; }
        }
        sum += g * textureSampleLevel(now, lin, p, 0.0); w += g;
    }
    if w <= 0.0 { return base; }
    return sum / w;
}
