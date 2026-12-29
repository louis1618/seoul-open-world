//! 나무 한 그루의 모양: 줄기에서 가지가 뻗고, 가지 끝에 잎이 달린 잔가지 그림을 붙인다. 키 10 m 기준.
//!
//! 정점 색 r=(수종+0.35)/4 (줄기는 +0.15), g=밝기, b=위쪽 정도, a=난수. uv는 잎 그림 4x2칸.
use crate::{mesh::*, util::*};
use std::f32::consts::{PI, TAU};

/// 0 느티나무 1 벚나무 2 은행나무 3 소나무
pub const KINDS: usize = 4;
pub const VARIANTS: usize = 3;
pub const HEIGHT: f32 = 10.0;
/// 줄기에 쓰는 불투명한 자리.
const BARK: V2 = [0.0012, 0.0024];

struct Shape {
    /// 첫 가지 높이, 가지 수, 옆으로 퍼지는 폭, 처음 뻗는 각도(라디안), 줄기 굵기
    first: f32,
    limbs: u32,
    spread: f32,
    rise: f32,
    trunk: f32,
    /// 가지가 바깥으로 갈수록 처지는 정도
    bend: f32,
}
const SHAPES: [Shape; KINDS] = [
    Shape { first: 0.27, limbs: 13, spread: 3.7, rise: 1.02, trunk: 0.185, bend: 0.50 },
    Shape { first: 0.20, limbs: 11, spread: 3.9, rise: 0.80, trunk: 0.190, bend: 0.75 },
    Shape { first: 0.25, limbs: 21, spread: 3.0, rise: 0.70, trunk: 0.170, bend: -0.10 },
    Shape { first: 0.46, limbs: 13, spread: 2.9, rise: 0.30, trunk: 0.165, bend: 0.10 },
];

fn mad(a: V3, d: V3, t: f32) -> V3 {
    [a[0] + d[0] * t, a[1] + d[1] * t, a[2] + d[2] * t]
}
/// 꺾인 점들을 지나는 부드러운 곡선 (한 토막을 n으로 나눈 캣멀-롬)
fn curve(p: &[V3], n: usize) -> Vec<V3> {
    let k = p.len();
    let mut o = vec![p[0]];
    for i in 1..k {
        let (a, b, c, d) = (p[i.max(2) - 2], p[i - 1], p[i], p[(i + 1).min(k - 1)]);
        o.extend((1..=n).map(|j| {
            let t = j as f32 / n as f32;
            std::array::from_fn(|q| 0.5 * (2.0 * b[q] + (c[q] - a[q]) * t + (2.0 * a[q] - 5.0 * b[q] + 4.0 * c[q] - d[q]) * t * t + (3.0 * b[q] - a[q] - 3.0 * c[q] + d[q]) * t * t * t))
        }));
    }
    o
}
fn limb(m: &mut MeshBuf, p: &[V3], r0: f32, r1: f32, n: u32, col: [f32; 4]) {
    let b = m.pos.len() as u32;
    let k = p.len();
    let mut s = [1.0f32, 0.0, 0.0];
    for i in 0..k {
        let d = norm3(sub3(p[(i + 1).min(k - 1)], p[i.max(1) - 1]));
        // 앞 마디의 옆방향을 이어받아 껍질이 비틀리거나 잘록해지지 않는다
        let c = s[0] * d[0] + s[1] * d[1] + s[2] * d[2];
        let v = mad(s, d, -c);
        s = if v[0] * v[0] + v[1] * v[1] + v[2] * v[2] < 0.05 { norm3(cross3([0.0, 0.0, 1.0], d)) } else { norm3(v) };
        let u = cross3(d, s);
        // 밑동은 뿌리 쪽으로 서서히 굵어진다
        let up = p[i][1] - p[0][1];
        let r = lerp(r0, r1, i as f32 / (k - 1) as f32) * if r0 > 0.12 { 1.0 + 0.55 * (-up / 0.42).exp() } else { 1.0 };
        for j in 0..=n {
            let (sn, cs) = (j as f32 / n as f32 * TAU).sin_cos();
            let nn = [s[0] * cs + u[0] * sn, s[1] * cs + u[1] * sn, s[2] * cs + u[2] * sn];
            m.v(mad(p[i], nn, r), nn, BARK, col);
        }
    }
    for i in 0..k as u32 - 1 {
        for j in 0..n {
            let a = b + i * (n + 1) + j;
            m.idx.extend([a, a + 1, a + n + 2, a, a + n + 2, a + n + 1]);
        }
    }
}
/// 잔가지 그림 한 장: 밑동 q에서 d 방향으로 자라고, 가운데가 살짝 접힌다.
#[allow(clippy::too_many_arguments)]
fn sprig(m: &mut MeshBuf, q: V3, d: V3, up: V3, len: f32, wide: f32, cell: V2, fold: bool, c: V3, col: [f32; 4]) {
    let d = norm3(d);
    let s = norm3(cross3(d, up));
    let n = cross3(s, d);
    let b = m.pos.len() as u32;
    let xs: &[f32] = if fold { &[-1.0, 0.0, 1.0] } else { &[-1.0, 1.0] };
    for (t, v) in [(0.0f32, 1.0f32), (1.0, 0.0)] {
        for x in xs {
            let lift = if fold { (1.0 - x.abs()) * wide * 0.16 } else { 0.0 };
            let p = mad(mad(mad(q, d, t * len), s, x * wide * 0.5), n, lift);
            let nr = norm3(mad(sub3(p, c), n, 0.6));
            m.v(p, nr, [(cell[0] + 0.004 + (x * 0.5 + 0.5) * 0.992) * 0.25, (cell[1] + 0.004 + v * 0.992) * 0.5], col);
        }
    }
    let k = xs.len() as u32;
    for i in 0..k - 1 {
        m.idx.extend([b + i, b + i + 1, b + i + 1 + k, b + i, b + i + 1 + k, b + i + k]);
    }
}

