//! 세워 둔 차. 골목 가장자리, 아파트 단지 안길의 직각 주차, 주차장의 줄.
//! 자리는 모두 규칙으로 정한다: 차도와 보도, 건물과 담, 풀밭을 피해 차 한 대가 온전히 들어가는 곳에만 세운다.
use crate::{data::*, props::*, roads::*, util::*};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub at: V3,
    /// 차 앞이 보는 쪽
    pub dir: V2,
    /// 앞이 들린 만큼 (라디안)
    pub pitch: f32,
    /// 0 세단 1 SUV 2 경차 4 승합 5 짐차 (seoul-sim의 Kind 차례)
    pub kind: u8,
    pub look: u32,
}
/// 반길이와 반너비
pub fn size(kind: u8) -> V2 {
    match kind {
        1 => [2.33, 0.95],
        2 => [1.80, 0.80],
        4 => [2.60, 0.97],
        5 => [2.47, 0.88],
        _ => [2.42, 0.94],
    }
}

/// 한국 거리의 차 색(0~255): 흰색·검정·회색이 대부분
pub fn paint(kind: u8, look: u32) -> [u16; 3] {
    let r = (look % 1000) as f32 / 1000.0;
    let pick = |l: &[(f32, [u16; 3])]| {
        let mut a = r;
        for (w, c) in l {
            a -= w;
            if a <= 0.0 {
                return *c;
            }
        }
        l[0].1
    };
    match kind {
        3 => pick(&[(0.52, [222, 116, 38]), (0.24, [196, 198, 200]), (0.14, [236, 237, 236]), (0.10, [24, 25, 28])]),
        6 => pick(&[(0.52, [38, 88, 160]), (0.36, [80, 138, 66]), (0.08, [200, 34, 36]), (0.04, [250, 190, 10])]),
        5 => pick(&[(0.46, [40, 70, 124]), (0.46, [228, 229, 227]), (0.08, [120, 124, 128])]),
        4 => pick(&[(0.50, [234, 235, 234]), (0.25, [30, 31, 34]), (0.25, [140, 144, 148])]),
        7 => pick(&[(0.40, [30, 200, 192]), (0.32, [226, 24, 28]), (0.12, [250, 200, 0]), (0.16, [28, 30, 32])]),
        8 => pick(&[(0.4, [198, 40, 28]), (0.3, [236, 236, 234]), (0.3, [238, 190, 30])]),
        _ => pick(&[(0.34, [236, 237, 236]), (0.22, [18, 19, 22]), (0.18, [112, 116, 122]), (0.10, [168, 172, 176]), (0.06, [34, 56, 104]), (0.04, [140, 24, 28]), (0.03, [92, 70, 52]), (0.03, [40, 74, 62])]),
    }
}

