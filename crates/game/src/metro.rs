//! 지하철: 역과 선로를 가까운 것만 세우고, 시각표대로 열차를 굴리고, 타고 내린다.
use crate::{gfx::*, models::rgb, player::*, sky::Climate, stream::*};
use bevy::{math::DVec3, mesh::MeshTag, pbr::ExtendedMaterial, prelude::*, tasks::{AsyncComputeTaskPool, Task, block_on, poll_once}};
use seoul_sim::{Env, wrap};
use seoul_world::{collide::{Ground, Surface}, depot, fit::Tv, metro::*, train, util::*};
use std::{collections::HashMap, sync::Arc};

/// 출구 계단 어귀에서 역 안 계단이 시작되는 곳까지 (tools/entrances.py)
const MOUTH: f32 = 3.2;
const LAND: f32 = 7.2;
const DROP: f32 = 3.135;
const HOLE_W: f32 = 1.45;

/// 땅에서 역으로 내려가는 계단 구멍
#[derive(Clone, Copy)]
pub struct Hole {
    pub p: V2,
    pub d: V2,
    /// 길바닥 높이
    pub y: f32,
    pub st: usize,
}
impl Hole {
    fn uv(&self, x: f32, z: f32) -> V2 {
        let r = sub([x, z], self.p);
        [dot(r, self.d), dot(r, right(self.d))]
    }
    fn ground(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let [u, v] = self.uv(x, z);
        if !(-MOUTH..LAND + 0.02).contains(&u) || v.abs() > HOLE_W || (u > MOUTH && y > self.y - 1.5) {
            return None;
        }
        Some(self.y - DROP * ((u + MOUTH) / (MOUTH * 2.0)).min(1.0))
    }
}
pub struct Subway {
    pub net: Arc<Metro>,
    cells: HashMap<(i32, i32), Vec<usize>>,
    pub holes: Vec<Hole>,
    /// (역, 승강장, 선로) → 정차 번호와 그 선로가 있는 쪽 v의 부호
    pub stops: HashMap<(usize, usize, usize), (usize, f32)>,
    /// (노선, 선로, 정차 번호) → 역, 승강장, v의 부호
    pub back: HashMap<(usize, usize, usize), (usize, usize, f32)>,
}
const CELL: f32 = 256.0;
impl Subway {
    pub fn new(net: Arc<Metro>) -> Subway {
        let mut s = Subway { net: net.clone(), cells: default(), holes: vec![], stops: default(), back: default() };
        for (i, st) in net.stations.iter().enumerate() {
            let (mut a, mut b) = (st.min, st.max);
            for f in &st.flights {
                if st.kind == 2 {
                    let p = sub(f.r.a, mul(f.r.d, LAND));
                    s.holes.push(Hole { p, d: f.r.d, y: f.r.y0 + DROP, st: i });
                    (a, b) = ([a[0].min(p[0]), a[1].min(p[1])], [b[0].max(p[0]), b[1].max(p[1])]);
                }
            }
            for x in ((a[0] - 30.0) / CELL).floor() as i32..=((b[0] + 30.0) / CELL).floor() as i32 {
                for z in ((a[1] - 30.0) / CELL).floor() as i32..=((b[1] + 30.0) / CELL).floor() as i32 {
                    s.cells.entry((x, z)).or_default().push(i);
                }
            }
            for (j, q) in st.sites.iter().enumerate() {
                for (k, t) in net.lines[q.line].tracks.iter().enumerate() {
                    let near = t.stops.iter().enumerate().filter(|(_, p)| p.name == st.name).map(|(n, p)| { let v = t.at(p.s); (n, q.uv([v[0] as f32, v[2] as f32]), (v[1] as f32 - q.y).abs()) }).filter(|(_, uv, dy)| uv[0].abs() < 40.0 && uv[1].abs() < q.h + 12.0 && *dy < 4.0).min_by(|a, b| a.1[0].abs().total_cmp(&b.1[0].abs()));
                    if let Some((n, uv, _)) = near {
                        let v = if uv[1] < 0.0 { -1.0 } else { 1.0 };
                        s.stops.insert((i, j, k), (n, v));
                        s.back.insert((q.line, k, n), (i, j, v));
                    }
                }
            }
        }
        s
    }
    pub fn near(&self, x: f32, z: f32) -> &[usize] {
        self.cells.get(&((x / CELL).floor() as i32, (z / CELL).floor() as i32)).map_or(&[], |v| v)
    }
    pub fn hole(&self, x: f32, z: f32, y: f32) -> Option<(f32, &Hole)> {
        self.near(x, z).iter().find_map(|i| self.holes.iter().filter(|h| h.st == *i).find_map(|h| h.ground(x, z, y).map(|g| (g, h))))
    }
}
/// 칸 하나가 지금 놓인 자리
#[derive(Clone, Copy)]
pub struct Pose {
    pub run: Run,
    pub i: u32,
    pub pos: DVec3,
    pub rot: Quat,
    pub airy: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Ride {
    pub line: usize,
    pub track: usize,
    pub id: u32,
    pub car: u32,
    /// 칸 안의 자리와 몸의 방향
    pub at: Vec3,
}
#[derive(Resource)]
pub struct Rail {
    pub sub: Subway,
    /// 이번 화면의 칸들
    pub cars: Vec<Pose>,
    pub ride: Option<Ride>,
    /// 발을 딛고 있는 역
    pub here: Option<usize>,
    /// 땅속에 있는 정도 0~1 (눈이 적응한다)
    pub under: f32,
    /// 눈이 땅속이나 큰 건물 안에 있는가
    pub deep: bool,
    /// 들어와 있는 건물 (World::malls)
    pub mall: Option<usize>,
    /// 서 있는 열차: (노선, 선로, 정차 번호) → 열차
    pub docked: HashMap<(usize, usize, usize), Run>,
}
impl Rail {
    pub fn pose(&self, line: usize, track: usize, id: u32, car: u32) -> Option<Pose> {
        self.cars.iter().find(|c| c.i == car && c.run.id == id && c.run.track == track && c.run.line == line).copied()
    }
    /// 열차 가운데가 s에 있을 때 i번째 칸의 자리
    pub fn berth(&self, line: usize, track: usize, s: f64, i: u32) -> (DVec3, Quat) {
        let l = &self.sub.net.lines[line];
        berth(l, &l.tracks[track], s, i)
    }
    fn dock(&self, st: usize, site: usize, track: usize) -> Option<(Run, f32)> {
        let (n, v) = self.sub.stops.get(&(st, site, track))?;
        self.docked.get(&(self.sub.net.stations[st].sites[site].line, track, *n)).map(|r| (*r, *v))
    }
    /// 승강장 끝에서 문이 열려 있는 곳인가 (승강장, 선로, u)
    fn open_door(&self, st: usize, site: usize, v: f32, u: f32) -> Option<(Run, f32)> {
        let s = &self.sub.net.stations[st].sites[site];
        let l = &self.sub.net.lines[s.line];
        (0..l.tracks.len()).filter_map(|k| self.dock(st, site, k)).find(|(r, side)| {
            *side == v.signum() && r.door > 0.6 && {
                let c = u.rem_euclid(l.car) - if l.cars % 2 == 0 { l.car * 0.5 } else { 0.0 };
                let half = l.cars as f32 * l.car * 0.5;
                let c = if c > l.car * 0.5 { c - l.car } else { c };
                u.abs() < half && train::door_near(l.car, c) < train::DOOR - 0.12
            }
        })
    }
    /// 이 자리의 역 바닥
    pub fn floor(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for i in self.sub.near(x, z) {
            let s = &self.sub.net.stations[*i];
            let mut h = s.ground(x, z, y);
            for (j, q) in s.sites.iter().enumerate() {
                if (q.floor() - y).abs() < 1.4 {
                    let [u, v] = q.uv([x, z]);
                    if u.abs() < q.lp * 0.5 && (v.abs() - q.h).abs() < EDGE + 0.1 && self.open_door(*i, j, v, u).is_some() {
                        h = Some(q.rail(u) + PLAT);
                    }
                }
            }
            if let Some(h) = h && best.is_none_or(|b| h > b) {
                best = Some(h);
            }
        }
        best
    }
    /// 땅속의 벽, 스크린도어, 출구 계단의 옆벽
    pub fn push(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<V2> {
        if let Some((_, k)) = self.sub.hole(x, z, y) && y < k.y - 0.25 {
            let [_, v] = k.uv(x, z);
            if v.abs() > HOLE_W - r {
                return Some(mul(right(k.d), v.signum() * (HOLE_W - r) - v));
            }
        }
        for i in self.sub.near(x, z) {
            let s = &self.sub.net.stations[*i];
            if let Some(d) = s.push_out(x, z, y, h, r) {
                return Some(d);
            }
            for (j, q) in s.sites.iter().enumerate() {
                if (q.floor() - y).abs() > 1.3 {
                    continue;
                }
                let [u, v] = q.uv([x, z]);
                if u.abs() > q.lp * 0.5 || (v.abs() - q.h).abs() > EDGE + r {
                    continue;
                }
                // 승강장 끝: 문이 열린 곳만 지난다
                let edge = if q.island { q.h - EDGE } else { q.h + EDGE };
                let gap = if q.island { edge - v.abs() } else { v.abs() - edge };
                if gap < r && gap > -0.9 && self.open_door(*i, j, v, u).is_none() {
                    let n = mul(right(q.d(u)), v.signum() * if q.island { -1.0 } else { 1.0 });
                    return Some(mul(n, r - gap));
                }
            }
        }
        None
    }
}
/// 도면으로 이어지지 않은 출구는 어귀에서 바로 역 안으로, 역 안에서는 개찰구 앞에서 바로 길로 나간다
pub fn portal(rail: &Rail, tiles: &Tiles, at: DVec3) -> Option<(&'static str, Go)> {
    if rail.ride.is_some() {
        return None;
    }
    let net = &rail.sub.net;
    let q = [at.x as f32, at.z as f32];
    let around = || {
        let (tx, tz) = ((q[0] / 512.0).floor() as i32, (q[1] / 512.0).floor() as i32);
        (-1..=1).flat_map(move |a| (-1..=1).map(move |b| (tx + a, tz + b))).filter_map(|k| tiles.0.get(&k)).flat_map(|t| { let o = t.origin(); t.exits.iter().map(move |e| (add(o, e.p), e)) })
    };
    if let Some(i) = rail.here {
        let s = &net.stations[i];
        let gate = s.gates.iter().find(|g| s.flights.is_empty() && (at.y as f32 - s.y).abs() < 0.6 && len(sub(q, add(g.0, mul(g.1, 3.4)))) < 2.6)?;
        let _ = gate;
        let (p, d) = around().filter(|(p, _)| s.near(p[0], p[1], 260.0)).min_by(|a, b| len(sub(a.0, q)).total_cmp(&len(sub(b.0, q)))).map(|(p, e)| (p, e.d)).unwrap_or((s.at, [1.0, 0.0]));
        let o = sub(p, mul(d, 4.8));
        return Some(("밖으로 나가기", Go::Stand { x: o[0] as f64, z: o[1] as f64, yaw: (-d[0]).atan2(d[1]), pitch: -0.05 }));
    }
    let (p, e) = around().find(|(p, e)| e.hole && { let r = sub(q, *p); let (u, v) = (dot(r, e.d), dot(r, right(e.d))); (-4.4..4.0).contains(&u) && v.abs() < 1.9 } && !net.linked(*p, e.d))?;
    let name = e.place.name.trim_end_matches('역');
    let s = net.stations.iter().filter(|s| s.near(p[0], p[1], 420.0) && !s.gates.is_empty()).min_by(|a, b| {
        let f = |s: &Station| len(sub(s.at, p)) + if s.name.trim_end_matches('역') == name { 0.0 } else { 900.0 };
        f(a).total_cmp(&f(b))
    })?;
    let g = s.gates.iter().min_by(|a, b| len(sub(a.0, p)).total_cmp(&len(sub(b.0, p))))?;
    let o = add(g.0, mul(g.1, 3.4));
    Some(("역으로 들어가기", Go::Deep { pos: DVec3::new(o[0] as f64, s.y as f64, o[1] as f64), yaw: (-g.1[0]).atan2(g.1[1]), pitch: -0.05 }))
}

/// 화면에 알릴 것: 노선 빛깔과 표시, 큰 글자, 작은 글자
pub struct Tell {
    pub color: [u8; 3],
    pub badge: String,
    pub big: String,
    pub small: String,
}
/// 노선 동그라미에 넣을 글자: 숫자 노선은 숫자, 나머지는 첫 글자
pub fn badge(l: &Line) -> String {
    let n: String = l.name.chars().take_while(|c| c.is_ascii_digit()).collect();
    if n.is_empty() { l.name.chars().next().unwrap_or(' ').to_string() } else { n }
}
fn mins(s: f32) -> String {
    if s < 50.0 { format!("{:.0}초", (s / 5.0).ceil().max(1.0) * 5.0) } else { format!("{:.0}분", (s / 60.0).round().max(1.0)) }
}
impl Rail {
    pub fn tell(&self, pos: DVec3, now: f64) -> Option<Tell> {
        let net = &self.sub.net;
        if let Some(r) = self.ride {
            let run = net.run(r.line, r.track, r.id, now)?;
            let l = &net.lines[r.line];
            let stop = &l.tracks[r.track].stops[run.stop];
            let side = if stop.side > 0.0 { "오른쪽" } else { "왼쪽" };
            let (big, small) = if run.still { (format!("{}역", stop.name), if run.left > 4.0 { format!("내리는 문 {side} · {} 뒤 출발", mins(run.left)) } else { "문이 닫힙니다".into() }) } else { (format!("다음 {}역", stop.name), format!("{} 뒤 도착 · 내리는 문 {side}", mins(run.left))) };
            return Some(Tell { color: l.color, badge: badge(l), big, small });
        }
        let s = &net.stations[self.here?];
        let (x, z, y) = (pos.x as f32, pos.z as f32, pos.y as f32);
        for (j, q) in s.sites.iter().enumerate() {
            let [u, v] = q.uv([x, z]);
            if (q.floor() - y).abs() > 1.2 || u.abs() > q.lp * 0.5 + 2.0 || v.abs() > q.h + EDGE + WIDE + 4.0 {
                continue;
            }
            let l = &net.lines[q.line];
            let k = (0..l.tracks.len()).filter_map(|k| self.sub.stops.get(&(self.here?, j, k)).map(|n| (k, *n))).min_by(|a, b| (a.1.1 * q.h - v).abs().total_cmp(&(b.1.1 * q.h - v).abs()));
            let Some((k, (n, _))) = k else { continue };
            let t = &l.tracks[k];
            let to = if n + 1 < t.stops.len() { Some(&t.stops[n + 1].name) } else if t.round { Some(&t.stops[0].name) } else { None };
            let when = t.next(n, now).map_or(String::new(), |w| if w.0 < 0.5 { "열차가 서 있습니다".into() } else { format!("{} 뒤 도착", mins(w.0)) });
            return Some(Tell { color: l.color, badge: badge(l), big: format!("{}역", s.name), small: to.map_or("종착역".into(), |t| format!("{t} 방면 · {when}")) });
        }
        let mut names: Vec<&str> = vec![];
        for q in &s.sites {
            let n = net.lines[q.line].name.as_str();
            if !names.contains(&n) { names.push(n) }
        }
        let l = &net.lines[s.sites.first()?.line];
        Some(Tell { color: l.color, badge: badge(l), big: format!("{}역", s.name), small: names.join(" · ") })
    }
}
/// 귀에 들리는 열차 한 대
pub struct Heard {
    pub pos: DVec3,
    pub gain: f32,
    pub v: f32,
    pub a: f32,
    pub aboard: bool,
}
impl Rail {
    pub fn hear(&self, eye: DVec3, now: f64) -> Option<Heard> {
        let (c, d) = self.cars.iter().map(|c| (c, c.pos.distance(eye))).min_by(|a, b| a.1.total_cmp(&b.1))?;
        let aboard = self.ride.is_some_and(|r| (r.line, r.track, r.id) == (c.run.line, c.run.track, c.run.id));
        let r = c.run;
        let was = self.sub.net.run(r.line, r.track, r.id, now - 0.4).filter(|w| !w.still).map_or(0.0, |w| w.v);
        let v = if r.still { 0.0 } else { r.v };
        // 벽 너머의 열차는 훨씬 작게 들린다
        let same = self.deep == !c.airy;
        let gain = if self.mall.is_some() { 0.25 } else { 1.0 } * (5.0 / (d as f32 - 7.0).max(5.0)).powf(if same && self.deep { 0.75 } else { 1.05 }) * if same { 1.0 } else { 0.05 };
        (aboard || gain > 0.02).then_some(Heard { pos: c.pos, gain: if aboard { 1.0 } else { gain }, v: v as f32, a: (v - was) as f32 / 0.4, aboard })
    }
}
/// 문이 닫히는 종, 열차가 들어오는 가락, 개찰구 소리
fn cues(c: Res<Climate>, rail: Res<Rail>, mut p: ResMut<Player>, mut was: Local<(HashMap<(usize, usize, usize), f32>, Option<DVec3>)>) {
    let q = p.pos();
    let Some(st) = rail.here else {
        *was = default();
        if let Some(r) = rail.ride && let Some(run) = rail.sub.net.run(r.line, r.track, r.id, c.clock) {
            ring(&mut p, &mut was.0, (r.line, r.track, 0), if run.still { run.left } else { 99.0 }, 5.5, Cue::Chime(1.0));
        }
        return;
    };
    let net = &rail.sub.net;
    let s = &net.stations[st];
    let now = [q.x as f32, q.z as f32];
    for (j, site) in s.sites.iter().enumerate() {
        let [u, v] = site.uv(now);
        if (site.floor() as f64 - q.y).abs() > 1.5 || u.abs() > site.lp * 0.5 + 4.0 || v.abs() > site.h + EDGE + WIDE + 4.0 {
            continue;
        }
        for k in 0..net.lines[site.line].tracks.len() {
            let Some((n, _)) = rail.sub.stops.get(&(st, j, k)) else { continue };
            let Some((left, id)) = net.lines[site.line].tracks[k].next(*n, c.clock) else { continue };
            ring(&mut p, &mut was.0, (site.line, k, 1), if left > 0.5 { left } else { 99.0 }, 17.0, Cue::Arrive(0.9));
            if left <= 0.5 && let Some(r) = net.run(site.line, k, id, c.clock) {
                ring(&mut p, &mut was.0, (site.line, k, 0), r.left, 5.5, Cue::Chime(0.8));
            }
        }
    }
    // 개찰구 줄을 넘었는가
    if let Some(o) = was.1 && (q.y - s.y as f64).abs() < 0.5 && o.distance(q) < 1.5 {
        let old = [o.x as f32, o.z as f32];
        for (g, d, n) in &s.gates {
            let (a, b) = (sub(old, *g), sub(now, *g));
            if dot(a, *d) * dot(b, *d) < 0.0 && dot(b, right(*d)).abs() < *n as f32 * 0.45 + 0.3 {
                p.cues.push(Cue::Beep);
            }
        }
    }
    was.1 = Some(q);
}
/// 남은 시간이 at초를 지나 내려가는 순간 한 번 울린다
fn ring(p: &mut Player, was: &mut HashMap<(usize, usize, usize), f32>, key: (usize, usize, usize), left: f32, at: f32, cue: Cue) {
    let old = was.insert(key, left).unwrap_or(left);
    if old > at && left <= at && old - left < 2.0 && old < 90.0 {
        p.cues.push(cue);
    }
}
fn flat(y: f32, deck: bool) -> Ground {
    Ground { y, normal: [0.0, 1.0, 0.0], surface: Surface::Walk, deck }
}
/// 길 위와 역 안을 함께 보는 세상. 열차에 탔으면 그 칸만 본다.
pub struct Below<'a> {
    pub city: &'a dyn Env,
    pub rail: &'a Rail,
    pub w: &'a seoul_world::World,
}
impl Below<'_> {
    fn mall(&self, x: f32, z: f32, y: f32) -> Option<&seoul_world::mall::Mall> {
        self.w.malls.iter().find(|m| m.holds(x, z, y))
    }
    fn aboard(&self) -> Option<(Pose, bool, bool, f32)> {
        let r = self.rail.ride?;
        let p = self.rail.pose(r.line, r.track, r.id, r.car)?;
        let l = &self.rail.sub.net.lines[r.line];
        Some((p, p.i == 0, p.i + 1 == l.cars, l.car))
    }
}
/// 칸 안의 좌표로
pub fn inward(p: &Pose, q: DVec3) -> Vec3 {
    p.rot.inverse() * (q - p.pos).as_vec3()
}
impl Env for Below<'_> {
    fn ground(&self, x: f32, z: f32, y: f32) -> Ground {
        if let Some((p, ..)) = self.aboard() {
            return flat(p.pos.y as f32 + train::FLOOR, false);
        }
        if let Some(m) = self.mall(x, z, y) {
            return flat(m.ground(x, z, y).unwrap_or(y - 3.0), false);
        }
        if let Some(h) = self.w.malls.iter().find_map(|m| m.step(x, z, y)) {
            return flat(h, false);
        }
        if let Some((h, _)) = self.rail.sub.hole(x, z, y) {
            return flat(h, false);
        }
        let top = self.w.height(x, z);
        let g = self.city.ground(x, z, y);
        if y < top - 0.7 && y < g.y - 0.7 {
            return flat(self.rail.floor(x, z, y).unwrap_or(y - 3.0), false);
        }
        match self.rail.floor(x, z, y) {
            Some(h) if h > g.y => flat(h, true),
            _ if y < top - 0.7 => flat(self.rail.floor(x, z, y).unwrap_or(g.y), false),
            _ => g,
        }
    }
    fn push_out(&self, x: f32, z: f32, y: f32, h: f32, r: f32) -> Option<[f32; 2]> {
        if let Some((p, cab, tail, len)) = self.aboard() {
            let q = inward(&p, DVec3::new(x as f64, y as f64, z as f64));
            let side = self.rail.sub.net.lines[p.run.line].tracks[p.run.track].stops[p.run.stop].side;
            let d = train::push(len, cab, tail, [q.x, q.z], r, if p.run.still { p.run.door } else { 0.0 }, side)?;
            let v = p.rot * Vec3::new(d[0], 0.0, d[1]);
            return Some([v.x, v.z]);
        }
        if let Some(m) = self.mall(x, z, y) {
            return m.push_out(x, z, y, h, r);
        }
        let deep = y < self.w.height(x, z) - 0.7 && y < self.city.ground(x, z, y + 0.2).y - 0.7;   // 지하차도와 터널 안에서는 그 벽이 막는다
        if !deep && let Some(d) = self.city.push_out(x, z, y, h, r) {
            return Some(d);
        }
        self.rail.push(x, z, y, h, r)
    }
    fn grip(&self) -> f32 {
        self.city.grip()
    }
    fn wind(&self) -> Vec3 {
        self.city.wind()
    }
}
/// 걸음을 옮긴 뒤: 열차에 타고 내리고, 칸을 옮겨 간다. 몸이 돈 각도를 돌려준다.
pub fn board(rail: &mut Rail, pos: &mut DVec3, was: Option<Pose>) {
    if let (Some(mut r), Some(p)) = (rail.ride, was) {
        let l = &rail.sub.net.lines[r.line];
        let q = inward(&p, *pos);
        if q.x.abs() > EDGE + 0.02 && p.run.door > 0.3 {
            rail.ride = None;
            pos.y = p.pos.y + PLAT as f64;
            return;
        }
        let half = l.car * 0.5;
        r.at = q;
        if q.z < -half && r.car > 0 {
            r.car -= 1;
        } else if q.z > half && r.car + 1 < l.cars {
            r.car += 1;
        }
        if r.car != p.i && let Some(n) = rail.pose(r.line, r.track, r.id, r.car) {
            r.at = inward(&n, *pos);
        }
        r.at.y = train::FLOOR;
        rail.ride = Some(r);
        return;
    }
    let (x, z, y) = (pos.x as f32, pos.z as f32, pos.y as f32);
    let hit = rail.sub.near(x, z).iter().find_map(|i| {
        rail.sub.net.stations[*i].sites.iter().enumerate().find_map(|(j, q)| {
            if (q.floor() - y).abs() > 0.8 {
                return None;
            }
            let [u, v] = q.uv([x, z]);
            if u.abs() > q.lp * 0.5 || (v.abs() - q.h).abs() > EDGE - 0.12 {
                return None;
            }
            rail.open_door(*i, j, v, u).map(|(r, _)| r)
        })
    });
    if let Some(run) = hit {
        let near = rail.cars.iter().filter(|c| c.run.id == run.id && c.run.track == run.track && c.run.line == run.line).min_by(|a, b| (a.pos - *pos).length_squared().total_cmp(&(b.pos - *pos).length_squared())).copied();
        if let Some(c) = near {
            let mut at = inward(&c, *pos);
            at.y = train::FLOOR;
            rail.ride = Some(Ride { line: run.line, track: run.track, id: run.id, car: c.i, at });
            *pos = c.pos + (c.rot * at).as_dvec3();
        }
    }
}

