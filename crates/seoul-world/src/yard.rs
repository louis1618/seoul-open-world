//! 집 앞: 필로티 주차장, 공동현관, 담장과 대문. 지도에는 없는 것이라 집의 종류와 길까지의 거리에 맞춰 규칙으로 놓는다.
use crate::{data::*, parked, props::*, util::*};
use std::collections::HashMap;

/// 필로티 층의 천장 높이 (m)
pub const OPEN: f32 = 2.62;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Front {
    /// 1층이 기둥뿐인 빌라. half=앞면 반길이, deep=깊이
    Piloti,
    /// 빌라의 공동현관
    Hall,
    /// 길에 바로 붙은 집의 문
    Door,
    /// 담에 난 대문. half=대문 폭의 절반
    Gate,
}
#[derive(Clone, Debug)]
pub struct Home {
    /// 건물 차례
    pub b: usize,
    pub front: Front,
    /// 문 한가운데와 바깥쪽
    pub at: V2,
    pub out: V2,
    pub half: f32,
    pub deep: f32,
    pub seed: u32,
    /// 마당 나무 자리
    pub tree: Option<V2>,
    /// 필로티 기둥 자리 (u, o). 건물 바깥이나 차도에 걸리는 것은 뺀다
    pub posts: Vec<V2>,
    /// 필로티 계단실이 놓인 쪽 (-1 0 1)
    pub side: f32,
    /// 필로티 뒤쪽을 막은 담벼락이 있는지
    pub back: bool,
}
impl Home {
    /// 바깥에서 볼 때 오른쪽
    pub fn right(&self) -> V2 {
        [self.out[1], -self.out[0]]
    }
    pub fn p(&self, u: f32, o: f32) -> V2 {
        let r = self.right();
        [self.at[0] + r[0] * u + self.out[0] * o, self.at[1] + r[1] * u + self.out[1] * o]
    }
    fn f(&self, k: u32) -> f32 {
        Rng::new((self.seed as u64) << 8 ^ k as u64).f()
    }
    /// 필로티 안쪽의 계단실: 가운데(u)와 앞면 깊이(o), 반너비와 반깊이
    pub fn core(&self) -> [f32; 4] {
        [self.side * (self.half - 1.9).max(0.0) * 0.92, -(self.deep * 0.30).clamp(0.9, 2.6), 1.45, (self.deep * 0.5 - (self.deep * 0.30).clamp(0.9, 2.6) * 0.5).clamp(1.2, 2.6)]
    }
    fn rows(&self) -> Vec<V2> {
        let n = (self.half * 2.0 / 5.4).round().max(1.0) as i32;
        let mut l = vec![];
        for i in 0..=n {
            let u = (i as f32 / n as f32 * 2.0 - 1.0) * (self.half - 0.32);
            l.push([u, -0.34]);
            l.push([u, -self.deep + 0.34]);
        }
        l
    }
}

