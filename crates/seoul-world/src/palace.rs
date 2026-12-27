//! 궁궐 문과 전각. 골기와 지붕, 서까래, 다포 공포, 잡상까지 사진의 비례에 맞춰 세운다.
use crate::{city::code, hanok::K_HAN, landmarks::*, mesh::*, util::*};
use std::f32::consts::PI;

const WOOD: C4 = [0.088, 0.021, 0.013, 0.0];
const DARK: C4 = [0.040, 0.014, 0.010, 0.0];
const LEAF: C4 = [0.024, 0.072, 0.054, 0.0];
const BLUE: C4 = [0.022, 0.060, 0.125, 0.0];
const BRICK: C4 = [0.17, 0.045, 0.020, 0.0];
const CREAM: C4 = [0.46, 0.40, 0.27, 0.0];
const LIME: C4 = [0.47, 0.465, 0.44, 0.0];
const TILE_D: C4 = [0.070, 0.073, 0.078, 0.0];
/// 돌의 밝기: 광화문 육축과 월대의 밝은 화강석
pub const PALE: u8 = 235;

/// 지붕 한 채. w는 기둥 자리의 반길이, over는 처마 내밀기, yb는 공포 꼭대기 높이
pub struct Roof {
    pub w: V2,
    pub over: f32,
    pub yb: f32,
    pub rise: f32,
    pub lift: f32,
    /// 용마루 반길이
    pub ridge: f32,
    pub gable: bool,
    /// 1보다 작으면 윗부분이 잘린 아래층 지붕 (남는 물매의 비율)
    pub keep: f32,
}
const TG: f32 = 0.46;
fn drop(t: f32) -> f32 {
    (1.0 - t).max(0.0).powf(1.42)
}
impl Roof {
    fn half(&self) -> V2 {
        [self.w[0] + self.over, self.w[1] + self.over]
    }
    fn eave(&self) -> f32 {
        self.yb + 0.30 - self.rise * drop(self.w[1] / self.half()[1])
    }
    fn ext(&self, t: f32, f: f32) -> f32 {
        self.lift * 0.42 * t * t * f.abs().powi(3)
    }
    fn up(&self, t: f32, f: f32) -> f32 {
        self.lift * t.powi(3) * f.abs().powf(2.7)
    }
    /// 긴 쪽 지붕면의 반길이
    fn long(&self, t: f32) -> f32 {
        let hx = self.half()[0];
        if self.gable { lerp(self.ridge, hx, ((t - TG) / (1.0 - TG)).max(0.0)) } else { lerp(self.ridge, hx, t) }
    }
    /// 지붕면의 점: end=false 긴 쪽, true 옆. t 0 마루 → 1 처마, f −1..1
    fn at(&self, end: bool, k: f32, t: f32, f: f32) -> V3 {
        let (hz, e, y) = (self.half()[1], self.ext(t, f), self.eave() + self.rise * drop(t) + self.up(t, f));
        if end { [k * (self.long(t) + e), y, f * (t * hz + e)] } else { [f * (self.long(t) + e), y, k * (t * hz + e)] }
    }
    pub fn top(&self) -> f32 {
        self.eave() + self.rise
    }
    fn build(&self, s: &mut Shape, f: &Frame) {
        let hz = self.half()[1];
        let put = |p: V3| f.p(p[0], p[2], p[1]);
        let t0 = 1.0 - self.keep;
        let tile = code(K_HAN, 3, 110, 120.0, 1.0);
        for k in [-1.0f32, 1.0] {
            for end in [false, true] {
                let (nu, wide) = if end { (24, hz) } else { (44, self.half()[0]) };
                let a = if end && self.gable { t0.max(TG) } else { t0 };
                let t = |v: f32| lerp(a, 1.0, v);
                let out = if end { f.dir(k * 0.5, 0.0, 1.0) } else { f.dir(0.0, k * 0.5, 1.0) };
                let w = |t: f32| if end { t * hz } else { self.long(t) };
                surf(&mut s.solid, nu, 12, |u, v| put(self.at(end, k, t(v), u * 2.0 - 1.0)), |u, v| [(u * 2.0 - 1.0) * w(t(v)), t(v) * hz * 1.13], |_, _| out, tile);
                // 처마 끝 막새와 그 아래 평고대
                let e = |u: f32, d: f32, inn: f32| { let p = self.at(end, k, 1.0 - inn, u * 2.0 - 1.0); put([p[0], p[1] - d, p[2]]) };
                let side = if end { f.dir(k, 0.0, 0.0) } else { f.dir(0.0, k, 0.0) };
                surf(&mut s.solid, nu, 1, |u, v| e(u, 0.19 * (1.0 - v), 0.0), |u, v| [(u * 2.0 - 1.0) * wide, 0.19 * v], |_, _| side, code(K_HAN, 4, 110, 120.0, 1.0));
                surf(&mut s.prop, nu, 1, |u, v| e(u, 0.19 + 0.12 * v, 0.010 * v), |_, _| [0.0; 2], |_, _| side, LEAF);
                // 개판: 서까래 위를 덮은 널. 안쪽 끝은 공포 꼭대기에 닿는다
                let ti = (if end { self.w[1] / hz } else { self.w[1] / hz }).max(a);
                let under = |u: f32, v: f32| { let t = lerp(1.0, ti, v); let p = self.at(end, k, t, u * 2.0 - 1.0); put([p[0], p[1] - 0.30 - 0.05 * v, p[2]]) };
                surf(&mut s.prop, nu, 3, under, |_, _| [0.0; 2], |_, _| [0.0, -1.0, 0.0], [0.13, 0.048, 0.022, 0.0]);
                // 서까래: 모서리로 갈수록 부챗살로 벌어진다
                let n = (wide * 2.0 / 0.36) as i32;
                for i in 0..=n {
                    let g = i as f32 / n as f32 * 2.0 - 1.0;
                    let q = |t: f32, d: f32, g: f32| { let p = self.at(end, k, t, g); put([p[0], p[1] - d, p[2]]) };
                    let (o, inn) = (q(0.955, 0.46, g), q(ti, 0.46, g * 0.97));
                    s.prop.tube(inn, o, 0.085, 0.080, 5, LEAF, false);
                    let d = norm3(sub3(o, inn));
                    let tip = [o[0] + d[0] * 0.015, o[1] + d[1] * 0.015, o[2] + d[2] * 0.015];
                    s.prop.tube(o, tip, 0.080, 0.080, 6, BRICK, true);
                    // 부연: 처마 끝까지 나온 네모난 덧서까래
                    let (a, b) = (q(0.86, 0.33, g), q(0.992, 0.33, g));
                    s.prop.tube(a, b, 0.072, 0.066, 4, LEAF, false);
                    let d = norm3(sub3(b, a));
                    s.prop.tube(b, [b[0] + d[0] * 0.012, b[1] + d[1] * 0.012, b[2] + d[2] * 0.012], 0.066, 0.066, 4, CREAM, true);
                }
            }
            // 합각
            if self.gable && self.keep > 0.99 {
                let x = k * (self.ridge - 0.35);
                let y = |t: f32| self.eave() + self.rise * drop(t);
                let g = |z: f32, y: f32| f.p(x, z, y);
                let z = TG * hz;
                face(&mut s.prop, [g(-z, y(TG) - 0.1), g(z, y(TG) - 0.1), g(0.0, y(0.0)), g(0.0, y(0.0))], f.dir(k, 0.0, 0.0), [[0.0; 2]; 4], [0.20, 0.052, 0.030, 0.0]);
                for j in [-1.0f32, 1.0] {
                    for i in 0..4 {
                        let (a, b) = (i as f32 / 4.0 * TG, (i + 1) as f32 / 4.0 * TG);
                        let p = |t: f32, d: f32| f.p(k * (self.ridge + 0.02), j * t * hz, y(t) - d);
                        face(&mut s.prop, [p(a, 0.0), p(b, 0.0), p(b, 0.42), p(a, 0.42)], f.dir(k, 0.0, 0.0), [[0.0; 2]; 4], [0.12, 0.028, 0.018, 0.0]);
                    }
                }
            }
            // 추녀마루: 양성을 바른 흰 띠 위에 검은 기왓등, 끝에 잡상
            for j in [-1.0f32, 1.0] {
                let a = if self.gable { t0.max(TG) } else { t0 };
                let c = |t: f32, d: f32| { let p = self.at(false, k, t, j); put([p[0], p[1] + d, p[2]]) };
                let n = 10;
                for i in 0..n {
                    let t = |i: i32| lerp(a, 0.985, i as f32 / n as f32);
                    s.prop.tube(c(t(i), 0.16), c(t(i + 1), 0.16), 0.27, 0.27, 8, LIME, i == n - 1);
                    s.prop.tube(c(t(i), 0.40), c(t(i + 1), 0.40), 0.13, 0.13, 6, TILE_D, i == n - 1);
                }
                if self.gable && self.keep > 0.99 {
                    let p = |t: f32, d: f32| f.p(j * (self.ridge - 0.1), k * t * hz, self.eave() + self.rise * drop(t) + d);
                    for i in 0..5 {
                        let (a, b) = (i as f32 / 5.0 * TG, (i + 1) as f32 / 5.0 * TG);
                        s.prop.tube(p(a, 0.18), p(b, 0.18), 0.26, 0.26, 8, LIME, true);
                        s.prop.tube(p(a, 0.42), p(b, 0.42), 0.12, 0.12, 6, TILE_D, true);
                    }
                }
                for i in 0..7 {
                    let q = c(0.965 - i as f32 * 0.042, 0.50);
                    s.prop.tube(q, [q[0], q[1] + 0.20, q[2]], 0.085, 0.055, 6, TILE_D, true);
                    s.prop.tube([q[0], q[1] + 0.20, q[2]], [q[0], q[1] + 0.34, q[2]], 0.062, 0.040, 6, TILE_D, true);
                }
                let q = c(0.965 - 0.36, 0.42);
                s.prop.tube(q, [q[0], q[1] + 0.62, q[2]], 0.20, 0.10, 6, TILE_D, true);
                // 토수: 추녀 끝에 씌운 용머리
                let (a, b) = (c(0.97, -0.34), c(1.03, -0.26));
                s.prop.tube(a, b, 0.17, 0.12, 6, TILE_D, true);
            }
        }
        if self.keep > 0.99 && self.ridge > 0.6 {
            let y = self.top();
            s.prop.block(f.p(0.0, 0.0, y - 0.15), f.d, self.ridge + 0.15, 0.25, 0.95, LIME);
            s.prop.tube(f.p(-self.ridge - 0.15, 0.0, y + 0.86), f.p(self.ridge + 0.15, 0.0, y + 0.86), 0.20, 0.20, 8, TILE_D, true);
            // 취두
            for k in [-1.0f32, 1.0] {
                let x = k * self.ridge;
                s.prop.block(f.p(x, 0.0, y - 0.1), f.d, 0.42, 0.30, 1.35, TILE_D);
                s.prop.block(f.p(x + k * 0.12, 0.0, y + 1.25), f.d, 0.28, 0.24, 0.50, TILE_D);
                s.prop.tube(f.p(x + k * 0.20, 0.0, y + 1.7), f.p(x - k * 0.22, 0.0, y + 2.15), 0.17, 0.05, 6, TILE_D, true);
            }
        }
    }
}

