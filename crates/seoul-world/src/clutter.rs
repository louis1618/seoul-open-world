//! 가게 앞과 건물 뒤에 놓이는 자잘한 물건. 가까이에서만 세운다 (모형은 tools/22_clutter.py).
use crate::{data::*, roads::*, util::*};

/// 모형의 이름. tools/22_clutter.py가 지은 차례와 상관없이 이름으로 찾는다.
pub const NAMES: &[&str] = &[
    "ac", "patio", "seats", "soju", "crates", "boxes", "bags", "bag", "chalk", "cctv", "meter", "util_a", "util_b", "lpg", "pots", "pot", "bed", "flowers", "banner0", "banner1", "banner2", "banner3", "cafeban", "towels", "truck", "broom",
    "jerry", "set", "hose", "parcels", "basket0", "basket1", "bars", "stair0", "stair1", "visor",
];
/// 놓인 물건 하나. out은 앞(모형의 +z)이 보는 쪽이다.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub id: u8,
    pub at: V3,
    pub out: V2,
    pub scale: f32,
    pub seed: u8,
    /// 놓인 자리가 땅에서 얼마나 높은지 (m)
    pub lift: f32,
}
pub fn id(name: &str) -> u8 {
    NAMES.iter().position(|n| *n == name).unwrap_or_else(|| panic!("모르는 물건: {name}")) as u8
}