struct Near<'a> {
    t: &'a TileData,
    cell: HashMap<(i32, i32), Vec<u32>>,
}
impl<'a> Near<'a> {
    fn new(t: &'a TileData) -> Self {
        let mut cell: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, b) in t.buildings.iter().enumerate().filter(|(_, b)| b.kind != 12 && b.lift < 2.2) {
            let (a, z) = crate::collide::bounds(&b.pts);
            for x in (a[0] / 16.0).floor() as i32..=(z[0] / 16.0).floor() as i32 {
                for y in (a[1] / 16.0).floor() as i32..=(z[1] / 16.0).floor() as i32 {
                    cell.entry((x, y)).or_default().push(i as u32);
                }
            }
        }
        Self { t, cell }
    }
    /// 이 점을 품은 건물
    fn hit(&self, p: V2) -> Option<usize> {
        self.cell.get(&((p[0] / 16.0).floor() as i32, (p[1] / 16.0).floor() as i32))?.iter().map(|i| *i as usize).find(|i| inside(&self.t.buildings[*i].pts, p))
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Stop {
    Free,
    Road,
    House(usize),
    Edge,
}

/// 집마다 앞을 정하고 담을 세운다. 필로티 밑은 주차장 바닥으로 바꾼다.
pub fn plan(w: &World, t: &mut TileData) {
    let (mut homes, mut fences, mut open): (Vec<Home>, Vec<Fence>, Vec<usize>) = (vec![], vec![], vec![]);
    {
        let c = Ctx::new(w, t, true);
        let near = Near::new(t);
        let march = |p: V2, n: V2, own: usize, max: f32| {
            let mut s = 0.15;
            while s < max {
                let q = add(p, mul(n, s));
                if !c.inside(q) {
                    return (s, Stop::Edge);
                }
                if let Some(i) = near.hit(q).filter(|i| *i != own) {
                    return (s, Stop::House(i));
                }
                if c.kerb(q) < 0.0 {
                    return (s, Stop::Road);
                }
                s += 0.25;
            }
            (max, Stop::Free)
        };
        for (i, b) in t.buildings.iter().enumerate() {
            if !matches!(b.kind, 1 | 2) || b.hero || b.lift > 0.1 || !b.shops.is_empty() || b.height < 2.6 || b.height > 26.0 || b.pts.len() < 3 {
                continue;
            }
            let seed = (b.pts[0][0] * 32.0) as i32 as u32 ^ ((b.pts[0][1] * 32.0) as i32 as u32).rotate_left(13) ^ (b.seed as u32) << 24;
            let mut rng = Rng::new(seed as u64 ^ 0x484F_4D45);
            // 길을 보는 벽
            let mut best: Option<(f32, V2, V2, f32, f32, Stop)> = None;
            for q in crate::city::walls(&b.pts).filter(|q| q.len > 2.4) {
                let mid = mul(add(q.l, q.r), 0.5);
                let (g, s) = march(mid, q.out, i, 9.0);
                let score = match s { Stop::Road => g, Stop::Free => 16.0, Stop::House(_) => 40.0 - g, Stop::Edge => 60.0 } + (5.0 - q.len).max(0.0) - q.len.min(14.0) * 0.06;
                if best.is_none_or(|v| score < v.0) {
                    best = Some((score, mid, q.out, q.len, g, s));
                }
            }
            let Some((_, mid, out, wide, gap, what)) = best else { continue };
            if matches!(what, Stop::House(_) if gap < 1.4) || what == Stop::Edge && gap < 1.0 {
                continue;
            }
            let r = [out[1], -out[0]];
            let run = b.pts.iter().map(|p| dot(sub(*p, mid), r)).fold([f32::MAX, f32::MIN], |a, v| [a[0].min(v), a[1].max(v)]);
            let deep = -b.pts.iter().map(|p| dot(sub(*p, mid), out)).fold(f32::MAX, f32::min);
            let fill = area(&b.pts).abs() / ((run[1] - run[0]) * deep).max(1.0);
            let front = |front: Front, at: V2, half: f32, deep: f32| Home { b: i, front, at, out, half, deep, seed, tree: None, posts: vec![], side: 0.0, back: false };
            if b.kind == 1 && (3..=7).contains(&b.floors) && b.height > 8.0 && what == Stop::Road && gap < 6.5 && wide > 6.8 && deep > 6.8 && fill > 0.86 && b.base - b.low < 1.1 && rng.f() < 0.56 {
                let mut h = front(Front::Piloti, add(mid, mul(r, (run[0] + run[1]) * 0.5)), (run[1] - run[0]) * 0.5, deep);
                let clear = |h: &Home, u: f32, o: f32| { let p = h.p(u, o); inside(&b.pts, p) && c.kerb(p) > 0.3 };
                h.posts = h.rows().into_iter().filter(|q| clear(&h, q[0], q[1])).collect();
                let k = (h.f(1) * 2.999) as usize;
                let side = (0..3).map(|i| [-1.0f32, 0.0, 1.0][(k + i) % 3]).find(|s| {
                    h.side = *s;
                    let [cu, co, hu, ho] = h.core();
                    [-1.0f32, 1.0].iter().all(|a| [0.0f32, -2.0].iter().all(|z| clear(&h, cu + a * (hu + 0.1), co + z * ho)))
                });
                // 계단실과 겹치는 기둥은 세우지 않는다 (그림과 부딪힘이 같은 목록을 쓴다)
                let [cu, co, chu, cho] = h.core();
                h.posts.retain(|q| (q[0] - cu).abs() >= chu + 0.3 || (q[1] - (co - cho)).abs() >= cho + 0.3);
                h.back = h.f(21) < 0.6 && [-1.0f32, -0.5, 0.0, 0.5, 1.0].iter().all(|k| clear(&h, k * (h.half - 0.3), 0.25 - h.deep));
                if side.is_some() && h.posts.len() >= 4 {
                    homes.push(h);
                    open.push(i);
                    continue;
                }
            }
            // 담장: 집을 감싼 네모의 네 면에서 바깥으로 얼마나 비었는지 잰다
            let fenced = b.kind == 2 && fill > 0.70 && rng.f() < 0.86 || b.kind == 1 && fill > 0.80 && rng.f() < 0.22;
            let mid = add(mid, mul(r, (rng.f() - 0.5) * (wide - 3.4).max(0.0)));
            if !fenced {
                homes.push(front(if b.kind == 1 { Front::Hall } else { Front::Door }, mid, 0.5, deep));
                continue;
            }
            let k0 = mul(add(mid, mul(r, dot(sub(mul(add(b.pts[0], b.pts[b.pts.len() / 2]), 0.5), mid), r))), 1.0);
            let c0 = add(add(mid, mul(r, dot(sub(k0, mid), r) * 0.0)), mul(r, 0.0));
            let u0 = b.pts.iter().map(|p| dot(sub(*p, c0), r)).fold([f32::MAX, f32::MIN], |a, v| [a[0].min(v), a[1].max(v)]);
            let q = |u: f32, o: f32| add(c0, add(mul(r, u), mul(out, o)));
            // 0 앞 1 오른쪽 2 뒤 3 왼쪽
            let side = [(out, [u0[0], 0.0], [u0[1], 0.0]), (r, [u0[1], 0.0], [u0[1], -deep]), (mul(out, -1.0), [u0[1], -deep], [u0[0], -deep]), (mul(r, -1.0), [u0[0], -deep], [u0[0], 0.0])];
            let mut g = [0.0f32; 4];
            let mut skip = [false; 4];
            for (k, (n, a, z)) in side.iter().enumerate() {
                let mut v = 2.0 + rng.f() * 2.4;
                let mut s = Stop::Free;
                for f in [0.02f32, 0.25, 0.5, 0.75, 0.98] {
                    let p = q(lerp(a[0], z[0], f), lerp(a[1], z[1], f));
                    let (x, h) = march(p, *n, i, 7.0);
                    let x = match h { Stop::Road => x - 0.36, Stop::House(_) => x * 0.5 - 0.02, Stop::Edge => x - 0.4, Stop::Free => 9.0 };
                    if x < v {
                        (v, s) = (x, h);
                    }
                }
                g[k] = if v < 0.62 { 0.0 } else { v.min(4.6) };
                // 이웃과 맞닿은 담은 하나만 세운다
                skip[k] = g[k] == 0.0 || matches!(s, Stop::House(j) if j < i && t.buildings[j].kind == 2);
            }
            let tall = if b.kind == 2 { 1.55 + rng.f() * 0.40 } else { 1.05 + rng.f() * 0.35 };
            let look = 6 + (rng.f() * rng.f() * 2.0 + rng.f() * 1.1) as u8 % 3;
            let has_gate = g[0] > 0.0;
            let gw = if b.kind == 1 { 2.6 } else if rng.f() < 0.45 { 2.1 } else { 1.12 };
            let line = [u0[0] - g[3], u0[1] + g[1]];
            let span = line[1] - line[0];
            let gu = if span < gw + 2.2 { (line[0] + line[1]) * 0.5 } else { let k = if rng.f() < 0.5 { 0.0 } else { 1.0 }; lerp(line[0] + gw * 0.5 + 0.75, line[1] - gw * 0.5 - 0.75, (k * 0.86 + rng.f() * 0.14).clamp(0.0, 1.0)) };
            let clear = |p: V2| c.inside(p) && near.hit(p).is_none() && c.kerb(p) > 0.16;
            let gate_ok = has_gate && span > gw + 1.0 && [-0.5f32, 0.0, 0.5].iter().all(|k| clear(q(gu + gw * k, g[0])));
            let mut s0 = rng.f() * 40.0;
            let mut any = false;
            let corner = [[line[0], g[0]], [line[1], g[0]], [line[1], -deep - g[2]], [line[0], -deep - g[2]]];
            for k in 0..4 {
                let (a, z) = (corner[k], corner[(k + 1) % 4]);
                let l = len(sub(z, a));
                if skip[k] || l < 0.6 {
                    continue;
                }
                let d = mul(sub(z, a), 1.0 / l);
                // 대문 자리는 비운다
                let parts: Vec<[f32; 2]> = if k == 0 && gate_ok { vec![[0.0, gu - gw * 0.5 - 0.40 - line[0]], [gu + gw * 0.5 + 0.40 - line[0], l]] } else { vec![[0.0, l]] };
                for [x0, x1] in parts.into_iter().filter(|v| v[1] - v[0] > 0.25) {
                    let n = ((x1 - x0) / 1.1).ceil() as i32;
                    let at = |i: i32| lerp(x0, x1, i as f32 / n as f32);
                    let good: Vec<bool> = (0..n).map(|i| [0.05f32, 0.5, 0.95].iter().all(|f| { let x = lerp(at(i), at(i + 1), *f); clear(q(a[0] + d[0] * x, a[1] + d[1] * x)) })).collect();
                    let mut i = 0;
                    while i < n {
                        if !good[i as usize] {
                            i += 1;
                            continue;
                        }
                        let mut j = i;
                        while j < n && j - i < 4 && good[j as usize] {
                            j += 1;
                        }
                        let (p, z) = (at(i), at(j));
                        fences.push(Fence { k: look, h: tall, a: q(a[0] + d[0] * p, a[1] + d[1] * p), b: q(a[0] + d[0] * z, a[1] + d[1] * z), s: s0 + p });
                        any = true;
                        i = j;
                    }
                }
                s0 += l;
            }
            let mut h = if gate_ok && any { front(Front::Gate, q(gu, g[0]), gw * 0.5, tall) } else { front(if b.kind == 1 { Front::Hall } else { Front::Door }, mid, 0.5, deep) };
            // 마당이 넉넉한 구석에 나무 한 그루
            let k = (0..4).max_by(|a, b| (g[*a] + g[(*a + 1) % 4]).total_cmp(&(g[*b] + g[(*b + 1) % 4]))).unwrap();
            if any && g[k] > 1.9 && g[(k + 1) % 4] > 1.0 && rng.f() < 0.55 {
                let m = corner[(k + 1) % 4];
                let p = q(m[0] - (m[0] - (u0[0] + u0[1]) * 0.5).signum() * 1.0, m[1] - (m[1] + deep * 0.5).signum() * 1.0);
                h.tree = clear(p).then_some(p);
            }
            homes.push(h);
        }
    }
    for i in open {
        let b = &mut t.buildings[i];
        b.open = OPEN;
        let (lo, hi) = crate::collide::bounds(&b.pts);
        for x in (lo[0] / 2.0) as i32..=(hi[0] / 2.0) as i32 {
            for z in (lo[1] / 2.0) as i32..=(hi[1] / 2.0) as i32 {
                if (0..COVER as i32).contains(&x) && (0..COVER as i32).contains(&z) && inside(&b.pts, [x as f32 * 2.0 + 1.0, z as f32 * 2.0 + 1.0]) {
                    let v = &mut t.cover[z as usize * COVER + x as usize];
                    if *v & 32 == 0 {
                        *v = 8;
                    }
                }
            }
        }
    }
    t.walls.extend(fences);
    t.homes = homes;
}

/// prop.wesl의 재질 갈래
const PAINT: f32 = 0.0;
const GRANITE: f32 = 2.0;
const BRICK: f32 = 3.0;
const TILE_: f32 = 4.0;
const STEEL: f32 = 6.0;
const PANEL: f32 = 7.0;
const CONC: f32 = 9.0;
const GLASS: f32 = 11.0;

struct Kit<'a> {
    m: &'a mut PropMesh,
    h: Home,
    y: f32,
    /// 문에서 차도까지 빈 거리. 차양과 계단은 여기까지만 나온다
    room: f32,
}
impl Kit<'_> {
    fn end(&mut self, from: usize, class: f32, occ: f32) {
        self.m.solid.uv[from..].fill([class, occ]);
    }
    /// 가운데 (u, o), 밑면 y, 반너비, 반깊이, 높이
    #[allow(clippy::too_many_arguments)]
    fn bx(&mut self, u: f32, o: f32, y: f32, hu: f32, ho: f32, h: f32, class: f32, c: [f32; 4]) {
        let (p, r, from) = (self.h.p(u, o), self.h.right(), self.m.solid.pos.len());
        self.m.solid.block2([p[0], self.y + y, p[1]], r, hu, ho, h, c, c, true);
        self.end(from, class, 0.0);
    }
    fn lamp(&mut self, u: f32, o: f32, y: f32, r: f32, warm: f32) {
        let q = |a: f32, b: f32| { let p = self.h.p(u + a * r, o + b * r); [p[0], self.y + y, p[1]] };
        self.m.glow.quad([q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0)], [[0.0; 2]; 4], [1.0, 0.9, warm, 1.0]);
    }
    /// 문 앞 디딤돌. 바닥이 길보다 높은 만큼 계단을 놓는다
    fn steps(&mut self, c: &Ctx, half: f32, o: f32) {
        let g = c.y(self.h.p(0.0, o + 0.9));
        let n = (((self.y - g) / 0.17).ceil() as i32).clamp(1, 7);
        // 차도까지 자리가 모자라면 디딤을 좁혀 가파르게 놓는다
        let tread = ((self.room + 0.12 - o) / n as f32).clamp(0.07, 0.28);
        for i in 0..n {
            let top = -(i as f32) * 0.17 + 0.02;
            self.bx(0.0, o + (tread + 0.04) * 0.5 + i as f32 * tread, top - 0.55, half, (tread + 0.04) * 0.5 + i as f32 * 0.001, 0.55, GRANITE, [0.36, 0.35, 0.33, 0.0]);
        }
    }
    /// 우편함: 스테인리스 상자에 투입구
    fn mail(&mut self, u: f32, o: f32, y: f32, nx: i32, ny: i32) {
        let (w, h) = (nx as f32 * 0.24, ny as f32 * 0.17);
        self.bx(u, o + 0.07, y, w * 0.5 + 0.02, 0.07, h + 0.04, STEEL, [0.50, 0.51, 0.52, 0.85]);
        for i in 0..nx {
            for j in 0..ny {
                let (x, z) = (u - w * 0.5 + 0.24 * (i as f32 + 0.5), y + 0.02 + 0.17 * j as f32);
                self.bx(x, o + 0.146, z + 0.01, 0.112, 0.006, 0.15, STEEL, [0.44, 0.45, 0.46, 0.85]);
                self.bx(x, o + 0.153, z + 0.115, 0.085, 0.002, 0.018, PAINT, [0.01, 0.01, 0.01, 0.0]);
            }
        }
    }
    /// 유리 여닫이문 두 짝
    fn glass_door(&mut self, o: f32, half: f32, h: f32) {
        let al = [[0.09, 0.09, 0.095, 0.7], [0.42, 0.43, 0.44, 0.85], [0.17, 0.12, 0.08, 0.6]][(self.h.seed >> 5) as usize % 3];
        self.bx(0.0, o, 0.0, half, 0.02, h, GLASS, [0.05, 0.055, 0.055, 0.0]);
        for u in [-half, 0.0, half] {
            self.bx(u, o + 0.01, 0.0, if u == 0.0 { 0.055 } else { 0.05 }, 0.045, h, STEEL, al);
        }
        for (y, t) in [(0.0, 0.10), (h - 0.42, 0.06), (h - 0.07, 0.07)] {
            self.bx(0.0, o + 0.01, y, half, 0.045, t, STEEL, al);
        }
        for u in [-0.13f32, 0.13] {
            self.bx(u, o + 0.085, 0.85, 0.014, 0.014, 0.62, STEEL, [0.62, 0.63, 0.64, 1.0]);
        }
    }
    /// 공동현관. canopy=차양을 다는가
    fn hall(&mut self, c: &Ctx, o: f32, canopy: bool) {
        let s = self.h.seed;
        let clad = [([0.30, 0.29, 0.27, 0.0], GRANITE), ([0.085, 0.082, 0.08, 0.0], GRANITE), ([0.40, 0.33, 0.25, 0.0], GRANITE), ([0.42, 0.42, 0.41, 0.0], TILE_)][(s >> 3) as usize % 4];
        for u in [-1.16f32, 1.16] {
            self.bx(u, o + 0.12, -0.4, 0.20, 0.17, 2.98, clad.1, clad.0);
        }
        self.bx(0.0, o + 0.12, 2.34, 0.96, 0.17, 0.24, clad.1, clad.0);
        self.glass_door(o + 0.05, 0.96, 2.34);
        if canopy {
            let col = [[0.46, 0.45, 0.43, 0.0], [0.10, 0.10, 0.105, 0.3], [0.36, 0.25, 0.16, 0.0]][(s >> 7) as usize % 3];
            let d = 0.66f32.min((self.room + 0.25 - o) * 0.5).max(0.20);
            self.bx(0.0, o + d - 0.04, 2.60, 1.62, d, 0.15, if col[3] > 0.0 { PAINT } else { CONC }, col);
            self.bx(0.0, o + d - 0.04, 2.75, 1.66, d + 0.04, 0.035, STEEL, [0.35, 0.36, 0.37, 0.6]);
            self.lamp(0.0, o + d.max(0.34) - 0.04, 2.592, 0.13, 0.75);
            self.steps(c, 1.36, o + 0.28);
        }
        // 인터폰과 우편함
        self.bx(1.16, o + 0.30, 1.22, 0.075, 0.016, 0.24, STEEL, [0.10, 0.10, 0.105, 0.6]);
        self.bx(1.16, o + 0.319, 1.37, 0.05, 0.004, 0.06, PAINT, [0.02, 0.05, 0.07, 0.0]);
        let n = 2 + (s >> 9) as i32 % 2;
        self.mail(if s & 1 == 0 { 1.98 } else { -1.98 }, o, 1.02, 3, n);
    }
    /// 쇠 대문. half=문 폭의 절반
    fn gate(&mut self, half: f32, h: f32, o: f32) {
        let s = self.h.seed;
        let cols = [([0.030, 0.075, 0.048, 0.35], PAINT), ([0.085, 0.036, 0.022, 0.35], PAINT), ([0.034, 0.046, 0.085, 0.35], PAINT), ([0.46, 0.47, 0.48, 0.9], STEEL), ([0.026, 0.026, 0.028, 0.35], PAINT), ([0.23, 0.22, 0.20, 0.3], PAINT)];
        let (c, k) = cols[(s >> 4) as usize % 6];
        let lite = c.map(|v| v * 1.12);
        let n = if half > 0.8 { 2 } else { 1 };
        let lw = half * 2.0 / n as f32;
        for i in 0..n {
            let u = -half + lw * (i as f32 + 0.5);
            self.bx(u, o, 0.05, lw * 0.5 - 0.012, 0.022, h - 0.05, k, c);
            // 눌러 만든 판과 위쪽 창살
            for (y, t) in [(0.16, 0.52), (0.76, 0.52)] {
                self.bx(u, o + 0.03, y, lw * 0.5 - 0.13, 0.012, t, k, lite);
                self.bx(u, o + 0.044, y + 0.09, lw * 0.5 - 0.23, 0.008, t - 0.18, k, c);
            }
            self.bx(u, o + 0.021, 1.36, lw * 0.5 - 0.11, 0.004, h - 1.48, PAINT, [0.004, 0.004, 0.004, 0.0]);
            let m = ((lw - 0.22) / 0.105).round().max(2.0) as i32;
            for j in 0..=m {
                self.bx(u - lw * 0.5 + 0.11 + (lw - 0.22) * j as f32 / m as f32, o + 0.034, 1.36, 0.009, 0.009, h - 1.48, k, lite);
            }
            self.bx(u, o + 0.03, 1.33, lw * 0.5 - 0.02, 0.016, 0.035, k, lite);
            self.bx(u, o + 0.03, h - 0.12, lw * 0.5 - 0.02, 0.016, 0.05, k, lite);
        }
        self.bx(if n == 2 { 0.11 } else { half - 0.12 }, o + 0.06, 0.98, 0.022, 0.035, 0.20, STEEL, [0.62, 0.58, 0.46, 1.0]);
    }
}

