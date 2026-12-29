//! 실제 자리에 세우는 거리 시설: 지하철 출입구, 버스 정류장, 신호등과 표지판, 보도 위의 자잘한 것들.
//! 모형은 tools/15_street.py가 만든다: +x = 길 진행 방향, +z = 그 오른쪽(보도 안쪽).
use crate::{data::*, props::*, roads::*, signs, util::*};

/// 지도에 적힌 자리 (월드 좌표).
#[derive(Clone, Debug)]
pub struct Place {
    pub exit: bool,
    pub at: V2,
    pub name: String,
    /// 출구 번호. 정류장이면 가운데 차로일 때 "c"
    pub no: String,
    pub lines: String,
    /// 출구만: 영어·한자·가나 이름, 역 번호들, 지도에 지붕이 없을 때와 있을 때의 모양 (tools/exits.py)
    pub more: Vec<String>,
}
impl Exit {
    /// 모양과 타일 색 (tools/exits.py). 실제 사진을 본 출구는 사진대로, 아니면 같은 역이나 노선의 흔한 모양.
    pub fn look(&self) -> (char, char) {
        let mut s = self.place.more(if self.roof { 5 } else { 4 }).chars();
        (s.next().unwrap_or('O'), s.next().unwrap_or('w'))
    }
}
impl Place {
    fn more(&self, i: usize) -> &str {
        self.more.get(i).map_or("", |s| s)
    }
}
#[derive(Clone, Debug)]
pub struct Exit {
    pub p: V2,
    pub d: V2,
    pub roof: bool,
    /// 계단이 들어갈 자리가 있어 땅을 뚫었는지. 아니면 번호 기둥만 선다
    pub hole: bool,
    pub place: Place,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Pole,
    Small,
    Large,
    Median,
}
#[derive(Clone, Debug)]
pub struct Stop {
    pub p: V2,
    pub d: V2,
    pub form: Form,
    pub name: String,
    /// 도로 자료에 섬이 없는 중앙정류장: 버스차로 옆 차로에 올린 승강장 (도로 번호, 시작과 끝 거리, 반폭)
    pub slab: Option<(usize, f32, f32, f32)>,
}
/// 승강장이 찻길보다 높은 만큼.
pub const SLAB: f32 = 0.16;
/// 계단 구멍의 반길이와 반폭.
pub const HOLE: V2 = [3.2, 1.45];

/// 길의 한 지점: 중심선 위의 점, 방향, 도로 번호.
fn near_edge(t: &TileData, p: V2, max: f32, pick: impl Fn(&Edge) -> bool) -> Option<(V2, V2, usize)> {
    let mut best: Option<(f32, V2, V2, usize)> = None;
    for (i, e) in t.edges.iter().enumerate().filter(|(_, e)| pick(e)) {
        for s in e.pts.windows(2) {
            let (a, b) = ([s[0][0], s[0][2]], [s[1][0], s[1][2]]);
            let (c, _) = closest(a, b, p);
            let k = len(sub(p, c));
            if k < best.map_or(max, |b| b.0) && len(sub(b, a)) > 0.05 {
                best = Some((k, c, norm(sub(b, a)), i));
            }
        }
    }
    best.map(|(_, c, d, i)| (c, d, i))
}
fn cover(t: &TileData, p: V2) -> u8 {
    if p[0] > 0.0 && p[1] > 0.0 && p[0] < TILE && p[1] < TILE { t.cover_at(p[0], p[1]) } else { 255 }
}
fn walled(t: &TileData, p: V2) -> bool {
    t.buildings.iter().any(|b| b.lift < 2.5 && b.kind != 12 && inside(&b.pts, p))
}
fn open(t: &TileData, p: V2) -> bool {
    cover(t, p) & 32 == 0 && cover(t, p) != 255 && !walled(t, p)
}
/// 모형 좌표 (x, z)를 타일 좌표로.
pub fn local(p: V2, d: V2, x: f32, z: f32) -> V2 {
    add(p, add(mul(d, x), mul(right(d), z)))
}
fn clear_box(t: &TileData, p: V2, d: V2, x: [f32; 2], z: [f32; 2]) -> bool {
    (0..5).all(|i| (0..3).all(|j| open(t, local(p, d, lerp(x[0], x[1], i as f32 / 4.0), lerp(z[0], z[1], j as f32 / 2.0)))))
}
fn hash(s: &str) -> u32 {
    s.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619)) >> 7
}

