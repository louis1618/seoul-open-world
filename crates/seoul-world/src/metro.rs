//! 지하철: 실제 노선과 역 순서, 시각표대로 달리는 열차, 역 안의 바닥과 벽 (tools/29_metro.py, 30_stations.py).
use crate::util::*;
use serde::Deserialize;
use std::{io::Read, path::Path};

/// 선로 가운데에서 승강장 끝까지, 레일에서 승강장 바닥까지, 상대식 승강장의 폭
pub const EDGE: f32 = 1.62;
pub const PLAT: f32 = 1.10;
pub const WIDE: f32 = 4.6;
/// 열차 한 량의 반폭 (문이 승강장 끝에서 4 cm 남짓 떨어진다)
pub const HALF: f32 = 1.56;
/// 문이 열려 있는 시간을 뺀 앞뒤 여유
const OPEN: f32 = 1.2;
const SHUT: f32 = 3.2;
const DWELL: f32 = 30.0;

#[derive(Deserialize)]
struct RawTrack {
    x: Vec<i64>,
    z: Vec<i64>,
    y: Vec<i64>,
    t: String,
    stops: Vec<(f64, String, i32)>,
}
#[derive(Deserialize)]
struct RawLine {
    id: String,
    name: String,
    en: String,
    color: [u8; 3],
    cars: u32,
    own: bool,
    #[serde(rename = "loop")]
    round: bool,
    tracks: Vec<RawTrack>,
}
#[derive(Deserialize)]
struct RawRing {
    p: Vec<f32>,
    open: Vec<u8>,
}
#[derive(Deserialize)]
struct RawStair {
    a: V2,
    d: V2,
    run: f32,
    hw: f32,
    y0: f32,
    y1: f32,
    k: u8,
}
#[derive(Deserialize)]
struct RawSite {
    line: usize,
    form: u8,
    h: f32,
    lp: f32,
    y: f32,
    uc: f32,
    pv: f32,
    bays: Vec<Vec<f32>>,
    u: Vec<f32>,
    x: Vec<f32>,
    z: Vec<f32>,
    ry: Vec<f32>,
    a_left: bool,
    code: Option<String>,
}
#[derive(Deserialize)]
struct RawStation {
    name: String,
    en: String,
    kind: u8,
    at: V2,
    y: f32,
    h: f32,
    rings: Vec<RawRing>,
    wells: Vec<Vec<f32>>,
    fence: Vec<[f32; 4]>,
    gates: Vec<[f32; 5]>,
    cols: Vec<[f32; 3]>,
    stairs: Vec<RawStair>,
    flights: Vec<(String, f32, f32, f32, f32, f32, f32, f32)>,
    sites: Vec<RawSite>,
}
#[derive(Deserialize)]
struct Raw {
    lines: Vec<RawLine>,
    stations: Vec<RawStation>,
}

pub struct Stop {
    /// 선로를 따라 잰 자리: 열차 가운데가 여기 선다
    pub s: f64,
    pub name: String,
    /// 문이 열리는 쪽: 1 오른쪽, -1 왼쪽
    pub side: f32,
    /// 시각표: 첫 역에서 떠난 뒤 이 역에 닿는 때와 떠나는 때 (초)
    pub arrive: f64,
    pub leave: f64,
}
struct Leg {
    from: f64,
    len: f64,
    top: f64,
    start: f64,
}
pub struct Track {
    pub p: Vec<[f64; 3]>,
    pub s: Vec<f64>,
    /// 점마다 0 지상, 1 고가, 2 땅속
    pub kind: Vec<u8>,
    pub stops: Vec<Stop>,
    pub total: f64,
    pub round: bool,
    legs: Vec<Leg>,
    /// 한 열차가 노선을 한 번 도는(끝까지 가는) 시간
    pub cycle: f64,
    /// 다니는 열차 수와 그 간격
    pub count: u32,
    pub gap: f64,
    lag: f64,
    /// 64 m 칸마다 지나는 토막들
    net: std::collections::HashMap<(i32, i32), Vec<u32>>,
}
pub struct Line {
    pub id: String,
    pub name: String,
    pub en: String,
    pub color: [u8; 3],
    pub cars: u32,
    /// 한 량의 길이
    pub car: f32,
    /// 자기 선로와 고가를 따로 세우는 노선
    pub own: bool,
    pub tracks: Vec<Track>,
}
/// 지금 달리거나 서 있는 열차.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub line: usize,
    pub track: usize,
    pub id: u32,
    /// 열차 가운데의 자리
    pub s: f64,
    pub v: f32,
    /// 서 있는 역 (달리는 중이면 다음 역)
    pub stop: usize,
    pub still: bool,
    /// 문이 열린 정도 0~1
    pub door: f32,
    /// 서 있으면 떠날 때까지, 달리면 닿을 때까지 남은 시간
    pub left: f32,
}