/// 가까운 타일: 집마다 문과 대문, 필로티 층을 그린다.
pub fn build(c: &Ctx, m: &mut PropMesh, rng: &mut Rng) {
    for h in &c.t.homes {
        let b = &c.t.buildings[h.b];
        let mut k = Kit { m, h: h.clone(), y: b.base, room: c.lanes.room(h.at, h.out, 2.6) };
        match h.front {
            Front::Hall => {
                k.hall(c, 0.0, true);
                c.take(h.p(0.0, 1.0), 1.6);
            }
            Front::Door => {
                k.gate(0.48, 2.04, 0.04);
                for u in [-0.55f32, 0.55] {
                    k.bx(u, 0.03, -0.1, 0.06, 0.07, 2.24, PAINT, [0.20, 0.19, 0.18, 0.2]);
                }
                k.bx(0.0, 0.03, 2.05, 0.61, 0.07, 0.09, PAINT, [0.20, 0.19, 0.18, 0.2]);
                let d = 0.38f32.min((k.room + 0.25) * 0.5).max(0.16);
                k.bx(0.0, d - 0.02, 2.34, 0.95, d, 0.10, CONC, [0.42, 0.41, 0.39, 0.0]);
                k.lamp(0.0, d.max(0.11) - 0.02, 2.335, 0.09, 0.8);
                k.steps(c, 0.78, 0.06);
                if h.seed & 3 != 0 {
                    k.bx(0.86, 0.06, 1.12, 0.14, 0.06, 0.34, PAINT, if h.seed & 4 == 0 { [0.30, 0.03, 0.025, 0.3] } else { [0.05, 0.05, 0.055, 0.3] });
                }
                c.take(h.p(0.0, 0.7), 1.0);
            }
            Front::Gate => {
                // 대문 앞 땅 높이에 맞춘다
                k.y = c.y(h.p(0.0, 0.0)) + 0.06;
                let look = [(BRICK, [0.30, 0.135, 0.085, 0.0]), (CONC, [0.40, 0.39, 0.36, 0.0]), (GRANITE, [0.36, 0.34, 0.31, 0.0])][(h.seed >> 11) as usize % 3];
                let (half, tall) = (h.half, (h.deep + 0.28).max(1.95));
                for u in [-half - 0.20, half + 0.20] {
                    k.bx(u, 0.0, -0.6, 0.20, 0.20, tall + 0.6, look.0, look.1);
                    k.bx(u, 0.0, tall, 0.25, 0.25, 0.07, CONC, [0.44, 0.43, 0.41, 0.0]);
                }
                let gate_h = if h.half > 1.2 { 1.25 } else { 1.92 };
                if h.half > 1.2 {
                    // 빌라의 낮은 담은 문 없이 드나든다
                } else {
                    k.gate(half, gate_h, 0.0);
                    if h.f(3) < 0.62 {
                        // 대문 지붕: 콘크리트 판에 기와나 금속을 둘렀다
                        let roof = [[0.13, 0.055, 0.035, 0.0], [0.040, 0.060, 0.085, 0.0], [0.33, 0.32, 0.30, 0.0]][(h.seed >> 14) as usize % 3];
                        k.bx(0.0, 0.0, tall + 0.07, half + 0.62, 0.50, 0.10, CONC, [0.45, 0.44, 0.42, 0.0]);
                        k.bx(0.0, 0.0, tall + 0.17, half + 0.66, 0.54, 0.05, CONC, roof);
                        k.bx(0.0, 0.0, tall + 0.22, half + 0.50, 0.30, 0.07, CONC, roof);
                        k.lamp(0.0, 0.26, tall + 0.066, 0.08, 0.8);
                    } else if h.f(4) < 0.5 {
                        for u in [-half - 0.20, half + 0.20] {
                            k.bx(u, 0.0, tall + 0.07, 0.07, 0.07, 0.17, PAINT, [0.70, 0.69, 0.64, 0.0]);
                        }
                    }
                    k.bx(half + 0.20, 0.205, 1.28, 0.055, 0.014, 0.17, STEEL, [0.30, 0.30, 0.31, 0.6]);
                    if h.f(5) < 0.55 {
                        k.bx(-half - 0.20, 0.25, 1.02, 0.13, 0.055, 0.32, PAINT, if h.seed & 4 == 0 { [0.30, 0.03, 0.025, 0.3] } else { [0.04, 0.09, 0.06, 0.3] });
                        k.bx(-half - 0.20, 0.307, 1.24, 0.09, 0.003, 0.022, PAINT, [0.01, 0.01, 0.01, 0.0]);
                    }
                    k.bx(0.0, 0.10, -0.5, half, 0.22, 0.53, GRANITE, [0.36, 0.35, 0.33, 0.0]);
                }
                c.take(h.p(0.0, 0.9), half + 0.5);
            }
            Front::Piloti => piloti(c, &mut k, b, rng),
        }
        if let Some(p) = h.tree {
            tree(c, m, p, 3.4 + h.f(8) * 2.4, if h.f(9) < 0.3 { 3 } else { 1 }, rng, true);
        }
    }
}

