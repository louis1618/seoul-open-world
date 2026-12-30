//! 거리의 시민: 보도를 걷고, 신호를 보고 건너고, 다가오는 차를 피한다. 다치지 않는다.
use crate::{traffic::Scene, wrap};
use glam::{Vec2, Vec3};
use seoul_world::{
    collide::{Colliders, Surface},
    net::*,
    props::signal_time,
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
/// 신호가 있는 횡단보도 하나: 이쪽 보도에서 저쪽 보도까지. 중앙분리대로 갈라진 큰길은 두 길을 이어 한 번에 건넌다.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    pub a: Vec3,
    pub b: Vec3,
    /// 횡단보도의 폭 쪽 (길이 뻗은 방향)
    wide: Vec2,
    gate: Gate,
    /// 양 끝에서 이어 걷는 길: 길, 방향, 옆으로 벗어난 거리
    walk: [(EdgeId, bool, f32); 2],
}
/// 차가 멈춘 뒤 건널 수 있는 시간이 남았는지.
pub fn walk_ok(node: u32, axis: u32, time: f64, need: f32) -> bool {
    // 다른 방향의 좌회전 화살표가 켜지기 전에 다 건넌다
    let t = signal_time(node, axis, time);
    t > 53.0 && t + need < 86.0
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
    /// 둘레의 걸을 수 있는 길이 (사람 수를 정한다)
    paved: f32,
    pool_age: f32,
    fresh: bool,
    ways: Vec<Way>,
    /// 큰길에 겹친 좁은 길인지 (한 번 재면 적어 둔다)
    buried: HashMap<EdgeId, bool>,
}
pub const FAR: f32 = 190.0;

/// 골목처럼 걷는 좁은 진입로와 단지 안길
fn lane(e: &NetEdge) -> bool {
    e.k == 7 && !e.bridge && (1.5..3.6).contains(&e.half)
}
fn outside(e: &NetEdge) -> f32 {
    // 보도가 있는 길은 차도 밖, 골목은 길 가장자리
    match e.k {
        9 => 0.0,
        6 | 7 => (e.half - 0.7).max(0.5),
        // 좁은 가게 길은 보도가 1 m 남짓이라 가게 앞으로 바짝 걷는다
        4 | 5 if e.half < 4.0 => e.half + 0.75,
        _ => e.half + 1.6,
    }
}
/// 그 자리에서 옆으로 흩어지는 폭
fn spread(e: &NetEdge) -> f32 {
    match e.k {
        9 => e.half * 0.7,
        6 | 7 => 0.3,
        4 | 5 if e.half < 4.0 => 0.55,
        _ => 1.3,
    }
}
/// 큰길의 차도에 겹쳐 놓인 좁은 길: 사람이 걸으면 차 사이를 걷게 된다
fn buried(net: &Net, e: &NetEdge) -> bool {
    e.k >= 6 && [0.25f32, 0.5, 0.75].iter().filter(|u| {
        let (p, _) = e.at(e.len * **u);
        net.edges.values().filter(|f| f.k <= 3 && !f.tunnel).any(|f| {
            let q = f.pts[0];
            (q[0] - p[0]).hypot(q[2] - p[2]) < f.len + f.half && f.pts.windows(2).any(|q| {
                let (c, _) = seoul_world::util::closest([q[0][0], q[0][2]], [q[1][0], q[1][2]], [p[0], p[2]]);
                (c[0] - p[0]).hypot(c[1] - p[2]) < f.half - 0.5 && (q[0][1] - p[1]).abs() < 2.0
            })
        })
    }).count() >= 2
}
/// 분리된 큰길의 중앙 쪽에는 보도가 없다.
fn no_walk(e: &NetEdge, fwd: bool, lat: f32) -> bool {
    e.oneway && e.k <= 4 && (if fwd { lat } else { -lat }) < 0.0
}
fn place(e: &NetEdge, fwd: bool, s: f32, lat: f32) -> Vec3 {
    let (p, d) = e.along(fwd, s);
    let lat = e.shift(fwd, s, lat);
    Vec3::new(p[0] - d[1] * lat, p[1], p[2] + d[0] * lat)
}

