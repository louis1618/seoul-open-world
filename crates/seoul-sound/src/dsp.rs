//! 소리의 기본 부품: 잡음, 거르개, 지연선, 잔향.
use std::f32::consts::{PI, TAU};

#[derive(Clone)]
pub struct Rng(u32);
impl Rng {
    pub fn new(s: u32) -> Self {
        Rng(s.wrapping_mul(0x9E37_79B9) | 1)
    }
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }
    /// -1..1 흰 잡음
    pub fn n(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

/// 한 단 거르개
#[derive(Clone, Copy, Default)]
pub struct Lp {
    y: f32,
    k: f32,
}
impl Lp {
    pub fn at(f: f32, sr: f32) -> Self {
        let mut l = Lp::default();
        l.set(f, sr);
        l
    }
    pub fn set(&mut self, f: f32, sr: f32) {
        self.k = 1.0 - (-TAU * f.min(sr * 0.45) / sr).exp();
    }
    pub fn lp(&mut self, x: f32) -> f32 {
        self.y += (x - self.y) * self.k;
        self.y
    }
}

/// 상태 변수 거르개 (저역, 대역, 고역을 함께 낸다)
#[derive(Clone, Copy, Default)]
pub struct Svf {
    a: f32,
    b: f32,
    g: f32,
    k: f32,
}
impl Svf {
    pub fn at(f: f32, q: f32, sr: f32) -> Self {
        let mut s = Svf::default();
        s.set(f, q, sr);
        s
    }
    pub fn set(&mut self, f: f32, q: f32, sr: f32) {
        self.g = (PI * f.clamp(8.0, sr * 0.44) / sr).tan();
        self.k = 1.0 / q;
    }
    fn step(&mut self, x: f32) -> (f32, f32) {
        let h = (x - (self.g + self.k) * self.a - self.b) / (1.0 + self.g * (self.g + self.k));
        let v = self.g * h;
        let bp = v + self.a;
        self.a = v + bp;
        let v = self.g * bp;
        let lp = v + self.b;
        self.b = v + lp;
        (lp, bp)
    }
    pub fn lp(&mut self, x: f32) -> f32 {
        self.step(x).0
    }
    /// 가운데 주파수에서 크기가 1이 되는 대역 통과
    pub fn bp(&mut self, x: f32) -> f32 {
        self.step(x).1 * self.k
    }
}

#[derive(Clone)]
pub struct Delay {
    b: Vec<f32>,
    i: usize,
}
impl Delay {
    pub fn new(max: usize) -> Self {
        Delay { b: vec![0.0; max.next_power_of_two()], i: 0 }
    }
    pub fn put(&mut self, x: f32) {
        self.i = (self.i + 1) & (self.b.len() - 1);
        self.b[self.i] = x;
    }
    /// n 표본 전 값 (소수 자리는 이어서 읽는다)
    pub fn get(&self, n: f32) -> f32 {
        let m = self.b.len() - 1;
        let n = n.clamp(0.0, m as f32 - 2.0);
        let (k, f) = (n as usize, n.fract());
        let a = self.b[(self.i + self.b.len() - k) & m];
        let b = self.b[(self.i + self.b.len() - k - 1) & m];
        a + (b - a) * f
    }
}

/// 네 갈래 되먹임 잔향
pub struct Hall {
    d: [Delay; 4],
    l: [Lp; 4],
    n: [f32; 4],
    pre: Delay,
    sr: f32,
}
impl Hall {
    pub fn new(sr: f32) -> Self {
        Hall { d: std::array::from_fn(|_| Delay::new(8192)), l: [Lp::at(3200.0, sr); 4], n: [0.0297, 0.0371, 0.0411, 0.0437].map(|t| t * sr), pre: Delay::new(4096), sr }
    }
    /// time: 60 dB 줄어드는 데 걸리는 초
    pub fn step(&mut self, x: f32, time: f32) -> [f32; 2] {
        self.pre.put(x);
        let x = self.pre.get(0.012 * self.sr);
        let v: [f32; 4] = std::array::from_fn(|i| self.l[i].lp(self.d[i].get(self.n[i])));
        let s = (v[0] + v[1] + v[2] + v[3]) * 0.5;
        for i in 0..4 {
            let g = 10f32.powf(-3.0 * self.n[i] / self.sr / time);
            self.d[i].put(x * 0.5 + (v[i] - s) * g);
        }
        [v[0] - v[2] * 0.7, v[1] - v[3] * 0.7]
    }
}

/// 왼쪽·오른쪽 크기 (-1 왼쪽 .. 1 오른쪽)
pub fn pan(p: f32) -> [f32; 2] {
    let a = (p.clamp(-1.0, 1.0) * 0.85 + 1.0) * PI * 0.25;
    [a.cos(), a.sin()]
}
pub fn sine(p: f32) -> f32 {
    (p * TAU).sin()
}