pub struct Strew<'a> {
    pub w: &'a World,
    pub t: &'a TileData,
    pub rng: Rng,
    pub list: &'a mut Vec<Item>,
    pub lanes: &'a crate::props::Lanes,
}
/// 벽 한 면의 자리: 바깥에서 볼 때 u는 오른쪽, o는 앞으로.
#[derive(Clone, Copy)]
pub struct Side {
    pub mid: V2,
    pub right: V2,
    pub out: V2,
    pub half: f32,
}
impl Side {
    fn p(&self, u: f32, o: f32) -> V2 {
        [self.mid[0] + self.right[0] * u + self.out[0] * o, self.mid[1] + self.right[1] * u + self.out[1] * o]
    }
}
impl Strew<'_> {
    /// 땅에 놓을 수 있는 자리의 높이. 건물 안이나 차도, 벽 바닥과 높이가 크게 다른 곳은 비운다.
    fn floor(&self, p: V2, near: bool, base: f32) -> Option<f32> {
        if p[0] < 0.0 || p[1] < 0.0 || p[0] >= TILE || p[1] >= TILE {
            return None;
        }
        let v = self.t.cover_at(p[0], p[1]);
        if v & 32 != 0 && !near || v & 128 != 0 && !near {
            return None;
        }
        let o = self.t.origin();
        let y = self.w.height(o[0] + p[0], o[1] + p[1]) + if v & 128 != 0 { ROAD_LIFT } else { WALK_LIFT };
        ((y - base).abs() < 0.55).then_some(y)
    }
    fn put(&mut self, name: &str, s: &Side, u: f32, o: f32, turn: f32, base: f32) -> bool {
        let p = s.p(u, o);
        // 차도로 나오는 물건은 두지 않는다
        if self.lanes.kerb(p) < 0.14 {
            return false;
        }
        let Some(y) = self.floor(p, o < 0.62, base) else { return false };
        let (sn, cs) = turn.sin_cos();
        let out = [s.out[0] * cs - s.out[1] * sn, s.out[0] * sn + s.out[1] * cs];
        let scale = self.rng.range(0.94, 1.05);
        let many = ["banner0", "banner1", "banner2", "banner3"];
        let name = if name == "banner" { many[self.rng.below(4) as usize] } else { name };
        self.list.push(Item { id: id(name), at: [p[0], y, p[1]], out, scale, seed: self.rng.below(256) as u8, lift: 0.0 });
        true
    }
    /// 벽에 붙는 것.
    pub fn hang(&mut self, name: &str, at: V3, out: V2, scale: f32, base: f32) {
        self.list.push(Item { id: id(name), at, out, scale, seed: self.rng.below(256) as u8, lift: at[1] - base });
    }
    /// 가게 한 칸 앞. 문은 오른쪽이고 편의점만 왼쪽이다.
    pub fn shop(&mut self, s: &Side, trade: u8, base: f32, busy: f32) {
        let side = if trade == 1 { 1.0 } else { -1.0 };
        let w = s.half;
        if w < 1.2 {
            return;
        }
        let more = 0.9 + 0.7 * busy;
        // 앞쪽 물건 하나와 벽에 붙인 물건 하나씩
        let r = &mut self.rng;
        let (a, b) = (r.f() / more, r.f() / more);
        let (u, k) = (side * r.range(0.30, 0.62) * w, r.range(-0.35, 0.35));
        let pick = |x: f32, l: &[(&'static str, f32, f32)]| -> Option<(&'static str, f32)> {
            let mut t = 0.0;
            l.iter().find(|q| {
                t += q.1;
                x < t
            }).map(|q| (q.0, q.2))
        };
        let front = match trade {
            1 => pick(a, &[("patio", 0.34, 1.75), ("seats", 0.16, 0.95), ("parcels", 0.14, 0.75), ("crates", 0.08, 0.55)]),
            2 => pick(a, &[("chalk", 0.26, 1.05), ("cafeban", 0.18, 0.95), ("set", 0.24, 1.15), ("bed", 0.12, 0.45)]),
            3 => pick(a, &[("chalk", 0.24, 1.0), ("bed", 0.20, 0.45), ("cafeban", 0.10, 0.9)]),
            4 => pick(a, &[("banner", 0.30, 0.9), ("seats", 0.14, 0.7), ("chalk", 0.06, 1.0)]),
            5 => pick(a, &[("parcels", 0.08, 0.6), ("chalk", 0.08, 0.9)]),
            6 => pick(a, &[("pot", 0.14, 0.5)]),
            8 => pick(a, &[("banner", 0.24, 0.9), ("chalk", 0.18, 1.0), ("seats", 0.12, 0.7)]),
            9 => pick(a, &[("towels", 0.42, 0.75), ("cafeban", 0.0, 0.9)]),
            10 => pick(a, &[("pot", 0.12, 0.5)]),
            11 => pick(a, &[("flowers", 0.26, 0.75), ("crates", 0.12, 0.6), ("parcels", 0.12, 0.6)]),
            _ => None,
        };
        let wall = match trade {
            1 => pick(b, &[("soju", 0.18, 0.30), ("boxes", 0.18, 0.36), ("crates", 0.14, 0.32)]),
            2 | 3 => pick(b, &[("pots", 0.26, 0.42), ("bed", 0.18, 0.32), ("pot", 0.14, 0.42)]),
            4 => pick(b, &[("soju", 0.26, 0.30), ("pots", 0.12, 0.42), ("crates", 0.12, 0.34), ("jerry", 0.08, 0.28)]),
            5 | 7 | 10 => pick(b, &[("pot", 0.16, 0.42), ("boxes", 0.06, 0.36), ("pots", 0.06, 0.42)]),
            6 => pick(b, &[("pots", 0.12, 0.42)]),
            8 => pick(b, &[("soju", 0.46, 0.30), ("pots", 0.06, 0.42)]),
            9 => pick(b, &[("pots", 0.42, 0.42), ("pot", 0.18, 0.42)]),
            11 => pick(b, &[("bed", 0.16, 0.32), ("boxes", 0.14, 0.36), ("pots", 0.14, 0.42)]),
            _ => pick(b, &[("boxes", 0.08, 0.36), ("bag", 0.08, 0.30)]),
        };
        if let Some((n, o)) = front {
            // 넓은 물건은 앞이 트였을 때만
            if o < 1.2 || self.floor(s.p(u, o + 1.4), false, base).is_some() {
                self.put(n, s, u, o, k, base);
            }
        }
        if let Some((n, o)) = wall {
            let far = side * (w - 0.55);
            if front.is_none_or(|f| f.1 > 1.0 || (far - u).abs() > 0.8) {
                self.put(n, s, far, o, k * 0.3, base);
            }
        }
    }
    /// 가게가 아닌 벽: 골목에 면한 옆과 뒤.
    pub fn back(&mut self, s: &Side, kind: u8, base: f32, tall: f32, busy: f32, clear: impl Fn(f32) -> f32) {
        let open = |z: &Self, o: f32| z.floor(s.p(0.0, o), false, base).is_some() || z.t.cover_at(s.p(0.0, o)[0].clamp(0.0, TILE - 1.0), s.p(0.0, o)[1].clamp(0.0, TILE - 1.0)) & 32 == 0;
        if s.half < 1.2 || !open(self, 1.3) {
            return;
        }
        let shoppy = kind == 0;
        // 계량기와 폐쇄 회로 카메라는 벽에
        if self.rng.chance(0.55) {
            let p = s.p(clear(self.rng.range(-0.8, 0.8) * (s.half - 0.4)), 0.13);
            self.hang("meter", [p[0], base + 1.15, p[1]], s.out, 1.0, base);
        }
        if tall > 3.4 && self.rng.chance(if shoppy { 0.34 } else { 0.20 }) {
            let p = s.p((s.half - 0.35) * if self.rng.chance(0.5) { 1.0 } else { -1.0 }, 0.26);
            self.hang("cctv", [p[0], base + 2.95, p[1]], s.out, 1.0, base);
        }
        if self.rng.chance(0.10) {
            let p = s.p(clear(self.rng.range(-0.7, 0.7) * s.half), 0.13);
            self.hang("hose", [p[0], base + 0.55, p[1]], s.out, 1.0, base);
        }
        let n = ((s.half * 2.0) / 3.6) as i32;
        for i in 0..n.min(5) {
            let u = ((i as f32 + self.rng.range(0.3, 0.7)) / n as f32 * 2.0 - 1.0) * (s.half - 0.6);
            let x = self.rng.f() / (0.75 + 0.5 * busy);
            let l: &[(&str, f32, f32)] = if shoppy {
                &[("bags", 0.15, 0.55), ("lpg", 0.10, 0.26), ("soju", 0.08, 0.30), ("crates", 0.08, 0.34), ("util_b", 0.05, 0.26), ("bag", 0.05, 0.32), ("broom", 0.03, 0.18), ("truck", 0.03, 0.40), ("jerry", 0.04, 0.26), ("boxes", 0.05, 0.36)]
            } else {
                &[("pots", 0.12, 0.42), ("bags", 0.07, 0.55), ("bag", 0.06, 0.32), ("util_a", 0.05, 0.26), ("pot", 0.05, 0.42), ("lpg", 0.06, 0.26), ("broom", 0.03, 0.18), ("boxes", 0.04, 0.36), ("bed", 0.05, 0.30)]
            };
            let mut t = 0.0;
            let Some(q) = l.iter().find(|q| {
                t += q.1;
                x < t
            }) else { continue };
            let k = self.rng.range(-0.25, 0.25);
            self.put(q.0, s, u, q.2, k, base);
        }
    }
}
