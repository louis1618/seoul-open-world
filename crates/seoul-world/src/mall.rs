//! 걸어 들어가는 큰 건물의 실내: 롯데월드몰, 롯데백화점, 롯데월드 어드벤처.
//! 도면은 tools/31_malls.py가 짜서 malls.json에 적는다. 재질은 지하철역과 같은 hall.wesl을 쓴다.
use crate::{depot::*, fit::*, metro::Ramp, util::*};
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

/// 비치는 천창, 은은하게 빛나는 간판 바탕
pub const SKY: u8 = 22;
pub const LIT: u8 = 23;
/// 물건이 놓인 선반 그림: 멀리 있는 가게의 벽
pub const SHELF: u8 = 24;

#[derive(Deserialize)]
struct RawFloor {
    y: f32,
    h: f32,
    ring: Vec<f32>,
    inner: Vec<Vec<f32>>,
    holes: Vec<Vec<f32>>,
    up: Vec<Vec<f32>>,
    look: u8,
}
#[derive(Deserialize)]
struct Raw {
    name: String,
    at: V2,
    floors: Vec<RawFloor>,
    walls: Vec<[f32; 7]>,
    shops: Vec<(f32, f32, f32, f32, f32, f32, u8, u8, String, u8)>,
    ramps: Vec<[f32; 9]>,
    rails: Vec<[f32; 5]>,
    cols: Vec<[f32; 5]>,
    props: Vec<(String, f32, f32, f32, f32, f32, f32)>,
    paths: Vec<Vec<f32>>,
    links: Vec<(String, f32, f32, f32, f32, f32)>,
    cuts: Vec<[f32; 6]>,
    sky: Vec<Vec<f32>>,
    #[serde(default)]
    vault: Vec<f32>,
    #[serde(default)]
    rink: Vec<f32>,
}
pub struct Floor {
    pub y: f32,
    pub h: f32,
    pub ring: Vec<V2>,
    pub inner: Vec<Vec<V2>>,
    pub holes: Vec<Vec<V2>>,
    /// 천장이 뚫린 자리
    pub up: Vec<Vec<V2>>,
    look: u8,
    min: V2,
    max: V2,
}
/// 유리창 하나와 그 뒤의 방
#[derive(Clone)]
pub struct Stall {
    pub at: V3,
    pub out: V2,
    pub wide: f32,
    pub trade: u8,
    pub seed: u8,
    pub name: String,
}
/// 역 대합실의 벽을 트는 자리: 역 이름, 벽 위의 점, 건물로 가는 쪽, 너비
pub struct Link {
    pub station: String,
    pub p: V2,
    pub d: V2,
    pub w: f32,
}
pub struct Prop {
    pub kind: String,
    pub at: V3,
    pub d: V2,
    pub v: f32,
}
#[derive(Clone, Copy)]
struct Wall {
    a: V2,
    b: V2,
    ya: f32,
    yb: f32,
    h: f32,
}
pub struct Mall {
    pub name: String,
    pub at: V2,
    pub floors: Vec<Floor>,
    pub stalls: Vec<Stall>,
    pub ramps: Vec<(Ramp, bool)>,
    /// 문밖의 낮은 계단 (모양은 외벽 모형에 있다)
    steps: Vec<Ramp>,
    pub props: Vec<Prop>,
    /// 사람들이 도는 길 (높이, 닫힌 꺾은선)
    pub paths: Vec<(f32, Vec<V2>)>,
    pub links: Vec<Link>,
    /// 1층 바닥 밑의 땅을 도려낼 세모들
    pub cuts: Vec<[V2; 3]>,
    rails: Vec<(V2, V2, f32)>,
    cols: Vec<(V2, f32, f32, f32)>,
    plain: Vec<(V2, V2, f32, f32, bool)>,
    sky: Vec<(f32, Vec<V2>)>,
    vault: Vec<f32>,
    rink: Option<(f32, Vec<V2>)>,
    pub min: V2,
    pub max: V2,
    walls: Vec<Wall>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}
fn cell(p: V2) -> (i32, i32) {
    ((p[0] / 8.0).floor() as i32, (p[1] / 8.0).floor() as i32)
}
fn pts(a: &[f32]) -> Vec<V2> {
    a.chunks_exact(2).map(|c| [c[0], c[1]]).collect()
}
/// 타일의 땅이나 보도에서 실내 바닥이 놓일 자리를 도려낸다
pub fn carve(w: &crate::World, o: V2, m: &mut crate::mesh::MeshBuf) {
    for q in w.malls.iter().filter(|q| q.near(o[0] + 256.0, o[1] + 256.0, 256.0)) {
        for c in &q.cuts {
            let t = c.map(|p| sub(p, o));
            if t.iter().any(|p| p[0] > -1.0) && t.iter().any(|p| p[1] > -1.0) && t.iter().any(|p| p[0] < 513.0) && t.iter().any(|p| p[1] < 513.0) {
                m.cut3(t);
            }
        }
    }
}
fn ramp(r: &[f32; 9]) -> Ramp {
    Ramp { a: [r[0], r[1]], d: [r[2], r[3]], run: r[4], hw: r[5], y0: r[6], y1: r[7], fold: false }
}
/// 유리창 높이
const PANE: f32 = 2.92;

