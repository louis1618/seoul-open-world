//! 지하철역과 선로의 모양: 대합실, 계단, 개찰구, 승강장, 스크린도어, 터널, 고가 (metro.rs의 도면을 그대로 세운다).
//! 색의 첫 칸은 재질(hall.wesl), 나머지 셋은 그 재질의 빛깔이나 무늬다. uv1 = (역 축의 방향, 천장까지의 높이).
use crate::{mesh::*, metro::*, util::*};

pub const FLOOR: u8 = 0;
pub const WALL: u8 = 1;
pub const CEIL: u8 = 2;
pub const LAMP: u8 = 3;
pub const STEEL: u8 = 4;
pub const PAINT: u8 = 5;
pub const BED: u8 = 6;
pub const RAIL: u8 = 7;
pub const TACT: u8 = 8;
pub const CONC: u8 = 9;
pub const STEP: u8 = 10;
pub const AD: u8 = 11;
pub const GLASS: u8 = 12;
pub const RUBBER: u8 = 13;
pub const BODY: u8 = 14;
pub const PANEL: u8 = 15;
pub const SEAT: u8 = 16;
pub const SCREEN: u8 = 17;
pub const WIN: u8 = 18;
pub const DECK: u8 = 19;
/// 법랑 판: 매끈한 색판과 검은 이음매
pub const GLAZE: u8 = 21;
/// 천장 등의 배열
pub const HALL_L: u8 = 0;
pub const PLAT_L: u8 = 1;
pub const WAY_L: u8 = 2;
pub const CAR_L: u8 = 3;
pub const NONE_L: u8 = 4;

/// 스크린도어 위 띠까지의 높이, 승강장 천장, 선로 위 천장
pub const HEAD: f32 = 2.12;
pub const ROOF: f32 = 3.0;
pub const OVER: f32 = 4.85;
/// 터널 벽: 선로 가운데에서
pub const SIDE: f32 = 2.35;

pub fn c(k: u8, a: u8, b: u8, d: u8) -> [f32; 4] {
    [k as f32 / 255.0, a as f32 / 255.0, b as f32 / 255.0, d as f32 / 255.0]
}
pub fn tint(k: u8, q: [u8; 3]) -> [f32; 4] {
    c(k, q[0], q[1], q[2])
}
/// 한 량에 난 문의 자리 (칸 가운데에서)
pub fn doors(car: f32) -> Vec<f32> {
    let n = (car / 4.9).round().max(2.0) as i32;
    let g = car / n as f32;
    (0..n).map(|i| (i as f32 - (n - 1) as f32 * 0.5) * g).collect()
}

/// 면을 붙이는 붓: 자리의 기준, 등 배열의 방향, 천장 높이를 함께 적는다.
pub struct Pen {
    pub m: MeshBuf,
    pub o: V2,
    pub ang: f32,
    pub top: f32,
}
impl Pen {
    pub fn new(o: V2, d: V2) -> Pen {
        Pen { m: MeshBuf { exact: true, ..Default::default() }, o, ang: d[1].atan2(d[0]), top: 0.0 }
    }
    pub fn mark(&mut self) {
        while self.m.uv1.len() < self.m.pos.len() {
            let y = self.m.pos[self.m.uv1.len()][1];
            self.m.uv1.push([self.ang, self.top - y]);
        }
    }
    pub fn at(&self, q: V2, y: f32) -> V3 {
        [q[0] - self.o[0], y, q[1] - self.o[1]]
    }
    /// 네 점을 face 쪽에서 보이게 붙인다
    pub fn quad(&mut self, p: [V3; 4], uv: [V2; 4], face: V3, col: [f32; 4]) {
        let n = cross3(sub3(p[2], p[0]), sub3(p[3], p[1]));
        if dot3(n, n) < 1e-9 {
            return;
        }
        let n = norm3(n);
        if dot3(n, face) >= 0.0 {
            self.m.quad_n(p, [n; 4], uv, col);
        } else {
            let k = mul3(n, -1.0);
            self.m.quad_n([p[3], p[2], p[1], p[0]], [k; 4], [uv[3], uv[2], uv[1], uv[0]], col);
        }
        self.mark();
    }
    /// 세운 벽 한 장 (아래 y0, 위 y1), face 쪽에서 보인다
    pub fn wall(&mut self, a: V2, b: V2, y0: [f32; 2], y1: [f32; 2], base: f32, u: f32, face: V2, col: [f32; 4]) {
        let l = len(sub(b, a));
        if l < 0.004 || (y1[0] - y0[0]).max(y1[1] - y0[1]) < 0.004 {
            return;
        }
        let p = [self.at(a, y0[0]), self.at(b, y0[1]), self.at(b, y1[1]), self.at(a, y1[0])];
        self.quad(p, [[u, y0[0] - base], [u + l, y0[1] - base], [u + l, y1[1] - base], [u, y1[0] - base]], [face[0], 0.0, face[1]], col);
    }
    /// 가운데 c, 긴 축 d, 반길이 hx, 반너비 hz의 상자
    #[allow(clippy::too_many_arguments)]
    pub fn cube(&mut self, q: V2, d: V2, y: f32, hx: f32, hz: f32, h: f32, col: [f32; 4]) {
        self.m.block2(self.at(q, y), d, hx, hz, h, col, col, true);
        self.mark();
    }
    pub fn tube(&mut self, a: V3, b: V3, r: f32, n: u32, col: [f32; 4]) {
        self.m.tube(a, b, r, r, n, col, true);
        self.mark();
    }
    /// 세운 원기둥 겉면. uv는 둘레와 바닥에서 잰 높이 (m)
    pub fn drum(&mut self, q: V2, r: f32, y0: f32, y1: f32, base: f32, col: [f32; 4]) {
        let n = 36;
        let b = self.m.pos.len() as u32;
        for i in 0..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (s, k) = a.sin_cos();
            for y in [y0, y1] {
                let p = self.at(add(q, [k * r, s * r]), y);
                self.m.v(p, [k, 0.0, s], [a * r, y - base], col);
            }
        }
        for i in 0..n {
            let k = b + i * 2;
            self.m.idx.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
        }
        self.mark();
    }
    /// 네모 기둥의 옆면 넷. uv.x는 면의 가운데에서 잰 거리 + 10
    #[allow(clippy::too_many_arguments)]
    pub fn post(&mut self, q: V2, d: V2, hx: f32, hz: f32, y0: f32, y1: f32, base: f32, col: [f32; 4]) {
        for (n, w, o) in [(d, hz, hx), (mul(d, -1.0), hz, hx), (right(d), hx, hz), (mul(right(d), -1.0), hx, hz)] {
            let t = right(n);
            let c0 = add(q, mul(n, o));
            let (a, b) = (sub(c0, mul(t, w)), add(c0, mul(t, w)));
            let v = [self.at(a, y0), self.at(b, y0), self.at(b, y1), self.at(a, y1)];
            self.quad(v, [[10.0 - w, y0 - base], [10.0 + w, y0 - base], [10.0 + w, y1 - base], [10.0 - w, y1 - base]], [n[0], 0.0, n[1]], col);
        }
    }
    /// 위(또는 아래)를 보는 다각형. uv는 축 방향 좌표
    pub fn plate(&mut self, rings: &[Vec<V2>], y: f32, up: bool, axis: &dyn Fn(V2) -> V2, col: [f32; 4]) {
        for t in triangulate(rings) {
            let b = self.m.pos.len() as u32;
            for p in t {
                let q = self.at(p, y);
                self.m.v(q, [0.0, if up { 1.0 } else { -1.0 }, 0.0], axis(p), col);
            }
            self.m.idx.extend(if up { [b, b + 1, b + 2] } else { [b, b + 2, b + 1] });
        }
        self.mark();
    }
}
pub struct Parts {
    /// 불투명, 비치는 바닥, 유리
    pub solid: MeshBuf,
    pub floor: MeshBuf,
    pub glass: MeshBuf,
    pub words: Vec<Word>,
    pub tvs: Vec<crate::fit::Tv>,
    pub o: V2,
}
/// 벽에 붙는 글: 가운데 자리, 글이 보는 쪽, 바탕과 글자
pub struct Word {
    pub at: V3,
    pub face: V2,
    pub text: String,
    pub h: f32,
    pub wide: f32,
    pub ink: [u8; 3],
}

/// 글자들을 메시로
pub fn write(words: &[Word], g: &crate::data::Glyphs) -> MeshBuf {
    let mut m = MeshBuf { exact: true, ..Default::default() };
    for w in words {
        crate::signs::script(&mut m, g, w.at, [w.face[1], -w.face[0]], w.face, w.h, w.wide, &w.text, w.ink, w.ink[0] as u32 + w.ink[1] as u32 > 400);
    }
    m
}

