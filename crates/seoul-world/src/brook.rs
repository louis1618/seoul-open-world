//! 청계천. 큰길보다 5 m쯤 낮은 곳을 흐르는 물길과 돌로 쌓은 옹벽, 산책로, 다리, 계단, 징검다리.
//!
//! 자리는 tools/18_stream.py가 지도에서 잰 것이다. 물길을 따라 잰 거리 s와 가운데에서 옆으로 잰 거리 u(남쪽이 +)로 모든 것을 놓는다.
use crate::{city::code, data::*, mesh::*, props::{Inst, PropMesh}, roads::*, util::*};
use serde::Deserialize;

const STONE: u8 = 18;
/// 여기까지는 돌로만 다듬은 구간(청계광장~광교), 그 아래는 풀과 바위가 있는 물가
const PAVED: f32 = 640.0;

#[derive(Deserialize)]
struct File {
    step: f32,
    p: Vec<V2>,
    w: Vec<V2>,
    a: Vec<V2>,
    spans: Vec<(f32, f32, u8)>,
}
#[derive(Clone, Copy)]
struct Station {
    p: V2,
    /// 남쪽을 보는 법선
    n: V2,
    /// 옹벽까지의 거리 [북, 남]
    w: V2,
    /// 물가까지의 거리
    a: V2,
    /// 옹벽 위 땅의 높이
    y: V2,
    /// 물 높이
    yw: f32,
}
/// 한쪽 단면
#[derive(Clone, Copy)]
struct Side {
    w: f32,
    /// 옹벽 아래 끝
    foot: f32,
    /// 산책로의 물 쪽 끝
    walk: f32,
    a: f32,
    yr: f32,
    yl: f32,
    yp: f32,
    yw: f32,
    ledge: bool,
}
#[derive(Clone, Copy)]
struct Stair {
    s: f32,
    q: usize,
    /// 비탈의 길이
    l: f32,
}
pub struct Brook {
    step: f32,
    st: Vec<Station>,
    spans: Vec<(f32, f32, u8)>,
    stairs: Vec<Stair>,
    stones: Vec<f32>,
}
/// 물길 안의 한 자리: 밟는 높이와 물인지, 다리 아래인지, 둘레 땅 높이
pub struct Bed {
    pub y: f32,
    pub water: bool,
    pub span: bool,
    pub top: f32,
}
pub type Blocks = Vec<(Vec<V2>, f32, f32)>;
const LAND: f32 = 1.7;
const WIDE: f32 = 1.5;