pub fn load(dir: &Path) -> Result<Vec<Mall>, String> {
    let raw: Vec<Raw> = serde_json::from_slice(&std::fs::read(dir.join("malls.json")).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    Ok(raw.into_iter().map(Mall::new).collect())
}
impl Mall {
    fn new(r: Raw) -> Mall {
        let floors: Vec<Floor> = r.floors.iter().map(|f| {
            let ring = pts(&f.ring);
            let (min, max) = crate::collide::bounds(&ring);
            Floor { y: f.y, h: f.h, ring, inner: f.inner.iter().map(|q| pts(q)).collect(), holes: f.holes.iter().map(|q| pts(q)).collect(), up: f.up.iter().map(|q| pts(q)).collect(), look: f.look, min, max }
        }).collect();
        let mut m = Mall {
            name: r.name, at: r.at,
            min: floors.iter().fold([f32::MAX; 2], |a, f| [a[0].min(f.min[0]), a[1].min(f.min[1])]),
            max: floors.iter().fold([f32::MIN; 2], |a, f| [a[0].max(f.max[0]), a[1].max(f.max[1])]),
            floors,
            stalls: r.shops.into_iter().map(|s| Stall { at: [s.0, s.1, s.2], out: [s.3, s.4], wide: s.5, trade: s.6, seed: s.7, name: s.8 }).collect(),
            ramps: r.ramps.iter().filter(|r| r[8] < 1.5).map(|r| (ramp(r), r[8] > 0.5)).collect(),
            steps: r.ramps.iter().filter(|r| r[8] > 1.5).map(ramp).collect(),
            props: r.props.into_iter().map(|p| Prop { kind: p.0, at: [p.1, p.2, p.3], d: [p.4, p.5], v: p.6 }).collect(),
            paths: r.paths.iter().map(|p| (p[0], pts(&p[1..]))).collect(),
            links: r.links.into_iter().map(|l| Link { station: l.0, p: [l.1, l.2], d: [l.3, l.4], w: l.5 }).collect(),
            cuts: r.cuts.iter().map(|c| [[c[0], c[1]], [c[2], c[3]], [c[4], c[5]]]).collect(),
            rails: r.rails.iter().map(|q| ([q[0], q[1]], [q[2], q[3]], q[4])).collect(),
            cols: r.cols.iter().map(|q| ([q[0], q[1]], q[2], q[3], q[4])).collect(),
            plain: r.walls.iter().map(|q| ([q[0], q[1]], [q[2], q[3]], q[4], q[5], q[6] > 0.5)).collect(),
            sky: r.sky.iter().map(|q| (q[0], pts(&q[1..]))).collect(),
            vault: r.vault,
            rink: (!r.rink.is_empty()).then(|| (r.rink[0], pts(&r.rink[1..]))),
            walls: vec![], cells: HashMap::new(),
        };
        m.fence();
        m
    }
    fn fence(&mut self) {
        let mut w: Vec<Wall> = self.plain.iter().map(|q| Wall { a: q.0, b: q.1, ya: q.2, yb: q.2, h: q.3 }).collect();
        w.extend(self.rails.iter().map(|q| Wall { a: q.0, b: q.1, ya: q.2, yb: q.2, h: 1.15 }));
        for (c, r, y0, y1) in &self.cols {
            let q: Vec<V2> = (0..8).map(|i| { let (s, k) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos(); add(*c, [k * r, s * r]) }).collect();
            w.extend((0..8).map(|i| Wall { a: q[i], b: q[(i + 1) % 8], ya: *y0, yb: *y0, h: y1 - y0 }));
        }
        for (r, moving) in &self.ramps {
            for s in [-1.0, 1.0] {
                let o = mul(right(r.d), s * r.hw);
                w.push(Wall { a: add(r.a, o), b: add(r.b(), o), ya: r.y0, yb: r.y1, h: if *moving { 1.1 } else { 2.4 } });
            }
            let t = 1.62 * r.run / (r.y1 - r.y0).max(0.1);
            if *moving && t < r.run - 0.5 {
                let (c, o) = (add(r.a, mul(r.d, t)), mul(right(r.d), r.hw));
                w.push(Wall { a: add(c, o), b: sub(c, o), ya: r.y0, yb: r.y0, h: 1.46 });
            }
        }
        for p in &self.props {
            let (hx, hz, h) = match p.kind.as_str() { "bench" => (0.95, 0.26, 0.45), "stand" => (0.80, 0.80, 1.0), "lamp" => (0.18, 0.18, 2.6), "sign" => (0.50, 0.16, 2.0), "kiosk" => (1.5, 1.1, 2.6), "counter" => (1.35, 0.75, 1.1), "carousel" => (6.4, 6.4, 3.0), "fountain" => (4.2, 4.2, 0.8), _ => continue };
            let q = [p.at[0], p.at[2]];
            let (u, v) = (mul(p.d, hx), mul(right(p.d), hz));
            let c = [add(add(q, u), v), add(sub(q, u), v), sub(sub(q, u), v), sub(add(q, u), v)];
            w.extend((0..4).map(|i| Wall { a: c[i], b: c[(i + 1) % 4], ya: p.at[1], yb: p.at[1], h }));
        }
        if let Some((y, q)) = &self.rink {
            w.extend((0..q.len()).map(|i| Wall { a: q[i], b: q[(i + 1) % q.len()], ya: *y, yb: *y, h: 1.2 }));
        }
        for (i, a) in w.iter().enumerate() {
            let n = (len(sub(a.b, a.a)) / 2.0).ceil().max(1.0) as i32;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let p = [lerp(a.a[0], a.b[0], t), lerp(a.a[1], a.b[1], t)];
                for (dx, dz) in [(-1.5, -1.5), (1.5, -1.5), (-1.5, 1.5), (1.5, 1.5)] {
                    let c = self.cells.entry(cell([p[0] + dx, p[1] + dz])).or_default();
                    if c.last() != Some(&(i as u32)) {
                        c.push(i as u32);
                    }
                }
            }
        }
        self.walls = w;
    }
    pub fn near(&self, x: f32, z: f32, r: f32) -> bool {
        x > self.min[0] - r && x < self.max[0] + r && z > self.min[1] - r && z < self.max[1] + r
    }
    /// 이 자리가 실내인가 (층의 바닥에서 위층 바닥까지)
    pub fn holds(&self, x: f32, z: f32, y: f32) -> bool {
        let q = [x, z];
        self.near(x, z, 0.5)
            && (self.floors.iter().any(|f| y > f.y - 0.6 && y < f.y + f.h + 1.3 && x > f.min[0] && x < f.max[0] && z > f.min[1] && z < f.max[1] && inside(&f.ring, q) && !f.inner.iter().any(|i| inside(i, q)))
                || self.ramps.iter().any(|(r, _)| r.y(q).is_some_and(|h| (h - y).abs() < 1.8))
                || self.sky.iter().any(|(top, p)| y < *top && y > self.floors.last().unwrap().y && inside(p, q))
                || self.vault.len() > 6 && y > self.floors.last().unwrap().y && y < self.vault[7] && inside(&self.floors.last().unwrap().ring, q))
    }
    /// 문밖 계단의 높이
    pub fn step(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        self.steps.iter().find_map(|r| r.y([x, z])).filter(|h| *h <= y + 0.55 && *h > y - 2.0)
    }
    pub fn ground(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let q = [x, z];
        let mut best: Option<f32> = None;
        let mut put = |h: f32| if h <= y + 0.55 && best.is_none_or(|b| h > b) { best = Some(h) };
        for (r, _) in &self.ramps {
            if let Some(h) = r.y(q) {
                put(h);
            }
        }
        for f in self.floors.iter().filter(|f| f.y <= y + 0.55) {
            if x > f.min[0] && x < f.max[0] && z > f.min[1] && z < f.max[1] && inside(&f.ring, q) && !f.inner.iter().chain(&f.holes).any(|i| inside(i, q)) {
                put(f.y);
            }
        }
        best
    }
    pub fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<V2> {
        let q = [x, z];
        self.cells.get(&cell(q))?.iter().find_map(|i| {
            let w = &self.walls[*i as usize];
            let (c, t) = closest(w.a, w.b, q);
            let d = sub(q, c);
            let l = len(d);
            let base = lerp(w.ya, w.yb, t);
            (l < r && y + h > base + 0.05 && y < base + w.h).then(|| if l > 1e-4 { mul(d, (r - l) / l) } else { mul(right(norm(sub(w.b, w.a))), r) })
        })
    }

    /// 실내의 모양. 가게 안의 물건은 가까이 갔을 때 따로 놓는다 (game/mall.rs)
    pub fn build(&self) -> Parts {
        let o = self.at;
        let axis = self.ramps[0].0.d;
        let (mut p, mut f, mut g) = (Pen::new(o, axis), Pen::new(o, axis), Pen::new(o, axis));
        let mut words = vec![];
        let side = right(axis);
        let flat = move |q: V2| [dot(sub(q, o), axis), dot(sub(q, o), side)];
        let white = c(PAINT, 236, 234, 228);
        let last = self.floors.len() - 1;
        for (i, k) in self.floors.iter().enumerate() {
            let top = k.y + k.h;
            (p.top, f.top, g.top) = (top, top, top);
            let mut rings = vec![k.ring.clone()];
            rings.extend(k.inner.iter().cloned());
            let mut under = rings.clone();
            under.extend(k.holes.iter().cloned());
            f.plate(&under, k.y, true, &flat, c(FLOOR, HALL_L + k.look * 8, 0, 0));
            if !(i == last && !self.vault.is_empty()) {
                rings.extend(k.up.iter().cloned());
                p.plate(&rings, top, false, &flat, c(CEIL, HALL_L + 2 * 8, 0, 0));
            }
            // 바닥판의 두께: 뚫린 자리를 두르는 흰 띠와 빛줄기
            for h in &k.holes {
                let turn = area(h).signum();
                let low = self.floors[i.max(1) - 1].y + self.floors[i.max(1) - 1].h;
                let mut u = 0.0;
                for j in 0..h.len() {
                    let (a, b) = (h[j], h[(j + 1) % h.len()]);
                    let n = mul(right(norm(sub(b, a))), turn);
                    p.wall(a, b, [low; 2], [k.y; 2], low, u, n, white);
                    let e = mul(n, 0.012);
                    p.wall(add(a, e), add(b, e), [low + 0.16; 2], [low + 0.22; 2], low, u, n, c(LAMP, 255, 238, 206));
                    u += len(sub(b, a));
                }
            }
        }
        for (a, b, y, h, front) in &self.plain {
            let (d, l) = (norm(sub(*b, *a)), len(sub(*b, *a)));
            let n = mul(right(d), -1.0);
            // 방 안쪽을 가려 본다: 바닥이 있는 쪽이 앞
            let m = mul(add(*a, *b), 0.5);
            let k = self.floors.iter().find(|k| (k.y - y).abs() < 0.05).unwrap();
            let open = |q: V2| inside(&k.ring, q) && !k.inner.iter().any(|i| inside(i, q));
            let n = if open(add(m, mul(n, 0.3))) { n } else { mul(n, -1.0) };
            p.top = y + h;
            if *front {
                p.wall(*a, *b, [y + PANE + 0.02; 2], [y + h; 2], *y, 0.0, n, white);
                p.cube(add(m, mul(n, 0.05)), d, y + h - 0.10, l * 0.5, 0.05, 0.10, c(STEEL, 0, 0, 0));
            } else {
                p.wall(*a, *b, [*y; 2], [y + h; 2], *y, 0.0, n, tint(WALL, if h > &4.0 { [226, 222, 212] } else { [206, 204, 198] }));
                p.cube(add(m, mul(n, 0.012)), d, *y, l * 0.5, 0.012, 0.13, c(PAINT, 62, 62, 64));
            }
        }
        for s in &self.stalls {
            self.stall(s, &mut p, &mut g, &mut words);
        }
        for (r, moving) in &self.ramps {
            stairs(&mut p, r, &Flat { head: (2.5, 2.5), out: *moving, wall: if *moving { c(STEEL, 1, 0, 0) } else { tint(WALL, [214, 210, 200]) }, lid: if *moving { 0.0 } else { 1.0 } });
            if *moving {
                mover(&mut p, &mut g, r);
            }
        }
        for (a, b, y) in &self.rails {
            rail(&mut p, &mut g, *a, *b, *y, 1.12);
        }
        for (q, r, y0, y1) in &self.cols {
            p.top = *y1;
            p.drum(*q, *r, *y0, *y1, *y0, tint(GLAZE, [232, 230, 224]));
            p.drum(*q, r + 0.02, *y0, y0 + 0.16, *y0, c(STEEL, 0, 0, 0));
            p.drum(*q, r + 0.015, y1 - 0.30, y1 - 0.22, *y0, c(LAMP, 255, 236, 200));
        }
        for (y, q) in &self.sky {
            let base = self.floors[last].y + self.floors[last].h;
            let turn = area(q).signum();
            for j in 0..q.len() {
                let (a, b) = (q[j], q[(j + 1) % q.len()]);
                p.wall(a, b, [base; 2], [*y; 2], base, 0.0, mul(right(norm(sub(b, a))), turn), white);
            }
            p.plate(&[q.clone()], *y, false, &flat, c(SKY, 0, 0, 0));
        }
        if self.vault.len() > 7 {
            self.dome(&mut p);
        }
        if let Some((y, q)) = &self.rink {
            f.top = y + 6.0;
            f.plate(&[q.clone()], y + 0.03, true, &flat, c(FLOOR, HALL_L + 5 * 8, 0, 0));
            for j in 0..q.len() {
                let (a, b) = (q[j], q[(j + 1) % q.len()]);
                let d = norm(sub(b, a));
                let (m, l) = (mul(add(a, b), 0.5), len(sub(b, a)) * 0.5);
                p.cube(m, d, *y, l + 0.02, 0.05, 1.02, c(PAINT, 240, 241, 243));
                p.cube(m, d, y + 1.02, l + 0.02, 0.07, 0.07, c(PAINT, 196, 36, 48));
                p.cube(m, d, *y, l + 0.03, 0.06, 0.18, c(PAINT, 236, 186, 32));
                for s in [-1.0, 1.0] {
                    g.wall(a, b, [y + 1.09; 2], [y + 1.95; 2], *y, 0.0, mul(right(d), s), c(GLASS, 0, 0, 0));
                }
            }
        }
        for (i, x) in self.props.iter().enumerate() {
            self.prop(x, i as u32, &mut p, &mut g, &mut words);
        }
        for l in &self.links {
            // 역에서 오는 사람과 역으로 가는 사람이 보는 안내판
            let k = &self.floors[0];
            let (r, top) = (right(l.d), k.y + 3.0);
            let to = [text(self.name.clone(), 1.0)];
            let back = [Bit::Dot("2".into(), [0, 168, 77], [255; 3]), Bit::Dot("8".into(), [230, 24, 108], [255; 3]), text("잠실역", 1.0)];
            hang(&mut p, &mut words, add(l.p, mul(l.d, 3.0)), r, k.y + 2.36, 2.5, 0.42, top, 0.24, (&to, mul(l.d, -1.0)), Some(&back));
            p.top = top;
            // 통로의 두 벽에 광고판을 건다: 벽이 이어지는 데까지만
            let mut i = 0u32;
            for sg in [-1.0f32, 1.0] {
                let mut t = 7.5 + 3.0 * (sg > 0.0) as u8 as f32;
                while (-2..=2).all(|j| { let q = |v: f32| add(l.p, add(mul(l.d, t + j as f32 * 0.9), mul(r, sg * v))); let (a, b) = (q(l.w * 0.5 - 0.4), q(l.w * 0.5 + 0.8)); self.holds(a[0], a[1], k.y + 1.0) && !self.holds(b[0], b[1], k.y + 1.0) }) {
                    board(&mut p, add(l.p, add(mul(l.d, t), mul(r, sg * (l.w * 0.5 - 0.05)))), l.d, mul(r, -sg), k.y + 0.72, 1.45, 1.18, i * 5 + 2);
                    i += 1;
                    t += 6.4;
                }
            }
        }
        Parts { solid: p.m, floor: f.m, glass: g.m, words, tvs: vec![], o }
    }
    /// 가게 앞: 간판 띠, 유리와 트인 문, 뒤쪽 방의 빈 껍데기
    fn stall(&self, s: &Stall, p: &mut Pen, g: &mut Pen, words: &mut Vec<Word>) {
        let (q, n) = ([s.at[0], s.at[2]], s.out);
        let (d, y, hw) = (right(n), s.at[1], s.wide * 0.5);
        let h = self.floors.iter().find(|k| (k.y - y).abs() < 0.05).map_or(3.4, |k| k.h);
        p.top = y + h;
        let ink = [[22u8, 22, 24], [240, 238, 232], [28, 44, 92], [122, 24, 34], [24, 74, 56], [196, 160, 92], [232, 228, 220], [40, 40, 44]][s.seed as usize % 8];
        let dark = ink[0] as u32 + ink[1] as u32 + ink[2] as u32 > 420;
        // 간판 띠
        let hb = (h - PANE - 0.12).clamp(0.2, 0.86);
        p.cube(add(q, mul(n, 0.05)), d, y + PANE, hw, 0.07, hb, tint(if s.seed % 3 == 0 { LIT } else { PAINT }, ink));
        words.push(Word { at: p.at(add(q, mul(n, 0.130)), y + PANE + hb * 0.5), face: n, text: s.name.clone(), h: (hb * 0.62).min(0.40), wide: s.wide * 0.8, ink: if dark { [24, 24, 26] } else { [252, 250, 244] } });
        for t in [-1.0f32, 1.0] {
            p.cube(add(q, mul(d, t * (hw + 0.06))), d, y, 0.075, 0.12, PANE, tint(PAINT, ink));
        }
        // 뒤쪽 껍데기: 방이 놓이기 전이나 멀리서 보이는 밝은 방
        let deep = 5.45f32;
        let warm = match s.trade { 2 | 3 | 8 => [196u8, 160, 116], 4 | 1 => [214, 196, 164], 5 | 9 => [222, 214, 202], _ => [226, 226, 222] };
        let at = |u: f32, v: f32| add(add(q, mul(d, u)), mul(n, -v));
        let was = p.top;
        p.top = y + PANE + 0.05;
        let shelf = c(SHELF, warm[0], s.trade, s.seed);
        p.wall(at(-hw, deep), at(hw, deep), [y; 2], [y + PANE + 0.05; 2], y, 0.0, n, shelf);
        for t in [-1.0f32, 1.0] {
            p.wall(at(t * hw, 0.0), at(t * hw, deep), [y; 2], [y + PANE + 0.05; 2], y, 7.0, mul(d, -t), shelf);
        }
        let u = [[-hw, 0.0], [hw, 0.0], [hw, deep], [-hw, deep]];
        for (h, up) in [(-0.012f32, true), (PANE + 0.05, false)] {
            let v: [V3; 4] = std::array::from_fn(|i| p.at(at(u[i][0], u[i][1]), y + h));
            p.quad(v, u, [0.0, if up { 1.0 } else { -1.0 }, 0.0], if up { tint(PAINT, warm.map(|v| (v as f32 * 0.7) as u8)) } else { c(CEIL, WAY_L, 0, 0) });
        }
        p.top = was;
        // 유리: 가운데는 트인 문
        let door = 0.85f32.min(hw * 0.4);
        for t in [-1.0f32, 1.0] {
            let (a, b) = (add(q, mul(d, t * door)), add(q, mul(d, t * hw)));
            g.wall(a, b, [y + 0.10; 2], [y + PANE; 2], y, 0.0, n, c(GLASS, 0, 0, 0));
            p.cube(mul(add(a, b), 0.5), d, y, (hw - door) * 0.5, 0.05, 0.10, c(STEEL, 0, 0, 0));
            p.cube(a, d, y, 0.022, 0.03, PANE, c(STEEL, 0, 0, 0));
        }
    }
    /// 롯데월드의 둥근 유리 지붕: 청록 갈비뼈와 하늘
    fn dome(&self, p: &mut Pen) {
        let v = &self.vault;
        let (c0, a, hu, hw, y0, y1) = ([v[0], v[1]], [v[2], v[3]], v[4], v[5], v[6], v[7]);
        let b = right(a);
        let at = |u: f32, w: f32| add(add(c0, mul(a, u)), mul(b, w));
        let y = |t: f32| y0 + (y1 - y0) * (1.0 - t * t).max(0.0).sqrt().powf(0.9);
        let last = self.floors.last().unwrap();
        let base = last.y + last.h;
        let (nw, nu) = (14, 24);
        // 둘레를 따라 늘어선 동화 속 거리: 폭과 높이, 빛깔이 저마다 다른 집
        let walk = last.y;
        for (o, d, long) in [(at(0.0, -hw), a, hu), (at(0.0, hw), mul(a, -1.0), hu), (at(-hu, 0.0), mul(b, -1.0), hw), (at(hu, 0.0), b, hw)] {
            let mut u = -long + 0.2;
            let mut i = (long * 7.0 + o[0].abs() * 3.0) as usize % 97;
            while u < long - 3.0 {
                let w = (5.2 + 0.9 * ((i * 7) % 4) as f32).min(long - 0.2 - u);
                house(p, add(o, mul(d, u + w * 0.5)), d, walk, w * 0.5 - 0.06, base - walk, i);
                u += w;
                i += 1;
            }
        }
        // 머리 위를 도는 모노레일
        let (ru, rw, h) = (hu - 11.0, hw - 9.5, walk + 4.4);
        let loop_: Vec<V2> = (0..96).map(|i| { let t = i as f32 / 96.0 * std::f32::consts::TAU; let (s, k) = t.sin_cos(); let f = |v: f32| v.signum() * v.abs().powf(0.42); at(ru * f(k), rw * f(s)) }).collect();
        for i in 0..loop_.len() {
            let (q0, q1) = (loop_[i], loop_[(i + 1) % loop_.len()]);
            let (m, l) = (mul(add(q0, q1), 0.5), len(sub(q1, q0)));
            if l < 0.05 {
                continue;
            }
            let d = mul(sub(q1, q0), 1.0 / l);
            p.cube(m, d, h, l * 0.5 + 0.10, 0.27, 0.62, c(PAINT, 236, 238, 240));
            p.cube(m, d, h + 0.62, l * 0.5 + 0.10, 0.34, 0.07, c(PAINT, 60, 120, 168));
            if i % 5 == 0 {
                p.drum(q0, 0.24, walk, h, walk, c(PAINT, 236, 238, 240));
            }
        }
        for t in 0..5 {
            // 차 한 줄: 노란 앞머리와 창이 난 몸통
            let i = 7 + t * 2;
            let (q0, q1) = (loop_[i], loop_[i + 1]);
            let d = norm(sub(q1, q0));
            let hue = if t == 0 || t == 4 { [240u8, 188, 40] } else { [214, 44, 52] };
            p.cube(q0, d, h + 0.55, 1.75, 0.80, 0.75, tint(PAINT, hue));
            p.cube(q0, d, h + 1.30, 1.62, 0.74, 0.62, c(PAINT, 24, 34, 44));
            p.cube(q0, d, h + 1.92, 1.72, 0.80, 0.16, c(PAINT, 246, 244, 238));
        }
        for i in 0..nw {
            let (t0, t1) = ((i as f32 / nw as f32) * 2.0 - 1.0, ((i + 1) as f32 / nw as f32) * 2.0 - 1.0);
            for j in 0..nu {
                let (u0, u1) = ((j as f32 / nu as f32 * 2.0 - 1.0) * hu, ((j + 1) as f32 / nu as f32 * 2.0 - 1.0) * hu);
                let q = [p.at(at(u0, t0 * hw), y(t0)), p.at(at(u1, t0 * hw), y(t0)), p.at(at(u1, t1 * hw), y(t1)), p.at(at(u0, t1 * hw), y(t1))];
                p.quad(q, [[u0, t0 * hw * 1.15], [u1, t0 * hw * 1.15], [u1, t1 * hw * 1.15], [u0, t1 * hw * 1.15]], [0.0, -1.0, 0.0], c(SKY, 1, 0, 0));
            }
            for j in (0..=nu).step_by(2) {
                let u = (j as f32 / nu as f32 * 2.0 - 1.0) * (hu - 0.4);
                p.tube(p.at(at(u, t0 * hw), y(t0) - 0.2), p.at(at(u, t1 * hw), y(t1) - 0.2), 0.17, 6, c(PAINT, 92, 158, 148));
            }
        }
        for t in (1..14).step_by(2) {
            let t = t as f32 / 7.0 - 1.0;
            p.tube(p.at(at(-hu, t * hw), y(t) - 0.15), p.at(at(hu, t * hw), y(t) - 0.15), 0.10, 6, c(PAINT, 92, 158, 148));
        }
        // 양 끝 벽과 처마
        for s in [-1.0f32, 1.0] {
            for i in 0..nw {
                let (t0, t1) = ((i as f32 / nw as f32) * 2.0 - 1.0, ((i + 1) as f32 / nw as f32) * 2.0 - 1.0);
                p.wall(at(s * hu, t0 * hw), at(s * hu, t1 * hw), [base; 2], [y(t0), y(t1)], base, (t0 + 1.0) * hw, mul(a, -s), c(PAINT, 206, 190, 158));
            }
            p.wall(at(-hu, s * hw), at(hu, s * hw), [base; 2], [y0 + 0.3; 2], base, 0.0, mul(b, -s), c(PAINT, 206, 190, 158));
            for j in 0..48 {
                let u = ((j as f32 + 0.5) / 48.0 * 2.0 - 1.0) * hu;
                p.cube(at(u, s * (hw - 0.12)), a, base - 0.4, 0.09, 0.09, 0.16, c(LAMP, 255, 214, 140));
            }
        }
    }
    fn prop(&self, x: &Prop, seed: u32, p: &mut Pen, g: &mut Pen, words: &mut Vec<Word>) {
        let (q, y, d) = ([x.at[0], x.at[2]], x.at[1], x.d);
        let r = right(d);
        let h = (seed.wrapping_mul(2654435761) >> 7) as usize;
        let steel = c(STEEL, 0, 0, 0);
        const GOODS: [[u8; 3]; 8] = [[184, 52, 46], [52, 84, 138], [222, 184, 84], [238, 234, 226], [74, 116, 88], [208, 134, 150], [60, 56, 58], [160, 110, 70]];
        p.top = self.floors.iter().filter(|k| k.y <= y + 0.1).next_back().map_or(y + 4.0, |k| k.y + k.h);
        match x.kind.as_str() {
            "bench" => {
                p.cube(q, d, y, 0.95, 0.24, 0.34, c(PAINT, 232, 230, 224));
                p.cube(q, d, y + 0.34, 0.98, 0.27, 0.07, c(PAINT, 166, 122, 78));
            }
            "stand" => {
                // 물건을 쌓은 낮은 진열대
                p.cube(q, d, y, 0.78, 0.78, 0.62, c(PAINT, 236, 233, 226));
                p.cube(q, d, y + 0.62, 0.80, 0.80, 0.03, c(PAINT, 150, 112, 74));
                // 한 매대에는 같은 갈래의 물건이 빛깔만 바꿔 놓인다
                let sort = h % 5;
                for i in 0..9 {
                    let o = add(q, add(mul(d, (i % 3) as f32 * 0.50 - 0.50), mul(r, (i / 3) as f32 * 0.50 - 0.50)));
                    goods(p, o, if (h + i) % 4 == 0 { r } else { d }, y + 0.65, if i == 4 { (sort + 3) % 5 } else { sort }, CLOTH[(h / 5 + i * 3) % 12], CLOTH[(h / 7 + i * 5 + 4) % 12]);
                }
            }
            "counter" => {
                // 화장품 매대: 불 켜진 유리 진열장과 뒤쪽 선반
                p.cube(q, d, y, 1.32, 0.42, 0.55, c(GLAZE, 236, 233, 228));
                p.cube(q, d, y + 0.55, 1.30, 0.40, 0.02, c(LAMP, 255, 240, 214));
                p.cube(q, d, y + 0.98, 1.34, 0.44, 0.03, steel);
                for (n, w, o) in [(r, 1.32, 0.42), (mul(r, -1.0), 1.32, 0.42), (d, 0.42, 1.32), (mul(d, -1.0), 0.42, 1.32)] {
                    let (c0, t) = (add(q, mul(n, o)), right(n));
                    g.wall(sub(c0, mul(t, w)), add(c0, mul(t, w)), [y + 0.57; 2], [y + 0.98; 2], y, 0.0, n, c(GLASS, 0, 0, 0));
                }
                for i in 0..10 {
                    let o = add(q, add(mul(d, i as f32 * 0.26 - 1.17), mul(r, if i % 2 == 0 { 0.14 } else { -0.14 })));
                    let col = tint(PAINT, GOODS[(h + i * 3) % 8]);
                    p.tube(p.at(o, y + 0.57), p.at(o, y + 0.70 + 0.03 * (i % 4) as f32), 0.035, 8, col);
                    p.tube(p.at(add(o, mul(d, 0.10)), y + 1.01), p.at(add(o, mul(d, 0.10)), y + 1.12 + 0.05 * ((i + h) % 3) as f32), 0.026, 8, tint(PAINT, GOODS[(h + i * 5 + 1) % 8]));
                }
                let t = add(q, mul(r, 0.40));
                // 불 켜진 화보 판: 양쪽에 사진, 테두리는 흰빛
                p.cube(t, d, y + 1.01, 0.46, 0.032, 0.62, c(PAINT, 232, 230, 226));
                for k in [-1.0f32, 1.0] {
                    let n = mul(r, k);
                    let (a, e) = (add(t, mul(n, 0.036)), right(n));
                    let v = [p.at(sub(a, mul(e, 0.43)), y + 1.04), p.at(add(a, mul(e, 0.43)), y + 1.04), p.at(add(a, mul(e, 0.43)), y + 1.60), p.at(sub(a, mul(e, 0.43)), y + 1.60)];
                    p.quad(v, [[0.5 + k * 0.38, 0.75], [0.5 - k * 0.38, 0.75], [0.5 - k * 0.38, 0.25], [0.5 + k * 0.38, 0.25]], [n[0], 0.0, n[1]], c(AD, (h % 8) as u8, 0, 0));
                }
            }
            "sign" => {
                p.cube(q, d, y, 0.46, 0.09, 2.0, c(PAINT, 34, 35, 39));
                for s in [-1.0f32, 1.0] {
                    let n = mul(r, s);
                    p.cube(add(q, mul(n, 0.092)), d, y + 0.35, 0.40, 0.004, 1.45, tint(LIT, [236, 238, 240]));
                    let up = self.floors.iter().position(|k| (k.y - y).abs() < 0.1).unwrap_or(0);
                    let name = if up == 0 { "B1".to_string() } else { format!("{up}F") };
                    words.push(Word { at: p.at(add(q, mul(n, 0.100)), y + 1.56), face: n, text: name, h: 0.24, wide: 0.6, ink: [26, 28, 34] });
                    words.push(Word { at: p.at(add(q, mul(n, 0.100)), y + 1.30), face: n, text: "층별 안내".into(), h: 0.10, wide: 0.7, ink: [90, 92, 98] });
                    for (i, k) in self.floors.iter().enumerate() {
                        let t = match (i, k.look) { (0, _) => "식품관 · 지하철역", (1, _) => "잡화 · 화장품", (2, _) => "의류", (3, _) => "생활용품 · 서점", _ => "식당가" };
                        words.push(Word { at: p.at(add(q, mul(n, 0.100)), y + 1.10 - 0.13 * i as f32), face: n, text: format!("{}  {t}", if i == 0 { "B1".to_string() } else { format!("{i}F") }), h: 0.072, wide: 0.72, ink: [40, 42, 48] });
                    }
                }
            }
            "kiosk" => {
                let col = GOODS[h % 8];
                p.cube(q, d, y, 1.45, 1.05, 1.02, tint(GLAZE, col));
                p.cube(q, d, y + 1.02, 1.52, 1.12, 0.05, c(PAINT, 236, 232, 224));
                for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let k = add(q, add(mul(d, a * 1.40), mul(r, b * 1.0)));
                    p.cube(k, d, y + 1.07, 0.035, 0.035, 1.25, steel);
                }
                p.cube(q, d, y + 2.32, 1.6, 1.2, 0.34, tint(LIT, col));
                for s in [-1.0f32, 1.0] {
                    words.push(Word { at: p.at(add(q, mul(r, s * 1.205)), y + 2.49), face: mul(r, s), text: ["TEA", "도넛", "JUICE", "꽃", "츄러스", "ICE CREAM"][h % 6].into(), h: 0.22, wide: 2.4, ink: if col[0] as u32 + col[1] as u32 > 330 { [30, 28, 28] } else { [252, 250, 244] } });
                }
                // 쇠 쟁반에 줄지어 놓은 빵과 앞의 유리 가림막
                for (i, a) in [-1.05f32, -0.35, 0.35, 1.05].into_iter().enumerate() {
                    let t = add(q, mul(d, a));
                    p.cube(t, d, y + 1.07, 0.31, 0.46, 0.018, steel);
                    let col = [[176u8, 104, 48], [206, 146, 74], [120, 66, 38], [214, 176, 116], [196, 92, 92]][(h + i * 2) % 5];
                    for j in 0..12 {
                        let o = add(t, add(mul(d, (j % 3) as f32 * 0.19 - 0.19), mul(r, (j / 3) as f32 * 0.22 - 0.33)));
                        let k = 1.0 - 0.07 * ((h + j * 7) % 4) as f32;
                        goods(p, o, d, y + 1.088, 5, col.map(|v| (v as f32 * k) as u8), col);
                    }
                }
                for s in [-1.0f32, 1.0] {
                    let (n, a) = (mul(r, s), add(q, mul(r, s * 0.98)));
                    g.wall(sub(a, mul(d, 1.38)), add(a, mul(d, 1.38)), [y + 1.07; 2], [y + 1.46; 2], y, 0.0, n, c(GLASS, 0, 0, 0));
                }
            }
            "drop" => {
                // 천장에서 내려온 유리구슬 등
                p.tube(p.at(q, y + 0.12), p.at(q, x.v), 0.006, 4, steel);
                let mut last = 0.0;
                for i in 0..4 {
                    let a = (i + 1) as f32 / 4.0 * std::f32::consts::PI;
                    let (y0, y1) = (y - 0.16 * last_cos(last), y - 0.16 * a.cos());
                    let k = 0.16 * ((last + a) * 0.5).sin();
                    p.drum(q, k.max(0.04), y0.min(y1), y0.max(y1), y, c(LAMP, 255, 226, 178));
                    last = a;
                }
            }
            "lamp" => {
                p.drum(q, 0.16, y, y + 0.35, y, c(PAINT, 40, 62, 56));
                p.tube(p.at(q, y + 0.35), p.at(q, y + 2.75), 0.045, 10, c(PAINT, 40, 62, 56));
                p.cube(q, d, y + 2.55, 0.42, 0.025, 0.05, c(PAINT, 40, 62, 56));
                for s in [-1.0f32, 1.0] {
                    let o = add(q, mul(d, s * 0.40));
                    p.tube(p.at(o, y + 2.60), p.at(o, y + 2.68), 0.07, 10, c(PAINT, 40, 62, 56));
                    p.tube(p.at(o, y + 2.68), p.at(o, y + 2.92), 0.125, 14, c(LAMP, 255, 222, 160));
                    p.tube(p.at(o, y + 2.92), p.at(o, y + 3.00), 0.07, 10, c(PAINT, 40, 62, 56));
                }
            }
            "door" => {
                // 미닫이 유리문: 열려 있다
                for s in [-1.0f32, 1.0] {
                    let (a, b) = (add(q, mul(d, s * (x.v * 0.5 - 1.3))), add(q, mul(d, s * x.v * 0.5)));
                    g.wall(a, b, [y + 0.05; 2], [y + 3.0; 2], y, 0.0, r, c(GLASS, 0, 0, 0));
                    p.cube(a, d, y, 0.03, 0.05, 3.0, steel);
                }
                p.cube(q, d, y + 3.0, x.v * 0.5, 0.12, 0.22, steel);
                p.cube(q, d, y + 0.004, x.v * 0.5 - 0.6, 0.9, 0.004, c(RUBBER, 40, 40, 43));
            }
            "balloon" => balloon(p, q, y, h),
            "carousel" => carousel(p, q, d, y),
            "castle" | "fountain" => {
                for (k, (rr, hh)) in [(4.1f32, 0.55f32), (2.3, 1.5), (1.1, 2.7)].into_iter().enumerate() {
                    let y0 = y + [0.0, 0.5, 1.45][k];
                    p.drum(q, rr, y0, y + hh, y, c(PAINT, 226, 214, 190));
                    p.drum(q, rr + 0.12, y + hh - 0.14, y + hh, y, c(PAINT, 200, 160, 84));
                    let ring: Vec<V2> = (0..28).map(|i| { let (s, c) = (i as f32 / 28.0 * std::f32::consts::TAU).sin_cos(); add(q, [c * rr, s * rr]) }).collect();
                    let m = q;
                    p.plate(&[ring], y + hh - 0.05, true, &move |v| sub(v, m), c(GLAZE, 116, 178, 190));
                    for i in 0..24 {
                        let (s, c0) = (i as f32 / 24.0 * std::f32::consts::TAU).sin_cos();
                        p.cube(add(q, [c0 * (rr - 0.1), s * (rr - 0.1)]), d, y + hh, 0.05, 0.05, 0.07, c(LAMP, 255, 206, 120));
                    }
                }
            }
            _ => {}
        }
    }
}
fn last_cos(a: f32) -> f32 {
    a.cos()
}
/// 천장 밑을 떠 가는 열기구: 줄무늬 풍선과 바구니
fn balloon(p: &mut Pen, q: V2, y: f32, h: usize) {
    const HUES: [[[u8; 3]; 2]; 5] = [[[206, 44, 52], [246, 236, 214]], [[38, 92, 168], [250, 208, 72]], [[236, 128, 36], [250, 236, 210]], [[62, 146, 92], [248, 232, 190]], [[150, 72, 160], [250, 214, 120]]];
    let hue = HUES[h % 5];
    let m = 26;
    let prof: Vec<V2> = (0..=m).map(|i| { let a = i as f32 / m as f32 * std::f32::consts::PI; let k = a.sin().max(0.0); [3.1 * k * if a > 1.57 { 1.0 - 0.28 * (a - 1.57) } else { 1.0 } + if i == m { 0.35 } else { 0.0 }, 3.6 * a.cos() - if a > 1.57 { 0.9 * (a - 1.57) * k + 0.42 * (a - 1.57) } else { 0.0 }] }).collect();
    let (n, gores) = (60usize, 12usize);
    for i in 0..n {
        let hue = tint(PAINT, hue[i / (n / gores) % 2]);
        for w in 0..m {
            let from = p.m.pos.len() as u32;
            for (di, dw) in [(0usize, 0usize), (1, 0), (1, 1), (0, 1)] {
                let (ang, k) = ((i + di) as f32 / n as f32 * std::f32::consts::TAU, w + dw);
                let (u, v) = (prof[k.saturating_sub(1)], prof[(k + 1).min(m)]);
                // 폭마다 조금씩 불룩하다
                let puff = 1.0 + 0.018 * ((i + di) as f32 / (n / gores) as f32 * std::f32::consts::PI).sin().abs();
                let nr = norm3([ang.cos() * (u[1] - v[1]), v[0] - u[0], ang.sin() * (u[1] - v[1])]);
                let at = p.at(add(q, [ang.cos() * prof[k][0] * puff, ang.sin() * prof[k][0] * puff]), y + prof[k][1]);
                p.m.v(at, nr, [0.0, 0.0], hue);
            }
            p.m.idx.extend([from, from + 1, from + 2, from, from + 2, from + 3]);
            let t = [0, 1, 2].map(|k| p.m.pos[(from + k) as usize]);
            if dot3(cross3(sub3(t[1], t[0]), sub3(t[2], t[0])), p.m.nor[from as usize]) < 0.0 {
                let l = p.m.idx.len();
                p.m.idx[l - 6..].copy_from_slice(&[from, from + 2, from + 1, from, from + 3, from + 2]);
            }
        }
    }
    p.mark();
    for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        p.tube(p.at(add(q, [a * 0.55, b * 0.55]), y - 5.7), p.at(add(q, [a * 0.32, b * 0.32]), y - 4.2), 0.02, 5, c(PAINT, 90, 70, 50));
    }
    p.cube(q, [1.0, 0.0], y - 6.7, 0.75, 0.75, 1.0, c(PAINT, 150, 104, 58));
    p.cube(q, [1.0, 0.0], y - 5.74, 0.80, 0.80, 0.10, c(PAINT, 96, 62, 36));
}
/// 동화 속 거리의 집 한 채. q 앞면 밑 가운데, d 앞에서 볼 때의 가로축(right(d)가 앞), hw 반폭, eave 처마 높이
fn house(p: &mut Pen, q: V2, d: V2, y: f32, hw: f32, eave: f32, i: usize) {
    const WALLS: [[u8; 3]; 9] = [[238, 214, 160], [226, 168, 142], [178, 206, 196], [244, 236, 214], [216, 190, 216], [166, 190, 214], [232, 196, 118], [206, 142, 118], [202, 212, 164]];
    const TRIMS: [[u8; 3]; 5] = [[112, 62, 40], [54, 92, 82], [250, 246, 236], [58, 78, 116], [138, 48, 44]];
    const ROOFS: [[u8; 3]; 4] = [[150, 66, 50], [78, 88, 106], [92, 118, 96], [126, 84, 62]];
    let n = right(d);
    let (wall, trim, roof) = (tint(PAINT, WALLS[i * 5 % 9]), tint(PAINT, TRIMS[i * 3 % 5]), tint(PAINT, ROOFS[i * 7 % 4]));
    let at = |u: f32, o: f32| add(q, add(mul(d, u), mul(n, o)));
    let was = p.top;
    p.top = y + eave + 6.0;
    p.cube(at(0.0, 0.42), d, y, hw, 0.42, eave, wall);
    p.cube(at(0.0, 0.44), d, y, hw + 0.03, 0.46, 0.55, c(PAINT, 168, 156, 140));
    for s in [-1.0f32, 1.0] {
        p.cube(at(s * (hw - 0.13), 0.87), d, y + 0.55, 0.13, 0.05, eave - 0.55, trim);
    }
    p.cube(at(0.0, 0.90), d, y + 2.95, hw, 0.08, 0.20, trim);
    p.cube(at(0.0, 0.95), d, y + eave - 0.16, hw + 0.08, 0.16, 0.22, trim);
    // 아래층: 아치 문이나 진열창과 줄무늬 차양
    if i % 3 == 0 {
        p.cube(at(-hw * 0.42, 0.86), d, y, 0.62, 0.05, 2.35, trim);
        p.cube(at(-hw * 0.42, 0.90), d, y + 0.05, 0.50, 0.04, 2.15, tint(PAINT, TRIMS[(i * 3 + 1) % 5]));
        p.cube(at(hw * 0.42, 0.88), d, y + 0.85, 0.72, 0.04, 1.45, c(LIT, 255, 226, 168));
    } else {
        p.cube(at(0.0, 0.88), d, y + 0.62, hw * 0.74, 0.04, 1.80, c(LIT, 255, 232, 186));
        for k in 0..4 {
            p.cube(at((k as f32 / 3.0 * 2.0 - 1.0) * hw * 0.74, 0.92), d, y + 0.55, 0.05, 0.05, 1.95, trim);
        }
        let m = (hw * 1.7 / 0.42) as i32;
        for k in 0..m {
            let (u0, u1) = ((k as f32 / m as f32 * 2.0 - 1.0) * hw * 0.85, ((k + 1) as f32 / m as f32 * 2.0 - 1.0) * hw * 0.85);
            let hue = if k % 2 == 0 { tint(PAINT, TRIMS[(i * 3 + 4) % 5]) } else { c(PAINT, 248, 244, 234) };
            for up in [1.0f32, -1.0] {
                p.quad([p.at(at(u0, 1.95), y + 2.42), p.at(at(u1, 1.95), y + 2.42), p.at(at(u1, 0.88), y + 2.86), p.at(at(u0, 0.88), y + 2.86)], [[0.0; 2]; 4], [n[0] * 0.4 * up, up, n[1] * 0.4 * up], hue);
            }
            p.wall(at(u0, 1.95), at(u1, 1.95), [y + 2.24; 2], [y + 2.42; 2], y, 0.0, n, hue);
        }
    }
    // 위층 창: 흰 틀, 덧문, 꽃 상자
    let m = if hw > 3.0 { 3 } else { 2 };
    for k in 0..m {
        let u = ((k as f32 + 0.5) / m as f32 * 2.0 - 1.0) * (hw - 0.35);
        p.cube(at(u, 0.88), d, y + 3.62, 0.50, 0.05, 1.42, c(PAINT, 250, 248, 240));
        p.cube(at(u, 0.92), d, y + 3.70, 0.42, 0.03, 1.26, if (i + k) % 3 == 0 { c(LIT, 255, 214, 142) } else { c(PAINT, 58, 78, 92) });
        p.cube(at(u, 0.945), d, y + 3.70, 0.022, 0.02, 1.26, c(PAINT, 250, 248, 240));
        p.cube(at(u, 0.945), d, y + 4.30, 0.42, 0.02, 0.04, c(PAINT, 250, 248, 240));
        for s in [-1.0f32, 1.0] {
            p.cube(at(u + s * 0.68, 0.88), d, y + 3.62, 0.16, 0.04, 1.42, trim);
        }
        p.cube(at(u, 1.04), d, y + 3.36, 0.52, 0.13, 0.20, c(PAINT, 126, 78, 48));
        for g in 0..7 {
            let v = at(u - 0.42 + g as f32 * 0.14, 1.04 + 0.05 * ((g % 2) as f32 * 2.0 - 1.0));
            p.cube(v, d, y + 3.54, 0.065, 0.065, 0.13, if g % 2 == 0 { c(PAINT, 70, 120, 58) } else { tint(PAINT, [[226, 62, 84], [246, 190, 60], [236, 132, 176]][i % 3]) });
        }
    }
    // 나무 뼈대를 드러낸 벽
    if i % 4 == 1 {
        for k in 0..4 {
            let (u0, u1) = ((k as f32 / 4.0 * 2.0 - 1.0) * hw, ((k + 1) as f32 / 4.0 * 2.0 - 1.0) * hw);
            p.tube(p.at(at(u0, 0.86), y + 5.10), p.at(at(u1, 0.86), y + eave - 0.2), 0.07, 5, trim);
        }
    }
    // 박공: 삼각, 계단꼴, 둥근 꼴
    let peak = 1.7 + 0.5 * (i % 3) as f32;
    let tip = y + eave;
    match i % 3 {
        0 => {
            for (o, f) in [(0.84f32, n), (0.0, mul(n, -1.0))] {
                p.quad([p.at(at(-hw, o), tip), p.at(at(hw, o), tip), p.at(at(0.0, o), tip + peak), p.at(at(0.0, o), tip + peak)], [[0.0; 2]; 4], [f[0], 0.0, f[1]], wall);
            }
            for s in [-1.0f32, 1.0] {
                p.quad([p.at(at(s * (hw + 0.15), 1.06), tip - 0.10), p.at(at(s * (hw + 0.15), -0.1), tip - 0.10), p.at(at(0.0, -0.1), tip + peak + 0.12), p.at(at(0.0, 1.06), tip + peak + 0.12)], [[0.0; 2]; 4], [d[0] * s, 1.0, d[1] * s], roof);
                p.tube(p.at(at(s * (hw + 0.10), 1.02), tip - 0.06), p.at(at(0.0, 1.02), tip + peak + 0.06), 0.075, 6, trim);
            }
            p.cube(at(0.0, 0.88), d, tip + 0.35, 0.28, 0.05, 0.62, c(LIT, 255, 220, 156));
        }
        1 => {
            for k in 0..4 {
                p.cube(at(0.0, 0.42), d, tip + k as f32 * peak * 0.27, hw * (1.0 - 0.24 * k as f32), 0.40, peak * 0.27, wall);
                p.cube(at(0.0, 0.42), d, tip + (k + 1) as f32 * peak * 0.27 - 0.07, hw * (1.0 - 0.24 * k as f32) + 0.05, 0.45, 0.08, trim);
            }
            p.cube(at(0.0, 0.84), d, tip + 0.25, 0.26, 0.05, 0.60, c(LIT, 255, 220, 156));
        }
        _ => {
            // 물매가 급한 앞지붕과 지붕창
            p.quad([p.at(at(-hw - 0.1, 1.05), tip), p.at(at(hw + 0.1, 1.05), tip), p.at(at(hw - 0.2, 0.05), tip + peak), p.at(at(-hw + 0.2, 0.05), tip + peak)], [[0.0; 2]; 4], [n[0], 0.6, n[1]], roof);
            for s in [-1.0f32, 1.0] {
                p.quad([p.at(at(s * (hw + 0.1), 1.05), tip), p.at(at(s * (hw + 0.1), 0.0), tip), p.at(at(s * (hw - 0.2), 0.0), tip + peak), p.at(at(s * (hw - 0.2), 0.05), tip + peak)], [[0.0; 2]; 4], [d[0] * s, 0.2, d[1] * s], roof);
                p.cube(at(s * hw * 0.42, 0.78), d, tip + 0.30, 0.36, 0.26, 0.85, wall);
                p.cube(at(s * hw * 0.42, 1.03), d, tip + 0.42, 0.26, 0.03, 0.62, c(LIT, 255, 220, 156));
                p.cube(at(s * hw * 0.42, 0.82), d, tip + 1.15, 0.44, 0.34, 0.09, trim);
            }
        }
    }
    p.top = was;
}
/// 회전목마: 붉고 흰 차양, 금빛 띠, 전구, 두 줄로 선 말
fn carousel(p: &mut Pen, q: V2, d: V2, y: f32) {
    let tau = std::f32::consts::TAU;
    let on = |a: f32, r: f32| add(q, [a.cos() * r, a.sin() * r]);
    p.drum(q, 6.6, y, y + 0.32, y, c(PAINT, 186, 40, 48));
    p.drum(q, 6.66, y + 0.24, y + 0.33, y, c(PAINT, 226, 178, 76));
    p.plate(&[(0..36).map(|i| on(i as f32 / 36.0 * tau, 6.6)).collect()], y + 0.32, true, &move |v| sub(v, q), c(PAINT, 176, 128, 82));
    p.drum(q, 1.5, y + 0.32, y + 4.4, y, c(GLAZE, 244, 238, 222));
    for i in 0..12 {
        p.cube(on((i as f32 + 0.5) / 12.0 * tau, 1.50), right([((i as f32 + 0.5) / 12.0 * tau).cos(), ((i as f32 + 0.5) / 12.0 * tau).sin()]), y + 1.1, 0.26, 0.03, 2.2, if i % 2 == 0 { c(STEEL, 0, 0, 0) } else { c(PAINT, 206, 64, 80) });
    }
    let n = 32;
    for i in 0..n {
        let (a0, a1) = (i as f32 / n as f32 * tau, (i + 1) as f32 / n as f32 * tau);
        let hue = if i % 2 == 0 { c(PAINT, 206, 40, 50) } else { c(PAINT, 250, 242, 224) };
        let m = (a0 + a1) * 0.5;
        let (o0, o1) = (on(a0, 6.9), on(a1, 6.9));
        p.quad([p.at(o0, y + 4.6), p.at(o1, y + 4.6), p.at(q, y + 6.6), p.at(q, y + 6.6)], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], [m.cos(), 1.0, m.sin()], hue);
        p.quad([p.at(o0, y + 4.6), p.at(o1, y + 4.6), p.at(q, y + 4.9), p.at(q, y + 4.9)], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], [0.0, -1.0, 0.0], c(PAINT, 250, 232, 196));
        p.wall(o0, o1, [y + 4.0; 2], [y + 4.66; 2], y, 0.0, [m.cos(), m.sin()], if i % 2 == 0 { c(PAINT, 226, 178, 76) } else { c(PAINT, 250, 242, 224) });
        p.wall(o0, o1, [y + 4.0; 2], [y + 4.66; 2], y, 0.0, [-m.cos(), -m.sin()], c(PAINT, 236, 214, 160));
        for r in [6.96, 4.4] {
            p.cube(on(a0, r), d, y + if r > 5.0 { 4.02 } else { 4.62 }, 0.05, 0.05, 0.09, c(LAMP, 255, 216, 140));
        }
    }
    for i in 0..20 {
        let ring = i % 2;
        let a = (i as f32 + 0.25 * ring as f32) / 20.0 * tau;
        let r = if ring == 0 { 5.5 } else { 3.6 };
        let k = on(a, r);
        let f = [-a.sin(), a.cos()];
        let up = 0.92 + 0.26 * (a * 5.0).sin();
        p.tube(p.at(k, y + 0.32), p.at(k, y + 4.6), 0.028, 8, c(PAINT, 226, 178, 76));
        let coat = tint(PAINT, [[246, 244, 238], [120, 78, 48], [60, 54, 52], [206, 170, 116]][i % 4]);
        let sad = tint(PAINT, [[196, 42, 56], [44, 84, 160], [234, 176, 52], [92, 150, 96], [168, 82, 160]][i % 5]);
        let o = p.o;
        let at = |u: f32, h: f32, s: f32| p_at(o, add(add(k, mul(f, u)), mul(right(f), s)), y + up + h);
        let b = [at(-0.46, 0.30, 0.0), at(0.42, 0.34, 0.0), at(0.66, 0.86, 0.0), at(0.98, 0.74, 0.0)];
        p.tube(b[0], b[1], 0.20, 10, coat);
        p.tube(b[1], b[2], 0.12, 8, coat);
        p.tube(b[2], b[3], 0.085, 8, coat);
        p.tube(at(0.38, 0.62, 0.0), at(0.60, 1.00, 0.0), 0.05, 6, sad);
        p.tube(at(-0.46, 0.36, 0.0), at(-0.78, 0.0, 0.0), 0.05, 6, sad);
        p.tube(at(-0.12, 0.47, 0.0), at(0.12, 0.48, 0.0), 0.155, 8, sad);
        for (u, k) in [(-0.40, -0.28), (0.36, 0.30)] {
            for s in [-0.12f32, 0.12] {
                let (m, e) = (at(u + k * 0.6 * (1.0 + s), -0.08, s), at(u + k * 1.2, -0.40, s));
                p.tube(at(u, 0.22, s), m, 0.055, 6, coat);
                p.tube(m, e, 0.04, 6, coat);
            }
        }
    }
}
fn p_at(o: V2, v: V2, y: f32) -> V3 {
    [v[0] - o[0], y, v[1] - o[1]]
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 역 통로 끝에서 가장 위층까지, 층마다 에스컬레이터의 양 끝이 바닥에 닿아 있는가
    #[test]
    fn floors_join() {
        for m in load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/world")).unwrap() {
            for (r, _) in &m.ramps {
                for (q, y) in [(sub(r.a, mul(r.d, 0.8)), r.y0), (add(r.b(), mul(r.d, 0.8)), r.y1)] {
                    // 백화점과 롯데월드를 잇는 계단은 두 건물에 걸쳐 있다
                    let hit = m.ground(q[0], q[1], y).is_some_and(|h| (h - y).abs() < 0.05);
                    assert!(hit || (y - 14.6).abs() < 0.01 && m.name.contains("어드벤처"), "{} {q:?} {y}", m.name);
                    assert!(m.push_out(q[0], q[1], y, 1.7, 0.3).is_none(), "{} 막힘 {q:?} {y}", m.name);
                }
            }
            for l in &m.links {
                let q = add(l.p, mul(l.d, 1.0));
                assert!(m.ground(q[0], q[1], 8.9).is_some(), "{} 통로", m.name);
            }
        }
    }
}