/// 기둥과 판벽, 창방·평방, 다포 공포로 된 한 층. y0 바닥, yb 공포 꼭대기
#[allow(clippy::too_many_arguments)]
fn storey(s: &mut Shape, f: &Frame, w: V2, y0: f32, yb: f32, nx: i32, nz: i32, open: bool) {
    let hb = if open { 1.15 } else { 1.65 };
    let s1 = hb / 1.15;
    let (yp, r) = (yb - hb, 0.30);
    let yc = yp - 0.74;
    let edge = |n: i32, h: f32, i: i32| lerp(-h, h, i as f32 / n as f32);
    for i in 0..=nx {
        for k in [-1.0, 1.0] {
            s.prop.tube(f.p(edge(nx, w[0], i), k * w[1], y0), f.p(edge(nx, w[0], i), k * w[1], yp), r, r * 0.94, 12, WOOD, false);
        }
    }
    for i in 1..nz {
        for k in [-1.0, 1.0] {
            s.prop.tube(f.p(k * w[0], edge(nz, w[1], i), y0), f.p(k * w[0], edge(nz, w[1], i), yp), r, r * 0.94, 12, WOOD, false);
        }
    }
    // 판벽과 문틀, 살창
    if !open {
        s.prop.block(f.p(0.0, 0.0, y0), f.d, w[0] - 0.10, w[1] - 0.10, yp - y0, DARK);
    }
    for k in [-1.0f32, 1.0] {
        for (h, o, end) in [(w[0], w[1], false), (w[1], w[0], true)] {
            let at = |a: f32, d: f32, y: f32| if end { f.p(k * (o + d), a, y) } else { f.p(a, k * (o + d), y) };
            let dir = if end { f.r } else { f.d };
            let n = ((h * 2.0) / 0.62) as i32;
            for i in 0..=n {
                s.prop.block2(at(edge(n, h, i), -0.06, y0), dir, 0.055, 0.06, yc - y0, if i % 2 == 0 { WOOD } else { LEAF }, WOOD, false);
            }
            for y in [y0 + (yc - y0) * 0.30, y0 + (yc - y0) * 0.92] {
                s.prop.block2(at(0.0, -0.03, y), dir, h, 0.08, 0.12, LEAF, LEAF, true);
            }
            // 창방(단청)과 평방
            s.prop.block2(at(0.0, 0.0, yc), dir, h + 0.35, 0.13, 0.40, LEAF, LEAF, true);
            let m = (h * 2.0 / 1.1) as i32;
            for i in 0..m {
                let c = (i as f32 + 0.5) / m as f32 * 2.0 - 1.0;
                for (dx, wd, col) in [(0.0, 0.17, BLUE), (-0.26, 0.035, CREAM), (0.26, 0.035, CREAM), (-0.36, 0.05, BRICK), (0.36, 0.05, BRICK)] {
                    s.prop.block2(at(c * h + dx, 0.135, yc + 0.05), dir, wd, 0.012, 0.30, col, col, true);
                }
            }
            s.prop.block2(at(0.0, 0.02, yc + 0.40), dir, h + 0.42, 0.06, 0.10, BRICK, BRICK, true);
            s.prop.block2(at(0.0, 0.0, yc + 0.50), dir, h + 0.50, 0.27, 0.24, LEAF, LEAF, true);
            // 포벽
            s.prop.block2(at(0.0, 0.0, yp), dir, h, 0.06, hb, [0.17, 0.060, 0.030, 0.0], WOOD, false);
            // 공포: 세 겹으로 내민 살미와 그 위에 가로놓인 첨차
            let n = (h * 2.0 / 1.02).round() as i32;
            for i in 0..=n {
                let a = edge(n, h, i);
                for t in 0..4 {
                    let (t0, y) = (t as f32, yp + t as f32 * 0.27 * s1);
                    let l = 0.42 + 0.27 * t0;
                    s.prop.block2(at(a, l * 0.5, y + 0.02), dir, 0.075, l * 0.5, 0.19 * s1, LEAF, LEAF, true);
                    // 쇠서 끝: 아래로 휘어 나온 혀
                    let (p, q) = (at(a, l - 0.04, y + 0.12), at(a, l + 0.28, y + if t < 3 { 0.02 } else { 0.26 }));
                    s.prop.tube(p, q, 0.095, 0.035, 4, if t % 2 == 0 { BLUE } else { LEAF }, true);
                    if t < 3 {
                        let c = if (t + i) % 2 == 0 { BLUE } else { LEAF };
                        s.prop.block2(at(a, l - 0.06, y + 0.19 * s1), dir, 0.38 + 0.03 * t0, 0.06, 0.15 * s1, c, c, true);
                        for e in [-1.0f32, 0.0, 1.0] {
                            s.prop.block2(at(a + e * 0.31, l - 0.06, y + 0.14), dir, 0.075, 0.075, 0.07, BRICK, BRICK, true);
                        }
                    }
                }
            }
            s.prop.block2(at(0.0, 1.05, yb - 0.06), dir, h + 1.0, 0.13, 0.22, LEAF, LEAF, true);
        }
    }
}