/// 걷는 길이 끝나는 자리: 골목은 큰길 한가운데의 마디까지 이어져 있으므로, 큰길의 가장자리에서 멈춘다
fn mouth(net: &Net, e: &NetEdge, q: usize) -> f32 {
    let t = e.trim[q];
    if e.k <= 5 {
        return t;
    }
    let away = |f: &NetEdge, fw: bool| { let (a, b) = (f.along(fw, 0.0).0, f.along(fw, 12.0f32.min(f.len * 0.5)).0); Vec2::new(b[0] - a[0], b[2] - a[2]).normalize_or_zero() };
    let d = away(e, q == 0);
    let wide = net.nodes.get(&e.node[q]).into_iter().flatten().filter_map(|(id, g)| net.edges.get(id).map(|f| (f, *g))).filter(|(f, _)| f.k <= 5 && !f.tunnel)
        .map(|(f, g)| (f.half + 0.4) / d.perp_dot(away(f, g == 0)).abs().max(0.5)).fold(0.0, f32::max);
    t.max(wide).min(e.len * 0.42)
}

/// 둘레의 횡단보도를 찾는다.
pub fn ways(net: &Net, col: &Colliders, eye: Vec2) -> Vec<Way> {
    // 길 끝마다 신호등 앞의 줄: (길, 끝, 보도 쪽 점, 다른 쪽 점, 보도 쪽 옆거리)
    let mut half: Vec<(EdgeId, &NetEdge, usize, Vec3, Vec3, f32)> = vec![];
    let mut out = vec![];
    let mut ids: Vec<_> = net.edges.iter().filter(|(_, e)| (2..=5).contains(&e.k) && !e.tunnel && !e.bridge && !e.link && (e.sig[0] || e.sig[1])).collect();
    ids.sort_by_key(|q| *q.0);
    // 보도에 올라선 자리. 기둥이나 나무에 걸리면 줄의 폭 안에서 옆으로 비켜서 찾는다
    let clear = |p: Vec3, to: Vec2| {
        for k in 0..8 {
            for side in [0.0, 1.0, -1.0, 1.7, -1.7] {
                let q = p + Vec3::new(to.x, 0.0, to.y) * (k as f32 * 0.5) + Vec3::new(-to.y, 0.0, to.x) * side;
                if col.cover(q.x, q.z) & 32 != 0 { continue }
                let g = col.ground(q.x, q.z, q.y + 0.8);
                if col.push_out(q.x, q.z, g.y, 1.7, 0.3).is_none() { return Some(Vec3::new(q.x, g.y, q.z)) }
            }
        }
        None
    };
    for (id, e) in ids {
        for q in 0..2 {
            // 일방통행 길의 횡단보도는 차가 들어오는 끝에만 그려진다. 나가는 쪽은 맞은편 길의 줄이 이어진다 (tools/zebra.py)
            if !e.sig[q] || e.oneway && q == 0 || e.len < e.trim[0] + e.trim[1] + 6.0 {
                continue;
            }
            let gf = q == 0;
            let s = (e.trim[q] + 3.9).min(e.len * 0.6);
            let split = e.oneway && e.k <= 4;
            let right = if !split || gf { 1.0 } else { -1.0 };
            let off = right * (e.half + 1.0);
            let (p, m) = (place(e, gf, s, off), place(e, gf, s, -off));
            if (flat(p) - eye).length() > FAR + 20.0 {
                continue;
            }
            let d = (flat(p) - flat(m)).normalize_or_zero();
            let gate = Gate { node: e.node[q], axis: e.axis[q], signal: true, len: 0.0 };
            if split {
                half.push((*id, e, q, p, m, off));
            } else if let (Some(a), Some(b)) = (clear(p, d), clear(m, -d)) {
                out.push(Way { a, b, wide: Vec2::new(-d.y, d.x), gate: Gate { len: (a - b).length(), ..gate }, walk: [(*id, gf, off), (*id, gf, -off)] });
            }
        }
    }
    // 갈라진 두 길의 짝: 가운데 끝이 가깝고 보도가 서로 반대쪽에 있다
    let twins: Vec<_> = net.edges.iter().filter(|(_, e)| (2..=4).contains(&e.k) && e.oneway && !e.tunnel && !e.bridge && !e.link).collect();
    for (id, e, q, p, m, off) in half {
        let d = (flat(p) - flat(m)).normalize_or_zero();
        // 가운데를 지나 계속 간 선이 다른 길을 가로지르는 곳
        let mut best: Option<(f32, Way)> = None;
        for (jd, f) in &twins {
            if **jd == id {
                continue;
            }
            for w in f.pts.windows(2) {
                let (a, b) = (Vec2::new(w[0][0], w[0][2]), Vec2::new(w[1][0], w[1][2]));
                let t = (b - a).normalize_or_zero();
                if t.dot(d).abs() > 0.5 {
                    continue;
                }
                let n = t.perp_dot(-d);
                let u = (a - flat(m)).perp_dot(t) / (-d).perp_dot(t);
                let at = flat(m) - d * u;
                let along = (at - a).dot(t);
                if n.abs() < 0.5 || !(-1.0..=b.distance(a) + 1.0).contains(&along) || u < f.half * 0.5 || u > f.half + 22.0 || best.as_ref().is_some_and(|x| x.0 < u) {
                    continue;
                }
                let y = p.y + (w[0][1] - p.y).clamp(-2.0, 2.0);
                let far = Vec3::new(at.x, y, at.y) - Vec3::new(d.x, 0.0, d.y) * (f.half + 1.0);
                let Some((a, b)) = clear(p, d).zip(clear(far, -d)) else { continue };
                // 건넌 뒤에는 길이 난 쪽으로 걷는다: 보도는 달리는 방향의 오른쪽이다
                let gate = Gate { node: e.node[q], axis: e.axis[q], signal: true, len: (a - b).length() };
                best = Some((u, Way { a, b, wide: Vec2::new(-d.y, d.x), gate, walk: [(id, q == 0, off), (**jd, true, f.half + 1.6)] }));
            }
        }
        out.extend(best.map(|b| b.1).filter(|w| w.gate.len < 62.0));
    }
    out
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
                // 사람 눈높이에 서 있는 이(걷는 플레이어)의 코앞을 지나지 않고 돌아간다
                let d = flat(a.pos - sc.eye);
                let l = d.length().max(0.05);
                if l < 2.6 && (0.8..2.4).contains(&(sc.eye.y - a.pos.y)) {
                    f += d / l * (2.6 - l) * 0.55 + Vec2::new(a.yaw.cos(), a.yaw.sin()) * 0.10;
                }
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
        let ways = std::mem::take(&mut self.ways);
        for (c, f) in self.list.iter_mut().zip(push) {
            c.step(dt, net, col, sc, danger, &ways, f, &mut rng);
        }
        self.list.retain(|c| c.pos.is_finite() && c.edge != u32::MAX && Vec2::new(c.pos.x - sc.eye.x, c.pos.z - sc.eye.z).length() < FAR + 25.0 && !(c.astray > 1.2 && ((c.pos - sc.eye).length() > 38.0 || (c.pos - sc.eye).dot(sc.look) < 0.0)) && (c.doing == Doing::Stand || c.doing == Doing::Sit || net.edges.contains_key(&c.edge)));
        self.ways = ways;
        self.rng = Some(rng);
    }
    /// 둘레의 횡단보도 (시험과 사진 자리 고르기에 쓴다)
    pub fn ways(&self) -> &[Way] {
        &self.ways
    }

    #[allow(clippy::too_many_arguments)]
    fn populate(&mut self, dt: f32, net: &Net, col: &Colliders, sc: &Scene, posts: &[Post], rush: f32, rng: &mut Rng) {
        self.pool_age -= dt;
        let eye = Vec2::new(sc.eye.x, sc.eye.z);
        if self.pool_age <= 0.0 {
            self.pool_age = 1.5;
            self.pool.clear();
            self.ways = ways(net, col, eye);
            let mut sum = 0.0;
            self.paved = 0.0;
            let mut ids: Vec<_> = net.edges.iter().filter(|(_, e)| (3..=6).contains(&e.k) || lane(e) || e.k == 9 || (e.k == 2 && !e.bridge)).filter(|(_, e)| !e.tunnel && !e.link && e.len > 10.0).collect();
            ids.sort_by_key(|q| *q.0);
            for (id, e) in ids {
                let (p, _) = e.at(e.len * 0.5);
                let d = (Vec2::new(p[0], p[2]) - eye).length() - e.len * 0.5;
                if d < FAR && !*self.buried.entry(*id).or_insert_with(|| buried(net, e)) {
                    let l = e.len * if e.bridge { 0.15 } else { [0.0, 0.0, 0.7, 1.0, 1.2, 1.0, 0.75, 0.6, 0.0, 0.8][e.k as usize] };
                    self.paved += l;
                    // 골목이 촘촘한 동네에서는 먼 뒷골목보다 눈앞의 길에 사람을 더 둔다
                    sum += l * (1.0 + 2.4 * (1.0 - d.max(0.0) / 80.0).max(0.0));
                    self.pool.push((*id, sum));
                }
            }
        }
        let total = self.pool.last().map_or(0.0, |p| p.1);
        let fresh = std::mem::take(&mut self.fresh) || (self.list.is_empty() && total > 0.0);
        let want = ((self.paved / 7.5 * rush) as usize).min((self.want as f32 * rush.min(1.0)) as usize);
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
            // 열에 넷은 횡단보도에 있다: 신호를 기다리거나 건너는 중이다
            if !self.ways.is_empty() && rng.chance(0.42) {
                let w = self.ways[rng.below(self.ways.len() as u32) as usize];
                if let Some(c) = w.person(net, sc, col, fresh, rng) && !self.list.iter().any(|o| (o.pos - c.pos).length_squared() < 0.2) {
                    self.seq += 1;
                    self.list.push(Ped { id: self.seq, ..c });
                }
                continue;
            }
            let x = rng.f() * total;
            let id = self.pool[self.pool.partition_point(|p| p.1 < x).min(self.pool.len() - 1)].0;
            let Some(e) = net.edges.get(&id) else { continue };
            let (a, b) = (mouth(net, e, 0) + 3.0, e.len - mouth(net, e, 1) - 3.0);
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
            let lat = side * (outside(e) + rng.f() * spread(e));
            if no_walk(e, fwd, lat) {
                continue;
            }
            let mut p = place(e, fwd, s, lat);
            let d = p - sc.eye;
            let l = Vec2::new(d.x, d.z).length();
            let seen = d.normalize_or_zero().dot(sc.look) > 0.4;
            if l > FAR || l < if fresh { 5.0 } else if seen { 95.0 } else { 28.0 } {
                continue;
            }
            let g = col.ground(p.x, p.z, p.y + 0.6);
            if g.surface == Surface::Water || (e.k < 6 && g.surface == Surface::Road) || col.push_out(p.x, p.z, g.y, 1.7, 0.35).is_some() {
                continue;
            }
            p.y = g.y;
            let (_, dir) = e.along(fwd, s);
            self.seq += 1;
            let stand = rng.chance(0.07) && !matches!(e.k, 6 | 7);
            self.list.push(Ped { id: self.seq, look: rng.below(1 << 24), pos: p, yaw: dir[0].atan2(-dir[1]) + if stand { rng.range(-2.0, 2.0) } else { 0.0 }, v: 0.0, doing: if stand { Doing::Stand } else { Doing::Walk }, travel: rng.f() * 2.0, time: rng.f() * 10.0, pace: rng.range(1.05, 1.55), edge: id, fwd, side, lat, s, path: vec![], next: None, flee: 0.0, flee_dir: Vec2::ZERO, astray: 0.0 });
        }
        if self.list.len() > want + 8 && let Some(k) = self.list.iter().position(|c| (c.pos - sc.eye).length() > 60.0 && (c.pos - sc.eye).dot(sc.look) < 0.0) {
            self.list.swap_remove(k);
        }
    }
}