impl Brook {
    pub fn load(json: &[u8], height: impl Fn(f32, f32) -> f32) -> Result<Brook, String> {
        let f: File = serde_json::from_slice(json).map_err(|e| e.to_string())?;
        let n = f.p.len();
        if n < 8 || f.w.len() != n || f.a.len() != n {
            return Err("청계천 자료의 크기가 맞지 않습니다.".into());
        }
        let end = (n - 1) as f32 * f.step;
        let mut st: Vec<Station> = (0..n)
            .map(|i| {
                let d = norm(sub(f.p[(i + 1).min(n - 1)], f.p[i.saturating_sub(1)]));
                let r = right(d);
                let y = |q: usize| { let v = add(f.p[i], mul(r, [-f.w[i][0] - 0.4, f.w[i][1] + 0.4][q])); height(v[0], v[1]) };
                Station { p: f.p[i], n: r, w: f.w[i], a: f.a[i], y: [y(0), y(1)], yw: 0.0 }
            })
            .collect();
        // 물은 둘레 땅보다 5 m쯤 낮다: 앞뒤 240 m의 땅을 고르게 본 뒤 4.4 m보다 얕은 곳이 없게 한다. 끝에서는 자연 물가와 만난다
        let rim: Vec<f32> = st.iter().map(|q| q.y[0].min(q.y[1])).collect();
        let wide: Vec<f32> = (0..n).map(|i| { let r = &rim[i.saturating_sub(40)..(i + 41).min(n)]; r.iter().sum::<f32>() / r.len() as f32 }).collect();
        let deep: Vec<f32> = (0..n).map(|i| wide[i.saturating_sub(3)..(i + 4).min(n)].iter().zip(&rim[i.saturating_sub(3)..]).map(|(a, b)| (a - 5.0).min(b - 4.4)).fold(f32::MAX, f32::min)).collect();
        for (i, q) in st.iter_mut().enumerate() {
            let t = ((i as f32 * f.step - 3450.0) / (end - 3450.0)).clamp(0.0, 1.0);
            q.yw = lerp(deep[i], height(q.p[0], q.p[1]) + 0.05, t);
        }
        for _ in 0..8 {
            for i in 1..n - 1 {
                st[i].yw = (st[i - 1].yw + st[i].yw * 2.0 + st[i + 1].yw) * 0.25;
                for q in 0..2 {
                    st[i].y[q] = (st[i - 1].y[q] + st[i].y[q] * 6.0 + st[i + 1].y[q]) * 0.125;
                }
            }
        }
        let mut b = Brook { step: f.step, st, spans: f.spans, stairs: vec![], stones: vec![] };
        // 다리마다 하류 쪽 양옆에 계단
        let mut from = vec![1.5f32];
        from.extend(b.spans.iter().filter(|v| v.2 != 9).map(|v| v.1 + 2.5));
        for s in from {
            for q in 0..2 {
                let k = b.side(s + 5.0, q);
                let l = (k.yr - k.yp) * 1.75;
                let e = s + LAND + l;
                if k.yr - k.yp > 2.0 && e < end - 30.0 && b.side(s, q).ledge && [s, e].iter().all(|v| { let k = b.side(*v, q); k.foot - k.walk > 2.2 }) && !b.spans.iter().any(|v| v.0 < e + 2.0 && v.1 > s - 1.0) {
                    b.stairs.push(Stair { s, q, l });
                }
            }
        }
        for i in 0..9 {
            let s = 330.0 + i as f32 * 415.0;
            if s < end - 60.0 && !b.under(s - 4.0, s + 4.0) {
                b.stones.push(s);
            }
        }
        Ok(b)
    }
    fn len(&self) -> f32 {
        (self.st.len() - 1) as f32 * self.step
    }
    fn under(&self, a: f32, b: f32) -> bool {
        self.spans.iter().any(|v| v.0 < b && v.1 > a)
    }
    fn mix(&self, s: f32) -> (Station, Station, f32) {
        let f = (s / self.step).clamp(0.0, (self.st.len() - 1) as f32);
        let i = (f as usize).min(self.st.len() - 2);
        (self.st[i], self.st[i + 1], f - i as f32)
    }
    /// 월드 좌표
    fn at(&self, s: f32, u: f32) -> V2 {
        let (a, b, t) = self.mix(s);
        let f = |q: &Station| add(q.p, mul(q.n, u));
        let (p, q) = (f(&a), f(&b));
        add(p, mul(sub(q, p), t))
    }
    fn dir(&self, s: f32) -> V2 {
        let (a, b, _) = self.mix(s);
        norm(sub(b.p, a.p))
    }
    fn side(&self, s: f32, q: usize) -> Side {
        let (a, b, t) = self.mix(s);
        let l = |f: fn(&Station, usize) -> f32| lerp(f(&a, q), f(&b, q), t);
        let (w, wa, yr, yw) = (l(|s, q| s.w[q]), l(|s, q| s.a[q]), l(|s, q| s.y[q]), l(|s, _| s.yw));
        let yp = (yw + 0.55).min(yr - 0.1);
        // 단은 물길 어디서나 같은 폭으로 두어 이웃 토막과 어긋나지 않게 한다
        let ledge = yr - yp > 2.6;
        let foot = w - 1.2;
        let bank = if s < PAVED { 0.9 } else { 1.3 };
        let walk = (foot - 3.3).max(wa + bank).min(foot - 1.0);
        Side { w, foot, walk, a: wa.min(walk - 0.3), yr, yl: if ledge { yr - 1.5 } else { yr }, yp, yw, ledge }
    }
    /// 월드 좌표에서 (s, u)
    fn locate(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let (a, b) = (self.st[0].p, self.st[self.st.len() - 1].p);
        if x < a[0] - 30.0 || x > b[0] + 30.0 || !(-5230.0..-4660.0).contains(&z) {
            return None;
        }
        let q = [x, z];
        // 물길은 거의 동쪽으로만 흐른다: x로 자리를 찾고 둘레를 훑는다
        let k = self.st.partition_point(|s| s.p[0] < x);
        for i in k.saturating_sub(7)..(k + 7).min(self.st.len() - 1) {
            let (a, b) = (&self.st[i], &self.st[i + 1]);
            let f = |n: V2| [n[1], -n[0]];
            let (da, db) = (dot(sub(q, a.p), f(a.n)), dot(sub(b.p, q), f(b.n)));
            if da >= 0.0 && db > 0.0 {
                let t = da / (da + db);
                let c = add(a.p, mul(sub(b.p, a.p), t));
                let n = norm(add(mul(a.n, 1.0 - t), mul(b.n, t)));
                let u = dot(sub(q, c), n);
                if u.abs() < 26.0 {
                    return Some(((i as f32 + t) * self.step, u));
                }
            }
        }
        None
    }
    pub fn inside(&self, x: f32, z: f32) -> bool {
        self.locate(x, z).is_some_and(|(s, u)| u.abs() < self.side(s, (u > 0.0) as usize).w + 0.2)
    }
    /// 물길이 시작되는 광장: 물길이 보이도록 나무를 세우지 않는다
    pub fn mouth(&self, x: f32, z: f32) -> bool {
        len(sub([x, z], self.st[0].p)) < 32.0
    }
    pub fn bed(&self, x: f32, z: f32) -> Option<Bed> {
        let (s, u) = self.locate(x, z)?;
        let q = (u > 0.0) as usize;
        let (k, v) = (self.side(s, q), u.abs());
        if v >= k.w {
            return None;
        }
        let mut bed = Bed { y: k.yp, water: false, span: self.under(s, s), top: k.yr };
        if v < k.a {
            let dry = self.stones.iter().any(|c| (s - c).abs() < 0.42 && (u + 20.0).rem_euclid(0.86) < 0.62);
            (bed.y, bed.water) = if dry { (k.yw + 0.24, false) } else { (k.yw, true) };
        } else if v < k.walk {
            bed.y = lerp(k.yw + 0.1, k.yp, (v - k.a) / (k.walk - k.a).max(0.1));
        } else if v > k.foot {
            bed.y = k.yl;
        }
        for t in self.stairs.iter().filter(|t| t.q == q) {
            let r = s - t.s;
            if v > k.foot - WIDE && r >= 0.0 && r < LAND + t.l {
                if r < LAND { bed.y = k.yr } else if v < k.foot { bed.y = lerp(k.yr, k.yp, (r - LAND) / t.l) }
            }
        }
        Some(bed)
    }
    /// 계단마다 길에서 산책로까지 걷는 선 (시험과 안내용)
    pub fn stair_lines(&self) -> Vec<Vec<V3>> {
        self.stairs
            .iter()
            .map(|t| {
                let sg = [-1.0, 1.0][t.q];
                let p = |s: f32, u: f32, y: f32| { let q = self.at(s, sg * u); [q[0], y, q[1]] };
                let (a, e, z) = (self.side(t.s + 0.85, t.q), self.side(t.s + LAND, t.q), self.side(t.s + LAND + t.l + 1.0, t.q));
                let m = WIDE * 0.5;
                let mut v = vec![p(t.s + 0.85, a.w + 0.9, a.yr), p(t.s + 0.85, a.foot - m, a.yr), p(t.s + LAND, e.foot - m, e.yr)];
                v.extend((1..=8).map(|i| { let f = i as f32 / 8.0; let s = t.s + LAND + t.l * f; p(s, self.side(s, t.q).foot - m, lerp(e.yr, z.yp, f)) }));
                v.push(p(t.s + LAND + t.l + 1.0, z.foot - m, z.yp));
                v
            })
            .collect()
    }
    /// 이 타일에 걸리는 구간의 마디들 (이웃 타일은 반 폭만큼 넓혀 본다)
    fn knots(&self, o: V2, grow: f32) -> Vec<[f32; 2]> {
        let mut k: Vec<f32> = (0..self.st.len()).map(|i| i as f32 * self.step).collect();
        k.extend(self.spans.iter().flat_map(|v| [v.0, v.1]));
        k.extend(self.stairs.iter().flat_map(|v| [v.s, v.s + LAND, v.s + LAND + v.l]));
        k.retain(|v| *v >= 0.0 && *v <= self.len());
        k.sort_by(f32::total_cmp);
        k.dedup_by(|a, b| (*a - *b).abs() < 0.02);
        k.windows(2)
            .map(|v| [v[0], v[1]])
            .filter(|v| {
                let p = sub(self.at((v[0] + v[1]) * 0.5, 0.0), o);
                p[0] >= -grow && p[1] >= -grow && p[0] < TILE + grow && p[1] < TILE + grow
            })
            .collect()
    }
    /// 땅에서 물길 자리를 도려낸다.
    pub fn carve(&self, o: V2, m: &mut MeshBuf) {
        if m.idx.is_empty() {
            return;
        }
        for i in 0..self.st.len() - 1 {
            let f = |s: &Station, q: usize| sub(add(s.p, mul(s.n, [-s.w[0], s.w[1]][q])), o);
            let (a, b) = (&self.st[i], &self.st[i + 1]);
            let q = [f(a, 0), f(b, 0), f(b, 1), f(a, 1)];
            if q.iter().any(|p| p[0] > -30.0 && p[1] > -30.0 && p[0] < TILE + 30.0 && p[1] < TILE + 30.0) {
                m.cut4(q);
            }
        }
    }
    /// 물길 안에는 나무나 시설이 저절로 서지 않게 하고, 산책로를 길로 더한다.
    pub fn patch(&self, t: &mut TileData) {
        let o = t.origin();
        let list = self.knots(o, 30.0);
        if list.is_empty() {
            return;
        }
        for j in 0..COVER {
            for i in 0..COVER {
                let v = &mut t.cover[j * COVER + i];
                if *v & 32 != 0 {
                    continue;
                }
                let g = [o[0] + i as f32 * 2.0 + 1.0, o[1] + j as f32 * 2.0 + 1.0];
                if let Some((s, u)) = self.locate(g[0], g[1]) {
                    let k = self.side(s, (u > 0.0) as usize);
                    if u.abs() < k.w + 0.8 {
                        *v = if u.abs() < k.a + 0.3 { 4 } else { 1 };
                        continue;
                    }
                    if u.abs() < k.w + 4.0 && *v & 31 == 0 {
                        *v = 9;
                    }
                }
                // 물길이 시작되기 전의 자리는 자료에 물이라 적혀 있어도 광장이다
                if *v == 4 && len(sub(g, self.st[0].p)) < 45.0 {
                    *v = 9;
                }
            }
        }
        // 물가로 내려가는 자료의 보행로는 여기의 계단과 산책로가 대신한다
        t.edges.retain(|e| {
            if e.k != 9 {
                return true;
            }
            let (mut n, mut hit) = (0, 0);
            for q in e.pts.windows(2) {
                for i in 0..6 {
                    let f = (i as f32 + 0.5) / 6.0;
                    n += 1;
                    hit += self.locate(o[0] + lerp(q[0][0], q[1][0], f), o[1] + lerp(q[0][2], q[1][2], f)).is_some_and(|(s, u)| u.abs() < self.side(s, (u > 0.0) as usize).w + 0.5 && !self.under(s - 1.0, s + 1.0)) as i32;
                }
            }
            hit * 5 < n || hit < 2
        });
        // 자료에 담으로 적힌 옹벽은 여기서 새로 쌓으므로 뺀다
        t.walls.retain(|f| {
            let m = add(o, mul(add(f.a, f.b), 0.5));
            self.locate(m[0], m[1]).is_none_or(|(s, u)| u.abs() > self.side(s, (u > 0.0) as usize).w + 3.5)
        });
        t.waters.retain(|q| { let r = &q.poly.rings[0]; r.iter().filter(|p| self.inside(o[0] + p[0], o[1] + p[1])).count() * 2 < r.len() });
        t.points.retain(|p| p.t == 3 || !self.inside(o[0] + p.x, o[1] + p.z));
        t.buildings.retain(|b| { let c = add(o, obb(&b.pts).0); b.hero || !self.inside(c[0], c[1]) });
        for q in 0..2usize {
            let sg = [-1.0, 1.0][q];
            let mut run: Vec<usize> = vec![];
            let n = self.st.len() - 3;
            for i in 0..n {
                let p = sub(self.st[i].p, o);
                let here = p[0] >= 0.0 && p[1] >= 0.0 && p[0] < TILE && p[1] < TILE;
                if here || !run.is_empty() {
                    run.push(i);
                }
                if (!here || i + 1 == n) && !run.is_empty() {
                    if run.len() > 2 {
                        let pts: Vec<V3> = run.iter().map(|i| { let s = *i as f32 * self.step; let k = self.side(s, q); let p = sub(self.at(s, sg * (k.walk + 0.85)), o); [p[0], k.yp + 0.02, p[1]] }).collect();
                        let id = |i: usize| 0xF000_0000 | (q as u32) << 20 | (i as u32) << 6;
                        t.edges.push(Edge { k: 9, lanes: 0, flags: 0, width: 1.5, name: Edge::LOW, a: id(run[0]), b: id(run[run.len() - 1]), trim: [0.0; 2], vflags: vec![2; pts.len()], wide: vec![1.5; pts.len()], pts });
                    }
                    run.clear();
                }
            }
        }
    }
    /// 부딪히는 것들: 옹벽과 난간, 계단 옆면, 다리 난간 (타일 안 좌표)
    pub fn blocks(&self, o: V2) -> Blocks {
        let mut out: Blocks = vec![];
        let mut strip = |s: [f32; 2], u: [f32; 2], y0: f32, y1: f32| {
            let mut p: Vec<V2> = [(s[0], u[0]), (s[1], u[0]), (s[1], u[1]), (s[0], u[1])].iter().map(|(s, u)| sub(self.at(*s, *u), o)).collect();
            if area(&p) < 0.0 {
                p.reverse();
            }
            out.push((p, y0, y1));
        };
        for v in self.knots(o, 0.0) {
            let mid = (v[0] + v[1]) * 0.5;
            let span = self.under(mid, mid);
            for q in 0..2 {
                let sg = [-1.0f32, 1.0][q];
                let k = self.side(mid, q);
                if k.yr - k.yp < 0.8 {
                    continue;
                }
                match self.stairs.iter().find(|t| t.q == q && mid > t.s && mid < t.s + LAND + t.l) {
                    Some(t) if mid < t.s + LAND => {
                        strip([t.s - 0.14, t.s], [sg * (k.foot - WIDE), sg * k.w], k.yp - 1.0, k.yr + 1.0);
                        strip(v, [sg * (k.foot - WIDE - 0.14), sg * (k.foot - WIDE)], k.yp - 1.0, k.yr + 1.0);
                        continue;
                    }
                    Some(t) => {
                        let h = |s: f32| lerp(k.yr, k.yp, (s - t.s - LAND) / t.l);
                        let n = ((v[1] - v[0]) / 1.2).ceil();
                        for i in 0..n as i32 {
                            let (a, b) = (lerp(v[0], v[1], i as f32 / n), lerp(v[0], v[1], (i + 1) as f32 / n));
                            strip([a, b], [sg * (k.foot - WIDE - 0.14), sg * (k.foot - WIDE)], k.yp - 1.0, h((a + b) * 0.5) + 0.95);
                        }
                    }
                    None => {}
                }
                strip(v, [sg * k.foot, sg * (k.w + 0.28)], k.yp - 2.0, if span { k.yr - 0.05 } else { k.yr + 1.05 });
            }
        }
        for v in &self.spans {
            let c = sub(self.at((v.0 + v.1) * 0.5, 0.0), o);
            if c[0] < 0.0 || c[1] < 0.0 || c[0] >= TILE || c[1] >= TILE {
                continue;
            }
            for (s, e) in [(v.0, 0.3f32), (v.1, -0.3)] {
                let (a, b) = (self.side(s, 0), self.side(s, 1));
                strip([s.min(s + e), s.max(s + e)], [-a.w, b.w], a.yr.min(b.yr) - 0.8, a.yr.max(b.yr) + 1.05);
            }
        }
        // 물이 시작되는 벽
        let c = sub(self.at(0.0, 0.0), o);
        if c[0] >= 0.0 && c[1] >= 0.0 && c[0] < TILE && c[1] < TILE {
            let (a, b) = (self.side(0.0, 0), self.side(0.0, 1));
            strip([0.0, 0.5], [-a.w, b.w], a.yp - 2.0, a.yr.max(b.yr) + 1.05);
        }
        out
    }
}
pub fn near(t: &TileData) -> bool {
    (9..=17).contains(&t.tx) && (-11..=-9).contains(&t.tz)
}