/// 광화문, 숭례문, 흥인지문
pub fn gate(s: &mut Shape, f: &Frame, id: u32) {
    let g = dims(id);
    let (hx, hz, h) = (g.base[0], g.base[1], g.h);
    let holes: Vec<(f32, f32, f32)> = if id == 10 { vec![(0.0, 2.55, 5.9), (-8.7, 2.15, 5.3), (8.7, 2.15, 5.3)] } else { vec![(0.0, 2.7, 5.8)] };
    stone(s, f, hx, hz, h, &holes, PALE);
    // 여장: 검은 전돌 담에 흰 무늬판
    for k in [-1.0f32, 1.0] {
        let bar = |s: &mut Shape, a: V2, half: f32, end: bool| {
            let d = if end { f.r } else { f.d };
            let at = |t: f32, o: f32, y: f32| if end { f.p(a[0] + k * o, a[1] + t, y) } else { f.p(a[0] + t, a[1] + k * o, y) };
            s.prop.block2(at(0.0, 0.0, h), d, half, 0.32, 0.95, [0.066, 0.064, 0.064, 0.0], TILE_D, false);
            s.prop.block2(at(0.0, 0.0, h + 0.95), d, half + 0.06, 0.40, 0.14, TILE_D, TILE_D, true);
            let n = (half / 1.12) as i32;
            for i in 0..n {
                let t = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * half;
                s.prop.block2(at(t, 0.325, h + 0.14), d, 0.40, 0.02, 0.68, [0.47, 0.45, 0.40, 0.0], CREAM, true);
                s.prop.block2(at(t, 0.35, h + 0.36), d, 0.13, 0.015, 0.24, [0.15, 0.10, 0.09, 0.0], CREAM, true);
            }
        };
        bar(s, [0.0, k * (hz - 0.32)], hx, false);
        bar(s, [k * (hx - 0.32), 0.0], hz - 0.64, true);
    }
    // 문짝: 안쪽으로 열어 둔 붉은 널문
    for (x, w, t) in &holes {
        for k in [-1.0f32, 1.0] {
            s.prop.block2(f.p(x + k * (w - 0.12), -hz * 0.25, 0.05), f.r, w * 0.92, 0.07, t - w * 0.75, [0.24, 0.040, 0.022, 0.0], WOOD, true);
            for i in 0..5 {
                s.prop.block2(f.p(x + k * (w - 0.20), -hz * 0.25, 0.5 + i as f32 * (t - w * 0.75 - 0.8) / 4.0), f.r, w * 0.90, 0.02, 0.09, DARK, DARK, true);
            }
        }
    }
    if id == 10 {
        terrace(s, f, hz, 0.30);
    }
    let a = s.prop.pos.len();
    let (y1, r1) = (h + 4.05, Roof { w: g.low, over: g.over, yb: h + 4.05, rise: 5.0, lift: g.lift, ridge: g.low[0] * 0.55, gable: false, keep: 0.50 });
    storey(s, f, g.low, h - 0.2, y1, g.n[0], g.n[1], false);
    r1.build(s, f);
    let y2 = y1 + 5.35;
    let r2 = Roof { w: g.up, over: g.over + 0.45, yb: y2, rise: 5.1, lift: g.lift + 0.15, ridge: (g.up[0] + g.over) * 0.55, gable: false, keep: 1.0 };
    storey(s, f, g.up, y1 + 0.3, y2, g.n[0], g.n[1], false);
    r2.build(s, f);
    lit(&mut s.prop, a, 0.15, 13.0);
}
/// 문의 치수: 돌 축대, 아래층, 위층의 반길이
pub struct Gate {
    pub base: V2,
    pub h: f32,
    pub low: V2,
    pub up: V2,
    pub n: [i32; 2],
    pub over: f32,
    pub lift: f32,
}
pub fn dims(id: u32) -> Gate {
    match id {
        10 => Gate { base: [16.2, 7.2], h: 7.9, low: [14.2, 5.1], up: [12.6, 3.9], n: [3, 2], over: 3.2, lift: 1.75 },
        11 => Gate { base: [16.5, 8.6], h: 7.6, low: [12.8, 5.0], up: [11.3, 3.8], n: [5, 2], over: 3.0, lift: 1.2 },
        _ => Gate { base: [15.5, 8.4], h: 7.4, low: [12.4, 5.0], up: [11.0, 3.8], n: [5, 2], over: 2.9, lift: 1.2 },
    }
}
/// 현판이 걸리는 곳: (앞으로 나온 거리, 가운데 높이)
pub fn plaque(id: u32) -> (f32, f32) {
    let g = dims(id);
    (g.up[1] + 1.75, g.h + 4.05 + 5.35 - 0.75)
}