/// 길 옆 보도에서 점 b에 가장 가까운 거리. 갈라진 길의 짝은 교차로가 아닌 가운데에 닿을 수도 있다.
fn snap(q: &NetEdge, fwd: bool, lat: f32, b: Vec3) -> f32 {
    (0..=(q.len / 4.0) as usize).map(|i| i as f32 * 4.0).min_by(|x, y| flat(place(q, fwd, *x, lat)).distance_squared(flat(b)).total_cmp(&flat(place(q, fwd, *y, lat)).distance_squared(flat(b)))).unwrap_or(0.0)
}
impl Way {
    fn person(&self, net: &Net, sc: &Scene, col: &Colliders, fresh: bool, rng: &mut Rng) -> Option<Ped> {
        let back = rng.chance(0.5);
        let (a, b) = if back { (self.b, self.a) } else { (self.a, self.b) };
        let shift = Vec3::new(self.wide.x, 0.0, self.wide.y) * rng.range(-1.8, 1.8);
        let dir = (b - a).normalize_or_zero();
        let need = self.gate.len / 1.5;
        let t = signal_time(self.gate.node, self.gate.axis, sc.time);
        // 이미 건너고 있을 만큼 지났으면 길 위 어딘가에, 아니면 보도 끝에 모여 선다
        let going = (t - 53.0) * 1.35;
        let (pos, doing) = if going > 1.0 && t < 84.0 && rng.chance(0.9) {
            let u = (going - rng.range(0.0, 9.0)).clamp(0.4, self.gate.len - 0.5);
            if (self.gate.len - u) / 1.5 > 87.0 - t {
                return None;
            }
            (a + dir * u, Doing::Cross)
        } else {
            (a - dir * rng.f() * rng.f() * 3.2, Doing::Wait)
        };
        let mut pos = pos + shift;
        let d = pos - sc.eye;
        let l = Vec2::new(d.x, d.z).length();
        let seen = d.normalize_or_zero().dot(sc.look) > 0.4;
        if l > FAR || l < if fresh { 5.0 } else if seen { 95.0 } else { 28.0 } || (!fresh && t + need > 62.0 && doing == Doing::Cross) {
            return None;
        }
        let g = col.ground(pos.x, pos.z, pos.y + 0.8);
        if g.surface == Surface::Water || (doing == Doing::Wait && g.surface == Surface::Road) || col.push_out(pos.x, pos.z, g.y, 1.7, 0.3).is_some() {
            return None;
        }
        pos.y = g.y;
        let (edge, fwd, lat) = self.walk[!back as usize];
        let far = b + shift * 0.9;
        Some(Ped {
            id: 0,
            look: rng.below(1 << 24),
            pos,
            yaw: dir.x.atan2(-dir.z) + rng.range(-0.25, 0.25),
            v: if doing == Doing::Cross { 1.4 } else { 0.0 },
            doing,
            travel: rng.f() * 2.0,
            time: rng.f() * 8.0,
            pace: rng.range(1.15, 1.6),
            edge,
            fwd,
            side: lat.signum(),
            lat,
            s: net.edges.get(&edge).map_or(0.0, |q| snap(q, fwd, lat, b)),
            path: vec![(far, Some(self.gate))],
            next: None,
            flee: 0.0,
            flee_dir: Vec2::ZERO,
            astray: 0.0,
        })
    }
}

