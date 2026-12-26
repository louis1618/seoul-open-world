//! 걷는 사람.
use crate::{Env, approach};
use glam::{DVec3, Vec2, Vec3};
use seoul_world::collide::Surface;

#[derive(Clone, Copy, Default, Debug)]
pub struct WalkInput {
    /// 월드 기준 이동 방향(x=동, y=남)과 세기 0~1
    pub dir: Vec2,
    pub run: bool,
    pub jump: bool,
}
#[derive(Clone, Debug)]
pub struct Walker {
    /// 발바닥 위치.
    pub pos: DVec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub grounded: bool,
    pub surface: Surface,
    /// 걸음 거리 누적 (동작 맞춤용).
    pub travel: f32,
}
pub const RADIUS: f32 = 0.28;
pub const HEIGHT: f32 = 1.75;
pub const WALK: f32 = 1.7;
pub const RUN: f32 = 4.6;

impl Walker {
    pub fn new(pos: DVec3, yaw: f32) -> Self {
        Walker { pos, vel: Vec3::ZERO, yaw, grounded: true, surface: Surface::Walk, travel: 0.0 }
    }
    pub fn speed(&self) -> f32 {
        Vec2::new(self.vel.x, self.vel.z).length()
    }
    pub fn step(&mut self, dt: f32, inp: &WalkInput, env: &dyn Env) {
        let n = (dt / (1.0 / 120.0)).ceil().clamp(1.0, 16.0);
        for _ in 0..n as i32 {
            self.sub(dt.min(0.13) / n, inp, env);
        }
    }
    fn sub(&mut self, dt: f32, inp: &WalkInput, env: &dyn Env) {
        let dir = inp.dir.clamp_length_max(1.0);
        let want = dir * if inp.run { RUN } else { WALK };
        let acc = if self.grounded { 14.0 } else { 3.0 } * dt;
        self.vel.x = approach(self.vel.x, want.x, acc);
        self.vel.z = approach(self.vel.z, want.y, acc);
        if dir.length() > 0.05 {
            let t = dir.x.atan2(-dir.y);
            let d = crate::wrap(t - self.yaw);
            self.yaw = crate::wrap(self.yaw + d * (1.0 - (-11.0 * dt).exp()));
        }
        if inp.jump && self.grounded {
            self.vel.y = 4.3;
            self.grounded = false;
        }
        self.vel.y -= 9.81 * dt;
        let from = self.pos;
        let mut p = self.pos + (self.vel * dt).as_dvec3();
        for _ in 0..3 {
            let Some(d) = env.push_out(p.x as f32, p.z as f32, p.y as f32, HEIGHT, RADIUS) else { break };
            p.x += d[0] as f64;
            p.z += d[1] as f64;
        }
        let g = env.ground(p.x as f32, p.z as f32, p.y as f32 + 0.2);
        // 물과 난간 밖으로는 걸어 나가지 않는다
        let here = env.ground(from.x as f32, from.z as f32, from.y as f32 + 0.2);
        let drop = here.deck && self.grounded && from.y as f32 - g.y > 1.2;
        if (g.surface == Surface::Water && here.surface != Surface::Water) || drop {
            p.x = from.x;
            p.z = from.z;
            self.vel.x = 0.0;
            self.vel.z = 0.0;
        }
        let g = env.ground(p.x as f32, p.z as f32, p.y as f32 + 0.2);
        let gy = g.y as f64;
        if p.y <= gy || (self.grounded && p.y - gy < 0.35 && self.vel.y <= 0.0) {
            // 턱을 오를 때는 부드럽게
            p.y = if gy - from.y > 0.02 { (from.y + 2.2 * dt as f64).min(gy).max(gy - 0.35) } else { gy };
            self.vel.y = 0.0;
            self.grounded = true;
        } else {
            self.grounded = false;
        }
        self.surface = g.surface;
        self.travel += ((p.x - from.x).hypot(p.z - from.z)) as f32;
        if p.is_finite() {
            self.pos = p;
        }
    }
}