const ACC: f64 = 0.92;
/// 길이 d를 가장 빠르기 top으로 달리는 데 걸리는 시간
fn span(d: f64, top: f64) -> f64 {
    let v = top.min((d * ACC).sqrt());
    v / ACC + d / v.max(0.1)
}
/// 떠난 지 t초 뒤 간 거리와 빠르기
fn ride(d: f64, top: f64, t: f64) -> (f64, f64) {
    let v = top.min((d * ACC).sqrt());
    let (ta, all) = (v / ACC, v / ACC + d / v.max(0.1));
    let t = t.clamp(0.0, all);
    if t < ta {
        (0.5 * ACC * t * t, ACC * t)
    } else if t < all - ta {
        (0.5 * ACC * ta * ta + v * (t - ta), v)
    } else {
        let r = all - t;
        (d - 0.5 * ACC * r * r, ACC * r)
    }
}
impl Track {
    fn new(r: RawTrack, round: bool, gap: f64, lag: f64, berths: &[(&str, &Site)]) -> Track {
        let (mut a, mut p) = ([0i64; 3], Vec::with_capacity(r.x.len()));
        for i in 0..r.x.len() {
            a = [a[0] + r.x[i], a[1] + r.y[i], a[2] + r.z[i]];
            p.push(a.map(|v| v as f64 * 0.01));
        }
        let mut s = vec![0.0f64];
        for w in p.windows(2) {
            s.push(s[s.len() - 1] + (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]));
        }
        let n = p.len();
        let total = s[n - 1] + if round { (p[0][0] - p[n - 1][0]).hypot(p[0][2] - p[n - 1][2]) } else { 0.0 };
        let mut t = Track { p, s, kind: r.t.bytes().map(|b| b - b'0').collect(), stops: vec![], total, round, legs: vec![], cycle: 0.0, count: 0, gap, lag, net: Default::default() };
        let mut stops = r.stops;
        t.align(&mut stops, berths);
        let (n, total) = (t.p.len(), t.total);
        for i in 0..n - if round { 0 } else { 1 } {
            let (a, b) = (t.p[i], t.p[(i + 1) % n]);
            let k = |v: f64| (v / 64.0).floor() as i32;
            for x in k(a[0].min(b[0]) - 10.0)..=k(a[0].max(b[0]) + 10.0) {
                for z in k(a[2].min(b[2]) - 10.0)..=k(a[2].max(b[2]) + 10.0) {
                    t.net.entry((x, z)).or_default().push(i as u32);
                }
            }
        }
        let r = RawTrack { stops, x: vec![], y: vec![], z: vec![], t: String::new() };
        let m = r.stops.len();
        let mut clock = 0.0;
        for (i, (s, name, side)) in r.stops.iter().enumerate() {
            t.stops.push(Stop { s: *s, name: name.clone(), side: *side as f32, arrive: clock, leave: clock + DWELL as f64 });
            clock += DWELL as f64;
            let next = if i + 1 < m { r.stops[i + 1].0 } else if round { r.stops[0].0 + total } else { break };
            let len = (next - s).max(1.0);
            // 굽은 곳이 많은 구간은 천천히 달린다
            let k = (len / 24.0).ceil().max(3.0) as usize;
            let mut turn: Vec<f64> = (1..k).map(|j| { let q = s + len * j as f64 / k as f64; let (a, b) = (t.dir(q - 14.0), t.dir(q + 14.0)); (a[0] * b[1] - a[1] * b[0]).abs() / 28.0 }).collect();
            turn.sort_by(|a, b| b.total_cmp(a));
            let r = 1.0 / turn[turn.len() / 8].max(1e-5);
            let top = (r * 1.0).sqrt().clamp(9.0, 21.5);
            t.legs.push(Leg { from: *s, len, top, start: clock });
            clock += span(len, top);
        }
        t.cycle = clock;
        if m > 1 {
            t.count = if round { (clock / gap).round().max(1.0) as u32 } else { (clock / gap).ceil().max(1.0) as u32 };
            if round {
                t.gap = clock / t.count as f64;
            }
        }
        t
    }
    /// 역 안에서는 선로를 승강장 도면에 꼭 맞추고, 그 앞뒤에서 원래 자리로 부드럽게 돌아간다.
    /// 열차 가운데가 승강장 가운데에 서야 문과 스크린도어가 맞는다.
    fn align(&mut self, stops: &mut [(f64, String, i32)], berths: &[(&str, &Site)]) {
        struct Fit<'a> {
            s: f64,
            q: &'a Site,
            v: f32,
            e: f64,
            /// 앞뒤로 되돌아가는 길이
            tail: [f64; 2],
            end: [[f64; 3]; 2],
        }
        let shift = |t: &Track, q: &Site, v: f32, s: f64| -> [f64; 3] {
            let a = t.at(s);
            let uv = q.uv([a[0] as f32, a[2] as f32]);
            let b = q.p(uv[0], v);
            [b[0] as f64 - a[0], q.rail(uv[0]) as f64 - a[1], b[1] as f64 - a[2]]
        };
        let mut fits: Vec<Option<Fit>> = stops.iter().map(|(s, name, _)| {
            let mut best: Option<(f32, f64, &Site, f32)> = None;
            for (_, q) in berths.iter().filter(|b| b.0 == name) {
                let (mut u, mut at) = (f32::MAX, (*s, 0.0));
                for i in -160..=160 {
                    let k = *s + i as f64 * 0.25;
                    let a = self.at(k);
                    let uv = q.uv([a[0] as f32, a[2] as f32]);
                    if uv[0].abs() < u && (a[1] as f32 - q.y).abs() < 4.0 {
                        (u, at) = (uv[0].abs(), (k, uv[1]));
                    }
                }
                let off = (at.1.abs() - q.h).abs();
                if u < 0.4 && off < 9.0 && best.is_none_or(|b| off < b.0) {
                    best = Some((off, at.0, q, if at.1 < 0.0 { -q.h } else { q.h }));
                }
            }
            best.map(|(_, s, q, v)| Fit { s, q, v, e: q.lp as f64 * 0.5 + 4.0, tail: [90.0; 2], end: [[0.0; 3]; 2] })
        }).collect();
        let n = fits.len();
        for i in 0..n {
            for (k, j) in [(0usize, if i > 0 { Some(i - 1) } else if self.round { Some(n - 1) } else { None }), (1, if i + 1 < n { Some(i + 1) } else if self.round { Some(0) } else { None })] {
                let Some(other) = j.and_then(|j| fits[j].as_ref().map(|f| (f.s, f.e))) else { continue };
                let Some(f) = &mut fits[i] else { continue };
                let mut d = (other.0 - f.s).abs();
                if self.round { d = d.min(self.total - d) }
                f.tail[k] = ((d - f.e - other.1) * 0.5).clamp(8.0, 90.0);
            }
            if let Some(f) = &mut fits[i] {
                f.end = [shift(self, f.q, f.v, f.s - f.e), shift(self, f.q, f.v, f.s + f.e)];
            }
        }
        // 고칠 구간은 5 m마다 점을 둔다
        let mut at: Vec<f64> = vec![];
        let near = |s: f64, f: &Fit| -> f64 { let d = s - f.s; if self.round { d - (d / self.total).round() * self.total } else { d } };
        let dirty = |s: f64| fits.iter().flatten().any(|f| { let d = near(s, f); d > -f.e - f.tail[0] && d < f.e + f.tail[1] });
        at.extend(self.s.iter().copied().filter(|s| !dirty(*s)));
        for f in fits.iter().flatten() {
            let (a, b) = (-f.e - f.tail[0], f.e + f.tail[1]);
            let n = ((b - a) / 5.0).ceil() as i32;
            at.extend((0..=n).map(|i| f.s + a + (b - a) * i as f64 / n as f64).filter(|s| self.round || (0.0..=self.total).contains(s)).map(|s| self.wrap(s)));
        }
        if !self.round {
            at.extend([0.0, self.total]);
        }
        at.sort_by(|a, b| a.total_cmp(b));
        at.dedup_by(|a, b| *a - *b < 0.6);
        let (mut p, mut kind) = (Vec::with_capacity(at.len()), Vec::with_capacity(at.len()));
        for s in at {
            let mut q = self.at(s);
            for f in fits.iter().flatten() {
                let d = near(s, f);
                let k = (d > 0.0) as usize;
                let over = (d.abs() - f.e).max(0.0) / f.tail[k];
                if over >= 1.0 {
                    continue;
                }
                let (v, w) = if d.abs() <= f.e { (shift(self, f.q, f.v, s), 1.0) } else { (f.end[k], 1.0 - over * over * (3.0 - 2.0 * over)) };
                for c in 0..3 {
                    q[c] += v[c] * w;
                }
            }
            p.push(q);
            kind.push(self.kind_at(s));
        }
        (self.p, self.kind) = (p, kind);
        self.s = vec![0.0];
        for w in self.p.windows(2) {
            self.s.push(self.s[self.s.len() - 1] + (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]));
        }
        let n = self.p.len();
        let was = self.total;
        self.total = self.s[n - 1] + if self.round { (self.p[0][0] - self.p[n - 1][0]).hypot(self.p[0][2] - self.p[n - 1][2]) } else { 0.0 };
        // 정차 자리를 새 거리로 다시 잰다
        let mut before = -1.0f64;
        for ((s, ..), f) in stops.iter_mut().zip(&fits) {
            let guess = *s * self.total / was;
            let goal = f.as_ref().map(|f| f.q.p(0.0, f.v));
            let Some(g) = goal else { *s = guess; continue };
            let (mut lo, mut best) = (f64::MAX, guess);
            let mut look = |a: f64, b: f64, step: f64, best: &mut f64| {
                let mut k = a;
                while k <= b {
                    let q = self.at(k);
                    let d = (q[0] - g[0] as f64).hypot(q[2] - g[1] as f64);
                    if d < lo { (lo, *best) = (d, k) }
                    k += step;
                }
            };
            look(guess - 90.0, guess + 90.0, 1.0, &mut best);
            let c = best;
            look(c - 1.0, c + 1.0, 0.02, &mut best);
            *s = self.wrap(best);
            debug_assert!(*s > before || self.round);
            before = *s;
        }
    }
    fn wrap(&self, s: f64) -> f64 {
        if self.round { s.rem_euclid(self.total) } else { s.clamp(0.0, self.total) }
    }
    fn seg(&self, s: f64) -> (usize, usize, f64) {
        let s = self.wrap(s);
        let n = self.p.len();
        let i = self.s.partition_point(|v| *v <= s).clamp(1, n) - 1;
        let (j, e) = if i + 1 < n { (i + 1, self.s[i + 1]) } else if self.round { (0, self.total) } else { (i, self.s[i] + 1.0) };
        (i, j, ((s - self.s[i]) / (e - self.s[i]).max(1e-6)).clamp(0.0, 1.0))
    }
    /// 레일 윗면의 자리 (선로 가운데)
    pub fn at(&self, s: f64) -> [f64; 3] {
        let (i, j, t) = self.seg(s);
        let (a, b) = (self.p[i], self.p[j]);
        // 이웃한 점까지 본 부드러운 곡선 (캣멀롬)
        let n = self.p.len();
        let (h, k) = if self.round { (self.p[(i + n - 1) % n], self.p[(j + 1) % n]) } else { (self.p[i.max(1) - 1], self.p[(j + 1).min(n - 1)]) };
        std::array::from_fn(|c| {
            let (p0, p1, p2, p3) = (h[c], a[c], b[c], k[c]);
            p1 + 0.5 * t * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
        })
    }
    pub fn dir(&self, s: f64) -> [f64; 2] {
        let (a, b) = (self.at(s - 1.0), self.at(s + 1.0));
        let l = (b[0] - a[0]).hypot(b[2] - a[2]).max(1e-6);
        [(b[0] - a[0]) / l, (b[2] - a[2]) / l]
    }
    /// 이 자리에서 10 m 안에 나란한 선로의 가장 가까운 자리 (높이가 비슷할 때만)
    pub fn beside(&self, q: V2, y: f32) -> Option<V2> {
        let c = self.net.get(&((q[0] / 64.0).floor() as i32, (q[1] / 64.0).floor() as i32))?;
        let n = self.p.len();
        let mut best = (10.0f32, None);
        for i in c {
            let (a, b) = (self.p[*i as usize], self.p[(*i as usize + 1) % n]);
            let (e, t) = closest([a[0] as f32, a[2] as f32], [b[0] as f32, b[2] as f32], q);
            let l = len(sub(e, q));
            if l < best.0 && (lerp(a[1] as f32, b[1] as f32, t) - y).abs() < 1.6 {
                best = (l, Some(e));
            }
        }
        best.1
    }
    /// 이 자리에서 r m 안을 지나는 땅 위 선로의 가장 가까운 자리와 그 높이
    pub fn above(&self, q: V2, r: f32) -> Option<(V2, f32)> {
        let c = self.net.get(&((q[0] / 64.0).floor() as i32, (q[1] / 64.0).floor() as i32))?;
        let n = self.p.len();
        let mut best = (r, None);
        for i in c.iter().filter(|i| self.kind[**i as usize] != 2) {
            let (a, b) = (self.p[*i as usize], self.p[(*i as usize + 1) % n]);
            let (e, t) = closest([a[0] as f32, a[2] as f32], [b[0] as f32, b[2] as f32], q);
            let l = len(sub(e, q));
            if l < best.0 {
                best = (l, Some((e, lerp(a[1] as f32, b[1] as f32, t))));
            }
        }
        best.1
    }
    /// 이 자리 둘레 r 안을 지나는 토막들의 선로 거리 (타일마다 선로를 세울 때 쓴다)
    pub fn cells(&self) -> impl Iterator<Item = (&(i32, i32), &Vec<u32>)> {
        self.net.iter()
    }
    pub fn kind_at(&self, s: f64) -> u8 {
        self.kind[self.seg(s).0]
    }
    /// 시각 t(초)에 k번째 열차가 있는 곳. 종점 사이를 지나는 중이면 없다.
    fn train(&self, k: u32, t: f64) -> Option<(f64, f32, usize, bool, f32, f32)> {
        let all = self.count as f64 * self.gap;
        let q = (t + self.lag + k as f64 * self.gap).rem_euclid(all);
        if q >= self.cycle {
            return None;
        }
        let i = self.stops.partition_point(|s| s.arrive <= q) - 1;
        let stop = &self.stops[i];
        if q < stop.leave {
            let (a, b) = ((q - stop.arrive) as f32, (stop.leave - q) as f32);
            let ease = |x: f32| smoothstep(0.0, 1.0, x);
            return Some((stop.s, 0.0, i, true, ease((a - OPEN) / 1.6).min(ease((b - SHUT) / 1.8)), b));
        }
        let l = &self.legs[i];
        let (d, v) = ride(l.len, l.top, q - l.start);
        let left = span(l.len, l.top) - (q - l.start);
        Some((self.wrap(l.from + d), v as f32, (i + 1) % self.stops.len(), false, 0.0, left as f32))
    }
    /// k번째 열차가 이 역에 닿은 지 지난 시간 (아직이면 음수)
    pub fn since(&self, k: u32, stop: usize, t: f64) -> f64 {
        let all = self.count as f64 * self.gap;
        let q = (t + self.lag + k as f64 * self.gap - self.stops[stop].arrive).rem_euclid(all);
        if q > all * 0.5 { q - all } else { q }
    }
    /// 0번 열차가 이 역에 닿은 지 after초가 되는 시각
    pub fn when(&self, stop: usize, after: f64) -> f64 {
        self.count as f64 * self.gap * 40.0 + self.stops[stop].arrive + after - self.lag
    }
    /// 이 역에 올 열차를 차례로: 남은 시간과 번호
    pub fn coming(&self, stop: usize, t: f64) -> Vec<(f32, u32)> {
        let all = self.count as f64 * self.gap;
        let s = &self.stops[stop];
        let mut v: Vec<(f32, u32)> = (0..self.count).map(|k| {
            let q = (t + self.lag + k as f64 * self.gap).rem_euclid(all);
            (if q >= s.arrive && q < s.leave { 0.0 } else { (s.arrive - q).rem_euclid(all) as f32 }, k)
        }).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    }
    /// 열차가 가는 곳: 도는 노선은 안쪽과 바깥쪽 순환, 나머지는 끝 역
    pub fn goes(&self) -> String {
        if self.round {
            let a: f64 = self.p.windows(2).map(|w| w[0][0] * w[1][2] - w[1][0] * w[0][2]).sum();
            return if a > 0.0 { "내선순환".into() } else { "외선순환".into() };
        }
        self.stops.last().map_or(String::new(), |s| format!("{}행", s.name))
    }
    /// 이 역에 다음 열차가 닿기까지 남은 시간 (서 있으면 0)과 그 열차 번호
    pub fn next(&self, stop: usize, t: f64) -> Option<(f32, u32)> {
        let all = self.count as f64 * self.gap;
        (0..self.count).map(|k| {
            let q = (t + self.lag + k as f64 * self.gap).rem_euclid(all);
            let s = &self.stops[stop];
            (if q >= s.arrive && q < s.leave { 0.0 } else { (s.arrive - q).rem_euclid(all) as f32 }, k)
        }).min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

pub struct Ring {
    pub p: Vec<V2>,
    pub open: Vec<bool>,
}
/// 비탈: a에서 d 쪽으로 run만큼 가며 y0에서 y1로
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    pub a: V2,
    pub d: V2,
    pub run: f32,
    pub hw: f32,
    pub y0: f32,
    pub y1: f32,
    /// 여러 번 접어 오르는 긴 계단(에스컬레이터)
    pub fold: bool,
}
pub struct Flight {
    pub no: String,
    pub r: Ramp,
}
pub struct Site {
    pub line: usize,
    pub island: bool,
    /// 가운데에서 선로까지, 승강장 길이, 레일 높이
    pub h: f32,
    pub lp: f32,
    pub y: f32,
    pub uc: f32,
    pub pv: f32,
    /// 승강장 끝 쪽 u, 가운데 쪽 u, v, 반폭
    pub bays: Vec<[f32; 5]>,
    pub u: Vec<f32>,
    pub m: Vec<V2>,
    pub ry: Vec<f32>,
    pub a_left: bool,
    pub code: String,
    min: V2,
    max: V2,
}
pub struct Station {
    pub name: String,
    pub en: String,
    /// 0 지상, 1 고가, 2 땅속
    pub kind: u8,
    pub at: V2,
    pub y: f32,
    pub h: f32,
    pub rings: Vec<Ring>,
    pub wells: Vec<Vec<V2>>,
    pub fence: Vec<(V2, V2)>,
    /// 자리, 나가는 방향, 칸 수
    pub gates: Vec<(V2, V2, u32)>,
    pub cols: Vec<(V2, f32)>,
    pub stairs: Vec<Ramp>,
    /// 접어 오르는 계단이 도는 참: 네 모서리와 높이
    pub turns: Vec<([V2; 4], f32)>,
    pub flights: Vec<Flight>,
    pub sites: Vec<Site>,
    pub min: V2,
    pub max: V2,
    walls: Vec<Wall>,
    /// 8 m 칸마다 가까운 벽의 번호
    cells: std::collections::HashMap<(i32, i32), Vec<u32>>,
}
/// 몸을 막는 벽 한 장
#[derive(Clone, Copy, Debug)]
struct Wall {
    a: V2,
    b: V2,
    ya: f32,
    yb: f32,
    h: f32,
}
pub struct Metro {
    pub lines: Vec<Line>,
    pub stations: Vec<Station>,
}

