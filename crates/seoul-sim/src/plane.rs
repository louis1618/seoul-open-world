//! 단발 경비행기 6자유도 모델. 공력 계수는 172급 경비행기의 공개된 선형 미계수를 쓰고, 실속은 평판 모델과 섞는다.
use crate::{Assist, Env, approach, wrap};
use glam::{DVec3, Quat, Vec3};
use seoul_world::{collide::Surface, data::Runway};

pub const MASS: f32 = 1060.0;
const S: f32 = 16.2;
const B: f32 = 11.0;
const C: f32 = 1.49;
const IXX: f32 = 1285.0;
const IYY: f32 = 1825.0;
const IZZ: f32 = 2667.0;
const RHO0: f32 = 1.225;
pub const VS: f32 = 25.0;
/// 바퀴 접지점 (기체 좌표): 앞, 왼쪽, 오른쪽
pub const GEAR: [Vec3; 3] = [Vec3::new(0.0, -1.22, -1.15), Vec3::new(-1.3, -1.22, 0.48), Vec3::new(1.3, -1.22, 0.48)];
pub const GEAR_H: f32 = 1.22;
const DT: f32 = 1.0 / 240.0;

#[derive(Clone, Copy, Default, Debug)]
pub struct PlaneInput {
    /// 당기면(기수 올림) +1
    pub pitch: f32,
    /// 오른쪽 기울임 +1
    pub roll: f32,
    /// 오른쪽 +1
    pub yaw: f32,
    /// 0~1 목표 출력
    pub throttle: f32,
    /// 0~1
    pub flaps: f32,
    pub brake: f32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct PlaneEvents {
    pub touchdown: Option<f32>,
    pub crash: bool,
}
#[derive(Clone)]
pub struct Plane {
    pub pos: DVec3,
    pub rot: Quat,
    pub vel: Vec3,
    /// 기체 좌표 각속도 (x 기수 올림 +, y 왼쪽 선회 +, z 왼쪽 기울임 +)
    pub ang: Vec3,
    pub throttle: f32,
    pub flaps: f32,
    pub prop: f32,
    pub rpm: f32,
    pub assist: Assist,
    /// 안내(활주로 유도)를 받을 활주로.
    pub guide: Option<Runway>,
    pub airspeed: f32,
    pub alpha: f32,
    pub stall: bool,
    pub on_ground: bool,
    pub agl: f32,
    /// 조종면 각 (화면용): 승강타, 도움날개, 방향타
    pub surfaces: Vec3,
    pub trim: f32,
    pub events: PlaneEvents,
    pub airborne_time: f32,
    integ: f32,
    acc: f32,
}

impl Plane {
    pub fn new(pos: DVec3, yaw: f32) -> Self {
        Plane { pos, rot: Quat::from_rotation_y(-yaw), vel: Vec3::ZERO, ang: Vec3::ZERO, throttle: 0.0, flaps: 0.0, prop: 0.0, rpm: 700.0, assist: Assist::Easy, guide: None, airspeed: 0.0, alpha: 0.0, stall: false, on_ground: true, agl: 0.0, surfaces: Vec3::ZERO, trim: 0.0, events: PlaneEvents::default(), airborne_time: 0.0, integ: 0.0, acc: 0.0 }
    }
    /// 활주로 시작점에 세운다.
    pub fn on_runway(r: &Runway, reverse: bool, env: &dyn Env) -> Self {
        let (a, b) = if reverse { (r.b, r.a) } else { (r.a, r.b) };
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let off = if l < 2000.0 { 15.0 } else { 60.0 };
        let (x, z) = (a[0] + d[0] * off, a[1] + d[1] * off);
        let y = env.ground(x, z, r.y + 1.0).y;
        Plane::new(DVec3::new(x as f64, (y + GEAR_H - 0.03) as f64, z as f64), d[0].atan2(-d[1]))
    }
    /// 공중에서 바로 시작.
    pub fn in_air(pos: DVec3, yaw: f32, speed: f32) -> Self {
        let mut p = Plane::new(pos, yaw);
        p.vel = p.forward() * speed;
        p.throttle = 0.62;
        p.airspeed = speed;
        p.on_ground = false;
        p.airborne_time = 60.0;
        p
    }
    /// 화면에 그릴 자리 (남은 시간만큼 앞당긴다).
    pub fn shown(&self) -> (DVec3, Quat) {
        (self.pos + (self.vel * self.acc).as_dvec3(), (self.rot * Quat::from_scaled_axis(self.ang * self.acc)).normalize())
    }
    pub fn forward(&self) -> Vec3 {
        self.rot * Vec3::NEG_Z
    }
    pub fn right(&self) -> Vec3 {
        self.rot * Vec3::X
    }
    pub fn up(&self) -> Vec3 {
        self.rot * Vec3::Y
    }
    pub fn yaw(&self) -> f32 {
        crate::heading(self.forward())
    }
    pub fn pitch(&self) -> f32 {
        self.forward().y.clamp(-1.0, 1.0).asin()
    }
    /// 오른쪽으로 기울면 +
    pub fn bank(&self) -> f32 {
        let f = self.forward();
        let h = f.cross(Vec3::Y).normalize_or(self.right());
        let u = self.up();
        (u.dot(h)).atan2(u.dot(h.cross(f)))
    }
    pub fn stall_speed(&self) -> f32 {
        VS - 3.4 * self.flaps
    }