type H = Mat<Hall>;
#[derive(Resource)]
pub struct Kit {
    pub solid: Handle<H>,
    floor: Handle<H>,
    /// 바닥의 깊이만 남기는 검은 판
    bed: Handle<H>,
    glass: Handle<H>,
    words: Handle<H>,
    leaf: [Handle<Mesh>; 3],
    trains: HashMap<usize, CarKit>,
}
#[derive(Clone)]
struct CarKit {
    body: [Handle<Mesh>; 2],
    glass: [Handle<Mesh>; 2],
    leaf: [[Handle<Mesh>; 2]; 2],
}
/// 미리 세운 메시들
struct Made {
    solid: Option<Mesh>,
    floor: Option<Mesh>,
    glass: Option<Mesh>,
    words: Option<Mesh>,
    tvs: Vec<Tv>,
    o: V2,
}
fn made(p: depot::Parts, g: &seoul_world::data::Glyphs) -> Made {
    Made { words: to_mesh(depot::write(&p.words, g)), solid: to_mesh(p.solid), floor: to_mesh(p.floor), glass: to_mesh(p.glass), tvs: p.tvs, o: p.o }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Station(usize),
    Way(u16, u8, u16, bool),
    Mall(usize),
}
enum Slot {
    Busy(Task<Made>),
    Here(Entity),
}
#[derive(Resource, Default)]
struct Built(HashMap<Key, Slot>);
/// 스크린도어 한 칸치: 역, 승강장, 선로 쪽, 열리는 쪽
#[derive(Component)]
struct Leaf {
    st: usize,
    site: usize,
    side: f32,
    base: DVec3,
    along: Vec3,
}
#[derive(Component)]
struct CarBody {
    line: usize,
    leaves: [(Entity, f32, f32); 4],
}
#[derive(Resource, Default)]
struct Depot {
    cars: Vec<Entity>,
}