impl Site {
    /// (u, v) → 자리
    pub fn p(&self, u: f32, v: f32) -> V2 {
        let (i, t) = self.k(u);
        let (d, m) = (self.d(u), [lerp(self.m[i][0], self.m[i + 1][0], t), lerp(self.m[i][1], self.m[i + 1][1], t)]);
        add(m, mul(right(d), v))
    }
    fn k(&self, u: f32) -> (usize, f32) {
        let i = self.u.partition_point(|x| *x <= u).clamp(1, self.u.len() - 1) - 1;
        (i, (u - self.u[i]) / (self.u[i + 1] - self.u[i]).max(1e-4))
    }
    /// 축의 방향 (선로가 굽으면 점마다 조금씩 돈다)
    pub fn d(&self, u: f32) -> V2 {
        let (i, t) = self.k(u);
        let n = self.m.len();
        let e = |i: usize| norm(sub(self.m[(i + 1).min(n - 1)], self.m[i.max(1) - 1]));
        let (a, b) = (e(i), e(i + 1));
        norm([lerp(a[0], b[0], t.clamp(0.0, 1.0)), lerp(a[1], b[1], t.clamp(0.0, 1.0))])
    }
    pub fn rail(&self, u: f32) -> f32 {
        let (i, t) = self.k(u);
        lerp(self.ry[i], self.ry[i + 1], t.clamp(0.0, 1.0))
    }
    /// 자리 → (u, v)
    pub fn uv(&self, q: V2) -> V2 {
        let mut best = (f32::MAX, [0.0; 2]);
        for i in 0..self.m.len() - 1 {
            let (c, t) = closest(self.m[i], self.m[i + 1], q);
            let l = len(sub(q, c));
            if l < best.0 {
                let u = lerp(self.u[i], self.u[i + 1], t);
                best = (l, [u, dot(sub(q, c), right(self.d(u)))]);
            }
        }
        best.1
    }
    /// 승강장 둘레에 있는가
    fn close(&self, q: V2) -> bool {
        let r = self.h + EDGE + WIDE + 9.0;
        q[0] > self.min[0] - r && q[0] < self.max[0] + r && q[1] > self.min[1] - r && q[1] < self.max[1] + r
    }
    /// 승강장이 놓인 v의 범위들
    pub fn decks(&self) -> Vec<(f32, f32)> {
        let e = self.h - EDGE;
        if self.island { vec![(-e, e)] } else { vec![(self.h + EDGE, self.h + EDGE + WIDE), (-self.h - EDGE - WIDE, -self.h - EDGE)] }
    }
    pub fn floor(&self) -> f32 {
        self.y + PLAT
    }
    /// 계단칸 아래 끝의 디딤판이 놓인 u의 범위
    pub fn foot(&self, b: &[f32; 5]) -> (f32, f32) {
        let s = b[0].signum();
        if b[4] > 0.5 { let e = (self.lp * 0.5 - 1.0).min(b[0].abs() + 3.4); (b[0].min(s * e), b[0].max(s * e)) } else { (b[0].min(b[0] + s * 3.4), b[0].max(b[0] + s * 3.4)) }
    }
}
impl Ramp {
    pub fn b(&self) -> V2 {
        add(self.a, mul(self.d, self.run))
    }
    /// 이 자리의 높이 (비탈 밖이면 없다)
    pub fn y(&self, q: V2) -> Option<f32> {
        let r = sub(q, self.a);
        let (t, s) = (dot(r, self.d), dot(r, right(self.d)));
        (t >= -0.05 && t <= self.run + 0.05 && s.abs() <= self.hw).then(|| lerp(self.y0, self.y1, (t / self.run.max(0.01)).clamp(0.0, 1.0)))
    }
}

