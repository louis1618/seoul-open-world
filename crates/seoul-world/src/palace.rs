//! 궁궐 문과 전각. 골기와 지붕, 서까래, 다포 공포, 잡상까지 사진의 비례에 맞춰 세우고 단청과 나뭇결, 돌 스캔을 입힌다 (mono.wesl의 palace).
use crate::{city::code, hanok::K_HAN, landmarks::*, mesh::*, util::*};
use std::f32::consts::{PI, TAU};

const WOOD: C3 = [0.150, 0.036, 0.021];
const DARK: C3 = [0.075, 0.024, 0.015];
const LEAF: C3 = [0.022, 0.078, 0.054];
const RED: C3 = [0.215, 0.050, 0.024];
const LIME: C3 = [0.50, 0.49, 0.455];
const TILE_D: C3 = [0.066, 0.069, 0.074];
const ONE: C3 = [1.0; 3];
/// 광화문 육축과 월대의 밝은 새 화강석, 도성 문의 묵은 성돌
const PALE: C3 = [0.520, 0.508, 0.478];
const OLD: C3 = [0.375, 0.345, 0.295];
const IRON: C3 = [0.045, 0.043, 0.041];
const CARVED: C3 = [0.47, 0.445, 0.40];
type C3 = [f32; 3];

/// 면에 무늬를 앉히는 법
#[derive(Clone, Copy)]
enum Lay {
    /// m 그대로 (밑이 땅에서 뜬 높이)
    Flat(f32),
    /// 나뭇결이 긴 쪽으로 눕게
    Along,
    /// 단청판의 한 줄: u의 시작과 끝
    Row(f32, f32),
    /// 단청판의 한 칸을 가로세로로 되풀이
    Cell(f32, f32),
}
/// 재질 갈래, 색, 앉히는 법
#[derive(Clone, Copy)]
struct Skin(f32, C3, Lay);
fn row(i: i32, a: f32, b: f32) -> Skin {
    Skin(20.0 + i as f32, ONE, Lay::Row(a, b))
}
fn cell(i: i32) -> Skin {
    Skin(30.0 + i as f32, ONE, Lay::Cell(1.0, 1.0))
}
fn wood(c: C3) -> Skin {
    Skin(40.0, c, Lay::Along)
}
fn post(c: C3) -> Skin {
    Skin(40.0, c, Lay::Flat(0.0))
}
fn rock(c: C3) -> Skin {
    Skin(51.0, c, Lay::Flat(0.0))
}
impl Skin {
    /// 너비 w, 높이 h인 면에서 왼쪽 아래로부터 (x, y)
    fn at(&self, x: f32, y: f32, w: f32, h: f32) -> V2 {
        match self.2 {
            Lay::Flat(o) => [x - w * 0.5, y + o],
            Lay::Along => [y, x],
            Lay::Row(a, b) => [lerp(a, b, x / w), 1.0 - y / h],
            Lay::Cell(n, m) => [x / w * n, (1.0 - y / h) * m],
        }
    }
}
/// 재질을 붙여 가며 그리는 붓. sky=하늘이 트인 정도, flood=밤 조명
struct Pen<'a> {
    m: &'a mut MeshBuf,
    sky: f32,
    flood: f32,
}
/// 궁궐 전각의 단청은 오래 바래 갈색이 돈다 (근정전 사진 평균 65,61,57). 다시 지은 숭례문과 광화문은 그대로 둔다
pub fn faded(m: &mut MeshBuf) {
    for (c, k) in m.col.iter_mut().zip(&m.uv1) {
        if (20.0..40.0).contains(&k[0]) {
            *c = [1.0, 0.93, 0.80, c[3]];
        }
        // 처마 끝과 포벽의 석간주도 오래 바래 어둡다
        if k[0] == 40.0 && c[0] > 0.2 {
            *c = [c[0] * 0.56, c[1] * 0.50, c[2] * 0.62, c[3]];
        }
    }
}
impl Pen<'_> {
    fn col(&self, k: &Skin) -> C4 {
        [k.1[0], k.1[1], k.1[2], self.flood]
    }
    fn done(&mut self, k: &Skin) {
        self.m.uv1.resize(self.m.pos.len(), [k.0, self.sky]);
    }
    /// 네모난 면. p는 바깥에서 볼 때 왼쪽 아래부터 반시계 방향
    fn pane(&mut self, p: [V3; 4], w: f32, h: f32, k: Skin) {
        let c = self.col(&k);
        self.m.quad(p, [k.at(0.0, 0.0, w, h), k.at(w, 0.0, w, h), k.at(w, h, w, h), k.at(0.0, h, w, h)], c);
        self.done(&k);
    }
    /// 네모난 부재. c 밑면 가운데, d 긴 축, side 긴 옆면, end 마구리, lid 위아래
    #[allow(clippy::too_many_arguments)]
    fn bar(&mut self, c: V3, d: V2, hx: f32, hz: f32, h: f32, side: Skin, end: Skin, lid: Skin) {
        let r = right(d);
        let p = |a: f32, b: f32, y: f32| [c[0] + d[0] * a * hx + r[0] * b * hz, c[1] + y, c[2] + d[1] * a * hx + r[1] * b * hz];
        let (w, l) = (hx * 2.0, hz * 2.0);
        self.pane([p(-1., 1., 0.), p(1., 1., 0.), p(1., 1., h), p(-1., 1., h)], w, h, side);
        self.pane([p(1., -1., 0.), p(-1., -1., 0.), p(-1., -1., h), p(1., -1., h)], w, h, side);
        self.pane([p(1., 1., 0.), p(1., -1., 0.), p(1., -1., h), p(1., 1., h)], l, h, end);
        self.pane([p(-1., -1., 0.), p(-1., 1., 0.), p(-1., 1., h), p(-1., -1., h)], l, h, end);
        self.pane([p(-1., 1., h), p(1., 1., h), p(1., -1., h), p(-1., -1., h)], w, l, lid);
        self.pane([p(-1., -1., 0.), p(1., -1., 0.), p(1., 1., 0.), p(-1., 1., 0.)], w, l, lid);
    }
    /// 둥근 부재. 둘레와 길이를 m로 잰 좌표
    #[allow(clippy::too_many_arguments)]
    fn tube(&mut self, a: V3, b: V3, r0: f32, r1: f32, n: u32, k: Skin, cap: Option<Skin>) {
        let from = self.m.pos.len();
        let c = self.col(&k);
        self.m.tube(a, b, r0, r1, n, c, false);
        let e = sub3(b, a);
        let (l, s) = (d3(e, e).sqrt(), TAU * r0.max(r1));
        for u in &mut self.m.uv[from..] {
            *u = match k.0 as i32 {
                46 => [u[0], (1.0 - u[1]) * l],
                47 => *u,
                _ => [u[0] * s, u[1] * l],
            };
        }
        self.done(&k);
        if let Some(k) = cap {
            let ax = norm3(e);
            let up = if ax[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
            let (s, c) = (norm3(cross3(up, ax)), self.col(&k));
            let t = cross3(ax, s);
            let o = self.m.v(b, ax, k.at(r1, r1, r1 * 2.0, r1 * 2.0), c);
            for i in 0..=n {
                let (sn, cs) = (i as f32 / n as f32 * TAU).sin_cos();
                self.m.v(std::array::from_fn(|j| b[j] + (s[j] * cs + t[j] * sn) * r1), ax, k.at(r1 + cs * r1, r1 + sn * r1, r1 * 2.0, r1 * 2.0), c);
            }
            for i in 0..n {
                self.m.idx.extend([o, o + 1 + i, o + 2 + i]);
            }
            self.done(&k);
        }
    }
    /// 비스듬히 놓인 네모난 막대: 끝은 b
    #[allow(clippy::too_many_arguments)]
    fn stick(&mut self, a: V3, b: V3, hw: f32, hh: f32, side: Skin, lid: Skin, end: Skin) {
        let ax = norm3(sub3(b, a));
        let s = norm3(cross3([0.0, 1.0, 0.0], ax));
        let t = cross3(ax, s);
        let e = sub3(b, a);
        let l = d3(e, e).sqrt();
        let p = |q: V3, i: f32, j: f32| -> V3 { std::array::from_fn(|n| q[n] + s[n] * hw * i + t[n] * hh * j) };
        self.pane([p(a, 1., -1.), p(b, 1., -1.), p(b, 1., 1.), p(a, 1., 1.)].map(|v| v), l, hh * 2.0, side);
        self.pane([p(b, -1., -1.), p(a, -1., -1.), p(a, -1., 1.), p(b, -1., 1.)], l, hh * 2.0, side);
        self.pane([p(a, -1., -1.), p(b, -1., -1.), p(b, 1., -1.), p(a, 1., -1.)], l, hw * 2.0, lid);
        self.pane([p(b, -1., 1.), p(a, -1., 1.), p(a, 1., 1.), p(b, 1., 1.)], l, hw * 2.0, lid);
        self.pane([p(b, 1., -1.), p(b, -1., -1.), p(b, -1., 1.), p(b, 1., 1.)], hw * 2.0, hh * 2.0, end);
    }
    /// 첨차: 아래가 배처럼 둥글게 깎인 가로 부재
    #[allow(clippy::too_many_arguments)]
    fn arm(&mut self, c: V3, d: V2, l: f32, hz: f32, h: f32, side: Skin, end: Skin, lid: Skin) {
        let r = right(d);
        let p = |a: f32, b: f32, y: f32| [c[0] + d[0] * a + r[0] * b * hz, c[1] + y, c[2] + d[1] * a + r[1] * b * hz];
        let cut = [(-1.0f32, 0.50f32), (-0.70, 0.10), (-0.50, 0.0), (0.50, 0.0), (0.70, 0.10), (1.0, 0.50)];
        let col = self.col(&side);
        for q in cut.windows(2) {
            let ((a, y0), (b, y1)) = ((q[0].0 * l, q[0].1 * h), (q[1].0 * l, q[1].1 * h));
            let uv = |x: f32, y: f32| side.at(x + l, y, l * 2.0, h);
            self.m.quad([p(a, 1., y0), p(b, 1., y1), p(b, 1., h), p(a, 1., h)], [uv(a, y0), uv(b, y1), uv(b, h), uv(a, h)], col);
            self.m.quad([p(b, -1., y1), p(a, -1., y0), p(a, -1., h), p(b, -1., h)], [uv(-b, y1), uv(-a, y0), uv(-a, h), uv(-b, h)], col);
            self.done(&side);
            self.pane([p(a, -1., y0), p(b, -1., y1), p(b, 1., y1), p(a, 1., y0)], b - a, hz * 2.0, lid);
        }
        self.pane([p(l, 1., h * 0.5), p(l, -1., h * 0.5), p(l, -1., h), p(l, 1., h)], hz * 2.0, h * 0.5, end);
        self.pane([p(-l, -1., h * 0.5), p(-l, 1., h * 0.5), p(-l, 1., h), p(-l, -1., h)], hz * 2.0, h * 0.5, end);
        self.pane([p(-l, 1., h), p(l, 1., h), p(l, -1., h), p(-l, -1., h)], l * 2.0, hz * 2.0, lid);
    }
    /// 머리초를 양 끝에 둔 단청 보: a~b는 dir를 따라 잰 자리
    fn beam(&mut self, at: &dyn Fn(f32) -> V3, d: V2, a: f32, b: f32, hz: f32, h: f32) {
        let (l, k) = (b - a, (h * 8.0 * 0.30).min((b - a) * 0.5));
        let mut put = |x: f32, y: f32, u: f32, v: f32| if y - x > 1e-3 {
            // 뒷면은 반대로 재므로 좌우가 같은 무늬라야 한다: 머리초 판은 좌우 대칭
            self.bar(at((x + y) * 0.5), d, (y - x) * 0.5, hz, h, row(0, u, v), cell(4), wood(LEAF));
        };
        put(a, a + k, 0.0, 0.30);
        put(a + k, a + l - k, 0.30, 0.70);
        put(a + l - k, b, 0.70, 1.0);
    }
    fn sheet(&mut self, nu: usize, nv: usize, f: impl Fn(f32, f32) -> V3, uv: impl Fn(f32, f32) -> V2, out: V3, k: Skin) {
        let c = self.col(&k);
        surf(self.m, nu, nv, f, uv, |_, _| out, c);
        self.done(&k);
    }
}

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
    /// 맞배: 옆 지붕면이 없고 풍판이 처마까지 내려온다
    pub mat: bool,
    /// 푸른 유약 기와
    pub blue: bool,
    /// 용마루 없이 둥글게 넘어가는 무량각
    pub flat: bool,
}
impl Default for Roof {
    fn default() -> Self {
        Roof { w: [8.0, 5.0], over: 2.4, yb: 5.0, rise: 5.0, lift: 1.0, ridge: 5.0, gable: false, keep: 1.0, mat: false, blue: false, flat: false }
    }
}
const TG: f32 = 0.46;
fn drop(t: f32) -> f32 {
    (1.0 - t).max(0.0).powf(1.42)
}
impl Roof {
    fn tg(&self) -> f32 {
        if self.mat { 1.0 } else { TG }
    }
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
        if self.mat { hx } else if self.gable { lerp(self.ridge, hx, ((t - TG) / (1.0 - TG)).max(0.0)) } else { lerp(self.ridge, hx, t) }
    }
    /// 지붕면의 점: end=false 긴 쪽, true 옆. t 0 마루 → 1 처마, f −1..1
    fn at(&self, end: bool, k: f32, t: f32, f: f32) -> V3 {
        let (hz, e, y) = (self.half()[1], self.ext(t, f), self.eave() + self.rise * drop(t) + self.up(t, f));
        if end { [k * (self.long(t) + e), y, f * (t * hz + e)] } else { [f * (self.long(t) + e), y, k * (t * hz + e)] }
    }
    /// 평면의 점 위 지붕면의 높이
    fn under(&self, x: f32, z: f32) -> f32 {
        let hz = self.half()[1];
        let t = (z.abs() / hz).min(1.0);
        let (t, f) = if x.abs() <= self.long(t) || self.mat {
            (t, x / self.long(t).max(0.1))
        } else {
            let hx = self.half()[0];
            let t = ((x.abs() - self.ridge) / (hx - self.ridge).max(0.1)).clamp(0.0, 1.0);
            let t = if self.gable { lerp(TG, 1.0, t) } else { t };
            (t, z / (t * hz).max(0.1))
        };
        self.eave() + self.rise * drop(t) + self.up(t, f.clamp(-1.0, 1.0))
    }
    pub fn top(&self) -> f32 {
        self.eave() + self.rise
    }
    fn build(&self, s: &mut Shape, f: &Frame, flood: f32) {
        let hz = self.half()[1];
        let put = |p: V3| f.p(p[0], p[2], p[1]);
        let t0 = 1.0 - self.keep;
        let seed = if self.blue { 251 } else { 110 };
        let tg = self.tg();
        let tile = code(K_HAN, 3, seed, 120.0, 1.0);
        for k in [-1.0f32, 1.0] {
            for end in [false, true].into_iter().filter(|e| !(*e && self.mat)) {
                let (nu, wide) = if end { (24, hz) } else { (44, self.half()[0]) };
                let a = if end && self.gable { t0.max(TG) } else { t0 };
                let t = |v: f32| lerp(a, 1.0, v);
                let out = if end { f.dir(k * 0.5, 0.0, 1.0) } else { f.dir(0.0, k * 0.5, 1.0) };
                let w = |t: f32| if end { t * hz } else { self.long(t) };
                surf(&mut s.solid, nu, 12, |u, v| put(self.at(end, k, t(v), u * 2.0 - 1.0)), |u, v| [(u * 2.0 - 1.0) * w(t(v)), t(v) * hz * 1.13], |_, _| out, tile);
                // 처마 끝 막새와 그 아래 평고대
                let e = |u: f32, d: f32, inn: f32| { let p = self.at(end, k, 1.0 - inn, u * 2.0 - 1.0); put([p[0], p[1] - d, p[2]]) };
                let side = if end { f.dir(k, 0.0, 0.0) } else { f.dir(0.0, k, 0.0) };
                surf(&mut s.solid, nu, 1, |u, v| e(u, 0.19 * (1.0 - v), 0.0), |u, v| [(u * 2.0 - 1.0) * wide, 0.19 * v], |_, _| side, code(K_HAN, 4, seed, 120.0, 1.0));
                let mut g = Pen { m: &mut s.mono, sky: 0.65, flood };
                g.sheet(nu, 1, |u, v| e(u, 0.19 + 0.08 * v, 0.010 * v), |u, v| [v * 0.08, u * wide * 2.0], side, wood(RED));
                // 부연 사이의 착고판: 부연과 나란히 매화점과 붉은 눈꼴이 놓인다
                let n = (wide * 2.0 / 0.36) as i32;
                g.sheet(nu, 1, |u, v| e(u, 0.26 + 0.15 * v, 0.016), |u, v| [u * n as f32 * 0.25 + 0.0625, v], side, row(3, 0.0, 1.0));
                // 개판: 부연 위는 풀빛 널, 서까래 위는 흰 앙토. 안쪽 끝은 공포 꼭대기에 닿는다
                let ti = (self.w[1] / hz).max(a);
                let under = |u: f32, t: f32| { let p = self.at(end, k, t, u * 2.0 - 1.0); put([p[0], p[1] - 0.27 - 0.09 * ((1.0 - t) / (1.0 - ti)).min(1.0), p[2]]) };
                g.sheet(nu, 1, |u, v| under(u, lerp(1.0, 0.94, v)), |u, v| [u * n as f32, v * 2.0], [0.0, -1.0, 0.0], cell(6));
                g.sky = 0.55;
                g.sheet(nu, 3, |u, v| under(u, lerp(0.94, (ti - 1.1 / hz).max(a), v)), |u, v| [u * wide * 2.0, v * hz * (0.94 - ti)], [0.0, -1.0, 0.0], Skin(3.0, [0.50, 0.485, 0.45], Lay::Flat(0.0)));
                // 서까래: 모서리로 갈수록 부챗살로 벌어진다
                for i in 0..=n {
                    let q = i as f32 / n as f32 * 2.0 - 1.0;
                    let p = |t: f32, d: f32, g: f32| { let p = self.at(end, k, t, g); put([p[0], p[1] - d, p[2]]) };
                    g.sky = 0.60;
                    g.tube(p(ti, 0.46, q * 0.97), p(0.955, 0.46, q), 0.085, 0.080, 8, Skin(46.0, ONE, Lay::Flat(0.0)), Some(cell(0)));
                    // 부연: 처마 끝까지 나온 네모난 덧서까래
                    g.stick(p(0.86, 0.34, q), p(0.992, 0.34, q), 0.052, 0.058, row(2, 0.03, 0.22), row(2, 0.03, 0.22), cell(1));
                }
            }
            // 모서리로 갈수록 처마가 들려 포벽 위에 하늘이 비치는 틈이 생긴다: 기둥 줄을 따라 지붕 밑까지 막는다
            for end in [false, true].into_iter().filter(|e| !(*e && self.mat)) {
                let (h, o) = if end { (self.w[1], self.w[0]) } else { (self.w[0], self.w[1]) };
                let at = |u: f32, v: f32| {
                    let a = (u * 2.0 - 1.0) * h;
                    let (x, z) = if end { (k * o, a) } else { (a, k * o) };
                    f.p(x, z, lerp(self.yb - 0.15, (self.under(x, z) - 0.30).max(self.yb - 0.15), v))
                };
                let side = if end { f.dir(k, 0.0, 0.0) } else { f.dir(0.0, k, 0.0) };
                let mut g = Pen { m: &mut s.mono, sky: 0.30, flood };
                for q in [1.0f32, -1.0] {
                    g.sheet(24, 1, &at, |u, v| [v * 0.5, u * h * 2.0], side.map(|c| c * q), wood([0.026, 0.050, 0.038]));
                }
            }
            // 합각
            if self.gable && self.keep > 0.99 {
                let end = if self.mat { self.half()[0] } else { self.ridge };
                let x = k * (end - 0.35);
                let y = |t: f32| self.eave() + self.rise * drop(t);
                let base = y(tg) - 0.1;
                let g = |z: f32, y: f32| f.p(x, z, y);
                // 팔작은 전돌, 맞배는 세로 널을 이은 풍판
                let (kind, tone) = if self.mat { (41.0, [0.185, 0.046, 0.026, flood]) } else { (42.0, [0.21, 0.066, 0.040, flood]) };
                for i in 0..8 {
                    let (a, b) = (i as f32 / 8.0 * tg, (i + 1) as f32 / 8.0 * tg);
                    for q in [-1.0f32, 1.0] {
                        let (za, zb) = (q * a * hz, q * b * hz);
                        face(&mut s.mono, [g(za, base), g(zb, base), g(zb, y(b) - 0.02), g(za, y(a) - 0.02)], f.dir(k, 0.0, 0.0), [[za, 0.0], [zb, 0.0], [zb, y(b) - base], [za, y(a) - base]], tone);
                    }
                }
                s.mono.uv1.resize(s.mono.pos.len(), [kind, 0.7]);
                for j in [-1.0f32, 1.0] {
                    for i in 0..4 {
                        let (a, b) = (i as f32 / 4.0 * tg, (i + 1) as f32 / 4.0 * tg);
                        let p = |t: f32, d: f32| f.p(k * (end + 0.02), j * t * hz, y(t) - d);
                        face(&mut s.mono, [p(a, 0.0), p(b, 0.0), p(b, 0.42), p(a, 0.42)], f.dir(k, 0.0, 0.0), [[0.0, a * hz], [0.0, b * hz], [0.42, b * hz], [0.42, a * hz]], [WOOD[0], WOOD[1], WOOD[2], flood]);
                        s.mono.uv1.resize(s.mono.pos.len(), [40.0, 0.7]);
                    }
                }
            }
            // 추녀마루: 양성을 바른 흰 띠 위에 검은 기왓등, 끝에 잡상
            let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: flood * 0.6 };
            let (lime, tile) = (Skin(43.0, LIME, Lay::Flat(0.0)), Skin(44.0, TILE_D, Lay::Flat(0.0)));
            for j in [-1.0f32, 1.0] {
                let a = if self.gable { t0.max(TG) } else { t0 };
                let end = if self.mat { self.half()[0] } else { self.ridge };
                let c = |t: f32, d: f32| { let p = self.at(false, k, t, j); put([p[0], p[1] + d, p[2]]) };
                let n = 10;
                for i in if self.mat { 0..0 } else { 0..n } {
                    let t = |i: i32| lerp(a, 0.985, i as f32 / n as f32);
                    g.tube(c(t(i), 0.16), c(t(i + 1), 0.16), 0.27, 0.27, 12, lime, (i == n - 1).then_some(lime));
                    g.tube(c(t(i), 0.40), c(t(i + 1), 0.40), 0.13, 0.13, 8, tile, (i == n - 1).then_some(tile));
                }
                if self.gable && self.keep > 0.99 {
                    let p = |t: f32, d: f32| f.p(j * (end - 0.1), k * t * hz, self.eave() + self.rise * drop(t) + if self.mat { self.up(t, 1.0) } else { 0.0 } + d);
                    let n = if self.mat { 9 } else { 5 };
                    for i in 0..n {
                        let (a, b) = (i as f32 / n as f32 * tg, (i + 1) as f32 / n as f32 * tg);
                        g.tube(p(a, 0.18), p(b, 0.18), 0.26, 0.26, 12, lime, Some(lime));
                        g.tube(p(a, 0.42), p(b, 0.42), 0.12, 0.12, 8, tile, Some(tile));
                    }
                }
                for i in 0..7 {
                    let q = c(0.965 - i as f32 * 0.042, 0.50);
                    g.tube(q, [q[0], q[1] + 0.20, q[2]], 0.085, 0.055, 8, tile, Some(tile));
                    g.tube([q[0], q[1] + 0.20, q[2]], [q[0], q[1] + 0.34, q[2]], 0.062, 0.040, 8, tile, Some(tile));
                }
                let q = c(0.965 - 0.36, 0.42);
                g.tube(q, [q[0], q[1] + 0.62, q[2]], 0.20, 0.10, 8, tile, Some(tile));
                // 토수: 추녀 끝에 씌운 용머리
                let (a, b) = (c(0.97, -0.34), c(1.03, -0.26));
                g.tube(a, b, 0.17, 0.12, 8, tile, Some(tile));
            }
        }
        // 사모지붕 꼭대기의 절병통
        if self.keep > 0.99 && self.ridge <= 0.005 {
            let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: flood * 0.6 };
            let t = Skin(44.0, TILE_D, Lay::Flat(0.0));
            let mut y = self.top() - 0.25;
            for (r0, r1, h) in [(0.62, 0.50, 0.40), (0.34, 0.52, 0.34), (0.52, 0.30, 0.42), (0.20, 0.34, 0.26), (0.34, 0.05, 0.46)] {
                g.tube(f.p(0.0, 0.0, y), f.p(0.0, 0.0, y + h), r0, r1, 14, t, Some(t));
                y += h;
            }
        }
        if self.keep > 0.99 && self.ridge > 0.6 && !self.flat {
            let len = if self.mat { self.half()[0] } else { self.ridge };
            let y = self.top();
            let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: flood * 0.6 };
            let (lime, tile) = (Skin(43.0, LIME, Lay::Flat(0.0)), Skin(44.0, TILE_D, Lay::Flat(0.0)));
            g.bar(f.p(0.0, 0.0, y - 0.15), f.d, len + 0.15, 0.25, 0.95, lime, lime, lime);
            g.tube(f.p(-len - 0.15, 0.0, y + 0.86), f.p(len + 0.15, 0.0, y + 0.86), 0.20, 0.20, 10, tile, Some(tile));
            // 취두
            for k in [-1.0f32, 1.0] {
                let x = k * len;
                g.bar(f.p(x, 0.0, y - 0.1), f.d, 0.42, 0.30, 1.35, tile, tile, tile);
                g.bar(f.p(x + k * 0.12, 0.0, y + 1.25), f.d, 0.28, 0.24, 0.50, tile, tile, tile);
                g.tube(f.p(x + k * 0.20, 0.0, y + 1.7), f.p(x - k * 0.22, 0.0, y + 2.15), 0.17, 0.05, 8, tile, Some(tile));
            }
        }
    }
}