/// 출입구와 정류장의 자리를 정한다. 출입구 지붕이 건물로 적힌 곳은 그 자리와 방향을 그대로 쓴다.
pub fn locate(w: &World, t: &mut TileData) {
    let Some(list) = w.places.get(&(t.tx, t.tz)) else {
        t.points.retain(|p| p.t != 1);
        return;
    };
    let o = t.origin();
    for q in list.iter().filter(|q| q.exit) {
        let p = sub(q.at, o);
        let house = t.buildings.iter().position(|b| {
            b.height < 9.0 && !b.hero && area(&b.pts).abs() < 170.0 && (inside(&b.pts, p) || (0..b.pts.len()).any(|i| len(sub(closest(b.pts[i], b.pts[(i + 1) % b.pts.len()], p).0, p)) < 3.0)) && {
                let (_, _, hx, hz) = obb(&b.pts);
                hz < 3.6 && hx > 2.0
            }
        });
        let mut put = None;
        if let Some(i) = house {
            let house_pts = t.buildings.remove(i).pts;
            let (c, d, _, _) = obb(&house_pts);
            // 지도의 점은 계단 어귀에 찍혀 있다
            let d = if dot(sub(p, c), d) > 0.3 { mul(d, -1.0) } else { d };
            // 긴 지붕은 계단 뒤 통로까지 덮는다: 계단 어귀를 지붕 앞쪽에 맞춘다
            let reach = obb(&house_pts).2;
            put = Some((sub(c, mul(d, (reach - 4.55).clamp(0.0, 2.6))), d, true));
        } else if let Some((_, d, _)) = near_edge(t, p, 48.0, |e| (1..=6).contains(&e.k) && !e.tunnel()) {
            'find: for off in [0.0f32, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.5, -4.5] {
                for d in [d, mul(d, -1.0)] {
                    for x in [3.4f32, 1.2, 0.0] {
                        let c = local(p, d, x, off);
                        if clear_box(t, c, d, [-4.4, 3.9], [-2.2, 2.2]) && [c, local(c, d, -3.6, 0.0)].iter().all(|k| k[0] > 6.0 && k[1] > 6.0 && k[0] < TILE - 6.0 && k[1] < TILE - 6.0) {
                            put = Some((c, d, false));
                            break 'find;
                        }
                    }
                }
            }
        }
        // 지하상가나 백화점 통로 바로 위라면 계단통이 천장을 뚫고 내려온다: 이어지지 않은 출구는 표지만 세운다
        put = put.filter(|(p, d, _)| {
            let g = add(o, *p);
            w.metro.linked(g, *d) || !w.malls.iter().any(|m| m.near(g[0], g[1], 9.0) && [-4.0f32, -2.0, 0.0, 2.0, 4.0].iter().any(|x| [-1.6f32, 1.6].iter().any(|z| {
                let q = local(g, *d, *x, *z);
                let y = w.height(q[0], q[1]);
                m.holds(q[0], q[1], y - 1.8) || m.holds(q[0], q[1], y - 4.0)
            })))
        });
        match put {
            Some((p, d, roof)) if !t.exits.iter().any(|e: &Exit| e.hole && len(sub(e.p, p)) < 7.5) => t.exits.push(Exit { p, d, roof, hole: true, place: q.clone() }),
            _ if open(t, p) => t.exits.push(Exit { p, d: [1.0, 0.0], roof: false, hole: false, place: q.clone() }),
            _ => {}
        }
    }
    for q in list.iter().filter(|q| !q.exit) {
        let p = sub(q.at, o);
        if let Some(s) = place_stop(t, p, q) {
            t.stops.push(s);
        }
    }
    t.points.retain(|p| p.t != 1);
    for s in &t.stops {
        let c = local(s.p, s.d, 0.0, 0.35);
        t.points.push(Point { t: 1, x: c[0], z: c[1], ang: s.d[1].atan2(s.d[0]), par: 0 });
    }
}
fn place_stop(t: &TileData, p: V2, q: &Place) -> Option<Stop> {
    let (c, d, i) = near_edge(t, p, 30.0, |e| (1..=6).contains(&e.k) && !e.tunnel() && !e.bridge())?;
    let e = &t.edges[i];
    let stop = |p: V2, d: V2, form: Form| Some(Stop { p, d, form, name: q.name.clone(), slab: None });
    if q.no == "c" {
        // 가운데 섬 보도를 찾는다: 양옆이 찻길이고 폭이 6 m를 넘지 않는 띠
        let n = right(d);
        for along in [0.0f32, 8.0, -8.0, 16.0, -16.0, 24.0, -24.0] {
            let b = add(p, mul(d, along));
            let road: Vec<bool> = (-32..=32).map(|k| cover(t, add(b, mul(n, k as f32 * 0.5))) & 160 == 32).collect();
            let mut best: Option<(f32, f32)> = None;
            let mut k = 1;
            while k < 64 {
                if !road[k] && road[k - 1] {
                    let s = k;
                    while k < 64 && !road[k] {
                        k += 1;
                    }
                    let mid = ((s + k - 1) as f32 * 0.5 - 32.0) * 0.5;
                    if road[k] && (k - s) as f32 * 0.5 < 6.0 && best.is_none_or(|b| mid.abs() < b.0.abs()) {
                        best = Some((mid, 0.0));
                    }
                }
                k += 1;
            }
            if let Some((mid, _)) = best {
                let m = add(b, mul(n, mid));
                if (-3..=3).all(|k| cover(t, add(m, mul(d, k as f32 * 3.4))) & 32 == 0 && cover(t, add(m, mul(d, k as f32 * 3.4))) != 255) {
                    let d = if dot(sub(p, m), n) > 0.0 { mul(d, -1.0) } else { d };
                    let o = local(m, d, 0.0, -0.55);
                    return if t.stops.iter().any(|s| s.form == Form::Median && len(sub(s.p, o)) < 22.0) { None } else { stop(o, d, Form::Median) };
                }
            }
        }
        return slab(t, p, q);
    }
    let mut d = d;
    if dot(sub(p, c), right(d)) < 0.0 && !e.oneway() {
        d = mul(d, -1.0);
    }
    let n = right(d);
    let half = e.width * 0.5;
    let mut kerb = half;
    while cover(t, add(c, mul(n, kerb + 0.7))) & 32 != 0 {
        kerb += 0.5;
        if kerb > half + 14.0 {
            return None;
        }
    }
    for s in [0.0f32, -9.0, 9.0, -18.0] {
        let o = add(add(c, mul(d, s)), mul(n, kerb + 0.75));
        if !open(t, o) || t.stops.iter().any(|q| len(sub(q.p, o)) < 8.5) || t.exits.iter().any(|x| len(sub(x.p, o)) < if x.hole { 7.5 } else { 2.0 }) {
            continue;
        }
        let roomy = e.k <= 4 || e.k == 5 && hash(&q.name) % 10 < 7;
        for (form, h) in [(Form::Large, 3.3), (Form::Small, 2.4)] {
            if roomy && clear_box(t, o, d, [-h, h], [0.0, 1.5]) {
                return stop(o, d, form);
            }
        }
        return stop(o, d, Form::Pole);
    }
    None
}

