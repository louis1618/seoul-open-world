//! 충돌과 지면 질의. 화면에 그리는 것과 같은 자료로 만든다.
use crate::{data::*, roads::{self, *}, util::*};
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
    what: &'static str,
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
    half: [f32; 2],
    /// 두 끝의 왼쪽과 오른쪽 가장자리 높이
    sa: V2,
    sb: V2,
    tunnel: bool,
    /// 높이가 적히지 않아 땅이 곧 노면인 토막
    soil: bool,
    /// 지하차도의 표시 (roads.rs의 PIT, OPEN, JOIN, BARE). 지하차도가 아니면 0
    pit: u8,
    /// 사람만 다니는 다리와 계단
    foot: bool,
    /// 몇째 길인지, 두 끝의 섞는 거리 (Rib.end)
    e: u16,
    end: [V2; 2],
    /// 두 끝이 높이 없이 땅에 그대로 깔린 자리인지, 가로 기울기 (Rib.level과 같은 식으로 둥근 끝의 높이를 구한다)
    bare: [bool; 2],
    lean: [V2; 2],
    /// 두 끝의 가로 방향 (Rib.n), 구간의 끝인지
    n: [V2; 2],
    tip: [bool; 2],
    /// 두 끝에서 만나는 길이 함께 따르는 기울기 (Rib.plane)
    plane: [Option<V2>; 2],
    /// 두 끝에서 이어지는 노면의 방향 (끝에서 멀어지는 쪽). 없으면 0
    join: [V2; 2],
    /// 지하차도의 트인 토막에서 땅이 도려내진 너비 (노면 가장자리 밖으로 왼쪽, 오른쪽)
    brow: V2,
    /// 다리도 굴도 아니어서 땅에 닿을 수 있는 노면
    tie: bool,
    /// 땅이 이만큼(m)까지 더 높으면 땅을 깎고 지나간다 (terrain.rs의 press_roads와 같다)
    cut: f32,
}
const M: f32 = 320.0;
/// 타일 밖으로 이만큼까지 뻗은 것을 본다 (04_tiles.py가 길을 440 m보다 짧게 나눈다)
const NEAR: f32 = 250.0;
const GC: f32 = 16.0;
/// 땅보다 낮은 길 옆으로 땅을 깎아 내는 너비 (terrain.rs의 graded와 같다)
pub const CUT: f32 = 2.6;
const GN: usize = 72;