/// 근정전: 두 단의 월대 위 두 층 지붕.
pub fn hall(s: &mut Shape, f: &Frame, hx: f32, hz: f32) {
    let (bx, bz) = (hx.min(15.0), hz.min(10.5));
    let c = code(18, 2, PALE, 3.0, 40.0);
    for (i, k) in [(0, 11.0f32), (1, 6.5)] {
        let i = i as f32;
        s.solid.block2(f.p(0.0, 0.0, -1.2 + i * 1.5), f.d, bx + k, bz + k, 2.7, c, c, false);
        rails(s, f, [bx + k - 0.4, bz + k - 0.4], 1.5 + i * 1.5);
    }
    let y = 3.0;
    let a = s.prop.pos.len();
    storey(s, f, [bx, bz], y, y + 6.6, 5, 5, false);
    Roof { w: [bx, bz], over: 3.4, yb: y + 6.6, rise: 9.0, lift: 1.5, ridge: bx * 0.6, gable: false, keep: 0.42 }.build(s, f);
    let (ux, uz) = (bx * 0.76, bz * 0.68);
    storey(s, f, [ux, uz], y + 7.4, y + 13.4, 5, 5, false);
    Roof { w: [ux, uz], over: 3.6, yb: y + 13.4, rise: 7.6, lift: 1.55, ridge: ux * 0.86, gable: true, keep: 1.0 }.build(s, f);
    lit(&mut s.prop, a, 0.15, 8.0);
}
/// 네 면을 두른 돌난간
fn rails(s: &mut Shape, f: &Frame, r: V2, y: f32) {
    for q in [-1.0f32, 1.0] {
        for (h, o, end) in [(r[0], r[1], false), (r[1], r[0], true)] {
            let at = |t: f32, y: f32| if end { f.p(q * o, t, y) } else { f.p(t, q * o, y) };
            rail(s, &at, if end { f.r } else { f.d }, -h, h, y);
        }
    }
}
const RAIL: C4 = [0.50, 0.475, 0.425, 0.0];
/// 돌난간 한 줄: 여덟모 돌대와 동자기둥
fn rail(s: &mut Shape, at: &dyn Fn(f32, f32) -> V3, d: V2, a: f32, b: f32, y: f32) {
    let n = ((b - a) / 1.9).round().max(1.0) as i32;
    s.prop.tube(at(a, y + 0.78), at(b, y + 0.78), 0.095, 0.095, 8, RAIL, true);
    s.prop.block2(at((a + b) * 0.5, y), d, (b - a) * 0.5, 0.16, 0.14, RAIL, RAIL, false);
    for i in 0..=n {
        let t = lerp(a, b, i as f32 / n as f32);
        s.prop.block(at(t, y), d, 0.13, 0.13, 0.92, RAIL);
        s.prop.tube(at(t, y + 0.92), at(t, y + 1.18), 0.13, 0.05, 8, RAIL, true);
        if i < n {
            let m = t + (b - a) / n as f32 * 0.5;
            s.prop.tube(at(m, y + 0.12), at(m, y + 0.72), 0.13, 0.085, 8, RAIL, false);
        }
    }
}
/// 광화문 앞 월대: 남쪽으로 뻗은 돌 마당. h는 땅에서 윗면까지
pub const TERRACE: [f32; 3] = [14.8, 48.6, 0.62];
pub fn terrace(s: &mut Shape, f: &Frame, z0: f32, sink: f32) {
    let [hx, l, h] = TERRACE;
    let c = code(18, 2, PALE, 1.0, 40.0);
    let path = code(18, 2, 205, 1.0, 41.0);
    let mid = z0 + l * 0.5;
    s.solid.block2(f.p(0.0, mid, h - sink - 1.6), f.d, hx, l * 0.5, 1.6 + 0.0, c, c, false);
    // 가운데 어도는 한 뼘 높다
    s.solid.block2(f.p(0.0, mid, h - sink - 0.1), f.d, 3.4, l * 0.5 - 0.6, 0.18, path, path, false);
    for k in [-1.0f32, 1.0] {
        let at = |t: f32, y: f32| f.p(k * (hx - 0.3), t, y);
        rail(s, &at, f.r, z0 + 0.4, z0 + l - 0.4, h - sink);
        let at = |t: f32, y: f32| f.p(k * t, z0 + l - 0.3, y);
        rail(s, &at, f.d, 4.2, hx - 0.3, h - sink);
    }
    // 남쪽 계단
    for i in 0..3 {
        s.solid.block2(f.p(0.0, z0 + l + 0.2 + i as f32 * 0.4, h - sink - 1.6), f.d, 4.0, 0.22, 1.6 - 0.16 * (i + 1) as f32, c, c, false);
    }
}

