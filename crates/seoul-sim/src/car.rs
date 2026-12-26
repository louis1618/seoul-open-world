//! 네 바퀴 차량: 서스펜션, 타이어 미끄러짐, 하중 이동, 엔진과 변속.
use crate::{Assist, Env, Obstacle, approach, wrap};
use glam::{DVec3, Quat, Vec3};
use seoul_world::collide::Surface;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drive {
    Front,
    Rear,
    All,
}
#[derive(Clone, Debug)]
pub struct CarSpec {
    pub name: &'static str,
    pub mass: f32,
    /// 앞뒤 축 거리의 반, 좌우 바퀴 거리의 반.
    pub half_base: f32,
    pub half_track: f32,
    pub cg: f32,
    pub radius: f32,
    pub half_len: f32,
    pub half_wid: f32,
    pub torque: f32,
    pub redline: f32,
    pub gears: &'static [f32],
    pub final_drive: f32,
    pub drive: Drive,
    pub mu: f32,
    pub spring: f32,
    pub cda: f32,
    pub downforce: f32,
}
impl CarSpec {
    pub fn sedan() -> Self {
        CarSpec { name: "한결 S (승용차)", mass: 1520.0, half_base: 1.42, half_track: 0.80, cg: 0.54, radius: 0.335, half_len: 2.42, half_wid: 0.93, torque: 265.0, redline: 6400.0, gears: &[3.9, 2.45, 1.63, 1.21, 0.95, 0.74], final_drive: 3.6, drive: Drive::Front, mu: 1.0, spring: 34_000.0, cda: 0.66, downforce: 0.0 }
    }
    pub fn sport() -> Self {
        CarSpec { name: "비류 GT (스포츠카)", mass: 1440.0, half_base: 1.30, half_track: 0.83, cg: 0.45, radius: 0.345, half_len: 2.26, half_wid: 0.96, torque: 520.0, redline: 7600.0, gears: &[3.4, 2.2, 1.6, 1.24, 1.0, 0.82, 0.68], final_drive: 3.7, drive: Drive::Rear, mu: 1.22, spring: 56_000.0, cda: 0.62, downforce: 0.9 }
    }
    pub fn taxi() -> Self {
        CarSpec { name: "가온 택시", mass: 1580.0, torque: 240.0, half_len: 2.45, ..Self::sedan() }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct CarInput {
    /// 0~1
    pub throttle: f32,
    pub brake: f32,
    /// -1 왼쪽 ~ 1 오른쪽
    pub steer: f32,
    pub handbrake: bool,
    pub shift_up: bool,
    pub shift_down: bool,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Wheel {
    /// 바퀴가 딛는 높이: 턱을 만나면 단번에 뛰지 않고 타고 오른다
    tread: Option<f32>,
    /// 스프링이 눌린 길이.
    pub comp: f32,
    pub omega: f32,
    pub angle: f32,
    pub load: f32,
    pub contact: bool,
    pub slip: f32,
    pub surface: Option<Surface>,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct CarEvents {
    /// 이번 계산에서 가장 큰 충격 속도(m/s).
    pub impact: f32,
    pub drowned: bool,
}
#[derive(Clone)]
pub struct Car {
    pub spec: CarSpec,
    pub pos: DVec3,
    pub rot: Quat,
    pub vel: Vec3,
    pub ang: Vec3,
    pub wheels: [Wheel; 4],
    pub steer: f32,
    /// 0 후진, 1.. 전진
    pub gear: usize,
    pub rpm: f32,
    pub shift_wait: f32,
    pub assist: Assist,
    pub wet_time: f32,
    pub events: CarEvents,
    pub throttle_out: f32,
    pub brake_lamp: bool,
    hold: bool,
    acc: f32,
}
pub const REST: f32 = 0.30;
const DT: f32 = 1.0 / 240.0;

impl Car {
    pub fn new(spec: CarSpec, pos: DVec3, yaw: f32) -> Self {
        Car { spec, pos, rot: Quat::from_rotation_y(-yaw), vel: Vec3::ZERO, ang: Vec3::ZERO, wheels: Default::default(), steer: 0.0, gear: 1, rpm: 800.0, shift_wait: 0.0, assist: Assist::Easy, wet_time: 0.0, events: CarEvents::default(), throttle_out: 0.0, brake_lamp: false, hold: true, acc: 0.0 }
    }
    /// 땅 위에 바르게 놓는다.
    pub fn place(&mut self, env: &dyn Env, x: f64, z: f64, ref_y: f32, yaw: f32) {
        let g = env.ground(x as f32, z as f32, ref_y);
        let up = Vec3::from(g.normal);
        self.pos = DVec3::new(x, (g.y + self.ride()) as f64, z);
        self.rot = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(-yaw);
        self.vel = Vec3::ZERO;
        self.ang = Vec3::ZERO;
        self.wheels = Default::default();
        self.gear = 1;
        self.wet_time = 0.0;
        self.steer = 0.0;
        self.hold = true;
    }
    /// 정지했을 때 무게중심 높이.
    pub fn ride(&self) -> f32 {
        self.spec.cg
    }
    /// 화면에 그릴 자리: 물리 계산이 아직 못 따라간 몇 밀리초를 메운다.
    pub fn shown(&self) -> (DVec3, Quat) {
        (self.pos + (self.vel * self.acc).as_dvec3(), (Quat::from_scaled_axis(self.ang * self.acc) * self.rot).normalize())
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
    /// 앞으로 가는 속도 (m/s, 뒤로 가면 음수).
    pub fn speed(&self) -> f32 {
        self.vel.dot(self.forward())
    }
    /// 바퀴 중심 위치 (차체 좌표). 순서: 앞왼 앞오 뒤왼 뒤오
    pub fn hub(&self, i: usize) -> Vec3 {
        self.mount(i) - Vec3::Y * (REST + self.static_comp() - self.wheels[i].comp.min(REST))
    }
    fn mount(&self, i: usize) -> Vec3 {
        let s = &self.spec;
        // 정지 상태에서 바퀴 바닥이 무게중심 아래 cg에 오도록
        let y = -s.cg + s.radius + REST;
        Vec3::new(if i % 2 == 0 { -s.half_track } else { s.half_track }, y, if i < 2 { -s.half_base } else { s.half_base })
    }
    fn static_comp(&self) -> f32 {
        self.spec.mass * 9.81 / 4.0 / self.spec.spring
    }

    pub fn step(&mut self, dt: f32, input: &CarInput, env: &dyn Env, obs: &[Obstacle]) {
        self.events = CarEvents::default();
        self.acc = (self.acc + dt).min(0.1);
        while self.acc >= DT {
            self.sub(input, env, obs);
            self.acc -= DT;
        }
    }

    fn sub(&mut self, inp: &CarInput, env: &dyn Env, obs: &[Obstacle]) {
        let s = self.spec.clone();
        let (f, r, u) = (self.forward(), self.right(), self.up());
        let v = self.speed();
        let easy = self.assist == Assist::Easy;
        let abs_tc = self.assist != Assist::Real;
        let grip = env.grip() * s.mu;

        // --- 페달 해석: 멈춘 상태에서 브레이크를 계속 밟으면 후진 ---
        let (mut thr, mut brk) = (inp.throttle.clamp(0.0, 1.0), inp.brake.clamp(0.0, 1.0));
        if self.gear == 0 {
            if thr > 0.05 && v > -0.6 {
                self.gear = 1;
            } else {
                std::mem::swap(&mut thr, &mut brk);
            }
        } else if brk > 0.3 && thr < 0.05 && v.abs() < 0.5 && self.shift_wait <= 0.0 {
            self.gear = 0;
            self.shift_wait = 0.25;
            std::mem::swap(&mut thr, &mut brk);
        }

        if self.gear == 0 && v < -9.0 {
            thr = 0.0;
        }

        // --- 조향 ---
        let hv = v.abs();
        let max_ang = match self.assist {
            // 속도가 오를수록 타이어가 버틸 수 있는 만큼만 꺾는다
            Assist::Real => 0.60 / (1.0 + hv * 0.022),
            _ => (0.60f32).min((1.15 * grip * 9.81 * 2.0 * s.half_base / (hv * hv).max(1.0)).atan() + 0.045),
        };
        let mut target = inp.steer.clamp(-1.0, 1.0) * max_ang;
        if self.assist != Assist::Real && v > 6.0 {
            // 미끄러질 때 자동으로 맞대응 조향
            let slip = self.vel.dot(r).atan2(v);
            if slip.abs() > 0.05 {
                target += (slip * if easy { 0.85 } else { 0.5 }).clamp(-0.35, 0.35);
            }
        }
        self.steer = approach(self.steer, target.clamp(-0.62, 0.62), DT * if self.assist == Assist::Real { 1.7 } else { 2.0 / (1.0 + hv * 0.02) });

        // --- 변속과 엔진 ---
        self.shift_wait = (self.shift_wait - DT).max(0.0);
        let driven: &[usize] = match s.drive {
            Drive::Front => &[0, 1],
            Drive::Rear => &[2, 3],
            Drive::All => &[0, 1, 2, 3],
        };
        let wo = driven.iter().map(|i| self.wheels[*i].omega).sum::<f32>() / driven.len() as f32;
        let ratio = if self.gear == 0 { -3.6 } else { s.gears[self.gear - 1] } * s.final_drive;
        let rpm = (wo * ratio * 60.0 / std::f32::consts::TAU).abs().max(850.0 + thr * 900.0);
        self.rpm += (rpm.min(s.redline * 1.02) - self.rpm) * (DT * 14.0).min(1.0);
        if self.gear > 0 && self.shift_wait <= 0.0 {
            let auto = self.assist != Assist::Real;
            let up_at = s.redline * (0.42 + 0.50 * thr);
            let road = (v.max(0.0) / s.radius * s.final_drive) * 60.0 / std::f32::consts::TAU;
            if ((auto && road * s.gears[self.gear - 1] > up_at) || inp.shift_up) && self.gear < s.gears.len() {
                self.gear += 1;
                self.shift_wait = 0.28;
            } else if self.gear > 1 {
                let low = road * s.gears[self.gear - 2];
                if (auto && low < s.redline * (0.30 + 0.38 * thr)) || (inp.shift_down && low < s.redline) {
                    self.gear -= 1;
                    self.shift_wait = 0.22;
                }
            }
        }
        let x = self.rpm / s.redline;
        let curve = (0.62 + 1.1 * x - 0.78 * x * x).clamp(0.0, 1.05) * if x > 0.99 { 0.0 } else { 1.0 };
        let mut eng = thr * s.torque * curve - (1.0 - thr) * s.torque * 0.09 * x * if self.gear == 0 { 0.0 } else { 1.0 };
        if self.shift_wait > 0.12 {
            eng *= 0.2;
        }
        self.throttle_out = thr;
        self.brake_lamp = brk > 0.04;
        let axle = eng * ratio * 0.9;

        // --- 서스펜션 ---
        let mut force = Vec3::new(0.0, -9.81 * s.mass, 0.0);
        let mut torque = Vec3::ZERO;
        let mut sus = [(Vec3::ZERO, Vec3::ZERO, Vec3::Y, 0.0f32); 4];
        let sc = self.static_comp();
        for i in 0..4 {
            let m = self.rot * self.mount(i);
            let top = self.pos + m.as_dvec3();
            let g = env.road(top.x as f32, top.z as f32, top.y as f32 - (REST + s.radius) + self.wheels[i].comp);
            let n = Vec3::from(g.normal);
            let gy = if g.surface == Surface::Water { g.y - 4.0 } else { g.y };
            let low = top.y as f32 - (REST + s.radius + sc) / u.y.max(0.3);
            let gy = match self.wheels[i].tread {
                Some(was) if gy > low => {
                    let slope = if n.y > 0.3 { -(n.x * self.vel.x + n.z * self.vel.z) / n.y } else { 0.0 };
                    gy.min(was.max(low) + (slope.max(0.0) + 1.0 + hv * 0.03) * DT)
                }
                _ => gy,
            };
            self.wheels[i].tread = Some(gy);
            let d = (top.y as f32 - gy) * u.y.max(0.3);
            let comp = REST + s.radius + sc - d;
            let w = &mut self.wheels[i];
            w.surface = Some(g.surface);
            let old = w.comp;
            if comp > 0.0 && u.y > 0.2 {
                let rate = ((comp - old) / DT).clamp(-4.0, 4.0);
                let bump = (comp - REST * 0.92).max(0.0);
                let load = (s.spring * comp + s.spring * 0.105 * rate + bump * s.spring * 9.0).clamp(0.0, s.mass * 9.81 * 2.4);
                w.comp = comp.min(REST + 0.12);
                w.load = load;
                w.contact = true;
            } else {
                w.comp = 0.0;
                w.load = 0.0;
                w.contact = false;
            }
            sus[i] = (m, m - u * (d.min(REST + s.radius + sc)), n, if g.surface == Surface::Grass || g.surface == Surface::Dirt { 0.72 } else { 1.0 });
        }
        for a in [0, 2] {
            // 좌우 쏠림을 줄이는 안정 바
            let t = (self.wheels[a].comp - self.wheels[a + 1].comp) * s.spring * 0.55;
            if self.wheels[a].contact {
                self.wheels[a].load = (self.wheels[a].load + t).max(0.0);
            }
            if self.wheels[a + 1].contact {
                self.wheels[a + 1].load = (self.wheels[a + 1].load - t).max(0.0);
            }
        }

        // --- 타이어 ---
        let mut grounded = 0;
        for i in 0..4 {
            let (_, at, n, sg) = sus[i];
            let w = self.wheels[i];
            let steer = if i < 2 { self.steer } else { 0.0 };
            let drive_t = if driven.contains(&i) { axle / driven.len() as f32 } else { 0.0 };
            let mut brake_t = brk * 0.30 * s.mass * 9.81 * s.radius * if i < 2 { 1.35 } else { 0.75 };
            if inp.handbrake && i >= 2 {
                brake_t = brake_t.max(3600.0);
            }
            let inertia = 1.35;
            if !w.contact {
                let mut o = w.omega + drive_t / inertia * DT;
                o = approach(o, 0.0, brake_t / inertia * DT);
                self.wheels[i].omega = o.clamp(-300.0, 300.0);
                self.wheels[i].slip = 0.0;
                continue;
            }
            grounded += 1;
            let fw = Quat::from_axis_angle(u, -steer) * f;
            let fw = (fw - n * fw.dot(n)).normalize_or(f);
            let sd = fw.cross(n);
            let pv = self.vel + self.ang.cross(at);
            let (vx, vy) = (pv.dot(fw), pv.dot(sd));
            let den = vx.abs().max(3.0);
            let mu = grip * sg * (1.08 - 0.08 * (w.load / (s.mass * 9.81 / 4.0)).min(2.5));
            let fmax = mu * w.load;
            // 정규화한 미끄러짐
            let (kp, ap) = (0.10, 0.135);
            let sx = (w.omega * s.radius - vx) / den / kp;
            let sy = -vy / den / ap;
            let rho = sx.hypot(sy).max(1e-4);
            let mag = fmax * (1.55 * (1.28 * rho).atan()).sin().max(0.62);
            let mag = if rho < 1.0 { fmax * (1.55 * (1.28 * rho).atan()).sin() } else { mag };
            let (mut fx, mut fy) = (mag * sx / rho, mag * sy / rho);
            // 바퀴 회전 (반음해법으로 떨림 방지)
            let kx = fmax * 1.9 / kp / den * s.radius;
            let mut dt_ = drive_t;
            if abs_tc && sx.abs() > 1.1 && drive_t * sx > 0.0 {
                dt_ *= (1.0 - (sx.abs() - 1.1) * 1.6).max(0.0);
            }
            let mut o = w.omega + DT * (dt_ - fx * s.radius) / (inertia + DT * kx * s.radius);
            let mut bt = brake_t;
            if abs_tc && !inp.handbrake && sx < -1.1 && vx > 2.0 {
                bt *= (1.0 - (-sx - 1.1) * 2.0).max(0.0);
            }
            o = approach(o, 0.0, DT * bt / (inertia + DT * kx * s.radius));
            // 구름 저항
            fx -= vx.clamp(-1.0, 1.0) * w.load * if sg < 1.0 { 0.05 } else { 0.013 };
            // 힘이 접지점 속도를 뒤집지 못하게 제한
            let lim = s.mass * 0.25 / DT;
            fy = fy.clamp(-vy.abs() * lim, vy.abs() * lim);
            self.wheels[i].omega = o;
            self.wheels[i].slip = if hv > 2.0 || sx.abs() > 1.5 { (rho - 1.0).clamp(0.0, 3.0) } else { 0.0 };
            let ft = n * w.load + fw * fx + sd * fy;
            force += ft;
            // 롤 중심을 조금 올려 뒤집힘을 막는다
            let arm = at + u * s.cg * if abs_tc { 0.45 } else { 0.18 };
            torque += at.cross(n * w.load) + arm.cross(fw * fx + sd * fy);
            self.wheels[i].angle = (self.wheels[i].angle + o * DT) % std::f32::consts::TAU;
        }

        // --- 공기 ---
        let rel = self.vel - env.wind() * 0.3;
        force -= rel * rel.length() * 0.6 * s.cda;
        force -= u * s.downforce * v * v;

        // --- 자세 제어 (쉬움, 표준) ---
        let izz = s.mass * (s.half_len * s.half_len + s.half_wid * s.half_wid) * 0.30;
        let ixx = s.mass * 0.42;
        let ipp = izz * 0.95;
        if self.assist != Assist::Real && grounded >= 3 && v > 5.0 {
            let us = 1.0 + v * v / 900.0;
            let mut want = -v * self.steer.tan() / (2.0 * s.half_base) / us;
            let lim = 0.92 * grip * 9.81 / v;
            want = want.clamp(-lim, lim);
            let err = want - self.ang.dot(u);
            let gain = if easy { 9.0 } else { 5.0 };
            let cap = if inp.handbrake { 0.25 } else { 1.0 } * izz * grip * if easy { 4.5 } else { 2.6 };
            torque += u * (err * gain * izz).clamp(-cap, cap);
        }

        // --- 적분 ---
        self.vel += force / s.mass * DT;
        let lt = Vec3::new(torque.dot(r) / ipp, torque.dot(u) / izz, torque.dot(-f) / ixx);
        self.ang += (r * lt.x + u * lt.y - f * lt.z) * DT;
        self.ang *= 1.0 - 0.12 * DT;
        self.ang = self.ang.clamp_length_max(12.0);
        // 정지 유지
        let parked = thr < 0.02 && self.vel.length() < 0.35 && grounded >= 3;
        self.hold = parked && (brk > 0.05 || inp.handbrake || easy || self.hold);
        if self.hold {
            self.vel.x = 0.0;
            self.vel.z = 0.0;
            self.ang *= 0.9;
            self.ang.y = 0.0;
            for w in &mut self.wheels {
                w.omega = 0.0;
            }
        }
        if grounded == 0 && self.assist != Assist::Real {
            // 공중에서 뒤집히지 않게 천천히 바로 세운다
            let k = u.cross(Vec3::Y);
            self.ang += k * 3.0 * DT;
        }
        let from = self.pos;
        self.pos += (self.vel * DT).as_dvec3();
        let q = Quat::from_scaled_axis(self.ang * DT);
        self.rot = (q * self.rot).normalize();

        self.contacts(env, obs, from);
        // 바닥 뚫림 방지
        let g = env.road(self.pos.x as f32, self.pos.z as f32, self.pos.y as f32 - s.cg);
        let tread = self.wheels.iter().filter_map(|w| w.tread).sum::<f32>() / 4.0;
        // 턱을 타고 오르는 중에는 바퀴가 딛은 높이까지만 받친다
        let gy = if g.surface == Surface::Water { g.y - 4.0 } else if g.y > tread + 0.12 { tread + 0.12 } else { g.y } + 0.16;
        if (self.pos.y as f32) < gy {
            self.events.impact = self.events.impact.max(-self.vel.y);
            self.pos.y = gy as f64;
            self.vel.y = self.vel.y.max(0.0);
        }
        if g.surface == Surface::Water && (self.pos.y as f32) < g.y {
            self.wet_time += DT;
            self.vel *= 1.0 - 1.2 * DT;
            if self.wet_time > 1.0 {
                self.events.drowned = true;
            }
        } else {
            self.wet_time = 0.0;
        }
        if !self.pos.is_finite() || !self.vel.is_finite() || !self.rot.is_finite() {
            self.pos = from;
            self.vel = Vec3::ZERO;
            self.ang = Vec3::ZERO;
            self.rot = Quat::IDENTITY;
        }
    }

    fn contacts(&mut self, env: &dyn Env, obs: &[Obstacle], from: DVec3) {
        let s = self.spec.clone();
        let f = self.forward();
        let r = s.half_wid;
        let reach = s.half_len - r;
        for k in [-1.0f32, 0.0, 1.0] {
            let off = f * reach * k;
            let p = self.pos + off.as_dvec3();
            if let Some(d) = env.push_out(p.x as f32, p.z as f32, p.y as f32 - 0.2, 1.1, r) {
                self.hit(Vec3::new(d[0], 0.0, d[1]), off, Vec3::ZERO, 0.25, f32::MAX);
            }
            for o in obs {
                let dv = p - o.pos;
                if dv.y.abs() > 2.5 {
                    continue;
                }
                let h = Vec3::new(dv.x as f32, 0.0, dv.z as f32);
                let l = h.length();
                let pen = r + o.radius - l;
                if pen > 0.0 && l > 0.01 {
                    self.hit(h / l * pen, off, o.vel, 0.3, o.mass);
                }
            }
        }
        // 다리 난간: 갑자기 바닥이 꺼지는 곳으로는 나가지 못한다
        let feet = from.y as f32 - s.cg;
        let here = env.road(from.x as f32, from.z as f32, feet);
        if here.deck {
            for (k, side) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let off = f * (s.half_len * 0.8 * k) + self.right() * (r * 0.95 * side);
                let q = from + off.as_dvec3();
                let g = env.road(q.x as f32, q.z as f32, feet);
                if from.y as f32 - s.cg - g.y > 1.4 {
                    // 가운데 쪽으로 밀어낸다
                    let mut inward = Vec3::ZERO;
                    for a in 0..12 {
                        let (sn, cs) = (a as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
                        let t = env.road(q.x as f32 + cs * 1.4, q.z as f32 + sn * 1.4, feet);
                        if from.y as f32 - s.cg - t.y < 1.0 {
                            inward += Vec3::new(cs, 0.0, sn);
                        }
                    }
                    if inward.length() > 0.1 {
                        self.hit(inward.normalize() * 0.06, off, Vec3::ZERO, 0.1, f32::MAX);
                    } else {
                        self.pos.x = from.x;
                        self.pos.z = from.z;
                        self.vel *= 0.5;
                    }
                }
            }
        }
    }

    fn hit(&mut self, push: Vec3, off: Vec3, other: Vec3, rest: f32, om: f32) {
        let s = &self.spec;
        let share = if om > 1e6 { 1.0 } else { om / (om + s.mass) };
        self.pos += (push * share).as_dvec3();
        let n = push.normalize_or_zero();
        let at = off - n * s.half_wid;
        let pv = self.vel + self.ang.cross(at) - other;
        let vn = pv.dot(n);
        if vn >= 0.0 {
            return;
        }
        self.events.impact = self.events.impact.max(-vn);
        let izz = s.mass * (s.half_len * s.half_len + s.half_wid * s.half_wid) * 0.30;
        let rn = at.cross(n).y;
        let k = 1.0 / s.mass + rn * rn / izz + if om > 1e6 { 0.0 } else { 1.0 / om };
        let j = -(1.0 + rest * (-vn / 6.0).min(1.0)) * vn / k;
        let t = (pv - n * vn).normalize_or_zero();
        let jt = -(0.28 * j).min(pv.dot(t) * s.mass * 0.4) * t;
        let imp = n * j + jt;
        self.vel += imp / s.mass;
        self.ang.y += (at.cross(imp).y / izz).clamp(-2.5, 2.5);
    }
    /// 뒤집히거나 끼었는지.
    pub fn stuck(&self) -> bool {
        self.up().y < 0.25 && self.vel.length() < 1.0
    }
    /// 목표 방향으로 가기 위한 조향 입력 (시험, 자동 주행).
    pub fn steer_to(&self, yaw: f32) -> f32 {
        let slip = self.vel.dot(self.right()).atan2(self.speed().max(3.0));
        ((wrap(yaw - self.yaw()) - slip * 0.3) * 2.2 - (-self.ang.y) * 0.18).clamp(-1.0, 1.0)
    }
}
