//! 도로 위의 다른 차들: 차간 거리, 신호, 차로 변경, 양보. 부딪히면 밀려났다가 비상등을 켠다.
use crate::wrap;
use glam::{Vec2, Vec3};
use seoul_world::{net::*, props::signal_state, util::Rng};
use std::collections::HashMap;

/// 차 종류. 화면 모델과 순서를 맞춘다.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Sedan,
    Suv,
    Mini,
    Taxi,
    Van,
    Truck,
    Bus,
    Bike,
    Sport,
}
impl Kind {
    pub const ALL: [Kind; 9] = [Kind::Sedan, Kind::Suv, Kind::Mini, Kind::Taxi, Kind::Van, Kind::Truck, Kind::Bus, Kind::Bike, Kind::Sport];
    /// 반길이, 반너비
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Sedan | Kind::Taxi => (2.42, 0.94),
            Kind::Suv => (2.33, 0.95),
            Kind::Mini => (1.80, 0.80),
            Kind::Van => (2.60, 0.97),
            Kind::Truck => (2.47, 0.88),
            Kind::Bus => (5.45, 1.25),
            Kind::Bike => (0.90, 0.40),
            Kind::Sport => (2.26, 0.97),
        }
    }
    pub fn mass(self) -> f32 {
        match self {
            Kind::Bus => 11_000.0,
            Kind::Bike => 230.0,
            Kind::Truck | Kind::Van => 2200.0,
            _ => 1600.0,
        }
    }
}

/// 교차로 안에서 따라가는 곡선.
#[derive(Clone, Copy, Debug)]
struct Curve {
    p: [Vec3; 4],
    len: f32,
}
impl Curve {
    fn at(&self, u: f32) -> Vec3 {
        let v = 1.0 - u;
        self.p[0] * (v * v * v) + self.p[1] * (3.0 * v * v * u) + self.p[2] * (3.0 * v * u * u) + self.p[3] * (u * u * u)
    }
}
#[derive(Clone, Debug)]
pub struct Vehicle {
    pub id: u32,
    pub kind: Kind,
    /// 색 뽑기용 난수
    pub look: u32,
    edge: EdgeId,
    fwd: bool,
    pub lane: u32,
    /// 도로에서의 거리. 교차로 곡선 위라면 곡선에서의 거리
    s: f32,
    next: Option<(EdgeId, bool)>,
    curve: Option<Curve>,
    lat: f32,
    pub v: f32,
    acc: f32,
    /// 앞바퀴 축과 뒷바퀴 축의 위치
    front: Vec3,
    rear: Vec3,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// 옆으로 기운 길에서 차가 기우는 각 (오른쪽이 들리면 양수)
    pub roll: f32,
    pub brake: bool,
    /// -1 왼쪽 0 끔 1 오른쪽 2 비상등
    pub blink: i8,
    /// 부딪혀 밀려난 만큼
    shove: Vec3,
    shove_v: Vec3,
    spin: f32,
    spin_v: f32,
    hurt: f32,
    wait: f32,
    factor: f32,
    swap: f32,
    /// 멈춰 선 것을 돌아가려고 옆으로 비킨 거리
    side: f32,
    side_to: f32,
    pub horn: bool,
    /// 길을 터 주려고 뒤로 물러나는 남은 시간 (음수면 다시 물러나기 전 쉬는 시간)
    back: f32,
    /// 정지선을 넘는 순간 빨간불이었는지
    pub ran: bool,
    before: bool,
}
/// 교통이 피해야 하는 것 (플레이어의 차, 사람).
#[derive(Clone, Copy, Debug)]
pub struct Blocker {
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
}
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub time: f64,
    pub eye: Vec3,
    pub look: Vec3,
    /// 노면 접지 배수
    pub grip: f32,
    pub hour: f32,
    pub blockers: &'a [Blocker],
}

#[derive(Default)]
pub struct Traffic {
    pub list: Vec<Vehicle>,
    pub want: usize,
    seq: u32,
    rng: Option<Rng>,
    pool: Vec<(EdgeId, f32)>,
    pool_age: f32,
    fresh: bool,
}
pub const NEAR: f32 = 70.0;
pub const FAR: f32 = 430.0;
type Lanes = HashMap<(EdgeId, bool, u32), Vec<(f32, usize)>>;

fn v3(p: [f32; 3]) -> Vec3 {
    Vec3::from(p)
}
fn right(d: [f32; 2]) -> Vec3 {
    Vec3::new(-d[1], 0.0, d[0])
}
fn spot(e: &NetEdge, fwd: bool, s: f32, lat: f32) -> Vec3 {
    let (p, d) = e.along(fwd, s);
    let lat = e.shift(fwd, s, lat);
    v3(p) + right(d) * lat + Vec3::Y * e.tilt(fwd, s, lat).0
}
fn leave(e: &NetEdge, fwd: bool) -> f32 {
    e.trim[fwd as usize]
}
fn enter(e: &NetEdge, fwd: bool) -> f32 {
    e.trim[!fwd as usize]
}