/// 계단 한 줄: a가 y0, b가 y1. 디딤판, 미끄럼막이, 양옆 벽, 손잡이, 비스듬한 천장
pub(crate) struct Flat {
    /// 계단 위 천장까지의 높이 (a, b)
    pub head: (f32, f32),
    /// 바깥 면도 보인다
    pub out: bool,
    pub wall: [f32; 4],
    /// 천장을 어디까지 덮는가 (0~1, y가 낮은 쪽에서)
    pub lid: f32,
}
pub(crate) fn stairs(p: &mut Pen, r: &Ramp, f: &Flat) {
    let dy = r.y1 - r.y0;
    if r.run < 0.25 {
        return;
    }
    let n = (dy.abs() / 0.165).round().max(1.0) as i32;
    let (rt, k) = (right(r.d), r.run / n as f32);
    let step = c(STEP, 0, 0, 0);
    let at = |t: f32, s: f32| add(add(r.a, mul(r.d, t)), mul(rt, s));
    let up = dy > 0.0;
    let was = p.top;
    p.top = r.y0.max(r.y1) + 2.6;
    for i in 0..n {
        let (t0, t1) = (i as f32 * k, (i + 1) as f32 * k);
        // 오르는 쪽이면 첫 디딤판이 한 단 위에 있다
        let y = r.y0 + dy * if up { (i + 1) as f32 } else { i as f32 } / n as f32;
        let low = y - if up { dy / n as f32 } else { -dy / n as f32 };
        let q = [p.at(at(t0, -r.hw), y), p.at(at(t1, -r.hw), y), p.at(at(t1, r.hw), y), p.at(at(t0, r.hw), y)];
        p.quad(q, [[t0, -r.hw], [t1, -r.hw], [t1, r.hw], [t0, r.hw]], [0.0, 1.0, 0.0], step);
        let e = if up { t0 } else { t1 };
        let v = [p.at(at(e, -r.hw), low), p.at(at(e, r.hw), low), p.at(at(e, r.hw), y), p.at(at(e, -r.hw), y)];
        let face = if up { mul(r.d, -1.0) } else { r.d };
        p.quad(v, [[-r.hw, 0.0], [r.hw, 0.0], [r.hw, 0.165], [-r.hw, 0.165]], [face[0], 0.0, face[1]], c(STEP, 1, 0, 0));
        let en = if up { t0 + 0.03 } else { t1 - 0.03 };
        p.cube(at(en, 0.0), r.d, y + 0.001, 0.025, r.hw - 0.05, 0.004, if i == 0 || i == n - 1 { c(TACT, 1, 0, 0) } else { c(RUBBER, 60, 60, 62) });
    }
    let (h0, h1) = f.head;
    let m = 12;
    for i in 0..m {
        let (a, b) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
        let (ya, yb) = (r.y0 + dy * a, r.y0 + dy * b);
        let (ha, hb) = (lerp(h0, h1, a), lerp(h0, h1, b));
        let low = if up { a } else { 1.0 - b };
        let lid = low < f.lid;
        for s in [-1.0f32, 1.0] {
            let (q0, q1) = (at(a * r.run, s * r.hw), at(b * r.run, s * r.hw));
            let (ta, tb) = if lid { (ya + ha, yb + hb) } else { (ya + 1.05, yb + 1.05) };
            p.wall(q0, q1, [ya - 0.2, yb - 0.2], [ta, tb], ya.min(yb), a * r.run, mul(rt, -s), f.wall);
            if f.out {
                let (o0, o1) = (at(a * r.run, s * (r.hw + 0.12)), at(b * r.run, s * (r.hw + 0.12)));
                p.wall(o0, o1, [ya - 0.35, yb - 0.35], [ta, tb], ya.min(yb), a * r.run, mul(rt, s), f.wall);
                let q = [p.at(q0, ta), p.at(q1, tb), p.at(o1, tb), p.at(o0, ta)];
                p.quad(q, [[0.0, 0.0], [1.0, 0.0], [1.0, 0.1], [0.0, 0.1]], [0.0, 1.0, 0.0], c(STEEL, 0, 0, 0));
            }
        }
        if lid {
            let q = [p.at(at(a * r.run, -r.hw), ya + ha), p.at(at(b * r.run, -r.hw), yb + hb), p.at(at(b * r.run, r.hw), yb + hb), p.at(at(a * r.run, r.hw), ya + ha)];
            p.quad(q, [[a * r.run, -r.hw], [b * r.run, -r.hw], [b * r.run, r.hw], [a * r.run, r.hw]], [0.0, -1.0, 0.0], c(CEIL, WAY_L, 0, 0));
        }
        if f.out {
            let q = [p.at(at(a * r.run, -r.hw), ya - 0.35), p.at(at(b * r.run, -r.hw), yb - 0.35), p.at(at(b * r.run, r.hw), yb - 0.35), p.at(at(a * r.run, r.hw), ya - 0.35)];
            p.quad(q, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], [0.0, -1.0, 0.0], c(CEIL, NONE_L, 0, 0));
        }
    }
    // 손잡이 두 줄
    for s in [-1.0f32, 1.0] {
        for h in [0.62, 0.88] {
            let o = s * (r.hw - 0.09);
            p.tube(p.at(at(-0.25, o), r.y0 + h), p.at(at(r.run + 0.25, o), r.y1 + h), 0.019, 8, c(STEEL, 0, 0, 0));
        }
        let k = (r.run / 1.6).ceil() as i32;
        for i in 0..=k {
            let t = r.run * i as f32 / k as f32;
            let y = lerp(r.y0, r.y1, i as f32 / k as f32);
            p.tube(p.at(at(t, s * (r.hw - 0.09)), y + 0.60), p.at(at(t, s * r.hw), y + 0.52), 0.011, 5, c(STEEL, 0, 0, 0));
        }
    }
    p.top = was;
}
/// 에스컬레이터: 쇠 디딤판과 검은 손잡이띠, 유리 난간
pub(crate) fn mover(p: &mut Pen, g: &mut Pen, r: &Ramp) {
    let rt = right(r.d);
    let at = |t: f32, s: f32| add(add(r.a, mul(r.d, t)), mul(rt, s));
    let y = |t: f32| lerp(r.y0, r.y1, (t / r.run).clamp(0.0, 1.0));
    for s in [-1.0f32, 1.0] {
        let o = s * (r.hw - 0.13);
        for i in 0..8 {
            let (t0, t1) = (r.run * i as f32 / 8.0, r.run * (i + 1) as f32 / 8.0);
            let q = [p.at(at(t0, o), y(t0) + 0.12), p.at(at(t1, o), y(t1) + 0.12), p.at(at(t1, o), y(t1) + 0.92), p.at(at(t0, o), y(t0) + 0.92)];
            g.quad(q, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], [rt[0] * -s, 0.0, rt[1] * -s], c(GLASS, 0, 0, 0));
        }
        p.tube(p.at(at(-0.4, o), r.y0 + 0.95), p.at(at(r.run + 0.4, o), r.y1 + 0.95), 0.038, 8, c(RUBBER, 22, 22, 24));
        for (t, yy) in [(-0.4, r.y0), (r.run + 0.4, r.y1)] {
            p.tube(p.at(at(t, o), yy + 0.05), p.at(at(t, o), yy + 0.95), 0.036, 8, c(RUBBER, 22, 22, 24));
        }
        p.tube(p.at(at(0.0, o), r.y0 + 0.08), p.at(at(r.run, o), r.y1 + 0.08), 0.06, 6, c(STEEL, 0, 0, 0));
    }
}

/// 개찰구 한 대: 쇠 몸통, 검은 유리 옆창, 윗판의 단말기와 불빛, 날개문
fn gate(p: &mut Pen, q: V2, d: V2, y: f32, end: f32) {
    let r = right(d);
    let (st, bk) = (c(STEEL, 1, 0, 0), c(RUBBER, 16, 17, 20));
    p.cube(q, d, y, 0.74, 0.115, 0.10, bk);
    p.cube(q, d, y + 0.10, 0.80, 0.14, 0.80, st);
    for s in [-1.0f32, 1.0] {
        p.tube(p.at(add(q, mul(d, s * 0.80)), y + 0.10), p.at(add(q, mul(d, s * 0.80)), y + 0.90), 0.14, 14, st);
        // 옆창
        for t in [-0.42f32, 0.30] {
            p.cube(add(add(q, mul(d, t)), mul(r, s * 0.140)), d, y + 0.40, 0.17, 0.004, 0.27, bk);
        }
        // 나가고 드는 쪽 불빛: 초록 화살표, 빨간 금지
        let go = s * end > 0.0;
        let e = add(q, mul(d, s * 0.941));
        p.cube(e, d, y + 0.62, 0.004, 0.055, 0.11, if go { c(LAMP, 40, 230, 90) } else { c(LAMP, 235, 40, 30) });
        // 윗판: 카드 대는 곳과 화면
        p.cube(add(q, mul(d, s * 0.52)), d, y + 0.945, 0.13, 0.105, 0.012, bk);
        p.cube(add(q, mul(d, s * 0.52)), d, y + 0.958, 0.055, 0.055, 0.003, c(LAMP, 30, 90, 210));
        p.cube(add(q, mul(d, s * 0.26)), d, y + 0.945, 0.07, 0.085, 0.010, c(SCREEN, 1, 0, 0));
    }
    p.cube(q, d, y + 0.90, 0.92, 0.150, 0.045, st);
}