/// 바깥쪽을 to로 맞춘 네모
fn quad(m: &mut MeshBuf, mut p: [V3; 4], mut uv: [V2; 4], c: [f32; 4], to: V3) {
    let (a, b) = (sub3(p[1], p[0]), sub3(p[3], p[0]));
    let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    if n[0] * to[0] + n[1] * to[1] + n[2] * to[2] < 0.0 {
        p.swap(1, 3);
        uv.swap(1, 3);
    }
    m.quad(p, uv, c);
}
const UP: V3 = [0.0, 1.0, 0.0];

/// 돌로 된 부분 (외벽 메시)
pub fn stone(w: &World, t: &TileData, detail: bool, m: &mut MeshBuf) {
    let Some(b) = w.brook.as_ref().filter(|_| near(t)) else { return };
    let o = t.origin();
    m.uv1.resize(m.pos.len(), [0.0; 2]);
    for v in b.knots(o, 0.0) {
        let mid = (v[0] + v[1]) * 0.5;
        let l = v[1] - v[0];
        let span = b.under(mid, mid);
        let p = |s: f32, u: f32, y: f32| { let q = sub(b.at(s, u), o); [q[0], y, q[1]] };
        for q in 0..2usize {
            let sg = [-1.0f32, 1.0][q];
            let k = [b.side(v[0], q), b.side(v[1], q)];
            let n = right(b.dir(mid));
            let inw = [-n[0] * sg, 0.0, -n[1] * sg];
            // 세로 면: 두 끝의 (u, y아래)~(u, y위)
            let wall = |m: &mut MeshBuf, u: [f32; 2], lo: [f32; 2], hi: [f32; 2], c: [f32; 4], to: V3| {
                quad(m, [p(v[0], sg * u[0], lo[0]), p(v[1], sg * u[1], lo[1]), p(v[1], sg * u[1], hi[1]), p(v[0], sg * u[0], hi[0])], [[v[0], lo[0]], [v[1], lo[1]], [v[1], hi[1]], [v[0], hi[0]]], c, to);
            };
            let flat = |m: &mut MeshBuf, u: [[f32; 2]; 2], y: [f32; 2], c: [f32; 4]| {
                quad(m, [p(v[0], sg * u[0][0], y[0]), p(v[1], sg * u[1][0], y[1]), p(v[1], sg * u[1][1], y[1]), p(v[0], sg * u[0][1], y[0])], [[v[0], u[0][0]], [v[1], u[1][0]], [v[1], u[1][1]], [v[0], u[0][1]]], c, UP);
            };
            let g = |f: fn(&Side) -> f32| [f(&k[0]), f(&k[1])];
            let add2 = |a: [f32; 2], d: f32| [a[0] + d, a[1] + d];
            let (uw, uf, yr, yl, yp) = (g(|k| k.w), g(|k| k.foot), g(|k| k.yr), g(|k| k.yl), g(|k| k.yp));
            let h = (yr[0] - yp[0]).max(0.4);
            let ashlar = code(STONE, 0, 112, h, 60.0);
            let slab = |s: u8| code(STONE, 1, s - 62, 0.4, l);
            // 난간을 받치는 갓돌
            if !span {
                let (c0, c1) = (add2(uw, -0.07), add2(uw, 0.34));
                flat(m, [[c0[0], c1[0]], [c0[1], c1[1]]], add2(yr, 0.17), slab(150));
                wall(m, c0, add2(yr, -0.12), add2(yr, 0.17), slab(150), inw);
                wall(m, c1, add2(yr, -0.3), add2(yr, 0.17), slab(150), [-inw[0], 0.0, -inw[2]]);
            }
            if k[0].ledge && k[1].ledge {
                wall(m, uw, add2(yl, -0.2), add2(yr, if span { 0.0 } else { -0.1 }), ashlar, inw);
                let (e0, e1) = (add2(uw, -1.02), add2(uw, -0.82));
                flat(m, [[e0[0], e1[0]], [e0[1], e1[1]]], add2(yl, 0.12), slab(140));
                wall(m, e1, add2(yl, -0.15), add2(yl, 0.12), slab(140), [-inw[0], 0.0, -inw[2]]);
                quad(m, [p(v[0], sg * uf[0], yp[0] - 0.1), p(v[1], sg * uf[1], yp[1] - 0.1), p(v[1], sg * e0[1], yl[1] + 0.12), p(v[0], sg * e0[0], yl[0] + 0.12)], [[v[0], yp[0]], [v[1], yp[1]], [v[1], yl[1]], [v[0], yl[0]]], ashlar, inw);
            } else {
                quad(m, [p(v[0], sg * uf[0], yp[0] - 0.1), p(v[1], sg * uf[1], yp[1] - 0.1), p(v[1], sg * uw[1], yr[1]), p(v[0], sg * uw[0], yr[0])], [[v[0], yp[0]], [v[1], yp[1]], [v[1], yr[1]], [v[0], yr[0]]], ashlar, inw);
            }
            // 산책로 물 쪽 끝
            let (uk, ua, yw) = (g(|k| k.walk), g(|k| k.a), g(|k| k.yw));
            if mid < PAVED {
                // 물로 내려앉은 돌 두 단
                let mdl = [(uk[0] + ua[0]) * 0.5, (uk[1] + ua[1]) * 0.5];
                let r = |f: f32| [lerp(yp[0], yw[0], f), lerp(yp[1], yw[1], f)];
                wall(m, uk, r(0.36), add2(yp, 0.02), slab(150), inw);
                flat(m, [[uk[0], mdl[0]], [uk[1], mdl[1]]], r(0.36), slab(145));
                wall(m, mdl, r(0.72), r(0.36), slab(140), inw);
                flat(m, [[mdl[0], ua[0]], [mdl[1], ua[1]]], r(0.72), slab(120));
                wall(m, ua, r(1.7), r(0.72), slab(95), inw);
            } else {
                flat(m, [[uk[0], uk[0] - 0.22], [uk[1], uk[1] - 0.22]], add2(yp, 0.05), slab(120));
                wall(m, add2(uk, -0.22), add2(yp, -0.3), add2(yp, 0.05), slab(110), inw);
                wall(m, uk, add2(yp, -0.02), add2(yp, 0.05), slab(120), [-inw[0], 0.0, -inw[2]]);
            }
        }
        if span {
            deck(b, o, v, m, detail);
        }
    }
    for t in b.stairs.iter() {
        steps(b, o, t, m);
    }
    for c in &b.stones {
        let k = [b.side(*c, 0), b.side(*c, 1)];
        let q = sub(b.at(*c, 0.0), o);
        if !(0.0..TILE).contains(&q[0]) || !(0.0..TILE).contains(&q[1]) {
            continue;
        }
        let d = right(b.dir(*c));
        let mut u = -((k[0].a + 20.0) / 0.86).floor() * 0.86 + 20.0 * 0.0;
        // 밟는 자리는 bed()의 되풀이와 맞춘다
        u = (((u + 20.0) / 0.86).round() * 0.86) - 20.0;
        while u < k[1].a {
            let at = sub(b.at(*c, u + 0.31), o);
            m.block([at[0], k[0].yw - 0.4, at[1]], d, 0.31, 0.42, 0.64, code(STONE, 1, 70, 0.4, 1.0));
            u += 0.86;
        }
    }
    // 청계광장의 폭포 벽
    let c = sub(b.at(0.0, 0.0), o);
    if (0.0..TILE).contains(&c[0]) && (0.0..TILE).contains(&c[1]) {
        let (n, s) = (b.side(0.0, 0), b.side(0.0, 1));
        let d = b.dir(0.0);
        let to = [d[0], 0.0, d[1]];
        let p = |s: f32, u: f32, y: f32| { let q = sub(b.at(s, u), o); [q[0], y, q[1]] };
        let ash = code(STONE, 0, 92, n.yr - n.yw, 40.0);
        let mid = n.yw + (n.yr - n.yw) * 0.45;
        quad(m, [p(0.02, -n.w, n.yw - 0.5), p(0.02, s.w, n.yw - 0.5), p(0.02, s.w, s.yr), p(0.02, -n.w, n.yr)], [[0.0, n.yw], [n.w + s.w, n.yw], [n.w + s.w, s.yr], [0.0, n.yr]], ash, to);
        let half = n.a.min(s.a) + 0.6;
        let c = sub(b.at(0.9, 0.0), o);
        m.block([c[0], n.yw - 0.5, c[1]], d, 0.9, half, mid - n.yw + 0.5, ash);
        let c = sub(b.at(0.22, 0.0), o);
        m.block([c[0], n.yr - 0.2, c[1]], d, 0.24, (n.w + s.w) * 0.5, 0.45, code(STONE, 1, 88, 0.4, 20.0));
    }
    // 하류 끝: 자연 물가의 땅과 만나는 곳을 돌로 막는다
    let e = b.len();
    let c = sub(b.at(e, 0.0), o);
    if (0.0..TILE).contains(&c[0]) && (0.0..TILE).contains(&c[1]) {
        let k = [b.side(e, 0), b.side(e, 1)];
        let d = b.dir(e);
        let g = |f: f32| { let q = b.at(e, f * k[(f > 0.0) as usize].w); (sub(q, o), w.height(q[0], q[1]) + 0.05) };
        for i in 0..16 {
            let ((p, y0), (q, y1)) = (g(i as f32 / 8.0 - 1.0), g((i + 1) as f32 / 8.0 - 1.0));
            let low = k[0].yw - 1.0;
            quad(m, [[p[0], low, p[1]], [q[0], low, q[1]], [q[0], y1.max(low), q[1]], [p[0], y0.max(low), p[1]]], [[i as f32 * 2.0, low], [i as f32 * 2.0 + 2.0, low], [i as f32 * 2.0 + 2.0, y1], [i as f32 * 2.0, y0]], code(STONE, 0, 100, 3.0, 40.0), [-d[0], 0.0, -d[1]]);
        }
    }
    m.uv1.resize(m.pos.len(), [0.0; 2]);
}
fn rock(m: &mut MeshBuf, c: V3, r: f32, rng: &mut Rng) {
    let n = 7;
    let g = rng.range(0.085, 0.20);
    let col = [g * 1.04, g, g * 0.90, 0.0];
    let b = m.pos.len() as u32;
    let (sx, turn) = (rng.range(0.75, 1.25), rng.f() * 6.28);
    for (h, k) in [(-0.4f32, 1.0f32), (0.25, 0.92), (0.62, 0.55)] {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + turn;
            let j = rng.range(0.82, 1.12) * k * r;
            let nr = norm3([a.cos(), 0.3 + h, a.sin()]);
            m.v([c[0] + a.cos() * j * sx, c[1] + h * r * rng.range(0.85, 1.15), c[2] + a.sin() * j], nr, [a * r + c[0], h * r], col);
        }
    }
    let top = m.v([c[0], c[1] + r * 0.72, c[2]], UP, [c[0], c[2]], col);
    for i in 0..n {
        let j = (i + 1) % n;
        for k in 0..2 {
            let (p, q) = (b + k * n, b + (k + 1) * n);
            m.idx.extend([p + i, q + i, q + j, p + i, q + j, p + j]);
        }
        m.idx.extend([b + 2 * n + i, top, b + 2 * n + j]);
    }
}
fn deck(b: &Brook, o: V2, v: [f32; 2], m: &mut MeshBuf, detail: bool) {
    let sp = *b.spans.iter().find(|s| s.0 <= v[0] + 0.01 && s.1 >= v[1] - 0.01).unwrap_or(&(v[0], v[1], 3));
    let foot = sp.2 == 9;
    let k = [[b.side(v[0], 0), b.side(v[0], 1)], [b.side(v[1], 0), b.side(v[1], 1)]];
    let p = |e: usize, f: f32, y: f32| { let q = (f > 0.0) as usize; let c = sub(b.at(v[e], f * k[e][q].w), o); [c[0], y, c[1]] };
    let top = |e: usize, f: f32| lerp(k[e][0].yr, k[e][1].yr, f * 0.5 + 0.5);
    let sof = |e: usize, f: f32| {
        let c = k[e][0].yr.min(k[e][1].yr);
        if foot { top(e, f) - 0.42 - 0.35 * f * f } else { let c = c - 0.85; c - (c - k[e][0].yp - 2.2).max(0.3) * f * f }
    };
    let n = 14;
    let d = b.dir(sp.0);
    let c = code(STONE, if foot { 1 } else { 0 }, if foot { 90 } else { 128 }, 2.0, 40.0);
    for i in 0..n {
        let (f0, f1) = (i as f32 / n as f32 * 2.0 - 1.0, (i + 1) as f32 / n as f32 * 2.0 - 1.0);
        let wide = k[0][0].w + k[0][1].w;
        let (x0, x1) = (f0 * wide * 0.5, f1 * wide * 0.5);
        quad(m, [p(0, f0, sof(0, f0)), p(1, f0, sof(1, f0)), p(1, f1, sof(1, f1)), p(0, f1, sof(0, f1))], [[v[0], x0], [v[1], x0], [v[1], x1], [v[0], x1]], code(STONE, 1, 110, 2.0, 40.0), [0.0, -1.0, 0.0]);
        for (e, s, sg) in [(0usize, sp.0, -1.0f32), (1, sp.1, 1.0)] {
            if (v[e] - s).abs() < 0.02 {
                let to = [d[0] * sg, 0.0, d[1] * sg];
                let (y0, y1) = (top(e, f0) + 0.18, top(e, f1) + 0.18);
                quad(m, [p(e, f0, sof(e, f0)), p(e, f1, sof(e, f1)), p(e, f1, y1), p(e, f0, y0)], [[x0, sof(e, f0)], [x1, sof(e, f1)], [x1, y1], [x0, y0]], c, to);
            }
        }
    }
    // 난간: 돌기둥과 굵은 돌 가로대 (보행교는 가는 쇠 난간)
    for (e, s, sg) in [(0usize, sp.0, 1.0f32), (1, sp.1, -1.0)] {
        if (v[e] - s).abs() > 0.02 {
            continue;
        }
        let (a, z) = (sub(b.at(s + sg * 0.18, -k[e][0].w - 0.2), o), sub(b.at(s + sg * 0.18, k[e][1].w + 0.2), o));
        let l = len(sub(z, a));
        let dir = norm(sub(z, a));
        let y = |t: f32| lerp(k[e][0].yr, k[e][1].yr, t);
        let c = if foot { code(STONE, 1, 40, 1.0, 1.0) } else { code(STONE, 1, 122, 1.0, 1.0) };
        let cells = (l / 2.0).round().max(2.0) as i32;
        for i in 0..=cells {
            let t = i as f32 / cells as f32;
            let q = add(a, mul(dir, l * t));
            let (h, r) = if foot { (1.12, 0.035) } else { (1.28, 0.13) };
            m.block([q[0], y(t), q[1]], dir, r, r, h, c);
            if i < cells {
                let u = (i as f32 + 0.5) / cells as f32;
                let q = add(a, mul(dir, l * u));
                let half = l / cells as f32 * 0.5;
                let bars: &[(f32, f32, f32)] = if foot { &[(1.05, 0.03, 0.06), (0.15, 0.02, 0.04)] } else { &[(0.92, 0.10, 0.17), (0.0, 0.14, 0.24)] };
                for (h, r, th) in bars {
                    m.block([q[0], y(u) + h, q[1]], dir, half, *r, *th, c);
                }
                if detail {
                    let k = if foot { 12 } else { 4 };
                    for j in 0..k {
                        let q = add(q, mul(dir, ((j as f32 + 0.5) / k as f32 * 2.0 - 1.0) * half));
                        let r = if foot { 0.012 } else { 0.075 };
                        m.block([q[0], y(u) + 0.2, q[1]], dir, r, r, if foot { 0.86 } else { 0.72 }, c);
                    }
                }
            }
        }
    }
}
fn steps(b: &Brook, o: V2, t: &Stair, m: &mut MeshBuf) {
    let c = sub(b.at(t.s, 0.0), o);
    if !(0.0..TILE).contains(&c[0]) || !(0.0..TILE).contains(&c[1]) {
        return;
    }
    let sg = [-1.0f32, 1.0][t.q];
    let k = b.side(t.s + 4.0, t.q);
    let col = |s: u8, h: f32| code(STONE, 1, s - 58, h, 2.0);
    let put = |m: &mut MeshBuf, s: f32, len: f32, u0: f32, u1: f32, y0: f32, y1: f32, c: [f32; 4]| {
        let p = sub(b.at(s + len * 0.5, sg * (u0 + u1) * 0.5), o);
        m.block([p[0], y0, p[1]], b.dir(s), len * 0.5, (u1 - u0).abs() * 0.5, y1 - y0, c);
    };
    let (f, y0) = (b.side(t.s, t.q), k.yp - 0.3);
    put(m, t.s, LAND, f.foot - WIDE, f.w + 0.05, y0, f.yr + 0.1, col(140, 4.0));
    let n = ((f.yr - k.yp) / 0.165).round().max(2.0);
    for i in 0..n as i32 {
        let s = t.s + LAND + t.l * i as f32 / n;
        let e = b.side(s, t.q);
        let y = lerp(f.yr, k.yp, (i as f32 + 1.0) / n);
        put(m, s, t.l / n, e.foot - WIDE, e.foot, y0, y + 0.02, col(if i % 2 == 0 { 146 } else { 134 }, 4.0));
        // 옆막이
        put(m, s, t.l / n, e.foot - WIDE - 0.14, e.foot - WIDE, y0, y + 0.34, col(150, 4.0));
    }
}

