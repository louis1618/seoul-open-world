//! 둘레의 소리: 바람, 비, 도시, 사람들, 매미, 새, 횡단보도, 지하철.
use crate::{Params, dsp::*};

/// 핑크 잡음 (낮은 소리가 더 큰 자연스러운 잡음)
#[derive(Clone, Default)]
pub struct Pink([f32; 3]);
impl Pink {
    pub fn step(&mut self, w: f32) -> f32 {
        let b = &mut self.0;
        b[0] = 0.99765 * b[0] + w * 0.0990460;
        b[1] = 0.96300 * b[1] + w * 0.2965164;
        b[2] = 0.57000 * b[2] + w * 1.0526913;
        (b[0] + b[1] + b[2] + w * 0.1848) * 0.22
    }
}
/// 느리게 일렁이는 값 0..1
struct Drift {
    y: f32,
    to: f32,
    left: f32,
    hold: f32,
}
impl Drift {
    fn new(hold: f32) -> Self {
        Drift { y: 0.5, to: 0.5, left: 0.0, hold }
    }
    fn step(&mut self, dt: f32, r: &mut Rng) -> f32 {
        self.left -= dt;
        if self.left <= 0.0 {
            self.to = r.f();
            self.left = self.hold * r.range(0.5, 1.5);
        }
        self.y += (self.to - self.y) * (dt * 2.0 / self.hold).min(1.0);
        self.y
    }
}
struct Talker {
    f0: f32,
    ph: f32,
    a: Svf,
    b: Svf,
    left: f32,
    amp: f32,
    to: f32,
    pan: [f32; 2],
    slide: f32,
}
struct Drop {
    t: f32,
    f: f32,
    ph: f32,
    v: f32,
    pan: [f32; 2],
}
struct Chirp {
    t: f32,
    kind: u8,
    f: f32,
    ph: f32,
    v: f32,
    pan: [f32; 2],
}
/// 가게 스피커의 경쾌한 노래. 직접 지은 여덟 마디를 돌리며, 열린 문으로 새어 나오듯 먹먹하게 들린다
struct Tune {
    sr: f32,
    t: f32,
    ph: [f32; 6],
    out: [Lp; 2],
    hat: Svf,
    box_: Svf,
}
impl Tune {
    fn new(sr: f32) -> Self {
        Tune { sr, t: 0.0, ph: [0.0; 6], out: [Lp::at(1500.0, sr); 2], hat: Svf::at(7000.0, 0.8, sr), box_: Svf::at(620.0, 0.5, sr) }
    }
    fn step(&mut self, n: f32) -> f32 {
        const BPM: f32 = 112.0;
        // 장조 네 화음 (밑음, 화음 셋): 반음 번호, 라2 = 0
        const CH: [[f32; 4]; 4] = [[3.0, 15.0, 19.0, 22.0], [10.0, 14.0, 17.0, 22.0], [0.0, 12.0, 15.0, 19.0], [8.0, 15.0, 20.0, 24.0]];
        const LEAD: [i8; 32] = [31, -1, 29, 27, -1, 27, 29, -1, 34, -1, 31, -1, 29, -1, -1, -1, 27, -1, 27, 29, -1, 31, -1, 27, 32, -1, 31, 29, -1, 27, -1, -1];
        let hz = |s: f32| 110.0 * (s / 12.0).exp2();
        let dt = 1.0 / self.sr;
        self.t += dt;
        let b = self.t * BPM / 60.0;
        let (bar, x) = ((b / 4.0) as usize, b.fract());
        let c = CH[bar % 4];
        let gap = |x: f32, d: f32| (-(x * 60.0 / BPM) / d).exp();
        // 북, 손뼉, 하이햇
        let kick = sine(0.11 * 48.0 * (1.0 - (-x * 60.0 / BPM * 26.0).exp()) + x * 26.0) * gap(x, 0.13);
        let clap = if (b as usize) % 2 == 1 { n * gap(x, 0.055) } else { 0.0 };
        let h = (b * 2.0).fract() * 0.5;
        let hat = self.hat.bp(n) * gap(h, 0.028);
        // 베이스와 화음은 엇박에
        let e = (b * 2.0) as usize;
        let mut s = kick * 0.9 + clap * 0.32 + hat * 0.22;
        self.ph[0] = (self.ph[0] + hz(c[0] - 12.0) * dt).fract();
        s += (self.ph[0] * 2.0 - 1.0) * 0.30 * gap(h, 0.20);
        let off = if e % 2 == 1 { gap(h, 0.16) } else { gap(h, 0.05) * 0.4 };
        for i in 1..4 {
            self.ph[i] = (self.ph[i] + hz(c[i]) * dt).fract();
            s += (self.ph[i] * 2.0 - 1.0) * 0.13 * off;
        }
        let l = LEAD[e % 32];
        if l >= 0 && (bar / 8) % 2 == 1 || l >= 0 && bar % 8 >= 4 {
            self.ph[4] = (self.ph[4] + hz(l as f32) * dt).fract();
            s += (if self.ph[4] < 0.5 { 1.0 } else { -1.0 }) * 0.12 * gap(h, 0.22);
        }
        let s = (s * 0.8).tanh();
        let far = self.out[0].lp(s);
        let far = self.out[1].lp(far);
        (far * 0.8 + self.box_.bp(s) * 0.5) * 0.16
    }
}
pub struct Place {
    sr: f32,
    r: Rng,
    pink: [Pink; 3],
    // 바람
    gust: Drift,
    slow: Drift,
    wind: [Svf; 2],
    whistle: Svf,
    // 비
    hiss: [Svf; 2],
    roof: Svf,
    drops: Vec<Drop>,
    // 도시
    hum: [Svf; 2],
    far: Svf,
    swell: Drift,
    honk: (f32, f32, [f32; 2]),
    // 사람
    talk: Vec<Talker>,
    // 매미
    cic: [Svf; 3],
    cic_ph: f32,
    cic_t: f32,
    cic_env: Drift,
    chirps: Vec<Chirp>,
    // 신호음
    walk_t: f32,
    walk_ph: f32,
    // 지하철
    train: f32,
    train_wait: f32,
    rail: [Svf; 2],
    water: [Svf; 2],
    // 가게 음악과 실외기
    tune: Tune,
    fan: (f32, Svf, Drift),
}
impl Place {
    pub fn new(sr: f32) -> Self {
        let mut r = Rng::new(97);
        let talk = (0..9)
            .map(|i| Talker { f0: if i % 2 == 0 { r.range(98.0, 145.0) } else { r.range(180.0, 245.0) }, ph: r.f(), a: Svf::at(500.0, 5.0, sr), b: Svf::at(1500.0, 7.0, sr), left: r.f(), amp: 0.0, to: 0.0, pan: pan(r.range(-0.9, 0.9)), slide: 1.0 })
            .collect();
        Place {
            sr,
            pink: Default::default(),
            gust: Drift::new(1.4),
            slow: Drift::new(5.0),
            wind: [Svf::at(300.0, 0.8, sr); 2],
            whistle: Svf::at(900.0, 6.0, sr),
            hiss: [Svf::at(4200.0, 0.5, sr); 2],
            roof: Svf::at(700.0, 0.7, sr),
            drops: Vec::with_capacity(48),
            hum: [Svf::at(130.0, 0.6, sr); 2],
            far: Svf::at(620.0, 0.7, sr),
            swell: Drift::new(3.5),
            honk: (-1.0, 0.0, [0.5; 2]),
            talk,
            cic: [Svf::at(5200.0, 9.0, sr), Svf::at(4300.0, 12.0, sr), Svf::at(6900.0, 5.0, sr)],
            cic_ph: 0.0,
            cic_t: 0.0,
            cic_env: Drift::new(6.0),
            chirps: Vec::with_capacity(12),
            walk_t: 0.0,
            walk_ph: 0.0,
            train: -1.0,
            train_wait: 14.0,
            rail: [Svf::at(64.0, 1.4, sr), Svf::at(210.0, 2.0, sr)],
            water: [Svf::at(480.0, 0.9, sr), Svf::at(900.0, 0.9, sr)],
            tune: Tune::new(sr),
            fan: (0.0, Svf::at(520.0, 0.8, sr), Drift::new(8.0)),
            r,
        }
    }
    /// (바깥에서 들리는 소리, 지붕·몸에 직접 닿는 소리)
    pub fn step(&mut self, p: &Params) -> ([f32; 2], [f32; 2]) {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let w = [self.r.n(), self.r.n()];
        let k = [self.pink[0].step(w[0]), self.pink[1].step(w[1])];
        let mut out = [0.0f32; 2];
        let mut body = [0.0f32; 2];

        // 바람: 세기에 따라 낮은 웅웅거림이 높아진다
        let gust = self.gust.step(dt, &mut self.r) * 0.6 + self.slow.step(dt, &mut self.r) * 0.6;
        let blow = p.wind * (0.35 + gust);
        if p.wind > 0.001 {
            for i in 0..2 {
                out[i] += self.wind[i].lp(k[i]) * blow * 0.85;
            }
            let s = self.whistle.bp(k[0]) * blow * blow * 0.5;
            out[0] += s * 0.7;
            out[1] += s;
        }
        // 강가의 물결
        if p.river > 0.001 {
            let lap = 0.45 + 0.55 * sine(self.cic_t * 0.23) * sine(self.cic_t * 0.091 + 0.3);
            for i in 0..2 {
                out[i] += self.water[i].bp(k[i]) * p.river * lap * 0.40;
            }
        }
        // 비
        if p.rain > 0.001 {
            let a = p.rain.sqrt() * 0.12;
            for i in 0..2 {
                out[i] += self.hiss[i].bp(w[i]) * a + k[i] * a * 0.7;
            }
            let rate = p.rain * (28.0 + 90.0 * p.inside);
            if self.drops.len() < 46 && self.r.chance(rate * dt) {
                let x = self.r.range(-1.0, 1.0);
                self.drops.push(Drop { t: 0.0, f: self.r.range(900.0, 3800.0), ph: 0.0, v: self.r.range(0.02, 0.10), pan: pan(x) });
            }
            let roof = self.roof.bp(k[0]) * p.rain * p.inside * 0.6;
            body[0] += roof;
            body[1] += roof;
        }
        for d in &mut self.drops {
            d.t += dt;
            d.ph += d.f * (1.0 + d.t * 9.0) * dt;
            let s = sine(d.ph) * (-d.t * 170.0).exp() * d.v;
            let (a, b) = if p.inside > 0.5 { (&mut body, 1.5) } else { (&mut out, 0.8) };
            a[0] += s * d.pan[0] * b;
            a[1] += s * d.pan[1] * b;
        }
        self.drops.retain(|d| d.t < 0.035);

        // 멀리 깔리는 도시 소리
        if p.city > 0.001 {
            let s = 0.6 + 0.6 * self.swell.step(dt, &mut self.r);
            let mid = self.far.bp(self.pink[2].step(self.r.n())) * 0.34;
            for i in 0..2 {
                out[i] += (self.hum[i].lp(k[i]) * 0.55 + mid) * p.city * s;
            }
            // 가끔 멀리서 들리는 경적
            if self.honk.0 < 0.0 && self.r.chance(p.city * dt / 26.0) {
                self.honk = (self.r.range(0.18, 0.5), 0.0, pan(self.r.range(-1.0, 1.0)));
            }
            if self.honk.0 >= 0.0 {
                self.honk.1 += dt;
                let t = self.honk.1;
                let e = (t * 60.0).min(1.0) * ((self.honk.0 - t) * 30.0).clamp(0.0, 1.0);
                let s = (sine(t * 402.0) + sine(t * 507.0) + 0.5 * sine(t * 804.0)) * e * 0.012 * p.city;
                out[0] += s * self.honk.2[0];
                out[1] += s * self.honk.2[1];
                if t > self.honk.0 {
                    self.honk.0 = -1.0;
                }
            }
        }
        // 사람들의 웅성거림: 말소리의 억양만 있고 낱말은 없다
        if p.crowd > 0.001 {
            let mut s = [0.0f32; 2];
            for t in &mut self.talk {
                t.left -= dt;
                if t.left <= 0.0 {
                    let quiet = self.r.chance(0.28);
                    t.left = if quiet { self.r.range(0.15, 0.9) } else { self.r.range(0.09, 0.24) };
                    t.to = if quiet { 0.0 } else { self.r.range(0.4, 1.0) };
                    t.slide = self.r.range(0.88, 1.16);
                    let v = [(720.0, 1250.0), (480.0, 1900.0), (330.0, 2250.0), (430.0, 900.0), (360.0, 760.0)][(self.r.f() * 4.99) as usize];
                    let up = if t.f0 > 160.0 { 1.16 } else { 1.0 };
                    t.a.set(v.0 * up, 5.0, sr);
                    t.b.set(v.1 * up, 8.0, sr);
                }
                t.amp += (t.to - t.amp) * dt * 38.0;
                t.ph += t.f0 * t.slide * dt;
                if t.ph >= 1.0 {
                    t.ph -= 1.0;
                }
                let g = (1.0 - t.ph).powi(3) * 2.0 - 0.5 + w[0] * 0.12;
                let v = (t.a.bp(g) + t.b.bp(g) * 0.45) * t.amp;
                s[0] += v * t.pan[0];
                s[1] += v * t.pan[1];
            }
            for i in 0..2 {
                out[i] += s[i] * 0.20 * p.crowd;
            }
        }
        self.cic_t += dt;
        if p.shop > 0.001 {
            let s = self.tune.step(w[0]) * p.shop;
            let q = pan(p.shop_pan);
            out[0] += s * q[0];
            out[1] += s * q[1];
        }
        if p.fan > 0.001 {
            // 60 Hz 압축기와 날개 바람
            self.fan.0 += dt;
            let e = 0.75 + 0.35 * self.fan.2.step(dt, &mut self.r);
            let t = self.fan.0;
            let s = (sine(t * 59.4) * 0.5 + sine(t * 118.8) * 0.34 + sine(t * 237.6) * 0.10 + self.fan.1.bp(k[1]) * (0.8 + 0.2 * sine(t * 14.2))) * e * p.fan * 0.10;
            out[0] += s;
            out[1] += s * 0.92;
        }
        // 매미: 끊임없이 우는 말매미 위로 참매미가 맴맴 운다
        if p.cicada > 0.001 {
            let e = 0.55 + 0.6 * self.cic_env.step(dt, &mut self.r);
            self.cic_ph = (self.cic_ph + 118.0 * dt).fract();
            let buzz = w[0] * (1.0 - self.cic_ph).powi(2);
            let a = self.cic[0].bp(buzz) * 0.75 + self.cic[2].bp(w[1]) * 0.08;
            let t = self.cic_t % 13.0;
            // 맴 맴 맴 맴 … 미이이
            let m = if t < 7.2 { let u = (t / 0.60).fract(); (u * 9.0).min(1.0) * (1.0 - u).powf(0.6) } else if t < 9.0 { ((9.0 - t) / 1.8).powf(0.8) } else { 0.0 };
            let b = self.cic[1].bp(w[1] * (0.5 + 0.5 * sine(self.cic_t * 96.0))) * m * 1.1;
            out[0] += (a * 0.9 + b * 0.45) * e * p.cicada;
            out[1] += (a * 0.7 + b * 0.8) * e * p.cicada;
        }
        // 새: 참새 짹짹, 까치 깍깍
        if p.birds > 0.001 && self.chirps.len() < 10 && self.r.chance(p.birds * dt * 0.55) {
            let kind = (self.r.f() < 0.28) as u8;
            let (x, v) = (pan(self.r.range(-1.0, 1.0)), self.r.range(0.25, 1.0));
            let f = if kind == 1 { 1500.0 } else { self.r.range(3600.0, 5200.0) };
            let n = if kind == 1 { 3 + (self.r.f() * 3.0) as i32 } else { 2 + (self.r.f() * 4.0) as i32 };
            for i in 0..n {
                let at = -(i as f32) * if kind == 1 { 0.115 } else { self.r.range(0.13, 0.22) };
                self.chirps.push(Chirp { t: at, kind, f: f * self.r.range(0.94, 1.06), ph: 0.0, v, pan: x });
            }
        }
        for c in &mut self.chirps {
            c.t += dt;
            if c.t < 0.0 {
                continue;
            }
            let s = if c.kind == 0 {
                let u = c.t / 0.075;
                c.ph += c.f * (1.0 + 0.35 * (u * 3.0).sin() - 0.25 * u) * dt;
                sine(c.ph) * (u * std::f32::consts::PI).sin().max(0.0) * (u < 1.0) as i32 as f32 * 0.055
            } else {
                let u = c.t / 0.085;
                c.ph += c.f * dt;
                (sine(c.ph) * 0.4 + w[0] * 0.5) * (0.5 + 0.5 * sine(c.t * 165.0)) * (u * std::f32::consts::PI).sin().max(0.0) * (u < 1.0) as i32 as f32 * 0.05
            };
            out[0] += s * c.v * c.pan[0] * p.birds.min(1.0);
            out[1] += s * c.v * c.pan[1] * p.birds.min(1.0);
        }
        self.chirps.retain(|c| c.t < 0.1);

        // 횡단보도 음향 신호기: 큰길은 귀뚜라미, 작은 길은 뻐꾸기
        if p.walk > 0.001 {
            self.walk_t += dt;
            let s = if p.walk_kind < 0.5 {
                let t = self.walk_t % 1.0;
                let u = (t / 0.026).fract();
                self.walk_ph += (2750.0 + 420.0 * u) * dt;
                if t < 0.42 { sine(self.walk_ph) * (u * std::f32::consts::PI).sin() } else { 0.0 }
            } else {
                let t = self.walk_t % 1.5;
                let (f, e) = if t < 0.20 { (660.0, (t / 0.20 * std::f32::consts::PI).sin()) } else if (0.27..0.62).contains(&t) { (528.0, ((t - 0.27) / 0.35 * std::f32::consts::PI).sin()) } else { (528.0, 0.0) };
                self.walk_ph += f * dt;
                (sine(self.walk_ph) + 0.18 * sine(self.walk_ph * 2.0)) * e
            } * p.walk * 0.17;
            let q = pan(p.walk_pan);
            out[0] += s * q[0];
            out[1] += s * q[1];
        }
        // 발밑으로 지나가는 지하철
        if p.subway > 0.001 || self.train >= 0.0 {
            if self.train < 0.0 {
                self.train_wait -= dt;
                if self.train_wait <= 0.0 {
                    self.train = 0.0;
                }
            } else {
                self.train += dt;
                let t = self.train;
                let e = (t / 4.0).min(1.0).powi(2) * ((15.0 - t) / 5.0).clamp(0.0, 1.0).powi(2);
                let c = (t * 1.55).fract();
                let clack = (-c * 22.0).exp() + (-(c - 0.16).rem_euclid(1.0) * 22.0).exp();
                let s = (self.rail[0].bp(k[0]) * 3.4 + self.rail[1].bp(k[1]) * (0.25 + clack * 0.9)) * e * p.subway;
                out[0] += s;
                out[1] += s;
                if t > 15.0 {
                    self.train = -1.0;
                    self.train_wait = self.r.range(70.0, 150.0);
                }
            }
        }
        (out, body)
    }
    pub fn tune(&mut self, p: &Params) {
        let f = 170.0 + 420.0 * p.wind.min(1.5);
        for w in &mut self.wind {
            w.set(f, 0.8, self.sr);
        }
        self.whistle.set(520.0 + 500.0 * p.wind, 6.0, self.sr);
    }
}