/// lod 0 가까이, 1 중간, 2 숲에 묻힌 나무.
pub fn grow(kind: usize, variant: u32, lod: u8) -> MeshBuf {
    let mut m = MeshBuf::default();
    let mut g = Rng::new(kind as u64 * 977 + variant as u64 * 31 + 5);
    let s = &SHAPES[kind];
    let h = HEIGHT;
    let seed = g.f();
    let tint = |up: f32, bright: f32| [(kind as f32 + 0.35) / 4.0, bright, up, seed];
    let bark = [(kind as f32 + 0.15) / 4.0, 1.0, 0.5, seed];
    // 줄기: 조금씩 휜다. 소나무는 더 굽는다
    let sway = if kind == 3 { 0.55 } else { 0.18 };
    let mut trunk = vec![[0.0, -0.35, 0.0]];
    let (mut x, mut z, mut v) = (0.0f32, 0.0f32, [0.0f32; 2]);
    let steps = if lod == 2 { 3 } else { 7 };
    let topk = if kind == 0 || kind == 1 { 0.74 } else { 0.94 };
    for i in 1..=steps {
        // 한 번 기운 쪽으로 얼마쯤 더 가다가 돌아온다
        v = [v[0] * 0.55 + g.range(-1.0, 1.0) * sway * 0.75, v[1] * 0.55 + g.range(-1.0, 1.0) * sway * 0.75];
        (x, z) = (x + v[0], z + v[1]);
        trunk.push([x, h * topk * i as f32 / steps as f32, z]);
    }
    // 굽이는 둥글게, 밑동 가까이는 촘촘히
    let mut trunk = curve(&trunk, [5, 2, 1][lod as usize]);
    if lod == 0 {
        let (a, b) = (trunk[0], trunk[1]);
        trunk.splice(0..1, [0.0f32, 0.32, 0.62].map(|t| std::array::from_fn(|q| lerp(a[q], b[q], t))));
    }
    let trunk = trunk;
    let at = |t: f32| -> V3 {
        let y = t * h;
        let i = trunk.partition_point(|p| p[1] < y).clamp(1, trunk.len() - 1);
        let (a, b) = (trunk[i - 1], trunk[i]);
        let k = ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0);
        [lerp(a[0], b[0], k), lerp(a[1], b[1], k), lerp(a[2], b[2], k)]
    };
    let (tn, bn) = [(14, 7), (7, 4), (3, 3)][lod as usize];
    limb(&mut m, &trunk, s.trunk, s.trunk * 0.22, tn, bark);
    let center = [x * 0.5, h * (s.first + 1.0) * 0.5, z * 0.5];
    if lod == 2 {
        // 숲 속 나무: 한 그루를 통째로 그린 그림 석 장을 어긋나게 세우고, 위에서 보이는 우듬지를 볼록하게 덮는다
        let cell = [[3.0, 1.0], [3.0, 1.0], [1.0, 1.0], [2.0, 1.0]][kind];
        let half = [4.0, 3.9, 3.5, 3.9][kind] * g.range(0.88, 1.12);
        let turn = g.f() * PI;
        let deep = |p: V3| (0.42 + 0.30 * (p[0].hypot(p[2]) / half).min(1.0) + 0.34 * smoothstep(0.25, 0.95, p[1] / h)).min(1.0);
        for k in 0..3 {
            let (sn, cs) = (turn + k as f32 * PI / 3.0).sin_cos();
            let b = m.pos.len() as u32;
            for (yy, v) in [(-0.1f32, 1.0f32), (h * 0.5, 0.5), (h, 0.0)] {
                for x in [-1.0f32, 1.0] {
                    let p = [cs * x * half, yy, sn * x * half];
                    let n = norm3([p[0], (yy - h * 0.45) * 1.1 + 1.0, p[2]]);
                    m.v(p, n, [(cell[0] + 0.004 + (x * 0.5 + 0.5) * 0.992) * 0.25, (cell[1] + 0.004 + v * 0.992) * 0.5], tint((yy / h).clamp(0.0, 1.0), deep(p)));
                }
            }
            m.idx.extend([b, b + 1, b + 3, b, b + 3, b + 2, b + 2, b + 3, b + 5, b + 2, b + 5, b + 4]);
        }
        // 우듬지: 그림에서 줄기 위쪽만 오려, 제각각 기울어진 넉 장으로 울퉁불퉁하게 덮는다
        for k in 0..4 {
            let a = turn + k as f32 * 1.571 + g.range(-0.3, 0.3);
            let (out, side) = ([a.cos(), a.sin()], [-a.sin(), a.cos()]);
            let (r, w) = (half * g.range(0.26, 0.42), half * g.range(0.52, 0.72));
            let (y, tilt) = (h * g.range(0.74, 0.90), g.range(0.35, 0.75));
            let flip = if g.f() < 0.5 { 1.0 } else { -1.0 };
            let b = m.pos.len() as u32;
            for (i, j) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let o = r + i * w * tilt.cos();
                let p = [out[0] * o + side[0] * j * w, y - i * w * tilt.sin(), out[1] * o + side[1] * j * w];
                let v = lerp(0.04, 0.66, i * 0.5 + 0.5);
                m.v(p, norm3([out[0] * (0.7 + 0.5 * i) + side[0] * j * 0.6, 1.3, out[1] * (0.7 + 0.5 * i) + side[1] * j * 0.6]), [(cell[0] + 0.02 + (j * flip * 0.5 + 0.5) * 0.96) * 0.25, (cell[1] + v) * 0.5], tint(0.9 - 0.2 * i, 0.96 - 0.14 * i));
            }
            m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        // 가장자리에 삐져나온 잎 뭉치
        let cell = if kind == 3 { [2.0, 0.0] } else { [3.0, 0.0] };
        for i in 0..7 {
            let a = turn + i as f32 * 2.399;
            let up = g.range(0.42, 0.82);
            let r = half * (1.0 - (up - 0.5).abs() * 1.1) * 0.42;
            let q = [a.cos() * r, h * up, a.sin() * r];
            let dir = norm3([a.cos(), g.range(0.1, 0.7), a.sin()]);
            let l = g.range(2.1, 2.7);
            sprig(&mut m, q, dir, [g.range(-0.7, 0.7), 1.0, g.range(-0.7, 0.7)], l, l, cell, false, center, tint(up, 0.92));
        }
        return m;
    }
    // 수관의 반지름: 높이 t(0 첫 가지 ~ 1 꼭대기)
    let crown = |t: f32| match kind {
        0 => (0.55 + 0.45 * (t * PI).sin()) * (1.0 - 0.45 * t),
        1 => (0.62 + 0.38 * (t * PI).sin()) * (1.0 - 0.40 * t),
        2 => (0.35 + 0.75 * ((t * 0.92 + 0.10) * PI).sin()) * (1.0 - 0.25 * t),
        _ => 0.55 + 0.5 * ((t * 0.8 + 0.1) * PI).sin(),
    };
    let mut tips: Vec<(V3, V3, f32)> = vec![];
    let mut az = g.f() * TAU;
    for i in 0..s.limbs {
        let t = (i as f32 + g.range(0.1, 0.9)) / s.limbs as f32;
        az += 2.399 + g.range(-0.35, 0.35);
        let y = lerp(s.first, topk - 0.03, t.powf(if kind == 0 || kind == 1 { 1.5 } else { 1.0 }));
        let q = at(y);
        let l = s.spread * crown(t) * g.range(0.82, 1.12);
        let mut e = s.rise + 0.45 * t * if kind == 3 { 0.4 } else { 1.0 } + g.range(-0.12, 0.12);
        let mut p = q;
        let mut pts = vec![q];
        let mut a = az;
        let seg = 5;
        for _ in 0..seg {
            let d = [a.cos() * e.cos(), e.sin(), a.sin() * e.cos()];
            p = mad(p, d, l * 1.12 / seg as f32);
            pts.push(p);
            e -= s.bend / seg as f32 + g.range(-0.08, 0.08);
            a += g.range(-0.14, 0.14);
        }
        let r = (s.trunk * (0.42 - 0.22 * t)).max(0.035) * (l / s.spread).sqrt();
        if lod < 2 {
            limb(&mut m, &curve(&pts, if lod == 0 { 2 } else { 1 }), r, r * 0.25, bn, bark);
        }
        for (j, w) in pts.windows(2).enumerate().skip(1) {
            let d = norm3(sub3(w[1], w[0]));
            tips.push((w[1], d, (j + 1) as f32 / seg as f32));
            // 곁가지
            for sd in [-1.0f32, 1.0] {
                let sb = az + sd * g.range(0.6, 1.15);
                let ee = e.max(-0.1) + g.range(-0.15, 0.55);
                let dd = [sb.cos() * ee.cos(), ee.sin(), sb.sin() * ee.cos()];
                let ll = l * g.range(0.22, 0.38);
                let q2 = mad(w[0], dd, ll);
                if lod == 0 {
                    limb(&mut m, &[w[0], mad(mad(w[0], dd, ll * 0.5), [0.0, 1.0, 0.0], 0.05), q2], r * 0.42, 0.012, 3, bark);
                }
                tips.push((mad(w[0], dd, ll * 0.45), dd, (j as f32 + 0.6) / seg as f32));
                tips.push((q2, dd, (j + 1) as f32 / seg as f32));
            }
        }
    }
    tips.push((*trunk.last().unwrap(), [0.0, 1.0, 0.0], 1.0));
    let deep = |p: V3| {
        let r = ((p[0] - center[0]).hypot(p[2] - center[2]) / s.spread).min(1.0);
        let up = ((p[1] / h - s.first) / (1.0 - s.first)).clamp(0.0, 1.0);
        (up, (0.44 + 0.38 * r + 0.24 * up).min(1.0))
    };
    if lod == 0 {
        let cell = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [2.0, 0.0]][kind];
        for (q, d, k) in &tips {
            for _ in 0..if kind == 3 { 2 } else if *k > 0.5 { 3 } else { 2 } + (kind == 2) as u32 {
                let dir = norm3([d[0] + g.range(-0.55, 0.55), d[1] + g.range(-0.25, 0.65), d[2] + g.range(-0.55, 0.55)]);
                let up = [g.range(-0.8, 0.8), 1.0, g.range(-0.8, 0.8)];
                let l = g.range(0.95, 1.50) * [1.0, 1.0, 0.86, 0.85][kind];
                let (u, b) = deep(mad(*q, dir, l * 0.5));
                sprig(&mut m, mad(*q, dir, -0.12), dir, up, l, l * 0.98, cell, true, center, tint(u, b));
            }
        }
    } else {
        let n = 92;
        let size = 1.6 * (s.spread / 3.4).max(0.72);
        let cell = if kind == 3 { [2.0, 0.0] } else { [3.0, 0.0] };
        tips.sort_by(|a, b| b.2.total_cmp(&a.2));
        let k = (tips.len() as f32 * 0.7 / n as f32).max(1.0);
        for i in 0..n {
            let (q, d, _) = tips[((i as f32 * k) as usize).min(tips.len() - 1)];
            let out = norm3(sub3(q, center));
            let dir = norm3([d[0] + out[0] * 0.8 + g.range(-0.3, 0.3), d[1] + 0.25 + g.range(-0.3, 0.3), d[2] + out[2] * 0.8 + g.range(-0.3, 0.3)]);
            let (u, b) = deep(q);
            sprig(&mut m, mad(q, dir, -size * 0.55), dir, [g.range(-1.0, 1.0), 0.8, g.range(-1.0, 1.0)], size, size, cell, false, center, tint(u, b));
        }
    }
    m
}
/// 길 이름으로 가로수를 고른다. 종로는 은행나무, 세종대로와 청계천로는 둥근 잎의 큰키나무 길이다 (현장 사진).
pub fn street_kind(name: &str) -> u8 {
    const GINKGO: [&str; 10] = ["종로", "사직로", "율곡로", "새문안로", "우정국로", "을지로", "퇴계로", "대학로", "강남대로", "신촌로"];
    const CHERRY: [&str; 5] = ["여의서로", "여의동로", "석촌호수로", "윤중로", "남산공원길"];
    if GINKGO.iter().any(|n| name.starts_with(n)) {
        return 2;
    }
    if name.starts_with("세종대로") || name.starts_with("청계천로") {
        return 0;
    }
    if CHERRY.iter().any(|n| name.starts_with(n)) {
        return 1;
    }
    // 나머지는 서울시 가로수 비율(은행 35, 느티·버즘 45, 벚 20)에 맞춰 길마다 한 종
    let h = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    [2, 0, 0, 1, 2, 0, 2, 0, 1, 0][(h % 10) as usize]
}