struct Lot<'a, 'b> {
    c: &'a Ctx<'b>,
    /// 길이 만나는 점 (골목보다 큰 길이 낀 곳)
    cross: Vec<V2>,
    /// 16 m 칸마다 걸치는 건물과 담
    near: HashMap<(i32, i32), Vec<u32>>,
    walls: usize,
}
const G: f32 = 16.0;
impl<'a, 'b> Lot<'a, 'b> {
    fn new(c: &'a Ctx<'b>) -> Self {
        let mut near: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        let walls = c.t.buildings.len();
        let mut add_ = |a: V2, b: V2, i: usize| {
            let f = |v: f32| (v / G).floor() as i32;
            for x in f(a[0] - 0.6)..=f(b[0] + 0.6) {
                for z in f(a[1] - 0.6)..=f(b[1] + 0.6) {
                    near.entry((x, z)).or_default().push(i as u32);
                }
            }
        };
        for (i, b) in c.t.buildings.iter().enumerate().filter(|(_, b)| b.kind != 12 && b.lift < 2.2) {
            let (a, b) = crate::collide::bounds(&b.pts);
            add_(a, b, i);
        }
        for (i, f) in c.t.walls.iter().enumerate() {
            let (a, b) = crate::collide::bounds(&[f.a, f.b]);
            add_(a, b, walls + i);
        }
        // 두 길 이상이 만나는 끝점
        let mut ends: HashMap<(i32, i32), (V2, u32)> = HashMap::new();
        for e in c.t.edges.iter().filter(|e| e.k <= 6 && !e.low()) {
            for p in [e.pts[0], e.pts[e.pts.len() - 1]] {
                let v = ends.entry(((p[0] * 2.0) as i32, (p[2] * 2.0) as i32)).or_insert(([p[0], p[2]], 0));
                v.1 += 1;
            }
        }
        let cross = ends.into_values().filter(|v| v.1 > 1).map(|v| v.0).collect();
        Self { c, cross, near, walls }
    }
    fn open(&self, p: V2) -> bool {
        if !self.c.inside(p) {
            return false;
        }
        let v = self.c.t.cover_at(p[0], p[1]);
        // 지표 칸은 2 m라서 찻길 옆 칸도 차도로 적혀 있다: 찻길인지는 실제 가장자리에서 잰다
        if v & 128 != 0 || v & 32 == 0 && !matches!(v & 31, 0 | 6 | 7 | 8 | 11 | 12) || self.c.kerb(p) < 0.12 {
            return false;
        }
        if v & 32 != 0 && self.c.t.sidewalks.iter().any(|q| crate::collide::in_poly(q, p)) {
            return false;
        }
        self.near.get(&((p[0] / G).floor() as i32, (p[1] / G).floor() as i32)).is_none_or(|l| {
            l.iter().all(|i| match (*i as usize).checked_sub(self.walls) {
                None => {
                    let b = &self.c.t.buildings[*i as usize].pts;
                    !inside(b, p) && (0..b.len()).all(|k| len(sub(closest(b[k], b[(k + 1) % b.len()], p).0, p)) > 0.35)
                }
                Some(k) => len(sub(closest(self.c.t.walls[k].a, self.c.t.walls[k].b, p).0, p)) > 0.5,
            })
        })
    }
    /// 가운데 m, 방향 d의 네모(반길이 hx, 반너비 hz)가 온전히 비었는지
    fn fits(&self, m: V2, d: V2, hx: f32, hz: f32) -> bool {
        let r = right(d);
        self.open(m)
            && self.cross.iter().all(|q| len(sub(*q, m)) > 9.5)
            && [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().all(|i| [-1.0f32, 1.0].iter().all(|j| self.open(add(m, add(mul(d, i * hx), mul(r, j * hz))))))
            && [-1.4f32, 1.4].iter().all(|k| self.c.free(add(m, mul(d, *k)), 0.95))
    }
}
pub fn line(m: &mut PropMesh, c: &Ctx, a: V2, b: V2) {
    let d = norm(sub(b, a));
    let r = mul(right(d), 0.05);
    let l = len(sub(b, a));
    let n = (l / 0.65).ceil().max(1.0) as usize;
    let col = [0.60, 0.60, 0.58, 0.0];
    let base = m.solid.pos.len() as u32;
    for i in 0..=n {
        let p = lerp2(a, b, i as f32 / n as f32);
        let y = c.y(p) + 0.032;
        for q in [sub(p, r), add(p, r)] {
            m.solid.v([q[0], y, q[1]], [0.0, 1.0, 0.0], [0.0, 0.0], col);
        }
    }
    for i in 0..n as u32 {
        let k = base + i * 2;
        m.solid.idx.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
    }
}
fn lerp2(a: V2, b: V2, t: f32) -> V2 {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]
}
/// 차 한 대를 세운다. nose=1이면 d쪽을 본다
pub fn stand(m: &mut PropMesh, c: &Ctx, p: V2, d: V2, work: bool, detail: bool, rng: &mut Rng) {
    let k = rng.f();
    let kind = match k {
        k if k < 0.38 => 0,
        k if k < 0.74 => 1,
        k if k < 0.88 => 2,
        k if k < if work { 0.92 } else { 0.97 } => 4,
        _ => 5,
    };
    let d = norm(add(d, mul(right(d), rng.range(-0.025, 0.025))));
    let p = add(p, mul(d, rng.range(-0.18, 0.18)));
    let (f, b) = (c.y(add(p, mul(d, 1.4))), c.y(sub(p, mul(d, 1.4))));
    for k in [-1.4f32, 1.4] {
        c.take(add(p, mul(d, k)), 1.0);
    }
    let v = Car { at: [p[0], (f + b) * 0.5 + 0.02, p[1]], dir: d, pitch: ((f - b) / 2.8).atan(), kind, look: rng.below(1 << 30) };
    if detail {
        m.cars.push(v);
        return;
    }
    // 멀리서는 상자 두 개: 차체와 유리 지붕
    let col = paint(kind, v.look).map(|c| (c as f32 / 255.0).powf(2.2));
    let ([hl, hw], c4) = (size(kind), [col[0], col[1], col[2], 0.0]);
    m.block([v.at[0], v.at[1] + 0.25, v.at[2]], d, hl, hw, 0.62, c4);
    let cab = if kind >= 4 { add(p, mul(d, 0.4)) } else { add(p, mul(d, -0.25)) };
    m.block2([cab[0], v.at[1] + 0.87, cab[1]], d, hl * if kind >= 4 { 0.70 } else { 0.52 }, hw * 0.86, if kind >= 4 { 0.95 } else { 0.58 }, [0.03, 0.035, 0.04, 0.0], c4, false);
}