/// 역 하나
pub fn station(net: &Metro, s: &Station) -> Parts {
    let o = s.at;
    let site = &s.sites[0];
    let axis = site.d(0.0);
    let (mut p, mut f, mut g) = (Pen::new(o, axis), Pen::new(o, axis), Pen::new(o, axis));
    let (mut words, mut tvs) = (vec![], vec![]);
    let line = |i: usize| net.lines[i].color;
    let side = right(axis);
    let mid = site.p(0.0, 0.0);
    let flat = move |q: V2| { let v = sub(q, mid); [dot(v, axis), dot(v, side)] };
    // 역마다 조금씩 다른 벽 빛깔
    let seed = crate::fit::name_seed(&s.name);
    let look = crate::fit::look(s, None, net);
    let skin = tint(WALL, look.wall);
    let warm = tint(WALL, line(site.line).map(|v| ((v as f32) * 0.55 + 70.0) as u8));
    // ---- 대합실
    let top = s.y + s.h;
    (p.top, f.top, g.top) = (top, top, top);
    if !s.rings.is_empty() {
        let mut rings: Vec<Vec<V2>> = s.rings.iter().map(|r| r.p.clone()).collect();
        p.plate(&rings, top, false, &flat, c(CEIL, HALL_L + look.ceil * 8, 0, 0));
        if s.kind != 1 {
            rings.extend(s.wells.iter().cloned());
        }
        f.plate(&rings, s.y, true, &flat, c(FLOOR, HALL_L + look.floor * 8, 0, 0));
        if s.kind != 1 {
            // 계단 구멍의 두께
            for w in &s.wells {
                let ctr = mul(w.iter().fold([0.0; 2], |a, q| add(a, *q)), 1.0 / w.len() as f32);
                for i in 0..w.len() {
                    let (a, b) = (w[i], w[(i + 1) % w.len()]);
                    p.wall(a, b, [s.y - 0.62; 2], [s.y; 2], s.y - 0.62, 0.0, sub(ctr, mul(add(a, b), 0.5)), c(PAINT, 190, 190, 188));
                }
            }
        }
        for (ri, r) in s.rings.iter().enumerate() {
            let turn = area(&r.p).signum() * if ri == 0 { 1.0 } else { -1.0 };
            let mut u = 0.0;
            for i in 0..r.p.len() {
                let (a, b) = (r.p[i], r.p[(i + 1) % r.p.len()]);
                let l = len(sub(b, a));
                let n = mul(right(norm(sub(b, a))), turn);
                if !r.open[i] {
                    p.wall(a, b, [s.y; 2], [top; 2], s.y, u, n, skin);
                    // 걸레받이와 천장 몰딩
                    let d = norm(sub(b, a));
                    let c0 = add(mul(add(a, b), 0.5), mul(n, 0.012));
                    p.cube(c0, d, s.y, l * 0.5, 0.012, 0.13, c(PAINT, 62, 62, 64));
                    p.cube(add(c0, mul(n, 0.05)), d, top - 0.10, l * 0.5, 0.06, 0.10, c(PAINT, 120, 121, 122));
                } else {
                    p.wall(a, b, [top - 0.42; 2], [top; 2], s.y, u, n, c(PAINT, 40, 42, 46));
                }
                u += l;
            }
        }
        for t in crate::fit::spots(s) {
            if t.kind == 9 {
                board(&mut p, add(t.q, mul(t.n, 0.05)), t.d, t.n, s.y + 0.75, 1.15, 1.55, t.seed);
            } else {
                crate::fit::fixture(&mut p, &mut g, &mut words, t.q, t.d, t.n, s.y, t.kind, t.seed);
            }
        }
        for (q, r) in &s.cols {
            pillar(&mut p, *q, *r, s.y, top, line(site.line), &look);
        }
        for (a, b) in &s.fence {
            rail(&mut p, &mut g, *a, *b, s.y, 1.12);
        }
        for (q, d, n) in &s.gates {
            for i in 0..=*n {
                gate(&mut p, add(*q, mul(right(*d), (i as f32 - *n as f32 * 0.5) * 0.9)), *d, s.y, if i * 2 <= *n { 1.0 } else { -1.0 });
            }
        }
        crate::fit::hall(net, s, &mut p, &mut words, &mut tvs, axis, top);
    }
    // ---- 계단
    for r in &s.stairs {
        let up = (r.y1 - s.y).abs() < 0.1 && s.kind != 1;
        let open = if up { 1.0 - (r.run.min(5.2) / r.run) } else { 1.0 };
        stairs(&mut p, r, &Flat { head: (2.5, 2.5), out: true, wall: skin, lid: if up { open } else { 0.0 } });
        if r.fold || r.hw < 1.6 {
            mover(&mut p, &mut g, &Ramp { hw: (r.hw * 0.42).max(0.55), a: add(r.a, mul(right(r.d), r.hw * 0.5)), ..*r });
        }
        if up {
            // 뚫린 자리 둘레 난간
            let (e, d) = (r.b(), r.d);
            let l = r.run.min(5.0);
            let far = sub(e, mul(d, l));
            let w = mul(right(d), r.hw + 0.06);
            rail(&mut p, &mut g, add(far, w), sub(far, w), s.y, 1.10);
            rail(&mut p, &mut g, add(e, w), add(far, w), s.y, 1.10);
            rail(&mut p, &mut g, sub(e, w), sub(far, w), s.y, 1.10);
        }
    }
    for (q, y) in &s.turns {
        f.plate(&[q.to_vec()], *y, true, &flat, c(FLOOR, WAY_L + look.floor * 8, 0, 0));
        p.plate(&[q.to_vec()], *y + 2.5, false, &flat, c(CEIL, WAY_L, 0, 0));
        let ctr = mul(q.iter().fold([0.0; 2], |a, v| add(a, *v)), 0.25);
        for i in 0..4 {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            if i > 0 {
                p.wall(a, b, [*y; 2], [*y + 2.5; 2], *y, 0.0, sub(ctr, mul(add(a, b), 0.5)), skin);
            }
        }
    }
    for x in &s.flights {
        let r = &x.r;
        if s.kind == 2 {
            stairs(&mut p, r, &Flat { head: (2.5, s.h), out: false, wall: skin, lid: 1.0 });
        } else {
            stairs(&mut p, r, &Flat { head: (2.6, 2.6), out: true, wall: c(PAINT, 176, 180, 184), lid: 1.0 });
        }
    }
    // ---- 승강장
    for j in 0..s.sites.len() {
        platform(net, s, j, &mut p, &mut f, &mut g, &mut words, &mut tvs, skin, warm, seed);
    }
    Parts { solid: p.m, floor: f.m, glass: g.m, words, tvs, o }
}

/// 벽에 거는 광고판
#[allow(clippy::too_many_arguments)]
pub(crate) fn board(p: &mut Pen, q: V2, d: V2, n: V2, y: f32, w: f32, h: f32, id: u32) {
    p.cube(q, d, y, w + 0.05, 0.04, h + 0.10, c(STEEL, 0, 0, 0));
    let e = add(q, mul(n, 0.044));
    let (a, b) = (sub(e, mul(d, w)), add(e, mul(d, w)));
    // 보는 사람의 왼쪽에서 글이 시작하게
    let (a, b) = if dot(right(d), n) < 0.0 { (b, a) } else { (a, b) };
    let v = [p.at(a, y + 0.05), p.at(b, y + 0.05), p.at(b, y + 0.05 + h), p.at(a, y + 0.05 + h)];
    p.quad(v, [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], [n[0], 0.0, n[1]], c(AD, (id % 24) as u8, 0, 0));
}
/// 기둥: 역마다 다른 판을 두른다. 둥근 것은 쇠 밑동과 바닥의 짙은 원판, 네모난 것은 검은 밑동
fn pillar(p: &mut Pen, q: V2, r: f32, y: f32, top: f32, col: [u8; 3], look: &crate::fit::Look) {
    let o = p.o;
    let b = |h: f32| [q[0] - o[0], h, q[1] - o[1]];
    if look.square {
        let d = [p.ang.cos(), p.ang.sin()];
        let w = r * 0.88;
        p.post(q, d, w + 0.012, w + 0.012, y, y + 0.17, y, c(PAINT, 26, 27, 28));
        p.post(q, d, w, w, y + 0.17, top, y, tint(GLAZE, look.post));
        return;
    }
    p.tube(b(y - 0.02), b(y + 0.004), r + 0.42, 32, c(PAINT, 74, 76, 78));
    p.tube(b(y + 0.004), b(y + 0.14), r + 0.012, 28, if look.glaze { c(PAINT, 26, 27, 28) } else { c(STEEL, 0, 0, 0) });
    if look.glaze {
        p.drum(q, r, y + 0.14, top, y, tint(GLAZE, look.post));
        return;
    }
    p.drum(q, r, y + 0.14, y + 2.18, y, tint(WALL, look.post));
    p.tube(b(y + 2.18), b(y + 2.27), r + 0.004, 28, tint(PAINT, col));
    p.drum(q, r, y + 2.27, top, y, tint(WALL, look.post));
}
/// 유리 난간
pub(crate) fn rail(p: &mut Pen, g: &mut Pen, a: V2, b: V2, y: f32, h: f32) {
    let l = len(sub(b, a));
    if l < 0.05 {
        return;
    }
    let d = norm(sub(b, a));
    let n = (l / 1.25).ceil() as i32;
    for i in 0..=n {
        let q = add(a, mul(d, l * i as f32 / n as f32));
        p.tube(p.at(q, y), p.at(q, y + h - 0.02), 0.021, 8, c(STEEL, 0, 0, 0));
    }
    p.tube(p.at(a, y + h), p.at(b, y + h), 0.027, 8, c(STEEL, 0, 0, 0));
    p.tube(p.at(a, y + 0.12), p.at(b, y + 0.12), 0.014, 6, c(STEEL, 0, 0, 0));
    for i in 0..n {
        let (q0, q1) = (add(a, mul(d, l * (i as f32 + 0.04) / n as f32)), add(a, mul(d, l * (i as f32 + 0.96) / n as f32)));
        let f = right(d);
        g.wall(q0, q1, [y + 0.15; 2], [y + h - 0.05; 2], y, 0.0, f, c(GLASS, 0, 0, 0));
    }
}