pub struct MetroPlugin;
impl Plugin for MetroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Built>()
            .init_resource::<Depot>()
            .add_systems(PreStartup, load)
            .add_systems(Startup, kit)
            .add_systems(Update, (roll, cues).chain().before(Drive).after(crate::sky::advance))
            .add_systems(PostUpdate, (raise, leaves, show, boards).chain().in_set(Placing).after(crate::stream::rebase));
    }
}
fn load(mut commands: Commands, map: Res<Map>) {
    let sub = Subway::new(map.0.metro.clone());
    commands.insert_resource(Rail { sub, cars: vec![], ride: None, here: None, under: 0.0, deep: false, mall: None, docked: default() });
}
fn kit(mut commands: Commands, map: Res<Map>, sh: Res<Shared>, mut mats: ResMut<Assets<H>>, mut meshes: ResMut<Assets<Mesh>>, mut images: ResMut<Assets<Image>>) {
    let ads = images.add(picture(&assets_dir().join("textures/ads.jpg"), true));
    let base = || StandardMaterial { emissive_texture: Some(ads.clone()), ..default() };
    let mut add = |b: StandardMaterial, k: f32| mats.add(ExtendedMaterial { base: b, extension: Hall::new(&sh, Vec4::new(0.0, 0.0, 0.0, k)) });
    let (a, b, t) = depot::leaf();
    let sticker = to_mesh(depot::write(&t, &map.0.glyphs)).unwrap();
    let chart = images.add(picture(&assets_dir().join("textures/metro_map.jpg"), true));
    commands.insert_resource(Kit {
        solid: add(StandardMaterial { base_color_texture: Some(chart), ..base() }, 0.0),
        words: add(StandardMaterial { base_color_texture: Some(sh.glyphs.clone()), alpha_mode: AlphaMode::Blend, ..base() }, 2.0),
        glass: add(StandardMaterial { alpha_mode: AlphaMode::Premultiplied, double_sided: true, cull_mode: None, ..base() }, 3.0),
        // 이미 그린 기둥과 사람을 읽어 바닥에 비추려고 투과 단계에서 그린다
        floor: add(StandardMaterial { specular_transmission: 0.001, ..base() }, 4.0),
        bed: add(base(), 5.0),
        leaf: [meshes.add(to_mesh(a).unwrap()), meshes.add(to_mesh(b).unwrap()), meshes.add(sticker)],
        trains: default(),
    });
}