/// 뇌록을 칠한 꽃살창: 근정전 사진의 청록 기가 도는 낮은 채도에 맞췄다
const LATTICE: C3 = [0.046, 0.122, 0.110];
const GILT: C3 = [0.300, 0.190, 0.060];
/// 기둥 사이를 채우는 것: 트임, 판문, 꽃살창
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    Open,
    Board,
    Lattice,
    /// 문짝을 하나씩 짠 살창과 교창. 앞뒤 칸, 옆 칸의 열린 문을 비트로 적는다
    Leaves([u8; 3]),
}
/// 궁궐 정전의 짙은 석간주와 살창의 풀빛
const MAROON: C3 = [0.088, 0.025, 0.021];
const SASH: C3 = [0.042, 0.106, 0.068];
/// 기둥과 기둥 사이 한 칸: 머름, 문 네 짝, 문 위의 교창. at은 (가로, 밖으로, 높이)
fn bay(g: &mut Pen, at: &dyn Fn(f32, f32, f32) -> V3, dir: V2, x: [f32; 2], y: [f32; 2], open: bool) {
    let (red, net) = (wood(MAROON), Skin(53.0, SASH, Lay::Flat(0.0)));
    let rim = wood(SASH.map(|v| v * 0.80));
    let (m, h) = ((x[0] + x[1]) * 0.5, (x[1] - x[0]) * 0.5);
    let all = y[1] - y[0];
    let (sill, head) = (y[0] + all * if open { 0.03 } else { 0.13 }, y[0] + all * 0.745);
    let bar = |g: &mut Pen, a: f32, b: f32, y0: f32, y1: f32, o: f32, t: f32, k: Skin| g.bar(at((a + b) * 0.5, o, y0), dir, (b - a) * 0.5, t, y1 - y0, k, k, k);
    // 살창 한 짝: 살과 네 귀의 틀
    let sash = |g: &mut Pen, a: f32, b: f32, y0: f32, y1: f32| {
        let w = 0.065;
        bar(g, a + w, b - w, y0 + w, y1 - w, -0.030, 0.012, net);
        for (a, b, y0, y1) in [(a, a + w, y0, y1), (b - w, b, y0, y1), (a + w, b - w, y0, y0 + w), (a + w, b - w, y1 - w, y1)] {
            bar(g, a, b, y0, y1, -0.012, 0.034, rim);
        }
    };
    // 문지방과 문 위아래의 인방
    bar(g, x[0], x[1], head, head + 0.20, 0.0, 0.09, red);
    bar(g, x[0], x[1], y[1] - 0.10, y[1], 0.0, 0.09, red);
    if !open {
        bar(g, x[0], x[1], y[0], sill - 0.10, -0.04, 0.05, wood(LEAF));
        bar(g, x[0], x[1], sill - 0.12, sill, 0.0, 0.09, red);
        for i in 1..4 {
            let a = lerp(x[0], x[1], i as f32 / 4.0);
            bar(g, a - 0.05, a + 0.05, y[0], sill, 0.0, 0.07, red);
        }
    }
    bar(g, x[0], x[1], y[0], y[0] + 0.08, 0.0, 0.10, red);
    for i in 0..4 {
        let e = |i: i32| lerp(x[0], x[1], i as f32 / 4.0);
        if !open {
            sash(g, e(i) + 0.015, e(i + 1) - 0.015, sill + 0.01, head - 0.01);
        }
    }
    let n = (h * 2.0 / 1.7).round().max(2.0) as i32;
    for i in 0..n {
        let e = |i: i32| lerp(x[0], x[1], i as f32 / n as f32);
        sash(g, e(i) + 0.03, e(i + 1) - 0.03, head + 0.23, y[1] - 0.13);
    }
    if open {
        // 활짝 젖힌 문: 가운데 두 짝 너비로 어두운 안쪽이 보이고, 문짝의 흰 안쪽 면이 양옆에 붙는다
        let dark = Skin(0.0, [0.0060, 0.0050, 0.0045], Lay::Flat(0.0));
        bar(g, x[0], x[1], y[0] + 0.08, head, -0.05, 0.02, dark);
        for q in [-1.0f32, 1.0] {
            let (a, b) = (m + q * h * 0.54, m + q * h * 0.97);
            let (a, b) = (a.min(b), a.max(b));
            bar(g, a, b, sill + 0.02, head - 0.03, 0.055, 0.026, Skin(0.0, [0.58, 0.565, 0.52], Lay::Flat(0.0)));
            let hinge = m + q * h * 0.93;
            for t in [0.12, 0.84] {
                bar(g, hinge - 0.05, hinge + 0.05, lerp(sill, head, t), lerp(sill, head, t) + 0.09, 0.075, 0.016, Skin(0.0, IRON, Lay::Flat(0.0)));
            }
        }
    }
}
/// 기둥과 판벽, 창방·평방, 다포 공포로 된 한 층. y0 바닥, yb 공포 꼭대기
#[allow(clippy::too_many_arguments)]
fn storey(s: &mut Shape, f: &Frame, w: V2, y0: f32, yb: f32, nx: i32, nz: i32, fill: Fill, flood: f32) {
    tall(s, f, w, y0, yb, nx, nz, fill, flood, 4, LATTICE)
}
/// 다포 한 층. tiers 출목 단수
#[allow(clippy::too_many_arguments)]
fn tall(s: &mut Shape, f: &Frame, w: V2, y0: f32, yb: f32, nx: i32, nz: i32, fill: Fill, flood: f32, tiers: i32, lattice_c: C3) {
    let leaves = if let Fill::Leaves(v) = fill { Some(v) } else { None };
    let (open, lattice) = (fill == Fill::Open, fill == Fill::Lattice || leaves.is_some());
    let shaft = if leaves.is_some() { MAROON } else { WOOD };
    let mut g = Pen { m: &mut s.mono, sky: 0.55, flood };
    // 공포는 바깥으로 나갈수록 처마가 낮아지므로 지붕 밑에 남는 만큼 내려 세우고, 그 위 빈자리는 포벽이 막는다
    let hb = 1.95 - 0.36 * (4 - tiers) as f32;
    let s1 = 1.09;
    let (yp, r) = (yb - hb, 0.30);
    let yc = yp - 0.74;
    let edge = |n: i32, h: f32, i: i32| lerp(-h, h, i as f32 / n as f32);
    let mut spots: Vec<V2> = vec![];
    for i in 0..=nx {
        spots.extend([-1.0, 1.0].map(|k| [edge(nx, w[0], i), k * w[1]]));
    }
    for i in 1..nz {
        spots.extend([-1.0, 1.0].map(|k| [k * w[0], edge(nz, w[1], i)]));
    }
    for p in spots {
        let at = |y: f32| f.p(p[0], p[1], y);
        g.tube(at(y0), at(yc - 0.62), r, r * 0.95, 16, post(shaft), None);
        // 오래된 정전의 기둥머리에는 띠를 두르지 않았다
        g.tube(at(yc - 0.62), at(yc), r * 0.95, r * 0.94, 16, if leaves.is_some() { post(shaft) } else { Skin(47.0, WOOD, Lay::Flat(0.0)) }, None);
        g.tube(at(yc), at(yp), r * 0.94, r * 0.94, 16, post(LEAF), None);
    }
    // 판벽
    if !open {
        g.sky = 0.50;
        let k = if leaves.is_some() { wood(MAROON.map(|v| v * 0.7)) } else if lattice { Skin(48.0, lattice_c, Lay::Flat(0.0)) } else { Skin(45.0, DARK, Lay::Flat(0.0)) };
        g.bar(f.p(0.0, 0.0, y0), f.d, w[0] - 0.10, w[1] - 0.10, yp - y0, k, k, k);
    }
    for k in [-1.0f32, 1.0] {
        for (h, o, end) in [(w[0], w[1], false), (w[1], w[0], true)] {
            let at = |a: f32, d: f32, y: f32| if end { f.p(k * (o + d), a, y) } else { f.p(a, k * (o + d), y) };
            let dir = if end { f.r } else { f.d };
            g.sky = 0.65;
            let (n, yl) = (((h * 2.0) / 0.62) as i32, y0 + (yc - y0) * 0.30);
            for i in if open || lattice { 1..=0 } else { 0..=n } {
                let c = post(if i % 2 == 0 { WOOD } else { LEAF });
                g.bar(at(edge(n, h, i), -0.06, yl), dir, 0.050, 0.06, yc - yl, c, c, c);
            }
            if !open && !lattice {
                // 궁창: 붉은 널에 연꽃을 그린 아랫단
                let m = (h * 2.0 / 1.3).round();
                g.bar(at(0.0, -0.08, y0), dir, h, 0.07, yl - y0, row(6, 0.0, m * 0.25), row(6, 0.0, 0.25), wood(LEAF));
            }
            for y in [yl, y0 + (yc - y0) * 0.92].into_iter().filter(|_| !open && !lattice) {
                g.bar(at(0.0, -0.03, y), dir, h, 0.08, 0.12, wood(LEAF), wood(LEAF), wood(LEAF));
            }
            // 창방: 칸마다 양 끝에 머리초
            let bays = if end { nz } else { nx };
            if let Some(v) = leaves {
                let bits = if end { v[2] } else if k > 0.0 { v[0] } else { v[1] };
                for i in 0..bays {
                    bay(&mut g, &at, dir, [edge(bays, h, i) + r * 0.96, edge(bays, h, i + 1) - r * 0.96], [y0, yc], bits >> i & 1 == 1);
                }
            }
            for i in 0..bays {
                let (a, b) = (edge(bays, h, i), edge(bays, h, i + 1));
                g.beam(&|a| at(a, 0.0, yc), dir, a, b, 0.13, 0.40);
                // 정전의 창방 가운데는 흰 줄을 두른 풀빛 바탕이다
                let l = (b - a) * 0.5 - 0.96;
                if leaves.is_some() && l > 0.3 {
                    let (w, c) = (wood([0.42, 0.41, 0.36]), wood([0.036, 0.098, 0.062]));
                    g.bar(at((a + b) * 0.5, 0.131, yc + 0.055), dir, l, 0.006, 0.29, w, w, w);
                    g.bar(at((a + b) * 0.5, 0.134, yc + 0.080), dir, l - 0.03, 0.008, 0.24, c, c, c);
                }
            }
            for e in [-1.0f32, 1.0] {
                g.bar(at(e * (h + 0.22), 0.0, yc), dir, 0.22, 0.13, 0.40, row(7, 0.0, 0.1), cell(4), wood(LEAF));
            }
            g.bar(at(0.0, 0.02, yc + 0.40), dir, h + 0.42, 0.06, 0.10, row(2, 0.0, h / 2.04), cell(5), wood(RED));
            g.bar(at(0.0, 0.0, yc + 0.50), dir, h + 0.50, 0.27, 0.24, row(3, 0.0, h * 2.0 / 1.92), cell(4), wood(LEAF));
            // 포벽: 석간주 바탕, 공포 사이마다 연꽃
            let n = (h * 2.0 / 1.02).round() as i32;
            g.sky = 0.50;
            g.bar(at(0.0, 0.0, yp), dir, h, 0.06, hb, wood(RED), wood(RED), wood(RED));
            g.bar(at(0.0, 0.01, yp + 0.34), dir, h, 0.06, 0.52, row(5, 0.0, n as f32 * 0.25), row(5, 0.0, 0.1), wood(RED));
            // 공포: 네 겹으로 내민 살미와 그 위에 가로놓인 첨차
            g.sky = 0.65;
            for i in 0..=n {
                let a = edge(n, h, i);
                for t in 0..tiers {
                    let (t0, y) = (t as f32, yp + t as f32 * 0.27 * s1);
                    let l = 0.42 + 0.27 * t0;
                    g.bar(at(a, l * 0.5, y + 0.02), dir, 0.075, l * 0.5, 0.19 * s1, cell(4), row(1, 0.05, 0.45), wood(LEAF));
                    // 쇠서: 아래로 휘어 나온 붉은 혀, 끝에 흰 꽃
                    let (p, m, q) = (at(a, l - 0.06, y + 0.12), at(a, l + 0.13, y + 0.04), at(a, l + 0.29, y + if t < tiers - 1 { 0.05 } else { 0.27 }));
                    let (red, leaf) = (row(2, 0.04, 0.21), row(7, 0.0, 0.2));
                    g.stick(p, m, 0.060, 0.080, leaf, red, cell(3));
                    g.stick(m, q, 0.052, 0.052, leaf, red, cell(3));
                    if t < tiers - 1 {
                        let u = if (t + i) % 2 == 0 { 0.5 } else { 0.0 };
                        g.arm(at(a, l - 0.06, y + 0.19 * s1), dir, 0.40 + 0.03 * t0, 0.06, 0.16 * s1, row(1, u, u + 0.5), cell(4), wood(LEAF));
                        for e in [-1.0f32, 0.0, 1.0] {
                            g.bar(at(a + e * 0.32, l - 0.06, y + 0.35 * s1), dir, 0.080, 0.080, 0.08, cell(6), cell(6), wood(LEAF));
                        }
                    }
                }
            }
            // 외목도리
            for i in 0..bays {
                let (a, b) = (edge(bays, h, i) - if i == 0 { 1.0 } else { 0.0 }, edge(bays, h, i + 1) + if i == bays - 1 { 1.0 } else { 0.0 });
                g.beam(&|a| at(a, 1.05 - 0.27 * (4 - tiers) as f32, yp + 1.05 - 0.29 * (4 - tiers) as f32), dir, a, b, 0.13, 0.22);
            }
        }
    }
}