/// 두 점 사이에 차도가 없는지.
fn dry(col: &Colliders, a: Vec2, b: Vec2) -> bool {
    let n = (a.distance(b) / 1.0).ceil().max(1.0) as usize;
    (1..=n).filter(|i| { let p = a.lerp(b, *i as f32 / n as f32); col.cover(p.x, p.y) & 32 != 0 }).count() <= 1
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
    fn step(&mut self, dt: f32, net: &Net, col: &Colliders, sc: &Scene, danger: &[Danger], ways: &[Way], push: Vec2, rng: &mut Rng) {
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
            let goal = self.goal(net, col, sc, ways, rng);
            if let Some(g) = goal {
                let d = flat(g) - me;
                want = d.normalize_or_zero();
                speed = if self.doing == Doing::Cross { (self.pace * 1.18).max(1.5) } else { self.pace };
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
    fn goal(&mut self, net: &Net, col: &Colliders, sc: &Scene, ways: &[Way], rng: &mut Rng) -> Option<Vec3> {
        let Some(e) = net.edges.get(&self.edge) else {
            self.edge = u32::MAX;
            return None;
        };
        for _ in 0..3 {
            if let Some((p, gate)) = self.path.first().copied() {
                if let Some(g) = gate && self.doing != Doing::Cross {
                    // 차를 피하느라 멈칫했어도 이미 차도에 들어섰으면 마저 건넌다
                    let ok = if col.cover(self.pos.x, self.pos.z) & 32 != 0 {
                        true
                    } else if g.signal {
                        walk_ok(g.node, g.axis, sc.time, g.len / 1.5)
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
                    self.s = mouth(net, q, !nf as usize) + 2.0;
                    return Some(place(q, nf, self.s + 1.5, lat));
                }
                continue;
            }
            // 길을 따라 걷는다
            let end = e.len - mouth(net, e, self.fwd as usize) - 2.0;
            // 실제 위치를 길에 비춰 본다
            let (p, d) = e.along(self.fwd, self.s);
            let ds = (self.pos.x - p[0]) * d[0] + (self.pos.z - p[2]) * d[1];
            self.s = (self.s + ds.clamp(-2.0, 3.0)).clamp(0.0, e.len);
            if self.s < end {
                self.doing = Doing::Walk;
                // 모퉁이가 차도에 물린 곳에서는 건물 쪽으로 돌아 걷는다
                let to = |k: f32| place(e, self.fwd, self.s + 2.2, self.lat + self.lat.signum() * k);
                let dry = |p: &Vec3| e.k > 5 || col.cover(p.x, p.z) & 32 == 0;
                return Some((0..8).map(|k| to(k as f32)).find(dry).unwrap_or(to(0.0)));
            }
            self.turn(net, col, e, ways, rng);
        }
        None
    }

    /// 모퉁이에서 다음 길을 고른다. 차도를 건너야 하면 횡단보도로 간다.
    fn turn(&mut self, net: &Net, col: &Colliders, e: &NetEdge, ways: &[Way], rng: &mut Rng) {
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
        // 가까운 횡단보도로 건너가는 사람이 절반을 넘는다
        let near: Vec<(&Way, bool)> = ways.iter().flat_map(|w| [(w, false), (w, true)]).filter(|(w, back)| { let a = flat(if *back { w.b } else { w.a }); a.distance(me) < 18.0 && !roads.iter().any(|r| cut(me, a, r.2, r.3)) && dry(col, me, a) }).collect();
        if !near.is_empty() && rng.chance(0.58) {
            let (w, back) = near[rng.below(near.len() as u32) as usize];
            let (a, b) = if back { (w.b, w.a) } else { (w.a, w.b) };
            let shift = Vec3::new(w.wide.x, 0.0, w.wide.y) * rng.range(-1.8, 1.8);
            let hold = (a - b).normalize_or_zero() * rng.f() * 1.6;
            let (id, fwd, lat) = w.walk[!back as usize];
            if let Some(q) = net.edges.get(&id) {
                let s = snap(q, fwd, lat, b);
                self.path = vec![(a + shift + hold, None), (b + shift * 0.9, Some(w.gate))];
                self.next = None;
                (self.edge, self.fwd, self.side, self.lat, self.s) = (id, fwd, lat.signum(), lat, s);
                return;
            }
        }
        let mut best: Vec<(f32, (EdgeId, bool, f32, f32), Vec<(Vec3, Option<Gate>)>)> = vec![];
        for (id, q) in inc {
            let Some(f) = net.edges.get(id) else { continue };
            if !((2..=6).contains(&f.k) || lane(f) || f.k == 9) || f.tunnel || f.link || f.len < f.trim[0] + f.trim[1] + 5.0 || buried(net, f) {
                continue;
            }
            let fw = *q == 0;
            for side in [1.0f32, -1.0] {
                if *id == self.edge && (fw != self.fwd) && side == -self.side {
                    continue; // 온 길을 그대로 되돌아가지는 않는다
                }
                let lat = side * (outside(f) + rng.f() * spread(f) * 0.9);
                let p = place(f, fw, mouth(net, f, !fw as usize) + 2.0, lat);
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
                    let along = if g.k <= 5 { g.trim[*gq as usize] + 3.9 } else { mouth(net, g, *gq as usize) + 1.0 };
                    let off = g.half + if g.k == 6 || g.k == 7 { 0.4 } else { 1.0 };
                    let (a, b) = (place(g, gf, along.min(g.len * 0.6), off), place(g, gf, along.min(g.len * 0.6), -off));
                    let (near, far) = if (flat(a) - me).length() < (flat(b) - me).length() { (a, b) } else { (b, a) };
                    let sig = g.sig[*gq as usize];
                    if (flat(near) - me).length() > 30.0 || (g.k <= 3 && !sig) || g.bridge {
                        continue;
                    }
                    path.push((near, None));
                    path.push((far, Some(Gate { node, axis: g.axis[*gq as usize], signal: sig, len: off * 2.0 })));
                    w = 0.9;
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
        self.s = mouth(net, e, !self.fwd as usize) + 2.5;
    }
    /// 앞으로 지날 자리
    pub fn path(&self) -> Option<Vec3> {
        self.path.first().map(|p| p.0)
    }
    pub fn vel(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos()) * self.v
    }
}