impl Metro {
    pub fn load(dir: &Path) -> Result<Metro, String> {
        let b = std::fs::read(dir.join("metro.json.z")).map_err(|e| e.to_string())?;
        let mut t = String::new();
        flate2::read::ZlibDecoder::new(&b[..]).read_to_string(&mut t).map_err(|e| e.to_string())?;
        let raw: Raw = serde_json::from_str(&t).map_err(|e| e.to_string())?;
        let links = crate::mall::load(dir)?.into_iter().flat_map(|m| m.links).collect::<Vec<_>>();
        let v2 = |a: &[f32]| -> Vec<V2> { a.chunks_exact(2).map(|c| [c[0], c[1]]).collect() };
        let stations: Vec<Station> = raw.stations.into_iter().map(|s| {
            let mut st = Station {
                name: s.name, en: s.en, kind: s.kind, at: s.at, y: s.y, h: s.h,
                rings: s.rings.iter().map(|r| Ring { p: v2(&r.p), open: r.open.iter().map(|o| *o > 0).collect() }).collect(),
                wells: s.wells.iter().map(|w| v2(w)).collect(),
                fence: s.fence.iter().map(|f| ([f[0], f[1]], [f[2], f[3]])).collect(),
                gates: s.gates.iter().map(|g| ([g[0], g[1]], [g[2], g[3]], g[4] as u32)).collect(),
                cols: s.cols.iter().map(|c| ([c[0], c[1]], c[2])).collect(),
                stairs: s.stairs.iter().map(|r| Ramp { a: r.a, d: r.d, run: r.run, hw: r.hw, y0: r.y0, y1: r.y1, fold: r.k > 0 }).collect(),
                flights: s.flights.into_iter().map(|f| Flight { no: f.0, r: Ramp { a: [f.1, f.2], d: [f.3, f.4], run: f.5, hw: 1.45, y0: f.6, y1: f.7, fold: false } }).collect(),
                sites: s.sites.into_iter().map(|q| Site { line: q.line, island: q.form == 1, h: q.h, lp: q.lp, y: q.y, uc: q.uc, pv: q.pv, bays: q.bays.iter().map(|b| [b[0], b[1], b[2], b[3], b.get(4).copied().unwrap_or(0.0)]).collect(), m: q.x.iter().zip(&q.z).map(|(x, z)| [*x, *z]).collect(), u: q.u, ry: q.ry, a_left: q.a_left, code: q.code.unwrap_or_default(), min: [0.0; 2], max: [0.0; 2] }).collect(),
                min: [f32::MAX; 2], max: [f32::MIN; 2], turns: vec![], walls: vec![], cells: Default::default(),
            };
            for q in &mut st.sites {
                // 승강장 끝에서 60 m 더 간 곳까지만 축으로 쓴다
                let e = q.lp * 0.5 + 60.0;
                let m: Vec<V2> = q.m.iter().zip(&q.u).filter(|(_, u)| u.abs() < e).map(|(m, _)| *m).collect();
                q.min = [m.iter().map(|p| p[0]).fold(f32::MAX, f32::min), m.iter().map(|p| p[1]).fold(f32::MAX, f32::min)];
                q.max = [m.iter().map(|p| p[0]).fold(f32::MIN, f32::max), m.iter().map(|p| p[1]).fold(f32::MIN, f32::max)];
            }
            for l in &links {
                if l.station == st.name {
                    st.part(l);
                }
            }
            st.fence_in();
            st
        }).collect();
        let lines: Vec<Line> = raw.lines.into_iter().enumerate().map(|(i, l)| {
            let berths: Vec<(&str, &Site)> = stations.iter().flat_map(|s| s.sites.iter().filter(|q| q.line == i).map(|q| (s.name.as_str(), q))).collect();
            // 배차 간격(초): 낮 시간의 어림값
            let gap = match l.id.as_str() { "2" => 170.0, "1" | "3" | "4" | "5" | "7" | "9" => 240.0, "1s" | "2a" | "2b" | "5m" => 420.0, "AR" | "GC" | "GX" => 540.0, "GJ" => 480.0, _ => 300.0 };
            let car = match l.id.as_str() { "UI" => 14.2, "SL" => 9.8, "GG" => 17.6, _ => 20.0 };
            Line { id: l.id, name: l.name, en: l.en, color: l.color, cars: l.cars, car, own: l.own, tracks: l.tracks.into_iter().enumerate().map(|(k, t)| Track::new(t, l.round, gap, i as f64 * 37.0 + k as f64 * gap * 0.41, &berths)).collect() }
        }).collect();
        Ok(Metro { lines, stations })
    }
    /// 이 출구 계단(자리와 내려가는 쪽)이 역 안으로 이어지는가
    pub fn linked(&self, p: V2, d: V2) -> bool {
        self.stations.iter().filter(|s| s.kind == 2 && s.near(p[0], p[1], 30.0)).flat_map(|s| &s.flights).any(|f| len(sub(f.r.a, add(p, mul(d, 7.2)))) < 0.6)
    }
    /// 시각 t에 다니는 열차들
    pub fn runs(&self, line: usize, track: usize, t: f64) -> impl Iterator<Item = Run> + '_ {
        let k = &self.lines[line].tracks[track];
        (0..k.count).filter_map(move |id| k.train(id, t).map(|(s, v, stop, still, door, left)| Run { line, track, id, s, v, stop, still, door, left }))
    }
    pub fn run(&self, line: usize, track: usize, id: u32, t: f64) -> Option<Run> {
        self.lines[line].tracks[track].train(id, t).map(|(s, v, stop, still, door, left)| Run { line, track, id, s, v, stop, still, door, left })
    }
    /// 열차의 i번째 칸(앞에서부터) 가운데가 놓인 선로 자리
    pub fn car_s(&self, r: &Run, i: u32) -> f64 {
        let l = &self.lines[r.line];
        r.s + ((l.cars as f64 - 1.0) * 0.5 - i as f64) * l.car as f64
    }
}