/// 광화문, 숭례문, 흥인지문
pub fn gate(s: &mut Shape, f: &Frame, id: u32) {
    let g = dims(id);
    let (hx, hz, h) = (g.base[0], g.base[1], g.h);
    let holes: Vec<(f32, f32, f32)> = if id == 10 { vec![(0.0, 2.55, 5.9), (-8.7, 2.15, 5.3), (8.7, 2.15, 5.3)] } else { vec![(0.0, 2.7, 5.8)] };
    // 숭례문의 묵은 돌은 거뭇한 잿빛 갈색이다 (사진 평균 143,125,112)
    let (tone, kind) = match id { 10 => (PALE, 19.0), 11 => ([0.262, 0.226, 0.194], 28.0), _ => (OLD, 28.0) };
    stone(s, f, hx, hz, h, &holes, tone, kind);
    let mut pen = Pen { m: &mut s.mono, sky: 0.95, flood: 0.5 };
    // 여장: 검은 전돌 담에 기와를 덮었다. 광화문에는 흰 무늬판이 줄지어 있다
    let brick = Skin(42.0, if id == 11 { [0.300, 0.268, 0.236] } else { [0.085, 0.082, 0.080] }, Lay::Flat(0.0));
    let tile = Skin(44.0, TILE_D, Lay::Flat(0.0));
    let white = Skin(3.0, [0.50, 0.48, 0.43], Lay::Flat(0.0));
    let rise = if id == 11 { 1.32 } else { 0.95 };
    for k in [-1.0f32, 1.0] {
        let mut wall = |a: V2, half: f32, end: bool| {
            let d = if end { f.r } else { f.d };
            let at = |t: f32, o: f32, y: f32| if end { f.p(a[0] + k * o, a[1] + t, y) } else { f.p(a[0] + t, a[1] + k * o, y) };
            pen.bar(at(0.0, 0.0, h), d, half, 0.32, rise, brick, brick, brick);
            pen.bar(at(0.0, 0.0, h + rise), d, half + 0.06, 0.40, 0.14, tile, tile, tile);
            let n = if id == 10 { (half / 1.12) as i32 } else { 0 };
            for i in 0..n {
                let t = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * half;
                pen.bar(at(t, 0.325, h + 0.14), d, 0.40, 0.02, 0.68, white, white, white);
                pen.bar(at(t, 0.35, h + 0.36), d, 0.13, 0.015, 0.24, brick, brick, brick);
            }
        };
        wall([0.0, k * (hz - 0.32)], hx, false);
        wall([k * (hx - 0.32), 0.0], hz - 0.64, true);
    }
    // 문짝: 안쪽으로 열어 둔 붉은 널문. 숭례문은 쇳조각을 비늘처럼 덧댔다
    pen.sky = 0.55;
    pen.flood = 0.25;
    for (x, w, t) in &holes {
        for k in [-1.0f32, 1.0] {
            let door = if id == 11 { Skin(50.0, ONE, Lay::Flat(0.0)) } else { Skin(41.0, [0.25, 0.046, 0.026], Lay::Flat(0.0)) };
            let iron = Skin(0.0, IRON, Lay::Flat(0.0));
            let top = t - w * 0.75;
            pen.bar(f.p(x + k * (w - 0.12), -hz * 0.25, 0.05), f.r, w * 0.92, 0.07, top, door, door, door);
            for i in 0..5 {
                pen.bar(f.p(x + k * (w - 0.20), -hz * 0.25, 0.42 + i as f32 * (top - 0.8) / 4.0), f.r, w * 0.90, 0.02, 0.09, iron, iron, iron);
            }
            // 둥근 문고리
            let c = f.p(x + k * (w - 0.24), -hz * 0.25 + w * 0.70, 1.35);
            let o = f.p(x + k * (w - 0.30), -hz * 0.25 + w * 0.70, 1.35);
            pen.tube(c, o, 0.11, 0.09, 12, iron, Some(iron));
        }
    }
    if id == 10 {
        terrace(s, f, hz, 0.30);
    }
    let (y1, r1) = (h + 4.05, Roof { w: g.low, over: g.over, yb: h + 4.05, rise: 5.0, lift: g.lift, ridge: g.low[0] * 0.55, gable: false, keep: 0.50, ..Roof::default() });
    storey(s, f, g.low, h - 0.2, y1, g.n[0], g.n[1], Fill::Board, 0.8);
    r1.build(s, f, 0.8);
    let y2 = y1 + 5.35;
    let r2 = Roof { w: g.up, over: g.over + 0.45, yb: y2, rise: 5.1, lift: g.lift + 0.15, ridge: (g.up[0] + g.over) * 0.55, gable: false, keep: 1.0, ..Roof::default() };
    storey(s, f, g.up, y1 + 0.3, y2, g.n[0], g.n[1], Fill::Board, 0.8);
    r2.build(s, f, 0.8);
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
    if id == 9 {
        return (10.5 * 0.68 + 1.45, 3.0 + 14.1 - 1.25 - 0.8);
    }
    let g = dims(id);
    let tall = match id { 10 => 1.5, 11 => 2.7, _ => 2.0 };
    (g.up[1] + 1.50, g.h + 4.05 + 5.35 - 1.30 - tall * 0.5)
}

