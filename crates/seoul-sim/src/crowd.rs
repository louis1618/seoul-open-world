//! 거리의 시민: 보도를 걷고, 신호를 보고 건너고, 다가오는 차를 피한다. 다치지 않는다.
use crate::{traffic::Scene, wrap};
use glam::{Vec2, Vec3};
use seoul_world::{
    collide::{Colliders, Surface},
    net::*,
    props::{CYCLE, signal_phase},
    util::Rng,
};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Doing {
    Walk,
    /// 신호를 기다린다
    Wait,
    Cross,
    /// 비켜서는 중
    Dodge,
    /// 제자리: 버스를 기다리거나 휴대폰을 본다
    Stand,
    Sit,
}
#[derive(Clone, Debug)]
pub struct Ped {
    pub id: u32,
    /// 모습 뽑기용 난수
    pub look: u32,
    pub pos: Vec3,
    pub yaw: f32,
    pub v: f32,
    pub doing: Doing,
    /// 걸은 거리 (동작 맞춤)
    pub travel: f32,
    /// 이 상태로 지낸 시간
    pub time: f32,
    pace: f32,
    edge: EdgeId,
    fwd: bool,
    /// 걷는 방향의 오른쪽 +1, 왼쪽 -1
    side: f32,
    lat: f32,
    s: f32,
    path: Vec<(Vec3, Option<Gate>)>,
    next: Option<(EdgeId, bool, f32, f32)>,
    flee: f32,
    flee_dir: Vec2,
    /// 건너는 중도 아닌데 차도 위에 있은 시간
    astray: f32,
}
/// 이 신호에서 차가 멈춘 동안만 건넌다.
#[derive(Clone, Copy, Debug)]
struct Gate {
    node: u32,
    axis: u32,
    signal: bool,
    /// 건너는 거리
    len: f32,
}
/// 차가 멈춘 뒤 건널 수 있는 시간이 남았는지.
pub fn walk_ok(node: u32, axis: u32, time: f64, need: f32) -> bool {
    let t = (time as f32 / CYCLE + signal_phase(node) + 0.5 * axis as f32).rem_euclid(1.0) * CYCLE;
    t > 31.0 && t + need < 62.5
}

/// 움직이는 차 (피할 대상).
#[derive(Clone, Copy, Debug)]
pub struct Danger {
    pub pos: Vec3,
    pub vel: Vec3,
    pub half_len: f32,
    pub half_wid: f32,
    pub yaw: f32,
}
/// 제자리에 있는 사람들의 자리.
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub pos: Vec3,
    pub yaw: f32,
    pub sit: bool,
}

#[derive(Default)]
pub struct Crowd {
    pub list: Vec<Ped>,
    pub want: usize,
    seq: u32,
    rng: Option<Rng>,
    pool: Vec<(EdgeId, f32)>,
    pool_age: f32,
    fresh: bool,
}
pub const FAR: f32 = 150.0;

fn outside(e: &NetEdge) -> f32 {
    // 보도가 있는 길은 차도 밖, 골목은 길 가장자리
    match e.k {
        9 => 0.0,
        6 => (e.half - 0.7).max(0.5),
        _ => e.half + 1.6,
    }
}
/// 분리된 큰길의 중앙 쪽에는 보도가 없다.
fn no_walk(e: &NetEdge, fwd: bool, lat: f32) -> bool {
    e.oneway && e.k <= 4 && (if fwd { lat } else { -lat }) < 0.0
}
fn place(e: &NetEdge, fwd: bool, s: f32, lat: f32) -> Vec3 {
    let (p, d) = e.along(fwd, s);
    Vec3::new(p[0] - d[1] * lat, p[1], p[2] + d[0] * lat)
}