/// 기념비전: 네 면이 트인 한 채. 사모지붕에 절병통을 얹고 안에 비석이 선다.
pub fn pavilion() -> Shape {
    let mut s = Shape::default();
    let f = Frame { d: [1.0, 0.0], r: [0.0, 1.0] };
    for i in 0..4 {
        for j in 0..4 {
            if (1..3).contains(&i) && (1..3).contains(&j) {
                continue;
            }
            let k = [-4.0, -1.5, 1.5, 4.0f32];
            s.prop.tube([k[i], 0.0, k[j]], [k[i], 1.0, k[j]], 0.38, 0.34, 10, STONE, true);
            s.prop.tube([k[i], 1.0, k[j]], [k[i], 3.9, k[j]], 0.25, 0.24, 12, WOOD, false);
        }
    }
    // 기둥 사이 낙양각과 난간
    for k in [-1.0f32, 1.0] {
        for i in 0..22 {
            let t = -3.75 + i as f32 * 0.357;
            if k > 0.0 && t.abs() < 1.3 {
                continue;
            }
            s.prop.block([t, 0.5, k * 4.0], [1.0, 0.0], 0.030, 0.030, 0.95, WOOD);
            s.prop.block([k * 4.0, 0.5, t], [1.0, 0.0], 0.030, 0.030, 0.95, WOOD);
        }
        for y in [0.45f32, 0.95, 1.42] {
            s.prop.block2([k * 4.0, y, 0.0], [1.0, 0.0], 0.05, 4.0, 0.09, WOOD, WOOD, true);
            if k < 0.0 {
                s.prop.block2([0.0, y, -4.0], [1.0, 0.0], 4.0, 0.05, 0.09, WOOD, WOOD, true);
            } else {
                for q in [-2.75f32, 2.75] {
                    s.prop.block2([q, y, 4.0], [1.0, 0.0], 1.25, 0.05, 0.09, WOOD, WOOD, true);
                }
            }
        }
        for t in [-4.0f32, -1.5, 1.5, 4.0] {
            for e in [-1.0f32, 1.0] {
                if (t + e * 0.4).abs() > 4.0 {
                    continue;
                }
                s.prop.block2([t + e * 0.32, 2.05, k * 4.0], [1.0, 0.0], 0.09, 0.05, 1.2, LEAF, LEAF, true);
                s.prop.block2([k * 4.0, 2.05, t + e * 0.32], [1.0, 0.0], 0.05, 0.09, 1.2, LEAF, LEAF, true);
            }
        }
    }
    // 비석: 받침과 몸돌, 머릿돌
    s.prop.block([0.0, 0.0, 0.0], [1.0, 0.0], 0.95, 1.3, 0.55, STONE);
    s.prop.block([0.0, 0.55, 0.0], [1.0, 0.0], 0.55, 0.22, 2.0, [0.30, 0.30, 0.29, 0.1]);
    s.prop.block([0.0, 2.55, 0.0], [1.0, 0.0], 0.68, 0.30, 0.5, STONE);
    // 창방 위의 공포와 사모지붕
    let n = s.prop.pos.len();
    storey(&mut s, &f, [4.0, 4.0], 3.25, 5.15, 3, 3, true);
    let r = Roof { w: [4.0, 4.0], over: 3.15, yb: 5.15, rise: 4.0, lift: 1.35, ridge: 0.01, gable: false, keep: 1.0 };
    r.build(&mut s, &f);
    let _ = n;
    s.prop.block([0.0, 4.6, 0.0], [1.0, 0.0], 4.0, 4.0, 0.1, DARK);
    lathe(&mut s.prop, [0.0, r.top() - 0.1, 0.0], &[(0.42, 0.0), (0.42, 0.3), (0.22, 0.4), (0.38, 0.7), (0.20, 1.0), (0.26, 1.2), (0.10, 1.4), (0.14, 1.6), (0.01, 2.0)], 12, TILE_D);
    for u in &mut s.prop.uv {
        *u = [1000.15, 7.0];
    }
    s
}