/// 근정전 월대의 두 단: (반너비, 뒤 끝, 앞 끝). 지도에 그려진 석축의 실제 자리
pub const DECKS: [[f32; 3]; 2] = [[27.4, -19.8, 36.0], [22.2, -15.4, 29.0]];
/// 근정전: 두 단의 월대 위 두 층 지붕. 앞은 남쪽
pub fn hall(s: &mut Shape, f: &Frame, hx: f32, hz: f32) {
    let (bx, bz) = (hx.min(15.0), hz.min(10.5));
    for (i, [w, z0, z1]) in DECKS.into_iter().enumerate() {
        let y = -1.2 + i as f32 * 1.5;
        let (mid, l) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
        let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: 0.3 };
        let c = Skin(19.0, PALE, Lay::Flat(-1.2));
        let k = rock(CARVED);
        g.bar(f.p(0.0, mid, y), f.d, w, l, 2.56, c, c, Skin(17.0, CARVED, Lay::Flat(0.0)));
        // 갑석: 끝을 한 뼘 내민 덮개돌
        for (at, d, h) in [(f.p(0.0, z1 - 0.2, y + 2.56), f.d, w + 0.12), (f.p(0.0, z0 + 0.2, y + 2.56), f.d, w + 0.12), (f.p(w - 0.2, mid, y + 2.56), f.r, l), (f.p(0.2 - w, mid, y + 2.56), f.r, l)] {
            g.bar(at, d, h, 0.34, 0.16, k, k, k);
        }
        // 앞 계단과 소맷돌
        for j in 0..7 {
            g.bar(f.p(0.0, z1 + 0.17 + j as f32 * 0.34, y + 1.2), f.d, 3.0, 0.17, 1.5 - 0.2 * (j + 1) as f32, k, k, k);
        }
        for q in [-1.0f32, 1.0] {
            for j in 0..4 {
                g.bar(f.p(q * 3.2, z1 + 0.3 + j as f32 * 0.6, y + 1.2), f.r, 0.30, 0.2, 1.62 - 0.38 * j as f32, k, k, k);
            }
        }
        let y = y + 2.7;
        let e = 0.35;
        for q in [-1.0f32, 1.0] {
            rail(s, &|t, y| f.p(q * (w - e), t, y), f.r, z0 + e, z1 - e, y);
            rail(s, &|t, y| f.p(q * t, z1 - e, y), f.d, 3.4, w - e, y);
        }
        rail(s, &|t, y| f.p(t, z0 + e, y), f.d, e - w, w - e, y);
    }
    let y = 3.0;
    // 기단: 기둥 밑을 두른 장대석
    {
        let (k, c) = (rock(CARVED), Skin(17.0, CARVED, Lay::Flat(0.0)));
        Pen { m: &mut s.mono, sky: 0.7, flood: 0.4 }.bar(f.p(0.0, 0.0, y - 0.45), f.d, bx + 1.3, bz + 1.3, 0.46, k, k, c);
    }
    // 앞은 가운데와 양 끝 칸, 뒤와 옆은 가운데 칸을 열어 두었다
    storey(s, f, [bx, bz], y, y + 7.3, 5, 5, Fill::Leaves([0b10101, 0b00100, 0b00100]), 0.5);
    Roof { w: [bx, bz], over: 3.4, yb: y + 7.3, rise: 9.0, lift: 1.5, ridge: bx * 0.6, gable: false, keep: 0.42, ..Roof::default() }.build(s, f, 0.5);
    let (ux, uz) = (bx * 0.76, bz * 0.68);
    storey(s, f, [ux, uz], y + 8.1, y + 14.1, 5, 5, Fill::Leaves([0; 3]), 0.5);
    Roof { w: [ux, uz], over: 3.6, yb: y + 14.1, rise: 7.6, lift: 1.55, ridge: ux * 0.86, gable: true, keep: 1.0, ..Roof::default() }.build(s, f, 0.5);
}
/// 돌난간 한 줄: 여덟모 돌란대를 연잎 모양 동자기둥이 받치고, 모서리의 돌기둥에는 돌짐승이 앉는다
fn rail(s: &mut Shape, at: &dyn Fn(f32, f32) -> V3, d: V2, a: f32, b: f32, y: f32) {
    let mut g = Pen { m: &mut s.mono, sky: 0.9, flood: 0.25 };
    let k = rock(CARVED);
    // 돌마다 빛깔이 조금 다르다
    let tint = |i: i32| rock(CARVED.map(|v| v * (0.86 + 0.26 * ((i * 7 % 11) as f32 / 10.0))));
    let runs = ((b - a) / 7.5).round().max(1.0) as i32;
    g.bar(at((a + b) * 0.5, y), d, (b - a) * 0.5, 0.19, 0.16, k, k, k);
    for q in 0..=runs {
        let t = lerp(a, b, q as f32 / runs as f32);
        let (k, end) = (tint(q * 5 + 3), q == 0 || q == runs);
        g.bar(at(t, y), d, 0.16, 0.16, if end { 1.16 } else { 1.02 }, k, k, k);
        g.bar(at(t, y + if end { 1.16 } else { 1.02 }), d, 0.20, 0.20, 0.09, k, k, k);
        if end {
            // 웅크린 돌짐승: 엉덩이, 몸, 머리
            g.tube(at(t, y + 1.25), at(t, y + 1.42), 0.17, 0.15, 10, k, None);
            g.tube(at(t, y + 1.42), at(t, y + 1.58), 0.15, 0.10, 10, k, Some(k));
            g.tube(at(t + 0.02, y + 1.52), at(t + 0.08, y + 1.74), 0.10, 0.075, 10, k, Some(k));
        } else {
            g.tube(at(t, y + 1.11), at(t, y + 1.25), 0.15, 0.05, 10, k, Some(k));
        }
        if q == runs {
            break;
        }
        let u = lerp(a, b, (q + 1) as f32 / runs as f32);
        g.tube(at(t, y + 0.86), at(u, y + 0.86), 0.115, 0.115, 8, tint(q * 3 + 1), None);
        let n = ((u - t) / 1.15).round().max(1.0) as i32;
        for i in 0..n {
            let m = lerp(t, u, (i as f32 + 0.5) / n as f32);
            let k = tint(q * 7 + i);
            for (y0, y1, r0, r1) in [(0.16, 0.30, 0.17, 0.155), (0.30, 0.42, 0.155, 0.085), (0.42, 0.56, 0.085, 0.195), (0.56, 0.68, 0.195, 0.205), (0.68, 0.76, 0.205, 0.13)] {
                g.tube(at(m, y + y0), at(m, y + y1), r0, r1, 10, k, None);
            }
        }
    }
}
/// 근정전 앞마당: 거친 박석을 깔고 가운데로 삼도를, 양옆으로 품계석을 세웠다. y는 땅 높이, at은 (가로, 앞으로)를 타일 좌표로
pub fn court(m: &mut MeshBuf, f: &Frame, z0: f32, long: f32, at: &dyn Fn(f32, f32) -> Option<V3>) {
    let mut g = Pen { m, sky: 1.0, flood: 0.0 };
    let c = Skin(52.0, OLD, Lay::Flat(0.0));
    let way = Skin(17.0, CARVED, Lay::Flat(0.0));
    let n = 22;
    for j in 0..(long / 3.0) as i32 {
        for i in 0..n {
            let (x, z) = (i as f32 * 3.0 - 33.0, z0 + j as f32 * 3.0);
            let q = |a: f32, b: f32, h: f32| at(a, b).map(|p| [p[0], p[1] + h, p[2]]);
            let mut lay = |x0: f32, x1: f32, h: f32, k: Skin| {
                if let (Some(a), Some(b), Some(c), Some(d)) = (q(x0, z + 3.0, h), q(x1, z + 3.0, h), q(x1, z, h), q(x0, z, h)) {
                    let col = g.col(&k);
                    g.m.quad([a, b, c, d], [[x0, -z - 3.0], [x1, -z - 3.0], [x1, -z], [x0, -z]], col);
                    g.done(&k);
                }
            };
            lay(x, x + 3.0, 0.045, c);
            if i == 10 {
                lay(-2.7, 2.7, 0.13, way);
            }
        }
    }
    let k = rock(CARVED.map(|v| v * 0.8));
    for q in [-1.0f32, 1.0] {
        for i in 0..12.min(((long - 10.0) / 3.6) as i32) {
            if let Some(p) = at(q * 6.6, z0 + 8.0 + i as f32 * 3.6) {
                g.bar(p, f.d, 0.30, 0.26, 0.22, k, k, k);
                g.bar([p[0], p[1] + 0.22, p[2]], f.d, 0.19, 0.12, 0.74, k, k, k);
            }
        }
    }
}
/// 광화문 앞 월대: 남쪽으로 뻗은 돌 마당. h는 땅에서 윗면까지
pub const TERRACE: [f32; 3] = [14.8, 48.6, 0.62];
pub fn terrace(s: &mut Shape, f: &Frame, z0: f32, sink: f32) {
    let [hx, l, h] = TERRACE;
    let (c, top) = (Skin(19.0, PALE, Lay::Flat(-1.0)), Skin(17.0, CARVED, Lay::Flat(0.0)));
    let mid = z0 + l * 0.5;
    let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: 0.15 };
    g.bar(f.p(0.0, mid, h - sink - 1.6), f.d, hx, l * 0.5, 1.6, c, c, top);
    // 가운데 어도는 한 뼘 높다
    g.bar(f.p(0.0, mid, h - sink - 0.1), f.d, 3.4, l * 0.5 - 0.6, 0.18, rock(CARVED), rock(CARVED), top);
    for k in [-1.0f32, 1.0] {
        let at = |t: f32, y: f32| f.p(k * (hx - 0.3), t, y);
        rail(s, &at, f.r, z0 + 0.4, z0 + l - 0.4, h - sink);
        let at = |t: f32, y: f32| f.p(k * t, z0 + l - 0.3, y);
        rail(s, &at, f.d, 4.2, hx - 0.3, h - sink);
    }
    // 남쪽 계단
    let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: 0.15 };
    for i in 0..3 {
        let k = rock(CARVED);
        g.bar(f.p(0.0, z0 + l + 0.2 + i as f32 * 0.4, h - sink - 1.6), f.d, 4.0, 0.22, 1.6 - 0.16 * (i + 1) as f32, k, k, k);
    }
}