fn piloti(c: &Ctx, k: &mut Kit, b: &Building, rng: &mut Rng) {
    let h = k.h.clone();
    // 천장: 흰 판이나 나뭇결 판
    let col = [[0.52, 0.51, 0.49, 0.0], [0.40, 0.39, 0.38, 0.0], [0.33, 0.21, 0.12, 0.0], [0.52, 0.51, 0.49, 0.0]][(h.seed >> 6) as usize % 4];
    let from = k.m.solid.pos.len();
    let y = b.base + OPEN + 0.01;
    for t in crate::mesh::triangulate(std::slice::from_ref(&b.pts)) {
        let i = k.m.solid.pos.len() as u32;
        for p in t {
            k.m.solid.v([p[0], y, p[1]], [0.0, -1.0, 0.0], [0.0; 2], col);
        }
        // 아래를 보는 면
        let up = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0]) < 0.0;
        k.m.solid.idx.extend(if up { [i, i + 2, i + 1] } else { [i, i + 1, i + 2] });
    }
    k.end(from, PANEL, 0.35);
    // 기둥: 돌이나 타일을 두르고, 차가 닿는 높이에는 노랑 검정 띠
    let clad = [(GRANITE, [0.30, 0.29, 0.27, 0.0]), (TILE_, [0.40, 0.40, 0.39, 0.0]), (GRANITE, [0.40, 0.34, 0.26, 0.0]), (CONC, [0.42, 0.41, 0.40, 0.0])][(h.seed >> 12) as usize % 4];
    let band = h.f(20) < 0.55;
    let [cu, co, chu, cho] = h.core();
    for [u, o] in h.posts.iter().copied() {
        k.bx(u, o, -1.4, 0.23, 0.23, OPEN + 1.4, clad.0, clad.1);
        c.take(h.p(u, o), 0.35);
        if band {
            for i in 0..3 {
                k.bx(u, o, 0.30 + i as f32 * 0.24, 0.238, 0.238, 0.24, PAINT, if i & 1 == 0 { [0.50, 0.33, 0.015, 0.0] } else { [0.016, 0.016, 0.017, 0.0] });
            }
        }
    }
    // 계단실: 유리문이 길을 본다
    let wall = [[0.33, 0.32, 0.30, 0.0], [0.10, 0.098, 0.095, 0.0], [0.44, 0.40, 0.33, 0.0]][(h.seed >> 16) as usize % 3];
    k.bx(cu, co - cho, -1.0, chu, cho, OPEN + 1.0, GRANITE, wall);
    let mut d = Kit { m: &mut *k.m, h: Home { at: h.p(cu, co), ..h.clone() }, y: b.base, room: 2.6 };
    d.hall(c, 0.0, false);
    d.lamp(0.0, 0.75, OPEN - 0.01, 0.16, 0.6);
    d.steps(c, 1.2, 0.28);
    c.take(h.p(cu, co + 0.6), 1.0);
    c.take(h.p(cu, co - cho), chu.max(cho));
    // 뒤쪽 담벼락
    if h.back {
        k.bx(0.0, -h.deep + 0.10, -1.0, h.half - 0.1, 0.09, OPEN + 1.0, CONC, [0.40, 0.39, 0.37, 0.0]);
    }
    // 주차 칸: 기둥 사이에 2.45 m씩
    let n = ((h.half * 2.0 - 0.5) / 2.45).floor() as i32;
    let len_ = (h.deep - 0.8).min(5.0);
    for i in 0..n {
        let u = (i as f32 + 0.5 - n as f32 * 0.5) * 2.45;
        if (u - cu).abs() < chu + 1.05 {
            continue;
        }
        // 비뚤어진 집은 네모 바깥이 길이거나 옆집이다
        if ![-1.05f32, 1.05].iter().all(|a| [-0.35f32, -0.35 - len_ * 0.5, -0.35 - len_].iter().all(|z| { let p = h.p(u + a, *z); inside(&b.pts, p) && c.kerb(p) > 0.12 })) {
            continue;
        }
        let q = h.p(u, -0.35 - len_ * 0.5);
        for s in [-1.18f32, 1.18] {
            parked::line(k.m, c, h.p(u + s, -0.35), h.p(u + s, -0.35 - len_));
        }
        let y = c.y(h.p(u, -0.45 - len_)) + 0.03;
        k.bx(u, -0.25 - len_, y - b.base, 0.82, 0.07, 0.11, PAINT, [0.50, 0.33, 0.015, 0.0]);
        k.lamp(u, -0.2 - len_ * 0.5, OPEN + 0.004, 0.11, 0.55);
        if len_ > 4.4 && rng.f() < 0.72 {
            let out = if rng.f() < 0.7 { h.out } else { mul(h.out, -1.0) };
            parked::stand(k.m, c, q, out, false, true, rng);
        }
    }
}