/// 홍예문이 뚫린 돌 축대.
fn stone(s: &mut Shape, f: &Frame, hx: f32, hz: f32, h: f32, arches: &[(f32, f32, f32)], seed: u8) {
    let c = code(18, 2, seed, h, hx);
    let mut ring: Vec<V2> = vec![[-hx, -1.5], [-hx, h], [hx, h], [hx, -1.5]];
    let mut v = arches.to_vec();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (x, w, t) in &v {
        ring.push([x + w, -1.5]);
        for i in 0..=16 {
            let a = i as f32 / 16.0 * PI;
            ring.push([x + w * a.cos(), t - w + w * a.sin()]);
        }
        ring.push([x - w, -1.5]);
        // 문 안쪽 벽과 둥근 천장
        let arc = |u: f32| if u < 0.2 { [x + w, lerp(-1.5, t - w, u / 0.2)] } else if u > 0.8 { [x - w, lerp(t - w, -1.5, (u - 0.8) / 0.2)] } else { let a = (u - 0.2) / 0.6 * PI; [x + w * a.cos(), t - w + w * a.sin()] };
        surf(&mut s.solid, 40, 1, |u, k| f.p(arc(u)[0], lerp(-hz, hz, k), arc(u)[1]), |u, k| [k * hz * 2.0, u * 12.0], |u, _| { let p = arc(u); f.dir(x - p[0], 0.0, t - w - p[1] + 0.01) }, c);
        // 홍예석: 무지개 모양으로 짠 테두리 돌
        for k in [-1.0f32, 1.0] {
            let n = 13;
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32 * PI + 0.012, (i + 1) as f32 / n as f32 * PI - 0.012);
                let q = |a: f32, r: f32| f.p(x + (w + r) * a.cos(), k * (hz + 0.035), t - w + (w + r) * a.sin());
                face(&mut s.solid, [q(a, 0.0), q(b, 0.0), q(b, 0.62), q(a, 0.62)], f.dir(0.0, k, 0.0), [[0.1, 0.1], [0.6, 0.1], [0.6, 0.55], [0.1, 0.55]], code(18, 2, seed - 12 * (i % 3) as u8, h, hx));
            }
        }
    }
    for t in triangulate(&[ring]) {
        for k in [-1.0, 1.0] {
            let p = t.map(|q| f.p(q[0], k * hz, q[1]));
            let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
            let o = f.dir(0.0, k, 0.0);
            let ix = if d3(n, o) > 0.0 { [0, 1, 2] } else { [0, 2, 1] };
            let b = s.solid.pos.len() as u32;
            for i in ix {
                s.solid.v(p[i], o, t[i], c);
            }
            s.solid.idx.extend([b, b + 1, b + 2]);
        }
    }
    for k in [-1.0, 1.0] {
        face(&mut s.solid, [f.p(k * hx, -hz, -1.5), f.p(k * hx, hz, -1.5), f.p(k * hx, hz, h), f.p(k * hx, -hz, h)], f.dir(k, 0.0, 0.0), [[-hz, -1.5], [hz, -1.5], [hz, h], [-hz, h]], c);
    }
    face(&mut s.solid, [f.p(-hx, -hz, h), f.p(hx, -hz, h), f.p(hx, hz, h), f.p(-hx, hz, h)], [0.0, 1.0, 0.0], [[-hx, -hz], [hx, -hz], [hx, hz], [-hx, hz]], c);
}