/// 산책로와 다리 위 바닥 (도로 메시), 물
pub fn floor(w: &World, t: &TileData, r: &mut RoadMesh, lod: u8) {
    let Some(b) = w.brook.as_ref().filter(|_| near(t)) else { return };
    let o = t.origin();
    let pave = mat(M_WALK, 0, 1.0, 0);
    let list = b.knots(o, 0.0);
    r.road.uv1.resize(r.road.pos.len(), [0.0; 2]);
    for v in list {
        let mid = (v[0] + v[1]) * 0.5;
        let p = |s: f32, u: f32, y: f32| { let q = sub(b.at(s, u), o); [q[0], y, q[1]] };
        let k: Vec<[Side; 2]> = v.iter().map(|s| [b.side(*s, 0), b.side(*s, 1)]).collect();
        if lod < 3 {
            for q in 0..2usize {
                let sg = [-1.0f32, 1.0][q];
                let (a, e) = (k[0][q], k[1][q]);
                quad(&mut r.road, [p(v[0], sg * a.walk, a.yp), p(v[1], sg * e.walk, e.yp), p(v[1], sg * e.foot, e.yp), p(v[0], sg * a.foot, a.yp)], [[v[0], a.walk], [v[1], e.walk], [v[1], e.foot], [v[0], a.foot]], pave, UP);
                let g = |s: f32, u: f32| { let q = b.at(s, u); w.height(q[0], q[1]) + 0.03 };
                if !b.under(mid, mid) && lod == 0 {
                    let (u0, u1) = (sg * (a.w + 0.3), sg * (e.w + 0.3));
                    quad(&mut r.road, [p(v[0], u0, g(v[0], u0)), p(v[1], u1, g(v[1], u1)), p(v[1], u1 + sg * 1.7, g(v[1], u1 + sg * 1.7)), p(v[0], u0 + sg * 1.7, g(v[0], u0 + sg * 1.7))], [[v[0], 0.0], [v[1], 0.0], [v[1], 1.7], [v[0], 1.7]], pave, UP);
                }
            }
            if b.under(mid, mid) {
                let g = |s: f32, f: f32| { let k = b.side(s, (f > 0.0) as usize); let q = b.at(s, f * (k.w + 0.4)); [q[0] - o[0], w.height(q[0], q[1]) + 0.03, q[1] - o[1]] };
                for i in 0..10 {
                    let (f0, f1) = (i as f32 * 0.2 - 1.0, i as f32 * 0.2 - 0.8);
                    quad(&mut r.road, [g(v[0], f0), g(v[1], f0), g(v[1], f1), g(v[0], f1)], [[v[0], f0 * 9.0], [v[1], f0 * 9.0], [v[1], f1 * 9.0], [v[0], f1 * 9.0]], pave, UP);
                }
            }
            r.road.uv1.resize(r.road.pos.len(), [0.0; 2]);
        }
        let up = |e: usize| if lod < 3 { k[e][0].yw } else { b.side(v[e], 0).yr + 0.3 };
        let f = |e: usize, q: usize| k[e][q].a + 0.35;
        // 색의 r=0은 얕은 개울임을 알린다
        quad(&mut r.water, [p(v[0], -f(0, 0), up(0)), p(v[1], -f(1, 0), up(1)), p(v[1], f(1, 1), up(1)), p(v[0], f(0, 1), up(0))], [[0.0; 2]; 4], [0.0, 1.0, 1.0, 1.0], UP);
    }
}
/// 화단과 물가의 흙 (지형 메시: uv는 타일 안 자리)
pub fn soil(w: &World, t: &TileData, m: &mut MeshBuf) {
    let Some(b) = w.brook.as_ref().filter(|_| near(t)) else { return };
    let o = t.origin();
    for v in b.knots(o, 0.0) {
        let mid = (v[0] + v[1]) * 0.5;
        for q in 0..2usize {
            let sg = [-1.0f32, 1.0][q];
            let k = [b.side(v[0], q), b.side(v[1], q)];
            let mut put = |u: [[f32; 2]; 2], y: [[f32; 2]; 2]| {
                let p = |e: usize, j: usize| { let c = sub(b.at(v[e], sg * u[e][j]), o); [c[0], y[e][j], c[1]] };
                let c = [p(0, 0), p(1, 0), p(1, 1), p(0, 1)];
                quad(m, c, c.map(|c| [c[0] / TILE, c[2] / TILE]), [1.0; 4], UP);
            };
            if k[0].ledge && k[1].ledge {
                put(k.map(|k| [k.w - 0.83, k.w]), k.map(|k| [k.yl + 0.05, k.yl + 0.08]));
            }
            if mid >= PAVED {
                put(k.map(|k| [k.a - 0.5, k.walk - 0.2]), k.map(|k| [k.yw - 0.25, k.yp - 0.02]));
            }
        }
    }
}
/// 옹벽 위 난간, 화단의 떨기나무, 물가 풀과 나무, 폭포
pub fn green(w: &World, t: &TileData, m: &mut PropMesh, detail: bool) {
    let Some(b) = w.brook.as_ref().filter(|_| near(t)) else { return };
    let o = t.origin();
    let iron = [0.055, 0.075, 0.065, 0.35];
    let mut rng = Rng::new((t.tx * 31 + t.tz) as u64);
    for v in b.knots(o, 0.0) {
        let mid = (v[0] + v[1]) * 0.5;
        let span = b.under(mid, mid);
        let l = v[1] - v[0];
        for q in 0..2usize {
            let sg = [-1.0f32, 1.0][q];
            let k = b.side(mid, q);
            let gap = b.stairs.iter().any(|t| t.q == q && mid > t.s && mid < t.s + LAND);
            if detail && !span && !gap && k.yr - k.yp > 0.8 {
                let e = [b.side(v[0], q), b.side(v[1], q)];
                let p = |t: f32, y: f32| { let s = lerp(v[0], v[1], t); let c = sub(b.at(s, sg * (lerp(e[0].w, e[1].w, t) + 0.13)), o); [c[0], lerp(e[0].yr, e[1].yr, t) + 0.17 + y, c[1]] };
                for (y, r) in [(0.98, 0.034), (0.80, 0.016), (0.12, 0.018)] {
                    m.tube(p(0.0, y), p(1.0, y), r, r, 5, iron, false);
                }
                let n = (l / 2.0).ceil().max(1.0) as i32;
                let d = b.dir(mid);
                for i in 0..n {
                    let t = i as f32 / n as f32;
                    m.block(p(t, 0.0), d, 0.028, 0.045, 0.99, iron);
                    for j in 1..12 {
                        let c = p(t + j as f32 / 12.0 / n as f32, 0.12);
                        m.block(c, d, 0.008, 0.008, 0.68, iron);
                    }
                }
            }
            if span {
                continue;
            }
            // 화단: 늘어진 덩굴과 떨기나무
            if k.ledge && detail {
                let mut s = v[0];
                while s < v[1] {
                    let e = b.side(s, q);
                    if !b.stairs.iter().any(|t| t.q == q && s > t.s - 0.4 && s < t.s + LAND + 0.4) {
                        let c = sub(b.at(s, sg * (e.w - rng.range(0.35, 0.7))), o);
                        bush(m, [c[0], e.yl + 0.12, c[1]], rng.range(0.34, 0.62), 0, &mut rng);
                        if rng.chance(0.22) {
                            let c = sub(b.at(s, sg * (e.w - 1.06)), o);
                            for i in 0..3 {
                                bush(m, [c[0], e.yl - 0.1 - i as f32 * rng.range(0.3, 0.5), c[1]], rng.range(0.28, 0.42), 0, &mut rng);
                            }
                        }
                    }
                    s += rng.range(0.55, 1.0);
                }
            }
            if mid > PAVED && detail {
                let mut s = v[0] + 0.3;
                while s < v[1] {
                    let e = b.side(s, q);
                    let r = rng.range(0.16, 0.52);
                    let c = sub(b.at(s, sg * (e.a + rng.range(-0.35, 0.55))), o);
                    rock(&mut m.solid, [c[0], e.yw - r * 0.3, c[1]], r, &mut rng);
                    s += r * rng.range(1.3, 3.4);
                }
            }
            // 옹벽 아래를 비추는 등
            let post = (mid / 17.0).floor();
            if v[0] <= post * 17.0 + 8.5 && v[1] > post * 17.0 + 8.5 && k.yr - k.yp > 2.4 {
                let c = sub(b.at(post * 17.0 + 8.5, sg * (k.foot - 0.32)), o);
                m.lamps.push([c[0], k.yp + 2.3, c[1]]);
                m.block([c[0], k.yp + 2.32, c[1]], b.dir(mid), 0.09, 0.26, 0.07, iron);
            }
            if mid > PAVED {
                let mut s = v[0];
                while s < v[1] && detail {
                    let e = b.side(s, q);
                    let f = rng.f();
                    let u = lerp(e.a + 0.1, e.walk - 0.4, f);
                    let c = sub(b.at(s, sg * u), o);
                    bush(m, [c[0], lerp(e.yw, e.yp, f), c[1]], rng.range(0.18, 0.46), 1, &mut rng);
                    s += (0.42 / (e.walk - e.a).max(0.6)).max(0.16) * rng.range(0.7, 1.5);
                }
                // 물가의 버드나무 자리
                if rng.chance(l / 15.0) && k.walk - k.a > 1.0 {
                    let c = sub(b.at(mid, sg * (k.a + (k.walk - k.a) * 0.55)), o);
                    let a = rng.f() * 6.28;
                    m.inst.push(Inst { id: rng.below(3) as u16 + if rng.chance(0.2) { 3 } else { 0 }, at: [c[0], k.yw + 0.2, c[1]], dir: [a.cos(), a.sin()], scale: rng.range(0.34, 0.62), tag: 1 + rng.below(250) });
                }
            }
        }
    }
    let c = sub(b.at(0.0, 0.0), o);
    if (0.0..TILE).contains(&c[0]) && (0.0..TILE).contains(&c[1]) {
        // 두 단으로 떨어지는 물
        let (n, s) = (b.side(0.0, 0), b.side(0.0, 1));
        let half = n.a.min(s.a) + 0.4;
        let mid = n.yw + (n.yr - n.yw) * 0.45;
        let p = |s: f32, u: f32, y: f32| { let q = sub(b.at(s, u), o); [q[0], y, q[1]] };
        let d = b.dir(0.0);
        for (s0, s1, y0, y1) in [(0.06, 0.30, n.yr - 0.35, mid + 0.02), (1.82, 2.10, mid + 0.03, n.yw)] {
            let mut u = -half;
            while u < half {
                let w = rng.range(0.10, 0.5);
                let g = rng.range(0.50, 0.86);
                quad(&mut m.solid, [p(s0, u, y0), p(s0, u + w, y0), p(s1 + rng.range(-0.05, 0.05), u + w, y1), p(s1, u, y1)], [[0.0; 2]; 4], [g * 0.94, g * 0.99, g, 0.1], [d[0], 0.3, d[1]]);
                u += w * rng.range(0.9, 1.25);
            }
        }
    }
}
/// 잎 그림 몇 장을 엇갈려 세운 떨기. reed면 물가의 키 큰 풀
fn bush(m: &mut PropMesh, p: V3, r: f32, reed: u32, rng: &mut Rng) {
    let kind = 0u32;
    let (a0, seed, dim) = (rng.f() * 3.14, rng.f(), rng.range(0.72, 1.15));
    for i in 0..3 {
        let a = a0 + i as f32 * 1.05;
        let (sn, cs) = a.sin_cos();
        let (h, lean) = (r * if reed > 0 { rng.range(1.3, 2.4) } else { rng.range(1.1, 1.7) }, rng.range(-1.0, 1.0) * r * if reed > 0 { 1.3 } else { 0.4 });
        let b = m.leaf.pos.len() as u32;
        let u0 = kind as f32 * 0.25 + 0.004;
        for (x, y, u, v) in [(-1.0f32, -0.12f32, 0.0f32, 0.496f32), (1.0, -0.12, 0.242, 0.496), (1.0, 1.0, 0.242, 0.004), (-1.0, 1.0, 0.0, 0.004)] {
            let q = [p[0] + cs * r * x - sn * lean * y, p[1] + h * y, p[2] + sn * r * x + cs * lean * y];
            m.leaf.v(q, norm3([cs * x * 0.5, 1.0, sn * x * 0.5]), [u0 + u, v], [(kind as f32 + 0.35) / 4.0, ((if reed > 0 { 0.50 } else { 0.58 }) + 0.2 * y) * dim, 0.35 + 0.5 * y.max(0.0), seed]);
        }
        m.leaf.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }
}