/// 버스차로 바로 옆 차로에 승강장 섬을 올린다. 차들은 그 옆 차로로 비켜 간다 (NetEdge::isle).
fn slab(t: &TileData, p: V2, q: &Place) -> Option<Stop> {
    let (c, _, i) = near_edge(t, p, 24.0, |e| (1..=4).contains(&e.k) && e.oneway() && e.lane_count() >= 4 && !e.tunnel() && !e.bridge())?;
    let e = &t.edges[i];
    let line: Vec<V2> = e.pts.iter().map(|v| [v[0], v[2]]).collect();
    let (mut s, mut total, mut best) = (0.0, 0.0, f32::MAX);
    for k in line.windows(2) {
        let (f, a) = closest(k[0], k[1], c);
        let l = len(sub(k[1], k[0]));
        if len(sub(f, c)) < best {
            (best, s) = (len(sub(f, c)), total + l * a);
        }
        total += l;
    }
    let (a, b) = (e.trim[0].max(6.0) + 8.0, total - e.trim[1].max(6.0) - 8.0);
    let h = ((b - a) * 0.5).min(19.0);
    if h < 9.5 {
        return None;
    }
    let s = s.clamp(a + h, b - h);
    let at = |s: f32| {
        let mut left = s;
        for k in line.windows(2) {
            let l = len(sub(k[1], k[0])).max(1e-3);
            if left <= l {
                let d = norm(sub(k[1], k[0]));
                return (add(k[0], mul(d, left)), d);
            }
            left -= l;
        }
        (line[line.len() - 1], norm(sub(line[line.len() - 1], line[line.len() - 2])))
    };
    let (m, d) = at(s);
    if [s - h - 6.0, s - h * 0.5, s + h * 0.5, s + h + 6.0].iter().any(|k| dot(at(*k).1, d) < 0.996) {
        return None;
    }
    // 폭이 바뀌는 자리에는 섬을 두지 않는다
    if [s - h - 6.0, s - h, s + h, s + h + 6.0].iter().any(|k| (e.half_at(*k) - e.half_at(s)).abs() > 0.5) {
        return None;
    }
    let half = e.half_at(s);
    let w = 2.0 * half / e.lane_count() as f32;
    let x = -half + w * 1.5;
    let o = local(m, d, 0.0, x);
    let edge = |k: f32| { let v = local(o, d, k, 0.0); v[0] > 4.0 && v[1] > 4.0 && v[0] < TILE - 4.0 && v[1] < TILE - 4.0 };
    if !edge(-h) || !edge(h) || t.stops.iter().any(|v| v.slab.is_some_and(|v| v.0 == i) || v.form == Form::Median && len(sub(v.p, o)) < 24.0) {
        return None;
    }
    Some(Stop { p: local(o, d, 0.0, -0.50), d, form: Form::Median, name: q.name.clone(), slab: Some((i, s - h, s + h, (w * 0.5 + 0.11).min(1.85))) })
}
/// 승강장 섬의 둥근 두 끝이 차지하는 길이
const NOSE: f32 = 1.5;
/// 섬 끝의 둥근 외곽: (끝에서 안쪽으로 들어온 거리, 가운데에서 옆으로 잰 몫)
fn nose() -> impl Iterator<Item = V2> { (0..=10).map(|i| { let (s, c) = (i as f32 / 10.0 * std::f32::consts::PI).sin_cos(); [NOSE * (1.0 - s), -c] }) }
/// 승강장 위에 올라설 수 있게 하고 난간은 막는다: (바닥 모양, 아래, 위).
pub fn slab_blocks(w: &World, t: &TileData) -> Vec<(Vec<V2>, f32, f32)> {
    let mut out = vec![];
    for s in &t.stops {
        let Some((i, a, b, hw)) = s.slab else { continue };
        let e = &t.edges[i];
        let rb = ribbon(w, t.origin(), e, 4.0);
        let half = e.half_at((a + b) * 0.5);
        let x = -half + half * 2.0 / e.lane_count() as f32 * 1.5;
        let n = ((b - a) / 4.0).ceil().max(1.0) as i32;
        for k in 0..n {
            let u = [a + (b - a) * k as f32 / n as f32, a + (b - a) * (k + 1) as f32 / n as f32];
            let at = |k: f32, x: f32| {
                let i = rb.partition_point(|r| r.s < k).clamp(1, rb.len() - 1);
                let (p, q) = (&rb[i - 1], &rb[i]);
                let t = ((k - p.s) / (q.s - p.s).max(1e-3)).clamp(0.0, 1.0);
                (local(add(mul(p.p, 1.0 - t), mul(q.p, t)), s.d, 0.0, x), lerp(p.y, q.y, t))
            };
            let y = (at(u[0], x).1 + at(u[1], x).1) * 0.5;
            for (x0, x1, h) in [(x - hw, x + hw, SLAB), (x + hw - 0.18, x + hw - 0.06, SLAB + 1.0)] {
                let v = [u[0].max(a + NOSE), u[1].min(b - NOSE)];
                out.push((vec![at(v[0], x0).0, at(v[1], x0).0, at(v[1], x1).0, at(v[0], x1).0], y - 0.5, y + h));
            }
            if k == 0 { out.push((nose().map(|q| at(a + q[0], x + hw * q[1]).0).collect(), y - 0.5, y + SLAB)) }
            if k == n - 1 { out.push((nose().map(|q| at(b - q[0], x - hw * q[1]).0).collect(), y - 0.5, y + SLAB)) }
        }
    }
    out
}
/// 승강장 섬: 화강석 턱과 바닥, 버스 쪽 점자블록, 찻길 쪽 난간.
fn island(c: &Ctx, m: &mut PropMesh, s: &Stop, (i, a, b, hw): (usize, f32, f32, f32)) {
    let e = &c.t.edges[i];
    let rb = ribbon(c.w, c.o, e, 4.0);
    let half = e.half_at((a + b) * 0.5);
    let x = -half + half * 2.0 / e.lane_count() as f32 * 1.5;
    let row = |k: f32, x: f32, up: f32| {
        let i = rb.partition_point(|r| r.s < k).clamp(1, rb.len() - 1);
        let (p, q) = (&rb[i - 1], &rb[i]);
        let t = ((k - p.s) / (q.s - p.s).max(1e-3)).clamp(0.0, 1.0);
        let v = local(add(mul(p.p, 1.0 - t), mul(q.p, t)), s.d, 0.0, x);
        // 노면은 가로로도 기운다: 가운데 높이로 놓으면 칠과 승강장이 길 위에 뜬다
        [v[0], lerp(p.at(c.w, c.o, x)[1], q.at(c.w, c.o, x)[1], t) + up, v[1]]
    };
    let n = ((b - a) / 4.0).ceil().max(1.0) as i32;
    let r = right(s.d);
    let (stone, tact) = ([0.40, 0.392, 0.375, 0.0], [0.52, 0.33, 0.055, 0.0]);
    let quad = |m: &mut PropMesh, p: [V3; 4], n: V3, class: f32, c: [f32; 4]| m.solid.quad_n(p, [n; 4], [[class, 0.0]; 4], c);
    for k in 0..n {
        let (u, v) = ((a + (b - a) * k as f32 / n as f32).max(a + NOSE), (a + (b - a) * (k + 1) as f32 / n as f32).min(b - NOSE));
        let strip = |x0: f32, x1: f32, up: f32| [row(u, x0, up), row(u, x1, up), row(v, x1, up), row(v, x0, up)];
        quad(m, strip(x - hw, x + hw, SLAB), [0.0, 1.0, 0.0], 2.0, stone);
        quad(m, strip(x - hw + 0.35, x - hw + 0.65, SLAB + 0.006), [0.0, 1.0, 0.0], 8.0, tact);
        for (q, o) in [(x - hw, -1.0f32), (x + hw, 1.0)] {
            let f = [row(u, q, -0.1), row(v, q, -0.1), row(v, q, SLAB), row(u, q, SLAB)];
            quad(m, if o > 0.0 { [f[1], f[0], f[3], f[2]] } else { f }, [r[0] * o, 0.0, r[1] * o], 1.0, stone);
        }
    }
    for (k, o) in [(a, -1.0f32), (b, 1.0)] {
        // 둥근 끝
        let q: Vec<V2> = nose().collect();
        for w in q.windows(2) {
            let (g, h) = (|up: f32| row(k - o * w[0][0], x + hw * w[0][1], up), |up: f32| row(k - o * w[1][0], x + hw * w[1][1], up));
            let c = |v: V2| row(k - o * NOSE, x + hw * v[1], SLAB);
            let top = [g(SLAB), h(SLAB), c(w[1]), c(w[0])];
            quad(m, if o < 0.0 { top } else { [top[1], top[0], top[3], top[2]] }, [0.0, 1.0, 0.0], 2.0, stone);
            let mid = [NOSE - (w[0][0] + w[1][0]) * 0.5, (w[0][1] + w[1][1]) * 0.5 * hw];
            let d = norm(add(mul(s.d, o * mid[0]), mul(r, mid[1])));
            let f = [g(-0.1), h(-0.1), h(SLAB), g(SLAB)];
            quad(m, if o > 0.0 { [f[1], f[0], f[3], f[2]] } else { f }, [d[0], 0.0, d[1]], 1.0, stone);
        }
        for z in [x - hw * 0.62, x, x + hw * 0.62] {
            m.put("post", row(k - o * if z == x { 0.35 } else { 0.75 }, z, SLAB), s.d);
        }
        // 다가오는 차가 미리 비켜 가도록 앞뒤 차로에 칠한 안전지대: 뾰족하게 좁아지는 테두리와 빗금
        let (long, y) = (17.0f32, 0.026);
        let paint = [0.62, 0.60, 0.55, 0.0];
        let wide = |t: f32| hw * (1.0 - t / long).max(0.0);
        let mut line = |p: [V2; 4]| {
            let v = p.map(|q| row(k + o * q[0], x + q[1], y));
            let up = cross(sub([v[1][0], v[1][2]], [v[0][0], v[0][2]]), sub([v[2][0], v[2][2]], [v[0][0], v[0][2]])) < 0.0;
            quad(m, if up { v } else { [v[1], v[0], v[3], v[2]] }, [0.0, 1.0, 0.0], 1.0, paint);
        };
        for e in [-1.0f32, 1.0] {
            for i in 0..4 {
                let (t, u) = (0.4 + (long - 0.4) * i as f32 / 4.0, 0.4 + (long - 0.4) * (i + 1) as f32 / 4.0);
                line([[t, e * wide(t)], [u, e * wide(u)], [u, e * (wide(u) - 0.16)], [t, e * (wide(t) - 0.16)]]);
            }
            let mut t = 1.6;
            while t < long * 0.78 {
                let w = wide(t + 1.3) - 0.1;
                line([[t, 0.0], [t + w * 0.9, e * w], [t + w * 0.9 + 0.55, e * w], [t + 0.55, 0.0]]);
                t += 2.1;
            }
        }
    }
    let mut k = a + 2.6;
    while k < b - 2.4 {
        m.put("fence", row(k, x + hw - 0.12, SLAB), s.d);
        k += 2.0;
    }
}
/// 보는 사람을 향한 면. out은 면이 바라보는 쪽.
fn face(p: V2, y: f32, out: V2) -> signs::Face {
    signs::Face { at: [p[0], y, p[1]], right: [out[1], -out[0]], out }
}
fn ink(bg: [u8; 3], ink: u8) -> signs::Ink {
    signs::Ink { bg, ink, font: 0, glow: signs::DARK, seed: 0.5 }
}
const WHITE: u8 = 0;
const BLACK: u8 = 1;
const YELLOW: u8 = 5;
const ORANGE: u8 = 6;
fn line_color(c: char) -> [u8; 3] {
    match c {
        '1' => [0, 82, 164],
        '2' => [0, 168, 77],
        '3' => [239, 124, 28],
        '4' => [0, 165, 222],
        '5' => [153, 108, 172],
        '6' => [205, 124, 47],
        '7' => [116, 127, 0],
        '8' => [230, 24, 108],
        _ => [189, 176, 146],
    }
}