/// 굽은 축을 따라 가는 띠: u 구간을 잘게 나눠 (v, y)의 두 점을 잇는다
struct Run2<'a> {
    q: &'a Site,
    u0: f32,
    u1: f32,
}
impl Run2<'_> {
    fn each(&self, step: f32, mut f: impl FnMut(f32, f32)) {
        let n = ((self.u1 - self.u0) / step).ceil().max(1.0) as i32;
        for i in 0..n {
            f(lerp(self.u0, self.u1, i as f32 / n as f32), lerp(self.u0, self.u1, (i + 1) as f32 / n as f32));
        }
    }
    /// 단면의 한 변 (v0,y0)-(v1,y1). 높이는 레일에서
    #[allow(clippy::too_many_arguments)]
    fn strip(&self, p: &mut Pen, a: V2, b: V2, face: impl Fn(f32) -> V3, uv: impl Fn(f32, f32) -> V2, col: [f32; 4]) {
        let q = self.q;
        self.each(5.0, |u0, u1| {
            let (r0, r1) = (q.rail(u0), q.rail(u1));
            let v = [p.at(q.p(u0, a[0]), r0 + a[1]), p.at(q.p(u1, a[0]), r1 + a[1]), p.at(q.p(u1, b[0]), r1 + b[1]), p.at(q.p(u0, b[0]), r0 + b[1])];
            let d = q.d((u0 + u1) * 0.5);
            p.ang = d[1].atan2(d[0]);
            p.quad(v, [uv(u0, 0.0), uv(u1, 0.0), uv(u1, 1.0), uv(u0, 1.0)], face((u0 + u1) * 0.5), col);
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn platform(net: &Metro, s: &Station, j: usize, p: &mut Pen, f: &mut Pen, g: &mut Pen, words: &mut Vec<Word>, tvs: &mut Vec<crate::fit::Tv>, skin: [f32; 4], warm: [f32; 4], seed: u32) {
    let q = &s.sites[j];
    let l = &net.lines[q.line];
    let look = crate::fit::look(s, Some(j), net);
    let (skin, warm) = if s.kind == 2 { (tint(WALL, look.wall), if look.glaze { tint(GLAZE, look.post) } else { warm }) } else { (skin, warm) };
    let half = if q.island { ((q.h - EDGE) * 20.0).round() as u8 } else { 0 };
    let col = l.color;
    let e = q.lp * 0.5;
    let y = q.y + PLAT;
    // 위에 대합실이 있으면 그 바닥판 아래까지만
    let room = if s.kind == 2 && s.y > y { (s.y - 0.62 - y).min(ROOF) } else { ROOF };
    let over = if s.kind == 2 && s.y > y { (s.y - 0.62 - q.y).min(OVER) } else { OVER };
    let run = Run2 { q, u0: -e, u1: e };
    let top = q.y + PLAT + room;
    (p.top, f.top, g.top) = (top, top, top);
    let under = s.kind == 2;
    let stuck = |u: f32, v: f32| s.stairs.iter().any(|r| r.y(q.p(u, v)).is_some_and(|h| h > y - 2.2 && h < y - 0.02));
    for (v0, v1) in q.decks() {
        // 선로 쪽 끝들: (v, 선로가 있는 쪽)
        let edges: Vec<(f32, f32)> = if q.island { vec![(v0, -1.0), (v1, 1.0)] } else if v0 > 0.0 { vec![(v0, -1.0)] } else { vec![(v1, 1.0)] };
        // 바닥: 등 배열은 승강장 끝에서 잰 거리로 센다
        let from = if q.island { 0.0 } else if v0 > 0.0 { v0 } else { v1 };
        let sg = if q.island { 1.0 } else { v0.signum() };
        run.each(2.5, |u0, u1| {
            if stuck((u0 + u1) * 0.5, (v0 + v1) * 0.5) {
                return;
            }
            let (r0, r1) = (q.rail(u0) + PLAT, q.rail(u1) + PLAT);
            let v = [f.at(q.p(u0, v0), r0), f.at(q.p(u1, v0), r1), f.at(q.p(u1, v1), r1), f.at(q.p(u0, v1), r0)];
            let d = q.d((u0 + u1) * 0.5);
            f.ang = d[1].atan2(d[0]);
            let w = |v: f32| (v - from) * sg;
            f.quad(v, [[u0, w(v0)], [u1, w(v0)], [u1, w(v1)], [u0, w(v1)]], [0.0, 1.0, 0.0], c(FLOOR, PLAT_L + look.floor * 8, q.island as u8, if q.island { half } else { (sg < 0.0) as u8 }));
        });
        if under || s.kind == 1 {
            let w = |v: f32| (v - from) * sg;
            run.strip(p, [v0, PLAT + room], [v1, PLAT + room], |_| [0.0, -1.0, 0.0], |u, k| [u, w(lerp(v0, v1, k))], c(CEIL, PLAT_L + look.ceil * 8, q.island as u8, half));
            // 승강장 끝을 따라 걸린 두 줄 형광등과, 가로로 걸린 등의 쇠 갓
            for (v, to) in &edges {
                let y1 = PLAT + room;
                let dn = |_: f32| [0.0, -1.0, 0.0];
                let (a, b) = (v - to * 0.80, v - to * 1.13);
                run.strip(p, [a, y1 - 0.075], [b, y1 - 0.075], dn, |u, k| [u, w(lerp(a, b, k))], c(CEIL, PLAT_L + 16, q.island as u8, half));
                run.strip(p, [a, y1 - 0.075], [a, y1], |u| { let r = right(q.d(u)); [r[0] * to, 0.0, r[1] * to] }, |u, k| [u, k * 0.07], c(STEEL, 1, 0, 0));
                run.strip(p, [b, y1 - 0.075], [b, y1], |u| { let r = right(q.d(u)); [-r[0] * to, 0.0, -r[1] * to] }, |u, k| [u, k * 0.07], c(STEEL, 1, 0, 0));
            }
            if look.beams {
                // 가로지른 들보 밑에 등이 달렸다
                let (d0, n) = (q.d(0.0), (q.lp / 3.2) as i32);
                let _ = d0;
                for i in 0..n {
                    let u = (i as f32 + 0.5 - n as f32 * 0.5) * 3.2;
                    let mid = (v0 + v1) * 0.5;
                    let (w, wide) = (q.p(u, mid), (v1 - v0) * 0.5 - 0.35);
                    if s.stairs.iter().any(|r| { let (c0, _) = closest(r.a, r.b(), w); len(sub(c0, w)) < r.hw + 0.6 }) {
                        continue;
                    }
                    let y1 = q.rail(u) + PLAT + room;
                    p.cube(w, right(q.d(u)), y1 - 0.30, wide, 0.17, 0.30, c(PAINT, 198, 188, 170));
                    p.cube(w, right(q.d(u)), y1 - 0.325, wide * 0.72, 0.07, 0.026, c(LAMP, 226, 222, 210));
                }
            }
        }
        for (v, to) in &edges {
            let out = |u: f32| { let r = right(q.d(u)); [r[0] * to, 0.0, r[1] * to] };
            // 끝턱, 옆면, 점자블록
            run.strip(p, [*v, 0.55], [*v, PLAT], out, |u, k| [u, k * 0.55], c(CONC, 0, 0, 0));
            run.strip(p, [*v, 0.55], [v - to * 0.9, 0.55], |_| [0.0, -1.0, 0.0], |u, k| [u, k], c(CONC, 0, 0, 0));
            run.strip(p, [v - to * 0.9, -0.3], [v - to * 0.9, 0.55], out, |u, k| [u, k], c(CONC, 0, 0, 0));
            run.strip(p, [v - to * 0.62, PLAT + 0.004], [v - to * 0.92, PLAT + 0.004], |_| [0.0, 1.0, 0.0], |u, k| [u, k * 0.3], c(TACT, 0, 0, 0));
            let open = screens(l, q, *v, *to, room, p, g, col, &look);
            crate::fit::platform(net, s, j, p, words, tvs, *v, *to, room, &open);
            // 선로 위 천장과 승강장 천장 사이 턱
            if under || s.kind == 1 {
                run.strip(p, [*v - to * 0.02, PLAT + room - 0.02], [*v - to * 0.02, over.max(PLAT + room)], out, |u, k| [u, k], c(CONC, 0, 0, 0));
            }
        }
        if !q.island {
            // 뒷벽: 계단칸 입구는 비운다
            let v = if v0 > 0.0 { v1 } else { v0 };
            let sg = v0.signum();
            let mut gaps: Vec<(f32, f32)> = q.bays.iter().filter(|b| b[2] * sg > 0.0).map(|b| q.foot(b)).collect();
            gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut at = -e;
            gaps.push((e, e));
            for (a, b) in &gaps {
                let part = Run2 { q, u0: at, u1: a.max(at) };
                if a - at > 0.05 {
                    let inn = |u: f32| { let r = right(q.d(u)); [-r[0] * sg, 0.0, -r[1] * sg] };
                    if s.kind == 1 {
                        part.strip(p, [v, PLAT], [v, PLAT + 1.1], inn, |u, k| [u, k * 1.1], skin);
                        part.strip(p, [v + sg * 0.1, -0.4], [v + sg * 0.1, PLAT + 1.1], |u| { let r = right(q.d(u)); [r[0] * sg, 0.0, r[1] * sg] }, |u, k| [u, k * 2.6], c(PAINT, 170, 174, 178));
                        part.strip(g, [v, PLAT + 1.1], [v, PLAT + room], inn, |u, k| [u, k * 1.9], c(GLASS, 0, 0, 0));
                    } else {
                        part.strip(p, [v, PLAT], [v, PLAT + room], inn, |u, k| [u, k * room], skin);
                        if look.arcade {
                            arcade(p, words, net, s, j, &part, v, sg, room, &look);
                        } else {
                            part.strip(p, [v - sg * 0.015, PLAT + 2.24], [v - sg * 0.015, PLAT + 2.42], inn, |u, k| [u, k * 0.18], tint(PAINT, col));
                        }
                        part.strip(p, [v - sg * 0.02, PLAT], [v - sg * 0.02, PLAT + 0.14], inn, |u, k| [u, k * 0.14], c(PAINT, 60, 60, 62));
                    }
                    // 역 이름과 광고가 번갈아 걸린다
                    let n = if look.arcade { 0 } else { ((a - at) / 8.0).floor() as i32 };
                    for j in 0..n {
                        let u = lerp(at, *a, (j as f32 + 0.5) / n as f32);
                        let (d, r) = (q.d(u), right(q.d(u)));
                        let nn = mul(r, -sg);
                        let w = q.p(u, v - sg * 0.05);
                        if j % 2 == 0 {
                            name_plate(p, words, w, d, nn, q.rail(u) + PLAT + 1.35, s, l, &q.code);
                        } else if s.kind == 2 {
                            board(p, w, d, nn, q.rail(u) + PLAT + 0.72, 1.55, 1.18, seed.wrapping_add(j as u32 * 5));
                        }
                        // 긴 의자
                        if s.kind == 2 && j % 3 == 1 {
                            bench(p, q.p(u + 3.1, v - sg * 0.32), d, q.rail(u) + PLAT);
                        }
                    }
                }
                at = b.max(at);
            }
            // 계단칸
            for b in q.bays.iter().filter(|b| b[2] * sg > 0.0) {
                let (a, k) = q.foot(b);
                let out = b[2] + b[2].signum() * (b[3] + if b[4] > 0.5 { 2.0 * b[3] + 0.5 } else { 0.0 });
                let part = Run2 { q, u0: a, u1: k };
                let (lo, hi) = (v.min(out), v.max(out));
                part.strip(f, [lo, PLAT], [hi, PLAT], |_| [0.0, 1.0, 0.0], |u, t| [u, lerp(lo, hi, t)], c(FLOOR, WAY_L, 0, 0));
                part.strip(p, [lo, PLAT + room], [hi, PLAT + room], |_| [0.0, -1.0, 0.0], |u, t| [u, lerp(lo, hi, t) - (lo + hi) * 0.5], c(CEIL, WAY_L, 0, 0));
                part.strip(p, [out, PLAT], [out, PLAT + room], |u| { let r = right(q.d(u)); [-r[0] * sg, 0.0, -r[1] * sg] }, |u, t| [u, t * room], warm);
                for end in [a, k] {
                    let far = (end - b[0]).abs() > 1.0;
                    if far {
                        let d = mul(q.d(end), if end == a { 1.0 } else { -1.0 });
                        p.wall(q.p(end, v), q.p(end, out), [y; 2], [y + room; 2], y, 0.0, d, skin);
                    }
                }
            }
        } else {
            // 섬식: 기둥이 가운데 줄로 선다
            let n = (q.lp / 9.0) as i32;
            for i in 0..n {
                let u = (i as f32 + 0.5 - n as f32 * 0.5) * 9.0;
                let w = q.p(u, 0.0);
                let near = s.stairs.iter().any(|r| { let (c0, _) = closest(r.a, r.b(), w); len(sub(c0, w)) < r.hw + 1.6 });
                if !near && s.kind == 2 {
                    pillar(p, w, 0.36, y, y + room, col, &look);
                }
            }
        }
        // 승강장 양 끝을 막는 벽
        if s.kind == 2 {
            for u in [-e, e] {
                p.wall(q.p(u, v0), q.p(u, v1), [q.rail(u) - 0.3; 2], [y + room; 2], y, 0.0, mul(q.d(u), -u.signum()), c(WALL, 150, 152, 154));
                p.wall(q.p(u, v0), q.p(u, v1), [q.rail(u) - 0.3; 2], [q.rail(u) + over; 2], y, 0.0, mul(q.d(u), u.signum()), c(CONC, 0, 0, 0));
            }
        }
    }
    // ---- 선로 쪽: 천장과 바깥벽
    if under {
        p.top = q.y + over;
        if q.island {
            for sg in [-1.0f32, 1.0] {
                let (a, b) = (sg * (q.h - EDGE), sg * (q.h + SIDE));
                let inn = |u: f32| { let r = right(q.d(u)); [-r[0] * sg, 0.0, -r[1] * sg] };
                run.strip(p, [a, over], [b, over], |_| [0.0, -1.0, 0.0], |u, k| [u, k * 4.0], c(CONC, 1, 0, 0));
                run.strip(p, [b, -0.4], [b, over], inn, |u, k| [u, k * 5.2], c(CONC, 2, 0, 0));
                let n = (q.lp / 16.0) as i32;
                for j in 0..n {
                    let u = (j as f32 + 0.5 - n as f32 * 0.5) * 16.0;
                    let (d, r) = (q.d(u), right(q.d(u)));
                    let w = q.p(u, b - sg * 0.06);
                    if j % 2 == 0 { name_plate(p, words, w, d, mul(r, -sg), q.rail(u) + PLAT + 1.3, s, l, &q.code) } else { board(p, w, d, mul(r, -sg), q.rail(u) + PLAT + 0.6, 1.9, 1.35, seed.wrapping_add(j as u32 * 3)) }
                }
            }
        } else {
            let b = q.h + EDGE;
            run.strip(p, [-b, over], [b, over], |_| [0.0, -1.0, 0.0], |u, k| [u, k * 2.0 * b], c(CONC, 1, 0, 0));
        }
    }
    // 고가역의 지붕: 쇠 기둥과 얇은 골판 지붕
    if s.kind == 1 {
        let w = q.h + EDGE + if q.island { 1.4 } else { WIDE + 0.5 };
        p.top = q.y + OVER + 0.7;
        run.strip(p, [-w, OVER + 0.35], [0.0, OVER + 0.75], |_| [0.0, -1.0, 0.0], |u, k| [u, k * w], c(PAINT, 196, 198, 200));
        run.strip(p, [0.0, OVER + 0.75], [w, OVER + 0.35], |_| [0.0, -1.0, 0.0], |u, k| [u, k * w], c(PAINT, 196, 198, 200));
        run.strip(p, [-w, OVER + 0.43], [0.0, OVER + 0.85], |_| [0.0, 1.0, 0.0], |u, k| [u, k * w], c(PAINT, 150, 156, 162));
        run.strip(p, [0.0, OVER + 0.85], [w, OVER + 0.43], |_| [0.0, 1.0, 0.0], |u, k| [u, k * w], c(PAINT, 150, 156, 162));
        for sg in [-1.0f32, 1.0] {
            run.strip(p, [sg * w, OVER + 0.10], [sg * w, OVER + 0.45], |u| { let r = right(q.d(u)); [r[0] * sg, 0.0, r[1] * sg] }, |u, k| [u, k * 0.35], c(PAINT, 120, 126, 132));
        }
        let n = (q.lp / 8.0) as i32;
        for i in 0..=n {
            let u = lerp(-e + 0.4, e - 0.4, i as f32 / n as f32);
            for sg in [-1.0f32, 1.0] {
                let v = if q.island { sg * (q.h - EDGE) * 0.0 } else { sg * (q.h + EDGE + WIDE - 0.25) };
                let r0 = q.rail(u);
                p.tube(p.at(q.p(u, v), r0 + PLAT), p.at(q.p(u, v), r0 + OVER + 0.40), 0.11, 10, c(PAINT, 200, 202, 204));
                p.tube(p.at(q.p(u, v), r0 + OVER + 0.38), p.at(q.p(u, 0.0), r0 + OVER + 0.70), 0.07, 8, c(PAINT, 200, 202, 204));
            }
        }
    }
}

/// 벽의 역 이름판: 흰 바탕, 노선 빛깔 띠
#[allow(clippy::too_many_arguments)]
fn name_plate(p: &mut Pen, words: &mut Vec<Word>, w: V2, d: V2, n: V2, y: f32, s: &Station, l: &Line, code: &str) {
    p.cube(w, d, y, 1.35, 0.03, 0.62, c(PAINT, 244, 244, 242));
    p.cube(add(w, mul(n, 0.012)), d, y, 1.35, 0.024, 0.12, tint(PAINT, l.color));
    let q = |h: f32| p.at(add(w, mul(n, 0.040)), h);
    words.push(Word { at: q(y + 0.41), face: n, text: s.name.clone(), h: 0.24, wide: 2.3, ink: [24, 24, 26] });
    words.push(Word { at: q(y + 0.205), face: n, text: if code.is_empty() { s.en.clone() } else { format!("{}  {}", code, s.en) }, h: 0.085, wide: 2.4, ink: [70, 70, 74] });
}
fn bench(p: &mut Pen, q: V2, d: V2, y: f32) {
    p.cube(q, d, y + 0.40, 0.95, 0.20, 0.035, c(PAINT, 170, 132, 92));
    for t in [-0.7f32, 0.0, 0.7] {
        p.cube(add(q, mul(d, t)), right(d), y, 0.17, 0.025, 0.40, c(STEEL, 0, 0, 0));
    }
}

/// 스크린도어의 붙박이 부분: 기둥, 유리, 위 띠와 노선 빛깔
#[allow(clippy::too_many_arguments)]
fn screens(l: &Line, q: &Site, v: f32, to: f32, room: f32, p: &mut Pen, g: &mut Pen, col: [u8; 3], look: &crate::fit::Look) -> Vec<f32> {
    let e = q.lp * 0.5;
    let at = v - to * 0.07;
    let run = Run2 { q, u0: -e, u1: e };
    let out = move |u: f32| { let r = right(q.d(u)); [r[0] * to, 0.0, r[1] * to] };
    let inn = move |u: f32| { let r = right(q.d(u)); [-r[0] * to, 0.0, -r[1] * to] };
    let steel = c(STEEL, 1, 0, 0);
    let top = PLAT + room;
    let head = PLAT + HEAD;
    // 위 띠: 연회색 쇠판에 노선 빛깔 줄, 그 위의 골판과 안으로 휜 색판
    let h1 = (head + 0.36).min(top);
    run.strip(p, [at - to * 0.10, head], [at - to * 0.10, h1], inn, |u, k| [u, k * 0.42], c(PAINT, 206, 208, 207));
    run.strip(p, [at - to * 0.104, head + 0.050], [at - to * 0.104, head + 0.076], inn, |u, k| [u, k * 0.05], tint(PAINT, col));
    run.strip(p, [at + to * 0.07, head], [at + to * 0.07, top], out, |u, k| [u, k * 0.5], steel);
    run.strip(p, [at - to * 0.10, head], [at + to * 0.07, head], |_| [0.0, -1.0, 0.0], |u, k| [u, k * 0.17], steel);
    if top - h1 > 0.12 {
        for i in 0..4 {
            let y = h1 + i as f32 * 0.020;
            run.strip(p, [at - to * 0.10, y], [at - to * 0.10, y + 0.013], inn, |u, k| [u, k * 0.013], c(PAINT, 196, 198, 198));
            run.strip(p, [at - to * 0.094, y + 0.012], [at - to * 0.094, y + 0.021], inn, |u, k| [u, k * 0.013], c(PAINT, 90, 92, 94));
        }
        let (y0, m) = (h1 + 0.08, 5);
        for i in 0..m {
            let f = |t: f32| [at - to * (0.10 + 0.17 * t * t), lerp(y0, top, t)];
            let (t0, t1) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
            let (a, b) = (f(t0), f(t1));
            run.strip(p, a, b, |u| { let r = right(q.d(u)); let k = 0.68 * (t0 + t1) * 0.5 / (top - y0).max(0.1); [-r[0] * to, -k, -r[1] * to] }, |u, k| [u + 20.0, lerp(a[1], b[1], k) - y0], tint(GLAZE, look.upper));
        }
    }
    // 밑턱
    let n = l.cars as i32;
    let ds = doors(l.car);
    let mut open: Vec<f32> = (0..n).flat_map(|i| ds.iter().map(move |d| ((n - 1) as f32 * 0.5 - i as f32) * l.car + d)).collect();
    open.sort_by(f32::total_cmp);
    let mut from = -e;
    open.push(e + 1.0);
    for o in &open {
        let to_u = (o - 1.0).min(e);
        if to_u - from > 0.08 {
            let part = Run2 { q, u0: from, u1: to_u };
            part.strip(p, [at - to * 0.05, PLAT], [at - to * 0.05, PLAT + 0.22], inn, |u, k| [u, k * 0.22], steel);
            part.strip(p, [at + to * 0.05, PLAT], [at + to * 0.05, PLAT + 0.22], out, |u, k| [u, k * 0.22], steel);
            part.strip(p, [at - to * 0.05, PLAT + 0.22], [at + to * 0.05, PLAT + 0.22], |_| [0.0, 1.0, 0.0], |u, k| [u, k * 0.1], steel);
            part.strip(g, [at, PLAT + 0.22], [at, head], inn, |u, k| [u, k * 1.9], c(GLASS, 1, 0, 0));
            let k = ((to_u - from) / 1.5).ceil().max(1.0) as i32;
            for i in 0..=k {
                let u = lerp(from, to_u, i as f32 / k as f32);
                p.cube(q.p(u, at), q.d(u), q.rail(u) + PLAT, 0.032, 0.05, HEAD, steel);
            }
        }
        from = o + 1.0;
    }
    open.pop();
    open
}
/// 승강장 뒷벽의 색판 기둥과 그 사이의 모 깎은 문틀, 기둥에 걸린 역 이름판
#[allow(clippy::too_many_arguments)]
fn arcade(p: &mut Pen, words: &mut Vec<Word>, net: &Metro, s: &Station, j: usize, part: &Run2, v: f32, sg: f32, room: f32, look: &crate::fit::Look) {
    let q = part.q;
    let col = tint(GLAZE, look.post);
    let n = ((part.u1 - part.u0) / 5.6).floor() as i32;
    let inn = |u: f32| { let r = right(q.d(u)); [-r[0] * sg, 0.0, -r[1] * sg] };
    let deep = 0.34;
    for i in 0..=n {
        let u = lerp(part.u0 + 0.36, part.u1 - 0.36, if n > 0 { i as f32 / n as f32 } else { 0.5 });
        let (d, y) = (q.d(u), q.rail(u) + PLAT);
        let w = q.p(u, v - sg * deep * 0.5);
        p.post(w, d, 0.372, deep * 0.5 + 0.012, y, y + 0.17, y, c(PAINT, 26, 27, 28));
        p.post(w, d, 0.36, deep * 0.5, y + 0.17, y + room, y, col);
        if i % 2 == 0 {
            crate::fit::name_board(net, s, j, p, words, q.p(u, v - sg * (deep + 0.004)), mul(right(d), -sg), y);
        }
        if i == n {
            break;
        }
        // 위 틀과 모서리를 깎은 자리
        let u2 = lerp(part.u0 + 0.36, part.u1 - 0.36, (i + 1) as f32 / n as f32) - 0.36;
        let u1 = u + 0.36;
        let (lo, cut) = (PLAT + room - 0.42, 0.62);
        let beam = Run2 { q, u0: u1, u1: u2 };
        beam.strip(p, [v - sg * deep, lo], [v - sg * deep, PLAT + room], inn, |u, k| [u + 20.0, 2.6 + k * 0.42], col);
        beam.strip(p, [v - sg * deep, lo], [v, lo], |_| [0.0, -1.0, 0.0], |u, k| [u + 20.0, k * deep], col);
        for (a, b) in [(u1, u1 + cut), (u2, u2 - cut)] {
            let y = |u: f32, h: f32| q.rail(u) + h;
            let t = [p.at(q.p(a, v - sg * deep), y(a, lo - cut)), p.at(q.p(b, v - sg * deep), y(b, lo)), p.at(q.p(a, v - sg * deep), y(a, lo)), p.at(q.p(a, v - sg * deep), y(a, lo - cut * 0.5))];
            let f = inn((a + b) * 0.5);
            p.quad(t, [[20.0, 0.0], [20.6, 0.6], [20.0, 0.6], [20.0, 0.3]], f, col);
            let dn = q.d(a);
            let k = if b > a { 1.0 } else { -1.0 };
            let t = [p.at(q.p(a, v - sg * deep), y(a, lo - cut)), p.at(q.p(a, v), y(a, lo - cut)), p.at(q.p(b, v), y(b, lo)), p.at(q.p(b, v - sg * deep), y(b, lo))];
            p.quad(t, [[20.0, 0.0], [20.3, 0.0], [20.3, 0.8], [20.0, 0.8]], [dn[0] * k, -1.0, dn[1] * k], col);
        }
        // 틀 안의 광고
        if i % 2 == 1 {
            let u = (u1 + u2) * 0.5;
            board(p, q.p(u, v - sg * 0.05), q.d(u), mul(right(q.d(u)), -sg), q.rail(u) + PLAT + 0.62, 1.35, 1.35, crate::fit::name_seed(&s.name).wrapping_add(i as u32 * 5));
        } else {
            bench(p, q.p((u1 + u2) * 0.5, v - sg * 0.32), q.d(u), q.rail(u) + PLAT);
        }
    }
}
/// 스크린도어 문짝 하나 (가운데가 원점, +x로 열린다): 쇠 테와 유리
pub fn leaf() -> (MeshBuf, MeshBuf, Vec<Word>) {
    let (mut p, mut g) = (Pen::new([0.0; 2], [1.0, 0.0]), Pen::new([0.0; 2], [1.0, 0.0]));
    (p.top, g.top) = (ROOF, ROOF);
    let s = c(PAINT, 44, 46, 50);
    for x in [0.024f32, 0.956] {
        p.cube([x, 0.0], [1.0, 0.0], 0.02, 0.024, 0.022, HEAD - 0.04, s);
    }
    p.cube([0.49, 0.0], [1.0, 0.0], 0.02, 0.44, 0.022, 0.13, c(STEEL, 1, 0, 0));
    p.cube([0.49, 0.0], [1.0, 0.0], HEAD - 0.09, 0.44, 0.022, 0.07, s);
    p.cube([0.070, 0.03], [1.0, 0.0], 0.95, 0.010, 0.008, 0.36, c(RUBBER, 30, 30, 32));
    // 발빠짐 주의 딱지: 문짝을 돌려 달아 어느 쪽이 승강장을 볼지 모르니 앞뒤에 다 붙인다
    let mut words = vec![];
    for k in [1.0f32, -1.0] {
        let z = 0.006 * k;
        let n = [0.0, 0.0, k];
        p.quad([[0.20, 1.42, z], [0.80, 1.42, z], [0.80, 1.58, z], [0.20, 1.58, z]], [[0.0; 2]; 4], n, c(PAINT, 58, 46, 48));
        let m = |x: f32| 0.5 + (x - 0.5) * k;
        let t = |x: f32, y: f32| [m(x), y, z + 0.002 * k];
        p.quad([t(0.235, 1.455), t(0.325, 1.455), t(0.28, 1.545), t(0.28, 1.545)], [[0.0; 2]; 4], n, c(PAINT, 236, 190, 40));
        for (text, y, h) in [("발빠짐 주의!", 1.515, 0.072), ("Watch your step", 1.452, 0.030)] {
            words.push(Word { at: [m(0.555), y, z + 0.003 * k], face: [0.0, k], text: text.into(), h, wide: 0.42, ink: [240, 200, 50] });
        }
    }
    g.wall([0.048, 0.0], [0.932, 0.0], [0.15; 2], [HEAD - 0.09; 2], 0.0, 0.0, [0.0, 1.0], c(GLASS, 1, 0, 0));
    (p.m, g.m, words)
}

/// 손에 든 전화기: 화면이 +z를 본다
pub fn phone() -> MeshBuf {
    let mut p = Pen::new([0.0; 2], [1.0, 0.0]);
    p.top = ROOF;
    p.cube([0.0, 0.0], [1.0, 0.0], -0.077, 0.037, 0.004, 0.154, c(PAINT, 24, 24, 27));
    p.quad([[-0.034, -0.073, 0.0045], [0.034, -0.073, 0.0045], [0.034, 0.073, 0.0045], [-0.034, 0.073, 0.0045]], [[0.0; 2]; 4], [0.0, 0.0, 1.0], c(LAMP, 116, 128, 142));
    p.m
}

/// 강 위를 지나는 토막이면 강철 다리의 칠 빛깔. 잠실철교의 파랑은 사진(lref/lo_105)에서 옮긴 색
fn steel(ground: &dyn Fn(f32, f32) -> f32, a: V2, b: V2) -> Option<[u8; 3]> {
    let near = len(sub(a, crate::roads::JAMSIL_RAIL)) < 640.0;
    (near && ground(a[0], a[1]).min(ground(b[0], b[1])) < 6.0).then_some([44, 108, 196])
}
/// 선로 한 토막 [s0, s1]: 레일, 바닥, 터널 벽이나 고가. far이면 거친 모양
pub fn way(net: &Metro, li: usize, ti: usize, s0: f64, s1: f64, ground: &dyn Fn(f32, f32) -> f32, far: bool) -> Option<Parts> {
    let l = &net.lines[li];
    let t = &l.tracks[ti];
    let mid = t.at((s0 + s1) * 0.5);
    let o = [mid[0] as f32, mid[2] as f32];
    let d0 = t.dir((s0 + s1) * 0.5);
    let (mut p, g) = (Pen::new(o, [d0[0] as f32, d0[1] as f32]), Pen::new(o, [1.0, 0.0]));
    let other = l.tracks.get(1 - ti.min(1)).filter(|_| l.tracks.len() > 1);
    let step = if far { 12.0 } else { 6.0 };
    let n = ((s1 - s0) / step).round().max(1.0) as i32;
    struct Rib {
        p: V2,
        y: f32,
        r: V2,
        d: V2,
        kind: u8,
        /// 옆 선로까지의 거리 (오른쪽이 +). 멀면 없다
        gap: Option<f32>,
        inside: bool,
        s: f32,
    }
    let ribs: Vec<Rib> = (0..=n).map(|i| {
        let s = s0 + (s1 - s0) * i as f64 / n as f64;
        let q = t.at(s);
        let d = t.dir(s);
        let (q2, d) = ([q[0] as f32, q[2] as f32], [d[0] as f32, d[1] as f32]);
        let gap = other.and_then(|o| o.beside(q2, q[1] as f32)).map(|v| dot(sub(v, q2), right(d))).filter(|g| g.abs() > 2.6 && g.abs() < 9.0);
        let away = |x: &Stop| { let v = (x.s - s).abs(); if t.round { v.min((t.total - v).abs()) } else { v } };
        let half = |x: &Stop| away(x) < l.cars as f64 * l.car as f64 * 0.5 + 2.0;
        Rib { p: q2, y: q[1] as f32, r: right(d), d, kind: t.kind_at(s), gap, inside: t.stops.iter().any(half), s: s as f32 }
    }).collect();
    for w in ribs.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let kind = a.kind.max(b.kind).min(if a.kind == b.kind { a.kind } else { a.kind.max(b.kind) });
        p.ang = a.d[1].atan2(a.d[0]);
        p.top = a.y + OVER;
        let strip = |p: &mut Pen, x: V2, y: V2, z: V2, k: V2, face: V3, col: [f32; 4]| {
            let v = [p.at(add(a.p, mul(a.r, x[0])), a.y + x[1]), p.at(add(b.p, mul(b.r, y[0])), b.y + y[1]), p.at(add(b.p, mul(b.r, z[0])), b.y + z[1]), p.at(add(a.p, mul(a.r, k[0])), a.y + k[1])];
            let w = len(sub(x, k));
            p.quad(v, [[a.s, 0.0], [b.s, 0.0], [b.s, w], [a.s, w]], face, col);
        };
        let same = |p: &mut Pen, x: V2, z: V2, face: V3, col: [f32; 4]| strip(p, x, x, z, z, face, col);
        let up = [0.0, 1.0, 0.0];
        let rt = [a.r[0], 0.0, a.r[1]];
        let lt = mul3(rt, -1.0);
        // 레일 두 줄
        if !far {
            for v in [-0.7535f32, 0.7535] {
                same(&mut p, [v - 0.036, 0.0], [v + 0.036, 0.0], up, c(RAIL, 1, 0, 0));
                same(&mut p, [v - 0.036, -0.16], [v - 0.036, 0.0], lt, c(RAIL, 0, 0, 0));
                same(&mut p, [v + 0.036, -0.16], [v + 0.036, 0.0], rt, c(RAIL, 0, 0, 0));
                same(&mut p, [v - 0.07, -0.155], [v + 0.07, -0.155], up, c(RAIL, 0, 0, 0));
            }
        }
        // 왼쪽, 오른쪽 끝: 옆 선로가 붙어 있으면 그 가운데까지만 맡는다
        let end = |sg: f32, q: &Rib, w: f32| if q.gap.is_some_and(|g| g * sg > 0.0) { (q.gap.unwrap() * 0.5, true) } else { (sg * w, false) };
        if kind == 2 {
            for sg in [-1.0f32, 1.0] {
                let ((va, ja), (vb, _)) = (end(sg, a, SIDE), end(sg, b, SIDE));
                strip(&mut p, [0.0, -0.17], [0.0, -0.17], [vb, -0.17], [va, -0.17], up, c(BED, 0, 0, 0));
                if a.inside && b.inside {
                    continue;
                }
                let face = if sg > 0.0 { lt } else { rt };
                strip(&mut p, [0.0, OVER], [0.0, OVER], [vb, OVER], [va, OVER], [0.0, -1.0, 0.0], c(CONC, 3, 0, 0));
                if !ja {
                    strip(&mut p, [va, -0.17], [vb, -0.17], [vb, OVER], [va, OVER], face, c(CONC, 4, 0, 0));
                    // 옆 통로와 난간, 전선
                    same(&mut p, [va, 0.80], [va - sg * 0.45, 0.80], up, c(CONC, 0, 0, 0));
                    same(&mut p, [va - sg * 0.45, -0.17], [va - sg * 0.45, 0.80], face, c(CONC, 0, 0, 0));
                    for (h, r) in [(2.55f32, 0.035f32), (2.75, 0.045), (2.95, 0.03), (1.75, 0.022)] {
                        let (x, y) = (p.at(add(a.p, mul(a.r, va - sg * 0.09)), a.y + h), p.at(add(b.p, mul(b.r, vb - sg * 0.09)), b.y + h));
                        if !far { p.m.tube(x, y, r, r, 5, c(RUBBER, 30, 30, 32), false); p.mark(); }
                    }
                }
            }
        } else if let Some(paint) = steel(ground, a.p, b.p).filter(|_| kind == 1) {
            // 강을 건너는 강철 거더 다리: 선로마다 I자 들보 둘, 옆은 발판과 가는 난간뿐이라 창밖이 트인다
            for sg in [-1.0f32, 1.0] {
                let ((va, ja), (vb, _)) = (end(sg, a, 3.05), end(sg, b, 3.05));
                strip(&mut p, [0.0, -0.17], [0.0, -0.17], [vb, -0.17], [va, -0.17], up, c(BED, 1, 0, 0));
                strip(&mut p, [0.0, -0.46], [0.0, -0.46], [vb, -0.46], [va, -0.46], [0.0, -1.0, 0.0], c(DECK, 0, 0, 0));
                let x = sg * 1.42;
                let face = if sg > 0.0 { rt } else { lt };
                let inn = mul3(face, -1.0);
                let col = tint(PAINT, paint);
                same(&mut p, [x + sg * 0.012, -2.30], [x + sg * 0.012, -0.50], face, col);
                if !far {
                    same(&mut p, [x - sg * 0.012, -2.30], [x - sg * 0.012, -0.50], inn, col);
                }
                for h in [-2.34f32, -0.50] {
                    same(&mut p, [x - 0.24, h], [x + 0.24, h], up, col);
                    same(&mut p, [x - 0.24, h - 0.04], [x + 0.24, h - 0.04], [0.0, -1.0, 0.0], col);
                    same(&mut p, [x + sg * 0.24, h - 0.04], [x + sg * 0.24, h], face, col);
                }
                let l = b.s - a.s;
                let at = |k: f32, v: f32, h: f32| { let q = add([lerp(a.p[0], b.p[0], k), lerp(a.p[1], b.p[1], k)], mul(a.r, v)); (q, lerp(a.y, b.y, k) + h) };
                if !far {
                    // 거더의 세로 덧살과 두 들보를 잇는 가로보
                    let m = (l / 1.5).round().max(1.0) as i32;
                    for i in 0..m {
                        let (q, y) = at(i as f32 / m as f32, x + sg * 0.12, -2.30);
                        p.cube(q, a.d, y, 0.012, 0.115, 1.80, col);
                        if i % 4 == 0 && sg > 0.0 {
                            let (q, y) = at(i as f32 / m as f32, 0.0, -1.55);
                            p.cube(q, a.d, y, 0.10, 1.42, 0.62, col);
                        }
                    }
                }
                if !ja {
                    let v = va;
                    same(&mut p, [v, -0.46], [v, -0.05], face, c(DECK, 2, 0, 0));
                    same(&mut p, [v - sg * 0.18, -0.05], [v, -0.05], up, c(DECK, 0, 0, 0));
                    same(&mut p, [v - sg * 0.18, -0.17], [v - sg * 0.18, -0.05], inn, c(DECK, 0, 0, 0));
                    if !(a.inside && b.inside) {
                        let grey = c(PAINT, 168, 172, 172);
                        for (h, r) in [(0.42f32, 0.019f32), (0.72, 0.019), (1.02, 0.026)] {
                            let ((q0, y0), (q1, y1)) = (at(0.0, v - sg * 0.09, h), at(1.0, v - sg * 0.09, h));
                            p.m.tube(p.at(q0, y0), p.at(q1, y1), r, r, if far { 3 } else { 5 }, grey, false);
                        }
                        let m = if far { 0 } else { (l / 2.0).round().max(1.0) as i32 };
                        for i in 0..m {
                            let (q, y) = at(i as f32 / m as f32, v - sg * 0.09, -0.05);
                            p.m.tube(p.at(q, y), p.at(q, y + 1.07), 0.028, 0.028, 5, grey, false);
                        }
                        p.mark();
                    }
                }
            }
        } else if kind == 1 && a.y - ground(a.p[0], a.p[1]) > 1.2 {
            for sg in [-1.0f32, 1.0] {
                let wide = if a.inside && b.inside { 2.0 } else { 2.75 };
                let ((va, ja), (vb, _)) = (end(sg, a, wide), end(sg, b, wide));
                strip(&mut p, [0.0, -0.17], [0.0, -0.17], [vb, -0.17], [va, -0.17], up, c(BED, 1, 0, 0));
                let (ga, gb) = (va * 0.74, vb * 0.74);
                strip(&mut p, [0.0, -2.05], [0.0, -2.05], [if ja { vb } else { gb * 0.8 }, -2.05], [if ja { va } else { ga * 0.8 }, -2.05], [0.0, -1.0, 0.0], c(DECK, 0, 0, 0));
                if !ja {
                    let face = if sg > 0.0 { rt } else { lt };
                    let inn = mul3(face, -1.0);
                    strip(&mut p, [ga * 0.8, -2.05], [gb * 0.8, -2.05], [gb, -0.62], [ga, -0.62], [face[0], -0.2, face[2]], c(DECK, 1, 0, 0));
                    strip(&mut p, [ga, -0.62], [gb, -0.62], [vb, -0.42], [va, -0.42], [0.0, -1.0, 0.0], c(DECK, 0, 0, 0));
                    if !(a.inside && b.inside) {
                        strip(&mut p, [va, -0.42], [vb, -0.42], [vb, 1.05], [va, 1.05], face, c(DECK, 2, 0, 0));
                        strip(&mut p, [va - sg * 0.16, -0.17], [vb - sg * 0.16, -0.17], [vb - sg * 0.16, 1.05], [va - sg * 0.16, 1.05], inn, c(DECK, 0, 0, 0));
                        strip(&mut p, [va, 1.05], [vb, 1.05], [vb - sg * 0.16, 1.05], [va - sg * 0.16, 1.05], up, c(DECK, 0, 0, 0));
                    } else {
                        strip(&mut p, [va, -0.62], [vb, -0.62], [vb, -0.17], [va, -0.17], face, c(DECK, 0, 0, 0));
                    }
                }
            }
        } else if !far {
            for sg in [-1.0f32, 1.0] {
                let ((va, _), (vb, _)) = (end(sg, a, 2.3), end(sg, b, 2.3));
                strip(&mut p, [0.0, -0.17], [0.0, -0.17], [vb, -0.17], [va, -0.17], up, c(BED, 2, 0, 0));
                strip(&mut p, [va, -0.17], [vb, -0.17], [vb + sg * 0.9, -0.9], [va + sg * 0.9, -0.9], if sg > 0.0 { [rt[0], 0.6, rt[2]] } else { [lt[0], 0.6, lt[2]] }, c(BED, 2, 0, 0));
            }
        }
    }
    // 전차선: 50 m마다 선 기둥과 팔, 그 사이로 처진 조가선과 곧은 전차선
    let first = (s0 / 50.0).ceil() as i64;
    let outer = |s: f64| {
        let (q, d) = (t.at(s), t.dir(s));
        let (q, y, d) = ([q[0] as f32, q[2] as f32], q[1] as f32, [d[0] as f32, d[1] as f32]);
        let gap = other.and_then(|o| o.beside(q, y)).map(|v| dot(sub(v, q), right(d))).filter(|g| g.abs() > 2.6 && g.abs() < 9.0);
        (q, y, d, if gap.is_some_and(|g| g > 0.0) { -1.0f32 } else { 1.0 })
    };
    let inside = |s: f64| ribs[(((s - s0) / (s1 - s0) * n as f64).round() as usize).min(n as usize)].inside;
    let open = |s: f64| s >= s0 && s <= s1 && t.kind_at(s) != 2;
    for k in first - 1..=(s1 / 50.0).floor() as i64 {
        let s = k as f64 * 50.0;
        if !far && s >= s0 && s < s1 && open(s) && !inside(s) {
            let (q, y, d, sg) = outer(s);
            let r = right(d);
            let v = sg * 2.66;
            let steel = c(PAINT, 128, 132, 130);
            let w = add(q, mul(r, v));
            p.cube(w, d, y - 0.4, 0.15, 0.015, 7.2, steel);
            for z in [-0.14f32, 0.14] {
                p.cube(add(w, mul(d, z)), d, y - 0.4, 0.013, 0.14, 7.2, steel);
            }
            let at = |v: f32, h: f32| p.at(add(q, mul(r, v)), y + h);
            let (a, b, e, g) = (at(v, 6.35), at(0.0, 6.12), at(v, 5.45), at(sg * 0.35, 5.52));
            for (a, b, r) in [(a, b, 0.024f32), (e, b, 0.024), (e, g, 0.020), (g, at(-sg * 0.12, 5.04), 0.012)] {
                p.m.tube(a, b, r, r, 6, steel, false);
            }
            for (a, b) in [(a, b), (e, g)] {
                let m = |k: f32| [lerp(a[0], b[0], k), lerp(a[1], b[1], k), lerp(a[2], b[2], k)];
                p.m.tube(m(0.06), m(0.20), 0.062, 0.062, 8, c(PAINT, 120, 66, 44), true);
            }
            p.mark();
        }
        // 멀리서는 기둥과 팔만: 한강 다리 위의 전차선 기둥 줄은 1 km 밖에서도 보인다
        if far && s >= s0 && s < s1 && open(s) && !inside(s) {
            let (q, y, d, sg) = outer(s);
            let r = right(d);
            let steel = c(PAINT, 128, 132, 130);
            p.cube(add(q, mul(r, sg * 2.66)), d, y - 0.4, 0.17, 0.17, 7.2, steel);
            p.m.tube(p.at(add(q, mul(r, sg * 2.66)), y + 6.3), p.at(q, y + 6.1), 0.05, 0.05, 4, steel, false);
            p.mark();
        }
        // 줄 한 칸을 여덟 토막으로 나눠 그린다
        for i in 0..8 {
            let f = |i: i32| s + 50.0 * i as f64 / 8.0;
            let (u0, u1) = (f(i), f(i + 1));
            if far || !(u0 >= s0 && u0 < s1 && open(u0) && open(u1.min(s1))) {
                continue;
            }
            let pt = |u: f64, i: i32, top: bool| {
                let q = t.at(u);
                let x = i as f32 / 8.0 * 2.0 - 1.0;
                p.at([q[0] as f32, q[2] as f32], q[1] as f32 + if top { 5.30 + 0.82 * x * x } else { 5.04 })
            };
            let (a, b, e, g) = (pt(u0, i, true), pt(u1, i + 1, true), pt(u0, i, false), pt(u1, i + 1, false));
            let wire = c(RUBBER, 46, 40, 36);
            p.m.tube(a, b, 0.011, 0.011, 4, wire, false);
            p.m.tube(e, g, 0.010, 0.010, 4, wire, false);
            if i > 0 {
                p.m.tube(a, e, 0.005, 0.005, 3, wire, false);
            }
        }
        p.mark();
    }
    // 고가 기둥: 두 선로 가운데에 30 m마다
    let first = (s0 / 30.0).ceil() as i64;
    for k in first..=(s1 / 30.0).floor() as i64 {
        let s = k as f64 * 30.0;
        if s >= s1 || t.kind_at(s) != 1 {
            continue;
        }
        let q = t.at(s);
        let d = t.dir(s);
        let (q2, d) = ([q[0] as f32, q[2] as f32], [d[0] as f32, d[1] as f32]);
        let gap = other.and_then(|o| o.beside(q2, q[1] as f32)).map(|v| dot(sub(v, q2), right(d))).filter(|g| g.abs() > 2.6 && g.abs() < 9.0);
        if gap.is_some() && ti == 1 {
            continue;
        }
        let ctr = add(q2, mul(right(d), gap.unwrap_or(0.0) * 0.5));
        let gy = ground(ctr[0], ctr[1]);
        let y = q[1] as f32 - if steel(ground, q2, q2).is_some() { 2.38 } else { 2.05 };
        if y - gy < 2.2 {
            continue;
        }
        let w = gap.map_or(1.7, |g| g.abs() * 0.5 + 1.5);
        let col = c(DECK, 3, 0, 0);
        p.m.tube(p.at(ctr, gy - 1.0), p.at(ctr, y - 1.35), 1.05, 0.95, if far { 8 } else { 20 }, col, false);
        // 위로 벌어지는 머리
        for (hx, h0, h1) in [(w * 0.72, -1.45f32, -0.75f32), (w, -0.75, 0.0)] {
            p.m.block2(p.at(ctr, y + h0), right(d), hx, 0.95, h1 - h0, col, col, true);
        }
        p.mark();
    }
    p.mark();
    (!p.m.idx.is_empty()).then(|| Parts { solid: p.m, floor: MeshBuf::default(), glass: g.m, words: vec![], tvs: vec![], o })
}
