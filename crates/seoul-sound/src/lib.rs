//! 소리 합성기. 녹음 파일 없이 놀이의 상태(회전수, 속도, 바닥, 날씨, 둘레)에서 바로 소리를 만든다.
//! 엔진(그림)과는 떨어져 있어 파일로 뽑아 시험할 수 있다.
mod dsp;
mod hits;
mod motor;
mod music;
mod place;
mod rail;
use dsp::*;
use std::sync::{Arc, Mutex};

pub const PASS: usize = 6;
/// 지나가는 차 한 대
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pass {
    pub id: u32,
    pub gain: f32,
    pub pan: f32,
    /// 다가오면 1보다 크고 멀어지면 작다
    pub shift: f32,
    /// m/s
    pub speed: f32,
    /// 버스·트럭처럼 큰 차
    pub big: f32,
    pub horn: f32,
    /// 배달 오토바이
    pub bike: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// (빠르기 m/s, 바닥)
    Step(f32, u8),
    Door,
    /// 부딪힌 빠르기
    Bump(f32),
    Crash,
    Touch(f32),
    Click,
    Ok,
    Shutter,
    Blink(bool),
    Shift,
    /// 버스가 서며 내뿜는 공기 (크기, 왼쪽·오른쪽)
    Air(f32, f32),
    /// 따릉이 종 (크기, 왼쪽·오른쪽)
    Bell(f32, f32),
    /// 열차 문이 닫힌다는 종 (크기)
    Chime(f32),
    /// 열차가 들어온다는 가락 (크기)
    Arrive(f32),
    /// 개찰구 단말기
    Beep,
}
/// 지금 들려야 할 것들. 크기는 모두 0..1 언저리다.
#[derive(Clone, Copy, Debug, Default)]
pub struct Params {
    pub volume: f32,
    /// 놀이 소리 전체 (멈춤 화면에서 줄인다)
    pub game: f32,
    pub music: f32,
    /// 차: 0 승용차 1 스포츠카 2 택시 / 3 비행기
    pub motor: usize,
    pub run: f32,
    pub rpm: f32,
    pub load: f32,
    /// 바퀴가 구르는 빠르기 m/s
    pub roll: f32,
    /// 풀·흙 위
    pub rough: f32,
    pub wet: f32,
    pub skid: f32,
    pub horn: f32,
    /// 맞바람 m/s
    pub air: f32,
    pub stall: f32,
    /// 창 안에 있는 정도
    pub inside: f32,
    pub tunnel: f32,
    pub wind: f32,
    pub river: f32,
    pub rain: f32,
    pub city: f32,
    pub crowd: f32,
    pub cicada: f32,
    pub birds: f32,
    pub walk: f32,
    pub walk_kind: f32,
    pub walk_pan: f32,
    pub subway: f32,
    /// 가게 앞 스피커에서 새어 나오는 음악
    pub shop: f32,
    pub shop_pan: f32,
    /// 벽에 달린 실외기의 웅웅거림
    pub fan: f32,
    /// 가까운 지하철 열차: 크기, m/s, 가속 m/s², 왼쪽·오른쪽
    pub train: f32,
    pub train_v: f32,
    pub train_a: f32,
    pub train_pan: f32,
    /// 열차 칸 안, 땅속 역 안
    pub aboard: f32,
    pub hall: f32,
    pub pass: [Pass; PASS],
    pub jet: Pass,
}
macro_rules! ease {
    ($a:expr, $b:expr, $k:expr, $($f:ident)*) => { $( $a.$f += ($b.$f - $a.$f) * $k; )* };
}

/// 놀이와 소리 실이 함께 보는 우편함
#[derive(Clone, Default)]
pub struct Shared(Arc<Mutex<(Params, Vec<Hit>)>>);
impl Shared {
    pub fn set(&self, p: Params) {
        if let Ok(mut s) = self.0.lock() {
            s.0 = p;
        }
    }
    pub fn hit(&self, h: Hit) {
        if let Ok(mut s) = self.0.lock() && s.1.len() < 32 {
            s.1.push(h);
        }
    }
}