pub struct TileCollider {
    o: V2,
    cover: Vec<u8>,
    blocks: Vec<Block>,
    decks: Vec<Deck>,
    walks: Vec<Poly>,
    /// 지하차도가 있는지
    pit: bool,
    /// 뜬 교차로의 모퉁이와 그 둘레
    fills: Vec<(Fill, V2, V2)>,
    waters: Vec<Water>,
    gb: Vec<Vec<u16>>,
    gd: Vec<Vec<u16>>,
    /// 가로수 줄기와 기둥: 자리, 반지름, 아래와 위
    posts: Vec<(V2, f32, f32, f32, &'static str)>,
    gp: Vec<Vec<u16>>,
}
/// 부딪히는 거리 시설의 반지름과 높이(m).
pub fn stout(name: &str) -> Option<(f32, f32)> {
    Some(match name {
        "lamp_hi" | "lamp_lo" => (0.14, 7.0),
        "pole" | "pole_t" => (0.18, 9.0),
        "stop_pole" | "bike_sign" | "cctv" | "exit_mast" => (0.09, 3.0),
        "bollard" | "bollard_g" | "post" => (0.11, 0.85),
        "hydrant" => (0.16, 0.8),
        "bins" => (0.34, 1.1),
        "cabinet" => (0.42, 1.5),
        "cabinet_s" => (0.30, 1.2),
        "planter" | "planter_r" => (0.50, 0.8),
        "kiosk" | "stall" => (1.0, 2.4),
        "shade_o" => (0.10, 3.0),
        "phone" => (0.45, 2.2),
        "yew_pot" => (0.80, 3.4),
        "flower_box" | "myrtle" => (0.72, 1.4),
        "trough0" | "trough1" | "trough2" => (0.62, 0.6),
        "hut" => (2.3, 4.0),
        _ => return None,
    })
}
fn cells(min: V2, max: V2) -> impl Iterator<Item = usize> {
    let f = |v: f32| (((v + M) / GC) as i32).clamp(0, GN as i32 - 1) as usize;
    let (i0, i1, j0, j1) = (f(min[0]), f(max[0]), f(min[1]), f(max[1]));
    (j0..=j1).flat_map(move |j| (i0..=i1).map(move |i| j * GN + i))
}
pub fn bounds(p: &[V2]) -> (V2, V2) {
    p.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(a, b), q| ([a[0].min(q[0]), a[1].min(q[1])], [b[0].max(q[0]), b[1].max(q[1])]))
}
impl TileCollider {
    pub fn new(w: &World, t: &TileData) -> Self {
        let o = t.origin();
        let mut c = TileCollider { o, cover: t.cover.clone(), blocks: vec![], decks: vec![], walks: t.sidewalks.clone(), pit: false, fills: t.fills.iter().map(|f| { let p: Vec<V2> = f.tris.iter().flatten().map(|v| [v[0], v[2]]).collect(); let (a, b) = bounds(&p); (f.clone(), a, b) }).collect(), waters: t.waters.clone(), gb: vec![vec![]; GN * GN], gd: vec![vec![]; GN * GN], posts: vec![], gp: vec![vec![]; GN * GN] };
        for b in &t.buildings {
            if b.kind == 12 {
                continue;
            }
            let (min, max) = bounds(&b.pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            c.blocks.push(Block { what: "건물", pts: b.pts.clone(), y0: if b.lift > 0.1 { b.base + b.lift } else if b.open > 0.0 { b.base + b.open } else { b.low - 3.0 }, y1: b.base + b.height, min, max });
        }
        // 필로티의 계단실과 기둥, 닫힌 대문
        for h in &t.homes {
            let b = &t.buildings[h.b];
            let mut put = |u: f32, o: f32, hu: f32, ho: f32, y0: f32, y1: f32| {
                let mut pts: Vec<V2> = [(-hu, -ho), (hu, -ho), (hu, ho), (-hu, ho)].iter().map(|(a, z)| h.p(u + a, o + z)).collect();
                if area(&pts) < 0.0 {
                    pts.reverse();
                }
                let (min, max) = bounds(&pts);
                for k in cells(min, max) {
                    c.gb[k].push(c.blocks.len() as u16);
                }
                c.blocks.push(Block { what: "필로티·대문", pts, y0, y1, min, max });
            };
            match h.front {
                crate::yard::Front::Piloti => {
                    let [cu, co, chu, cho] = h.core();
                    put(cu, co - cho, chu, cho, b.low - 3.0, b.base + b.open);
                    for [u, o] in h.posts.iter().copied() {
                        put(u, o, 0.24, 0.24, b.low - 3.0, b.base + b.open);
                    }
                    if h.back { put(0.0, 0.10 - h.deep, h.half - 0.1, 0.12, b.low - 3.0, b.base + b.open) }
                }
                crate::yard::Front::Gate if h.half < 1.2 => {
                    let y = w.height(o[0] + h.at[0], o[1] + h.at[1]);
                    put(0.0, 0.0, h.half + 0.4, 0.20, y - 2.0, y + 2.0);
                }
                _ => {}
            }
        }
        for f in &t.walls {
            let (d, h) = (norm(sub(f.b, f.a)), crate::walls::half(f.k));
            let r = mul(right(d), h);
            let mut pts = vec![add(f.a, r), sub(f.a, r), sub(f.b, r), add(f.b, r)];
            if area(&pts) < 0.0 {
                pts.reverse();
            }
            let (min, max) = bounds(&pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            let y = |p: V2| w.height(o[0] + p[0], o[1] + p[1]);
            let (a, b) = (y(f.a), y(f.b));
            c.blocks.push(Block { what: "담장", pts, y0: a.min(b) - 2.0, y1: a.max(b) + f.h, min, max });
        }
        // 지하철 계단은 난간 둘레로 막는다
        for e in t.exits.iter().filter(|e| e.hole) {
            let kind = e.look().0;
            let (x1, z1) = if kind == 'G' { (7.1, 1.95) } else { (3.55, 1.85) };
            // 역 안으로 이어지는 계단은 옆과 뒤만 막는다
            if w.metro.linked(add(o, e.p), e.d) {
                let y = w.height(o[0] + e.p[0], o[1] + e.p[1]);
                for (a, b, c0, c1, up) in [(-3.5, x1, -z1, -1.47, 0.0), (-3.5, x1, 1.47, z1, 0.0), (x1 - 0.30, x1, -z1, z1, -0.4)] {
                    let pts: Vec<V2> = [(a, c0), (b, c0), (b, c1), (a, c1)].iter().map(|(x, z)| crate::street::local(e.p, e.d, *x, *z)).collect();
                    let (min, max) = bounds(&pts);
                    for k in cells(min, max) {
                        c.gb[k].push(c.blocks.len() as u16);
                    }
                    c.blocks.push(Block { what: "역 계단", pts, y0: y + up, y1: y + if kind == 'O' { 1.6 } else { 3.4 }, min, max });
                }
                continue;
            }
            let pts: Vec<V2> = [(-3.5, -z1), (x1, -z1), (x1, z1), (-3.5, z1)].iter().map(|(x, z)| crate::street::local(e.p, e.d, *x, *z)).collect();
            let (min, max) = bounds(&pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            let y = w.height(o[0] + e.p[0], o[1] + e.p[1]);
            c.blocks.push(Block { what: "역 계단", pts, y0: y - 3.0, y1: y + if kind == 'O' { 1.6 } else { 3.4 }, min, max });
        }
        for (pts, y0, y1) in crate::street::slab_blocks(w, t) {
            let (min, max) = bounds(&pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            c.blocks.push(Block { what: "정류장 섬", pts, y0, y1, min, max });
        }
        if let Some(b) = w.brook.as_ref().filter(|_| crate::brook::near(t)) {
            for (pts, y0, y1) in b.blocks(o) {
                let (min, max) = bounds(&pts);
                for k in cells(min, max) {
                    c.gb[k].push(c.blocks.len() as u16);
                }
                c.blocks.push(Block { what: "물길 벽", pts, y0, y1, min, max });
            }
        }
        for m in &w.monuments {
            let y = m.y.unwrap_or(0.0);
            for (pts, y0, y1) in &m.blocks {
                let pts: Vec<V2> = pts.iter().map(|p| sub(*p, o)).collect();
                let (min, max) = bounds(&pts);
                if max[0] < -M || max[1] < -M || min[0] > TILE + M || min[1] > TILE + M {
                    continue;
                }
                for k in cells(min, max) {
                    c.gb[k].push(c.blocks.len() as u16);
                }
                c.blocks.push(Block { what: "랜드마크", pts, y0: y + y0, y1: y + y1, min, max });
            }
        }
        for l in w.meta.landmarks.iter().filter(|l| !w.monuments.iter().any(|m| m.id == l.id as u32)) {
            for (pts, y0, y1) in crate::landmarks::blocks(l) {
                let pts: Vec<V2> = pts.iter().map(|p| sub(*p, o)).collect();
                let (min, max) = bounds(&pts);
                let m = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
                if m[0] < 0.0 || m[1] < 0.0 || m[0] >= TILE || m[1] >= TILE {
                    continue;
                }
                for k in cells(min, max) {
                    c.gb[k].push(c.blocks.len() as u16);
                }
                c.blocks.push(Block { what: "옛 랜드마크", pts, y0, y1, min, max });
            }
        }
        // 마디마다 만나는 길: 몇째 길인지, 땅에 붙었는지, 마디에서 나가는 방향
        let mut ends: std::collections::HashMap<u32, Vec<(usize, bool, V2)>> = Default::default();
        for (i, e) in t.edges.iter().enumerate().filter(|(_, e)| e.k <= 7 && !e.low() && e.pts.len() > 1) {
            let n = e.pts.len();
            for (id, p, q) in [(e.a, e.pts[0], e.pts[1]), (e.b, e.pts[n - 1], e.pts[n - 2])] {
                ends.entry(id).or_default().push((i, p[1].is_nan() && q[1].is_nan(), norm(sub([q[0], q[2]], [p[0], p[2]]))));
            }
        }
        for (ei, e) in t.edges.iter().enumerate() {
            if e.k == 8 || e.low() || !e.pts.iter().any(|p| !p[1].is_nan()) {
                continue;
            }
            let rb = ribbon(w, o, e, 8.0);
            // 두 길만 만나고 둘 다 높이가 적혀 있으면 이어진 한 길이다
            let open = |id: u32| ends.get(&id).filter(|v| v.len() == 2 && v.iter().all(|q| !q.1)).and_then(|v| v.iter().find(|q| q.0 != ei)).map_or([0.0; 2], |q| q.2);
            if rb.iter().any(|r| r.vf & roads::PIT != 0) {
                c.pit = true;
                for (q, y0, y1) in roads::walls(w, o, &ribbon(w, o, e, 4.0)) {
                    let (min, max) = bounds(&q);
                    for k in cells(min, max) { c.gb[k].push(c.blocks.len() as u16) }
                    c.blocks.push(Block { what: "옹벽", pts: q.to_vec(), y0, y1, min, max });
                }
            }
            for (si, s) in rb.windows(2).enumerate() {
                let join = [if si == 0 { open(e.a) } else { [0.0; 2] }, if si + 2 == rb.len() { open(e.b) } else { [0.0; 2] }];
                let h = (s[0].half * len(s[0].n)).max(s[1].half * len(s[1].n)) + CUT;
                let (min, max) = bounds(&[s[0].p, s[1].p]);
                for k in cells([min[0] - h, min[1] - h], [max[0] + h, max[1] + h]) {
                    c.gd[k].push(c.decks.len() as u16);
                }
                c.decks.push(Deck { a: s[0].p, b: s[1].p, ya: s[0].y, yb: s[1].y, half: [s[0].half, s[1].half], sa: s[0].side, sb: s[1].side, tunnel: bored(&s[0], &s[1]), soil: s[0].bare && s[1].bare, pit: if s[0].vf & s[1].vf & roads::PIT != 0 { s[0].vf } else { 0 }, foot: e.k >= 9, e: ei as u16, end: [s[0].end, s[1].end], plane: [s[0].plane, s[1].plane], bare: [s[0].bare, s[1].bare], lean: [s[0].lean, s[1].lean], n: [s[0].n, s[1].n], tip: [si == 0, si + 2 == rb.len()], join, brow: [0, 1].map(|k| roads::verge(&s[0], k)), tie: !bored(&s[0], &s[1]), cut: if e.k > 7 || bored(&s[0], &s[1]) { 0.0 } else if (s[0].vf | s[1].vf) & 1 != 0 { 8.0 } else { 14.0 } });
            }
        }
        c
    }
    /// 가로수와 기둥을 세운다. 화면에 놓은 것과 같은 목록을 쓴다.
    pub fn plant(mut self, m: &crate::props::PropMesh) -> Self {
        let mut stand = |p: V2, r: f32, y: f32, h: f32, what: &'static str| {
            for k in cells([p[0] - r, p[1] - r], [p[0] + r, p[1] + r]) {
                self.gp[k].push(self.posts.len() as u16);
            }
            self.posts.push((p, r, y - 0.5, y + h, what));
        };
        for p in &m.masts {
            stand([p[0], p[2]], 0.15, p[1], 6.0, "기둥");
        }
        for v in &m.cars {
            let [hl, hw] = crate::parked::size(v.kind);
            for k in [-1.0f32, 0.0, 1.0] {
                stand([v.at[0] + v.dir[0] * (hl - hw) * k, v.at[2] + v.dir[1] * (hl - hw) * k], hw, v.at[1], 1.45, "세운 차");
            }
        }
        for i in &m.inst {
            let (r, h) = match (i.id as usize).checked_sub(crate::props::TREES as usize) {
                None => (0.17 * i.scale.clamp(0.6, 1.8), 3.0),
                Some(k) => match stout(crate::props::THINGS[k].0) {
                    Some(v) => v,
                    None => continue,
                },
            };
            stand([i.at[0], i.at[2]], r, i.at[1], h, (i.id as usize).checked_sub(crate::props::TREES as usize).map_or("나무", |k| crate::props::THINGS[k].0));
        }
        self
    }
    fn cell(&self, p: V2) -> usize {
        let f = |v: f32| (((v + M) / GC) as i32).clamp(0, GN as i32 - 1) as usize;
        f(p[1]) * GN + f(p[0])
    }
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
        let f = |v: f32| ((v - NEAR) / TILE).floor() as i32..=((v + NEAR) / TILE).floor() as i32;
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
    /// 지하차도로 내려가는 트인 자리의 노면 높이. 하늘이 보이는 곳이라 땅속이 아니다
    pub fn trench(&self, x: f32, z: f32) -> Option<f32> {
        let mut hole: Option<f32> = None;
        self.each(x, z, |c, p| if c.pit {
            for i in &c.gd[c.cell(p)] {
                let d = &c.decks[*i as usize];
                if d.pit & roads::OPEN == 0 { continue }
                let Some((t, q)) = roads::foot(d.a, d.b, d.n[0], d.n[1], p) else { continue };
                if !(-1e-3..=1.001).contains(&t) || q.abs() > lerp(d.half[0], d.half[1], t) + if q < 0.0 { d.brow[0] } else { d.brow[1] } { continue }
                let k = (q > 0.0) as usize;
                let (m, e) = (lerp(d.ya, d.yb, t), lerp(d.sa[k], d.sb[k], t));
                let y = m + (e - m) * (q.abs() / lerp(d.half[0], d.half[1], t).max(0.5)).min(1.0);
                if hole.is_none_or(|h| y < h) { hole = Some(y) }
            }
        });
        hole
    }
    /// ref_y 근처에서 밟을 수 있는 면. 다리 위와 아래를 구분한다.
    pub fn ground(&self, x: f32, z: f32, ref_y: f32) -> Ground {
        self.surface(x, z, ref_y, ref_y + 0.45, true)
    }
    /// 바퀴가 닿을 면. y=지금 바퀴가 닿아 있는 높이. 보행교로는 올라가지 않는다.
    pub fn road(&self, x: f32, z: f32, y: f32) -> Ground {
        self.surface(x, z, y, y + 0.55, false)
    }
    fn surface(&self, x: f32, z: f32, ref_y: f32, step: f32, foot: bool) -> Ground {
        let w = &self.world;
        let moved = w.verge(x, z);
        let ty = w.hills(x, z) + moved;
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
        // 청계천: 다리 위가 아니면 바닥은 물가로 내려간다
        let bed = w.brook.as_ref().and_then(|b| b.bed(x, z)).filter(|b| !(b.span && ref_y > ty.min(b.top) - 1.6));
        if let Some(b) = &bed {
            (base, water) = (b.y, b.water);
            surface = if b.water { Surface::Water } else { Surface::Walk };
        }
        let mut water = water || bed.is_some();
        if let Some(y) = w.monuments.iter().filter_map(|m| m.valley.as_ref()).find_map(|v| v.bed(x, z)) {
            (base, surface, water) = (y, Surface::Walk, true);
        }
        // 지하차도의 트인 자리는 땅이 도려내져 있다: 노면이 곧 땅이다
        let mut ty = ty;
        let hole = self.trench(x, z).filter(|y| *y < ty + ROAD_LIFT);
        if let Some(y) = hole { (ty, base, surface, water) = (y - ROAD_LIFT, y, Surface::Road, false) }
        let mut best = Ground { y: base, normal: if water { [0.0, 1.0, 0.0] } else { w.normal(x, z) }, surface, deck: hole.is_some() };
        let mut have = base <= step;
        // 구간 끝의 둥근 자리: 이어지는 면이 없을 때만 쓴다 (넓은 비탈에서 옆 구간 높이가 섞이지 않게)
        let mut cap: Option<Ground> = None;
        // 길이 굽은 바깥쪽의 쐐기꼴 틈에서 가장 가까운 구간의 끝
        let mut wedge: Option<(Ground, f32)> = None;
        let (mut tcap, mut tube): (Option<(Ground, f32)>, bool) = (None, false);
        // 이 자리에 겹친 노면들: 길 번호, 가운데에서 떨어진 거리, 높이, 법선, 몫. 겹친 곳은 섞어서 턱 없이 넘어간다
        let mut laps: [((usize, u16), f32, f32, V3, f32, f32); 8] = [((0, 0), 0.0, 0.0, [0.0, 1.0, 0.0], 0.0, 0.0); 8];
        let mut nl = 0;
        let mut land = false;
        // 땅에 붙은 길 위: 이웃한 길의 둥근 끝이 넘어오지 않는다
        let mut soil = false;
        let mut bank = f32::MAX;
        let mut fill: Option<Ground> = None;
        self.each(x, z, |c, p| {
            for (f, a, b) in &c.fills {
                if p[0] < a[0] - 0.1 || p[1] < a[1] - 0.1 || p[0] > b[0] + 0.1 || p[1] > b[1] + 0.1 { continue }
                if let Some((y, normal)) = f.at(p, 0.06).filter(|v| v.0 <= step && fill.is_none_or(|f| v.0 > f.y)) {
                    fill = Some(Ground { y, normal, surface: Surface::Road, deck: true });
                }
            }
            let me = c as *const TileCollider as usize;
            for i in &c.gd[c.cell(p)] {
                let d = &c.decks[*i as usize];
                if d.foot && !foot || d.tunnel && bed.is_some() {
                    continue;
                }
                let Some((t, x)) = crate::roads::foot(d.a, d.b, d.n[0], d.n[1], p) else { continue };
                let far = (t > 0.5) as usize;
                let end = !(-1e-3..=1.001).contains(&t);
                if end && !d.tip[far] { continue }
                let t = t.clamp(0.0, 1.0);
                let half = lerp(d.half[0], d.half[1], t);
                // 가운데에서 떨어진 거리. 구간 끝을 지난 둥근 자리에서는 끝점까지의 거리
                let away = sub(p, [d.a, d.b][far]);
                let u = norm(sub(d.b, d.a));
                let off = if end { len(away) } else { x.abs() };
                if d.soil {
                    soil |= !end && !d.foot && off <= half;
                    continue;
                }
                if off > half + if d.pit != 0 { 0.4 } else if d.tunnel { 1.0 } else { 0.05 } {
                    if d.cut > 0.0 && !end && off < half + CUT {
                        let k = (x > 0.0) as usize;
                        // 몇 cm 차이는 그대로 두고, 뚜렷이 낮은 길 옆만 깎는다
                        let (e, g) = (lerp(d.sa[k], d.sb[k], t), ty + ROAD_LIFT);
                        bank = bank.min(g - (g - e).max(0.0) * (1.0 - (off - half) / CUT) * smoothstep(0.25, 0.7, g - e));
                    }
                    continue;
                }
                let k = (if end { dot(away, right(u)) } else { x } > 0.0) as usize;
                // 가로 기울기: 가운데에서 가장자리까지
                let lean = (lerp(d.sa[k], d.sb[k], t) - lerp(d.ya, d.yb, t)) / half.max(0.5);
                let y = lerp(d.ya, d.yb, t) + lean * off.min(half);
                let mut cand = Ground {
                    y,
                    normal: {
                        let l = len(sub(d.b, d.a)).max(0.5);
                        let s = (d.yb - d.ya) / l;
                        let (r, c) = (right(u), if k == 1 { lean } else { -lean });
                        norm3([-u[0] * s - r[0] * c, 1.0, -u[1] * s - r[1] * c])
                    },
                    surface: Surface::Road,
                    deck: true,
                };
                let v = d.join[far];
                let bent = end && v != [0.0; 2] && dot(away, v) <= 0.01;
                // 마디에서 함께 따르는 기울기를 알면 굽은 바깥쪽도 그 판 위다. 이웃 타일의 길은 여기서 보이지 않아 굽었다고 잘못 볼 수 있다
                if end && (!bent || d.plane[far].is_some() && !d.bare[far]) {
                    let v = dot(away, norm(d.n[far]));
                    cand.y = if d.bare[far] { ty + ROAD_LIFT } else if let Some(g) = d.plane[far] { [d.ya, d.yb][far] + dot(g, away) } else {
                        let (y, l) = ([d.ya, d.yb][far] + d.lean[far][(v > 0.0) as usize] * v.abs(), len(sub(d.b, d.a)).max(0.5));
                        let s = if far == 1 { 1.0 } else { -1.0 };
                        if d.tunnel || d.end[far][1] >= 0.5 { y } else { crate::roads::beyond(y, (d.yb - d.ya) * s / l, (dot(away, u) * s).max(0.0), ty + ROAD_LIFT) }
                    };
                }
                let y = cand.y;
                if !d.foot {
                    land |= d.tie;
                    let key = (me, d.e);
                    let i = laps[..nl].iter().position(|v| v.0 == key).unwrap_or(nl);
                    if i < 8 && (i == nl || laps[i].1 > off) {
                        nl = nl.max(i + 1);
                        laps[i] = (key, off, y, cand.normal, crate::roads::share(half - off, [lerp(d.end[0][0], d.end[1][0], t), lerp(d.end[0][1], d.end[1][1], t)]), half - off);
                    }
                }
                // 굴 입구에서는 덮인 땅이 아니라 굴 바닥을 따라간다
                let inside_tunnel = d.tunnel && ty > y + 0.2 && ref_y - y < if ref_y < ty - 1.5 { TUNNEL_H } else { 1.3 } && ref_y - y > -TUNNEL_H;
                if end && !inside_tunnel {
                    if y <= step && bent && wedge.is_none_or(|w| off < w.1) {
                        wedge = Some((cand, off));
                    }
                    if y <= step && cap.is_none_or(|c| y > c.y) {
                        cap = Some(cand);
                    }
                    continue;
                }
                if end && inside_tunnel {
                    tcap = tcap.filter(|c| c.1 <= off).or(Some((cand, off)));
                    continue;
                }
                if inside_tunnel {
                    // 굴 위로 굴이 지나면 발밑에 가까운 쪽의 굴 바닥이다
                    if tube && (y > step || best.y > y && best.y <= step) { continue }
                    tube = true;
                }
                // 땅에 붙은 길은 땅보다 조금 낮아도 길이 이긴다: 그 밑의 땅은 그림에서도 내려간다 (terrain.rs의 graded)
                let bed_ = !best.deck && !water && !d.foot && best.surface != Surface::Roof && y <= step && y > base - if d.tunnel { 0.26 } else { d.cut.max(1.2) };
                if inside_tunnel || bed_ || (y <= step && (!have || y > best.y)) || (!have && y < best.y) {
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
        if soil && !best.deck { (cap, wedge) = (None, None) }
        // 땅보다 낮은 길의 옆은 깎아 낸 비탈이다
        if !best.deck && !water && best.surface != Surface::Roof && bank < best.y { (best.y, have) = (bank, have || bank <= step) }
        if let Some((c, _)) = tcap && !tube {
            best = c;
            have = true;
            cap = None;
        }
        if let Some(f) = fill && best.surface != Surface::Roof && (!have || !best.deck && f.y > best.y - 0.5 || f.y > best.y + 0.5) {
            return f;
        }
        if let Some((c, _)) = wedge && !best.deck && best.surface != Surface::Roof && c.y > best.y - 0.5 {
            (best, have, cap) = (c, true, None);
        }
        if let Some(c) = cap && (!have || c.y - best.y > 0.9 || !best.deck && !water && best.surface != Surface::Roof && c.y > best.y - 1.2) {
            best = c;
        }
        if best.deck && nl > 0 {
            let wide = laps[..nl].iter().filter(|v| crate::roads::kin(v.2 - best.y) > 0.5).fold(0.0f32, |m, v| m.max(v.5));
            let g = if land && !water { crate::roads::tie(best.y, ty + ROAD_LIFT, wide, moved) } else { 0.0 };
            let (mut y, mut n, mut s) = ((ty + ROAD_LIFT) * g, mul3(w.normal(x, z), g), g);
            for v in &laps[..nl] {
                let k = v.4 * crate::roads::kin(v.2 - best.y);
                y += v.2 * k;
                n = add3(n, mul3(v.3, k));
                s += k;
            }
            if s > 0.0 { (best.y, best.normal) = (y / s, norm3(n)) }
        }
        best
    }
    /// 원통(반지름 r, y~y+h)이 건물에 파고든 만큼 밀어낼 벡터. 부딪히지 않으면 None.
    pub fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<V2> {
        self.press(x, z, y, h, r, true)
    }
    /// 이 자리를 막는 것의 이름 (점검용)
    pub fn blocker(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> &'static str {
        let mut best = ("벽", 0.0);
        self.each(x, z, |c, p| {
            for b in &c.blocks {
                if b.min[0] > p[0] + r || b.max[0] < p[0] - r || b.min[1] > p[1] + r || b.max[1] < p[1] - r || y > b.y1 - 0.35 || y + h < b.y0 {
                    continue;
                }
                let d = (0..b.pts.len()).map(|k| len(sub(closest(b.pts[k], b.pts[(k + 1) % b.pts.len()], p).0, p))).fold(f32::MAX, f32::min);
                let v = if inside(&b.pts, p) { d + r } else { r - d };
                if v > best.1 {
                    best = (b.what, v);
                }
            }
            for (q, pr, y0, y1, what) in &c.posts {
                let v = r + pr - len(sub(p, *q));
                if v > best.1 && y < y1 - 0.15 && y + h > *y0 { best = (what, v) }
            }
        });
        best.0
    }
    /// 이 자리 칸에 걸린 노면 조각들 (점검용)
    pub fn decks_near(&self, x: f32, z: f32) -> Vec<String> {
        let mut o = Vec::new();
        self.each(x, z, |c, p| for i in &c.gd[c.cell(p)] {
            let d = &c.decks[*i as usize];
            let f = crate::roads::foot(d.a, d.b, d.n[0], d.n[1], p);
            o.push(format!("굴 {} 끝 {:?} 길이 {:.2} y {:.2} {:.2} 반폭 {:.1} {:.1} (t, 옆) {:?}", d.tunnel, d.tip, len(sub(d.b, d.a)), d.ya, d.yb, d.half[0], d.half[1], f));
        });
        o
    }
    /// 굴의 양옆 벽: 어느 굴의 안쪽도 아니면 가장 가까운 굴 안으로 밀어 넣는다. 굴 곁이 아니면 바깥 None.
    /// 굴 어귀의 하늘이 트인 노면 위라면 옆 굴로 끌려가지 않는다
    fn lining(&self, x: f32, z: f32, y: f32, r: f32) -> Option<Option<V2>> {
        let mut best: Option<(f32, V2)> = None;
        let mut open = false;
        self.each(x, z, |c, p| {
            for i in &c.gd[c.cell(p)] {
                let d = &c.decks[*i as usize];
                if d.soil { continue }
                let Some((t, q)) = crate::roads::foot(d.a, d.b, d.n[0], d.n[1], p) else { continue };
                let u = t.clamp(0.0, 1.0);
                // 하늘이 트인 지하차도에서는 옹벽 높이만큼 위까지도 그 안이다
                if (lerp(d.ya, d.yb, u) - y).abs() > if d.pit & roads::OPEN != 0 { 7.0 } else { 3.0 } { continue }
                if !d.tunnel {
                    open |= (-0.02..=1.02).contains(&t) && q.abs() < lerp(d.half[0], d.half[1], u) + 0.3;
                    continue;
                }
                let end = !(-1e-3..=1.001).contains(&t);
                if end && !d.tip[(t > 0.5) as usize] { continue }
                let off = if end { len(sub(p, [d.a, d.b][(t > 0.5) as usize])) } else { q.abs() };
                let room = lerp(d.half[0], d.half[1], u) + match (d.pit, q > 0.0) {
                    (0, _) => 0.85,
                    (v, k) if v & roads::OPEN == 0 => { let _ = k; 0.3 }
                    (v, k) if v & roads::BARE[k as usize] != 0 => 2.0,
                    _ => 0.05,
                } - r - off;
                if best.is_none_or(|b| room > b.0) {
                    let to = if end { sub([d.a, d.b][(t > 0.5) as usize], p) } else { mul([lerp(d.n[0][0], d.n[1][0], u), lerp(d.n[0][1], d.n[1][1], u)], -q.signum()) };
                    best = Some((room, norm(to)));
                }
            }
        });
        best.map(|b| (b.0 < 0.0 && !open).then(|| mul(b.1, -b.0)))
    }
    fn press(&self, x: f32, z: f32, y: f32, h: f32, r: f32, posts: bool) -> Option<V2> {
        // 굴 속에서는 위에 선 건물에 부딪히지 않는다
        let deep = self.world.height(x, z) - (y + h);
        if deep > 0.0 && !self.world.brook.as_ref().is_some_and(|b| b.inside(x, z)) {
            match self.lining(x, z, y, r) {
                Some(v) => return v,
                None if deep > 1.2 => return None,
                None => {}
            }
        }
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
            if posts {
                let mut last = usize::MAX;
                for (dx, dz) in [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)] {
                    let k = c.cell([p[0] + dx, p[1] + dz]);
                    if k == last {
                        continue;
                    }
                    last = k;
                    for i in &c.gp[k] {
                        let (q, pr, y0, y1, _) = c.posts[*i as usize];
                        let d = sub(p, q);
                        let l = len(d);
                        if l >= r + pr || y > y1 - 0.15 || y + h < y0 {
                            continue;
                        }
                        let v = mul(if l > 1e-3 { mul(d, 1.0 / l) } else { [1.0, 0.0] }, r + pr - l);
                        if best.is_none_or(|b| len(v) > len(b)) {
                            best = Some(v);
                        }
                    }
                }
            }
        });
        best
    }
    /// 이 점이 건물 안이나 땅속인지 (카메라, 비행기 충돌).
    pub fn solid(&self, x: f32, y: f32, z: f32) -> bool {
        // 가는 기둥과 나무줄기는 카메라를 막지 않는다
        self.press(x, z, y, 0.1, 0.05, false).is_some()
    }
    /// p에서 s 쪽(해)을 볼 때 far 안의 건물에 가리는지.
    pub fn shaded(&self, p: V3, s: V3, far: f32) -> bool {
        let mut hit = false;
        self.each(p[0], p[2], |c, o| {
            for b in &c.blocks {
                if hit || b.y1 < p[1] {
                    continue;
                }
                let (mut t0, mut t1) = (0.0f32, far);
                for (o, d, lo, hi) in [(o[0], s[0], b.min[0], b.max[0]), (o[1], s[2], b.min[1], b.max[1])] {
                    if d.abs() < 1e-5 {
                        if o < lo || o > hi {
                            t1 = -1.0;
                        }
                        continue;
                    }
                    let (a, e) = ((lo - o) / d, (hi - o) / d);
                    t0 = t0.max(a.min(e));
                    t1 = t1.min(a.max(e));
                }
                if t0 < t1 && p[1] + s[1] * t0 < b.y1 && p[1] + s[1] * t1 > b.y0 {
                    // 비스듬한 건물은 둘레 상자보다 작다: 지나는 길의 몇 곳이 정말 안쪽인지 본다
                    hit = (1..8).any(|i| {
                        let t = t0 + (t1 - t0) * i as f32 / 8.0;
                        let y = p[1] + s[1] * t;
                        y < b.y1 && y > b.y0 && inside(&b.pts, [o[0] + s[0] * t, o[1] + s[2] * t])
                    });
                }
            }
        });
        hit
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
pub fn in_poly(q: &Poly, p: V2) -> bool {
    q.rings.first().is_some_and(|r| inside(r, p)) && !q.rings[1..].iter().any(|r| inside(r, p))
}