    pub fn step(&mut self, dt: f32, inp: &PlaneInput, env: &dyn Env) {
        self.events = PlaneEvents::default();
        self.acc = (self.acc + dt).min(0.1);
        while self.acc >= DT {
            self.acc -= DT;
            self.sub(inp, env);
            if self.events.crash {
                break;
            }
        }
        // 건물 충돌
        if !self.on_ground {
            for (o, r) in [(Vec3::new(0.0, 0.1, -1.2), 0.9f32), (Vec3::new(0.0, 0.2, 2.6), 0.7), (Vec3::new(-4.6, 0.9, -0.2), 0.7), (Vec3::new(4.6, 0.9, -0.2), 0.7)] {
                let p = self.pos + (self.rot * o).as_dvec3();
                if env.push_out(p.x as f32, p.z as f32, p.y as f32 - 0.5, 1.0, r).is_some() {
                    self.events.crash = true;
                }
            }
        }
    }

    /// 보조 기능을 거친 조종면 명령: (승강타, 도움날개, 방향타) -1~1
    fn controls(&mut self, inp: &PlaneInput) -> (f32, f32, f32) {
        let (mut e, mut a, mut r) = (inp.pitch.clamp(-1.0, 1.0), inp.roll.clamp(-1.0, 1.0), inp.yaw.clamp(-1.0, 1.0));
        let v = self.airspeed.max(8.0);
        let q = (45.0 / v).clamp(0.55, 2.2).powi(2);
        if self.assist == Assist::Real {
            return (e + self.trim, a, r);
        }
        // 옆미끄럼 없는 선회
        let beta = self.vel.dot(self.right()).atan2(v);
        if !self.on_ground {
            r = (r + beta * 2.6 + self.ang.y * 0.35 * q.sqrt()).clamp(-1.0, 1.0);
        }
        let warn = self.stall_speed() * 1.12;
        if self.assist == Assist::Standard {
            // 자동 트림 + 실속 방지
            if e.abs() < 0.05 && !self.on_ground {
                self.trim = (self.trim - (self.vel.y / v).clamp(-0.3, 0.3) * 0.5 * DT).clamp(-0.5, 0.5);
            }
            e = e * 0.8 + self.trim - self.ang.x * 0.5;
            if self.alpha > 0.21 {
                e = e.min(-(self.alpha - 0.21) * 9.0);
            }
            return (e.clamp(-1.0, 1.0), a, r);
        }
        // --- 쉬움: 막대는 기울기와 상승각을 정하고, 놓으면 수평으로 돌아온다 ---
        let mut bank_t = a * 0.78;
        let mut path_t = if e >= 0.0 { e * 0.20 } else { e * 0.24 };
        if self.on_ground {
            // 이륙 활주: 속도가 붙으면 살짝 들어 준다
            let lift = if inp.throttle > 0.5 && self.airspeed > self.stall_speed() * 1.12 { 0.11 } else { 0.0 };
            let want = if e < -0.1 { -0.02 } else { (e * 0.18).max(lift) };
            let cmd = ((want - self.pitch()) * 5.0 - self.ang.x * 1.6) * q.min(1.6);
            return (cmd.clamp(-1.0, 1.0), ((-self.bank()) * 2.0).clamp(-1.0, 1.0), r);
        }
        if let Some(rw) = self.guide.clone() {
            if let Some((b, p)) = self.guidance(&rw) {
                let (ka, ke) = ((1.0 - a.abs() * 1.6).max(0.0), (1.0 - e.abs() * 1.6).max(0.0));
                bank_t = bank_t * (1.0 - ka) + b * ka;
                path_t = path_t * (1.0 - ke) + p * ke;
            }
        }
        // 이륙 직후에는 바퀴가 다시 닿지 않도록 떠오른다
        if self.agl < 25.0 && inp.throttle > 0.7 && self.airspeed > self.stall_speed() * 1.12 && e > -0.2 && self.vel.y > -1.5 {
            path_t = path_t.max(0.085);
        }
        // 속도가 모자라면 기수를 내려 속도를 지킨다
        let low = ((warn * 1.12 - self.airspeed) / 6.0).clamp(0.0, 1.0);
        if self.agl > 8.0 {
            path_t = path_t.min(0.12 - low * 0.26);
        }
        let climb = self.vel.y.atan2(v);
        // 땅이 가까우면 너무 빠르게 내려가지 않는다
        if self.agl < 60.0 {
            path_t = path_t.max(-(0.05 + self.agl * 0.0030));
        }
        if self.agl < 7.0 && self.vel.y < 0.0 && inp.throttle < 0.55 {
            // 착륙 직전 부드럽게 들어 올리기
            path_t = path_t.max(-(0.4 + self.agl * 0.16) / v);
        }
        let bank = self.bank();
        let perr = path_t - climb;
        self.integ = (self.integ + perr * DT * 0.9).clamp(-0.22, 0.22);
        let want_alpha = (0.02 + perr * 1.35 + self.integ + 0.045 * (1.0 / bank.cos().max(0.5) - 1.0) * 3.0).clamp(-0.12, 0.20 - low * 0.03);
        let cmd = ((want_alpha - self.alpha) * 4.6 - self.ang.x * 1.25 + (want_alpha * 0.69)) * q.min(1.9);
        let rate = (bank_t - bank).clamp(-0.6, 0.6) * 1.7;
        a = ((rate + self.ang.z) * 1.15 * q.sqrt()).clamp(-1.0, 1.0);
        (cmd.clamp(-1.0, 1.0), a, r)
    }

