//! 지하철: 구르는 소리, 이음매, 전동기의 음계, 냉난방 바람, 역의 환기 소리.
use crate::{Params, dsp::*};

pub struct Rail {
    sr: f32,
    r: Rng,
    low: [Svf; 2],
    mid: [Svf; 2],
    hiss: Svf,
    vent: [Svf; 2],
    hum: f32,
    /// 전동기의 전기 위상, 스위칭 위상, 톱니 소리
    ph: [f32; 3],
    n: f32,
    go: f32,
    clack: [Svf; 2],
    hit: [f32; 2],
}
impl Rail {
    pub fn new(sr: f32) -> Self {
        Rail {
            sr,
            r: Rng::new(4021),
            low: [Svf::at(58.0, 1.1, sr), Svf::at(120.0, 0.9, sr)],
            mid: [Svf::at(480.0, 0.8, sr), Svf::at(1150.0, 0.9, sr)],
            hiss: Svf::at(3800.0, 0.6, sr),
            vent: [Svf::at(240.0, 0.6, sr), Svf::at(620.0, 0.7, sr)],
            hum: 0.0,
            ph: [0.0; 3],
            n: 27.0,
            go: 0.0,
            clack: [Svf::at(180.0, 3.0, sr), Svf::at(1450.0, 3.5, sr)],
            hit: [9.0; 2],
        }
    }
    pub fn tune(&mut self, p: &Params) {
        let v = p.train_v.max(0.0);
        self.low[0].set(44.0 + v * 1.4, 1.1, self.sr);
        self.low[1].set(95.0 + v * 3.6, 0.9, self.sr);
        self.mid[0].set(330.0 + v * 17.0, 0.8, self.sr);
        self.mid[1].set(850.0 + v * 28.0, 0.9, self.sr);
        // 인버터는 빨라질수록 한 바퀴에 끊는 수를 줄인다: 올라가다 뚝 떨어지는 음이 되풀이된다
        self.n = if v < 5.0 { 27.0 } else if v < 7.5 { 21.0 } else if v < 10.5 { 15.0 } else if v < 14.5 { 9.0 } else { 5.0 };
    }
    /// (바깥에서 울리는 소리, 바로 옆의 소리)
    pub fn step(&mut self, p: &Params, k: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        let dt = 1.0 / self.sr;
        let (mut out, mut near) = ([0.0f32; 2], [0.0f32; 2]);
        if p.hall > 0.003 {
            // 역의 환기: 낮은 바람 소리와 형광등의 떨림
            self.hum = (self.hum + 120.0 * dt).fract();
            let h = sine(self.hum) * 0.0045;
            for i in 0..2 {
                near[i] += (self.vent[i].bp(k[i]) * 0.085 + h) * p.hall;
            }
        }
        if p.train < 0.002 && p.aboard < 0.002 {
            return (out, near);
        }
        let v = p.train_v.max(0.0);
        let w = self.r.n();
        let a = (v / 18.0).min(1.6).powf(1.15);
        let roll = [self.low[0].bp(k[0]) * 1.9 + self.low[1].bp(k[1]) * 1.1, (self.mid[0].bp(k[1]) * 0.75 + self.mid[1].bp(k[0]) * 0.42) + self.hiss.bp(w) * 0.05];
        // 레일 이음매: 대차의 두 축이 잇달아 친다
        self.go += v * dt;
        if self.go > 25.0 {
            self.go -= 25.0;
            self.hit = [0.0, -2.1 / v.max(1.0)];
        }
        let mut tick = 0.0;
        for h in &mut self.hit {
            if *h >= 0.0 {
                tick += (-*h * 60.0).exp();
            }
            *h += dt;
        }
        let tick = tick.min(1.0) * w * (v / 14.0).min(1.3);
        let clack = self.clack[0].bp(tick) * 2.6 + self.clack[1].bp(tick) * 0.7;
        // 전동기: 힘을 쓰거나 멈출 때만 운다
        let f = v * 5.2;
        let push = (p.train_a.abs() / 0.9).min(1.0) * if v < 0.25 { 0.0 } else { 1.0 };
        let carrier = if v < 3.4 { 1050.0 } else { (f * self.n).clamp(220.0, 2200.0) };
        self.ph[0] = (self.ph[0] + f * 6.0 * dt).fract();
        self.ph[1] = (self.ph[1] + carrier * dt).fract();
        self.ph[2] = (self.ph[2] + v * 46.0 * dt).fract();
        let whine = ((sine(self.ph[1]) + 0.45 * sine(self.ph[1] * 2.0)) * (0.75 + 0.25 * sine(self.ph[0])) * 0.85 + sine(self.ph[0]) * 0.55) * push + sine(self.ph[2]) * 0.16 * (v / 12.0).min(1.0);
        // 곁에서
        let g = p.train * (1.0 - p.aboard);
        if g > 0.002 {
            let s = (roll[0] * 1.0 + roll[1] * 1.25) * a * 1.15 + clack * 0.75 + whine * 0.085 + self.vent[0].bp(k[1]) * 0.10;
            let q = pan(p.train_pan);
            out[0] += s * g * q[0];
            out[1] += s * g * q[1];
        }
        // 칸 안에서: 낮은 소리가 크고 날카로운 소리는 벽에 막힌다
        if p.aboard > 0.002 {
            let fan = self.vent[0].bp(k[1]) * 0.15 + self.vent[1].bp(k[0]) * 0.055;
            let s = roll[0] * a * 0.95 + roll[1] * a * 0.38 + clack * 0.55 + whine * 0.060;
            near[0] += (s + fan) * p.aboard;
            near[1] += (s * 0.94 + roll[1] * a * 0.08 + fan) * p.aboard;
        }
        (out, near)
    }
}