impl Traffic {
    /// 멀리 옮겨 갔을 때: 모두 지우고 새로 채운다.
    pub fn reset(&mut self) {
        self.list.clear();
        self.pool_age = 0.0;
        self.fresh = true;
    }
    pub fn step(&mut self, dt: f32, net: &Net, sc: &Scene) {
        let mut rng = self.rng.take().unwrap_or_else(|| Rng::new(7));
        let dt = dt.min(0.1);
        self.populate(dt, net, sc, &mut rng);
        let mut lanes: Lanes = HashMap::with_capacity(self.list.len());
        for (i, c) in self.list.iter().enumerate() {
            match (&c.curve, c.next) {
                // 교차로를 건너는 차는 들어갈 도로의 맨 뒤에 선 것으로 본다
                (Some(k), Some((e, f))) => lanes.entry((e, f, c.lane)).or_default().push((net.edges.get(&e).map_or(0.0, |q| enter(q, f)) - (k.len - c.s), i)),
                _ => lanes.entry((c.edge, c.fwd, c.lane)).or_default().push((c.s, i)),
            }
        }
        for l in lanes.values_mut() {
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, c) in self.list.iter().enumerate() {
            grid.entry(((c.pos.x / 16.0).floor() as i32, (c.pos.z / 16.0).floor() as i32)).or_default().push(i);
        }
        let plans: Vec<(f32, i8, bool, f32)> = (0..self.list.len()).map(|i| self.plan(i, net, sc, &lanes, &grid)).collect();
        // 플레이어와 마주 보고 막혔는지, 뒤가 비었는지
        let (mut jam, mut rear) = (vec![false; self.list.len()], vec![false; self.list.len()]);
        for (i, c) in self.list.iter().enumerate().filter(|(_, c)| c.wait > 5.0) {
            let f = Vec3::new(c.yaw.sin(), 0.0, -c.yaw.cos());
            let (h, w) = c.kind.size();
            jam[i] = sc.blockers.iter().any(|b| { let d = b.pos - c.pos; b.radius > 0.6 && b.vel.length() < 1.0 && d.y.abs() < 3.0 && d.dot(f) > 0.0 && d.dot(f) < h + b.radius + 4.5 && (d - f * d.dot(f)).with_y(0.0).length() < w + b.radius + 1.2 });
            rear[i] = !self.list.iter().any(|o| { let d = o.pos - c.pos; o.id != c.id && d.y.abs() < 3.0 && d.dot(f) < 0.0 && d.dot(f) > -(h + o.kind.size().0 + 1.6) && (d - f * d.dot(f)).with_y(0.0).length() < w + 1.3 });
        }
        for (i, (acc, blink, horn, side)) in plans.into_iter().enumerate() {
            let c = &mut self.list[i];
            c.horn = horn;
            c.side_to = side;
            c.side += (c.side_to - c.side).clamp(-1.0, 1.0) * dt * (c.v * 0.5).clamp(0.25, 1.4);
            c.acc += (acc - c.acc) * (dt * 6.0).min(1.0);
            if acc < -4.0 {
                c.acc = acc;
            }
            c.brake = c.acc < -0.5 || c.v < 0.3;
            c.v = (c.v + c.acc * dt).max(0.0);
            // 서로 막혀 오래 서 있으면 한 대 길이만큼 물러나 길을 터 준다
            if c.back > 0.0 {
                c.back -= dt;
                c.v = 0.0;
                if rear[i] && c.s > 0.4 {
                    c.s -= 1.3 * dt;
                    c.brake = false;
                }
                if c.back <= 0.0 {
                    c.back = -9.0;
                }
            } else {
                c.back = (c.back + dt).min(0.0);
                if c.back == 0.0 && c.wait > 7.0 && jam[i] {
                    c.back = 3.2;
                }
            }
            // 한 뼘씩 움찔거리는 것은 기다림이 끝난 것이 아니다: 실제로 나아간 만큼만 줄인다
            c.wait = if c.v < 0.4 { c.wait + dt } else { (c.wait.min(14.0) - 3.0 * c.v * dt).max(0.0) };
            c.blink = if c.hurt > 0.0 { 2 } else { blink };
            c.advance(dt, net, &mut rng);
            c.lane_change(dt, net, &lanes, i);
            c.shake(dt);
            c.note(net, sc.time);
        }
        // 갈 곳이 없어진 차를 치운다
        let far = |c: &Vehicle| Vec2::new(c.pos.x - sc.eye.x, c.pos.z - sc.eye.z).length();
        self.list.retain(|c| net.edges.contains_key(&c.edge) && c.pos.is_finite() && far(c) < FAR + 60.0 && !(c.wait > 45.0 && far(c) > 130.0 && (c.pos - sc.eye).dot(sc.look) < 0.0));
        self.rng = Some(rng);
    }