impl Crowd {
    pub fn reset(&mut self) {
        self.list.clear();
        self.pool_age = 0.0;
        self.fresh = true;
    }
    /// rush: 유동 인구 배수 (시간대·날씨), posts: 버스 정류장 같은 자리
    pub fn step(&mut self, dt: f32, net: &Net, col: &Colliders, sc: &Scene, danger: &[Danger], posts: &[Post], rush: f32) {
        let mut rng = self.rng.take().unwrap_or_else(|| Rng::new(11));
        let dt = dt.min(0.1);
        self.populate(dt, net, col, sc, posts, rush, &mut rng);
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        let key = |p: Vec3| ((p.x / 2.0).floor() as i32, (p.z / 2.0).floor() as i32);
        for (i, c) in self.list.iter().enumerate() {
            grid.entry(key(c.pos)).or_default().push(i);
        }
        let push: Vec<Vec2> = (0..self.list.len())
            .map(|i| {
                let a = &self.list[i];
                let k = key(a.pos);
                let mut f = Vec2::ZERO;
                for q in -1..=1 {
                    for p in -1..=1 {
                        for &j in grid.get(&(k.0 + p, k.1 + q)).map_or(&[][..], |v| v) {
                            if i != j {
                                let d = Vec2::new(a.pos.x - self.list[j].pos.x, a.pos.z - self.list[j].pos.z);
                                let l = d.length().max(0.05);
                                if l < 0.9 {
                                    // 살짝 오른쪽으로 비켜서 마주 오는 사람을 지나친다
                                    f += d / l * (0.9 - l) + Vec2::new(a.yaw.cos(), a.yaw.sin()) * 0.12;
                                }
                            }
                        }
                    }
                }
                f
            })
            .collect();
        for (c, f) in self.list.iter_mut().zip(push) {
            c.step(dt, net, col, sc, danger, f, &mut rng);
        }
        self.list.retain(|c| c.pos.is_finite() && c.edge != u32::MAX && Vec2::new(c.pos.x - sc.eye.x, c.pos.z - sc.eye.z).length() < FAR + 25.0 && !(c.astray > 1.2 && ((c.pos - sc.eye).length() > 38.0 || (c.pos - sc.eye).dot(sc.look) < 0.0)) && (c.doing == Doing::Stand || c.doing == Doing::Sit || net.edges.contains_key(&c.edge)));
        self.rng = Some(rng);
    }

    #[allow(clippy::too_many_arguments)]
    fn populate(&mut self, dt: f32, net: &Net, col: &Colliders, sc: &Scene, posts: &[Post], rush: f32, rng: &mut Rng) {
        self.pool_age -= dt;
        let eye = Vec2::new(sc.eye.x, sc.eye.z);
        if self.pool_age <= 0.0 {
            self.pool_age = 1.5;
            self.pool.clear();
            let mut sum = 0.0;
            let mut ids: Vec<_> = net.edges.iter().filter(|(_, e)| (3..=6).contains(&e.k) || e.k == 9 || (e.k == 2 && !e.bridge)).filter(|(_, e)| !e.tunnel && !e.link && e.len > 10.0).collect();
            ids.sort_by_key(|q| *q.0);
            for (id, e) in ids {
                let (p, _) = e.at(e.len * 0.5);
                let d = (Vec2::new(p[0], p[2]) - eye).length() - e.len * 0.5;
                if d < FAR {
                    sum += e.len * if e.bridge { 0.15 } else { [0.0, 0.0, 0.7, 1.0, 1.2, 1.0, 0.75, 0.0, 0.0, 0.8][e.k as usize] };
                    self.pool.push((*id, sum));
                }
            }
        }
        let total = self.pool.last().map_or(0.0, |p| p.1);
        let fresh = std::mem::take(&mut self.fresh) || (self.list.is_empty() && total > 0.0);
        let want = ((total / 11.0 * rush) as usize).min((self.want as f32 * rush.min(1.0)) as usize);
        // 자리에 있는 사람
        for (n, p) in posts.iter().enumerate() {
            let d = p.pos - sc.eye;
            let l = Vec2::new(d.x, d.z).length();
            if l > FAR || (!fresh && l < 45.0) || self.list.iter().any(|c| (c.pos - p.pos).length_squared() < 0.25) || (n as f32 * 0.618 + 0.13).fract() > rush * 1.1 {
                continue;
            }
            self.seq += 1;
            let look = (n as u32).wrapping_mul(2_654_435_761) >> 8;
            self.list.push(Ped { id: self.seq, look, pos: p.pos, yaw: p.yaw, v: 0.0, doing: if p.sit { Doing::Sit } else { Doing::Stand }, travel: 0.0, time: rng.f() * 20.0, pace: 1.2, edge: 0, fwd: true, side: 1.0, lat: 0.0, s: 0.0, path: vec![], next: None, flee: 0.0, flee_dir: Vec2::ZERO, astray: 0.0 });
        }
        if self.pool.is_empty() {
            self.fresh = fresh;
            return;
        }
        for _ in 0..if fresh { want * 4 } else { 3 } {
            if self.list.len() >= want {
                break;
            }
            let x = rng.f() * total;
            let id = self.pool[self.pool.partition_point(|p| p.1 < x).min(self.pool.len() - 1)].0;
            let Some(e) = net.edges.get(&id) else { continue };
            let (a, b) = (e.trim[0] + 3.0, e.len - e.trim[1] - 3.0);
            if b < a {
                continue;
            }
            // 사람은 횡단보도가 있는 길 끝에 모인다: 셋 중 하나는 가까운 네거리로 가는 길이다
            let (s, fwd) = if e.k <= 4 && rng.chance(0.38) {
                let u = rng.f() * rng.f() * (b - a).min(60.0);
                if rng.chance(0.5) { (a + u, false) } else { (b - u, true) }
            } else {
                (rng.range(a, b), rng.chance(0.5))
            };
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let lat = side * (outside(e) + rng.f() * if e.k == 9 { e.half * 0.7 } else if e.k == 6 { 0.3 } else { 1.3 });
            if no_walk(e, fwd, lat) {
                continue;
            }
            let mut p = place(e, fwd, s, lat);
            let d = p - sc.eye;
            let l = Vec2::new(d.x, d.z).length();
            let seen = d.normalize_or_zero().dot(sc.look) > 0.4;
            if l > FAR || l < if fresh { 3.0 } else if seen { 95.0 } else { 28.0 } {
                continue;
            }
            let g = col.ground(p.x, p.z, p.y + 0.6);
            if g.surface == Surface::Water || (e.k != 6 && e.k != 9 && g.surface == Surface::Road) || col.push_out(p.x, p.z, g.y, 1.7, 0.35).is_some() {
                continue;
            }
            p.y = g.y;
            let (_, dir) = e.along(fwd, s);
            self.seq += 1;
            let stand = rng.chance(0.07) && e.k != 6;
            self.list.push(Ped { id: self.seq, look: rng.below(1 << 24), pos: p, yaw: dir[0].atan2(-dir[1]) + if stand { rng.range(-2.0, 2.0) } else { 0.0 }, v: 0.0, doing: if stand { Doing::Stand } else { Doing::Walk }, travel: rng.f() * 2.0, time: rng.f() * 10.0, pace: rng.range(1.05, 1.55), edge: id, fwd, side, lat, s, path: vec![], next: None, flee: 0.0, flee_dir: Vec2::ZERO, astray: 0.0 });
        }
        if self.list.len() > want + 8 && let Some(k) = self.list.iter().position(|c| (c.pos - sc.eye).length() > 60.0 && (c.pos - sc.eye).dot(sc.look) < 0.0) {
            self.list.swap_remove(k);
        }
    }
}