/// 경의선숲길: 산책로 옆의 긴 돌 벤치와 키 큰 나무 줄.
pub fn green(c: &Ctx, m: &mut PropMesh, rng: &mut Rng, detail: bool) {
    for e in c.t.edges.iter().filter(|e| e.k == 9 && e.lane_count() == 14) {
        let rb = crate::roads::ribbon(c.w, c.o, e, 4.0);
        if rb.len() < 2 {
            continue;
        }
        let total = rb[rb.len() - 1].s;
        let at = |s: f32| {
            let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
            let (a, b) = (rb[i - 1], rb[i]);
            let f = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            ([lerp(a.p[0], b.p[0], f), lerp(a.p[1], b.p[1], f)], norm(sub(b.p, a.p)))
        };
        let half = e.width * 0.5;
        let mut s = 4.0;
        let mut i = 0;
        while s < total - 3.0 {
            let (p, d) = at(s);
            let r = right(d);
            for side in [-1.0f32, 1.0] {
                let q = add(p, mul(r, side * (half + if side < 0.0 { 2.1 } else { 3.0 }) + rng.range(-0.25, 0.25)));
                if c.inside(q) && c.kerb(q) > 1.0 {
                    // 왼쪽은 곧게 선 양버들, 오른쪽은 느티나무
                    tree(c, m, q, rng.range(10.0, 14.5), if side < 0.0 { 2 } else { 0 }, rng, detail);
                }
            }
            if detail && i % 2 == 0 {
                let (p, d) = at(s + 3.4);
                let q = add(p, mul(right(d), -(half + 0.62)));
                if c.inside(q) && c.kerb(q) > 1.0 && c.free(q, 0.8) {
                    let y = c.y(q);
                    // 화강석 받침에 나무를 얹은 긴 벤치
                    for k in [-1.05f32, 0.0, 1.05] {
                        let v = add(q, mul(d, k));
                        stone(m, [v[0], y - 0.1, v[1]], d, [0.16, 0.24, 0.42], [0.34, 0.335, 0.32, 0.0], GRANITE);
                    }
                    for k in [-0.17f32, 0.0, 0.17] {
                        let v = add(q, mul(right(d), k));
                        stone(m, [v[0], y + 0.33, v[1]], d, [1.35, 0.075, 0.055], [0.20, 0.125, 0.07, 0.0], PAINT);
                    }
                    c.take(q, 1.2);
                }
            }
            s += rng.range(6.2, 7.6);
            i += 1;
        }
    }
}
fn stone(m: &mut PropMesh, at: V3, d: V2, s: V3, c: [f32; 4], class: f32) {
    let from = m.solid.pos.len();
    m.solid.block2(at, d, s[0], s[1], s[2], c, c, true);
    m.solid.uv[from..].fill([class, 0.0]);
}

