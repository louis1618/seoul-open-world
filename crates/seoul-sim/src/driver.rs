//! 자동 운전: 길 안내를 따라 신호와 앞차를 보며 몬다. 플레이어 차의 물리를 그대로 쓴다.
use crate::{car::*, traffic::Blocker, wrap};
use glam::{Vec2, Vec3};
use seoul_world::{net::Route, props::{signal_left, signal_state}};

#[derive(Clone, Default, Debug)]
pub struct Driver {
    /// 지금까지 온 거리 (lane 번호)
    at: usize,
    pub wait: f32,
    /// 지나가는 차들 때문에 못 끼어들고 기다린 시간
    hold: f32,
    back: f32,
    /// 막힌 것을 비켜 가려고 옆으로 옮긴 거리와 남은 시간
    shift: (f32, f32),
    /// 나아가지 못한 시간과 그때의 자리
    idle: (f32, usize),
    /// 끝내 못 빠져나왔을 때 옮겨 달라고 청하는 자리 (x, z, 방향)
    pub rescue: Option<[f32; 3]>,
    pub done: bool,
    /// 가장 크게 속도를 줄이게 한 까닭과 목표 속도 (살펴보기용)
    pub why: (&'static str, f32),
}
impl Driver {
    pub fn control(&mut self, dt: f32, car: &Car, route: &Route, things: &[Blocker], time: f64, grip: f32) -> CarInput {
        let mut c = CarInput::default();
        let l = &route.lane;
        let me = Vec2::new(car.pos.x as f32, car.pos.z as f32);
        let p = |i: usize| Vec2::new(l[i.min(l.len() - 1)][0], l[i.min(l.len() - 1)][1]);
        let v = car.speed();
        if l.len() < 3 || self.done {
            c.brake = 1.0;
            c.handbrake = v.abs() < 1.0;
            return c;
        }
        // 가장 가까운 자리를 앞쪽으로만 찾는다
        let near = (self.at..(self.at + 14).min(l.len())).min_by(|a, b| p(*a).distance_squared(me).total_cmp(&p(*b).distance_squared(me))).unwrap_or(self.at);
        self.at = near;
        if near + 2 >= l.len() && p(l.len() - 1).distance(me) < 9.0 {
            self.done = true;
        }
        let look = 5.5 + v.max(0.0) * 0.62;
        let (mut i, mut left) = (near, look);
        let mut goal = p(near + 1);
        let mut from = me;
        while i + 1 < l.len() {
            let q = p(i + 1);
            let d = q.distance(from);
            if d >= left {
                goal = from + (q - from) * (left / d);
                break;
            }
            left -= d;
            from = q;
            goal = q;
            i += 1;
        }
        self.shift.1 -= dt;
        if self.shift.1 > 0.0 {
            let f = (goal - me).normalize_or_zero();
            goal += Vec2::new(-f.y, f.x) * self.shift.0;
        }
        let d = goal - me;
        c.steer = car.steer_to(d.x.atan2(-d.y));
        // 속도: 제한 속도, 앞의 굽은 길, 신호, 앞을 막는 것
        let slow = 0.55 + 0.45 * grip.clamp(0.0, 1.0);
        let mut want = l[near][2] * 1.02 * slow;
        let brake = 3.0 * slow;
        let (mut s, mut a) = (p(near).distance(me).min(6.0), p(near));
        let reach = 14.0 + v * v / (2.0 * brake) + v * 1.2;
        let mut stop = f32::MAX;
        let mut stuck = false;
        let mut block = 0.0f32;
        self.why = ("제한", want);
        let mut yield_ = f32::MAX;
        // 오래 기다렸으면 조금씩 머리를 내민다
        let push = ((self.hold - 4.0) / 6.0).clamp(0.0, 1.0);
        let mut flow = false;
        let half = car.spec.half_len;
        let mut last = if near > 0 { p(near) - p(near - 1) } else { p(near + 1) - p(near) };
        for k in near + 1..l.len() {
            let b = p(k);
            let e = b - a;
            let n = e.length();
            if n > 0.4 {
                let t = last.perp_dot(e).atan2(last.dot(e)).abs();
                if t > 0.04 {
                    // 꺾이는 정도를 반지름으로 바꿔 옆 가속도 2.6 m/s² 안에서 돈다
                    let r = (n.max(5.0) / t).max(4.0);
                    let vc = (2.6 * slow * r).sqrt();
                    want = want.min((vc * vc + 2.0 * 2.0 * slow * (s - 2.0).max(0.0)).sqrt());
                }
                last = e;
                let f = e / n;
                for o in things {
                    let q = Vec2::new(o.pos.x, o.pos.z) - a;
                    let al = q.dot(f);
                    if (o.pos.y - car.pos.y as f32).abs() < 3.5 && al > -0.5 && al < n + 0.5 && q.perp_dot(f).abs() < car.spec.half_wid + o.radius + 0.25 - 0.2 * push {
                        let ov = Vec2::new(o.vel.x, o.vel.z).dot(f).max(0.0);
                        let gap = s + al - half - o.radius - 2.6 + 1.7 * push;
                        flow |= gap < 4.0 && o.vel.length() > 1.5;
                        if gap > -6.0 {
                            if gap < 1.2 && ov < 0.5 {
                                stuck = true;
                                block = q.perp_dot(f);
                            }
                            let was = want;
                            want = want.min((ov * ov + 2.0 * brake * 0.75 * gap.max(0.0)).sqrt().min(ov + gap.max(0.0) * 0.8));
                            if want < was {
                                self.why = ("앞차", want);
                            }
                        }
                    }
                    // 몇 초 뒤의 자리: 끼어드는 차는 앞차로 보고, 가로질러 오는 차에는 길을 내준다
                    let ov = Vec2::new(o.vel.x, o.vel.z);
                    let sp = ov.length();
                    if sp > 1.5 && s + n < 34.0 && (o.pos.y - car.pos.y as f32).abs() < 3.5 {
                        let t = (s + n) / v.max(3.5);
                        let same = ov.dot(f) / sp;
                        // 마주 오거나 가로지르는 차는 조금 이르거나 늦어도 부딪히므로 앞뒤로 시간을 넉넉히 본다
                        let slack = if same < 0.6 { 0.7 * (1.0 - push) } else { 0.0 };
                        let o0 = Vec2::new(o.pos.x, o.pos.z);
                        let (c, _) = seoul_world::util::closest((o0 + ov * (t - slack).max(0.0)).into(), (o0 + ov * (t + slack * 1.4) + f * 0.01).into(), b.into());
                        let hit = Vec2::from(c).distance(b) < car.spec.half_wid + o.radius + 0.5 - 0.8 * push;
                        if hit && same < 0.6 {
                            let line = s + n - half - o.radius - 2.2;
                            if line > -0.5 {
                                yield_ = yield_.min(line.max(0.0));
                                flow = true;
                            }
                        } else if hit && (Vec2::new(o.pos.x, o.pos.z) - me).dot(f) > 0.5 && t < 1.6 {
                            let was = want;
                            want = want.min((sp * same - 0.8).max(1.0));
                            if want < was {
                                self.why = ("끼어듦", want);
                            }
                        }
                    }
                }
            }
            want = want.min((l[k][2] * l[k][2] * 1.05 + 2.0 * brake * 0.6 * s).sqrt());
            s += n;
            a = b;
            if s > reach {
                break;
            }
            if k + 1 == l.len() {
                stop = stop.min(s);
            }
        }
        // 길에서 조금 벗어나 달리는 중에는 차가 실제로 향한 쪽도 본다: 교차로에서 비스듬히 선 버스의 모서리
        if v > 0.5 {
            let (f, r) = (car.forward(), car.right());
            for o in things {
                let d = o.pos - car.pos.as_vec3();
                let (al, la) = (d.x * f.x + d.z * f.z, d.x * r.x + d.z * r.z);
                let gap = al - half - o.radius - 0.8 + 0.6 * push;
                if d.y.abs() < 3.0 && al > 0.0 && gap < v * 1.1 && la.abs() < car.spec.half_wid + o.radius + 0.15 - 0.2 * push {
                    let ov = (o.vel.x * f.x + o.vel.z * f.z).max(0.0);
                    let w = (ov * ov + 2.0 * brake * 0.8 * gap.max(0.0)).sqrt().min(ov + gap.max(0.0) * 1.2);
                    if w < want {
                        want = w;
                        self.why = ("코앞", want);
                    }
                }
            }
        }
        let here = l[near][3];
        // 앞의 신호가 닫혀 있어 줄을 선 것인지
        let mut queue = false;
        for q in &route.stops {
            let line = q.s - 9.8 - half - here;
            let st = if q.left { 2 * signal_left(q.node, q.axis, time) as u8 } else { signal_state(q.node, q.axis, time) };
            queue |= line > -2.0 && line < 80.0 && st != 2;
            if line > -2.0 && line < reach {
                if st == 0 || (st == 1 && line > v * v / (2.0 * 3.6 * slow)) {
                    stop = stop.min(line.max(0.0));
                }
            }
        }
        self.hold = if flow && v < 1.5 { self.hold + dt } else { (self.hold - dt * 1.5).max(0.0) };
        if yield_ < f32::MAX {
            self.why = ("양보", yield_);
            want = want.min((2.0 * brake * 0.8 * (yield_ - 0.3).max(0.0)).sqrt());
        }
        if stop < f32::MAX {
            self.why = ("멈춤", stop);
            want = want.min((2.0 * brake * 0.72 * (stop - 0.6).max(0.0)).sqrt());
        }
        // 끼어서 꼼짝 못 하면 잠깐 뒤로 뺀다
        self.wait = if v.abs() < 0.3 && (want > 2.0 || (stuck && stop == f32::MAX && yield_ == f32::MAX)) { self.wait + dt } else { (self.wait - dt * 2.0).max(0.0) };
        if self.wait > if stuck { 6.0 } else { 3.0 } {
            let f = car.forward();
            let free = !things.iter().any(|o| {
                let d = o.pos - car.pos.as_vec3();
                d.y.abs() < 3.0 && d.dot(f) < 0.0 && d.dot(f) > -(half + o.radius + 2.4) && d.dot(car.right()).abs() < car.spec.half_wid + o.radius
            });
            self.back = if free { 1.8 } else { 0.0 };
            self.wait = 0.0;
            self.shift = (if stuck && block > 0.15 { -1.3 } else { 1.3 }, 7.0);
        }
        // 신호 대기가 아닌데 오래 제자리면 조금 앞의 빈 차로로 옮겨 달라고 한다
        if near > self.idle.1 + 1 || near < self.idle.1 {
            self.idle = (0.0, near);
        } else if !queue && (stop == f32::MAX || stop > 6.0) {
            self.idle.0 += dt;
        }
        self.rescue = None;
        if self.idle.0 > 40.0 {
            for k in near + 3..(near + 12).min(l.len() - 1) {
                if things.iter().all(|o| Vec2::new(o.pos.x, o.pos.z).distance(p(k)) > 6.5 + o.radius) {
                    let d = p(k + 1) - p(k);
                    self.rescue = Some([l[k][0], l[k][1], d.x.atan2(-d.y)]);
                    self.idle = (0.0, k);
                    self.at = k;
                    break;
                }
            }
        }
        if self.back > 0.0 {
            self.back -= dt;
            // 물러나는 동안에도 뒤를 본다
            let f = car.forward();
            let room = half + 0.7 + v * v / 5.0;
            if things.iter().any(|o| {
                let d = o.pos - car.pos.as_vec3();
                let (al, near) = (-d.dot(f), (-o.vel.dot(f)).min(0.0).abs());
                d.y.abs() < 3.0 && al > 0.0 && al < room + o.radius + near * 0.8 && d.dot(car.right()).abs() < car.spec.half_wid + o.radius + 0.1
            }) {
                self.back = 0.0;
                c.handbrake = true;
                return c;
            }
            c.brake = 0.7;
            c.steer = -c.steer;
            return c;
        }
        if want < 0.3 {
            c.brake = if v > 0.25 { 0.6 } else { 0.0 };
            c.handbrake = v <= 0.25;
        } else {
            let e = want - v;
            c.throttle = (e * 0.42 + 0.08).clamp(0.0, 0.9);
            c.brake = if v > 0.4 { (-e * 0.30 - 0.04).clamp(0.0, 1.0) } else { 0.0 };
        }
        c
    }
    /// 길에서 벗어난 거리.
    pub fn off(&self, car: &Car, route: &Route) -> f32 {
        let me = Vec2::new(car.pos.x as f32, car.pos.z as f32);
        let l = &route.lane;
        (self.at.saturating_sub(3)..(self.at + 4).min(l.len().max(1) - 1)).map(|i| {
            let (c, _) = seoul_world::util::closest([l[i][0], l[i][1]], [l[i + 1][0], l[i + 1][1]], [me.x, me.y]);
            Vec2::from(c).distance(me)
        }).fold(f32::MAX, f32::min)
    }
    pub fn start(route: &Route, pos: Vec3) -> Driver {
        let me = Vec2::new(pos.x, pos.z);
        let at = (0..route.lane.len().min(30)).min_by(|a, b| {
            let d = |i: usize| Vec2::new(route.lane[i][0], route.lane[i][1]).distance_squared(me);
            d(*a).total_cmp(&d(*b))
        });
        Driver { at: at.unwrap_or(0), ..Default::default() }
    }
    pub fn progress(&self, route: &Route) -> f32 {
        route.lane.get(self.at).map_or(0.0, |p| p[3])
    }
}
/// 길 방향 (차를 세울 때).
pub fn lane_yaw(route: &Route, i: usize) -> f32 {
    let (a, b) = (route.lane[i], route.lane[(i + 1).min(route.lane.len() - 1)]);
    wrap((b[0] - a[0]).atan2(-(b[1] - a[1])))
}