/// 노선 색 동그라미: 위에 역 번호, 아래에 호선.
fn badge(m: &mut PropMesh, g: &Glyphs, f: &signs::Face, r: f32, code: &str) {
    let l = if code.starts_with('P') { '5' } else { code.chars().next().unwrap_or('1') };
    signs::disc(&mut m.signs, f, r, 0.006, &signs::Ink { glow: signs::PANEL, ..ink(line_color(l), WHITE) });
    let k = signs::Ink { glow: signs::PANEL, ..ink([0; 3], WHITE) };
    if code.len() > 1 {
        signs::words(&mut m.letters, g, &f.shift(0.0, r * 0.34, 0.010), r * 0.50, code, k);
        signs::words(&mut m.letters, g, &f.shift(0.0, -r * 0.30, 0.010), r * 0.62, &format!("{l}호선"), k);
    } else {
        signs::words(&mut m.letters, g, &f.shift(0.0, 0.0, 0.010), r * 0.70, &format!("{l}호선"), k);
    }
}
fn codes(q: &Place) -> Vec<String> {
    let v: Vec<String> = q.more(3).split(' ').filter(|s| !s.is_empty()).map(|s| s.into()).collect();
    if v.is_empty() { q.lines.chars().map(|c| c.to_string()).collect() } else { v }
}
/// 출입구 위의 띠: 노선 동그라미, 역 이름, 영어·한자·가나, 노란 출구 번호.
fn exit_band(m: &mut PropMesh, g: &Glyphs, f: &signs::Face, hw: f32, h: f32, q: &Place) {
    let k = |c: u8| signs::Ink { glow: signs::PANEL, ..ink([0; 3], c) };
    let r = h * 0.40;
    let mut u = -hw + r * 1.5;
    let list = codes(q);
    for c in list.iter().take(3) {
        badge(m, g, &f.shift(u, 0.0, 0.0), r, c);
        u += r * 2.2;
    }
    // 오른쪽 끝의 번호
    let no = h * 0.50;
    let nw = g.width(&q.no, 0) * no;
    let right_ = hw - h * 0.35 - nw * 0.5;
    signs::words(&mut m.letters, g, &f.shift(right_, h * 0.13, 0.008), no, &q.no, k(YELLOW));
    signs::words(&mut m.letters, g, &f.shift(right_, -h * 0.27, 0.008), h * 0.17, "출입구", k(YELLOW));
    // 이름은 남은 자리 가운데에
    let (a, b) = (u - r * 0.6, right_ - nw * 0.5 - h * 0.3);
    let small = [q.more(0).to_string(), format!("{} {}", q.more(1), q.more(2)).trim().to_string()];
    let sw = small.iter().map(|s| g.width(s, 0) * h * 0.20).fold(0.0, f32::max);
    let gap = if sw > 0.0 { h * 0.25 } else { 0.0 };
    let nu = g.width(&q.name, 0);
    let em = (h * 0.56).min((b - a - gap - sw).max(0.2) / nu.max(0.5));
    let w = nu * em;
    let at = ((a + b) * 0.5 - (w + gap + sw) * 0.5).max(a);
    signs::words(&mut m.letters, g, &f.shift(at + w * 0.5, 0.0, 0.008), em, &q.name, k(WHITE));
    for (i, s) in small.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
        signs::words(&mut m.letters, g, &f.shift(at + w + gap + g.width(s, 0) * h * 0.10, h * (0.13 - 0.29 * i as f32), 0.008), h * 0.20, s, k(WHITE));
    }
}
/// 출입구 모형(tools/entrances.py)의 띠와 번호판에 글자를 붙인다.
fn exit_text(m: &mut PropMesh, g: &Glyphs, e: &Exit, kind: char, y: f32) {
    let q = &e.place;
    let (back, n) = (mul(e.d, -1.0), right(e.d));
    let f = |x: f32, z: f32, h: f32, out: V2| face(local(e.p, e.d, x, z), y + h, out);
    let lit = |c: u8| signs::Ink { glow: signs::PANEL, ..ink([0; 3], c) };
    let post = match kind {
        'G' => {
            exit_band(m, g, &f(-4.575, 0.0, 3.29, back), 1.80, 0.31, q);
            for s in [-1.0f32, 1.0] {
                exit_band(m, g, &f(-1.9, s * 1.992, 3.29, mul(n, s)), 2.2, 0.31, q);
            }
            for (x, out) in [(-3.95f32, back), (-3.85, e.d)] {
                signs::words(&mut m.letters, g, &f(x, 0.0, 2.76, out), 0.30f32.min(0.36 / g.width(&q.no, 0).max(0.3)), &q.no, lit(WHITE));
            }
            [-3.805, 1.725]
        }
        'C' => {
            exit_band(m, g, &f(-4.572, 0.0, 3.12, back), 1.42, 0.30, q);
            for s in [-1.0f32, 1.0] {
                exit_band(m, g, &f(-2.6, s * 2.122, 3.12, mul(n, s)), 1.32, 0.30, q);
            }
            [-3.507, 1.66]
        }
        'V' => {
            signs::words(&mut m.letters, g, &f(-3.625, 0.0, 3.29, back), 0.20, &format!("{} 출입구", q.no), lit(ORANGE));
            signs::words(&mut m.letters, g, &f(-3.625, 0.0, 3.155, back), 0.065, "Entrance", lit(ORANGE));
            [-3.527, 1.62]
        }
        'F' => {
            exit_band(m, g, &f(-2.66, 0.0, 2.75, back), 1.22, 0.30, q);
            [-3.617, 2.02]
        }
        _ => {
            let k = ink([0; 3], BLACK);
            for (i, ch) in "지하철입구".chars().enumerate() {
                signs::words(&mut m.letters, g, &f(-3.594, -1.64, 1.02 - i as f32 * 0.135, back), 0.12, &ch.to_string(), signs::Ink { font: 1, ..k });
            }
            [-3.617, 1.64]
        }
    };
    // 휠체어 그림과 편의시설 안내
    let p = f(post[0], post[1], 1.08, back);
    let k = ink([222, 226, 230], WHITE);
    signs::strip(&mut m.signs, &p.shift(-0.012, 0.070, 0.0), [0.010, 0.030], 0.002, &k);
    signs::strip(&mut m.signs, &p.shift(0.020, 0.030, 0.0), [0.034, 0.008], 0.002, &k);
    signs::strip(&mut m.signs, &p.shift(0.050, 0.000, 0.0), [0.008, 0.032], 0.002, &k);
    signs::disc(&mut m.signs, &p.shift(-0.012, 0.118, 0.0), 0.017, 0.003, &k);
    signs::disc(&mut m.signs, &p.shift(-0.004, -0.005, 0.0), 0.048, 0.002, &k);
    signs::disc(&mut m.signs, &p.shift(-0.004, -0.005, 0.0), 0.036, 0.003, &ink([112, 118, 124], WHITE));
    signs::words(&mut m.letters, g, &p.shift(0.0, -0.115, 0.004), 0.062, "편의시설", ink([0; 3], WHITE));
    signs::words(&mut m.letters, g, &p.shift(0.0, -0.185, 0.004), 0.062, "이용안내", ink([0; 3], WHITE));
    // 계단 끝에 걸린 띠
    if e.hole {
        exit_band(m, g, &f(HOLE[0] - 0.066, 0.0, -3.135 + 2.92, back), 1.2, 0.30, q);
    }
}
/// 역 이름 기둥: 청록 판이나 짙은 사각 기둥. 번호, 이름, 노선 동그라미.
fn exit_pole(m: &mut PropMesh, g: &Glyphs, q: &Place, at: V2, y: f32, d: V2, kind: char) {
    // 유리 상자 출입구가 있는 역(신촌, 동대문, 아현)은 사진에서 모두 짙은 사각 기둥이다
    let mast = if kind == 'G' { q.name != "종각" } else { q.lines.contains(['5', '7', '9']) && hash(&q.name) % 2 == 0 };
    m.put(if mast { "exit_mast" } else { "exit_sign" }, [at[0], y, at[1]], d);
    let n = right(d);
    let sides: &[(V2, f32)] = if mast { &[(d, 0.186), (mul(d, -1.0), 0.186), (n, 0.186), (mul(n, -1.0), 0.186)] } else { &[(d, 0.099), (mul(d, -1.0), 0.099)] };
    let lit = |c: u8| signs::Ink { glow: signs::PANEL, ..ink([0; 3], c) };
    let (top, no, name, end, half) = if mast { (3.37, 3.14, 2.78, 1.62, 0.15) } else { (3.90, 3.56, 3.34, 2.50, 0.20) };
    for (out, o) in sides {
        let f = |h: f32, u: f32| face(add(at, mul(*out, *o)), y + h, *out).shift(u, 0.0, 0.0);
        signs::words(&mut m.letters, g, &f(top, 0.0), if mast { 0.12 } else { 0.22 }, "M", signs::Ink { font: 1, ..ink([0; 3], BLACK) });
        signs::words(&mut m.letters, g, &f(no, 0.0), 0.24f32.min(half * 1.8 / g.width(&q.no, 0).max(0.3)), &q.no, lit(YELLOW));
        signs::words(&mut m.letters, g, &f(no - 0.165, 0.0), 0.062, "출입구", lit(YELLOW));
        // 이름은 세로로, 그 아래 영어와 노선
        let small: Vec<&str> = [q.more(0), q.more(1), q.more(2)].into_iter().filter(|s| !s.is_empty()).collect();
        let list = codes(q);
        let foot = small.len() as f32 * 0.055 + 0.04;
        let k = q.name.chars().count().max(1) as f32;
        let em = ((name - end - foot) / k / 1.06).min(half * 1.25);
        for (i, ch) in q.name.chars().enumerate() {
            signs::words(&mut m.letters, g, &f(name - (i as f32 + 0.5) * em * 1.06, 0.0), em, &ch.to_string(), lit(WHITE));
        }
        let under = name - k * em * 1.06 - 0.05;
        for (i, s) in small.iter().enumerate() {
            signs::words(&mut m.letters, g, &f(under - i as f32 * 0.055, 0.0), 0.05f32.min(half * 1.8 / g.width(s, 0).max(0.3)), s, lit(WHITE));
        }
        for (i, c) in list.iter().take(3).enumerate() {
            badge(m, g, &f(end - 0.10 - i as f32 * 0.19, 0.0), 0.085, c);
        }
    }
}

