//! 메뉴 음악: 느린 화음 위에 가야금처럼 뜯는 다섯 음 가락. 이 게임을 위해 새로 지은 곡이다.
use crate::dsp::*;

const BEAT: f32 = 60.0 / 63.0;
/// 레 평조 (레 미 솔 라 시) 음계의 몇 번째 음인지. 0 = 레3
fn hz(d: i32) -> f32 {
    let semi = [0, 2, 5, 7, 9][d.rem_euclid(5) as usize] + 12 * d.div_euclid(5);
    146.83 * 2f32.powf(semi as f32 / 12.0)
}
/// (박, 음, 세기) 네 마디씩 네 도막. 한 마디는 여섯 박
const TUNE: [&[(f32, i32, f32)]; 4] = [
    &[(0.0, 5, 0.9), (2.0, 8, 0.7), (3.0, 7, 0.8), (5.0, 6, 0.5), (6.0, 5, 0.8), (9.0, 3, 0.6), (10.5, 4, 0.5), (12.0, 5, 0.9), (15.0, 7, 0.6), (18.0, 6, 0.8), (21.0, 3, 0.5)],
    &[(0.0, 8, 0.9), (1.5, 9, 0.5), (3.0, 10, 0.9), (6.0, 9, 0.7), (7.0, 8, 0.6), (9.0, 7, 0.7), (12.0, 8, 0.8), (14.0, 7, 0.5), (15.0, 5, 0.8), (18.0, 6, 0.6), (19.5, 5, 0.5), (21.0, 3, 0.6)],
    &[(0.0, 10, 0.8), (3.0, 8, 0.7), (4.5, 9, 0.5), (6.0, 7, 0.8), (9.0, 5, 0.5), (12.0, 6, 0.7), (13.5, 7, 0.5), (15.0, 8, 0.8), (18.0, 5, 0.9)],
    &[(0.0, 5, 0.7), (3.0, 3, 0.5), (6.0, 5, 0.6), (7.5, 6, 0.5), (9.0, 7, 0.7), (12.0, 6, 0.6), (15.0, 5, 0.8), (16.0, 0, 0.5)],
];
/// 화음 (마디마다): 음계 번호 넷
const PAD: [[i32; 4]; 16] = [
    [0, 3, 5, 6], [0, 3, 5, 6], [-2, 2, 4, 5], [-2, 2, 4, 5], [-3, 2, 5, 7], [-3, 2, 5, 7], [0, 3, 6, 7], [0, 3, 6, 7],
    [-1, 3, 5, 8], [-1, 3, 5, 8], [-3, 2, 4, 7], [-3, 2, 4, 7], [-2, 1, 4, 5], [-2, 1, 4, 5], [0, 3, 5, 8], [0, 3, 5, 8],
];

struct Pluck {
    d: Delay,
    len: f32,
    y: f32,
    left: usize,
    amp: f32,
    ex: Lp,
    t: f32,
    pan: [f32; 2],
    on: bool,
}
pub struct Music {
    sr: f32,
    beat: f32,
    next: usize,
    part: usize,
    s: Vec<Pluck>,
    turn: usize,
    ph: [[f32; 2]; 4],
    f: [f32; 4],
    lp: [Svf; 2],
    hall: Hall,
    rng: Rng,
}
impl Music {
    pub fn new(sr: f32) -> Self {
        let s = (0..8).map(|i| Pluck { d: Delay::new(1024), len: 100.0, y: 0.0, left: 0, amp: 0.0, ex: Lp::at(3800.0, sr), t: 0.0, pan: pan([-0.3, 0.2, -0.1, 0.35][i % 4]), on: false }).collect();
        Music { sr, beat: 0.0, next: 0, part: 0, s, turn: 0, ph: [[0.0; 2]; 4], f: PAD[0].map(hz), lp: [Svf::at(520.0, 0.7, sr); 2], hall: Hall::new(sr), rng: Rng::new(31) }
    }
    fn pluck(&mut self, d: i32, v: f32) {
        let n = self.s.len();
        let (sr, soft) = (self.sr, self.rng.range(2600.0, 4200.0));
        let s = &mut self.s[self.turn % n];
        self.turn += 1;
        s.len = sr / hz(d);
        s.left = s.len as usize;
        s.amp = v;
        s.t = 0.0;
        s.on = true;
        s.ex.set(soft * (0.5 + v * 0.5), sr);
    }
    pub fn step(&mut self) -> [f32; 2] {
        self.beat += 1.0 / (BEAT * self.sr);
        if self.beat >= 24.0 {
            self.beat -= 24.0;
            self.next = 0;
            self.part = (self.part + 1) % 4;
        }
        if let Some(&(b, d, v)) = TUNE[self.part].get(self.next) && self.beat >= b {
            self.next += 1;
            self.pluck(d, v);
        }
        let mut dry = [0.0f32; 2];
        for s in &mut self.s {
            if !s.on {
                continue;
            }
            s.t += 1.0 / self.sr;
            // 뜯은 뒤 살짝 눌러 떠는 농현
            let bend = (s.t - 0.45).clamp(0.0, 0.5) * 2.0;
            let len = s.len * (1.0 + 0.0042 * bend * sine(s.t * 5.2)) - 0.5;
            let x = if s.left > 0 { s.left -= 1; s.ex.lp(self.rng.n()) * s.amp } else { 0.0 };
            let v = s.d.get(len);
            s.y += (v - s.y) * 0.62;
            s.d.put(x + s.y * 0.9965);
            dry[0] += v * s.pan[0];
            dry[1] += v * s.pan[1];
            if s.t > 7.0 {
                s.on = false;
            }
        }
        let bar = PAD[(self.part * 4 + (self.beat / 6.0) as usize) % 16];
        let mut pad = [0.0f32; 2];
        for i in 0..4 {
            let want = hz(bar[i]);
            self.f[i] += (want - self.f[i]) * (1.6 / self.sr);
            for k in 0..2 {
                let p = &mut self.ph[i][k];
                *p = (*p + self.f[i] * [0.9985, 1.0017][k] / self.sr).fract();
                // 부드러운 세모꼴
                pad[k] += (1.0 - 4.0 * (*p - 0.5).abs()) * 0.12 + sine(*p * 0.5) * 0.05;
            }
        }
        let swell = 0.75 + 0.25 * sine(self.beat / 12.0);
        let pad = [self.lp[0].lp(pad[0]) * swell, self.lp[1].lp(pad[1]) * swell];
        let wet = self.hall.step((dry[0] + dry[1]) * 0.6 + (pad[0] + pad[1]) * 0.3, 3.4);
        std::array::from_fn(|k| dry[k] * 0.62 + pad[k] * 0.55 + wet[k] * 0.55)
    }
}
