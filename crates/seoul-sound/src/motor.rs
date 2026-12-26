//! 엔진: 실린더마다 터지는 배기 맥동을 관과 소음기에 흘려 보낸다. 녹음이 아니라 회전수와 부하에서 바로 나온다.
use crate::dsp::*;

#[derive(Clone, Copy)]
pub struct Build {
    /// 두 바퀴(720도) 안에서 불붙는 차례와 배기관 쪽
    fire: &'static [(f32, usize)],
    /// 배기관 길이 (초)
    pipe: [f32; 2],
    /// 소음기 울림 (Hz, 날카로움, 크기)
    body: [(f32, f32, f32); 3],
    rough: f32,
    bright: f32,
    intake: f32,
}
const SEDAN: Build = Build { fire: &[(0.0, 0), (0.25, 0), (0.5, 0), (0.75, 0)], pipe: [0.0052, 0.0061], body: [(82.0, 1.2, 0.9), (190.0, 1.6, 0.55), (430.0, 1.4, 0.22)], rough: 0.10, bright: 900.0, intake: 0.35 };
const SPORT: Build = Build { fire: &[(0.0, 0), (0.1667, 1), (0.3333, 0), (0.5, 1), (0.6667, 0), (0.8333, 1)], pipe: [0.0036, 0.0041], body: [(118.0, 1.1, 0.8), (290.0, 1.3, 0.75), (760.0, 1.2, 0.42)], rough: 0.07, bright: 2300.0, intake: 0.6 };
const TAXI: Build = Build { fire: &[(0.0, 0), (0.25, 0), (0.5, 0), (0.75, 0)], pipe: [0.0058, 0.0066], body: [(74.0, 1.3, 1.0), (165.0, 1.5, 0.5), (390.0, 1.5, 0.25)], rough: 0.14, bright: 760.0, intake: 0.30 };
const PLANE: Build = Build { fire: &[(0.0, 0), (0.25, 1), (0.5, 0), (0.75, 1)], pipe: [0.0022, 0.0025], body: [(96.0, 0.9, 1.0), (240.0, 1.1, 0.8), (620.0, 1.2, 0.4)], rough: 0.16, bright: 1500.0, intake: 0.25 };
pub const BUILDS: [Build; 4] = [SEDAN, SPORT, TAXI, PLANE];

pub struct Motor {
    b: Build,
    sr: f32,
    phase: f32,
    /// 실린더마다 조금씩 다른 세기 (고정분, 이번 폭발분)
    own: [f32; 6],
    now: [f32; 6],
    was: [f32; 6],
    pipe: [Delay; 2],
    damp: [Lp; 2],
    body: [Svf; 3],
    tone: Svf,
    air: Svf,
    tick: Svf,
    dc: Lp,
    rng: Rng,
    pop: f32,
}
impl Motor {
    pub fn new(k: usize, sr: f32) -> Self {
        let b = BUILDS[k];
        let mut rng = Rng::new(71 + k as u32);
        Motor {
            b,
            sr,
            phase: 0.0,
            own: std::array::from_fn(|_| 1.0 + rng.n() * b.rough),
            now: [1.0; 6],
            was: [0.0; 6],
            pipe: [Delay::new(1024), Delay::new(1024)],
            damp: [Lp::at(2600.0, sr); 2],
            body: b.body.map(|(f, q, _)| Svf::at(f, q, sr)),
            tone: Svf::at(b.bright, 0.7, sr),
            air: Svf::at(900.0, 0.8, sr),
            tick: Svf::at(3400.0, 2.0, sr),
            dc: Lp::at(18.0, sr),
            rng,
            pop: 0.0,
        }
    }
    /// 부하와 회전수에 따라 밝기를 바꾼다. 한 덩어리마다 한 번 부른다.
    pub fn tune(&mut self, rpm: f32, load: f32) {
        self.tone.set(self.b.bright * (0.35 + 0.9 * load + rpm / 7000.0), 0.7, self.sr);
        self.air.set(420.0 + rpm * 0.16, 0.9, self.sr);
    }
    /// 바깥에 들리는 배기음과 엔진룸 기계음
    pub fn step(&mut self, rpm: f32, load: f32) -> (f32, f32) {
        self.phase += rpm / 120.0 / self.sr;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        let n = self.rng.n();
        let mut bank = [0.0f32; 2];
        let (mut valve, mut tick) = (0.0, 0.0);
        for (i, (off, side)) in self.b.fire.iter().enumerate() {
            let mut p = self.phase - off;
            if p < 0.0 {
                p += 1.0;
            }
            if p < self.was[i] {
                // 새 폭발: 낮은 회전수일수록 고르지 않다
                self.now[i] = self.own[i] * (1.0 + self.rng.n() * self.b.rough * (1500.0 / rpm.max(600.0)));
                tick = 1.0;
                if load < 0.05 && rpm > 4200.0 && self.b.bright > 2000.0 && self.rng.chance(0.05) {
                    self.pop = 1.0;
                }
            }
            self.was[i] = p;
            // 배기 밸브가 열리는 동안의 압력 파형: 급히 솟고 길게 빠진다
            let x = p * 3.2;
            if x < 1.0 {
                let up = (x * (9.0 + load * 7.0)).min(1.0);
                bank[*side] += self.now[i] * up * (1.0 - x) * (1.0 - x) * (1.0 + n * (0.10 + 0.22 * load));
            }
            let y = (p - 0.5) * 3.6;
            if (0.0..1.0).contains(&y) {
                valve += (y * std::f32::consts::PI).sin();
            }
        }
        let mut out = 0.0;
        for k in 0..2 {
            let l = self.b.pipe[k] * self.sr;
            let back = self.damp[k].lp(self.pipe[k].get(l));
            let v = bank[k] - back * 0.52;
            self.pipe[k].put(v);
            out += v;
        }
        self.pop *= 0.9985;
        let out = out + self.pop * n * 1.4;
        let out = out - self.dc.lp(out);
        let mut s = 0.0;
        for (f, (_, _, g)) in self.body.iter_mut().zip(self.b.body) {
            s += f.bp(out) * g;
        }
        let ex = self.tone.lp(s * 0.8 + out * 0.5) * (0.30 + 0.70 * load.sqrt()) * (0.55 + rpm / 9000.0);
        let mech = self.air.bp(n * valve) * self.b.intake * (0.12 + load) + self.tick.bp(tick * 3.0 + n * 0.02) * 0.10;
        ((ex * 2.4).tanh() * 0.72, mech * (0.4 + rpm / 6000.0))
    }
}