/// 자리가 정해진 것들: 출입구, 정류장, 신호등, 건널목, 표지판.
pub fn fixed(c: &Ctx, m: &mut PropMesh) {
    crate::hero::scene(c, m);
    let g = &c.w.glyphs;
    for e in &c.t.exits {
        let q = &e.place;
        let (kind, tile) = e.look();
        let covered = kind != 'O';
        let sign = if e.hole { local(e.p, e.d, if covered { -5.3 } else { -4.3 }, if covered { -2.35 } else { -2.15 }) } else { e.p };
        if e.hole {
            let y = c.y(local(e.p, e.d, -HOLE[0], 0.0)) + WALK_LIFT;
            m.put(&format!("exit_{kind}{tile}"), [e.p[0], y, e.p[1]], e.d);
            if !c.w.metro.linked(add(c.t.origin(), e.p), e.d) {
                m.put("exit_end", [e.p[0], y, e.p[1]], e.d);
            }
            for x in [-3.5f32, -1.2, 1.2, 3.4, 5.8] {
                if x < 5.0 || kind == 'G' {
                    c.take(local(e.p, e.d, x, 0.0), 2.3);
                }
            }
            exit_text(m, g, e, kind, y);
        }
        if !open(c.t, sign) {
            continue;
        }
        let y = c.y(sign) + WALK_LIFT;
        let d = if e.hole { e.d } else { [1.0, 0.0] };
        c.take(sign, 1.0);
        exit_pole(m, g, q, sign, y, d, kind);
    }
    for s in &c.t.stops {
        let n = right(s.d);
        let front = mul(n, -1.0);
        if let Some(v) = s.slab {
            island(c, m, s, v);
        }
        let y = c.y(s.p) + if s.slab.is_some() { SLAB + ROAD_LIFT } else if s.form == Form::Median { 0.03 } else { WALK_LIFT };
        let at = [s.p[0], y, s.p[1]];
        let (id, h) = match s.form {
            Form::Pole => ("", 0.0),
            Form::Small => ("shelter_s", 1.8),
            Form::Large => ("shelter_l", 2.7),
            Form::Median => ("shelter_c", 7.0),
        };
        if !id.is_empty() {
            m.put(id, at, s.d);
            for x in [-h, -h * 0.4, h * 0.4, h] {
                c.take(local(s.p, s.d, x, 0.6), 1.7);
            }
            signs::letters(&mut m.letters, g, face(local(s.p, s.d, 0.0, -0.40), y + 2.855, front), if h > 6.0 { 0.17 } else { 0.115 }, &s.name, ink([0; 3], WHITE), 0.0, 1);
        }
        let pole = local(s.p, s.d, if id.is_empty() { 0.0 } else { h + 0.9 }, 0.1);
        if s.form != Form::Median && open(c.t, pole) && (s.slab.is_some() || c.kerb(pole) > 0.1) {
            let y = c.y(pole) + WALK_LIFT;
            // 버스 앞문이 서는 자리에 점자블록을 깐다
            let q = add(pole, mul(front, c.kerb(pole).min(2.0) - 0.62));
            if s.slab.is_none() && [-1.1f32, 1.1].iter().all(|x| { let r = add(q, mul(s.d, *x)); open(c.t, r) && cover(c.t, r) & 31 == 9 && c.kerb(r) > 0.34 }) {
                bumps(m, q, s.d, n, 1.2, c.y(q) + WALK_LIFT);
            }
            // 표지는 달려오는 차를 마주 본다
            m.put("stop_pole", [pole[0], y, pole[1]], n);
            c.take(pole, 1.0);
            for out in [s.d, mul(s.d, -1.0)] {
                signs::letters(&mut m.letters, g, face(add(pole, mul(out, -0.022)), y + 2.27, out), 0.085f32.min(0.44 / g.width(&s.name, 0).max(0.5)), &s.name, ink([0; 3], WHITE), 0.0, 1);
            }
        }
    }
    for p in &c.zebras {
        zebra(c, m, p);
    }
    for (i, e) in c.t.edges.iter().enumerate() {
        if (1..=5).contains(&e.k) && e.width > 5.2 {
            boards(c, m, i, e);
        }
    }
}
/// 타일 안의 건널목 전부: 지도에 적힌 것과, 신호 교차로로 들어가는 길 끝의 것 (road.wesl이 trim에서 1.8~6.0 m에 그린다)
pub fn zebras(w: &World, t: &TileData) -> Vec<Point> {
    let mut v: Vec<Point> = t.points.iter().filter(|p| p.t == 3).cloned().collect();
    for e in t.edges.iter().filter(|e| (1..=5).contains(&e.k) && !e.tunnel() && !e.bridge()) {
        for q in 0..2 {
            if !e.signal(q) || e.oneway() && q == 0 { continue }
            let rb = crate::roads::ribbon(w, t.origin(), e, 6.0);
            if rb.len() < 2 { continue }
            let total = rb[rb.len() - 1].s;
            let s = if q == 0 { e.trim[0] + 3.9 } else { total - e.trim[1] - 3.9 };
            if s < 0.5 || s > total - 0.5 { continue }
            let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
            let (a, b) = (rb[i - 1], rb[i]);
            let k = (s - a.s) / (b.s - a.s).max(1e-3);
            let (p, d) = (add(a.p, mul(sub(b.p, a.p), k)), norm(sub(b.p, a.p)));
            v.push(Point { t: 3, x: p[0], z: p[1], ang: d[1].atan2(d[0]), par: ((a.half + (b.half - a.half) * k) * 2.0).round() as u8 });
        }
    }
    v
}
/// 점자블록 두 줄 (갈래 8: 30 cm 한 장에 돌기 36개)
fn bumps(m: &mut PropMesh, k: V2, d: V2, n: V2, half: f32, y: f32) {
    let v = |x: f32, o: f32| { let q = add(k, add(mul(d, x), mul(n, o))); [q[0], y + 0.012, q[1]] };
    let mut q = [v(-half, -0.3), v(half, -0.3), v(half, 0.3), v(-half, 0.3)];
    if (q[1][0] - q[0][0]) * (q[2][2] - q[0][2]) - (q[1][2] - q[0][2]) * (q[2][0] - q[0][0]) > 0.0 {
        q.reverse();
    }
    m.solid.quad_n(q, [[0.0, 1.0, 0.0]; 4], [[8.0, 0.0]; 4], [0.52, 0.33, 0.055, 0.0]);
}
/// 건널목 양 끝: 볼라드와 노란 점자블록, 큰길에는 그늘막.
fn zebra(c: &Ctx, m: &mut PropMesh, p: &Point) {
    let d = [p.ang.cos(), p.ang.sin()];
    let n = right(d);
    let half = p.par as f32 * 0.5;
    if half < 3.0 {
        return;
    }
    for s in [-1.0f32, 1.0] {
        // 폭이 바뀌거나 둥글린 모퉁이에서도 차도 밖에 선다
        let Some(k) = c.off_road(add([p.x, p.z], mul(n, s * (half + 0.55))), mul(n, s), 0.32) else { continue };
        if !open(c.t, k) || cover(c.t, k) & 31 != 9 {
            continue;
        }
        let at = |x: f32, o: f32| add(k, add(mul(d, x), mul(n, s * o)));
        let y = c.y(k) + WALK_LIFT;
        bumps(m, k, d, n, 2.1, y);
        for x in [-2.75f32, 2.75] {
            let q = at(x, 0.1);
            if open(c.t, q) && c.free(q, 0.8) && c.kerb(q) > 0.2 {
                m.put(if half > 7.0 { "bollard_g" } else { "bollard" }, [q[0], c.y(q) + WALK_LIFT, q[1]], d);
                c.take(q, 0.5);
            }
        }
        let q = at(-3.6, 1.7);
        let h = (p.x * 13.0 + p.z * 7.0 + s * 31.0) as i32;
        if half > 7.0 && h.rem_euclid(5) < 2 && clear_box(c.t, q, d, [-1.6, 1.6], [-1.2, 1.6]) && c.free(q, 1.6) {
            m.put("shade_o", [q[0], c.y(q) + WALK_LIFT, q[1]], d);
            c.take(q, 1.2);
        }
    }
}
/// 교차로 앞 초록 방향 표지판. 실제로 그 교차로에서 갈라지는 길 이름을 적는다.
fn boards(c: &Ctx, m: &mut PropMesh, me: usize, e: &Edge) {
    let rb = ribbon(c.w, c.o, e, 8.0);
    if rb.len() < 2 {
        return;
    }
    let total = rb[rb.len() - 1].s;
    for end in [1usize, 0] {
        if !e.signal(end) || end == 0 && e.oneway() || total < 78.0 || e.k > 4 {
            continue;
        }
        let node = if end == 1 { e.b } else { e.a };
        let tip = |e: &Edge, first: bool| -> V2 {
            let v = &e.pts;
            let n = v.len();
            let (a, b) = if first { (v[0], v[1.min(n - 1)]) } else { (v[n - 1], v[n.saturating_sub(2)]) };
            norm([b[0] - a[0], b[2] - a[2]])
        };
        // 이 교차로로 들어가는 방향
        let go = mul(tip(e, end == 0), -1.0);
        let mut ways: [&str; 3] = [""; 3];
        for (i, q) in c.t.edges.iter().enumerate() {
            if i == me || q.k > 5 || q.k == 0 || !(q.a == node || q.b == node || (q.a >> 6) == (node >> 6) || (q.b >> 6) == (node >> 6)) {
                continue;
            }
            let v = tip(q, q.a == node || (q.a >> 6) == (node >> 6));
            let (f, s) = (dot(v, go), dot(v, right(go)));
            let k = if f > 0.75 { 1 } else if f < -0.6 { continue } else if s < 0.0 { 0 } else { 2 };
            let name = c.w.name(q.name);
            if !name.is_empty() && name.chars().count() <= 8 && ways[k].is_empty() {
                ways[k] = name;
            }
        }
        let rows: Vec<String> = [(1, "↑"), (0, "←"), (2, "→")].iter().filter(|(k, _)| !ways[*k].is_empty()).map(|(k, a)| if *k == 2 { format!("{} {a}", ways[*k]) } else { format!("{a} {}", ways[*k]) }).collect();
        if rows.len() < 2 {
            continue;
        }
        let s = if end == 1 { total - e.trim[1] - 42.0 } else { e.trim[0] + 42.0 };
        let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
        let (a, b) = (rb[i - 1], rb[i]);
        if crate::roads::bored(&a, &b) || !a.on_ground || !b.on_ground {
            continue;
        }
        let u = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
        let d = norm(sub(b.p, a.p));
        let d = if end == 1 { d } else { mul(d, -1.0) };
        let r = right(d);
        let post = add(add(a.p, mul(sub(b.p, a.p), u)), mul(r, lerp(a.half, b.half, u) + 0.8));
        if !open(c.t, post) || !c.free(post, 1.0) {
            continue;
        }
        c.take(post, 1.0);
        let y = c.y(post);
        let grey = [0.080, 0.083, 0.088, 0.4];
        m.tube([post[0], y - 0.3, post[1]], [post[0], y + 7.4, post[1]], 0.14, 0.10, 10, grey, true);
        let (bw, rh) = (3.7f32, 0.62f32);
        let h = rh * rows.len() as f32 + 0.16;
        let mid = add(post, mul(r, -(bw * 0.5 + 0.7)));
        for k in [-0.28f32, 0.28] {
            let q = add(post, mul(r, -bw - 0.4));
            m.tube([post[0], y + 6.1 + k * h, post[1]], [q[0], y + 6.1 + k * h, q[1]], 0.045, 0.045, 6, grey, true);
        }
        let out = mul(d, -1.0);
        let f = |h: f32, o: f32| face(add(mid, mul(out, o)), y + 6.1 + h, out);
        let green = [0, 98, 60];
        signs::plate(&mut m.signs, &c.w.glyphs, f(0.0, 0.06), bw + 0.10, h + 0.10, 0.05, 0.1, " ", ink([236, 238, 236], WHITE));
        signs::plate(&mut m.signs, &c.w.glyphs, f(0.0, 0.112), bw, h, 0.004, 0.1, " ", ink(green, WHITE));
        for (i, t) in rows.iter().enumerate() {
            signs::letters(&mut m.letters, &c.w.glyphs, f((rows.len() as f32 * 0.5 - i as f32 - 0.5) * rh, 0.075), 0.40, t, ink([0; 3], WHITE), 0.0, 1);
        }
        // 뒷면
        let b = face(add(mid, mul(d, -0.055)), y + 6.1, d);
        signs::plate(&mut m.signs, &c.w.glyphs, b, bw + 0.10, h + 0.10, 0.004, 0.1, " ", ink([120, 124, 126], WHITE));
    }
}