    /// 다음 순간의 가속도, 깜빡이, 경적.
    fn plan(&self, i: usize, net: &Net, sc: &Scene, lanes: &Lanes, grid: &HashMap<(i32, i32), Vec<usize>>) -> (f32, i8, bool, f32) {
        let c = &self.list[i];
        let Some(e) = net.edges.get(&c.edge) else { return (-3.0, 0, false, 0.0) };
        if c.hurt > 0.0 {
            return (-6.0, 2, false, c.side);
        }
        let half = c.kind.size().0;
        let slow = 0.55 + 0.45 * sc.grip.clamp(0.0, 1.0);
        let heavy = matches!(c.kind, Kind::Bus | Kind::Truck);
        let mut vmax = e.limit() * c.factor * slow * if heavy { 0.88 } else { 1.0 };
        let (amax, comfy) = if heavy { (1.1, 1.8) } else { (1.9, 2.3) };
        let mut acc = f32::MAX;
        // 지능형 운전자 모델: 앞차와의 거리와 속도 차이로 가속도를 정한다
        let idm = |gap: f32, vl: f32, vmax: f32| {
            let dv = c.v - vl;
            let want = 2.2 + (c.v * 1.25 + c.v * dv / (2.0 * (amax * comfy * slow).sqrt())).max(0.0);
            amax * (1.0 - (c.v / vmax.max(0.5)).powi(4) - (want / gap.max(0.25)).powi(2))
        };
        let mut blink = 0i8;
        let to_end;
        if let Some(k) = &c.curve {
            to_end = f32::MAX;
            let turn = turn_angle(k);
            if turn.abs() > 0.4 {
                vmax = vmax.min(if turn.abs() > 1.0 { 5.2 } else { 8.5 });
                blink = if turn > 0.0 { 1 } else { -1 };
            }
            if let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) {
                let me = enter(q, nf) - (k.len - c.s);
                if let Some((s, j)) = lanes.get(&(ne, nf, c.lane)).and_then(|l| l.iter().find(|x| x.0 > me + 0.01 || (x.0 > me - 0.01 && x.1 > i))) {
                    let o = &self.list[*j];
                    if !(c.wait > 12.0 && o.wait > 12.0 && c.id < o.id) {
                        acc = acc.min(idm(s - me - half - o.kind.size().0, o.v, vmax));
                    }
                }
            }
        } else {
            to_end = e.len - leave(e, c.fwd) - c.s;
            // 굽은 길에서는 줄인다
            let (_, d0) = e.along(c.fwd, c.s);
            let look = 8.0 + c.v * 1.4;
            let (_, d1) = e.along(c.fwd, (c.s + look).min(e.len - 0.1));
            let a = (d0[0] * d1[1] - d0[1] * d1[0]).atan2(d0[0] * d1[0] + d0[1] * d1[1]).abs();
            if a > 0.06 {
                vmax = vmax.min((2.4 * slow * look / a).sqrt().max(4.0));
            }
            let mut lead = None;
            if let Some(l) = lanes.get(&(c.edge, c.fwd, c.lane)) {
                lead = l.iter().find(|x| x.0 > c.s + 0.01 || (x.0 > c.s - 0.01 && x.1 > i)).map(|x| (x.0 - c.s, x.1));
            }
            let end = c.fwd as usize;
            if lead.is_none() && to_end < 60.0 && let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) {
                let lane = c.lane.min(q.lanes_dir() - 1);
                let base = to_end + 6.0;
                lead = lanes.get(&(ne, nf, lane)).and_then(|l| l.first()).map(|x| ((x.0 - enter(q, nf)).max(-4.0) + base, x.1));
            }
            if let Some((gap, j)) = lead {
                let o = &self.list[j];
                acc = acc.min(idm(gap - half - o.kind.size().0, o.v, vmax));
            }
            if to_end < 70.0 && let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) {
                let (_, a) = e.along(c.fwd, e.len - 0.1);
                let (_, b) = q.along(nf, 0.1);
                let t = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
                if t.abs() > 0.5 {
                    blink = if t > 0.0 { 1 } else { -1 };
                    let vt = if t.abs() > 1.0 { 5.0 } else { 8.0 };
                    vmax = vmax.min((vt * vt + 2.0 * 1.6 * to_end.max(0.0)).sqrt());
                }
            }
            // 신호와 정지선
            let node = e.node[end];
            if e.sig[end] {
                let st = signal_state(node, e.axis[end], sc.time);
                // 큰 교차로에 붙은 짧은 길은 들어서자마자 정지선을 지나므로, 선을 교차로 쪽으로 당겨 잡는다
                let line = 9.8f32.min((e.len - leave(e, c.fwd) - enter(e, c.fwd) - 2.0 * half) * 0.5).max(0.5);
                let stop = to_end - line - half;
                let can = c.v * c.v / (2.0 * 3.4 * slow);
                // 건너편에 들어갈 자리가 없으면 파란불이어도 정지선에서 기다린다 (꼬리물기를 하지 않는다)
                let full = stop < 30.0 && c.next.is_some_and(|(ne, nf)| net.edges.get(&ne).is_some_and(|q| {
                    let lane = c.lane.min(q.lanes_dir() - 1);
                    lanes.get(&(ne, nf, lane)).and_then(|l| l.first()).is_some_and(|x| { let o = &self.list[x.1]; o.v < 1.5 && x.0 - enter(q, nf) < o.kind.size().0 + 2.0 * half + 2.0 })
                }));
                if stop > -1.5 && (st == 0 || (st == 1 && stop > can) || (full && stop > can * 0.8)) {
                    acc = acc.min(idm(stop + 2.2, 0.0, vmax));
                }
            } else if e.k >= 5 && to_end < 30.0 {
                // 신호 없는 교차로: 큰길의 차가 가까우면 기다린다
                let stop = to_end - 1.5 - half;
                if stop > -1.0 && c.wait < 7.0 && self.busy(i, net, node, e.k, c.pos) {
                    acc = acc.min(idm(stop.max(0.0) + 2.2, 0.0, vmax));
                } else {
                    vmax = vmax.min((16.0 + 2.0 * 1.6 * to_end.max(0.0)).sqrt());
                }
            }
        }
        if acc == f32::MAX {
            acc = amax * (1.0 - (c.v / vmax.max(0.5)).powi(4)).max(-1.6);
        } else {
            acc = acc.min(amax * (1.0 - (c.v / vmax.max(0.5)).powi(4)).max(-2.4));
        }
        // 앞을 막는 것들: 플레이어, 사람, 교차로에서 엇갈리는 차
        let f = Vec3::new(c.yaw.sin(), 0.0, -c.yaw.cos());
        let r = Vec3::new(-f.z, 0.0, f.x);
        let w = c.kind.size().1;
        let reach = half + 5.0 + c.v * 1.8;
        let mut horn = false;
        let mut aside = 0.0f32;
        for b in sc.blockers {
            let d = b.pos - c.pos;
            let ahead = d.dot(f);
            if d.y.abs() > 3.5 || d.length() > 70.0 {
                continue;
            }
            // 교차로에서 내 앞을 지나갈 것 같으면 먼저 보낸다
            let bv = b.vel.length();
            let beside = (b.vel / bv.max(0.1)).dot(f) > 0.85;
            if bv > 3.0 && (c.curve.is_some() || to_end < if beside { 75.0 } else { 26.0 }) && ahead > -2.0 {
                let turning = c.curve.as_ref().map_or(0.0, turn_angle);
                for n in 1..=8 {
                    let t = n as f32 * 0.4;
                    let go = (c.v.max(3.0)) * t;
                    let p = match &c.curve {
                        Some(k) if c.s + go < k.len => k.at((c.s + go) / k.len),
                        Some(k) => k.p[3] + (k.p[3] - k.p[2]).normalize_or(f) * (c.s + go - k.len),
                        None if go > to_end && let Some((ne, nf)) = c.next && let Some(q) = net.edges.get(&ne) => {
                            // 아직 들어가기 전: 회전해서 갈 자리를 짐작한다
                            let end = spot(q, nf, enter(q, nf), q.lane_x(c.lane.min(q.lanes_dir() - 1)));
                            let from = c.pos + f * to_end;
                            from + (end - from).normalize_or(f) * (go - to_end)
                        }
                        None => c.pos + f * go,
                    };
                    let q = b.pos + b.vel * t - p;
                    let same = beside && turning.abs() < 0.4;
                    // 나란히 달리다 한 길로 모이는 자리: 앞선 쪽을 먼저 보낸다
                    if same && n <= 5 && ahead > 0.0 && d.dot(r).abs() > w + b.radius * 0.5 && Vec2::new(q.x, q.z).length() < half * 0.5 + b.radius + 0.9 && c.v > bv - 4.0 {
                        acc = acc.min(if n <= 3 { -3.4 } else { -1.8 });
                        break;
                    }
                    if !same && to_end.min(if c.curve.is_some() { 0.0 } else { to_end }) < 26.0 && Vec2::new(q.x, q.z).length() < half * 0.75 + b.radius + 1.3 && !(c.curve.is_some() && c.v > 2.0 && n <= 2 && ahead < half + b.radius + 1.5) {
                        acc = acc.min(if to_end < f32::MAX { idm((to_end - 1.0 - half).max(0.0) + 1.5, 0.0, vmax) } else { -4.5 });
                        break;
                    }
                }
            }
            // 꺾어 도는 동안에는 곧은 앞이 아니라 갈 굽은 길 위에 서 있는 것을 본다
            if bv < 3.0 && let Some(k) = &c.curve && turn_angle(k).abs() > 0.4 {
                let mut on = half;
                while on < reach + b.radius && c.s + on < k.len + 6.0 {
                    let at = c.s + on;
                    let p = if at < k.len { k.at(at / k.len) } else { k.p[3] + (k.p[3] - k.p[2]).normalize_or(f) * (at - k.len) };
                    let q = b.pos - p;
                    if Vec2::new(q.x, q.z).length() < w + b.radius + 0.3 {
                        acc = acc.min(idm((on - half - 0.4).max(0.0), 0.0, vmax));
                        break;
                    }
                    on += 1.0;
                }
            }
            if ahead < 0.0 || ahead > reach + b.radius {
                continue;
            }
            let t = (ahead / (c.v + 2.0)).min(1.6);
            let side = (d + b.vel * t * 0.8).dot(r).abs().min(d.dot(r).abs());
            if side < w + b.radius + 0.25 {
                acc = acc.min(idm(ahead - half - b.radius, b.vel.dot(f).max(0.0), vmax));
                // 멈춰 선 것은 잠시 기다렸다가 천천히 돌아간다
                if bv < 0.6 && b.radius > 0.6 && (c.wait > 3.5 || c.side_to != 0.0) && ahead < half + b.radius + 9.0 {
                    let s = d.dot(r) - c.side;
                    let go = s - (w + b.radius + 0.75) * if s > 0.0 { 1.0 } else { -1.0 };
                    if go.abs() < 4.2 && (aside == 0.0 || go.abs() > aside.abs()) {
                        aside = go;
                    }
                }
                horn |= c.wait > 5.0 && c.wait < 5.6 && b.radius > 0.6;
            }
        }
        if c.curve.is_some() || to_end < 20.0 {
            let (gx, gz) = ((c.pos.x / 16.0).floor() as i32, (c.pos.z / 16.0).floor() as i32);
            for q in -1..=1 {
                for p in -1..=1 {
                    for &j in grid.get(&(gx + p, gz + q)).map_or(&[][..], |v| v) {
                        let o = &self.list[j];
                        if j == i || (o.edge == c.edge && o.fwd == c.fwd && o.curve.is_none()) {
                            continue;
                        }
                        let d = o.pos - c.pos;
                        let ahead = d.dot(f);
                        let (oh, ow) = o.kind.size();
                        let of = Vec3::new(o.yaw.sin(), 0.0, -o.yaw.cos());
                        let along = of.dot(f).abs();
                        let (el, es) = (oh * along + ow * (1.0 - along), oh * (1.0 - along * along).sqrt() + ow * along);
                        if d.y.abs() > 3.0 || ahead < 0.5 || ahead > half + el + 3.0 + c.v * 1.2 || d.dot(r).abs() > w + es + 0.15 {
                            continue;
                        }
                        // 서로 막아 멈춘 경우에는 번호가 빠른 차부터 빠져나간다
                        if c.wait > 3.0 && o.wait > 3.0 && c.id < o.id && ahead > half + el - 0.5 {
                            continue;
                        }
                        // 아주 오래 엉키면 한쪽이 겹쳐서라도 빠져나가 길을 튼다
                        if c.wait > 9.0 && o.wait > 9.0 && c.id < o.id {
                            continue;
                        }
                        acc = acc.min(idm(ahead - half - el, (o.v * of.dot(f)).max(0.0), vmax));
                    }
                }
            }
        }
        // 비키는 동안에는 사람 걸음보다 조금 빠르게
        if aside != 0.0 || c.side.abs() > 0.3 {
            let near = sc.blockers.iter().any(|b| b.radius > 0.6 && (b.pos - c.pos).length() < half + b.radius + 6.0);
            if aside == 0.0 && near {
                aside = c.side_to;
            }
            if aside != 0.0 && (c.side - aside).abs() > 0.35 {
                acc = if c.v < 1.0 { 0.8 } else { -1.0 };
            } else {
                acc = acc.min(amax * (1.0 - (c.v / 4.5).powi(4)));
            }
        }
        (acc.clamp(-8.0 * slow, amax), blink, horn, aside)
    }
    /// 교차점으로 다가오는 더 큰 길의 차가 있는지.
    fn busy(&self, i: usize, net: &Net, node: u32, k: u8, at: Vec3) -> bool {
        let Some(inc) = net.nodes.get(&node) else { return false };
        self.list.iter().enumerate().any(|(j, o)| {
            if j == i || o.v < 1.5 || (o.pos - at).length_squared() > 55.0 * 55.0 {
                return false;
            }
            if let Some(cv) = &o.curve {
                return o.next.is_some_and(|n| inc.iter().any(|q| q.0 == n.0)) && (cv.p[3] - at).length() < 25.0;
            }
            let Some(e) = net.edges.get(&o.edge) else { return false };
            e.k < k && e.node[o.fwd as usize] == node && e.len - o.s < 6.0 + o.v * 3.0
        })
    }

    fn populate(&mut self, dt: f32, net: &Net, sc: &Scene, rng: &mut Rng) {
        self.pool_age -= dt;
        let e2 = Vec2::new(sc.eye.x, sc.eye.z);
        if self.pool_age <= 0.0 {
            self.pool_age = 1.0;
            self.pool.clear();
            let mut sum = 0.0;
            let mut ids: Vec<_> = net.edges.iter().filter(|(_, e)| e.k <= 6 && e.len > 14.0).collect();
            ids.sort_by_key(|q| *q.0);
            for (id, e) in ids {
                let (p, _) = e.at(e.len * 0.5);
                if (Vec2::new(p[0], p[2]) - e2).length() < FAR + 40.0 {
                    sum += e.len * e.lanes.max(1) as f32 * [1.6, 2.2, 2.2, 1.8, 0.9, 0.30, 0.03][e.k as usize];
                    self.pool.push((*id, sum));
                }
            }
        }
        let total = self.pool.last().map_or(0.0, |p| p.1);
        // 도로가 적은 곳에서는 차도 적게, 밤에는 한산하게
        let busy = [0.35, 0.25, 0.22, 0.2, 0.25, 0.45, 0.7, 1.0, 1.0, 0.95, 0.85, 0.85, 0.9, 0.9, 0.9, 0.9, 0.95, 1.0, 1.0, 1.0, 0.9, 0.8, 0.65, 0.5][(sc.hour as usize).min(23)];
        let want = ((total / 21.0) as usize).min(self.want) as f32 * busy;
        let fresh = std::mem::take(&mut self.fresh) || (self.list.is_empty() && total > 0.0);
        if self.pool.is_empty() {
            self.fresh = fresh;
            return;
        }
        let tries = if fresh { want as usize * 14 } else { 10 };
        for _ in 0..tries {
            if self.list.len() >= want as usize {
                break;
            }
            let x = rng.f() * total;
            let k = self.pool.partition_point(|p| p.1 < x).min(self.pool.len() - 1);
            let id = self.pool[k].0;
            let Some(e) = net.edges.get(&id) else { continue };
            let fwd = e.oneway || rng.chance(0.5);
            let (a, b) = (enter(e, fwd) + 3.0, e.len - leave(e, fwd) - 12.0);
            if b <= a {
                continue;
            }
            // 빨간불 앞에는 줄이 서 있다
            let q = fwd as usize;
            let red = e.sig[q] && signal_state(e.node[q], e.axis[q], sc.time) == 0;
            let s = if red && rng.chance(0.55) { b - rng.f() * (b - a).min(75.0) } else { rng.range(a, b) };
            let queue = red && b - s < 80.0;
            let n = e.lanes_dir();
            let roll = rng.f();
            let night = sc.hour < 5.5 || sc.hour > 23.0;
            // 큰길에는 버스와 배달 오토바이가 많고, 골목에는 승용차와 짐차가 많다 (종로3가 사진: 여덟 대 가운데 버스 석 대)
            let share: [(f32, Kind); 9] = if e.k <= 4 && e.k >= 2 {
                [(0.28, Kind::Sedan), (0.17, Kind::Suv), (0.05, Kind::Mini), (0.15, Kind::Taxi), (0.06, Kind::Van), (0.07, Kind::Truck), (0.12, Kind::Bus), (0.09, Kind::Bike), (0.01, Kind::Sport)]
            } else {
                [(0.35, Kind::Sedan), (0.21, Kind::Suv), (0.09, Kind::Mini), (0.11, Kind::Taxi), (0.06, Kind::Van), (0.07, Kind::Truck), (0.03, Kind::Bus), (0.07, Kind::Bike), (0.01, Kind::Sport)]
            };
            let mut left = roll;
            let mut kind = share.iter().find(|(w, _)| { left -= w; left <= 0.0 }).map_or(Kind::Sedan, |x| x.1);
            if kind == Kind::Bus && (e.k > 4 || night) {
                kind = Kind::Taxi;
            }
            let mut lane = if kind == Kind::Truck { n - 1 } else { rng.below(n) };
            if e.bus {
                lane = if kind == Kind::Bus { 0 } else { lane.max(1).min(n - 1) };
            } else if kind == Kind::Bus {
                lane = n - 1;
            }
            if e.isle.is_some() && kind != Kind::Bus {
                lane = lane.max(2).min(n - 1);
            }
            let p = spot(e, fwd, s, e.lane_x(lane));
            let d = p - sc.eye;
            let flat = Vec2::new(d.x, d.z).length();
            let seen = d.normalize_or_zero().dot(sc.look) > 0.45;
            // 처음 채울 때는 눈에 드는 가까운 길부터 붐비게
            if if fresh { flat > 200.0 && rng.chance(0.80) } else { flat > 300.0 && rng.chance(0.75) } {
                continue;
            }
            if flat > FAR || flat < if fresh { 22.0 } else if seen { 260.0 } else { NEAR } {
                continue;
            }
            let gap = if queue { 2.6 + kind.size().0 } else if fresh { 6.5 } else { 9.0 };
            if self.list.iter().any(|o| (o.pos - p).length() < if queue && (o.lane != lane || o.edge != id) { 3.0 + (kind.size().0 - 2.4).max(0.0) + (o.kind.size().0 - 2.4).max(0.0) } else { gap + o.kind.size().0 }) || sc.blockers.iter().any(|b| (b.pos - p).length() < 16.0) {
                continue;
            }
            let (_, dir) = e.along(fwd, s);
            let f = Vec3::new(dir[0], 0.0, dir[1]);
            // 신호 앞에 새로 놓을 때는 정지선에서 설 수 있는 빠르기로, 선을 넘은 자리에는 놓지 않는다
            let room = if e.sig[fwd as usize] { e.len - leave(e, fwd) - s - 9.8 - kind.size().0 } else { f32::MAX };
            if room < 1.0 {
                continue;
            }
            self.seq += 1;
            let mut c = Vehicle { id: self.seq, kind, look: rng.below(1 << 24), edge: id, fwd, lane, s, next: None, curve: None, lat: e.lane_x(lane), v: (e.limit() * 0.7).min((5.0 * (room - 1.0)).sqrt()) * if queue { 0.08 } else { 1.0 }, acc: 0.0, front: p, rear: p - f * kind.size().0 * 1.15, pos: p, yaw: 0.0, pitch: 0.0, roll: e.tilt(fwd, s, e.lane_x(lane)).1.atan(), brake: false, blink: 0, shove: Vec3::ZERO, shove_v: Vec3::ZERO, spin: 0.0, spin_v: 0.0, hurt: 0.0, wait: 0.0, factor: rng.range(0.82, 1.08), swap: rng.range(2.0, 12.0), side: 0.0, side_to: 0.0, horn: false, back: 0.0, ran: false, before: false };
            c.choose(net, rng);
            c.pose();
            self.list.push(c);
        }
        // 도로가 줄면 뒤쪽 먼 차부터 조용히 줄인다
        if self.list.len() > want as usize + 12 && let Some(k) = self.list.iter().position(|c| (c.pos - sc.eye).length() > 220.0 && (c.pos - sc.eye).dot(sc.look) < 0.0) {
            self.list.swap_remove(k);
        }
    }
    /// 다른 것과 부딪혀 밀려난다. push=밀리는 거리, dv=속도 변화
    pub fn hit(&mut self, i: usize, push: Vec3, dv: Vec3, at: Vec3) {
        let c = &mut self.list[i];
        c.shove += Vec3::new(push.x, 0.0, push.z);
        c.shove_v += Vec3::new(dv.x, 0.0, dv.z);
        let arm = at - c.pos;
        c.spin_v += (arm.z * dv.x - arm.x * dv.z) * 0.12;
        c.spin_v = c.spin_v.clamp(-2.5, 2.5);
        if dv.length() > 0.8 {
            c.hurt = c.hurt.max(3.0 + dv.length().min(10.0) * 0.5);
        }
        c.v *= 0.4;
    }
}
fn turn_angle(k: &Curve) -> f32 {
    let (a, b) = (k.p[1] - k.p[0], k.p[3] - k.p[2]);
    (a.x * b.z - a.z * b.x).atan2(a.x * b.x + a.z * b.z)
}

