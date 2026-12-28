//! 결정적 난수와 작은 벡터 도우미.
pub type V2 = [f32; 2];
pub type V3 = [f32; 3];

/// 같은 입력이면 언제나 같은 값을 주는 난수.
#[derive(Clone)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 32) as u32
    }
    pub fn f(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_u32() as u64 * n.max(1) as u64) >> 32) as u32
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

pub fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn add(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn mul(a: V2, s: f32) -> V2 {
    [a[0] * s, a[1] * s]
}
/// 평면에서 a에서 b로 도는 방향의 크기
pub fn cross(a: V2, b: V2) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}
pub fn dot(a: V2, b: V2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn len(a: V2) -> f32 {
    a[0].hypot(a[1])
}
pub fn norm(a: V2) -> V2 {
    let l = len(a);
    if l > 1e-6 { [a[0] / l, a[1] / l] } else { [1.0, 0.0] }
}
/// 진행 방향의 오른쪽 (x=동, z=남 좌표계).
pub fn right(d: V2) -> V2 {
    [-d[1], d[0]]
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm3(a: V3) -> V3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if l > 1e-9 { [a[0] / l, a[1] / l, a[2] / l] } else { [0.0, 1.0, 0.0] }
}
pub fn add3(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot3(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn mul3(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// 다각형 넓이(부호 있음).
pub fn area(p: &[V2]) -> f32 {
    let mut s = 0.0;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        s += a[0] * b[1] - b[0] * a[1];
    }
    s * 0.5
}
pub fn inside(p: &[V2], q: V2) -> bool {
    let mut c = false;
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[j]);
        if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < (b[0] - a[0]) * (q[1] - a[1]) / (b[1] - a[1]) + a[0] {
            c = !c;
        }
        j = i;
    }
    c
}
/// 선분 위의 가장 가까운 점과 매개변수.
pub fn closest(a: V2, b: V2, q: V2) -> (V2, f32) {
    let d = sub(b, a);
    let t = (dot(sub(q, a), d) / dot(d, d).max(1e-9)).clamp(0.0, 1.0);
    (add(a, mul(d, t)), t)
}

/// 넓이가 가장 작은 회전 사각형: (중심, 긴 축 방향, 반길이, 반너비).
pub fn obb(p: &[V2]) -> (V2, V2, f32, f32) {
    let mut best = (f32::MAX, [0.0; 2], [1.0, 0.0], 0.0, 0.0);
    for i in 0..p.len() {
        let d = sub(p[(i + 1) % p.len()], p[i]);
        if len(d) < 0.5 {
            continue;
        }
        let d = norm(d);
        let n = right(d);
        let (mut a0, mut a1, mut b0, mut b1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for q in p {
            let (u, v) = (dot(*q, d), dot(*q, n));
            a0 = a0.min(u);
            a1 = a1.max(u);
            b0 = b0.min(v);
            b1 = b1.max(v);
        }
        let ar = (a1 - a0) * (b1 - b0);
        if ar < best.0 {
            let c = add(mul(d, (a0 + a1) * 0.5), mul(n, (b0 + b1) * 0.5));
            best = (ar, c, d, (a1 - a0) * 0.5, (b1 - b0) * 0.5);
        }
    }
    if best.4 > best.3 { (best.1, right(best.2), best.4, best.3) } else { (best.1, best.2, best.3, best.4) }
}