/// 기념비전: 네 면이 트인 한 채. 사모지붕에 절병통을 얹고 안에 비석이 선다.
pub fn pavilion() -> Shape {
    let mut s = Shape::default();
    let f = Frame { d: [1.0, 0.0], r: [0.0, 1.0] };
    let mut g = Pen { m: &mut s.mono, sky: 0.7, flood: 0.45 };
    let x = [1.0, 0.0];
    let (stone, w, l) = (rock(CARVED), post(WOOD), post(LEAF));
    for i in 0..4 {
        for j in 0..4 {
            if (1..3).contains(&i) && (1..3).contains(&j) {
                continue;
            }
            let k = [-4.0, -1.333, 1.333, 4.0f32];
            g.tube([k[i], 0.0, k[j]], [k[i], 1.0, k[j]], 0.38, 0.34, 14, stone, Some(stone));
        }
    }
    // 기둥 사이 낙양각과 난간
    for k in [-1.0f32, 1.0] {
        for i in 0..22 {
            let t = -3.75 + i as f32 * 0.357;
            if k > 0.0 && t.abs() < 1.3 {
                continue;
            }
            g.bar([t, 0.5, k * 4.0], x, 0.030, 0.030, 0.95, w, w, w);
            g.bar([k * 4.0, 0.5, t], x, 0.030, 0.030, 0.95, w, w, w);
        }
        let a = wood(WOOD);
        for y in [0.45f32, 0.95, 1.42] {
            g.bar([k * 4.0, y, 0.0], x, 0.05, 4.0, 0.09, a, a, a);
            if k < 0.0 {
                g.bar([0.0, y, -4.0], x, 4.0, 0.05, 0.09, a, a, a);
            } else {
                for q in [-2.75f32, 2.75] {
                    g.bar([q, y, 4.0], x, 1.25, 0.05, 0.09, a, a, a);
                }
            }
        }
        for t in [-4.0f32, -1.333, 1.333, 4.0] {
            for e in [-1.0f32, 1.0] {
                if (t + e * 0.4).abs() > 4.0 {
                    continue;
                }
                let c = Skin(36.0, ONE, Lay::Cell(1.0, 6.0));
                g.bar([t + e * 0.32, 2.05, k * 4.0], x, 0.09, 0.05, 1.2, c, l, l);
                g.bar([k * 4.0, 2.05, t + e * 0.32], x, 0.05, 0.09, 1.2, l, c, l);
            }
        }
    }
    // 비석: 받침과 몸돌, 머릿돌
    let body = rock([0.17, 0.17, 0.165]);
    g.bar([0.0, 0.0, 0.0], x, 0.95, 1.3, 0.55, stone, stone, stone);
    g.bar([0.0, 0.55, 0.0], x, 0.55, 0.22, 2.0, body, body, body);
    g.bar([0.0, 2.55, 0.0], x, 0.68, 0.30, 0.5, stone, stone, stone);
    let under = Skin(45.0, DARK, Lay::Flat(0.0));
    g.sky = 0.3;
    g.bar([0.0, 4.75, 0.0], x, 3.9, 3.9, 0.1, under, under, under);
    // 창방 위의 공포와 사모지붕
    storey(&mut s, &f, [4.0, 4.0], 1.0, 5.75, 3, 3, Fill::Open, 0.45);
    let r = Roof { w: [4.0, 4.0], over: 3.15, yb: 5.75, rise: 4.0, lift: 1.35, ridge: 0.01, gable: false, keep: 1.0, ..Roof::default() };
    r.build(&mut s, &f, 0.45);
    let from = s.mono.pos.len();
    lathe(&mut s.mono, [0.0, r.top() - 0.1, 0.0], &[(0.42, 0.0), (0.42, 0.3), (0.22, 0.4), (0.38, 0.7), (0.20, 1.0), (0.26, 1.2), (0.10, 1.4), (0.14, 1.6), (0.01, 2.0)], 16, [TILE_D[0], TILE_D[1], TILE_D[2], 0.2]);
    for i in from..s.mono.pos.len() {
        let p = s.mono.pos[i];
        s.mono.uv[i] = [p[0] + p[2], p[1]];
    }
    s.mono.uv1.resize(s.mono.pos.len(), [44.0, 1.0]);
    s
}

/// 홍예문이 뚫린 돌 축대.
fn stone(s: &mut Shape, f: &Frame, hx: f32, hz: f32, h: f32, arches: &[(f32, f32, f32)], tone: C3, kind: f32) {
    let c = [tone[0], tone[1], tone[2], 0.5];
    let done = |m: &mut MeshBuf, sky: f32| m.uv1.resize(m.pos.len(), [kind, sky]);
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
        surf(&mut s.mono, 40, 1, |u, k| f.p(arc(u)[0], lerp(-hz, hz, k), arc(u)[1]), |u, k| [k * hz * 2.0, u * 12.0], |u, _| { let p = arc(u); f.dir(x - p[0], 0.0, t - w - p[1] + 0.01) }, c);
        done(&mut s.mono, 0.45);
        // 홍예석: 무지개 모양으로 짠 테두리 돌
        for k in [-1.0f32, 1.0] {
            let n = 13;
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32 * PI + 0.012, (i + 1) as f32 / n as f32 * PI - 0.012);
                let q = |a: f32, r: f32| f.p(x + (w + r) * a.cos(), k * (hz + 0.035), t - w + (w + r) * a.sin());
                face(&mut s.mono, [q(a, 0.0), q(b, 0.0), q(b, 0.62), q(a, 0.62)], f.dir(0.0, k, 0.0), [[0.0, 1.0], [0.55, 1.0], [0.55, 1.62], [0.0, 1.62]].map(|q| [q[0] + i as f32 * 1.7, q[1] + 1.0]), { let v = 0.86 + 0.09 * (i * 5 % 4) as f32; [tone[0] * v, tone[1] * v, tone[2] * v * 0.97, 0.5] });
                s.mono.uv1.resize(s.mono.pos.len(), [51.0, 0.9]);
            }
        }
    }
    for t in triangulate(&[ring]) {
        for k in [-1.0, 1.0] {
            let p = t.map(|q| f.p(q[0], k * hz, q[1]));
            let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
            let o = f.dir(0.0, k, 0.0);
            let ix = if d3(n, o) > 0.0 { [0, 1, 2] } else { [0, 2, 1] };
            let b = s.mono.pos.len() as u32;
            for i in ix {
                s.mono.v(p[i], o, t[i], c);
            }
            s.mono.idx.extend([b, b + 1, b + 2]);
        }
    }
    done(&mut s.mono, 1.0);
    for k in [-1.0, 1.0] {
        face(&mut s.mono, [f.p(k * hx, -hz, -1.5), f.p(k * hx, hz, -1.5), f.p(k * hx, hz, h), f.p(k * hx, -hz, h)], f.dir(k, 0.0, 0.0), [[-hz, -1.5], [hz, -1.5], [hz, h], [-hz, h]], c);
    }
    face(&mut s.mono, [f.p(-hx, -hz, h), f.p(hx, -hz, h), f.p(hx, hz, h), f.p(-hx, hz, h)], [0.0, 1.0, 0.0], [[-hx, -hz], [hx, -hz], [hx, hz], [-hx, hz]], c);
    done(&mut s.mono, 1.0);
}

// ------------------------------------------------------------------ 여러 전각