impl Vehicle {
    /// 정지선을 넘는 순간의 신호를 적어 둔다.
    fn note(&mut self, net: &Net, time: f64) {
        let Some(e) = net.edges.get(&self.edge) else { return };
        let end = self.fwd as usize;
        if self.curve.is_some() || !e.sig[end] {
            return;
        }
        let half = self.kind.size().0;
        let line = 9.8f32.min((e.len - leave(e, self.fwd) - enter(e, self.fwd) - 2.0 * half) * 0.5).max(0.5);
        if e.len - leave(e, self.fwd) - self.s - line - half > -1.4 {
            (self.before, self.ran) = (true, false);
        } else if std::mem::take(&mut self.before) {
            self.ran = signal_state(e.node[end], e.axis[end], time) == 0;
        }
    }
    /// 이 도로가 끝나면 갈 길.
    fn choose(&mut self, net: &Net, rng: &mut Rng) {
        self.next = None;
        let Some(e) = net.edges.get(&self.edge) else { return };
        let end = self.fwd as usize;
        let Some(inc) = net.nodes.get(&e.node[end]) else { return };
        let (_, d) = e.along(self.fwd, e.len - 0.1);
        let mut pick: Vec<(f32, EdgeId, bool)> = vec![];
        let mut sum = 0.0;
        for (id, q) in inc {
            let Some(n) = net.edges.get(id) else { continue };
            let f = *q == 0;
            if *id == self.edge || n.k > 6 || (n.oneway && !f) || n.k > e.k + 2 && inc.len() > 2 {
                continue;
            }
            if self.kind == Kind::Bus && n.k > 4 && inc.len() > 2 {
                continue;
            }
            let (_, b) = n.along(f, 0.1);
            let t = (d[0] * b[1] - d[1] * b[0]).atan2(d[0] * b[0] + d[1] * b[1]);
            if t.abs() > if e.link || n.link || e.k.min(n.k) <= 3 { 2.0 } else { 2.4 } {
                continue;
            }
            let n_lane = e.lanes_dir();
            // 안쪽 차로는 좌회전, 바깥 차로는 우회전만
            let lane_ok = if t > 0.6 { self.lane + 1 >= n_lane } else if t < -0.6 { self.lane == 0 || (e.bus && self.lane == 1) } else { true };
            let w = (if t.abs() < 0.6 { 7.0 } else { 1.0 }) * if lane_ok { 1.0 } else { 0.02 } * (1.0 / (1.0 + (n.k as f32 - e.k as f32).abs()));
            sum += w;
            pick.push((sum, *id, f));
        }
        if sum > 0.0 {
            let x = rng.f() * sum;
            self.next = pick.iter().find(|p| x <= p.0).map(|p| (p.1, p.2));
        } else if !e.oneway {
            self.next = Some((self.edge, !self.fwd));
        }
    }
    fn advance(&mut self, dt: f32, net: &Net, rng: &mut Rng) {
        let mut ds = self.v * dt;
        for _ in 0..4 {
            if let Some(k) = self.curve {
                if self.s + ds < k.len {
                    self.s += ds;
                    break;
                }
                ds -= k.len - self.s;
                self.curve = None;
                let Some((ne, nf)) = self.next else { break };
                let Some(q) = net.edges.get(&ne) else { self.edge = u32::MAX; break };
                (self.edge, self.fwd, self.s) = (ne, nf, enter(q, nf));
                self.lat = q.lane_x(self.lane);
                self.choose(net, rng);
            } else {
                let Some(e) = net.edges.get(&self.edge) else { return };
                let end = e.len - leave(e, self.fwd);
                if self.s + ds < end {
                    self.s += ds;
                    break;
                }
                ds = (ds - (end - self.s)).max(0.0);
                if self.next.is_none() {
                    self.choose(net, rng);
                }
                let Some((ne, nf)) = self.next else {
                    // 자료가 끊긴 곳
                    self.edge = u32::MAX;
                    return;
                };
                let Some(q) = net.edges.get(&ne) else { self.edge = u32::MAX; return };
                let (n0, n1) = (e.lanes_dir(), q.lanes_dir());
                let (_, a) = e.along(self.fwd, end);
                let (_, b) = q.along(nf, enter(q, nf));
                let t = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
                // 우회전은 바깥, 좌회전은 안쪽 차로로 들어간다
                let mut lane = if t > 0.6 { n1 - 1 } else if t < -0.6 { 0 } else if self.lane + 1 == n0 { n1 - 1 } else { self.lane.min(n1 - 1) };
                if q.bus && self.kind != Kind::Bus {
                    lane = lane.max(1).min(n1 - 1);
                }
                // 중앙정류장이 있는 길: 버스는 섬 안쪽, 나머지는 바깥 차로로
                if q.isle.is_some() {
                    lane = if self.kind == Kind::Bus && q.bus { 0 } else { lane.max(2).min(n1 - 1) };
                }
                let p0 = spot(e, self.fwd, end, self.lat);
                let p3 = spot(q, nf, enter(q, nf), q.lane_x(lane));
                let l = (p3 - p0).length();
                let h = l * if t.abs() > 0.6 { 0.42 } else { 0.35 };
                let p = [p0, p0 + Vec3::new(a[0], 0.0, a[1]) * h, p3 - Vec3::new(b[0], 0.0, b[1]) * h, p3];
                let mut k = Curve { p, len: 0.0 };
                let mut o = p0;
                for j in 1..=8 {
                    let n = k.at(j as f32 / 8.0);
                    k.len += (n - o).length();
                    o = n;
                }
                self.lane = lane;
                self.s = 0.0;
                self.curve = Some(Curve { len: k.len.max(0.05), ..k });
            }
        }
        let p = match (&self.curve, net.edges.get(&self.edge)) {
            (Some(k), _) => k.at((self.s / k.len).clamp(0.0, 1.0)),
            (None, Some(e)) => {
                let x = e.lane_x(self.lane.min(e.lanes_dir() - 1));
                self.lat += (x - self.lat).clamp(-1.1 * dt * (self.v / 8.0).min(1.0), 1.1 * dt * (self.v / 8.0).min(1.0));
                spot(e, self.fwd, self.s, self.lat)
            }
            _ => return,
        };
        let lean = match (&self.curve, net.edges.get(&self.edge)) { (None, Some(e)) => e.tilt(self.fwd, self.s, self.lat).1.atan(), _ => 0.0 };
        self.roll += (lean - self.roll) * (dt * 3.0).min(1.0);
        self.front = p;
        self.pose();
    }
    /// 뒷바퀴는 앞바퀴를 따라온다: 돌 때 차 방향이 자연스럽게 바뀐다.
    fn pose(&mut self) {
        let base = self.kind.size().0 * 1.15;
        let d = self.front - self.rear;
        let l = d.length();
        self.rear = if l > base * 3.0 || l < 0.01 { self.front - Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos()) * base } else { self.front - d / l * base };
        let d = (self.front - self.rear).normalize_or(Vec3::NEG_Z);
        self.yaw = wrap(d.x.atan2(-d.z) + self.spin);
        self.pitch = d.y.clamp(-0.5, 0.5).asin();
        self.pos = (self.front + self.rear) * 0.5 + self.shove + Vec3::new(-d.z, 0.0, d.x) * self.side;
    }
    fn lane_change(&mut self, dt: f32, net: &Net, lanes: &Lanes, me: usize) {
        self.swap -= dt;
        if self.swap > 0.0 || self.curve.is_some() || self.v < 3.0 {
            return;
        }
        let Some(e) = net.edges.get(&self.edge) else { return };
        let n = e.lanes_dir();
        self.swap = 2.5;
        if n < 2 || e.len - self.s < 45.0 + self.v || self.s < 15.0 || (self.lat - e.lane_x(self.lane)).abs() > 0.2 {
            return;
        }
        let free = |lane: u32| -> f32 {
            let Some(l) = lanes.get(&(self.edge, self.fwd, lane)) else { return 200.0 };
            let ahead = l.iter().find(|x| x.0 >= self.s && x.1 != me).map_or(200.0, |x| x.0 - self.s);
            let behind = l.iter().rev().find(|x| x.0 < self.s && x.1 != me).map_or(200.0, |x| self.s - x.0);
            if behind < 14.0 { 0.0 } else { ahead }
        };
        // 회전할 차로로 미리 옮기고, 아니면 앞이 느릴 때만 바꾼다
        let mut goal = None;
        if let Some((ne, nf)) = self.next && let Some(q) = net.edges.get(&ne) {
            let (_, a) = e.along(self.fwd, e.len - 0.1);
            let (_, b) = q.along(nf, 0.1);
            let t = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
            if t > 0.6 {
                goal = Some(n - 1);
            } else if t < -0.6 {
                goal = Some(e.bus as u32);
            }
        }
        let here = free(self.lane);
        let lo = if e.isle.is_some_and(|r| self.s < r[1] + 6.0) { 2 } else if e.bus && self.kind != Kind::Bus { 1 } else { 0 };
        let cand: Vec<u32> = match goal {
            Some(g) if g != self.lane => vec![if g > self.lane { self.lane + 1 } else { self.lane - 1 }],
            Some(_) => vec![],
            None if here < 26.0 && !matches!(self.kind, Kind::Bus | Kind::Truck) => [self.lane.wrapping_sub(1), self.lane + 1].into_iter().filter(|l| *l < n && *l >= lo).collect(),
            _ => vec![],
        };
        for l in cand {
            if e.shut(l, self.s, f32::MAX) {
                continue;
            }
            let f = free(l);
            if f > 16.0 && (goal.is_some() || f > here + 14.0) {
                self.lane = l;
                self.swap = 9.0;
                break;
            }
        }
    }
    fn shake(&mut self, dt: f32) {
        self.hurt = (self.hurt - dt).max(0.0);
        self.shove += self.shove_v * dt;
        self.spin += self.spin_v * dt;
        let k = (-3.2 * dt).exp();
        self.shove_v *= k;
        self.spin_v *= k;
        self.shove = self.shove.clamp_length_max(7.0);
        if self.hurt <= 0.0 && (self.shove != Vec3::ZERO || self.spin != 0.0) {
            // 다시 출발하면서 제 차로로 돌아온다
            let q = (-dt * (self.v * 0.16).min(0.9)).exp();
            self.shove *= q;
            self.spin *= q;
            if self.shove.length() < 0.02 && self.spin.abs() < 0.004 {
                self.shove = Vec3::ZERO;
                self.spin = 0.0;
            }
        }
    }
    pub fn vel(&self) -> Vec3 {
        let y = self.yaw;
        Vec3::new(y.sin(), 0.0, -y.cos()) * self.v + self.shove_v
    }
    /// 차체를 덮는 원들 (위치, 반지름).
    pub fn circles(&self) -> Vec<(Vec3, f32)> {
        let (h, w) = self.kind.size();
        let f = Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos());
        let n = (h / w).ceil().max(1.0) as i32;
        (0..n).map(|i| (self.pos + f * ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * (h - w * 0.15) * if n > 1 { (n - 1) as f32 / n as f32 * 1.35 } else { 1.0 }.min(1.0), w)).collect()
    }
    /// 시험에서 들여다보는 상태 한 줄.
    pub fn tell(&self) -> String {
        format!("길 {}{} 차로 {} s {:.1} 곡선 {:?} 다음 {:?} 기다림 {:.0} 가속 {:.1} 비킴 {:.1}→{:.1} 뒤 {:.1}", self.edge, if self.fwd { "+" } else { "-" }, self.lane, self.s, self.curve.as_ref().map(|k| k.len), self.next, self.wait, self.acc, self.side, self.side_to, self.back)
    }
    /// 교차로를 건너는 중인지.
    pub fn crossing(&self) -> bool {
        self.curve.is_some()
    }
    pub fn on(&self) -> EdgeId {
        self.edge
    }
}