pub fn build(c: &Ctx, m: &mut PropMesh, detail: bool) {
    let lot = Lot::new(c);
    let mut rng = Rng::new((c.t.tx as i64 * 15_485_863 + c.t.tz as i64 * 32_452_843) as u64 ^ 0x5eed);
    let homes: Vec<V2> = c.t.buildings.iter().filter(|b| b.kind == 3 && b.height > 14.0).map(|b| b.pts[0]).collect();
    yards(&lot, m, &mut rng, detail);
    for e in &c.t.edges {
        if !(6..=7).contains(&e.k) || e.bridge() || e.tunnel() || e.low() || e.width < 2.6 {
            continue;
        }
        let rb = ribbon(c.w, c.o, e, 6.0);
        if rb.len() < 2 {
            continue;
        }
        let total = rb[rb.len() - 1].s;
        let at = |s: f32| {
            let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
            let (a, b) = (rb[i - 1], rb[i]);
            (lerp2(a.p, b.p, ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0)), norm(sub(b.p, a.p)), a.on_ground && b.on_ground)
        };
        // 급하게 굽는 자리: 앞뒤 7 m의 방향이 이만큼 다르면 세우지 않는다
        let bend = |s: f32| dot(at((s - 7.0).max(0.0)).1, at((s + 7.0).min(total)).1) < 0.94;
        for side in [1.0f32, -1.0] {
            let mut s = e.trim[0] + 9.0 + rng.f() * 4.0;
            // 몇 칸을 이어 그리다가 한두 칸 쉰다
            let mut run = 3 + rng.below(9) as i32;
            while s < total - e.trim[1] - 9.0 {
                let (p, d, ground) = at(s);
                let half = crate::roads::half_at(&rb, s);
                if !ground || bend(s) || half < 1.4 {
                    s += 6.0;
                    continue;
                }
                let n = mul(right(d), side);
                let flat = near_home(&homes, p);
                // 단지 안길과 넓은 앞마당: 길에 직각으로
                let q = add(p, mul(n, half + 0.45 + 2.5));
                if (flat || e.k == 7) && run > 0 && lot.fits(q, n, 2.5, 1.2) {
                    let r = right(n);
                    if detail {
                        for k in [-1.25f32, 1.25] {
                            line(m, c, add(q, add(mul(n, -2.5), mul(r, k))), add(q, add(mul(n, 2.5), mul(r, k))));
                        }
                    }
                    if rng.f() < if flat { 0.80 } else { 0.55 } {
                        stand(m, c, q, if rng.f() < 0.66 { n } else { mul(n, -1.0) }, false, detail, &mut rng);
                    } else {
                        // 빈칸에도 다른 것은 놓지 않는다
                        c.take(q, 1.0);
                    }
                    s += 2.5;
                    run -= 1;
                    continue;
                }
                if run <= 0 {
                    run = 3 + rng.below(9) as i32;
                    s += 3.2;
                    continue;
                }
                // 골목: 벽을 따라 나란히
                let q = add(p, mul(n, half + 0.28 + 0.97));
                if rng.f() < if flat { 0.65 } else { 0.55 } && lot.fits(q, d, 2.5, 0.95) && (!c.shops(q) || rng.f() < 0.30) {
                    stand(m, c, q, mul(d, if rng.f() < 0.8 { side } else { -side }), e.k == 6, detail, &mut rng);
                    s += 5.7;
                } else {
                    s += 2.8;
                }
            }
        }
    }
}
fn near_home(l: &[V2], p: V2) -> bool {
    l.iter().any(|q| len(sub(*q, p)) < 75.0)
}