fn cell(p: V2) -> (i32, i32) {
    ((p[0] / 8.0).floor() as i32, (p[1] / 8.0).floor() as i32)
}

impl Station {
    /// 대합실 벽에서 가까운 건물로 가는 통로만큼을 튼다
    fn part(&mut self, l: &crate::mall::Link) {
        let Some(r) = self.rings.first_mut() else { return };
        let n = r.p.len();
        let near = |i: usize| len(sub(closest(r.p[i], r.p[(i + 1) % n], l.p).0, l.p));
        let i = (0..n).min_by(|a, b| near(*a).total_cmp(&near(*b))).unwrap();
        let (a, b) = (r.p[i], r.p[(i + 1) % n]);
        let d = norm(sub(b, a));
        let m = closest(a, b, l.p).0;
        // 비스듬히 만나면 그만큼 넓게 튼다
        let half = l.w * 0.5 / dot(right(d), l.d).abs().max(0.3);
        let was = r.open[i];
        r.p.splice(i + 1..i + 1, [sub(m, mul(d, half)), add(m, mul(d, half))]);
        r.open.splice(i..i + 1, [was, true, was]);
    }
    /// 몸을 막는 벽을 모은다
    fn fence_in(&mut self) {
        let mut w = vec![];
        for r in &self.rings {
            for i in 0..r.p.len() {
                if !r.open[i] {
                    w.push(Wall { a: r.p[i], b: r.p[(i + 1) % r.p.len()], ya: self.y, yb: self.y, h: self.h });
                }
            }
        }
        for (a, b) in &self.fence {
            w.push(Wall { a: *a, b: *b, ya: self.y, yb: self.y, h: 1.15 });
        }
        // 개찰구: 칸 사이마다 기계가 선다
        for (p, d, n) in &self.gates {
            for i in 0..=*n {
                let c = add(*p, mul(right(*d), (i as f32 - *n as f32 * 0.5) * 0.9));
                w.push(Wall { a: add(c, mul(*d, 0.75)), b: sub(c, mul(*d, 0.75)), ya: self.y, yb: self.y, h: 1.05 });
            }
        }
        for t in crate::fit::spots(self).iter().filter(|t| t.deep > 0.15) {
            let (a, b) = (sub(t.q, mul(t.d, t.half)), add(t.q, mul(t.d, t.half)));
            let o = mul(t.n, t.deep);
            for (a, b) in [(add(a, o), add(b, o)), (a, add(a, o)), (b, add(b, o))] {
                w.push(Wall { a, b, ya: self.y, yb: self.y, h: if t.kind == 4 { 0.45 } else { 1.8 } });
            }
        }
        for (c, r) in &self.cols {
            let q: Vec<V2> = (0..8).map(|i| { let (s, k) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos(); add(*c, [k * r, s * r]) }).collect();
            for i in 0..8 {
                w.push(Wall { a: q[i], b: q[(i + 1) % 8], ya: self.y, yb: self.y, h: self.h });
            }
        }
        for r in self.stairs.iter().chain(self.flights.iter().map(|f| &f.r)).filter(|r| r.run > 0.2) {
            for s in [-1.0, 1.0] {
                let o = mul(right(r.d), s * r.hw);
                w.push(Wall { a: add(r.a, o), b: add(r.b(), o), ya: r.y0, yb: r.y1, h: 2.4 });
            }
            // 계단 밑은 머리가 닿기 전에 막는다
            let t = 1.62 * r.run / (r.y1 - r.y0).max(0.1);
            if t < r.run - 0.5 {
                let (c, o) = (add(r.a, mul(r.d, t)), mul(right(r.d), r.hw));
                w.push(Wall { a: add(c, o), b: sub(c, o), ya: r.y0, yb: r.y0, h: 1.46 });
            }
        }
        for k in self.stairs.windows(2).filter(|k| k[0].fold && k[1].fold && (k[0].y1 - k[1].y0).abs() < 0.05 && len(sub(k[0].b(), k[1].a)) < k[0].hw * 2.0 + 1.5) {
            let (e, d) = (k[0].b(), k[0].d);
            let o = sub(k[1].a, e);
            let s = norm(o);
            let (p, q) = (sub(e, mul(s, k[0].hw)), add(k[1].a, mul(s, k[0].hw)));
            let c = [p, q, add(q, mul(d, 2.4)), add(p, mul(d, 2.4))];
            for (a, b) in [(c[1], c[2]), (c[2], c[3]), (c[3], c[0]), (add(e, mul(s, k[0].hw)), sub(k[1].a, mul(s, k[0].hw)))] {
                w.push(Wall { a, b, ya: k[0].y1, yb: k[0].y1, h: 2.4 });
            }
            self.turns.push((c, k[0].y1));
        }
        // 계단이 뚫린 자리의 난간: 오르내리는 쪽만 비운다
        if self.kind != 1 {
            for r in &self.stairs {
                let (top, d) = if (r.y1 - self.y).abs() < 0.1 { (r.b(), r.d) } else { continue };
                let l = r.run.min(5.0);
                let far = sub(top, mul(d, l));
                let o = mul(right(d), r.hw);
                w.push(Wall { a: add(far, o), b: sub(far, o), ya: self.y, yb: self.y, h: 1.1 });
                for o in [o, mul(o, -1.0)] {
                    w.push(Wall { a: add(top, o), b: add(far, o), ya: self.y, yb: self.y, h: 1.1 });
                }
            }
        }
        for s in &self.sites {
            let (y, e) = (s.floor(), s.lp * 0.5);
            for (v0, v1) in s.decks() {
                let line = |w: &mut Vec<Wall>, u0: f32, u1: f32, v: f32| {
                    let n = ((u1 - u0).abs() / 6.0).ceil().max(1.0) as i32;
                    for i in 0..n {
                        let (a, b) = (lerp(u0, u1, i as f32 / n as f32), lerp(u0, u1, (i + 1) as f32 / n as f32));
                        w.push(Wall { a: s.p(a, v), b: s.p(b, v), ya: y, yb: y, h: 2.8 });
                    }
                };
                if !s.island {
                    // 바깥벽: 계단칸 입구만 비운다
                    let sg = v0.signum();
                    let v = if sg > 0.0 { v1 } else { v0 };
                    let mut gaps: Vec<(f32, f32)> = s.bays.iter().filter(|b| b[2] * sg > 0.0).map(|b| s.foot(b)).collect();
                    gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut at = -e;
                    for (a, b) in &gaps {
                        line(&mut w, at, a.max(at), v);
                        at = b.max(at);
                    }
                    line(&mut w, at, e, v);
                    for b in s.bays.iter().filter(|b| b[2] * sg > 0.0) {
                        // 디딤판 칸의 바깥벽과 막힌 끝
                        let (a, c) = s.foot(b);
                        let out = b[2] + b[2].signum() * (b[3] + if b[4] > 0.5 { 2.0 * b[3] + 0.5 } else { 0.0 });
                        line(&mut w, a, c, out);
                        let end = if b[0] > 0.0 { c } else { a };
                        w.push(Wall { a: s.p(end, v), b: s.p(end, out), ya: y, yb: y, h: 2.8 });
                    }
                }
                for u in [-e, e] {
                    w.push(Wall { a: s.p(u, v0), b: s.p(u, v1), ya: y, yb: y, h: 2.8 });
                }
            }
        }
        for a in &w {
            for p in [a.a, a.b] {
                self.min = [self.min[0].min(p[0]), self.min[1].min(p[1])];
                self.max = [self.max[0].max(p[0]), self.max[1].max(p[1])];
            }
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
    /// 이 자리에서 발이 닿을 가장 높은 바닥 (y보다 0.55 m 넘게 높은 곳은 뺀다)
    pub fn ground(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        if !self.near(x, z, 2.0) {
            return None;
        }
        let q = [x, z];
        let mut best: Option<f32> = None;
        let mut put = |h: f32| if h <= y + 0.55 && best.is_none_or(|b| h > b) { best = Some(h) };
        for r in self.stairs.iter().chain(self.flights.iter().map(|f| &f.r)) {
            if let Some(h) = r.y(q) {
                put(h);
            }
        }
        for (c, h) in &self.turns {
            if inside(c, q) {
                put(*h);
            }
        }
        if self.y <= y + 0.55 {
            let hall = self.rings.first().is_some_and(|r| inside(&r.p, q)) && !self.rings[1..].iter().any(|r| inside(&r.p, q)) && !(self.kind != 1 && self.wells.iter().any(|w| inside(w, q)));
            if hall {
                put(self.y);
            }
        }
        for s in &self.sites {
            if s.floor() > y + 0.8 || !s.close(q) {
                continue;
            }
            let [u, v] = s.uv(q);
            if u.abs() > s.lp * 0.5 + 0.2 {
                continue;
            }
            let on = s.decks().iter().any(|(a, b)| v >= a - 0.12 && v <= b + 0.12);
            let foot = s.bays.iter().any(|b| { let (a, c) = s.foot(b); u >= a && u <= c && (v - b[2]) * b[2].signum() >= -b[3] - 0.3 && (v - b[2]) * b[2].signum() <= b[3] + if b[4] > 0.5 { 2.0 * b[3] + 0.5 } else { 0.0 } });
            // 계단이 지나가는 자리는 승강장 바닥이 뚫려 있다
            let f = s.rail(u) + PLAT;
            let cut = self.stairs.iter().any(|r| r.y(q).is_some_and(|h| h > f - 2.2 && h < f - 0.02));
            if (on || foot) && !cut {
                put(s.rail(u) + PLAT);
            } else if !(on || foot) && v.abs() < s.h + EDGE {
                put(s.rail(u) - 0.2);
            }
        }
        best
    }
    /// 벽에 박힌 몸을 밀어낸다
    pub fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<V2> {
        if !self.near(x, z, 2.0) {
            return None;
        }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    fn metro() -> Metro {
        Metro::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/world")).unwrap()
    }
    /// 계단을 따라 올라가며 막는 벽을 적는다 (ST=역)
    #[test]
    #[ignore]
    fn climb() {
        let m = metro();
        let want = std::env::var("ST").unwrap_or_default();
        for s in m.stations.iter().filter(|s| want.split(',').any(|w| w == s.name)) {
            for (i, r) in s.stairs.iter().enumerate() {
                let mut said = 0;
                for k in -10..=(r.run * 10.0) as i32 + 10 {
                    let t = k as f32 * 0.1;
                    let p = add(r.a, mul(r.d, t));
                    let y = lerp(r.y0, r.y1, (t / r.run).clamp(0.0, 1.0));
                    let g = s.ground(p[0], p[1], y + 0.2);
                    let hit = s.walls.iter().find(|w| { let (c, u) = closest(w.a, w.b, p); let b = lerp(w.ya, w.yb, u); len(sub(p, c)) < 0.2 && y + 1.75 > b + 0.05 && y < b + w.h });
                    if (hit.is_some() || g.is_none_or(|g| (g - y).abs() > 0.4)) && said < 4 {
                        said += 1;
                        println!("{} 계단{i} t {t:.1}/{:.1} y {y:.2} 땅 {g:?} 벽 {hit:?}", s.name, r.run);
                    }
                }
            }
        }
    }
    #[test]
    fn trains_keep_their_distance_and_stop_at_stations() {
        let m = metro();
        for (li, l) in m.lines.iter().enumerate() {
            for (ti, t) in l.tracks.iter().enumerate() {
                assert!(t.stops.len() > 1 && t.count > 0, "{} {}", l.id, ti);
                let mut was: Vec<Option<Run>> = vec![None; t.count as usize];
                for i in 0..2400 {
                    let at = 5000.0 + i as f64 * 0.25;
                    for r in m.runs(li, ti, at) {
                        assert!(r.s.is_finite() && r.v >= 0.0 && r.v < 22.0);
                        if r.still { assert!((r.s - t.stops[r.stop].s).abs() < 0.01) }
                        if let Some(o) = was[r.id as usize] {
                            let mut d = r.s - o.s;
                            if t.round && d < -t.total * 0.5 { d += t.total }
                            assert!((-0.02..5.6).contains(&d) || r.s < o.s - 1000.0, "{} {ti} {} 칸 {d} {o:?} {r:?}", l.id, r.id);
                            assert!(o.door < 0.01 || d.abs() < 0.01, "문을 열고 달렸다");
                        }
                        was[r.id as usize] = Some(r);
                    }
                    // 앞차와 뒤차가 겹치지 않는다
                    if i % 40 == 0 {
                        let mut s: Vec<f64> = m.runs(li, ti, at).map(|r| r.s).collect();
                        s.sort_by(f64::total_cmp);
                        let len = l.cars as f64 * l.car as f64;
                        assert!(s.windows(2).all(|w| w[1] - w[0] > len + 20.0), "{} {ti} 열차가 겹친다 {:?}", l.id, s.windows(2).map(|w| w[1] - w[0]).fold(f64::MAX, f64::min));
                    }
                }
            }
        }
    }
    /// 걸어서 다닐 수 있는가: 0.25 m 칸으로 번져 나가 승강장에서 모든 출구까지 닿는지 본다.
    fn walk(s: &Station, from: V2, y: f32, goals: &[(String, V2, f32)]) -> Vec<String> {
        use std::collections::{HashSet, VecDeque};
        const G: f32 = 0.3;
        let at = |i: i32, j: i32| add(from, [i as f32 * G, j as f32 * G]);
        let level = |y: f32| (y / 1.2).round() as i32;
        let mut seen = HashSet::from([(0, 0, level(y))]);
        let mut q = VecDeque::from([(0, 0, y)]);
        let mut left: Vec<_> = goals.to_vec();
        while let Some((i, j, y)) = q.pop_front() {
            let p = at(i, j);
            left.retain(|g| len(sub(g.1, p)) > 0.7 || (g.2 - y).abs() > 0.8);
            if left.is_empty() { break }
            for (a, b) in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
                let n = at(a, b);
                let Some(h) = s.ground(n[0], n[1], y + 0.2) else { continue };
                if h < y - 0.7 || seen.contains(&(a, b, level(h))) || s.push_out(n[0], n[1], h, 1.75, 0.20).is_some() { continue }
                seen.insert((a, b, level(h)));
                q.push_back((a, b, h));
            }
        }
        if let Ok(f) = std::env::var("DUMP") {
            let t: String = seen.iter().map(|k| format!("{:.1} {:.1} {:.1}\n", at(k.0, k.1)[0], at(k.0, k.1)[1], k.2 as f32 * 1.2)).collect();
            std::fs::write(format!("{f}/{}.txt", s.name), t).unwrap();
        }
        left.into_iter().map(|g| g.0).collect()
    }
    #[test]
    fn every_exit_reaches_every_platform() {
        let m = metro();
        let (mut bad, mut all) = (vec![], 0);
        let pick = std::env::var("ST").ok();
        let jobs: Vec<&Station> = m.stations.iter().filter(|s| pick.as_ref().is_none_or(|p| p.split(',').any(|n| n == s.name))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(vec![]);
        std::thread::scope(|c| for _ in 0..4 {
            c.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(s) = jobs.get(i) else { break };
                let mut goals: Vec<(String, V2, f32)> = s.flights.iter().map(|f| (format!("{}번 출구", f.no), add(f.r.a, mul(f.r.d, 0.4)), f.r.y0)).collect();
                for q in &s.sites {
                    for (k, (a, b)) in q.decks().iter().enumerate() {
                        goals.push((format!("{} 승강장{k}", q.line), q.p(0.0, (a + b) * 0.5 + if q.island { 2.4 } else { 0.0 }), q.rail(0.0) + PLAT));
                    }
                }
                let n = goals.len();
                let (_, p, y) = goals[n - 1].clone();
                let l = walk(s, p, y, &goals);
                out.lock().unwrap().push((s.name.clone(), n, l));
            });
        });
        for (n, k, l) in out.into_inner().unwrap() {
            all += k;
            if !l.is_empty() { bad.push(format!("{n}: {}", l.join(", "))) }
        }
        bad.sort();
        println!("역 {} 자리 {all} 막힌 역 {}\n{}", jobs.len(), bad.len(), bad.join("\n"));
        assert!(bad.len() <= 12, "막힌 역 {}", bad.len());
    }
}