/// 옷과 가방의 빛깔: 흰빛, 먹빛, 청바지, 베이지가 많고 가끔 붉거나 노랗다
const CLOTH: [[u8; 3]; 12] = [[236, 233, 226], [38, 38, 42], [66, 84, 116], [198, 178, 148], [120, 84, 58], [212, 210, 206], [92, 98, 88], [146, 42, 44], [170, 148, 122], [52, 62, 78], [204, 158, 74], [178, 120, 128]];
/// 진열대 위의 물건 하나. 0 가방 1 접은 옷 2 신 3 병과 꽃병 4 선물 상자 5 빵
fn goods(p: &mut Pen, o: V2, d: V2, y: f32, sort: usize, a: [u8; 3], b: [u8; 3]) {
    let r = right(d);
    // 위로 갈수록 좁아지는 몸통. 윗면은 앞뒤로 k만큼 밀린다
    let body = |p: &mut Pen, o: V2, y: f32, (x0, z0): (f32, f32), (x1, z1): (f32, f32), h: f32, k: f32, col: [f32; 4]| {
        let v = |p: &Pen, sx: f32, sz: f32, up: bool| {
            let (x, z, y) = if up { (sx * x1 + k, sz * z1, y + h) } else { (sx * x0, sz * z0, y) };
            p.at(add(o, add(mul(d, x), mul(r, z))), y)
        };
        for (e, n) in [([(-1.0f32, 1.0f32), (1.0, 1.0)], r), ([(1.0, -1.0), (-1.0, -1.0)], mul(r, -1.0)), ([(1.0, 1.0), (1.0, -1.0)], d), ([(-1.0, -1.0), (-1.0, 1.0)], mul(d, -1.0))] {
            let q = [v(p, e[0].0, e[0].1, false), v(p, e[1].0, e[1].1, false), v(p, e[1].0, e[1].1, true), v(p, e[0].0, e[0].1, true)];
            p.quad(q, [[0.0, 0.0], [x0, 0.0], [x0, h], [0.0, h]], [n[0], 0.15, n[1]], col);
        }
        let q = [v(p, -1.0, 1.0, true), v(p, 1.0, 1.0, true), v(p, 1.0, -1.0, true), v(p, -1.0, -1.0, true)];
        p.quad(q, [[0.0, 0.0], [x1, 0.0], [x1, z1], [0.0, z1]], [0.0, 1.0, 0.0], col);
    };
    let (ca, cb) = (tint(PAINT, a), tint(PAINT, b));
    match sort {
        0 => {
            body(p, o, y, (0.165, 0.070), (0.135, 0.040), 0.20, 0.0, ca);
            body(p, add(o, mul(r, 0.012)), y + 0.12, (0.140, 0.058), (0.132, 0.034), 0.085, 0.0, tint(PAINT, a.map(|v| (v as f32 * 0.82) as u8)));
            let at = |t: f32| { let (s, c) = (t * std::f32::consts::PI).sin_cos(); (c * 0.085, y + 0.20 + s * 0.12) };
            for i in 0..6 {
                let ((x0, y0), (x1, y1)) = (at(i as f32 / 6.0), at((i + 1) as f32 / 6.0));
                let (u, v) = (p.at(add(o, mul(d, x0)), y0), p.at(add(o, mul(d, x1)), y1));
                p.tube(u, v, 0.008, 5, tint(PAINT, a.map(|v| (v as f32 * 0.7) as u8)));
            }
            p.cube(add(o, mul(r, 0.062)), d, y + 0.125, 0.016, 0.006, 0.020, c(STEEL, 0, 0, 0));
        }
        1 => {
            for i in 0..5 {
                let k = [0.0, 0.006, -0.005, 0.004, -0.003][i];
                let col = if i % 2 == 0 { ca } else { cb };
                body(p, add(o, mul(r, k)), y + i as f32 * 0.040, (0.150, 0.118), (0.143, 0.110), 0.036, 0.0, col);
            }
        }
        2 => {
            for s in [-1.0f32, 1.0] {
                let q = add(o, mul(r, s * 0.062));
                body(p, q, y, (0.138, 0.046), (0.136, 0.044), 0.020, 0.0, c(PAINT, 214, 208, 198));
                body(p, q, y + 0.020, (0.132, 0.042), (0.090, 0.030), 0.045, -0.034, ca);
                body(p, add(q, mul(d, -0.060)), y + 0.060, (0.066, 0.032), (0.050, 0.026), 0.045, -0.010, ca);
            }
        }
        3 => {
            for (dx, r0, h, n) in [(-0.07f32, 0.040f32, 0.16f32, 0.016f32), (0.06, 0.055, 0.11, 0.030)] {
                let q = add(o, mul(d, dx));
                let col = if dx < 0.0 { ca } else { cb };
                let v = |p: &Pen, k: f32| p.at(q, y + k);
                let (a0, a1, a2, a3) = (v(p, 0.0), v(p, h), v(p, h * 1.18), v(p, h * 1.5));
                p.tube(a0, a1, r0, 12, col);
                p.tube(a1, a2, r0 * 0.72, 12, col);
                p.tube(a2, a3, n, 10, c(PAINT, 60, 56, 52));
            }
        }
        4 => {
            body(p, o, y, (0.13, 0.10), (0.13, 0.10), 0.095, 0.0, ca);
            body(p, o, y + 0.095, (0.136, 0.106), (0.136, 0.106), 0.030, 0.0, ca);
            body(p, o, y + 0.001, (0.0145, 0.1072), (0.0145, 0.1072), 0.1262, 0.0, cb);
            body(p, o, y + 0.001, (0.1372, 0.0145), (0.1372, 0.0145), 0.1262, 0.0, cb);
        }
        _ => {
            body(p, o, y, (0.068, 0.052), (0.074, 0.058), 0.022, 0.0, ca);
            body(p, o, y + 0.022, (0.074, 0.058), (0.046, 0.034), 0.030, 0.0, cb);
        }
    }
}