fn cut(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let s = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0
}
fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

impl Ped {
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, dt: f32, net: &Net, col: &Colliders, sc: &Scene, danger: &[Danger], push: Vec2, rng: &mut Rng) {
        self.time += dt;
        let old = self.doing;
        let me = flat(self.pos);
        // 다가오는 차: 1.6초 안에 스치면 옆으로 물러선다
        let mut squeeze = Vec2::ZERO;
        for d in danger {
            let rel = me - flat(d.pos);
            if rel.length_squared() > 40.0 * 40.0 || (d.pos.y - self.pos.y).abs() > 3.0 {
                continue;
            }
            let f = Vec2::new(d.yaw.sin(), -d.yaw.cos());
            let r = Vec2::new(-f.y, f.x);
            let (al, sd) = (rel.dot(f), rel.dot(r));
            let sp = flat(d.vel).dot(f);
            let (hl, hw) = (d.half_len + 0.35, d.half_wid + 0.35);
            if al.abs() < hl && sd.abs() < hw {
                // 차체에 닿기 전에 밀려나듯 비켜난다
                squeeze += r * sd.signum() * (hw - sd.abs());
                self.flee = 1.2;
                self.flee_dir = r * sd.signum();
            } else if sp.abs() > 2.5 && al * sp.signum() > 0.0 && al.abs() < hl + sp.abs() * 1.6 && sd.abs() < hw + 0.7 {
                self.flee = 0.7;
                self.flee_dir = (r * if sd == 0.0 { 1.0 } else { sd.signum() } + f * sp.signum() * 0.15).normalize();
            }
        }
        if squeeze != Vec2::ZERO {
            let squeeze = squeeze.clamp_length_max(12.0 * dt);
            self.pos.x += squeeze.x;
            self.pos.z += squeeze.y;
        }
        let mut want = Vec2::ZERO;
        let mut speed = 0.0;
        if self.flee > 0.0 {
            self.flee -= dt;
            want = self.flee_dir;
            speed = 3.4;
            self.doing = Doing::Dodge;
        } else if matches!(self.doing, Doing::Stand | Doing::Sit) {
        } else {
            if self.doing == Doing::Dodge {
                self.doing = Doing::Walk;
            }
            let goal = self.goal(net, col, sc, rng);
            if let Some(g) = goal {
                let d = flat(g) - me;
                want = d.normalize_or_zero();
                speed = self.pace * if self.doing == Doing::Cross { 1.18 } else { 1.0 };
            } else if self.edge == u32::MAX {
                return;
            }
        }
        if speed > 0.0 {
            let w = (want + push * 1.4).normalize_or(want);
            let t = w.x.atan2(-w.y);
            self.yaw = wrap(self.yaw + wrap(t - self.yaw) * (1.0 - (-dt * if self.doing == Doing::Dodge { 12.0 } else { 5.0 }).exp()));
        }
        self.v += (speed - self.v) * (dt * if self.doing == Doing::Dodge { 9.0 } else { 4.0 }).min(1.0);
        let f = Vec2::new(self.yaw.sin(), -self.yaw.cos());
        let mut m = f * self.v * dt;
        if self.v < 0.2 && matches!(self.doing, Doing::Wait) {
            m += push * dt * 0.8;
        }
        let from = self.pos;
        self.pos.x += m.x;
        self.pos.z += m.y;
        if self.doing != Doing::Sit {
            if let Some(d) = col.push_out(self.pos.x, self.pos.z, self.pos.y, 1.7, 0.28) {
                self.pos.x += d[0];
                self.pos.z += d[1];
            }
            let g = col.ground(self.pos.x, self.pos.z, self.pos.y + 0.6);
            let lost = g.surface == Surface::Road && self.doing == Doing::Walk && net.edges.get(&self.edge).is_some_and(|e| e.k <= 5);
            self.astray = if lost { self.astray + dt } else { 0.0 };
            if g.surface == Surface::Water || (g.y - self.pos.y).abs() > 2.5 {
                self.pos = from;
                self.doing = Doing::Stand;
            } else {
                self.pos.y += (g.y - self.pos.y).clamp(-3.0 * dt, 3.0 * dt);
            }
        }
        self.travel += (flat(self.pos) - flat(from)).length();
        if old != self.doing {
            self.time = 0.0;
        }
    }

    /// 지금 향할 곳. None이면 멈춰 있는다.
    fn goal(&mut self, net: &Net, col: &Colliders, sc: &Scene, rng: &mut Rng) -> Option<Vec3> {
        let Some(e) = net.edges.get(&self.edge) else {
            self.edge = u32::MAX;
            return None;
        };
        for _ in 0..3 {
            if let Some((p, gate)) = self.path.first().copied() {
                if let Some(g) = gate && self.doing != Doing::Cross {
                    let ok = if g.signal {
                        walk_ok(g.node, g.axis, sc.time, g.len / 1.3)
                    } else {
                        // 신호가 없으면 차가 없을 때 건넌다
                        let m = flat(self.pos);
                        !sc.blockers.iter().any(|b| b.radius > 0.6 && (flat(b.pos) - m).length() < 6.0 + flat(b.vel).length() * 2.6 && flat(b.vel).length() > 1.0) || self.time > 12.0
                    };
                    if !ok {
                        self.doing = Doing::Wait;
                        // 건널 쪽을 바라본다
                        let d = flat(p) - flat(self.pos);
                        self.yaw = wrap(self.yaw + wrap(d.x.atan2(-d.y) - self.yaw) * 0.06);
                        return None;
                    }
                    self.doing = Doing::Cross;
                }
                if (flat(p) - flat(self.pos)).length() > 0.7 {
                    return Some(p);
                }
                self.path.remove(0);
                self.doing = Doing::Walk;
                if self.path.is_empty() && let Some((ne, nf, side, lat)) = self.next.take() {
                    (self.edge, self.fwd, self.side, self.lat) = (ne, nf, side, lat);
                    let Some(q) = net.edges.get(&ne) else { return None };
                    self.s = q.trim[!nf as usize] + 2.0;
                    return Some(place(q, nf, self.s + 1.5, lat));
                }
                continue;
            }
            // 길을 따라 걷는다
            let end = e.len - e.trim[self.fwd as usize] - 2.0;
            // 실제 위치를 길에 비춰 본다
            let (p, d) = e.along(self.fwd, self.s);
            let ds = (self.pos.x - p[0]) * d[0] + (self.pos.z - p[2]) * d[1];
            self.s = (self.s + ds.clamp(-2.0, 3.0)).clamp(0.0, e.len);
            if self.s < end {
                self.doing = Doing::Walk;
                return Some(place(e, self.fwd, self.s + 2.2, self.lat));
            }
            self.turn(net, col, e, rng);
        }
        None
    }

    /// 모퉁이에서 다음 길을 고른다. 차도를 건너야 하면 횡단보도로 간다.
    fn turn(&mut self, net: &Net, col: &Colliders, e: &NetEdge, rng: &mut Rng) {
        let end = self.fwd as usize;
        let node = e.node[end];
        let Some(inc) = net.nodes.get(&node) else {
            self.edge = u32::MAX;
            return;
        };
        let me = flat(self.pos);
        let roads: Vec<(&NetEdge, u8, Vec2, Vec2)> = inc
            .iter()
            .filter_map(|(id, q)| net.edges.get(id).filter(|f| f.k <= 7).map(|f| {
                let fw = *q == 0;
                let (a, _) = f.along(fw, 0.0);
                let (b, _) = f.along(fw, (f.trim[*q as usize] + 14.0).min(f.len));
                (f, *q, Vec2::new(a[0], a[2]), Vec2::new(b[0], b[2]))
            }))
            .collect();
        let mut best: Vec<(f32, (EdgeId, bool, f32, f32), Vec<(Vec3, Option<Gate>)>)> = vec![];
        for (id, q) in inc {
            let Some(f) = net.edges.get(id) else { continue };
            if !((2..=6).contains(&f.k) || f.k == 9) || f.tunnel || f.link || f.len < f.trim[0] + f.trim[1] + 5.0 {
                continue;
            }
            let fw = *q == 0;
            for side in [1.0f32, -1.0] {
                if *id == self.edge && (fw != self.fwd) && side == -self.side {
                    continue; // 온 길을 그대로 되돌아가지는 않는다
                }
                let lat = side * (outside(f) + rng.f() * if f.k == 9 { f.half * 0.6 } else if f.k == 6 { 0.3 } else { 1.2 });
                let p = place(f, fw, f.trim[!fw as usize] + 2.0, lat);
                if no_walk(f, fw, lat) || (f.k <= 5 && col.cover(p.x, p.z) & 32 != 0) {
                    continue;
                }
                let crossed: Vec<_> = roads.iter().filter(|r| cut(me, flat(p), r.2, r.3)).collect();
                let l = (flat(p) - me).length();
                if crossed.len() > 1 || l > 70.0 {
                    continue;
                }
                let mut path = vec![];
                let mut w = 1.0;
                if let Some((g, gq, ..)) = crossed.first() {
                    // 횡단보도 가운데로 가서 건넌다
                    let gf = *gq == 0;
                    let along = if g.k <= 5 { g.trim[*gq as usize] + 3.9 } else { g.trim[*gq as usize] + 1.0 };
                    let off = g.half + if g.k == 6 { 0.4 } else { 1.0 };
                    let (a, b) = (place(g, gf, along.min(g.len * 0.6), off), place(g, gf, along.min(g.len * 0.6), -off));
                    let (near, far) = if (flat(a) - me).length() < (flat(b) - me).length() { (a, b) } else { (b, a) };
                    let sig = g.sig[*gq as usize];
                    if (flat(near) - me).length() > 30.0 || (g.k <= 3 && !sig) || g.bridge {
                        continue;
                    }
                    path.push((near, None));
                    path.push((far, Some(Gate { node, axis: g.axis[*gq as usize], signal: sig, len: off * 2.0 })));
                    w = 0.55;
                }
                path.push((p, None));
                best.push((w * if f.k == 9 { 0.8 } else { 1.0 }, (*id, fw, side, lat), path));
            }
        }
        let sum: f32 = best.iter().map(|b| b.0).sum();
        let mut x = rng.f() * sum;
        for (w, n, path) in best {
            x -= w;
            if x <= 0.0 {
                self.next = Some(n);
                self.path = path;
                return;
            }
        }
        // 막다른 곳이면 뒤로 돌아선다
        self.fwd = !self.fwd;
        self.side = -self.side;
        self.lat = -self.lat;
        self.s = e.trim[!self.fwd as usize] + 2.5;
    }
    pub fn vel(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos()) * self.v
    }
}