/// 칸의 자리: 앞뒤 대차가 선로 위에 놓이게
fn berth(l: &Line, t: &Track, s: f64, i: u32) -> (DVec3, Quat) {
    let s = s + ((l.cars as f64 - 1.0) * 0.5 - i as f64) * l.car as f64;
    let b = l.car as f64 * 0.5 - 3.1;
    let (f, k) = (DVec3::from(t.at(s + b)), DVec3::from(t.at(s - b)));
    let d = (f - k).as_vec3().normalize_or(Vec3::NEG_Z);
    ((f + k) * 0.5, Transform::default().looking_to(d, Vec3::Y).rotation)
}
/// 열차를 시각표대로 굴린다. 타고 있으면 몸도 함께 옮긴다.
fn roll(time: Res<Time>, c: Res<Climate>, map: Res<Map>, col: Res<crate::stream::Col>, eye: Res<Eye>, mut rail: ResMut<Rail>, mut p: ResMut<Player>, mut cam: ResMut<CamState>) {
    let rail = &mut *rail;
    let net = rail.sub.net.clone();
    let t = c.clock;
    let was = rail.ride.and_then(|r| rail.pose(r.line, r.track, r.id, r.car));
    let e = eye.pos;
    let top = col.0.trench(e.x as f32, e.z as f32).unwrap_or_else(|| map.0.height(e.x as f32, e.z as f32)) as f64;
    rail.deep = rail.sub.hole(e.x as f32, e.z as f32, e.y as f32).is_some_and(|h| e.y < h.1.y as f64 + 1.2) || e.y < top - 1.0;
    rail.mall = map.0.malls.iter().position(|m| m.holds(e.x as f32, e.z as f32, e.y as f32));
    rail.deep |= rail.mall.is_some();
    let aboard = rail.ride.map(|r| (r.line, r.track, r.id));
    let covered = aboard.is_some() || rail.deep;
    let goal = if rail.deep { 1.0 } else if aboard.is_some() { 0.12 } else { 0.0 };
    let _ = covered;
    rail.under += (goal - rail.under) * (1.0 - (-time.delta_secs() / 0.45).exp());
    if (goal - rail.under).abs() < 0.004 || p.veil > 0.95 {
        rail.under = goal;
    }
    rail.cars.clear();
    rail.docked.clear();
    let far = if rail.deep { 420.0 } else { 3200.0 };
    for (li, l) in net.lines.iter().enumerate() {
        for ti in 0..l.tracks.len() {
            let tr = &l.tracks[ti];
            for r in net.runs(li, ti, t) {
                if r.still {
                    rail.docked.insert((li, ti, r.stop), r);
                }
                let mid = tr.at(r.s);
                let mine = aboard == Some((li, ti, r.id));
                let half = l.cars as f64 * l.car as f64 * 0.5;
                if !mine && (mid[0] - e.x).hypot(mid[2] - e.z) > far + half {
                    continue;
                }
                let kind = tr.kind_at(r.s);
                if !mine && !rail.deep && kind == 2 && tr.kind_at(r.s - half) == 2 && tr.kind_at(r.s + half) == 2 {
                    continue;
                }
                for i in 0..l.cars {
                    let (pos, rot) = berth(l, tr, r.s, i);
                    // 굴 어귀의 비탈에서 지붕이 땅 위로 나온 칸도 바깥 빛을 받는다
                    let airy = tr.kind_at(net.car_s(&r, i)) != 2 || (map.0.height(pos.x as f32, pos.z as f32) as f64) < pos.y + 1.8;
                    rail.cars.push(Pose { run: r, i, pos, rot, airy });
                }
            }
        }
    }
    // 열차가 옮겨 간 만큼 몸과 시선도 옮긴다
    if let Some(r) = rail.ride {
        match rail.pose(r.line, r.track, r.id, r.car) {
            Some(n) if p.mode == Mode::Walk => {
                p.walker.pos = n.pos + (n.rot * r.at).as_dvec3();
                if let Some(o) = was {
                    let y = |q: Quat| { let f = q * Vec3::NEG_Z; f.x.atan2(-f.z) };
                    let turn = wrap(y(n.rot) - y(o.rot));
                    p.walker.yaw = wrap(p.walker.yaw + turn);
                    cam.yaw = wrap(cam.yaw + turn);
                }
            }
            _ => rail.ride = None,
        }
    }
    // 어느 역에 있는가
    let q = p.pos();
    let (x, z, y) = (q.x as f32, q.z as f32, q.y as f32);
    rail.here = rail.sub.near(x, z).iter().copied().find(|i| {
        let s = &rail.sub.net.stations[*i];
        rail.sub.hole(x, z, y).is_some_and(|h| h.1.st == *i && y < h.1.y - 0.6) || s.ground(x, z, y + 0.3).is_some_and(|h| (h - y).abs() < 0.9 && (s.kind != 2 || y < map.0.height(x, z) - 1.0))
    });
}