/// 전각 한 채의 짜임 (assets/world/halls.json, tools/32_halls.py). 치수는 m
#[derive(serde::Deserialize, Clone, Debug)]
pub struct Jeon {
    /// 가로축. right(d)가 앞
    pub d: V2,
    /// 기둥 줄의 반너비와 반깊이
    pub w: V2,
    /// 정면과 측면의 칸 수
    pub n: [i32; 2],
    pub floors: i32,
    /// woo 우진각, pal 팔작, mat 맞배, sam 사모
    pub roof: String,
    /// lattice 창호, door 드나드는 문, shrine 앞이 트인 신전, tower 누각, gate 돌문 위의 문루
    pub fill: String,
    pub tiers: i32,
    /// 바닥에서 공포 꼭대기까지
    pub h: f32,
    pub over: f32,
    pub rise: f32,
    /// 층마다 처마를 두지 않고 기둥이 이어진 두 층
    pub same: bool,
    pub tile: u8,
    /// 0 단청, 1 붉은 칠만 한 종묘, 2 칠하지 않은 나무
    pub plain: u8,
    pub flat: bool,
    /// 월대: 반너비, 뒤 끝, 앞 끝, 높이
    pub deck: Vec<[f32; 4]>,
    /// 품계석이 선 앞마당: 시작과 길이
    pub court: V2,
    /// 돌문: 반너비, 반깊이, 높이
    pub stone: [f32; 3],
    pub solid: bool,
    /// 양옆의 낮은 채: 칸 수
    pub wings: i32,
    pub sign: String,
    /// 대한제국 때 창호를 누렇게 칠한 정전 (인정전, 중화전)
    #[serde(default)]
    pub gold: bool,
    /// 누각 위층에 큰 종을 건다 (보신각)
    #[serde(default)]
    pub bell: bool,
}
/// 돌계단 한 단의 높이와 너비
const RISER: f32 = 0.19;
const TREAD: f32 = 0.33;
impl Jeon {
    pub fn frame(&self) -> Frame {
        Frame { d: self.d, r: right(self.d) }
    }
    /// 월대를 다 오른 높이
    fn top(&self) -> f32 {
        self.deck.iter().map(|d| d[3]).sum()
    }
    /// 마루 높이
    fn floor(&self) -> f32 {
        if self.stone[2] > 0.0 { self.stone[2] } else { self.top() + if self.fill == "door" { 0.28 } else { 0.45 } }
    }
    fn plinth(&self) -> V2 {
        let k = (self.over - 0.7).clamp(0.7, 1.5);
        [self.w[0] + k, self.w[1] + k]
    }
    fn upper(&self) -> V2 {
        if self.same { self.w } else if self.roof == "woo" { [self.w[0] - 1.35, self.w[1] - 1.0] } else { [self.w[0] * 0.80, self.w[1] * 0.72] }
    }
    fn rise(&self) -> f32 {
        if self.rise > 0.0 { self.rise } else { ((self.w[1] + self.over) * 0.70).clamp(2.6, 7.6) }
    }
    /// 누각의 마루 높이
    fn loft(&self) -> f32 {
        if self.fill == "tower" { 5.0 } else { 0.0 }
    }
    /// 맨 위 지붕을 받치는 높이와 그 층의 기둥 줄
    fn head(&self) -> (f32, V2) {
        let y = self.floor() + self.loft() + self.h;
        if self.floors < 2 { (y, self.w) } else if self.same { (y + self.h * 0.86, self.w) } else { (y + self.gap() + self.h * 0.66, self.upper()) }
    }
    /// 아래층 지붕 위로 위층 벽이 드러나기까지
    fn gap(&self) -> f32 {
        (self.w[1] - self.upper()[1]) * 0.55 + 0.4
    }
    /// 현판: 앞으로 나온 거리와 가운데 높이, 글자 크기
    pub fn board(&self) -> (f32, f32, f32) {
        let (y, w) = self.head();
        let e = if self.w[1] > 5.5 || self.floors > 1 { 0.62 } else { 0.48 };
        let low = if self.tiers > 2 { 1.05 + 0.25 * (self.tiers - 3) as f32 } else { 0.62 };
        (w[1] + if self.tiers > 2 { 0.95 } else { 0.42 }, y - low - e * 0.8, e)
    }
    /// 전각이 차지하는 자리(반너비, 뒤, 앞): 처마와 월대를 아우른다
    pub fn seat(&self) -> [f32; 3] {
        let (a, b) = (self.w[0] + self.over, self.w[1] + self.over);
        self.deck.iter().fold([a.max(self.stone[0]), -b, b], |s, d| [s[0].max(d[0]), s[1].min(d[1]), s[2].max(d[2])])
    }
    fn paint(&self) -> (C3, C3, C3) {
        match self.plain {
            1 => ([0.185, 0.040, 0.022], [0.185, 0.040, 0.022], [0.030, 0.085, 0.060]),
            2 => ([0.150, 0.086, 0.046], [0.135, 0.076, 0.040], [0.135, 0.076, 0.040]),
            _ => (WOOD, WOOD, LEAF),
        }
    }
}

/// 월대의 계단: (가운데, 반너비, 앞 끝, 단 수)
fn flights(j: &Jeon) -> Vec<(f32, f32, f32, i32, f32)> {
    let mut v = vec![];
    let mut y = 0.0;
    for d in &j.deck {
        let n = (d[3] / RISER).round().max(1.0) as i32;
        v.push((0.0, 2.6f32.min(d[0] * 0.24), d[2], n, y));
        if d[0] > 16.0 && j.fill != "shrine" {
            v.extend([-0.62f32, 0.62].map(|k| (k * d[0], 1.3, d[2], n, y)));
        }
        if j.fill == "shrine" {
            v.extend([-0.55f32, 0.55].map(|k| (k * d[0], 1.6, d[2], n, y)));
        }
        y += d[3];
    }
    v
}

/// 익공을 얹은 간단한 한 층: 기둥, 창방, 익공, 도리
#[allow(clippy::too_many_arguments)]
fn low(s: &mut Shape, f: &Frame, x: [f32; 2], hz: f32, y0: f32, yb: f32, nx: i32, nz: i32, j: &Jeon, fill: &str, flood: f32) {
    let (post_c, wall_c, trim) = j.paint();
    let mut g = Pen { m: &mut s.mono, sky: 0.6, flood };
    let (r, yp) = (0.19f32.max((yb - y0) * 0.042), yb - 0.62);
    let yc = yp - 0.34;
    let col = |i: i32| lerp(x[0], x[1], i as f32 / nx as f32);
    let row = |k: i32| lerp(-hz, hz, k as f32 / nz as f32);
    let open = fill == "tower" || fill == "door";
    for i in 0..=nx {
        for k in 0..=nz {
            if i > 0 && i < nx && k > 0 && k < nz && !open {
                continue;
            }
            let at = |y: f32| f.p(col(i), row(k), y);
            g.tube(at(y0), at(yc), r, r * 0.95, 14, post(post_c), None);
            g.tube(at(yc), at(yp), r * 0.95, r * 0.95, 14, post(trim), None);
            // 주춧돌
            g.bar(at(y0 - 0.02), f.d, r + 0.16, r + 0.16, 0.10, rock(CARVED), rock(CARVED), rock(CARVED));
        }
    }
    let (cx, hx) = ((x[0] + x[1]) * 0.5, (x[1] - x[0]) * 0.5);
    for k in [-1.0f32, 1.0] {
        for end in [false, true] {
            let at = |a: f32, d: f32, y: f32| if end { f.p(cx + k * (hx + d), a, y) } else { f.p(cx + a, k * (hz + d), y) };
            let (dir, h, n) = if end { (f.r, hz, nz) } else { (f.d, hx, nx) };
            let e = |i: i32| lerp(-h, h, i as f32 / n as f32);
            for i in 0..n {
                // 창방과 그 위의 도리. 단청을 하지 않은 집은 나무 그대로다
                if j.plain == 0 {
                    g.beam(&|a| at(a, 0.0, yc), dir, e(i), e(i + 1), 0.11, 0.34);
                    g.beam(&|a| at(a, 0.34, yb - 0.30), dir, e(i) - 0.05, e(i + 1) + 0.05, 0.11, 0.24);
                } else {
                    let c = wood(trim);
                    g.bar(at((e(i) + e(i + 1)) * 0.5, 0.0, yc), dir, (e(i + 1) - e(i)) * 0.5, 0.11, 0.34, c, c, c);
                    g.bar(at((e(i) + e(i + 1)) * 0.5, 0.34, yb - 0.30), dir, (e(i + 1) - e(i)) * 0.5 + 0.05, 0.11, 0.24, c, c, c);
                }
                // 창방 위의 화반: 칸 가운데를 받친다
                let m = (e(i) + e(i + 1)) * 0.5;
                let q = if j.plain == 0 { cell(5) } else { wood(trim) };
                g.bar(at(m, 0.0, yp), dir, 0.30, 0.07, 0.34, q, q, q);
            }
            // 익공: 기둥마다 앞으로 뻗은 초가지 무늬 부재
            for i in 0..=n {
                let (a, b) = if j.plain == 0 { (row_(1, 0.05, 0.45), cell(3)) } else { (wood(trim), wood(trim)) };
                g.bar(at(e(i), 0.26, yp - 0.04), dir, 0.065, 0.34, 0.20, b, a, b);
                g.bar(at(e(i), 0.18, yp + 0.18), dir, 0.065, 0.26, 0.18, b, a, b);
            }
            let c = if j.plain == 0 { wood(RED) } else { Skin(43.0, [0.50, 0.485, 0.45], Lay::Flat(0.0)) };
            g.bar(at(0.0, -0.02, yp), dir, h, 0.045, yb - yp, c, c, c);
        }
    }
    // 벽과 문
    g.sky = 0.5;
    match fill {
        "lattice" => {
            let k = Skin(48.0, if j.plain == 2 { [0.135, 0.085, 0.050] } else if j.gold { GILT } else { LATTICE }, Lay::Flat(0.0));
            g.bar(f.p(cx, 0.0, y0), f.d, hx - 0.08, hz - 0.08, yc - y0, k, k, k);
            // 머름: 창호 밑의 낮은 나무 벽, 옆면은 회벽
            for q in [-1.0f32, 1.0] {
                g.bar(f.p(cx, q * (hz - 0.07), y0), f.d, hx, 0.06, 0.46, wood(wall_c), wood(wall_c), wood(wall_c));
                let lime = Skin(43.0, [0.52, 0.505, 0.47], Lay::Flat(0.0));
                g.bar(f.p(cx + q * (hx - 0.06), 0.0, y0), f.r, hz - 0.1, 0.06, yc - y0, lime, lime, lime);
                for k in 1..3 {
                    g.bar(f.p(cx + q * (hx - 0.02), 0.0, y0 + (yc - y0) * k as f32 / 3.0), f.r, hz, 0.06, 0.13, wood(wall_c), wood(wall_c), wood(wall_c));
                }
            }
        }
        "shrine" => {
            // 앞 한 칸은 트인 툇간, 그 뒤로 붉은 널문이 끝없이 이어지고 옆과 뒤는 전돌 벽이다
            let z = row(nz - 1);
            let brick = Skin(42.0, [0.205, 0.165, 0.140], Lay::Flat(0.0));
            g.bar(f.p(cx, (z - hz) * 0.5 - 0.02, y0), f.d, hx - 0.05, (z + hz) * 0.5, yp - y0, brick, brick, brick);
            for q in [-1.0f32, 1.0] {
                g.bar(f.p(cx + q * (hx - 0.03), -0.1, y0), f.r, hz - 0.25, 0.16, yp - y0, brick, brick, brick);
            }
            for i in 0..nx {
                let (a, b) = (col(i), col(i + 1));
                let (m, h) = ((a + b) * 0.5, (b - a) * 0.5);
                let door = Skin(41.0, [0.205, 0.040, 0.022], Lay::Flat(0.0));
                for q in [-1.0f32, 1.0] {
                    g.bar(f.p(m + q * h * 0.46, z + 0.05, y0 + 0.30), f.d, h * 0.43, 0.05, yc - y0 - 1.0, door, door, door);
                }
                let c = wood(post_c);
                g.bar(f.p(m, z + 0.06, y0), f.d, h, 0.10, 0.30, c, c, c);
                g.bar(f.p(m, z + 0.06, yc - 0.70), f.d, h, 0.10, 0.16, c, c, c);
                g.bar(f.p(m, z + 0.05, yc - 0.54), f.d, h, 0.05, yp - yc + 0.54, c, c, c);
                g.bar(f.p(a, z + 0.07, y0), f.d, 0.11, 0.12, yp - y0, c, c, c);
            }
        }
        _ => {}
    }
}
fn row_(i: i32, a: f32, b: f32) -> Skin {
    row(i, a, b)
}
/// 드나드는 문의 문짝: 기둥 한가운데 줄에 붉은 널문을 달고 위에 홍살을 꽂는다. 가운데 칸은 활짝 연다
fn doors(s: &mut Shape, f: &Frame, w: V2, y0: f32, yt: f32, n: i32, j: &Jeon) {
    let (c, _, _) = j.paint();
    let mut g = Pen { m: &mut s.mono, sky: 0.5, flood: 0.4 };
    let door = Skin(41.0, if j.plain == 2 { [0.16, 0.09, 0.05] } else { [0.25, 0.046, 0.026] }, Lay::Flat(0.0));
    let (iron, k) = (Skin(0.0, IRON, Lay::Flat(0.0)), wood(c));
    let top = yt - 0.95;
    for i in 0..=n {
        let a = lerp(-w[0], w[0], i as f32 / n as f32);
        g.bar(f.p(a, 0.0, y0), f.d, 0.17, 0.17, yt - y0, post(c), post(c), post(c));
    }
    for i in 0..n {
        let (a, b) = (lerp(-w[0], w[0], i as f32 / n as f32), lerp(-w[0], w[0], (i + 1) as f32 / n as f32));
        let (m, h) = ((a + b) * 0.5, (b - a) * 0.5 - 0.17);
        g.bar(f.p(m, 0.0, y0), f.d, h, 0.09, 0.16, k, k, k);
        g.bar(f.p(m, 0.0, top), f.d, h, 0.09, 0.20, k, k, k);
        // 홍살
        let q = (h * 2.0 / 0.16) as i32;
        for t in 1..q {
            g.bar(f.p(m - h + 2.0 * h * t as f32 / q as f32, 0.0, top + 0.2), f.d, 0.022, 0.022, yt - top - 0.2, k, k, k);
        }
        let open = i == n / 2 || (n > 3 && (i - n / 2).abs() < 2);
        for e in [-1.0f32, 1.0] {
            let (p, d) = if open { (f.p(m + e * (h - 0.06), -h * 0.5, y0 + 0.16), f.r) } else { (f.p(m + e * h * 0.5, -0.03, y0 + 0.16), f.d) };
            g.bar(p, d, h * 0.49, 0.045, top - y0 - 0.18, door, door, door);
            for t in 0..4 {
                let y = y0 + 0.42 + t as f32 * (top - y0 - 0.95) / 3.0;
                let q = if open { f.p(m + e * (h - 0.115), -h * 0.5, y) } else { f.p(m + e * h * 0.5, 0.022, y) };
                g.bar(q, d, h * 0.47, 0.012, 0.075, iron, iron, iron);
            }
        }
    }
    // 옆면은 널벽으로 막는다
    for q in [-1.0f32, 1.0] {
        let b = Skin(45.0, if j.plain == 2 { [0.13, 0.075, 0.04] } else { DARK }, Lay::Flat(0.0));
        g.bar(f.p(q * (w[0] - 0.02), 0.0, y0), f.r, w[1] - 0.1, 0.06, yt - y0, b, b, b);
    }
}