    /// 활주로 유도: 접근 구역에 들어오면 (목표 기울기, 목표 상승각).
    pub fn guidance(&self, rw: &Runway) -> Option<(f32, f32)> {
        let g = Glide::of(self, rw)?;
        // 여의도는 남서쪽에 높은 건물이 있어 한강 쪽에서 들어올 때만 유도한다
        if rw.w < 40.0 && g.threshold == rw.a {
            return None;
        }
        if g.dist > 6500.0 || g.off.abs() > 260.0 + g.dist * 0.22 || g.angle.abs() > 0.9 || self.agl > 700.0 || g.dist < -rw_len(rw) * 0.75 {
            return None;
        }
        Some(g.command(self))
    }

    fn sub(&mut self, inp: &PlaneInput, env: &dyn Env) {
        let (f, r, u) = (self.forward(), self.right(), self.up());
        let gnd = env.ground(self.pos.x as f32, self.pos.z as f32, self.pos.y as f32);
        self.agl = self.pos.y as f32 - gnd.y - GEAR_H;
        let near = (1.0 - self.agl / 300.0).clamp(0.15, 1.0);
        let air = self.vel - env.wind() * (1.25 - 0.4 * near);
        let (vf, vr, vu) = (air.dot(f), air.dot(r), air.dot(u));
        let v = air.length().max(0.1);
        self.airspeed = v;
        self.alpha = if v > 4.0 { (-vu).atan2(vf.max(0.5)) } else { 0.0 };
        let beta = if v > 4.0 { (vr / v).clamp(-1.0, 1.0).asin() } else { 0.0 };
        self.flaps = approach(self.flaps, inp.flaps.clamp(0.0, 1.0), DT * 0.25);
        let mut thr = inp.throttle.clamp(0.0, 1.0);
        if self.assist == Assist::Easy && !self.on_ground && self.agl > 25.0 {
            // 실속 방지 출력
            thr = thr.max(((self.stall_speed() * 1.32 - v) / 6.0).clamp(0.0, 0.9));
        }
        self.throttle = approach(self.throttle, thr, DT * 0.9);
        let (de, da, dr) = self.controls(inp);
        self.surfaces = Vec3::new(approach(self.surfaces.x, de, DT * 7.0), approach(self.surfaces.y, da, DT * 7.0), approach(self.surfaces.z, dr, DT * 6.0));
        let (el, ai, ru) = (self.surfaces.x * 0.42, self.surfaces.y * 0.30, self.surfaces.z * 0.28);

        let rho = RHO0 * (-(self.pos.y as f32) / 10_400.0).exp();
        let qs = 0.5 * rho * v * v * S;
        let (p, q, y) = (-self.ang.z, self.ang.x, -self.ang.y); // 표준 기호: 오른쪽 기울임, 기수 올림, 오른쪽 선회
        let hv = 1.0 / (2.0 * v.max(12.0));
        let a = self.alpha;
        // 실속 혼합
        let crit = 0.285 - 0.03 * self.flaps;
        let sig = |x: f32| 1.0 / (1.0 + (-x * 42.0).exp());
        let st = sig(a - crit) + sig(-a - 0.26);
        self.stall = st > 0.4 && v > 8.0 && !self.on_ground;
        let ge = (1.0 - (self.agl / 9.0).clamp(0.0, 1.0)) * 0.10;
        let cl_lin = 0.31 + 5.0 * a + 0.62 * self.flaps + 3.9 * q * C * hv + 0.43 * el;
        let cl = (cl_lin * (1.0 - st) + st * 1.1 * (2.0 * a).sin()) * (1.0 + ge);
        let cd = 0.029 + 0.052 * cl_lin.min(1.7).powi(2) * (1.0 - st) * (1.0 - ge * 3.0) + 0.055 * self.flaps + st * 1.6 * a.sin().powi(2) + 0.18 * beta * beta;
        let cy = -0.31 * beta - 0.187 * ru + 0.21 * y * B * hv;
        let cl_r = -0.089 * beta - 0.47 * p * B * hv + (0.096 + 0.1 * a) * y * B * hv + 0.178 * ai * (1.0 - st * 0.6) + 0.0147 * -ru + st * (self.pos.x as f32 * 0.37).sin() * 0.012;
        let cm = 0.036 - 0.89 * a - 12.4 * q * C * hv + 1.28 * el * (1.0 - st * 0.3) - 0.06 * self.flaps - st * 0.18;
        let cn = 0.065 * beta - 0.03 * p * B * hv - 0.099 * y * B * hv - 0.03 * ai * a.clamp(-0.3, 0.3) + 0.0657 * ru;

        let dir = air / v;
        let lift_dir = r.cross(dir).normalize_or(u);
        let mut force = lift_dir * (qs * cl) - dir * (qs * cd) + r * (qs * cy);
        let dens = rho / RHO0;
        let thrust = self.throttle * (3050.0 - 24.0 * vf.max(0.0)).max(0.0) * dens;
        force += f * thrust;
        force += Vec3::NEG_Y * (MASS * 9.81);
        let mut mom = Vec3::new(qs * C * cm, -qs * B * cn, -qs * B * cl_r); // 기체 좌표 x,y,z
        self.rpm += ((720.0 + 1850.0 * self.throttle + vf.max(0.0) * 6.0) - self.rpm) * DT * 3.0;
        self.prop = (self.prop + self.rpm / 60.0 * std::f32::consts::TAU * DT) % std::f32::consts::TAU;

        // --- 바퀴 ---
        let was = self.on_ground;
        let mut touched = 0;
        let inv = self.rot.inverse();
        for (i, g) in GEAR.iter().enumerate() {
            let at = self.rot * *g;
            let w = self.pos + at.as_dvec3();
            let gr = env.ground(w.x as f32, w.z as f32, w.y as f32 + 0.5);
            let pen = gr.y - w.y as f32;
            if pen <= 0.0 {
                continue;
            }
            if gr.surface == Surface::Water {
                self.events.crash = self.events.crash || pen > 0.4;
                continue;
            }
            touched += 1;
            let n = Vec3::from(gr.normal);
            let pv = self.vel + self.rot * self.ang.cross(*g);
            let (k, c) = if i == 0 { (42_000.0, 4200.0) } else { (78_000.0, 9500.0) };
            let vn = pv.dot(n);
            let load = (k * pen.min(0.5) - c * vn.clamp(-5.0, 5.0)).clamp(0.0, 60_000.0);
            let steer = if i == 0 { inp.yaw.clamp(-1.0, 1.0) * (0.42 / (1.0 + v * 0.10)) + if self.assist == Assist::Easy { inp.roll * 0.30 / (1.0 + v * 0.10) } else { 0.0 } } else { 0.0 };
            let fw = Quat::from_axis_angle(u, -steer) * f;
            let fw = (fw - n * fw.dot(n)).normalize_or(f);
            let sd = fw.cross(n);
            let (vx, vy) = (pv.dot(fw), pv.dot(sd));
            let mu = 0.85 * env.grip() * if gr.surface == Surface::Road || gr.surface == Surface::Walk { 1.0 } else { 0.7 };
            let side = (-vy * 3400.0).clamp(-mu * load, mu * load);
            let brk = if i > 0 { inp.brake.clamp(0.0, 1.0) * 0.48 * env.grip() } else { 0.0 };
            let roll = if gr.surface == Surface::Grass || gr.surface == Surface::Dirt { 0.07 } else { 0.022 };
            let long = -(vx * 2400.0).clamp(-(brk + roll) * load, (brk + roll) * load);
            let ft = n * load + fw * long + sd * side;
            force += ft;
            mom += g.cross(inv * ft);
        }
        if touched > 0 && !was && self.airborne_time > 1.5 {
            let sink = -self.vel.y;
            self.events.touchdown = Some(sink);
            if sink > 6.0 || self.bank().abs() > 0.6 || self.pitch() < -0.3 {
                self.events.crash = true;
            }
        }
        self.on_ground = touched > 0;
        self.airborne_time = if self.on_ground { 0.0 } else { self.airborne_time + DT };

        // --- 적분 ---
        self.vel += force / MASS * DT;
        let w = self.ang;
        let gyro = Vec3::new((IYY_(1) - IYY_(2)) * w.y * w.z, (IYY_(2) - IYY_(0)) * w.z * w.x, (IYY_(0) - IYY_(1)) * w.x * w.y);
        self.ang += (mom + gyro) / Vec3::new(IYY, IZZ, IXX) * DT;
        if self.on_ground {
            self.ang.y *= 1.0 - 1.5 * DT;
            self.ang.z *= 1.0 - 2.0 * DT;
        }
        self.ang = self.ang.clamp_length_max(6.0);
        if self.on_ground && inp.throttle < 0.05 && self.vel.length() < 0.25 {
            self.vel.x = 0.0;
            self.vel.z = 0.0;
        }
        let from = self.pos;
        self.pos += (self.vel * DT).as_dvec3();
        self.rot = (self.rot * Quat::from_scaled_axis(self.ang * DT)).normalize();
        // 동체가 땅에 닿음
        let belly = self.pos.y as f32 - gnd.y;
        if belly < 0.45 || (belly < 2.4 && self.bank().abs() > 0.9) {
            self.events.crash = true;
        }
        for t in [Vec3::new(-5.4, 0.75, -0.2), Vec3::new(5.4, 0.75, -0.2)] {
            if self.agl < 8.0 {
                let p = self.pos + (self.rot * t).as_dvec3();
                if (p.y as f32) < env.ground(p.x as f32, p.z as f32, p.y as f32 + 0.5).y {
                    self.events.crash = true;
                }
            }
        }
        if !self.pos.is_finite() || !self.vel.is_finite() || !self.rot.is_finite() || !self.ang.is_finite() {
            self.pos = from;
            self.events.crash = true;
        }
    }
}
#[allow(non_snake_case)]
fn IYY_(i: usize) -> f32 {
    [IYY, IZZ, IXX][i]
}
fn rw_len(r: &Runway) -> f32 {
    (r.b[0] - r.a[0]).hypot(r.b[1] - r.a[1])
}

/// 활주로에 대한 상대 위치. 가까운 쪽 진입 방향을 스스로 고른다.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    /// 접지 목표점까지 남은 거리 (지나면 음수)
    pub dist: f32,
    /// 중심선에서 오른쪽으로 벗어난 거리
    pub off: f32,
    /// 활주로 방향과 기수의 차이
    pub angle: f32,
    /// 활강 경로보다 높은 정도
    pub high: f32,
    pub yaw: f32,
    pub threshold: [f32; 2],
}
impl Glide {
    pub fn of(p: &Plane, r: &Runway) -> Option<Glide> {
        let l = rw_len(r);
        let d = [(r.b[0] - r.a[0]) / l, (r.b[1] - r.a[1]) / l];
        let track = crate::heading(if p.airspeed > 5.0 && p.vel.length() > 5.0 { p.vel } else { p.forward() });
        let y0 = d[0].atan2(-d[1]);
        let (d, t, yaw) = if wrap(track - y0).abs() <= std::f32::consts::FRAC_PI_2 { (d, r.a, y0) } else { ([-d[0], -d[1]], r.b, wrap(y0 + std::f32::consts::PI)) };
        let aim = if l < 2000.0 { 90.0 } else { 300.0 };
        let q = [p.pos.x as f32 - t[0], p.pos.z as f32 - t[1]];
        let along = q[0] * d[0] + q[1] * d[1];
        let off = -q[0] * d[1] + q[1] * d[0];
        let dist = aim - along;
        let slope = if l < 2000.0 { 0.075 } else { 0.055 };
        Some(Glide { dist, off, angle: wrap(track - yaw), high: p.pos.y as f32 - GEAR_H - r.y - dist.max(0.0) * slope, yaw, threshold: t })
    }
    pub fn command(&self, p: &Plane) -> (f32, f32) {
        let v = p.airspeed.max(15.0);
        // 중심선으로 부드럽게 붙는다
        let want = (-self.off / (v * 5.5).max(60.0)).clamp(-0.55, 0.55);
        let bank = ((want - self.angle) * 1.5).clamp(-0.45, 0.45) * if p.agl < 12.0 { 0.45 } else { 1.0 };
        let slope = 0.062;
        let path = (-slope - self.high / (v * 5.0)).clamp(-0.13, 0.02);
        (bank, if self.dist > 0.0 { path } else { path.min(-0.02) })
    }
}