/// 지도에 주차장으로 적힌 땅: 긴 쪽을 따라 두 줄씩 마주 세운다.
fn yards(lot: &Lot, m: &mut PropMesh, rng: &mut Rng, detail: bool) {
    let c = lot.c;
    let n = COVER;
    let is = |i: usize| c.t.cover[i] & 31 == 8 && c.t.cover[i] & (128 | 32) == 0;
    let mut seen = vec![false; n * n];
    for i0 in 0..n * n {
        if seen[i0] || !is(i0) {
            continue;
        }
        let (mut stack, mut list) = (vec![i0], vec![]);
        seen[i0] = true;
        while let Some(i) = stack.pop() {
            list.push([(i % n) as f32 * 2.0 + 1.0, (i / n) as f32 * 2.0 + 1.0]);
            let (x, z) = (i % n, i / n);
            for j in [(x > 0).then(|| i - 1), (x + 1 < n).then_some(i + 1), (z > 0).then(|| i - n), (z + 1 < n).then_some(i + n)].into_iter().flatten() {
                if !seen[j] && is(j) {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        if list.len() < 30 {
            continue;
        }
        // 가장 잘 감싸는 네모의 방향 (5도마다)
        let span = |a: f32| {
            let d = [a.cos(), a.sin()];
            let r = right(d);
            list.iter().fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN], |v, p| [v[0].min(dot(*p, d)), v[1].max(dot(*p, d)), v[2].min(dot(*p, r)), v[3].max(dot(*p, r))])
        };
        let area = |v: [f32; 4]| (v[1] - v[0]) * (v[3] - v[2]);
        let mut a = (0..18).map(|k| k as f32 * std::f32::consts::PI / 36.0).min_by(|x, y| area(span(*x)).total_cmp(&area(span(*y)))).unwrap();
        if span(a)[1] - span(a)[0] < span(a)[3] - span(a)[2] {
            a += std::f32::consts::FRAC_PI_2;
        }
        let v = span(a);
        let d = [a.cos(), a.sin()];
        let r = right(d);
        // 차 5 m, 통로 6 m, 차 5 m가 한 묶음 (등을 맞댄 줄)
        let mut z = v[2] + 3.0;
        let mut row = 0;
        while z < v[3] - 2.0 {
            let mut x = v[0] + 1.6;
            while x < v[1] - 1.2 {
                let q = add(mul(d, x), mul(r, z));
                if lot.fits(q, r, 2.4, 1.15) {
                    if detail {
                        for k in [-1.25f32, 1.25] {
                            line(m, c, add(q, add(mul(r, -2.5), mul(d, k))), add(q, add(mul(r, 2.5), mul(d, k))));
                        }
                    }
                    if rng.f() < 0.66 {
                        stand(m, c, q, if (rng.f() < 0.75) == (row % 2 == 0) { mul(r, -1.0) } else { r }, false, detail, rng);
                    }
                }
                x += 2.5;
            }
            z += if row % 2 == 0 { 11.2 } else { 5.1 };
            row += 1;
        }
    }
}