/// 전각 한 채. near=false면 멀리서 볼 얼개만 짓는다
pub fn jeon(j: &Jeon, near: bool) -> Shape {
    let mut s = Shape::default();
    let f = j.frame();
    let flood = if j.sign.is_empty() && j.plain == 0 { 0.25 } else { 0.45 };
    // 월대
    let mut y = 0.0;
    for [w, z0, z1, h] in j.deck.iter().copied() {
        let (mid, l) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
        let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: 0.2 };
        let c = Skin(19.0, if j.fill == "shrine" { OLD } else { PALE.map(|v| v * 0.92) }, Lay::Flat(-2.4));
        let top = if j.fill == "shrine" { Skin(52.0, OLD.map(|v| v * 0.92), Lay::Flat(0.0)) } else { Skin(17.0, CARVED.map(|v| v * 0.94), Lay::Flat(0.0)) };
        g.bar(f.p(0.0, mid, y - 2.4), f.d, w, l, h + 2.4 - 0.14, c, c, top);
        let k = rock(CARVED);
        g.bar(f.p(0.0, mid, y + h - 0.14), f.d, w - 0.55, l - 0.55, 0.138, k, k, top);
        for (at, d, e) in [(f.p(0.0, z1 - 0.24, y + h - 0.14), f.d, w + 0.08), (f.p(0.0, z0 + 0.24, y + h - 0.14), f.d, w + 0.08), (f.p(w - 0.24, mid, y + h - 0.14), f.r, l), (f.p(0.24 - w, mid, y + h - 0.14), f.r, l)] {
            g.bar(at, d, e, 0.33, 0.14, k, k, k);
        }
        // 가운데의 신로와 어로
        if j.fill == "shrine" && w > 40.0 {
            g.bar(f.p(0.0, (z1 + j.w[1]) * 0.5, y + h - 0.02), f.d, 1.5, (z1 - j.w[1]) * 0.5 - 0.6, 0.09, k, k, Skin(42.0, [0.20, 0.19, 0.18], Lay::Flat(0.0)));
        }
        y += h;
    }
    for (x, half, z, n, y) in flights(j) {
        let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: 0.2 };
        let k = rock(CARVED);
        for i in 0..n {
            g.bar(f.p(x, z + (i as f32 + 0.5) * TREAD, y - 0.8), f.d, half, TREAD * 0.5 + 0.01, 0.8 + RISER * (n - i) as f32 - RISER, k, k, k);
        }
        let run = n as f32 * TREAD;
        for q in [-1.0f32, 1.0] {
            // 소맷돌
            for i in 0..3 {
                g.bar(f.p(x + q * (half + 0.18), z + run * (i as f32 + 0.5) / 3.0, y - 0.6), f.r, run / 6.0 + 0.02, 0.17, 0.6 + RISER * n as f32 * (1.0 - (i as f32 + 0.35) / 3.0) + 0.10, k, k, k);
            }
        }
    }
    let y0 = j.floor();
    let mut fine = j.fill.as_str();
    if j.stone[2] > 0.0 {
        let [hx, hz, h] = j.stone;
        let holes: Vec<(f32, f32, f32)> = if j.solid { vec![] } else { vec![(0.0, 1.95, 4.6)] };
        stone(&mut s, &f, hx, hz, h, &holes, PALE.map(|v| v * 0.90), 19.0);
        let mut g = Pen { m: &mut s.mono, sky: 0.95, flood: 0.4 };
        let (brick, tile) = (Skin(42.0, [0.085, 0.082, 0.080], Lay::Flat(0.0)), Skin(44.0, TILE_D, Lay::Flat(0.0)));
        for k in [-1.0f32, 1.0] {
            for (at, d, half) in [(f.p(0.0, k * (hz - 0.28), h), f.d, hx), (f.p(k * (hx - 0.28), 0.0, h), f.r, hz - 0.56)] {
                g.bar(at, d, half, 0.26, 0.90, brick, brick, brick);
                g.bar([at[0], at[1] + 0.90, at[2]], d, half + 0.05, 0.34, 0.13, tile, tile, tile);
            }
            for (x, w, t) in &holes {
                let door = Skin(41.0, [0.25, 0.046, 0.026], Lay::Flat(0.0));
                g.bar(f.p(x + k * (w - 0.10), -hz * 0.25, 0.05), f.r, w * 0.92, 0.07, t - w * 0.75, door, door, door);
            }
        }
        fine = "lattice";
    } else {
        // 기단
        let [a, b] = j.plinth();
        let mut g = Pen { m: &mut s.mono, sky: 0.8, flood: 0.3 };
        let (c, k) = (Skin(19.0, PALE.map(|v| v * 0.92), Lay::Flat(0.0)), rock(CARVED));
        let t = j.top();
        g.bar(f.p(0.0, 0.0, t - 1.2), f.d, a, b, 1.2 + y0 - t, c, c, Skin(17.0, CARVED.map(|v| v * 0.9), Lay::Flat(0.0)));
        for i in 0..2 {
            g.bar(f.p(0.0, b + 0.16 + i as f32 * 0.32, t - 0.8), f.d, 1.9, 0.17, 0.8 + (y0 - t) * (2 - i) as f32 / 3.0, k, k, k);
        }
    }
    let (yt, wt) = j.head();
    let yb = y0 + j.loft() + j.h;
    let red = |g: &mut Pen, x: [f32; 2], w: f32, a: f32, b: f32| {
        let (c, t) = (Skin(40.0, j.paint().1, Lay::Flat(0.0)), Skin(40.0, j.paint().2, Lay::Flat(0.0)));
        let m = (x[0] + x[1]) * 0.5;
        g.bar(f.p(m, 0.0, a), f.d, (x[1] - x[0]) * 0.5, w, (b - a) * 0.62, c, c, c);
        g.bar(f.p(m, 0.0, a + (b - a) * 0.62), f.d, (x[1] - x[0]) * 0.5, w, (b - a) * 0.38, t, t, t);
    };
    // 처마를 받치는 몸체
    let body = |s: &mut Shape, w: V2, x: [f32; 2], a: f32, b: f32, fill: &str| {
        if !near {
            let mut g = Pen { m: &mut s.mono, sky: 0.5, flood };
            return red(&mut g, x, w[1], a, b);
        }
        let nx = (j.n[0] as f32 * (x[1] - x[0]) / (2.0 * j.w[0])).round().max(1.0) as i32;
        if j.tiers > 2 {
            let k = match fill { "door" => Fill::Open, "board" => Fill::Board, _ => Fill::Lattice };
            tall(s, &f, w, a, b, nx, j.n[1], k, flood, j.tiers, if j.gold { GILT } else { LATTICE });
        } else {
            low(s, &f, x, w[1], a, b, nx, j.n[1], j, fill, flood);
        }
        if fill == "door" {
            let e = b - if j.tiers > 2 { 1.95 - 0.36 * (4 - j.tiers) as f32 + 0.74 } else { 0.96 };
            doors(s, &f, w, a, e, nx, j);
        }
    };
    let all = [-j.w[0], j.w[0]];
    let roof = |w: V2, yb: f32, keep: f32, rise: f32| Roof {
        w,
        over: j.over,
        yb,
        rise,
        lift: (j.over * 0.40).min(1.35) * if j.roof == "mat" { 0.35 } else { 1.0 },
        ridge: match j.roof.as_str() { "sam" => 0.0, "woo" => (w[0] - w[1] * 0.35).max(1.0), _ => w[0] * if j.floors > 1 { 0.88 } else { 0.94 } },
        gable: (j.roof == "pal" && keep > 0.99) || j.roof == "mat",
        keep,
        mat: j.roof == "mat",
        blue: j.tile == 1,
        flat: j.flat,
    };
    if fine == "tower" {
        // 경회루: 아래층은 모난 바깥 기둥과 둥근 안 기둥, 위층은 트인 마루
        let mut g = Pen { m: &mut s.mono, sky: 0.7, flood: 0.5 };
        let (k, up) = (rock(PALE), y0 + j.loft());
        for i in 0..=j.n[0] {
            for t in 0..=j.n[1] {
                let (a, b) = (lerp(-j.w[0], j.w[0], i as f32 / j.n[0] as f32), lerp(-j.w[1], j.w[1], t as f32 / j.n[1] as f32));
                if i == 0 || t == 0 || i == j.n[0] || t == j.n[1] {
                    g.stick(f.p(a, b, y0), f.p(a, b, up - 0.5), 0.44, 0.36, k, k, k);
                } else {
                    g.tube(f.p(a, b, y0), f.p(a, b, up - 0.5), 0.42, 0.36, 14, k, None);
                }
            }
        }
        let (c, t) = (wood(RED), Skin(45.0, LEAF, Lay::Flat(0.0)));
        g.bar(f.p(0.0, 0.0, up - 0.5), f.d, j.w[0] + 0.5, j.w[1] + 0.5, 0.42, c, c, t);
        g.bar(f.p(0.0, 0.0, up - 0.08), f.d, j.w[0] + 0.95, j.w[1] + 0.95, 0.10, c, c, Skin(45.0, [0.22, 0.13, 0.07], Lay::Flat(0.0)));
        // 계자난간
        for q in [-1.0f32, 1.0] {
            for (d, h, o, end) in [(f.d, j.w[0] + 0.85, j.w[1] + 0.85, false), (f.r, j.w[1] + 0.85, j.w[0] + 0.85, true)] {
                let at = |a: f32, y: f32| if end { f.p(q * o, a, y) } else { f.p(a, q * o, y) };
                g.bar(at(0.0, up + 0.02), d, h, 0.04, 0.34, wood(LEAF), wood(LEAF), wood(LEAF));
                g.bar(at(0.0, up + 0.82), d, h + 0.1, 0.05, 0.09, wood(RED), wood(RED), wood(RED));
                let n = (h * 2.0 / 0.9) as i32;
                for i in 0..=if near { n } else { 0 } {
                    g.bar(at(lerp(-h, h, i as f32 / n as f32), up), d, 0.045, 0.05, 0.86, wood(LEAF), wood(LEAF), wood(LEAF));
                }
            }
        }
        if j.bell {
            // 배가 살짝 부른 청동 종: 위아래에 띠를 두르고 들보에 매단다
            let c = Skin(40.0, [0.052, 0.056, 0.042], Lay::Flat(0.0));
            let line = [(0.40, 1.08), (0.46, 1.13), (0.72, 1.13), (0.78, 1.09), (1.60, 1.12), (2.30, 1.00), (2.36, 1.03), (2.56, 1.01), (2.62, 0.93), (2.90, 0.70), (3.02, 0.30), (3.42, 0.12)];
            for (a, b) in line.iter().zip(&line[1..]) {
                g.tube(f.p(0.0, 0.0, up + a.0), f.p(0.0, 0.0, up + b.0), a.1, b.1, if near { 28 } else { 10 }, c, None);
            }
            let k = wood(WOOD);
            g.bar(f.p(0.0, 0.0, up + 3.36), f.d, j.w[0] * 0.55, 0.16, 0.34, k, k, k);
        }
        if near {
            body(&mut s, j.w, all, up, yb, "tower");
        } else {
            let mut g = Pen { m: &mut s.mono, sky: 0.5, flood };
            let c = wood(WOOD);
            for i in 0..=j.n[0] {
                for q in [-1.0f32, 1.0] {
                    g.bar(f.p(lerp(-j.w[0], j.w[0], i as f32 / j.n[0] as f32), q * j.w[1], up), f.d, 0.2, 0.2, j.h, c, c, c);
                }
            }
            red(&mut g, all, j.w[1], yb - 1.0, yb);
        }
    } else if j.wings > 0 {
        // 가운데 높은 채와 양옆의 낮은 채
        let x = j.w[0] * (1.0 - 2.0 * j.wings as f32 / j.n[0] as f32);
        body(&mut s, j.w, [-x, x], y0, yb, fine);
        roof([x, j.w[1]], yb, 1.0, j.rise()).build2(&mut s, &f, flood, near);
        for q in [-1.0f32, 1.0] {
            let (a, b) = if q < 0.0 { (-j.w[0], -x) } else { (x, j.w[0]) };
            let w = [j.w[0], j.w[1] * 0.86];
            body(&mut s, w, [a, b], y0, yb - 1.05, fine);
            let g = Frame { d: f.d, r: f.r };
            let mut t = Shape::default();
            let mut r = roof([(b - a) * 0.5 - 0.6, w[1]], yb - 1.05, 1.0, j.rise() * 0.86);
            r.over = j.over * 0.9;
            r.build2(&mut t, &g, flood, near);
            let o = f.p((a + b) * 0.5 + q * 0.7, 0.0, 0.0);
            s.solid.append(&t.solid.moved(o));
            s.mono.append(&t.mono.moved(o));
        }
        return s;
    } else {
        body(&mut s, j.w, all, y0, if j.same { yt } else { yb }, if j.stone[2] > 0.0 { "board" } else { fine });
    }
    if j.floors > 1 && !j.same {
        roof(j.w, yb, ((j.w[1] - wt[1] + j.over + 0.4) / (j.w[1] + j.over)).min(0.62), j.rise() * 1.02).build2(&mut s, &f, flood, near);
        body(&mut s, wt, [-wt[0], wt[0]], yb + j.gap() * 0.4, yt, if j.plain == 0 && j.fill == "door" { "board" } else { "lattice" });
    }
    if j.same && near {
        // 두 층이 이어진 다락: 층 사이의 마루 끝과 난간
        let mut g = Pen { m: &mut s.mono, sky: 0.7, flood };
        let c = wood(j.paint().1);
        g.bar(f.p(0.0, 0.0, yb - 0.1), f.d, j.w[0] + 0.55, j.w[1] + 0.55, 0.16, c, c, c);
        for q in [-1.0f32, 1.0] {
            g.bar(f.p(0.0, q * (j.w[1] + 0.5), yb + 0.72), f.d, j.w[0] + 0.5, 0.04, 0.07, c, c, c);
            g.bar(f.p(q * (j.w[0] + 0.5), 0.0, yb + 0.72), f.r, j.w[1] + 0.5, 0.04, 0.07, c, c, c);
        }
    }
    roof(wt, yt, 1.0, j.rise()).build2(&mut s, &f, flood, near);
    s
}
impl Roof {
    fn build2(&self, s: &mut Shape, f: &Frame, flood: f32, near: bool) {
        if near { self.build(s, f, flood) } else { self.rough(s, f, flood) }
    }
    /// 멀리서 볼 지붕: 휜 면과 흰 마루만
    fn rough(&self, s: &mut Shape, f: &Frame, flood: f32) {
        let hz = self.half()[1];
        let seed = if self.blue { 251 } else { 110 };
        let put = |p: V3| f.p(p[0], p[2], p[1]);
        let (t0, tg) = (1.0 - self.keep, self.tg());
        let tile = code(K_HAN, 3, seed, 120.0, 1.0);
        for k in [-1.0f32, 1.0] {
            for end in [false, true].into_iter().filter(|e| !(*e && self.mat)) {
                let a = if end && self.gable { t0.max(TG) } else { t0 };
                let t = |v: f32| lerp(a, 1.0, v);
                let out = if end { f.dir(k * 0.5, 0.0, 1.0) } else { f.dir(0.0, k * 0.5, 1.0) };
                let w = |t: f32| if end { t * hz } else { self.long(t) };
                surf(&mut s.solid, 10, 4, |u, v| put(self.at(end, k, t(v), u * 2.0 - 1.0)), |u, v| [(u * 2.0 - 1.0) * w(t(v)), t(v) * hz * 1.13], |_, _| out, tile);
                let mut g = Pen { m: &mut s.mono, sky: 0.6, flood };
                let ti = (self.w[1] / hz).max(a);
                let e = |u: f32, t: f32, d: f32| { let p = self.at(end, k, t, u * 2.0 - 1.0); put([p[0], p[1] - d, p[2]]) };
                let side = if end { f.dir(k, 0.0, 0.0) } else { f.dir(0.0, k, 0.0) };
                g.sheet(10, 1, |u, v| e(u, 1.0, 0.36 * v), |u, v| [u, v], side, wood(RED));
                g.sheet(10, 1, |u, v| e(u, lerp(1.0, ti, v), 0.36), |u, v| [u, v], [0.0, -1.0, 0.0], wood(LEAF));
            }
            if self.gable && self.keep > 0.99 {
                let x = k * (if self.mat { self.half()[0] } else { self.ridge } - 0.35);
                let y = |t: f32| self.eave() + self.rise * drop(t);
                let g = |z: f32, y: f32| f.p(x, z, y);
                for q in [-1.0f32, 1.0] {
                    for i in 0..3 {
                        let (a, b) = (i as f32 / 3.0 * tg, (i + 1) as f32 / 3.0 * tg);
                        face(&mut s.mono, [g(q * a * hz, y(tg)), g(q * b * hz, y(tg)), g(q * b * hz, y(b)), g(q * a * hz, y(a))], f.dir(k, 0.0, 0.0), [[0.0; 2]; 4], [0.19, 0.05, 0.03, flood]);
                    }
                }
                s.mono.uv1.resize(s.mono.pos.len(), [40.0, 0.7]);
            }
            let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: flood * 0.6 };
            let lime = Skin(43.0, LIME, Lay::Flat(0.0));
            for j in [-1.0f32, 1.0] {
                let a = if self.gable { t0.max(TG) } else { t0 };
                let c = |t: f32| { let p = self.at(false, k, t, j); put([p[0], p[1] + 0.2, p[2]]) };
                for i in if self.mat { 0..0 } else { 0..3 } {
                    let t = |i: i32| lerp(a, 0.985, i as f32 / 3.0);
                    g.tube(c(t(i)), c(t(i + 1)), 0.28, 0.28, 5, lime, None);
                }
            }
        }
        if self.keep > 0.99 && self.ridge > 0.6 && !self.flat {
            let len = if self.mat { self.half()[0] } else { self.ridge };
            let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: flood * 0.6 };
            let lime = Skin(43.0, LIME, Lay::Flat(0.0));
            g.bar(f.p(0.0, 0.0, self.top() - 0.15), f.d, len + 0.15, 0.25, 1.0, lime, lime, lime);
        }
    }
}