/// 촬영: "노선:선로:역:닿은 뒤 초[:칸]"
pub fn stage(rail: &mut Rail, c: &mut Climate, p: &mut Player, q: &str) {
    let a: Vec<&str> = q.split(':').collect();
    let line = rail.sub.net.lines.iter().position(|l| l.id == a[0]).expect("노선");
    let track: usize = a[1].parse().unwrap();
    let t = &rail.sub.net.lines[line].tracks[track];
    let stop = t.stops.iter().position(|s| s.name == a[2]).expect("역");
    c.clock = t.when(stop, a[3].parse().unwrap());
    if let Some(car) = a.get(4) {
        p.mode = Mode::Walk;
        rail.ride = Some(Ride { line, track, id: 0, car: car.parse().unwrap(), at: Vec3::new(0.0, train::FLOOR, 1.2) });
    }
}
fn hue(c: [u8; 3]) -> u32 {
    rgb(c[0] as u16, c[1] as u16, c[2] as u16) as u32
}
fn part(c: &mut ChildSpawnerCommands, m: Option<Mesh>, meshes: &mut Assets<Mesh>, mat: &Handle<H>, tag: u32) {
    if let Some(m) = m {
        c.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(mat.clone()), MeshTag::new(tag), Transform::default()));
    }
}
/// 역과 선로를 가까워지면 세우고 멀어지면 치운다.
#[allow(clippy::too_many_arguments)]
fn raise(mut commands: Commands, map: Res<Map>, eye: Res<Eye>, rail: Res<Rail>, kit: Option<Res<Kit>>, shots: Option<Res<crate::shot::Shots>>, mut built: ResMut<Built>, mut meshes: ResMut<Assets<Mesh>>, mut last: Local<(DVec3, bool, bool, bool)>) {
    let Some(kit) = kit else { return };
    // 조금 움직였을 뿐이고 짓던 것도 없으면 다시 고르지 않는다
    if last.3 && last.0.distance_squared(eye.pos) < 36.0 && (last.1, last.2) == (rail.deep, rail.ride.is_some()) {
        return;
    }
    let net = &rail.sub.net;
    let e = [eye.pos.x as f32, eye.pos.z as f32];
    let mut want: HashMap<Key, f32> = default();
    let ride = rail.ride.is_some();
    for (i, s) in net.stations.iter().enumerate() {
        let d = [(s.min[0] - e[0]).max(e[0] - s.max[0]).max(0.0), (s.min[1] - e[1]).max(e[1] - s.max[1]).max(0.0)];
        let d = len(d);
        let far = if s.kind == 2 { if rail.deep || ride { 320.0 } else { 45.0 } } else { 2400.0 };
        if d < far {
            want.insert(Key::Station(i), d);
        }
    }
    for (i, m) in map.0.malls.iter().enumerate() {
        let d = len([(m.min[0] - e[0]).max(e[0] - m.max[0]).max(0.0), (m.min[1] - e[1]).max(e[1] - m.max[1]).max(0.0)]);
        if d < 110.0 {
            want.insert(Key::Mall(i), d);
        }
    }
    for (li, l) in net.lines.iter().enumerate() {
        for (ti, t) in l.tracks.iter().enumerate() {
            let n = (t.total / 240.0).ceil();
            let seg = t.total / n;
            for k in 0..n as i32 {
                let m = (k as f64 + 0.5) * seg;
                let p = t.at(m);
                let d = (p[0] as f32 - e[0]).hypot(p[2] as f32 - e[1]);
                let under = t.kind_at(m) == 2 && t.kind_at(m - seg * 0.5) == 2 && t.kind_at(m + seg * 0.5) == 2;
                if !under && !l.own {
                    continue;
                }
                if d < if under { if rail.deep { 460.0 } else { 0.0 } } else { 3400.0 } {
                    want.insert(Key::Way(li as u16, ti as u8, k as u16, d > 700.0), d);
                }
            }
        }
    }
    // 다 된 것을 세운다
    for (key, slot) in built.0.iter_mut() {
        let Slot::Busy(t) = slot else { continue };
        let done = if shots.is_some() { Some(block_on(t)) } else { block_on(poll_once(t)) };
        let Some(m) = done else { continue };
        let airy = match key { Key::Mall(_) => false, Key::Station(i) => net.stations[*i].kind != 2, Key::Way(l, t, k, _) => { let tr = &net.lines[*l as usize].tracks[*t as usize]; let n = (tr.total / 240.0).ceil(); (0..8).filter(|i| tr.kind_at((*k as f64 + (*i as f64 + 0.5) / 8.0) * tr.total / n) != 2).count() >= 3 } };
        let col = match key { Key::Mall(_) => [200, 200, 200], Key::Station(i) => net.lines[net.stations[*i].sites[0].line].color, Key::Way(l, ..) => net.lines[*l as usize].color };
        let tag = hue(col) | (airy as u32) << 16 | (matches!(key, Key::Mall(_)) as u32) << 18;
        let o = DVec3::new(m.o[0] as f64, 0.0, m.o[1] as f64);
        let mut root = commands.spawn((WorldPos(o), Transform::default(), Visibility::default()));
        let mut extra = vec![];
        root.with_children(|c| {
            part(c, m.solid, &mut meshes, &kit.solid, tag);
            if let Some(m) = m.floor {
                // 투과 단계의 바닥은 깊이 그림에 남지 않는다: 바로 밑에 불투명한 판을 깔아 구름이 덧칠되지 않고 접촉 그늘이 앉게 한다
                let m = meshes.add(m);
                c.spawn((Mesh3d(m.clone()), MeshMaterial3d(kit.floor.clone()), MeshTag::new(tag)));
                c.spawn((Mesh3d(m), MeshMaterial3d(kit.bed.clone()), MeshTag::new(tag), Transform::from_xyz(0.0, -0.012, 0.0), bevy::light::NotShadowCaster));
            }
            part(c, m.glass, &mut meshes, &kit.glass, tag);
            part(c, m.words, &mut meshes, &kit.words, tag);
            if let Key::Station(i) = key {
                doors(c, &rail, &kit, *i, o, tag, &mut extra);
                for tv in m.tvs {
                    c.spawn((Board { st: *i, tv, says: String::new() }, MeshMaterial3d(kit.words.clone()), MeshTag::new(tag), Transform::default(), Visibility::default()));
                }
            }
        });
        *slot = Slot::Here(root.id());
    }
    built.0.retain(|k, s| {
        // 가까워지거나 멀어져 단계가 바뀐 선로는 새것이 선 다음에 치운다
        let keep = want.contains_key(k);
        if !keep && let Slot::Here(e) = s {
            commands.entity(*e).despawn();
        }
        keep
    });
    let busy = built.0.values().filter(|s| matches!(s, Slot::Busy(_))).count();
    let mut todo: Vec<(Key, f32)> = want.into_iter().filter(|(k, _)| !built.0.contains_key(k)).collect();
    todo.sort_by(|a, b| a.1.total_cmp(&b.1));
    *last = (eye.pos, rail.deep, ride, busy == 0 && todo.is_empty());
    for (k, _) in todo.into_iter().take(if shots.is_some() { 4000 } else { 4usize.saturating_sub(busy) }) {
        let w = map.0.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let net = &w.metro;
            match k {
                Key::Station(i) => made(depot::station(net, &net.stations[i]), &w.glyphs),
                Key::Mall(i) => made(w.malls[i].build(), &w.glyphs),
                Key::Way(l, t, k, far) => {
                    let tr = &net.lines[l as usize].tracks[t as usize];
                    let seg = tr.total / (tr.total / 240.0).ceil();
                    match depot::way(net, l as usize, t as usize, k as f64 * seg, (k as f64 + 1.0) * seg, &|x, z| w.height(x, z), far) {
                        Some(p) => made(p, &w.glyphs),
                        None => Made { solid: None, floor: None, glass: None, words: None, tvs: vec![], o: [0.0; 2] },
                    }
                }
            }
        });
        built.0.insert(k, Slot::Busy(task));
    }
}
/// 매단 화면 한 대의 글: 시각표에서 다음 두 열차를 읽어 쓴다
#[derive(Component)]
struct Board {
    st: usize,
    tv: Tv,
    says: String,
}
fn boards(time: Res<Time>, c: Res<Climate>, map: Res<Map>, eye: Res<Eye>, o: Res<Origin>, rail: Res<Rail>, mut meshes: ResMut<Assets<Mesh>>, mut commands: Commands, mut q: Query<(Entity, &GlobalTransform, &mut Board)>, mut wait: Local<f32>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 || q.is_empty() {
        return;
    }
    *wait = 0.5;
    let net = &rail.sub.net;
    let e = o.local(eye.pos);
    for (id, g, mut b) in &mut q {
        let at = g.translation() + Vec3::from(b.tv.at);
        let n = Vec3::new(b.tv.face[0], 0.0, b.tv.face[1]);
        if at.distance(e) > 45.0 || (e - at).dot(n) < 0.0 {
            continue;
        }
        let s = &net.stations[b.st];
        let site = &s.sites[b.tv.site];
        let l = &net.lines[site.line];
        let Some((k, stop)) = seoul_world::fit::berth_of(net, s, site, b.tv.side) else { continue };
        let t = &l.tracks[k];
        let hour = c.hour.rem_euclid(24.0);
        let to = seoul_world::fit::ahead(t, stop, 1).map_or("종착역".to_string(), |a| format!("{a} 방면"));
        let mut rows = vec![(format!("{} {to}", l.name), -0.13f32, 0.208f32, 0.072f32, 0.90f32, [255u8, 255, 255]), (format!("{:02}:{:02}", hour as u32, (hour.fract() * 60.0) as u32), 0.50, 0.208, 0.060, 0.2, [255, 255, 255])];
        for (i, (left, train)) in t.coming(stop, c.clock).into_iter().take(2).enumerate() {
            let when = if left < 0.5 { "도착".to_string() } else if left < 25.0 { "곧 도착".into() } else { format!("{}분 {:02}초", left as u32 / 60, (left as u32 % 60) / 10 * 10) };
            // 열차가 지금 있는 곳
            let place = net.run(site.line, k, train, c.clock).map_or(String::new(), |r| if r.stop == stop { if r.still { "문 열림".into() } else { "전역 출발".into() } } else { format!("{} {}", t.stops[r.stop].name, if r.still { "도착" } else { "진입" }) });
            let y = 0.093 - i as f32 * 0.128;
            let ink = if i == 0 { [255, 214, 70] } else { [226, 230, 236] };
            rows.push((t.goes(), -0.40, y, 0.074, 0.40, ink));
            rows.push((when, 0.03, y, 0.074, 0.40, ink));
            rows.push((place, 0.42, y, 0.056, 0.36, [150, 214, 160]));
        }
        for d in -1..=1i32 {
            let j = stop as i32 + d;
            let name = if t.round { Some(t.stops[j.rem_euclid(t.stops.len() as i32) as usize].name.clone()) } else { usize::try_from(j).ok().and_then(|j| t.stops.get(j)).map(|s| s.name.clone()) };
            if let Some(n) = name {
                rows.push((n, d as f32 * 0.26, -0.150, 0.048, 0.25, if d == 0 { [255, 214, 70] } else { [214, 218, 224] }));
            }
        }
        let says: String = rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join("|");
        if says == b.says {
            continue;
        }
        b.says = says;
        let (f, a) = (b.tv.face, b.tv.at);
        let words: Vec<depot::Word> = rows.into_iter().map(|(text, u, v, h, wide, ink)| depot::Word { at: [a[0] + f[1] * u + f[0] * 0.004, a[1] + v, a[2] - f[0] * u + f[1] * 0.004], face: f, text, h, wide, ink }).collect();
        if let Some(m) = to_mesh(depot::write(&words, &map.0.glyphs)) {
            commands.entity(id).insert(Mesh3d(meshes.add(m)));
        }
    }
}
/// 스크린도어 문짝들
fn doors(c: &mut ChildSpawnerCommands, rail: &Rail, kit: &Kit, st: usize, o: DVec3, tag: u32, _: &mut Vec<Entity>) {
    let s = &rail.sub.net.stations[st];
    for (j, q) in s.sites.iter().enumerate() {
        let l = &rail.sub.net.lines[q.line];
        for side in [-1.0f32, 1.0] {
            let v = side * if q.island { q.h - EDGE - 0.07 } else { q.h + EDGE + 0.07 };
            for i in 0..l.cars {
                for d in depot::doors(l.car) {
                    let u = (i as f32 - (l.cars - 1) as f32 * 0.5) * l.car + d;
                    if u.abs() > q.lp * 0.5 {
                        continue;
                    }
                    let (p, d) = (q.p(u, v), q.d(u));
                    let base = DVec3::new(p[0] as f64, (q.rail(u) + PLAT) as f64, p[1] as f64) - o;
                    // 문짝의 앞면(+z)이 승강장을 보게 돌린다
                    let along = Vec3::new(d[0], 0.0, d[1]);
                    for k in [-1.0f32, 1.0] {
                        let x = along * k;
                        let rot = Quat::from_mat3(&Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y)));
                        c.spawn((Transform::from_translation(base.as_vec3()).with_rotation(rot), Visibility::default(), Leaf { st, site: j, side, base, along: x })).with_children(|c| {
                            c.spawn((Mesh3d(kit.leaf[0].clone()), MeshMaterial3d(kit.solid.clone()), MeshTag::new(tag), Transform::default()));
                            c.spawn((Mesh3d(kit.leaf[1].clone()), MeshMaterial3d(kit.glass.clone()), MeshTag::new(tag), Transform::default()));
                            c.spawn((Mesh3d(kit.leaf[2].clone()), MeshMaterial3d(kit.words.clone()), MeshTag::new(tag), Transform::default()));
                        });
                    }
                }
            }
        }
    }
}
fn leaves(rail: Res<Rail>, mut q: Query<(&Leaf, &mut Transform)>) {
    for (l, mut t) in &mut q {
        let site = &rail.sub.net.stations[l.st].sites[l.site];
        let n = rail.sub.net.lines[site.line].tracks.len();
        let open = (0..n).filter_map(|k| rail.dock(l.st, l.site, k)).filter(|r| r.1 == l.side).map(|r| r.0.door).fold(0.0, f32::max);
        let p = l.base.as_vec3() + l.along * open * 0.93;
        if t.translation != p {
            t.translation = p;
        }
    }
}