/// 신호등과 도로 이름판.
pub fn signal_post(c: &Ctx, m: &mut PropMesh, e: &Edge, end: usize, q: V2, d: V2, y: f32) {
    let half = e.width * 0.5;
    let r = right(d);
    // 모퉁이가 넓어 기둥 자리가 차도에 걸리면 가까운 보도로 물러선다
    let q = if (y - c.y(q)).abs() < 0.8 && c.kerb(q) < 0.3 {
        (1..=12).flat_map(|k| (0..16).map(move |a| (k as f32 * 0.25, a as f32 * std::f32::consts::TAU / 16.0))).map(|(k, a)| add(q, [a.cos() * k, a.sin() * k])).find(|p| c.kerb(*p) > 0.4 && c.cover(*p) & 128 == 0).unwrap_or(q)
    } else { q };
    c.take(q, 1.0);
    m.masts.push([q[0], y, q[1]]);
    let grey = [0.075, 0.078, 0.083, 0.4];
    m.tube([q[0], (y - 0.4).min(c.y(q) - 0.3), q[1]], [q[0], y + 6.7, q[1]], 0.14, 0.10, 10, grey, true);
    m.tube([q[0], y, q[1]], [q[0], y + 0.05, q[1]], 0.24, 0.24, 10, grey, true);
    let reach = (if e.oneway() { half * 1.25 } else { half * 0.72 }).clamp(2.4, 9.5);
    let tip = add(q, mul(r, -reach));
    m.tube([q[0], y + 6.05, q[1]], [tip[0], y + 6.45, tip[1]], 0.085, 0.05, 8, grey, true);
    let ph = signal_phase(if end == 1 { e.b } else { e.a });
    let ax = e.axis(end) as f32;
    let major = e.k <= 4;
    let heads: &[f32] = if reach > 6.0 { &[0.98, 0.45] } else { &[0.97] };
    for k in heads {
        let h = add(q, mul(r, -reach * k));
        let hy = y + 6.05 + 0.4 * k - 0.30;
        let (id, us): (&str, &[(i32, f32)]) = if major { ("sig4", &[(0, -0.54), (1, -0.18), (4, 0.18), (2, 0.54)]) } else { ("sig3", &[(0, -0.36), (1, 0.0), (2, 0.36)]) };
        // 모형의 앞(-z)이 달려오는 차를 본다: 오른쪽(+z)이 진행 방향이 되게 놓는다
        m.put(id, [h[0], hy, h[1]], [d[1], -d[0]]);
        for (i, u) in us {
            let k = [h[0] + r[0] * u - d[0] * 0.105, hy, h[1] + r[1] * u - d[1] * 0.105];
            if *i < 4 {
                disc(&mut m.glow, k, r, 0.135, [0.25 + 0.25 * *i as f32, ph, ax, 1.0]);
            } else {
                disc(&mut m.glow, k, r, 0.135, [0.75, ph, ax, 0.75]);
            }
        }
    }
    // 보행 신호: 이 길을 건너는 사람이 본다. 차가 멈춘 동안(다른 방향이 갈 때) 초록
    let ped = add(q, mul(r, -0.24));
    let py = y + 2.75;
    m.put("walksig", [ped[0], py, ped[1]], d);
    for (i, v) in [(1.0f32, 0.21f32), (3.0, -0.21)] {
        let k = add(ped, mul(r, -0.095));
        let w = |a: f32, b: f32| [k[0] - d[0] * a * 0.165, py + v + b * 0.165, k[1] - d[1] * a * 0.165];
        m.glow.quad([w(-1.0, -1.0), w(1.0, -1.0), w(1.0, 1.0), w(-1.0, 1.0)], [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]], [0.25 * i, ph, 1.0 - ax, 0.0]);
    }
    // 파란 도로 이름판
    let name = c.w.name(e.name);
    if !name.is_empty() && name.chars().count() <= 10 {
        let p = add(q, mul(d, 0.85));
        for out in [r, mul(r, -1.0)] {
            signs::plate(&mut m.signs, &c.w.glyphs, face(add(p, mul(out, 0.015)), y + 3.75, out), 1.35, 0.34, 0.01, 0.24, name, ink([16, 58, 140], WHITE));
        }
    }
}