/// 전각의 충돌 상자: (바닥 윤곽, 아래, 위). 땅 높이가 0
pub fn solids(j: &Jeon) -> Vec<(Vec<V2>, f32, f32)> {
    let f = j.frame();
    let bx = |a: f32, b: f32, hx: f32, hz: f32| {
        [[-1.0f32, -1.0f32], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].iter().map(|k| { let p = f.p(a + k[0] * hx, b + k[1] * hz, 0.0); [p[0], p[2]] }).collect::<Vec<V2>>()
    };
    let mut v = vec![];
    let mut y = 0.0;
    for [w, z0, z1, h] in j.deck.iter().copied() {
        y += h;
        v.push((bx(0.0, (z0 + z1) * 0.5, w, (z1 - z0) * 0.5), -3.0, y));
    }
    for (x, half, z, n, y) in flights(j) {
        v.extend((0..n - 1).map(|i| (bx(x, z + (i as f32 + 0.5) * TREAD, half, TREAD * 0.5), -3.0, y + RISER * (n - 1 - i) as f32)));
    }
    let (y0, (yt, wt)) = (j.floor(), j.head());
    let yb = y0 + j.loft() + j.h;
    if j.stone[2] > 0.0 {
        let [hx, hz, h] = j.stone;
        if j.solid {
            v.push((bx(0.0, 0.0, hx, hz), -3.0, h + 0.9));
        } else {
            v.extend([-1.0f32, 1.0].map(|k| (bx(k * (hx + 1.95) * 0.5, 0.0, (hx - 1.95) * 0.5, hz), -3.0, h + 0.9)));
            v.push((bx(0.0, 0.0, hx, hz), 4.4, h + 0.9));
        }
        v.push((bx(0.0, 0.0, j.w[0], j.w[1]), h, yb));
    } else {
        let [a, b] = j.plinth();
        let t = j.top();
        v.push((bx(0.0, 0.0, a, b), -3.0, y0));
        v.push((bx(0.0, b + 0.3, 1.9, 0.33), -3.0, t + (y0 - t) * 0.5));
        match j.fill.as_str() {
            "door" => {
                let n = j.n[0];
                for i in 0..=n {
                    let a = lerp(-j.w[0], j.w[0], i as f32 / n as f32);
                    v.extend((0..=j.n[1]).map(|k| (bx(a, lerp(-j.w[1], j.w[1], k as f32 / j.n[1] as f32), 0.26, 0.26), y0, yb)));
                    if i < n && !(i == n / 2 || (n > 3 && (i - n / 2).abs() < 2)) {
                        let h = j.w[0] / n as f32;
                        v.push((bx(a + h, 0.0, h, 0.12), y0, yb));
                    }
                }
                v.extend([-1.0f32, 1.0].map(|k| (bx(k * j.w[0], 0.0, 0.1, j.w[1]), y0, yb)));
            }
            "shrine" => {
                let z = lerp(-j.w[1], j.w[1], (j.n[1] - 1) as f32 / j.n[1] as f32);
                v.push((bx(0.0, (z - j.w[1]) * 0.5, j.w[0], (z + j.w[1]) * 0.5 + 0.1), y0, yb));
                v.extend((0..=j.n[0]).map(|i| (bx(lerp(-j.w[0], j.w[0], i as f32 / j.n[0] as f32), j.w[1], 0.24, 0.24), y0, yb)));
            }
            "tower" => {
                for i in 0..=j.n[0] {
                    v.extend((0..=j.n[1]).map(|k| (bx(lerp(-j.w[0], j.w[0], i as f32 / j.n[0] as f32), lerp(-j.w[1], j.w[1], k as f32 / j.n[1] as f32), 0.42, 0.42), y0, y0 + j.loft())));
                }
                v.push((bx(0.0, 0.0, j.w[0] + 0.9, j.w[1] + 0.9), y0 + j.loft() - 0.5, yb));
            }
            _ => v.push((bx(0.0, 0.0, j.w[0], j.w[1]), y0, yb)),
        }
    }
    if j.floors > 1 {
        v.push((bx(0.0, 0.0, wt[0], wt[1]), yb, yt));
    }
    v.push((bx(0.0, 0.0, (wt[0] + j.over) * 0.85, (wt[1] + j.over) * 0.62), yt, yt + j.rise() * 0.72));
    v
}