/// 열차 칸들을 화면에 놓는다.
#[allow(clippy::type_complexity)]
fn show(mut commands: Commands, o: Res<Origin>, eye: Res<Eye>, rail: Res<Rail>, kit: Option<ResMut<Kit>>, mut depot: ResMut<Depot>, mut meshes: ResMut<Assets<Mesh>>, mut q: Query<(&CarBody, &mut Transform, &mut Visibility), Without<Leaf>>, mut sub: Query<(&mut Transform, &mut MeshTag), (Without<CarBody>, Without<Leaf>)>, kids: Query<&Children>, mut slot: Local<HashMap<(usize, usize, u32, u32), Entity>>) {
    let Some(mut kit) = kit else { return };
    let mut now: HashMap<(usize, usize, u32, u32), &Pose> = default();
    for c in &rail.cars {
        now.insert((c.run.line, c.run.track, c.run.id, c.i), c);
    }
    let gone: Vec<_> = slot.keys().filter(|k| !now.contains_key(*k)).copied().collect();
    for k in gone {
        commands.entity(slot.remove(&k).unwrap()).despawn();
    }
    depot.cars.clear();
    for (k, c) in now {
        let l = &rail.sub.net.lines[k.0];
        let tail = c.i + 1 == l.cars;
        let cab = c.i == 0 || tail;
        let rot = if tail { c.rot * Quat::from_rotation_y(std::f32::consts::PI) } else { c.rot };
        let tag = hue(l.color) | (c.airy as u32) << 16 | 1 << 17;
        let side = l.tracks[k.1].stops[c.run.stop].side;
        let door = if c.run.still { c.run.door } else { 0.0 };
        match slot.get(&k) {
            None => {
                let m = kit.trains.entry(k.0).or_insert_with(|| {
                    let seat = |i: usize| -> ([u8; 3], [u8; 3]) { [([64, 118, 122], [176, 72, 70]), ([60, 92, 130], [176, 72, 70]), ([108, 112, 118], [186, 120, 60])][i % 3] };
                    let (a, b) = seat(k.0);
                    let mut add = |m: seoul_world::mesh::MeshBuf| meshes.add(to_mesh(m).unwrap());
                    let (x, y) = (train::car(l.car, false, a, b), train::car(l.car, true, a, b));
                    CarKit { body: [add(x.body), add(y.body)], glass: [add(x.glass), add(y.glass)], leaf: x.leaf.map(|p| p.map(&mut add)) }
                }).clone();
                let v = cab as usize;
                let mut leaves = [(Entity::PLACEHOLDER, 0.0, 0.0); 4];
                let root = commands.spawn((Transform::from_translation(o.local(c.pos)).with_rotation(rot), Visibility::default())).id();
                commands.entity(root).with_children(|p| {
                    p.spawn((Mesh3d(m.body[v].clone()), MeshMaterial3d(kit.solid.clone()), MeshTag::new(tag), Transform::default()));
                    p.spawn((Mesh3d(m.glass[v].clone()), MeshMaterial3d(kit.glass.clone()), MeshTag::new(tag), Transform::default()));
                    for (n, (sd, dir)) in [(1.0f32, 0usize), (1.0, 1), (-1.0, 0), (-1.0, 1)].into_iter().enumerate() {
                        let turn = if sd > 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(std::f32::consts::PI) };
                        let e = p.spawn((Transform::from_rotation(turn), Visibility::default())).with_children(|p| {
                            p.spawn((Mesh3d(m.leaf[dir][0].clone()), MeshMaterial3d(kit.solid.clone()), MeshTag::new(tag), Transform::default()));
                            p.spawn((Mesh3d(m.leaf[dir][1].clone()), MeshMaterial3d(kit.glass.clone()), MeshTag::new(tag), Transform::default()));
                        }).id();
                        leaves[n] = (e, sd, if dir == 0 { -1.0 } else { 1.0 });
                    }
                });
                commands.entity(root).insert(CarBody { line: k.0, leaves });
                slot.insert(k, root);
            }
            Some(e) => {
                let Ok((b, mut t, mut vis)) = q.get_mut(*e) else { continue };
                debug_assert_eq!(b.line, k.0);
                *t = Transform::from_translation(o.local(c.pos)).with_rotation(rot);
                let far = (c.pos - eye.pos).length() > 3000.0;
                vis.set_if_neq(if far { Visibility::Hidden } else { Visibility::Inherited });
                for (e, sd, dir) in b.leaves {
                    let mine = if tail { -sd } else { sd } == side;
                    if let Ok((mut t, _)) = sub.get_mut(e) {
                        let z = dir * sd * if mine { door * (train::DOOR - 0.02) } else { 0.0 };
                        if t.translation.z != z {
                            t.translation.z = z;
                        }
                    }
                }
                // 굴과 바깥을 오갈 때 빛을 바꾼다
                for k in kids.iter_descendants(*e) {
                    if let Ok((_, mut g)) = sub.get_mut(k) && g.value != tag {
                        g.value = tag;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use seoul_sim::{CityEnv, walk::*};
    use seoul_world::collide::Colliders;
    fn rail(w: &seoul_world::World) -> Rail {
        Rail { sub: Subway::new(w.metro.clone()), cars: vec![], ride: None, here: None, under: 0.0, deep: false, mall: None, docked: default() }
    }
    fn dock(r: &mut Rail, li: usize, ti: usize, t: f64) {
        let net = r.sub.net.clone();
        (r.cars, r.docked) = (vec![], default());
        for run in net.runs(li, ti, t) {
            if run.still {
                r.docked.insert((li, ti, run.stop), run);
            }
            for i in 0..net.lines[li].cars {
                let (pos, rot) = berth(&net.lines[li], &net.lines[li].tracks[ti], run.s, i);
                r.cars.push(Pose { run, i, pos, rot, airy: false });
            }
        }
    }
    /// 몸이 지날 수 있는 길을 찾는다 (35 cm 칸)
    fn find(env: &dyn Env, from: V3, to: V2, y1: f32) -> Option<Vec<V2>> {
        const C: f32 = 0.35;
        let key = |x: i32, z: i32, y: f32| (x, z, (y * 2.0).round() as i32);
        let p = |x: i32, z: i32| [from[0] + x as f32 * C, from[2] + z as f32 * C];
        let mut back: HashMap<(i32, i32, i32), Option<(i32, i32, i32)>> = default();
        let mut open = std::collections::VecDeque::from([(0, 0, from[1])]);
        back.insert(key(0, 0, from[1]), None);
        while let Some((x, z, y)) = open.pop_front() {
            if len(sub(p(x, z), to)) < 0.5 && (y - y1).abs() < 0.3 {
                let (mut v, mut k) = (vec![to], Some(key(x, z, y)));
                while let Some(a) = k {
                    v.push(p(a.0, a.1));
                    k = back[&a];
                }
                v.reverse();
                return Some(v);
            }
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (a, b) = (x + dx, z + dz);
                let q = p(a, b);
                let h = env.ground(q[0], q[1], y + 0.2).y;
                if (h - y).abs() > 0.4 || back.contains_key(&key(a, b, h)) || env.push_out(q[0], q[1], h, HEIGHT, RADIUS).is_some() {
                    continue;
                }
                back.insert(key(a, b, h), Some(key(x, z, y)));
                open.push_back((a, b, h));
            }
        }
        None
    }
    /// 길에서 잠실역 1번 출구로 내려가 개찰구와 계단을 지나 2호선을 타고 강변역에서 내린다.
    #[test]
    fn walk_down_ride_and_get_off() {
        let w = Arc::new(seoul_world::World::load(&assets_dir().join("world")).unwrap());
        let mut col = Colliders::new(w.clone());
        let mut r = rail(&w);
        let net = r.sub.net.clone();
        let st = net.stations.iter().position(|s| s.name == "잠실").unwrap();
        let s = &net.stations[st];
        let li = s.sites[0].line;
        let f = s.flights.iter().find(|f| f.no == "1").unwrap();
        let mouth = sub(f.r.a, mul(f.r.d, LAND));
        let out = sub(mouth, mul(f.r.d, 4.6));
        let g = s.gates.iter().find(|g| (g.0[0] - 15586.1).abs() < 1.0).unwrap();
        let up = s.stairs.iter().filter(|q| (q.y1 - s.y).abs() < 0.1 && q.y0 > 4.0).min_by(|a, b| len(sub(a.b(), g.0)).total_cmp(&len(sub(b.b(), g.0)))).unwrap();
        let foot = up.a;
        let q = &s.sites[0];
        let [u, v] = q.uv(foot);
        let track = (0..2).find(|k| r.sub.stops.get(&(st, 0, *k)).is_some_and(|x| x.1 == v.signum())).unwrap();
        // 가장 가까운 문
        let car = net.lines[li].car;
        let doors: Vec<f32> = (0..10).flat_map(|i| depot::doors(car).into_iter().map(move |d| (i as f32 - 4.5) * 20.0 + d)).collect();
        let d = *doors.iter().min_by(|a, b| (*a - u - 2.0).abs().total_cmp(&(*b - u - 2.0).abs())).unwrap();
        col.ensure(out[0], out[1]);
        let y = w.height(out[0], out[1]);
        let mut me = Walker::new(DVec3::new(out[0] as f64, y as f64, out[1] as f64), 0.0);
        let stop = r.sub.stops[&(st, 0, track)].0;
        let t0 = net.lines[li].tracks[track].when(stop, -20.0);
        let mut at = 0;
        dock(&mut r, li, track, t0);
        let path = {
            for k in 0..8 { col.ensure(out[0] + k as f32 * -12.0, out[1]) }
            let city = CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO };
            find(&Below { city: &city, rail: &r, w: &w }, [out[0], y, out[1]], q.p(d, v.signum() * 5.6), q.floor()).expect("길이 없다")
        };
        for i in 0..60 * 400 {
            col.ensure(me.pos.x as f32, me.pos.z as f32);
            let p = [me.pos.x as f32, me.pos.z as f32];
            let Some(goal) = path.get(at) else { break };
            let v = sub(*goal, p);
            if len(v) < 0.35 {
                at += 1;
                continue;
            }
            let k = norm(v);
            let city = CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO };
            me.step(1.0 / 60.0, &WalkInput { dir: Vec2::new(k[0], k[1]), run: false, jump: false }, &Below { city: &city, rail: &r, w: &w });
            if std::env::var("SAY").is_ok() && i % 20 == 0 { let h = r.sub.hole(p[0], p[1], me.pos.y as f32).map(|h| (h.0, h.1.uv(p[0], p[1]))); println!("{at} {:.2} {:.2} y {:.2} 땅 {:.2} 구멍 {h:?}", p[0], p[1], me.pos.y, w.height(p[0], p[1])); }
            assert!(i < 60 * 390, "{at}번째 길목 {goal:?}에 못 갔다: {:?} 땅 {}", me.pos, w.height(p[0], p[1]));
        }
        assert!((me.pos.y as f32 - q.floor()).abs() < 0.1, "승강장 {:?}", me.pos);
        // 문이 닫혀 있으면 못 들어가고, 열리면 탄다
        let inside = q.p(d, v.signum() * 2.0);
        let mut t = t0;
        let mut boarded = 0.0;
        while t < t0 + 60.0 && r.ride.is_none() {
            t += 1.0 / 60.0;
            let was = r.ride.and_then(|x| r.pose(x.line, x.track, x.id, x.car));
            dock(&mut r, li, track, t);
            let k = norm(sub(inside, [me.pos.x as f32, me.pos.z as f32]));
            let city = CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO };
            me.step(1.0 / 60.0, &WalkInput { dir: Vec2::new(k[0], k[1]), run: false, jump: false }, &Below { city: &city, rail: &r, w: &w });
            assert!((me.pos.y as f32 - q.floor()).abs() < 0.2, "선로로 떨어졌다 {:?} {t}", me.pos - t0);
            board(&mut r, &mut me.pos, was);
            boarded = t - t0;
        }
        let ride = r.ride.expect("타지 못했다");
        assert!(boarded > 21.0 && boarded < 30.0, "{boarded}");
        assert_eq!((ride.line, ride.track), (li, track));
        // 다음 역까지 서서 간다
        let next = (stop + 1) % net.lines[li].tracks[track].stops.len();
        let mut last = me.pos;
        for _ in 0..60 * 260 {
            t += 1.0 / 60.0;
            dock(&mut r, li, track, t);
            let x = r.ride.expect("달리는 열차에서 떨어졌다");
            let p = r.pose(x.line, x.track, x.id, x.car).unwrap();
            me.pos = p.pos + (p.rot * x.at).as_dvec3();
            assert!((me.pos - last).length() < 0.6, "{:?}", me.pos - last);
            last = me.pos;
            // 가운데에 서서 문을 본다
            let goal = p.pos + (p.rot * Vec3::new(0.0, 0.0, *depot::doors(car).iter().min_by(|a, b| (*a - x.at.z).abs().total_cmp(&(*b - x.at.z).abs())).unwrap())).as_dvec3();
            let v = Vec2::new((goal.x - me.pos.x) as f32, (goal.z - me.pos.z) as f32);
            let open = r.docked.get(&(li, track, next)).is_some_and(|k| k.id == x.id && k.door > 0.7);
            let side = net.lines[li].tracks[track].stops[next].side;
            let dir = if open { let k = p.rot * Vec3::X * side; Vec2::new(k.x, k.z) } else if v.length() > 0.1 { v.normalize() } else { Vec2::ZERO };
            let city = CityEnv { col: &col, grip: 1.0, wind: Vec3::ZERO };
            me.step(1.0 / 60.0, &WalkInput { dir, run: false, jump: false }, &Below { city: &city, rail: &r, w: &w });
            if std::env::var("SAY").is_ok() { println!("{t:.2} {:?} {:?} {:?} 문 {}", x.at, inward(&p, me.pos), dir, p.run.door); }
            board(&mut r, &mut me.pos, Some(p));
            if r.ride.is_none() {
                break;
            }
        }
        assert!(r.ride.is_none(), "내리지 못했다");
        let name = &net.lines[li].tracks[track].stops[next].name;
        let k = net.stations.iter().find(|s| &s.name == name).unwrap();
        assert!((me.pos.y as f32 - k.sites[0].floor()).abs() < 0.3, "{name} 승강장 {:?}", me.pos);
    }
}
