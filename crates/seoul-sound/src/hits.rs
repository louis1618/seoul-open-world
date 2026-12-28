//! 한 번씩 나는 소리: 발소리, 문, 부딪힘, 딸깍, 셔터.
use crate::{Hit, dsp::*};

struct One {
    t: f32,
    life: f32,
    kind: Hit,
    pan: [f32; 2],
    f: [Svf; 3],
    ph: [f32; 3],
    rng: Rng,
    v: f32,
}
pub struct Hits {
    list: Vec<One>,
    sr: f32,
    seed: u32,
}
/// 줄어드는 껍질: a초에 솟고 d초마다 1/e로 준다
fn env(t: f32, a: f32, d: f32) -> f32 {
    if t < 0.0 { 0.0 } else { (t / a).min(1.0) * (-(t - a).max(0.0) / d).exp() }
}
impl Hits {
    pub fn new(sr: f32) -> Self {
        Hits { list: Vec::with_capacity(32), sr, seed: 5 }
    }
    pub fn play(&mut self, kind: Hit) {
        if self.list.len() >= 24 {
            self.list.remove(0);
        }
        self.seed = self.seed.wrapping_add(7919);
        let mut rng = Rng::new(self.seed);
        let j = rng.range(0.92, 1.08);
        let sr = self.sr;
        let (life, f, v) = match kind {
            // 바닥: 0 아스팔트·보도 1 보도 2 풀 3 흙 4 물 5 지붕, 6 눈
            Hit::Step(v, s) => {
                let (a, b) = match s {
                    2 => (380.0, 2600.0),
                    3 => (260.0, 1500.0),
                    4 => (500.0, 1900.0),
                    6 => (700.0, 3300.0),
                    _ => (170.0, 1750.0),
                };
                (0.32, [Svf::at(a * j, 1.0, sr), Svf::at(b * j, 0.9, sr), Svf::at(5200.0, 0.8, sr)], (0.30 + v * 0.11).min(0.9))
            }
            Hit::Door => (0.6, [Svf::at(95.0, 1.6, sr), Svf::at(420.0, 1.4, sr), Svf::at(2300.0, 1.1, sr)], 0.9),
            Hit::Bump(v) => (0.9, [Svf::at(70.0 * j, 1.3, sr), Svf::at(330.0 * j, 1.8, sr), Svf::at(1900.0 * j, 1.0, sr)], (0.25 + v * 0.10).min(1.2)),
            Hit::Crash => (2.2, [Svf::at(48.0, 1.0, sr), Svf::at(240.0, 1.2, sr), Svf::at(1500.0, 0.7, sr)], 1.3),
            Hit::Touch(v) => (0.7, [Svf::at(1050.0 * j, 7.0, sr), Svf::at(90.0, 1.2, sr), Svf::at(2100.0, 3.0, sr)], (0.35 + v * 0.22).min(1.1)),
            Hit::Click => (0.12, [Svf::at(1900.0, 3.0, sr); 3], 0.22),
            Hit::Ok => (0.9, [Svf::at(1200.0, 1.0, sr); 3], 0.24),
            Hit::Shutter => (0.4, [Svf::at(2600.0, 1.4, sr), Svf::at(900.0, 2.0, sr), Svf::at(5200.0, 1.0, sr)], 0.55),
            Hit::Blink(_) => (0.09, [Svf::at(1450.0, 4.0, sr), Svf::at(520.0, 3.0, sr), Svf::at(3000.0, 1.0, sr)], 0.20),
            Hit::Air(v, _) => (1.5, [Svf::at(3400.0 * j, 0.7, sr), Svf::at(1250.0, 1.6, sr), Svf::at(7200.0, 0.8, sr)], v * 0.55),
            Hit::Bell(v, _) => (1.1, [Svf::at(5200.0, 2.0, sr); 3], v * 0.30),
            Hit::Chime(v) => (2.6, [Svf::at(5200.0, 2.0, sr); 3], v * 0.20),
            Hit::Arrive(v) => (5.4, [Svf::at(5200.0, 2.0, sr); 3], v * 0.17),
            Hit::Beep => (0.24, [Svf::at(5200.0, 2.0, sr); 3], 0.10),
            Hit::Shift => (0.16, [Svf::at(240.0, 1.5, sr), Svf::at(1300.0, 2.0, sr), Svf::at(3000.0, 1.0, sr)], 0.16),
        };
        let p = match kind { Hit::Step(..) => rng.range(-0.12, 0.12), Hit::Air(_, p) | Hit::Bell(_, p) => p, _ => 0.0 };
        self.list.push(One { t: 0.0, life, kind, pan: pan(p), f, ph: [0.0; 3], rng, v });
    }
    pub fn step(&mut self) -> [f32; 2] {
        let dt = 1.0 / self.sr;
        let mut out = [0.0; 2];
        for o in &mut self.list {
            let t = o.t;
            o.t += dt;
            let n = o.rng.n();
            let s = match o.kind {
                Hit::Step(_, s) => {
                    // 뒤꿈치, 앞꿈치 두 번 닿는다
                    let (a, b) = (env(t, 0.002, 0.020), env(t - 0.075, 0.004, 0.032));
                    let e = a + b * 0.6;
                    let soft = matches!(s, 2 | 3 | 6);
                    let crunch = if soft { env(t, 0.02, 0.055) * (0.5 + 0.5 * n.abs()) } else { 0.0 };
                    let splash = if s == 4 { env(t, 0.01, 0.09) } else { 0.0 };
                    o.f[0].bp(n) * e * if soft { 1.0 } else { 2.4 } + o.f[1].bp(n) * (e * if soft { 0.35 } else { 0.55 } + crunch * 0.9) + o.f[2].bp(n) * (a * 0.12 + splash * 0.8)
                }
                Hit::Door => {
                    let k = env(t, 0.002, 0.045) + env(t - 0.055, 0.002, 0.030) * 0.5;
                    o.f[0].bp(n) * k * 5.0 + o.f[1].bp(n) * k * 1.5 + o.f[2].bp(n) * (env(t, 0.001, 0.012) + env(t - 0.05, 0.001, 0.010)) * 0.7
                }
                Hit::Bump(_) => o.f[0].bp(n) * env(t, 0.002, 0.10) * 6.0 + o.f[1].bp(n) * env(t, 0.002, 0.07) * 1.8 + o.f[2].bp(n) * env(t, 0.001, 0.05) * 0.8,
                Hit::Crash => {
                    let rattle = env(t - 0.12, 0.05, 0.45) * if (t * 23.0).fract() < 0.4 { 1.0 } else { 0.35 };
                    o.f[0].bp(n) * env(t, 0.004, 0.42) * 7.0 + o.f[1].bp(n) * env(t, 0.003, 0.24) * 2.2 + o.f[2].bp(n) * (env(t, 0.002, 0.14) + rattle * 0.35) * 0.9
                }
                Hit::Touch(_) => o.f[0].bp(n) * env(t, 0.012, 0.11) * 2.6 + o.f[1].bp(n) * env(t, 0.003, 0.07) * 4.0 + o.f[2].bp(n) * env(t, 0.01, 0.07),
                Hit::Click => {
                    o.ph[0] += 1250.0 * dt;
                    sine(o.ph[0]) * env(t, 0.001, 0.012) + o.f[0].bp(n) * env(t, 0.0005, 0.004)
                }
                Hit::Ok => {
                    // 두 음이 이어지는 맑은 종소리 (라 → 레)
                    o.ph[0] += 880.0 * dt;
                    o.ph[1] += 1174.7 * dt;
                    (sine(o.ph[0]) + 0.25 * sine(o.ph[0] * 2.0)) * env(t, 0.003, 0.10) + (sine(o.ph[1]) + 0.22 * sine(o.ph[1] * 2.0)) * env(t - 0.085, 0.003, 0.20)
                }
                Hit::Shutter => {
                    let k = env(t, 0.001, 0.010) + env(t - 0.075, 0.001, 0.016) * 0.9;
                    o.f[0].bp(n) * k * 1.4 + o.f[1].bp(n) * k * 1.2 + o.f[2].bp(n) * k * 0.6
                }
                Hit::Blink(up) => (o.f[0].bp(n) * if up { 1.0 } else { 0.6 } + o.f[1].bp(n) * 1.2) * env(t, 0.0005, 0.006) * 2.0,
                Hit::Air(..) => {
                    // 피식— 하고 새다가 끝에 한 번 더 턴다
                    let e = env(t, 0.012, 0.26) + env(t - 0.62, 0.006, 0.07) * 0.8;
                    (o.f[0].bp(n) * 1.1 + o.f[2].bp(n) * 0.5) * e + o.f[1].bp(n) * e * 0.5
                }
                Hit::Bell(..) => {
                    let mut s = 0.0;
                    for (i, (f, a, d)) in [(2093.0f32, 1.0f32, 0.30f32), (5480.0, 0.45, 0.16), (8720.0, 0.18, 0.07)].into_iter().enumerate() {
                        o.ph[i] += f * dt;
                        s += sine(o.ph[i]) * a * (env(t, 0.0008, d) + env(t - 0.17, 0.0008, d) * 0.9);
                    }
                    s
                }
                // 두 음을 번갈아 세 번
                Hit::Chime(_) => (0..6).map(|i| { let q = t - i as f32 * 0.34; if q < 0.0 { 0.0 } else { let f = if i % 2 == 0 { 1318.5 } else { 1046.5 }; (sine(f * q) + 0.30 * sine(f * 2.0 * q) + 0.10 * sine(f * 3.01 * q)) * env(q, 0.004, 0.20) } }).sum::<f32>(),
                // 다섯 음계로 지은 짧은 가락
                Hit::Arrive(_) => [(0.0f32, 392.0f32), (0.30, 523.25), (0.60, 587.33), (0.90, 659.25), (1.50, 587.33), (1.80, 659.25), (2.10, 783.99), (2.70, 659.25), (3.00, 587.33), (3.30, 523.25)].into_iter().map(|(s, f)| { let q = t - s; if q < 0.0 { 0.0 } else { (sine(f * 2.0 * q) + 0.35 * sine(f * 4.0 * q) + 0.12 * sine(f * 6.02 * q)) * env(q, 0.005, 0.34) } }).sum::<f32>(),
                Hit::Beep => sine(2093.0 * t) * (env(t, 0.002, 0.05) + env(t - 0.10, 0.002, 0.05)),
                Hit::Shift => o.f[0].bp(n) * env(t, 0.002, 0.03) * 3.0 + o.f[1].bp(n) * env(t, 0.001, 0.008),
            } * o.v;
            out[0] += s * o.pan[0];
            out[1] += s * o.pan[1];
        }
        self.list.retain(|o| o.t < o.life);
        out
    }
}