/// 보도 위에 흩어진 것들. 찻길 쪽 띠에만 둔다.
pub fn loose(c: &Ctx, m: &mut PropMesh, rng: &mut Rng) {
    for e in &c.t.edges {
        if !(1..=6).contains(&e.k) || e.bridge() || e.tunnel() {
            continue;
        }
        let rb = ribbon(c.w, c.o, e, 6.0);
        if rb.len() < 2 {
            continue;
        }
        let total = rb[rb.len() - 1].s;
        let mut s = e.trim[0] + rng.range(3.0, 9.0);
        while s < total - e.trim[1] - 3.0 {
            let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
            let (a, b) = (rb[i - 1], rb[i]);
            let u = ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0);
            let base = add(a.p, mul(sub(b.p, a.p), u));
            let half = lerp(a.half, b.half, u);
            let dir = norm(sub(b.p, a.p));
            for side in [1.0f32, -1.0] {
                let d = mul(dir, side);
                let n = right(d);
                let r = rng.f();
                let gap = rng.f();
                if !a.on_ground || !b.on_ground {
                    continue;
                }
                if e.k == 6 {
                    // 골목: 벽에 붙여 세운 오토바이, 고깔, 쓰레기통
                    let q = add(base, mul(n, half - 0.05));
                    let id = match r { r if r < 0.10 => ["moto0", "moto1", "moto2", "moto3", "moto_plain"][(gap * 5.0) as usize], r if r < 0.13 => "cone", r if r < 0.15 => "bins", _ => continue };
                    if !walled(c.t, add(q, mul(n, 0.4))) && cover(c.t, q) != 255 && c.free(q, 1.1) && half > 2.3 && c.kerb(q) > -0.3 {
                        c.take(q, 1.0);
                        m.put(id, [q[0], c.y(q) + ROAD_LIFT, q[1]], if gap < 0.5 { d } else { mul(d, -1.0) });
                    }
                    continue;
                }
                let q = add(base, mul(n, half + 1.0));
                let wide = open(c.t, add(q, mul(n, 2.2)));
                if !open(c.t, q) || cover(c.t, q) & 31 != 9 || !c.free(q, 1.9) || !c.inside(q) || c.kerb(q) < 0.5 {
                    continue;
                }
                let busy = c.shops(q);
                let (id, off) = match r {
                    r if r < 0.07 => ("cabinet", 0.15),
                    r if r < 0.13 => ("cabinet_s", -0.1),
                    r if r < 0.17 => ("bins", 0.0),
                    r if r < 0.20 => ("hydrant", 0.0),
                    r if r < 0.25 => ("cctv", -0.15),
                    r if r < 0.31 && wide => (if e.k <= 4 { "bench_g" } else { "bench_w" }, 0.2),
                    r if r < 0.40 && wide && e.k <= 4 => ("planter", 0.1),
                    r if r < 0.44 && wide && busy && e.k <= 4 => ("kiosk", 0.7),
                    r if r < 0.455 && wide => ("phone", 0.2),
                    r if r < 0.55 && busy => (["moto0", "moto1", "moto2", "moto3", "moto_plain"][(gap * 5.0) as usize], 0.1),
                    r if r < 0.57 && wide && busy => ("stall", 0.8),
                    r if r < 0.60 => ("planter_r", 0.1),
                    _ => continue,
                };
                let q = add(q, mul(n, off));
                if off > 0.5 && !clear_box(c.t, q, d, [-1.6, 1.6], [-0.9, 1.2]) {
                    continue;
                }
                c.take(q, if off > 0.5 { 2.0 } else { 1.2 });
                m.put(id, [q[0], c.y(q) + WALK_LIFT, q[1]], if id.starts_with("moto") && gap > 0.5 { mul(d, -1.0) } else { d });
            }
            s += rng.range(8.0, 15.0);
        }
    }
    // 큰길 가운데의 시선 유도봉: 교차로 앞 노란 선 위
    for e in c.t.edges.iter().filter(|e| (2..=4).contains(&e.k) && !e.oneway() && e.width > 12.0 && !e.bridge() && !e.tunnel()) {
        let rb = ribbon(c.w, c.o, e, 6.0);
        let Some(last) = rb.last() else { continue };
        for end in [0usize, 1] {
            if !e.signal(end) || last.s < 60.0 {
                continue;
            }
            for k in 0..9 {
                let s = if end == 0 { e.trim[0] + 6.0 + k as f32 * 3.0 } else { last.s - e.trim[1] - 6.0 - k as f32 * 3.0 };
                let i = rb.partition_point(|r| r.s < s).clamp(1, rb.len() - 1);
                let (a, b) = (rb[i - 1], rb[i]);
                let q = add(a.p, mul(sub(b.p, a.p), ((s - a.s) / (b.s - a.s).max(1e-3)).clamp(0.0, 1.0)));
                if a.on_ground && c.inside(q) {
                    m.put("post", [q[0], c.y(q) + ROAD_LIFT, q[1]], [1.0, 0.0]);
                }
            }
        }
    }
}
/// 따릉이 대여소: 줄지어 선 거치대와 안내판.
pub fn bikes(c: &Ctx, m: &mut PropMesh, p: &Point) {
    let mut q = [p.x, p.z];
    let (d, n) = match near_edge(c.t, q, 26.0, |e| (1..=6).contains(&e.k)) {
        Some((k, d, _)) => {
            let d = if dot(sub(q, k), right(d)) < 0.0 { mul(d, -1.0) } else { d };
            (d, right(d))
        }
        None => ([p.ang.cos(), p.ang.sin()], right([p.ang.cos(), p.ang.sin()])),
    };
    for _ in 0..12 {
        if cover(c.t, q) & 32 == 0 {
            break;
        }
        q = add(q, mul(n, 0.6));
    }
    q = add(q, mul(n, 0.9));
    let mut rng = Rng::new((p.x * 91.0 + p.z * 37.0).abs() as u64);
    let count = 7 + rng.below(6) as i32;
    let mut any = false;
    for i in 0..count {
        let k = add(q, mul(d, (i as f32 - count as f32 * 0.5) * 0.62));
        if !open(c.t, k) || !open(c.t, add(k, mul(n, 0.9))) || !c.free(k, 0.5) {
            continue;
        }
        let y = c.y(k) + WALK_LIFT;
        any = true;
        if i % 2 == 0 {
            let a = add(k, mul(d, 0.31));
            m.put("dock", [a[0], y, a[1]], d);
        }
        if rng.chance(0.78) {
            let j = rng.range(-0.06, 0.06);
            let dir = norm(add(mul(n, -1.0), mul(d, j)));
            let b = add(k, mul(n, 0.35 + rng.range(-0.05, 0.08)));
            m.put("bike", [b[0], y, b[1]], dir);
        }
    }
    if any {
        for i in 0..=(count / 2) {
            c.take(add(q, mul(d, (i * 2 - count / 2) as f32 * 0.62)), 1.2);
        }
        let k = add(q, mul(d, count as f32 * 0.31 + 0.9));
        if open(c.t, k) && c.kerb(k) > 0.1 {
            let y = c.y(k) + WALK_LIFT;
            m.put("bike_sign", [k[0], y, k[1]], d);
            for out in [n, mul(n, -1.0)] {
                signs::letters(&mut m.letters, &c.w.glyphs, face(add(k, mul(out, 0.06)), y + 1.87, out), 0.15, "따릉이", ink([0; 3], WHITE), 0.0, 1);
            }
        }
    }
}
