//! 충돌과 지면 질의. 화면에 그리는 것과 같은 자료로 만든다.
use crate::{data::*, roads::*, util::*};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    Road,
    Walk,
    Grass,
    Dirt,
    Water,
    Roof,
}
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub y: f32,
    pub normal: V3,
    pub surface: Surface,
    /// 다리·고가·터널 위인지.
    pub deck: bool,
}

struct Block {
    pts: Vec<V2>,
    y0: f32,
    y1: f32,
    min: V2,
    max: V2,
}
struct Deck {
    a: V2,
    b: V2,
    ya: f32,
    yb: f32,
    half: f32,
    tunnel: bool,
}
const M: f32 = 320.0;
const GC: f32 = 16.0;
const GN: usize = 72;

pub struct TileCollider {
    o: V2,
    cover: Vec<u8>,
    blocks: Vec<Block>,
    decks: Vec<Deck>,
    walks: Vec<Poly>,
    waters: Vec<Water>,
    gb: Vec<Vec<u16>>,
    gd: Vec<Vec<u16>>,
}
fn cells(min: V2, max: V2) -> impl Iterator<Item = usize> {
    let f = |v: f32| (((v + M) / GC) as i32).clamp(0, GN as i32 - 1) as usize;
    let (i0, i1, j0, j1) = (f(min[0]), f(max[0]), f(min[1]), f(max[1]));
    (j0..=j1).flat_map(move |j| (i0..=i1).map(move |i| j * GN + i))
}
fn bounds(p: &[V2]) -> (V2, V2) {
    p.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(a, b), q| ([a[0].min(q[0]), a[1].min(q[1])], [b[0].max(q[0]), b[1].max(q[1])]))
}
impl TileCollider {
    pub fn new(w: &World, t: &TileData) -> Self {
        let o = t.origin();
        let mut c = TileCollider { o, cover: t.cover.clone(), blocks: vec![], decks: vec![], walks: t.sidewalks.clone(), waters: t.waters.clone(), gb: vec![vec![]; GN * GN], gd: vec![vec![]; GN * GN] };
        for b in &t.buildings {
            if b.kind == 12 {
                continue;
            }
            let (min, max) = bounds(&b.pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            c.blocks.push(Block { pts: b.pts.clone(), y0: if b.lift > 0.1 { b.base + b.lift } else { b.base - 3.0 }, y1: b.base + b.height, min, max });
        }
        for l in &w.meta.landmarks {
            for (pts, y0, y1) in landmark_blocks(l) {
                let pts: Vec<V2> = pts.iter().map(|p| sub(*p, o)).collect();
                let (min, max) = bounds(&pts);
                let m = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
                if m[0] < 0.0 || m[1] < 0.0 || m[0] >= TILE || m[1] >= TILE {
                    continue;
                }
                for k in cells(min, max) {
                    c.gb[k].push(c.blocks.len() as u16);
                }
                c.blocks.push(Block { pts, y0, y1, min, max });
            }
        }
        for e in &t.edges {
            if e.k == 8 || !e.pts.iter().any(|p| !p[1].is_nan()) {
                continue;
            }
            let rb = ribbon(w, o, e, 8.0);
            for s in rb.windows(2) {
                if s[0].on_ground && s[1].on_ground {
                    continue;
                }
                let h = e.width * 0.5;
                let (min, max) = bounds(&[s[0].p, s[1].p]);
                for k in cells([min[0] - h, min[1] - h], [max[0] + h, max[1] + h]) {
                    c.gd[k].push(c.decks.len() as u16);
                }
                c.decks.push(Deck { a: s[0].p, b: s[1].p, ya: s[0].y, yb: s[1].y, half: h, tunnel: (s[0].vf & s[1].vf) & 2 != 0 });
            }
        }
        c
    }
    fn cell(&self, p: V2) -> usize {
        let f = |v: f32| (((v + M) / GC) as i32).clamp(0, GN as i32 - 1) as usize;
        f(p[1]) * GN + f(p[0])
    }
}

/// 직접 만든 랜드마크의 충돌 상자 (월드 좌표 바닥 윤곽, 아래, 위).
pub fn landmark_blocks(l: &Landmark) -> Vec<(Vec<V2>, f32, f32)> {
    let circle = |r: f32| (0..16).map(|i| { let a = i as f32 / 16.0 * std::f32::consts::TAU; [l.x + a.cos() * r, l.z + a.sin() * r] }).collect::<Vec<_>>();
    let rect = |k: f32| {
        let mut r: Vec<V2> = l.rect.iter().map(|p| [l.x + (p[0] - l.x) * k, l.z + (p[1] - l.z) * k]).collect();
        if area(&r) < 0.0 {
            r.reverse();
        }
        r
    };
    let y = l.y;
    match l.id {
        1 => vec![(rect(1.0), y - 3.0, y + 249.0)],
        2 => vec![(rect(1.0), y - 3.0, y + 30.0)],
        3 => vec![(rect(1.0), y - 3.0, y + 322.0)],
        4 => vec![(rect(1.0), y - 3.0, y + 256.0)],
        6 => vec![(circle(9.0), y - 3.0, y + 140.0), (circle(17.0), y + 95.0, y + 135.0)],
        7 => vec![(circle(33.0), y - 3.0, y + 480.0), (circle(20.0), y + 480.0, y + 555.0)],
        8 => vec![(rect(0.82), y - 3.0, y + 26.0)],
        9 => vec![(rect(0.8), y - 3.0, y + 22.0)],
        10 | 11 | 12 => vec![(rect(0.9), y + 6.5, y + 20.0)],
        14 => vec![(ring_arc(l, 88.0, 112.0, 0.0), y - 3.0, y + 38.0), (ring_arc(l, 88.0, 112.0, 1.0), y - 3.0, y + 38.0)],
        15 => vec![(ring_arc(l, 100.0, 124.0, 0.0), y - 3.0, y + 34.0), (ring_arc(l, 100.0, 124.0, 1.0), y - 3.0, y + 34.0)],
        _ => vec![],
    }
}
/// 경기장 관중석: 두 개의 반고리 (양 끝에 출입 틈).
fn ring_arc(l: &Landmark, r0: f32, r1: f32, half: f32) -> Vec<V2> {
    let a = |i: i32, r: f32| {
        let t = (half + 0.03 + 0.94 * i as f32 / 12.0) * std::f32::consts::PI;
        [l.x + t.cos() * r, l.z + t.sin() * r]
    };
    let mut p: Vec<V2> = (0..=12).map(|i| a(i, r1)).collect();
    p.extend((0..=12).rev().map(|i| a(i, r0)));
    if area(&p) < 0.0 {
        p.reverse();
    }
    p
}

pub struct Colliders {
    pub world: Arc<World>,
    map: HashMap<(i32, i32), Arc<TileCollider>>,
}
impl Colliders {
    pub fn new(world: Arc<World>) -> Self {
        Self { world, map: HashMap::new() }
    }
    pub fn insert(&mut self, k: (i32, i32), c: Arc<TileCollider>) {
        self.map.insert(k, c);
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// 주변 타일을 준비하고 먼 타일은 버린다. 이미 있으면 아무 일도 하지 않는다.
    pub fn ensure(&mut self, x: f32, z: f32) {
        for (tx, tz) in Self::near(x, z) {
            if !self.map.contains_key(&(tx, tz)) && let Some(t) = self.world.tile(tx, tz) {
                self.map.insert((tx, tz), Arc::new(TileCollider::new(&self.world, &t)));
            }
        }
        if self.map.len() > 80 {
            let (cx, cz) = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
            self.map.retain(|k, _| (k.0 - cx).abs() <= 3 && (k.1 - cz).abs() <= 3);
        }
    }
    fn near(x: f32, z: f32) -> impl Iterator<Item = (i32, i32)> {
        let f = |v: f32| ((v - 250.0) / TILE).floor() as i32..=((v + 250.0) / TILE).floor() as i32;
        let r = f(x);
        f(z).flat_map(move |j| r.clone().map(move |i| (i, j)))
    }
    fn each(&self, x: f32, z: f32, mut f: impl FnMut(&TileCollider, V2)) {
        for k in Self::near(x, z) {
            if let Some(c) = self.map.get(&k) {
                f(c, [x - c.o[0], z - c.o[1]]);
            }
        }
    }
    pub fn cover(&self, x: f32, z: f32) -> u8 {
        let k = ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
        self.map.get(&k).map_or(0, |c| {
            let i = (((x - c.o[0]) * 0.5) as usize).min(COVER - 1);
            let j = (((z - c.o[1]) * 0.5) as usize).min(COVER - 1);
            c.cover[j * COVER + i]
        })
    }
    /// ref_y 근처에서 밟을 수 있는 면. 다리 위와 아래를 구분한다.
    pub fn ground(&self, x: f32, z: f32, ref_y: f32) -> Ground {
        let w = &self.world;
        let ty = w.height(x, z);
        let cov = self.cover(x, z);
        let mut surface = if w.runway_at(x, z).is_some() || cov & 32 != 0 {
            Surface::Road
        } else {
            match cov & 31 {
                6 | 9 | 12 | 19 | 8 | 16 | 11 => Surface::Walk,
                1 | 2 | 5 | 14 | 15 | 7 => Surface::Grass,
                _ => Surface::Dirt,
            }
        };
        let mut base = ty + ROAD_LIFT;
        let mut water = false;
        self.each(x, z, |c, p| {
            if cov & 31 == 9 && p[0] >= -1.0 && p[1] >= -1.0 && p[0] <= TILE + 1.0 && p[1] <= TILE + 1.0 && c.walks.iter().any(|q| in_poly(q, p)) {
                base = ty + WALK_LIFT;
                surface = Surface::Walk;
            }
            for q in &c.waters {
                let lv = if q.sloped { ty + 0.12 } else { q.level };
                if !water && lv > ty && (cov & 31 == 4 || !q.sloped) && in_poly(&q.poly, p) {
                    water = true;
                    base = lv;
                }
            }
        });
        if water {
            surface = Surface::Water;
        }
        let step = ref_y + 1.3;
        let mut best = Ground { y: base, normal: if water { [0.0, 1.0, 0.0] } else { w.normal(x, z) }, surface, deck: false };
        let mut have = base <= step;
        self.each(x, z, |c, p| {
            for i in &c.gd[c.cell(p)] {
                let d = &c.decks[*i as usize];
                let (q, t) = closest(d.a, d.b, p);
                if len(sub(q, p)) > d.half + 0.05 {
                    continue;
                }
                let y = lerp(d.ya, d.yb, t);
                let cand = Ground {
                    y,
                    normal: {
                        let l = len(sub(d.b, d.a)).max(0.5);
                        let u = norm(sub(d.b, d.a));
                        let s = (d.yb - d.ya) / l;
                        norm3([-u[0] * s, 1.0, -u[1] * s])
                    },
                    surface: Surface::Road,
                    deck: true,
                };
                let inside_tunnel = d.tunnel && ref_y < ty - 1.5 && (ref_y - y).abs() < TUNNEL_H;
                if inside_tunnel || (y <= step && (!have || y > best.y)) || (!have && y < best.y) {
                    best = cand;
                    have = y <= step || inside_tunnel;
                }
            }
            for i in &c.gb[c.cell(p)] {
                let b = &c.blocks[*i as usize];
                if b.y1 <= step && b.y1 > best.y && b.min[0] <= p[0] && b.min[1] <= p[1] && b.max[0] >= p[0] && b.max[1] >= p[1] && inside(&b.pts, p) {
                    best = Ground { y: b.y1, normal: [0.0, 1.0, 0.0], surface: Surface::Roof, deck: false };
                    have = true;
                }
            }
        });
        best
    }
    /// 원통(반지름 r, y~y+h)이 건물에 파고든 만큼 밀어낼 벡터. 부딪히지 않으면 None.
    pub fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<V2> {
        let mut best: Option<V2> = None;
        self.each(x, z, |c, p| {
            let mut seen = [u16::MAX; 8];
            let mut n = 0;
            for (dx, dz) in [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)] {
                for i in &c.gb[c.cell([p[0] + dx, p[1] + dz])] {
                    if seen.contains(i) {
                        continue;
                    }
                    let b = &c.blocks[*i as usize];
                    if b.min[0] > p[0] + r || b.max[0] < p[0] - r || b.min[1] > p[1] + r || b.max[1] < p[1] - r || y > b.y1 - 0.35 || y + h < b.y0 {
                        continue;
                    }
                    seen[n % 8] = *i;
                    n += 1;
                    let ins = inside(&b.pts, p);
                    let (mut d, mut q) = (f32::MAX, p);
                    for k in 0..b.pts.len() {
                        let (m, _) = closest(b.pts[k], b.pts[(k + 1) % b.pts.len()], p);
                        let l = len(sub(m, p));
                        if l < d {
                            d = l;
                            q = m;
                        }
                    }
                    let v = if ins { mul(norm(sub(q, p)), d + r) } else if d < r { mul(norm(sub(p, q)), r - d) } else { continue };
                    if best.is_none_or(|b| len(v) > len(b)) {
                        best = Some(v);
                    }
                }
            }
        });
        best
    }
    /// 이 점이 건물 안이나 땅속인지 (카메라, 비행기 충돌).
    pub fn solid(&self, x: f32, y: f32, z: f32) -> bool {
        self.push_out(x, z, y, 0.1, 0.05).is_some()
    }
    /// 가까운 건물 꼭대기 높이 (비행 보조용).
    pub fn roof_near(&self, x: f32, z: f32, r: f32) -> f32 {
        let mut top = f32::MIN;
        self.each(x, z, |c, p| {
            for b in &c.blocks {
                if b.min[0] < p[0] + r && b.max[0] > p[0] - r && b.min[1] < p[1] + r && b.max[1] > p[1] - r {
                    top = top.max(b.y1);
                }
            }
        });
        top
    }
}
fn in_poly(q: &Poly, p: V2) -> bool {
    q.rings.first().is_some_and(|r| inside(r, p)) && !q.rings[1..].iter().any(|r| inside(r, p))
}
