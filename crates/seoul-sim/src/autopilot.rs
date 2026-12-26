//! 자동 조종: 시험과 '자동 착륙' 기능, 시작 화면 비행이 함께 쓴다. 조종 입력만 만들고 물리는 건드리지 않는다.
use crate::{plane::*, wrap};
use glam::DVec3;
use seoul_world::data::Runway;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    TakeOff,
    Climb,
    Route,
    Approach,
    Rollout,
    Done,
}
#[derive(Clone)]
pub struct AutoPilot {
    pub phase: Phase,
    pub dest: Runway,
    pub reverse: bool,
    pub cruise: f32,
    route: Vec<[f32; 2]>,
    yaw0: f32,
}
fn unit(r: &Runway, rev: bool) -> ([f32; 2], [f32; 2]) {
    let (a, b) = if rev { (r.b, r.a) } else { (r.a, r.b) };
    let l = (b[0] - a[0]).hypot(b[1] - a[1]);
    (a, [(b[0] - a[0]) / l, (b[1] - a[1]) / l])
}
impl AutoPilot {
    /// 지금 위치에서 dest에 착륙한다. 맞바람 쪽 진입을 고른다.
    pub fn new(p: &Plane, dest: &Runway, wind: [f32; 2], cruise: f32) -> Self {
        let from = [p.pos.x as f32, p.pos.z as f32];
        let score = |rev| {
            let (t, d) = unit(dest, rev);
            let head = -(wind[0] * d[0] + wind[1] * d[1]) * 900.0;
            let q = [t[0] - d[0] * 4500.0, t[1] - d[1] * 4500.0];
            head - (q[0] - from[0]).hypot(q[1] - from[1])
        };
        let reverse = dest.w < 40.0 || score(true) > score(false);
        let (t, d) = unit(dest, reverse);
        let dog = if dest.w < 40.0 { 2600.0 } else { 4200.0 };
        let fin = [t[0] - d[0] * dog, t[1] - d[1] * dog];
        let mut route = vec![];
        // 뒤쪽에서 들어올 때는 옆으로 돌아서 최종 접근로에 맞춘다
        let rel = [fin[0] - from[0], fin[1] - from[1]];
        let along = rel[0] * d[0] + rel[1] * d[1];
        if along < 800.0 {
            let n = [-d[1], d[0]];
            let s = if rel[0] * n[0] + rel[1] * n[1] > 0.0 { -1.0 } else { 1.0 };
            route.push([fin[0] - d[0] * 300.0 + n[0] * s * 1700.0, fin[1] - d[1] * 300.0 + n[1] * s * 1700.0]);
            route.push([fin[0] - d[0] * 1700.0 + n[0] * s * 700.0, fin[1] - d[1] * 1700.0 + n[1] * s * 700.0]);
        }
        route.push(fin);
        AutoPilot { phase: if p.on_ground { Phase::TakeOff } else { Phase::Route }, dest: dest.clone(), reverse, cruise, route, yaw0: p.yaw() }
    }
    pub fn waypoint(&self) -> Option<[f32; 2]> {
        self.route.first().copied()
    }
    pub fn control(&mut self, p: &Plane, floor: f32) -> PlaneInput {
        let mut c = PlaneInput::default();
        let v = p.airspeed;
        let alt = p.pos.y as f32;
        let hold = |yaw: f32, y: f32| -> (f32, f32) {
            let bank = (wrap(yaw - crate::heading(p.vel)) * 1.4).clamp(-0.5, 0.5);
            let path = ((y - alt) / 160.0).clamp(-0.12, 0.13);
            (bank / 0.78, if path > 0.0 { path / 0.20 } else { path / 0.24 })
        };
        match self.phase {
            Phase::TakeOff => {
                c.throttle = 1.0;
                c.flaps = 0.33;
                c.yaw = (wrap(self.yaw0 - p.yaw()) * 4.0).clamp(-1.0, 1.0);
                if !p.on_ground && p.agl > 12.0 {
                    self.phase = Phase::Climb;
                }
            }
            Phase::Climb => {
                c.throttle = 1.0;
                (c.roll, _) = hold(self.yaw0, alt);
                c.pitch = 0.6;
                c.flaps = if p.agl < 60.0 { 0.33 } else { 0.0 };
                if p.agl > 110.0 {
                    self.phase = Phase::Route;
                }
            }
            Phase::Route => {
                let w = self.route[0];
                let d = [w[0] - p.pos.x as f32, w[1] - p.pos.z as f32];
                let dist = d[0].hypot(d[1]);
                let last = self.route.len() == 1;
                let (t, dir) = unit(&self.dest, self.reverse);
                let to_t = (t[0] - w[0]).hypot(t[1] - w[1]);
                let gate = self.dest.y + to_t * if self.dest.w < 40.0 { 0.078 } else { 0.055 };
                // 목적지에 가까워질수록 접근 고도로
                let y = if last { gate.max(gate + (dist - 1500.0).max(0.0) * 0.06).min(self.cruise.max(gate)) } else { self.cruise.min(gate + 120.0).max(gate) }.max(floor);
                (c.roll, c.pitch) = hold(d[0].atan2(-d[1]), y);
                c.throttle = ((if last && dist < 2500.0 { 36.0 } else { 50.0 } - v) * 0.12 + 0.55).clamp(0.0, 1.0);
                c.flaps = if last && dist < 1800.0 { 0.33 } else { 0.0 };
                if dist < if last { 420.0 } else { 520.0 } || (last && dist < 1800.0 && d[0] * dir[0] + d[1] * dir[1] < 0.0) {
                    self.route.remove(0);
                    if self.route.is_empty() {
                        self.phase = Phase::Approach;
                    }
                }
            }
            Phase::Approach => {
                let Some(g) = Glide::of(p, &self.dest) else { return c };
                let (b, path) = g.command(p);
                c.roll = b / 0.78;
                c.pitch = if path > 0.0 { path / 0.20 } else { path / 0.24 };
                c.flaps = 1.0;
                let vt = if self.dest.w < 40.0 { 30.0 } else { 32.0 };
                c.throttle = ((vt - v) * 0.16 + 0.36).clamp(0.0, 1.0);
                if p.agl < 7.0 {
                    c.throttle = 0.0;
                }
                if p.on_ground {
                    self.phase = Phase::Rollout;
                }
            }
            Phase::Rollout => {
                c.flaps = 1.0;
                c.brake = 0.65;
                if let Some(g) = Glide::of(p, &self.dest) {
                    c.yaw = ((g.yaw - p.yaw()).sin() * 3.0 - g.off * 0.05).clamp(-1.0, 1.0);
                }
                if p.vel.length() < 0.5 {
                    self.phase = Phase::Done;
                }
            }
            Phase::Done => c.brake = 1.0,
        }
        c
    }
}
/// 두 점 사이 지형에서 안전한 최저 고도.
pub fn terrain_floor(w: &seoul_world::World, p: DVec3, yaw: f32) -> f32 {
    let mut top = 0.0f32;
    for i in 0..14 {
        let d = i as f32 * 180.0;
        for s in [-120.0, 0.0, 120.0] {
            top = top.max(w.height(p.x as f32 + yaw.sin() * d + yaw.cos() * s, p.z as f32 - yaw.cos() * d + yaw.sin() * s));
        }
    }
    top + 90.0
}