/// 0보다 크면 콘크리트 호안, 작으면 돌 비탈인 강가.
pub fn shore(x: f32, z: f32) -> f32 {
    (x * 0.011).sin() + (z * 0.013 + 1.7).sin() + ((x + z) * 0.0047).sin()
}
/// 한강 둔치 비탈 위의 쇠 난간: 콘크리트 호안이 있는 곳에 이어서 선다.
pub fn rail(c: &Ctx, m: &mut PropMesh) {
    let steel = [0.115, 0.105, 0.095, 0.0];
    for q in c.t.waters.iter().filter(|q| !q.sloped && (1.0..2.2).contains(&q.level)) {
        for r in &q.poly.rings {
            let n = r.len();
            let mut last: Option<V2> = None;
            for i in 0..n {
                let (a, b) = (r[i], r[(i + 1) % n]);
                let l = len(sub(b, a));
                if l < 0.05 {
                    continue;
                }
                let border = |k: usize| (a[k] < 0.05 && b[k] < 0.05) || (a[k] > TILE - 0.05 && b[k] > TILE - 0.05);
                if border(0) || border(1) {
                    last = None;
                    continue;
                }
                let d = norm(sub(b, a));
                let mid = mul(add(a, b), 0.5);
                let side = right(d);
                let out = if c.y(add(mid, mul(side, 9.0))) > c.y(add(mid, mul(side, -9.0))) { side } else { mul(side, -1.0) };
                let steps = (l / 2.0).ceil() as usize;
                for k in 0..steps {
                    let p = add(a, mul(d, l * k as f32 / steps as f32));
                    let top = (4..34).map(|k| k as f32 * 0.75).find(|s| {
                        let y = c.y(add(p, mul(out, *s)));
                        y > q.level + 4.6 && c.y(add(p, mul(out, *s + 1.5))) - y < 0.30
                    });
                    let at = top.map(|s| add(p, mul(out, s + 0.4))).filter(|v| c.inside(*v) && shore(v[0] + c.o[0], v[1] + c.o[1]) > 0.05 && c.cover(*v) & 160 == 0 && c.kerb(*v) > 1.0);
                    let Some(v) = at else {
                        last = None;
                        continue;
                    };
                    let Some(u) = last else {
                        last = Some(v);
                        continue;
                    };
                    let (g, e) = (len(sub(v, u)), norm(sub(v, u)));
                    if g < 1.5 {
                        continue;
                    }
                    last = Some(v);
                    if g > 4.5 {
                        continue;
                    }
                    let (yu, yv) = (c.y(u), c.y(v));
                    stone(m, [u[0], yu - 0.1, u[1]], e, [0.035, 0.035, 1.22], steel, PAINT);
                    let from = m.solid.pos.len();
                    for h in [0.14f32, 1.06] {
                        m.solid.tube([u[0], yu + h, u[1]], [v[0], yv + h, v[1]], 0.026, 0.026, 4, steel, false);
                    }
                    // 세로 살
                    let bars = (g / 0.16) as usize;
                    for i in 1..bars {
                        let f = i as f32 / bars as f32;
                        let (w, y) = (add(u, mul(e, g * f)), lerp(yu, yv, f));
                        m.solid.tube([w[0], y + 0.14, w[1]], [w[0], y + 1.06, w[1]], 0.010, 0.010, 3, steel, false);
                    }
                    m.solid.uv[from..].fill([PAINT, 0.0]);
                }
            }
        }
    }
}