struct Lane {
    p: Pass,
    f: [Svf; 2],
    far: Lp,
    ph: f32,
    honk: f32,
    pop: f32,
}
const BLOCK: usize = 64;
pub struct Synth {
    sr: f32,
    link: Shared,
    p: Params,
    want: Params,
    motor: motor::Motor,
    kind: usize,
    place: place::Place,
    rail: rail::Rail,
    hits: hits::Hits,
    music: music::Music,
    hall: Hall,
    rng: Rng,
    pink: [place::Pink; 2],
    lanes: Vec<Lane>,
    jet: ([Svf; 2], f32, Lp),
    road: [Svf; 4],
    squeal: [Svf; 3],
    sq: f32,
    rush: [Svf; 2],
    blade: f32,
    horn: [f32; 3],
    cabin: [Lp; 4],
    room: Svf,
    shut: [Lp; 2],
    warn: f32,
    left: usize,
    pair: [f32; 2],
    second: bool,
    dc: [Lp; 2],
    limit: f32,
}
impl Synth {
    pub fn new(sr: f32, link: Shared) -> Self {
        let lane = || Lane { p: Pass::default(), f: [Svf::at(160.0, 0.8, sr), Svf::at(900.0, 0.7, sr)], far: Lp::at(3000.0, sr), ph: 0.0, honk: 0.0, pop: 0.0 };
        Synth {
            sr,
            link,
            p: Params::default(),
            want: Params::default(),
            motor: motor::Motor::new(0, sr),
            kind: 0,
            place: place::Place::new(sr),
            rail: rail::Rail::new(sr),
            hits: hits::Hits::new(sr),
            music: music::Music::new(sr),
            hall: Hall::new(sr),
            rng: Rng::new(11),
            pink: Default::default(),
            lanes: (0..PASS).map(|_| lane()).collect(),
            jet: ([Svf::at(110.0, 0.7, sr), Svf::at(2100.0, 5.0, sr)], 0.0, Lp::at(1500.0, sr)),
            road: [Svf::at(95.0, 0.9, sr), Svf::at(820.0, 0.8, sr), Svf::at(3600.0, 0.6, sr), Svf::at(230.0, 0.8, sr)],
            squeal: [Svf::at(980.0, 16.0, sr), Svf::at(1320.0, 14.0, sr), Svf::at(1900.0, 3.0, sr)],
            sq: 0.0,
            rush: [Svf::at(420.0, 0.6, sr); 2],
            blade: 0.0,
            horn: [0.0; 3],
            cabin: [Lp::at(700.0, sr); 4],
            room: Svf::at(105.0, 1.1, sr),
            shut: [Lp::at(900.0, sr); 2],
            warn: 0.0,
            left: 0,
            pair: [0.0; 2],
            second: false,
            dc: [Lp::at(12.0, sr); 2],
            limit: 1.0,
        }
    }
    fn mail(&mut self) {
        if let Ok(mut s) = self.link.0.try_lock() {
            self.want = s.0;
            for h in s.1.drain(..) {
                self.hits.play(h);
            }
        }
        let k = BLOCK as f32 / self.sr;
        let (q, slow) = ((k * 14.0).min(1.0), (k * 3.0).min(1.0));
        let (a, b) = (&mut self.p, &self.want);
        // 차를 바꾸면 소리를 줄였다가 새 엔진으로 켠다
        let run = if b.motor == self.kind { b.run } else { 0.0 };
        a.run += (run - a.run) * q;
        if b.motor != self.kind && a.run < 0.02 {
            self.kind = b.motor.min(3);
            self.motor = motor::Motor::new(self.kind, self.sr);
            (a.rpm, a.load) = (b.rpm, b.load);
        }
        if b.motor == self.kind {
            ease!(a, b, (k * 24.0).min(1.0), rpm load);
        }
        ease!(a, b, q, volume game roll rough wet skid horn air stall inside walk walk_pan);
        ease!(a, b, slow, music tunnel wind river rain city crowd cicada birds subway shop shop_pan fan aboard hall);
        ease!(a, b, q, train train_a train_pan);
        // 듣던 열차가 바뀌면 빠르기를 곧바로 옮긴다
        a.train_v = if (b.train_v - a.train_v).abs() > 3.0 { b.train_v } else { a.train_v + (b.train_v - a.train_v) * q };
        a.walk_kind = b.walk_kind;
        for (l, w) in self.lanes.iter_mut().zip(&b.pass) {
            let to = if l.p.id == w.id { w.gain } else { 0.0 };
            l.p.gain += (to - l.p.gain) * (k * 9.0).min(1.0);
            if l.p.id != w.id && l.p.gain < 0.004 {
                l.p = Pass { gain: 0.0, ..*w };
            }
            if l.p.id == w.id {
                ease!(l.p, w, q, pan shift speed big horn bike);
            }
            l.f[0].set(90.0 + l.p.speed * 5.0, 0.8, self.sr);
            l.f[1].set((520.0 + l.p.speed * 34.0) * l.p.shift.clamp(0.7, 1.4), 0.7, self.sr);
            l.far.set(700.0 + 7000.0 * l.p.gain.min(1.0), self.sr);
        }
        ease!(a.jet, b.jet, slow, gain pan shift speed);
        let a = self.p;
        self.motor.tune(a.rpm, a.load);
        self.place.tune(&a);
        self.rail.tune(&a);
        self.road[1].set(520.0 + a.roll * 13.0, 0.8, self.sr);
        self.road[0].set(60.0 + a.roll * 1.6, 0.9, self.sr);
        for r in &mut self.rush {
            r.set(180.0 + a.air * 15.0, 0.6, self.sr);
        }
        let f = 14000.0 * (1.0 - a.inside).powi(2) + 520.0;
        for c in &mut self.cabin {
            c.set(f, self.sr);
        }
        for c in &mut self.shut {
            c.set(if a.game < 0.6 { 700.0 } else { 18000.0 }, self.sr);
        }
    }
    fn frame(&mut self) -> [f32; 2] {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let p = self.p;
        let w = [self.rng.n(), self.rng.n()];
        let k = [self.pink[0].step(w[0]), self.pink[1].step(w[1])];
        // --- 내 탈것 ---
        let mut out = [0.0f32; 2]; // 창밖
        let mut near = [0.0f32; 2]; // 창 안에서도 또렷한 소리
        if p.run > 0.001 {
            let (ex, mech) = self.motor.step(p.rpm.max(200.0), p.load);
            let (ex, mech) = (ex * p.run, mech * p.run);
            if self.kind == 3 {
                // 두 날 프로펠러: 날이 지날 때마다 공기를 친다
                self.blade = (self.blade + p.rpm / 30.0 * dt).fract();
                let b = (1.0 - self.blade).powi(3) * (self.blade * 14.0).min(1.0);
                let thump = (b - 0.25) * 0.55 + k[0] * b * 1.1;
                let s = (ex * 0.85 + thump * (0.25 + 0.75 * p.load)) * 0.50 * p.run;
                out[0] += s + mech * 0.3;
                out[1] += s + mech * 0.3;
                let c = self.room.bp(ex + thump) * 0.45 * p.run;
                near[0] += c * p.inside;
                near[1] += c * p.inside;
            } else {
                let g = [0.40, 0.55, 0.42][self.kind];
                out[0] += (ex * 0.9 + mech * 0.8) * g;
                out[1] += (ex * 0.9 + mech * 0.8) * g;
                let c = (self.room.bp(ex) * 0.55 + mech * 0.18) * g * p.inside;
                near[0] += c;
                near[1] += c;
            }
        }
        if p.roll > 0.2 {
            let v = (p.roll / 28.0).min(2.0);
            let a = v.powf(1.35);
            let low = self.road[0].bp(k[0]) * a * 0.85;
            let mid = self.road[1].bp(k[1]) * a * (1.0 - p.rough * 0.6) * 0.42;
            let spray = self.road[2].bp(w[1]) * a * p.wet * 0.16;
            let dirt = self.road[3].bp(k[0]) * v.min(0.9) * p.rough * (0.7 + 0.6 * w[0].abs()) * 1.5;
            near[0] += low * p.inside * 0.8;
            near[1] += low * p.inside * 0.8;
            for o in &mut out {
                *o += low + mid + spray + dirt;
            }
            if p.skid > 0.01 {
                // 타이어 비명: 떨리는 두 음, 젖으면 물소리로 바뀐다
                self.sq = (self.sq + dt * 27.0).fract();
                let x = w[0] * (0.7 + 0.3 * sine(self.sq));
                let dry = (self.squeal[0].bp(x) * 6.5 + self.squeal[1].bp(x) * 4.5) * (1.0 - p.wet).max(0.12) * (1.0 - p.rough);
                let s = (dry + self.squeal[2].bp(w[1]) * 0.25) * p.skid * 0.55;
                out[0] += s;
                out[1] += s;
            }
        }
        // 맞바람
        if p.air > 1.0 {
            let a = (p.air / 40.0).powf(1.9).min(3.0);
            let g = if self.kind == 3 && p.run > 0.1 { 0.50 } else { 0.34 };
            for i in 0..2 {
                let s = self.rush[i].bp(k[i]) * a * g;
                out[i] += s;
                near[i] += s * 0.10 * p.inside;
            }
        }
        // 경적: 장3도 두 나팔
        if p.horn > 0.01 {
            let mut s = 0.0;
            for (h, f) in self.horn.iter_mut().zip([415.0, 523.0, 1046.0]) {
                *h = (*h + f * dt).fract();
                s += (sine(*h) * 2.6).tanh() * if f > 1000.0 { 0.15 } else { 0.5 };
            }
            out[0] += s * p.horn * 0.42;
            out[1] += s * p.horn * 0.42;
        }
        // --- 다른 차 ---
        let mut all = 0.0;
        for l in &mut self.lanes {
            let g = l.p.gain;
            if g < 0.002 && l.honk <= 0.0 {
                continue;
            }
            let v = (l.p.speed / 16.0).min(1.8);
            l.ph = (l.ph + (28.0 + l.p.speed * 2.2 - l.p.big * 8.0) * l.p.shift * dt).fract();
            let hum = (1.0 - l.ph).powi(2) - 0.33;
            let mut s = hum * (0.20 + 0.30 * l.p.big) + l.f[0].bp(k[0]) * (0.25 + v * 0.7) + l.f[1].bp(k[1]) * v * (0.75 + p.wet * 0.5) + w[0] * v * p.wet * 0.05;
            if l.p.bike > 0.01 {
                // 110cc 단기통: 느슨한 폭발음이 회전수를 따라 오르내린다
                l.pop = (l.pop + (24.0 + l.p.speed * 5.2) * l.p.shift * dt).fract();
                let e = (-l.pop * 9.0).exp();
                s = s * 0.45 + ((e - 0.11) * 2.2 + w[0] * e * 0.7).tanh() * l.p.bike * (0.55 + 0.25 * v);
            }
            if l.p.horn > 0.01 {
                l.honk = (l.honk + 440.0 * l.p.shift * dt).fract();
                s += ((sine(l.honk) + sine(l.honk * 1.25)) * 1.6).tanh() * l.p.horn * 0.6;
            }
            let s = l.far.lp(s) * g * 0.62;
            all += s;
            let q = pan(l.p.pan);
            out[0] += s * q[0];
            out[1] += s * q[1];
        }
        if p.jet.gain > 0.002 {
            let j = &mut self.jet;
            j.1 = (j.1 + 1900.0 * p.jet.shift.max(0.5) * dt).fract();
            let roar = j.0[0].lp(k[0]) * 2.6 + j.2.lp(k[1]) * 0.9;
            let s = (roar + (sine(j.1) * 0.4 + j.0[1].bp(k[1])) * 0.12 * p.jet.gain) * p.jet.gain;
            let q = pan(p.jet.pan);
            out[0] += s * q[0];
            out[1] += s * q[1];
        }
        // --- 둘레 ---
        let (a, b) = self.place.step(&p);
        let (c, d) = self.rail.step(&p, k);
        for i in 0..2 {
            out[i] += a[i] + c[i];
            near[i] += b[i] + d[i];
        }
        // 창 안에서는 바깥 소리가 둔하고 작다
        let shut = 1.0 - 0.72 * p.inside;
        for i in 0..2 {
            let x = self.cabin[i].lp(out[i]);
            out[i] = (if p.inside > 0.02 { self.cabin[i + 2].lp(x) } else { x }) * shut + near[i];
        }
        // 실속 경보
        if p.stall > 0.02 {
            self.warn = (self.warn + 640.0 * dt).fract();
            let s = ((self.warn - 0.5) * 2.0).clamp(-0.6, 0.6) * 0.10 * p.stall;
            out[0] += s;
            out[1] += s;
        }
        let h = self.hits.step();
        for i in 0..2 {
            out[i] += h[i] * 0.55;
        }
        // 터널과 골목의 울림
        if p.tunnel > 0.01 {
            let wet = self.hall.step((out[0] + out[1]) * 0.5 + all * 0.2, 1.1 + 1.2 * p.tunnel + 0.5 * p.hall);
            for i in 0..2 {
                out[i] += wet[i] * p.tunnel * 0.75;
            }
        }
        for i in 0..2 {
            out[i] = self.shut[i].lp(out[i]) * p.game;
        }
        if p.music > 0.002 {
            let m = self.music.step();
            for i in 0..2 {
                out[i] += m[i] * p.music * 1.05;
            }
        }
        // 갑자기 커져도 찢어지지 않게 부드럽게 누른다
        let top = out[0].abs().max(out[1].abs());
        let g = if top > 0.8 { 0.8 / top } else { 1.0 };
        self.limit += (g - self.limit) * if g < self.limit { 0.02 } else { 0.00008 };
        std::array::from_fn(|i| {
            let x = out[i] * self.limit;
            let x = x - self.dc[i].lp(x);
            (x * 1.05).tanh() * p.volume
        })
    }
    pub fn next(&mut self) -> [f32; 2] {
        if self.left == 0 {
            self.mail();
            self.left = BLOCK;
        }
        self.left -= 1;
        let v = self.frame();
        if v[0].is_finite() && v[1].is_finite() {
            return v;
        }
        // 수가 깨지면 새로 시작한다
        let link = self.link.clone();
        *self = Synth::new(self.sr, link);
        [0.0; 2]
    }
}
/// 왼쪽, 오른쪽을 번갈아 낸다.
impl Iterator for Synth {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.second {
            self.second = false;
            return Some(self.pair[1]);
        }
        self.pair = Synth::next(self);
        self.second = true;
        Some(self.pair[0])
    }
}
