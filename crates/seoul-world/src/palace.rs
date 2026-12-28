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
    fn build(&self, s: &mut Shape, f: &Frame, flood: f32) {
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
            // 합각
            if self.gable && self.keep > 0.99 {
                let x = k * (self.ridge - 0.35);
                let y = |t: f32| self.eave() + self.rise * drop(t);
                let g = |z: f32, y: f32| f.p(x, z, y);
                let z = TG * hz;
                let h = y(0.0) - y(TG);
                face(&mut s.mono, [g(-z, y(TG) - 0.1), g(z, y(TG) - 0.1), g(0.0, y(0.0)), g(0.0, y(0.0))], f.dir(k, 0.0, 0.0), [[-z, 0.0], [z, 0.0], [0.0, h], [0.0, h]], [0.21, 0.066, 0.040, flood]);
                s.mono.uv1.resize(s.mono.pos.len(), [42.0, 0.7]);
                for j in [-1.0f32, 1.0] {
                    for i in 0..4 {
                        let (a, b) = (i as f32 / 4.0 * TG, (i + 1) as f32 / 4.0 * TG);
                        let p = |t: f32, d: f32| f.p(k * (self.ridge + 0.02), j * t * hz, y(t) - d);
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
                let c = |t: f32, d: f32| { let p = self.at(false, k, t, j); put([p[0], p[1] + d, p[2]]) };
                let n = 10;
                for i in 0..n {
                    let t = |i: i32| lerp(a, 0.985, i as f32 / n as f32);
                    g.tube(c(t(i), 0.16), c(t(i + 1), 0.16), 0.27, 0.27, 12, lime, (i == n - 1).then_some(lime));
                    g.tube(c(t(i), 0.40), c(t(i + 1), 0.40), 0.13, 0.13, 8, tile, (i == n - 1).then_some(tile));
                }
                if self.gable && self.keep > 0.99 {
                    let p = |t: f32, d: f32| f.p(j * (self.ridge - 0.1), k * t * hz, self.eave() + self.rise * drop(t) + d);
                    for i in 0..5 {
                        let (a, b) = (i as f32 / 5.0 * TG, (i + 1) as f32 / 5.0 * TG);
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
        if self.keep > 0.99 && self.ridge > 0.6 {
            let y = self.top();
            let mut g = Pen { m: &mut s.mono, sky: 1.0, flood: flood * 0.6 };
            let (lime, tile) = (Skin(43.0, LIME, Lay::Flat(0.0)), Skin(44.0, TILE_D, Lay::Flat(0.0)));
            g.bar(f.p(0.0, 0.0, y - 0.15), f.d, self.ridge + 0.15, 0.25, 0.95, lime, lime, lime);
            g.tube(f.p(-self.ridge - 0.15, 0.0, y + 0.86), f.p(self.ridge + 0.15, 0.0, y + 0.86), 0.20, 0.20, 10, tile, Some(tile));
            // 취두
            for k in [-1.0f32, 1.0] {
                let x = k * self.ridge;
                g.bar(f.p(x, 0.0, y - 0.1), f.d, 0.42, 0.30, 1.35, tile, tile, tile);
                g.bar(f.p(x + k * 0.12, 0.0, y + 1.25), f.d, 0.28, 0.24, 0.50, tile, tile, tile);
                g.tube(f.p(x + k * 0.20, 0.0, y + 1.7), f.p(x - k * 0.22, 0.0, y + 2.15), 0.17, 0.05, 8, tile, Some(tile));
            }
        }
    }
}

/// 기둥 사이를 채우는 것: 트임, 판문, 꽃살창
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    Open,
    Board,
    Lattice,
}
/// 기둥과 판벽, 창방·평방, 다포 공포로 된 한 층. y0 바닥, yb 공포 꼭대기
#[allow(clippy::too_many_arguments)]
fn storey(s: &mut Shape, f: &Frame, w: V2, y0: f32, yb: f32, nx: i32, nz: i32, fill: Fill, flood: f32) {
    let (open, lattice) = (fill == Fill::Open, fill == Fill::Lattice);
    let mut g = Pen { m: &mut s.mono, sky: 0.55, flood };
    // 공포는 바깥으로 나갈수록 처마가 낮아지므로 지붕 밑에 남는 만큼 내려 세우고, 그 위 빈자리는 포벽이 막는다
    let hb = 1.95;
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
        g.tube(at(y0), at(yc - 0.62), r, r * 0.95, 16, post(WOOD), None);
        g.tube(at(yc - 0.62), at(yc), r * 0.95, r * 0.94, 16, Skin(47.0, WOOD, Lay::Flat(0.0)), None);
        g.tube(at(yc), at(yp), r * 0.94, r * 0.94, 16, post(LEAF), None);
    }
    // 판벽
    if !open {
        g.sky = 0.50;
        let k = if lattice { Skin(48.0, [0.042, 0.150, 0.082], Lay::Flat(0.0)) } else { Skin(45.0, DARK, Lay::Flat(0.0)) };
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
            for i in 0..bays {
                g.beam(&|a| at(a, 0.0, yc), dir, edge(bays, h, i), edge(bays, h, i + 1), 0.13, 0.40);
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
                for t in 0..4 {
                    let (t0, y) = (t as f32, yp + t as f32 * 0.27 * s1);
                    let l = 0.42 + 0.27 * t0;
                    g.bar(at(a, l * 0.5, y + 0.02), dir, 0.075, l * 0.5, 0.19 * s1, cell(4), row(1, 0.05, 0.45), wood(LEAF));
                    // 쇠서: 아래로 휘어 나온 붉은 혀, 끝에 흰 꽃
                    let (p, m, q) = (at(a, l - 0.06, y + 0.12), at(a, l + 0.13, y + 0.04), at(a, l + 0.29, y + if t < 3 { 0.05 } else { 0.27 }));
                    let (red, leaf) = (row(2, 0.04, 0.21), row(7, 0.0, 0.2));
                    g.stick(p, m, 0.060, 0.080, leaf, red, cell(3));
                    g.stick(m, q, 0.052, 0.052, leaf, red, cell(3));
                    if t < 3 {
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
                g.beam(&|a| at(a, 1.05, yp + 1.05), dir, a, b, 0.13, 0.22);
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
    let brick = Skin(42.0, if id == 11 { [0.185, 0.158, 0.134] } else { [0.085, 0.082, 0.080] }, Lay::Flat(0.0));
    let tile = Skin(44.0, TILE_D, Lay::Flat(0.0));
    let white = Skin(3.0, [0.50, 0.48, 0.43], Lay::Flat(0.0));
    for k in [-1.0f32, 1.0] {
        let mut wall = |a: V2, half: f32, end: bool| {
            let d = if end { f.r } else { f.d };
            let at = |t: f32, o: f32, y: f32| if end { f.p(a[0] + k * o, a[1] + t, y) } else { f.p(a[0] + t, a[1] + k * o, y) };
            pen.bar(at(0.0, 0.0, h), d, half, 0.32, 0.95, brick, brick, brick);
            pen.bar(at(0.0, 0.0, h + 0.95), d, half + 0.06, 0.40, 0.14, tile, tile, tile);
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
    let (y1, r1) = (h + 4.05, Roof { w: g.low, over: g.over, yb: h + 4.05, rise: 5.0, lift: g.lift, ridge: g.low[0] * 0.55, gable: false, keep: 0.50 });
    storey(s, f, g.low, h - 0.2, y1, g.n[0], g.n[1], Fill::Board, 0.8);
    r1.build(s, f, 0.8);
    let y2 = y1 + 5.35;
    let r2 = Roof { w: g.up, over: g.over + 0.45, yb: y2, rise: 5.1, lift: g.lift + 0.15, ridge: (g.up[0] + g.over) * 0.55, gable: false, keep: 1.0 };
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
    storey(s, f, [bx, bz], y, y + 6.6, 5, 5, Fill::Lattice, 0.5);
    Roof { w: [bx, bz], over: 3.4, yb: y + 6.6, rise: 9.0, lift: 1.5, ridge: bx * 0.6, gable: false, keep: 0.42 }.build(s, f, 0.5);
    let (ux, uz) = (bx * 0.76, bz * 0.68);
    storey(s, f, [ux, uz], y + 7.4, y + 13.4, 5, 5, Fill::Lattice, 0.5);
    Roof { w: [ux, uz], over: 3.6, yb: y + 13.4, rise: 7.6, lift: 1.55, ridge: ux * 0.86, gable: true, keep: 1.0 }.build(s, f, 0.5);
}
/// 돌난간 한 줄: 여덟모 돌대와 동자기둥
fn rail(s: &mut Shape, at: &dyn Fn(f32, f32) -> V3, d: V2, a: f32, b: f32, y: f32) {
    let mut g = Pen { m: &mut s.mono, sky: 0.9, flood: 0.25 };
    let n = ((b - a) / 1.9).round().max(1.0) as i32;
    let k = rock(CARVED);
    g.tube(at(a, y + 0.78), at(b, y + 0.78), 0.095, 0.095, 8, k, Some(k));
    g.bar(at((a + b) * 0.5, y), d, (b - a) * 0.5, 0.16, 0.14, k, k, k);
    for i in 0..=n {
        let t = lerp(a, b, i as f32 / n as f32);
        // 돌마다 빛깔이 조금 다르다
        let k = rock(CARVED.map(|v| v * (0.88 + 0.24 * ((i * 7 % 11) as f32 / 10.0))));
        g.bar(at(t, y), d, 0.13, 0.13, 0.92, k, k, k);
        g.tube(at(t, y + 0.92), at(t, y + 1.18), 0.13, 0.05, 8, k, Some(k));
        if i < n {
            let m = t + (b - a) / n as f32 * 0.5;
            g.tube(at(m, y + 0.12), at(m, y + 0.72), 0.13, 0.085, 8, k, None);
        }
    }
}
/// 근정전 앞마당: 거친 박석을 깔고 가운데로 삼도를, 양옆으로 품계석을 세웠다. y는 땅 높이, at은 (가로, 앞으로)를 타일 좌표로
pub fn court(m: &mut MeshBuf, f: &Frame, at: &dyn Fn(f32, f32) -> Option<V3>) {
    let mut g = Pen { m, sky: 1.0, flood: 0.0 };
    let c = Skin(52.0, OLD, Lay::Flat(0.0));
    let way = Skin(17.0, CARVED, Lay::Flat(0.0));
    let (n, z0) = (22, 34.0);
    for j in 0..20 {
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
        for i in 0..12 {
            if let Some(p) = at(q * 6.6, 42.0 + i as f32 * 3.6) {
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
    let r = Roof { w: [4.0, 4.0], over: 3.15, yb: 5.75, rise: 4.0, lift: 1.35, ridge: 0.01, gable: false, keep: 1.0 };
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
