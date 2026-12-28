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
    /// 사람만 다니는 다리와 계단
    foot: bool,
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
    /// 가로수 줄기와 기둥: 자리, 반지름, 아래와 위
    posts: Vec<(V2, f32, f32, f32)>,
    gp: Vec<Vec<u16>>,
}
/// 부딪히는 거리 시설의 반지름과 높이(m).
fn stout(name: &str) -> Option<(f32, f32)> {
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
        let mut c = TileCollider { o, cover: t.cover.clone(), blocks: vec![], decks: vec![], walks: t.sidewalks.clone(), waters: t.waters.clone(), gb: vec![vec![]; GN * GN], gd: vec![vec![]; GN * GN], posts: vec![], gp: vec![vec![]; GN * GN] };
        for b in &t.buildings {
            if b.kind == 12 {
                continue;
            }
            let (min, max) = bounds(&b.pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            c.blocks.push(Block { pts: b.pts.clone(), y0: if b.lift > 0.1 { b.base + b.lift } else if b.open > 0.0 { b.base + b.open } else { b.low - 3.0 }, y1: b.base + b.height, min, max });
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
                c.blocks.push(Block { pts, y0, y1, min, max });
            };
            match h.front {
                crate::yard::Front::Piloti => {
                    let [cu, co, chu, cho] = h.core();
                    put(cu, co - cho, chu, cho, b.low - 3.0, b.base + b.open);
                    for [u, o] in h.posts() {
                        put(u, o, 0.24, 0.24, b.low - 3.0, b.base + b.open);
                    }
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
            c.blocks.push(Block { pts, y0: a.min(b) - 2.0, y1: a.max(b) + f.h, min, max });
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
                    c.blocks.push(Block { pts, y0: y + up, y1: y + if kind == 'O' { 1.6 } else { 3.4 }, min, max });
                }
                continue;
            }
            let pts: Vec<V2> = [(-3.5, -z1), (x1, -z1), (x1, z1), (-3.5, z1)].iter().map(|(x, z)| crate::street::local(e.p, e.d, *x, *z)).collect();
            let (min, max) = bounds(&pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            let y = w.height(o[0] + e.p[0], o[1] + e.p[1]);
            c.blocks.push(Block { pts, y0: y - 3.0, y1: y + if kind == 'O' { 1.6 } else { 3.4 }, min, max });
        }
        for (pts, y0, y1) in crate::street::slab_blocks(w, t) {
            let (min, max) = bounds(&pts);
            for k in cells(min, max) {
                c.gb[k].push(c.blocks.len() as u16);
            }
            c.blocks.push(Block { pts, y0, y1, min, max });
        }
        if let Some(b) = w.brook.as_ref().filter(|_| crate::brook::near(t)) {
            for (pts, y0, y1) in b.blocks(o) {
                let (min, max) = bounds(&pts);
                for k in cells(min, max) {
                    c.gb[k].push(c.blocks.len() as u16);
                }
                c.blocks.push(Block { pts, y0, y1, min, max });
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
                c.blocks.push(Block { pts, y0: y + y0, y1: y + y1, min, max });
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
                c.blocks.push(Block { pts, y0, y1, min, max });
            }
        }
        for e in &t.edges {
            if e.k == 8 || e.low() || !e.pts.iter().any(|p| !p[1].is_nan()) {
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
                c.decks.push(Deck { a: s[0].p, b: s[1].p, ya: s[0].y, yb: s[1].y, half: h, tunnel: (s[0].vf | s[1].vf) & 2 != 0, foot: e.k >= 9 });
            }
        }
        c
    }
    /// 가로수와 기둥을 세운다. 화면에 놓은 것과 같은 목록을 쓴다.
    pub fn plant(mut self, m: &crate::props::PropMesh) -> Self {
        let mut stand = |p: V2, r: f32, y: f32, h: f32| {
            for k in cells([p[0] - r, p[1] - r], [p[0] + r, p[1] + r]) {
                self.gp[k].push(self.posts.len() as u16);
            }
            self.posts.push((p, r, y - 0.5, y + h));
        };
        for p in &m.masts {
            stand([p[0], p[2]], 0.15, p[1], 6.0);
        }
        for v in &m.cars {
            let [hl, hw] = crate::parked::size(v.kind);
            for k in [-1.0f32, 0.0, 1.0] {
                stand([v.at[0] + v.dir[0] * (hl - hw) * k, v.at[2] + v.dir[1] * (hl - hw) * k], hw, v.at[1], 1.45);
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
            stand([i.at[0], i.at[2]], r, i.at[1], h);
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
        self.surface(x, z, ref_y, ref_y + 0.45, true)
    }
    /// 바퀴가 닿을 면. y=지금 바퀴가 닿아 있는 높이. 보행교로는 올라가지 않는다.
    pub fn road(&self, x: f32, z: f32, y: f32) -> Ground {
        self.surface(x, z, y, y + 0.55, false)
    }
    fn surface(&self, x: f32, z: f32, ref_y: f32, step: f32, foot: bool) -> Ground {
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
        let mut best = Ground { y: base, normal: if water { [0.0, 1.0, 0.0] } else { w.normal(x, z) }, surface, deck: false };
        let mut have = base <= step;
        // 구간 끝의 둥근 자리: 이어지는 면이 없을 때만 쓴다 (넓은 비탈에서 옆 구간 높이가 섞이지 않게)
        let mut cap: Option<Ground> = None;
        self.each(x, z, |c, p| {
            for i in &c.gd[c.cell(p)] {
                let d = &c.decks[*i as usize];
                if d.foot && !foot || d.tunnel && bed.is_some() {
                    continue;
                }
                let (q, t) = closest(d.a, d.b, p);
                let away = sub(p, q);
                if len(away) > d.half + 0.05 {
                    continue;
                }
                let end = (t <= 0.0 || t >= 1.0) && dot(away, norm(sub(d.b, d.a))).abs() > 0.06;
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
                // 굴 입구에서는 덮인 땅이 아니라 굴 바닥을 따라간다
                let inside_tunnel = d.tunnel && ty > y + 0.2 && ref_y - y < if ref_y < ty - 1.5 { TUNNEL_H } else { 1.3 } && ref_y - y > -TUNNEL_H;
                if end && !inside_tunnel {
                    if y <= step && cap.is_none_or(|c| y > c.y) {
                        cap = Some(cand);
                    }
                    continue;
                }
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
        if let Some(c) = cap && (!have || c.y - best.y > 0.9) {
            best = c;
        }
        best
    }
    /// 원통(반지름 r, y~y+h)이 건물에 파고든 만큼 밀어낼 벡터. 부딪히지 않으면 None.
    pub fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<V2> {
        self.press(x, z, y, h, r, true)
    }
    fn press(&self, x: f32, z: f32, y: f32, h: f32, r: f32, posts: bool) -> Option<V2> {
        // 굴 속에서는 위에 선 건물에 부딪히지 않는다
        if y + h < self.world.height(x, z) - 1.2 && !self.world.brook.as_ref().is_some_and(|b| b.inside(x, z)) {
            return None;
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
                        let (q, pr, y0, y1) = c.posts[*i as usize];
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
