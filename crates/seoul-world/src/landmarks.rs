//! 직접 만든 랜드마크와 큰 다리의 상부 구조.
//! 좌표는 랜드마크 중심의 땅(다리는 첫 점의 x·z, 높이 0)을 원점으로 한다.
//! `solid`는 건물 재질(창, 유리, 기와, 돌), `prop`은 색을 그대로 쓰는 재질로 그린다.
//! prop의 uv는 [1000 + 빛 색조, 밤 조명 밝기]다.
use crate::{city::code, data::Landmark, mesh::*, util::*};
use std::f32::consts::{PI, TAU};

#[derive(Default)]
pub struct Shape {
    pub solid: MeshBuf,
    pub prop: MeshBuf,
}
type C4 = [f32; 4];
const RED: C4 = [0.30, 0.045, 0.025, 0.0];
const GREEN: C4 = [0.035, 0.16, 0.13, 0.0];
const STONE: C4 = [0.46, 0.44, 0.40, 0.0];
const WHITE: C4 = [0.74, 0.74, 0.72, 0.0];
const STEEL: C4 = [0.60, 0.62, 0.64, 0.8];

struct Frame {
    d: V2,
    r: V2,
}
impl Frame {
    /// a: 긴 축, b: 오른쪽, y: 높이
    fn p(&self, a: f32, b: f32, y: f32) -> V3 {
        [self.d[0] * a + self.r[0] * b, y, self.d[1] * a + self.r[1] * b]
    }
    fn dir(&self, a: f32, b: f32, y: f32) -> V3 {
        self.p(a, b, y)
    }
}
fn d3(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// 바깥 방향을 알려 주면 앞면이 그쪽을 보도록 놓는 사각형.
fn face(m: &mut MeshBuf, p: [V3; 4], out: V3, uv: [V2; 4], c: C4) {
    let mut n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
    if n[0].abs() + n[1].abs() + n[2].abs() < 1e-7 {
        n = cross3(sub3(p[2], p[0]), sub3(p[3], p[0]));
    }
    if d3(n, out) >= 0.0 { m.quad(p, uv, c) } else { m.quad([p[0], p[3], p[2], p[1]], [uv[0], uv[3], uv[2], uv[1]], c) }
}
/// u, v ∈ [0,1] 격자로 만든 매끈한 곡면.
fn surf(m: &mut MeshBuf, nu: usize, nv: usize, f: impl Fn(f32, f32) -> V3, uv: impl Fn(f32, f32) -> V2, out: impl Fn(f32, f32) -> V3, c: C4) {
    let e = 1e-3;
    let nrm = |u: f32, v: f32| {
        let du = sub3(f((u + e).min(1.0), v), f((u - e).max(0.0), v));
        let dv = sub3(f(u, (v + e).min(1.0)), f(u, (v - e).max(0.0)));
        let n = norm3(cross3(du, dv));
        if d3(n, out(u, v)) < 0.0 { [-n[0], -n[1], -n[2]] } else { n }
    };
    let b = m.pos.len() as u32;
    for j in 0..=nv {
        for i in 0..=nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            m.v(f(u, v), nrm(u, v), uv(u, v), c);
        }
    }
    let w = nu as u32 + 1;
    for j in 0..nv as u32 {
        for i in 0..nu as u32 {
            let q = [b + j * w + i, b + j * w + i + 1, b + (j + 1) * w + i + 1, b + (j + 1) * w + i];
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let p = t.map(|k| m.pos[k as usize]);
                let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
                if d3(n, n) < 1e-10 {
                    continue;
                }
                let v = m.nor[t[0] as usize];
                if d3(n, v) >= 0.0 { m.idx.extend(t) } else { m.idx.extend([t[0], t[2], t[1]]) }
            }
        }
    }
}
/// 기준 높이별 단면을 이어 올린 탑. 단면은 0~1을 한 바퀴로 하는 함수.
fn tower(m: &mut MeshBuf, y0: f32, y1: f32, nv: usize, sides: usize, per: usize, sec: impl Fn(f32, f32) -> V3, kind: u8, seed: u8, h: f32) {
    for s in 0..sides {
        let q = |u: f32| (s as f32 + u) / sides as f32;
        let mut l = 0.0;
        for i in 0..per {
            let (a, b) = (sec(q(i as f32 / per as f32), y0), sec(q((i + 1) as f32 / per as f32), y0));
            l += (a[0] - b[0]).hypot(a[2] - b[2]);
        }
        surf(m, per, nv, |u, v| sec(q(u), lerp(y0, y1, v)), |u, v| [(u - 0.5) * l, lerp(y0, y1, v)], |u, _| { let p = sec(q(u), y0); [p[0], 0.0, p[2]] }, code(kind, 0, seed, h, l));
    }
}
fn cap(m: &mut MeshBuf, ring: &[V3], c: C4) {
    let mut p: Vec<V2> = ring.iter().map(|p| [p[0], p[2]]).collect();
    p.dedup_by(|a, b| len(sub(*a, *b)) < 0.01);
    let y = ring[0][1];
    m.polygon(&[p], |_| y, c);
}
/// 둥근 회전체: (반지름, 높이) 목록.
fn lathe(m: &mut MeshBuf, c: V3, prof: &[(f32, f32)], n: usize, col: C4) {
    for w in prof.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        let slope = norm([y1 - y0, r0 - r1]);
        let b = m.pos.len() as u32;
        for i in 0..=n {
            let (s, k) = (i as f32 / n as f32 * TAU).sin_cos();
            let nr = [k * slope[0], slope[1], s * slope[0]];
            m.v([c[0] + k * r0, c[1] + y0, c[2] + s * r0], nr, [0.0; 2], col);
            m.v([c[0] + k * r1, c[1] + y1, c[2] + s * r1], nr, [0.0; 2], col);
        }
        for i in 0..n as u32 {
            let k = b + i * 2;
            for t in [[k, k + 1, k + 3], [k, k + 3, k + 2]] {
                let p = t.map(|k| m.pos[k as usize]);
                let g = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
                if d3(g, g) < 1e-9 {
                    continue;
                }
                if d3(g, m.nor[t[0] as usize]) >= 0.0 { m.idx.extend(t) } else { m.idx.extend([t[0], t[2], t[1]]) }
            }
        }
    }
}
fn lit(m: &mut MeshBuf, from: usize, tone: f32, lum: f32) {
    for u in &mut m.uv[from..] {
        *u = [1000.0 + tone, lum];
    }
}

/// 네모난 랜드마크의 축과 반길이: 첫 변 방향이 긴 축이 되게 맞춘다.
fn frame(l: &Landmark) -> (Frame, f32, f32) {
    if l.rect.len() < 4 {
        return (Frame { d: [1.0, 0.0], r: [0.0, 1.0] }, 20.0, 20.0);
    }
    let (e0, e1) = (sub(l.rect[1], l.rect[0]), sub(l.rect[2], l.rect[1]));
    let (a, b) = if len(e0) >= len(e1) { (e0, e1) } else { (e1, e0) };
    let d = norm(a);
    (Frame { d, r: right(d) }, len(a) * 0.5, len(b) * 0.5)
}

pub fn build(l: &Landmark) -> Shape {
    let mut s = Shape::default();
    let (f, hx, hz) = frame(l);
    match l.id {
        1 => gold(&mut s, &f),
        2 => assembly(&mut s, &f, hx, hz),
        3 => parc(&mut s, &f, hx, hz, 318.0),
        4 => parc(&mut s, &f, hx, hz, 252.0),
        6 => nseoul(&mut s),
        7 => lotte(&mut s),
        8 => ddp(&mut s, &f),
        9 => hall(&mut s, &f, hx, hz),
        10 => gate(&mut s, &f, hx, hz, 3),
        11 => gate(&mut s, &f, hx, hz, 1),
        12 => gate(&mut s, &f, hx * 0.62, hz * 0.52, 1),
        14 => stadium(&mut s, true),
        15 => stadium(&mut s, false),
        _ => {}
    }
    for u in &mut s.prop.uv {
        if u[0] < 900.0 {
            *u = [1000.5, 0.0];
        }
    }
    s
}

/// 63빌딩: 밑이 넓게 퍼지는 금빛 유리 탑.
fn gold(s: &mut Shape, f: &Frame) {
    let depth = |y: f32| 15.0 + 13.0 * (-y / 26.0).exp();
    let wide = |y: f32| 29.0 + 2.0 * (-y / 30.0).exp();
    let sec = |u: f32, y: f32| {
        let (hx, hz) = (wide(y), depth(y));
        let k = u * 4.0;
        let t = (k.fract() - 0.5) * 2.0;
        match k as i32 & 3 {
            0 => f.p(t * hx, hz, y),
            1 => f.p(hx, -t * hz, y),
            2 => f.p(-t * hx, -hz, y),
            _ => f.p(-hx, t * hz, y),
        }
    };
    tower(&mut s.solid, -3.0, 246.0, 40, 4, 2, sec, 14, 90, 246.0);
    let top: Vec<V3> = (0..4).map(|i| sec(i as f32 / 4.0, 246.0)).collect();
    cap(&mut s.solid, &top, code(12, 3, 60, 249.0, 30.0));
    for k in [-1.0, 1.0] {
        s.solid.block([f.p(0.0, k * 14.6, 0.0)[0], 246.0, f.p(0.0, k * 14.6, 0.0)[2]], f.d, 29.0, 0.4, 3.0, code(14, 2, 90, 249.0, 58.0));
        s.solid.block([f.p(k * 28.6, 0.0, 0.0)[0], 246.0, f.p(k * 28.6, 0.0, 0.0)[2]], f.d, 0.4, 15.0, 3.0, code(14, 2, 90, 249.0, 30.0));
    }
    let a = s.prop.pos.len();
    for x in [-14.0, 0.0, 14.0] {
        let p = f.p(x, 0.0, 246.0);
        s.prop.tube(p, [p[0], 262.0 + x * 0.2, p[2]], 0.35, 0.12, 6, STEEL, false);
        s.prop.block(p, f.d, 4.0, 4.0, 3.6, [0.30, 0.30, 0.31, 0.0]);
    }
    lit(&mut s.prop, a, 0.4, 1.0);
}

/// 국회의사당: 높은 기둥 24개와 푸른 돔.
fn assembly(s: &mut Shape, f: &Frame, hx: f32, hz: f32) {
    let (bx, bz) = (hx.min(61.0), hz.min(44.0));
    let a = s.prop.pos.len();
    for (i, k) in [(0, 13.0f32), (1, 9.0), (2, 5.0)] {
        let i = i as f32;
        s.prop.block(f.p(0.0, 0.0, -2.0 + i * 1.3), f.d, bx + k, bz + k, 3.3, STONE);
    }
    s.solid.block2(f.p(0.0, 0.0, 3.9), f.d, bx - 6.0, bz - 6.0, 21.0, code(19, 0, 60, 21.0, 100.0), code(5, 3, 60, 21.0, 40.0), false);
    s.prop.block2(f.p(0.0, 0.0, 24.6), f.d, bx + 1.5, bz + 1.5, 3.4, [0.52, 0.50, 0.46, 0.0], [0.42, 0.42, 0.40, 0.0], true);
    s.prop.block2(f.p(0.0, 0.0, 28.0), f.d, bx - 4.0, bz - 4.0, 1.6, STONE, [0.42, 0.42, 0.40, 0.0], false);
    let col = |s: &mut Shape, x: f32, z: f32| s.prop.tube(f.p(x, z, 3.9), f.p(x, z, 24.7), 1.05, 0.95, 8, [0.58, 0.56, 0.52, 0.0], false);
    for i in 0..8 {
        let x = (i as f32 / 7.0 * 2.0 - 1.0) * (bx - 0.6);
        col(s, x, bz - 0.6);
        col(s, x, -(bz - 0.6));
    }
    for i in 1..5 {
        let z = (i as f32 / 5.0 * 2.0 - 1.0) * (bz - 0.6);
        col(s, bx - 0.6, z);
        col(s, -(bx - 0.6), z);
    }
    lit(&mut s.prop, a, 0.35, 11.0);
    let a = s.prop.pos.len();
    lathe(&mut s.prop, [0.0; 3], &[(33.0, 29.0), (33.0, 34.0), (34.2, 34.2), (34.2, 35.4), (31.8, 35.6)], 48, [0.52, 0.51, 0.48, 0.0]);
    lit(&mut s.prop, a, 0.35, 8.0);
    let a = s.prop.pos.len();
    let dome: Vec<(f32, f32)> = (0..=12).map(|i| { let t = i as f32 / 12.0 * PI * 0.5; (31.8 * t.cos(), 35.6 + 17.5 * t.sin()) }).collect();
    lathe(&mut s.prop, [0.0; 3], &dome, 48, [0.13, 0.30, 0.27, 0.25]);
    lit(&mut s.prop, a, 0.75, 16.0);
}

/// 파크원·NH금융타워: 모서리마다 붉은 기둥이 선 검은 유리 탑.
fn parc(s: &mut Shape, f: &Frame, hx: f32, hz: f32, h: f32) {
    let (x, z) = (hx - 3.4, hz - 3.4);
    let cut = 5.0;
    let ring = [[-x + cut, z], [x - cut, z], [x, z - cut], [x, -z + cut], [x - cut, -z], [-x + cut, -z], [-x, -z + cut], [-x, z - cut]];
    for i in 0..8 {
        let (a, b) = (ring[i], ring[(i + 1) % 8]);
        let l = len(sub(b, a));
        let m = mul(add(a, b), 0.5);
        face(&mut s.solid, [f.p(a[0], a[1], -3.0), f.p(b[0], b[1], -3.0), f.p(b[0], b[1], h), f.p(a[0], a[1], h)], f.dir(m[0], m[1], 0.0), [[-l / 2.0, -3.0], [l / 2.0, -3.0], [l / 2.0, h], [-l / 2.0, h]], code(15, 0, 150, h, l));
    }
    let top: Vec<V3> = ring.iter().map(|p| f.p(p[0], p[1], h - 2.5)).collect();
    cap(&mut s.solid, &top, code(12, 3, 60, h, 30.0));
    let a = s.prop.pos.len();
    let red = [0.42, 0.055, 0.045, 0.15];
    // 네 모서리에 두 개씩, 여덟 개의 기둥
    for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        for (px, pz) in [(sx * (x - cut + 0.6), sz * (z + 0.9)), (sx * (x + 0.9), sz * (z - cut + 0.6))] {
            s.prop.block(f.p(px, pz, -3.0), f.d, 1.35, 1.35, h + 9.0, red);
        }
    }
    // 꼭대기의 붉은 테
    for k in [-1.0, 1.0] {
        s.prop.block2(f.p(0.0, k * (z + 0.9), h + 3.4), f.d, x - 3.0, 1.0, 2.2, red, red, true);
        s.prop.block2(f.p(k * (x + 0.9), 0.0, h + 3.4), f.d, 1.0, z - 3.0, 2.2, red, red, true);
    }
    lit(&mut s.prop, a, 0.3, 9.0);
    s.prop.block(f.p(0.0, 0.0, h - 2.5), f.d, x * 0.5, z * 0.5, 7.0, [0.25, 0.26, 0.27, 0.2]);
}

/// N서울타워
fn nseoul(s: &mut Shape) {
    let o = [0.0; 3];
    let m = &mut s.prop;
    let conc = [0.60, 0.59, 0.56, 0.0];
    lathe(m, o, &[(21.0, -4.0), (21.0, 5.5), (22.0, 5.6), (22.0, 6.6), (0.0, 6.8)], 40, [0.55, 0.54, 0.50, 0.0]);
    lathe(m, o, &[(14.0, 6.6), (14.0, 12.0), (15.0, 12.2), (0.0, 12.6)], 32, [0.20, 0.23, 0.25, 0.7]);
    lathe(m, o, &[(8.2, 12.0), (6.2, 40.0), (5.6, 96.0)], 28, conc);
    lit(m, 0, 0.5, 7.0);
    let a = m.pos.len();
    // 전망대: 유리 띠와 흰 띠가 번갈아 놓인다
    let g = [0.05, 0.075, 0.09, 0.85];
    lathe(m, o, &[(5.6, 96.0), (13.0, 101.5)], 40, WHITE);
    lathe(m, o, &[(13.0, 101.5), (14.6, 105.5)], 40, g);
    lathe(m, o, &[(14.6, 105.5), (15.6, 105.9), (15.6, 107.4)], 40, WHITE);
    lathe(m, o, &[(15.6, 107.4), (16.0, 111.6)], 40, g);
    lathe(m, o, &[(16.0, 111.6), (17.0, 112.0), (17.0, 113.4)], 40, WHITE);
    lathe(m, o, &[(17.0, 113.4), (17.0, 117.6)], 40, g);
    lathe(m, o, &[(17.0, 117.6), (17.2, 118.0), (16.6, 119.4)], 40, WHITE);
    lathe(m, o, &[(15.2, 119.4), (14.6, 123.4)], 40, g);
    lathe(m, o, &[(16.6, 119.4), (15.2, 119.4)], 40, WHITE);
    lathe(m, o, &[(14.6, 123.4), (14.9, 123.8), (13.0, 125.4), (8.0, 127.0), (6.4, 131.0), (6.4, 136.0), (0.0, 136.6)], 40, WHITE);
    lit(m, a, 0.85, 26.0);
    // 철탑: 흰색과 주황색 마디
    let a = m.pos.len();
    let mut y = 136.0;
    let mut r = 2.6f32;
    let orange = [0.62, 0.10, 0.02, 0.2];
    for i in 0..11 {
        let h = [8.0, 8.0, 8.0, 8.0, 9.0, 9.0, 9.0, 10.0, 10.0, 10.0, 11.0][i];
        let r1 = (r - if i < 5 { 0.24 } else { 0.18 }).max(0.16);
        lathe(m, o, &[(r, y), (r1, y + h)], 10, if i % 2 == 0 { orange } else { WHITE });
        if i == 4 || i == 7 {
            lathe(m, o, &[(r1, y + h), (r1 + 1.6, y + h + 0.3), (r1 + 1.6, y + h + 0.9), (r1, y + h + 1.1)], 12, WHITE);
        }
        y += h;
        r = r1;
    }
    lit(m, a, 0.4, 14.0);
}

fn lotte_section(u: f32, y: f32) -> V3 {
    let d = norm([1.0, 0.32]);
    let f = Frame { d, r: right(d) };
    let t = (y / 555.0).clamp(0.0, 1.0);
    // 모서리가 둥근 네모
    let (sn, cs) = ((u - 0.125) * TAU).sin_cos();
    let e = lerp(4.6, 2.7, t);
    let k = 36.0 * (1.0 - 0.60 * t.powf(1.55)) / (cs.abs().powf(e) + sn.abs().powf(e)).powf(1.0 / e);
    f.p(cs * k, sn * k, y)
}
/// 롯데월드타워: 위로 갈수록 오므라들고 꼭대기가 둘로 갈라진다.
fn lotte(s: &mut Shape) {
    let sec = lotte_section;
    tower(&mut s.solid, -3.0, 500.0, 60, 4, 14, sec, 16, 120, 500.0);
    // 지붕 정원과 갈라진 꼭대기
    let ring: Vec<V3> = (0..56).map(|i| sec(i as f32 / 56.0, 498.0)).collect();
    cap(&mut s.solid, &ring, code(12, 3, 60, 500.0, 30.0));
    for side in [0.0, 0.5] {
        let top = |u: f32| 555.0 - 34.0 * ((u - 0.5).abs() * 2.0).powf(2.2);
        let q = |u: f32| side + 0.045 + u * 0.41;
        for inner in [1.0f32, 0.93] {
            surf(&mut s.solid, 24, 10, |u, v| { let p = sec(q(u) + 0.125, lerp(499.0, top(u), v)); [p[0] * inner, p[1], p[2] * inner] }, |u, v| [(u - 0.5) * 38.0, 440.0 + v * 55.0], |u, _| { let p = sec(q(u) + 0.125, 500.0); [p[0] * (inner - 0.96), 0.0, p[2] * (inner - 0.96)] }, code(16, 0, 120, 500.0, 38.0));
        }
        let a = s.prop.pos.len();
        for i in 0..24 {
            let (u0, u1) = (i as f32 / 24.0, (i + 1) as f32 / 24.0);
            let (p, r) = (sec(q(u0) + 0.125, top(u0)), sec(q(u1) + 0.125, top(u1)));
            let k = |p: V3| [p[0] * 0.965, p[1], p[2] * 0.965];
            s.prop.tube(k(p), k(r), 0.75, 0.75, 6, WHITE, false);
        }
        lit(&mut s.prop, a, 0.9, 60.0);
    }
    // 세로로 흐르는 두 줄기 이음매
    for side in [0.0f32, 0.5] {
        let a = s.prop.pos.len();
        let mut last: Option<V3> = None;
        for i in 0..=50 {
            let p = sec(side + 0.125, i as f32 * 10.0);
            let p = [p[0] * 1.004, p[1], p[2] * 1.004];
            if let Some(q) = last {
                s.prop.tube(q, p, 0.7, 0.7, 5, [0.75, 0.77, 0.78, 0.5], false);
            }
            last = Some(p);
        }
        lit(&mut s.prop, a, 0.9, 38.0);
    }
}

/// 동대문디자인플라자: 굽이치는 은빛 덩어리.
pub fn ddp_path(t: f32) -> (V2, f32, f32) {
    // 중심선(랜드마크 축 기준), 반너비, 높이
    let a = lerp(-1.25, 1.15, t);
    let p = [118.0 * (a * 0.92).sin(), 62.0 * (1.0 - (a * 1.05).cos()) - 26.0];
    let w = 16.0 + 20.0 * (t * PI).sin().max(0.0).powf(0.6) + 5.0 * (t * 9.0).sin();
    let h = 9.0 + 17.0 * smoothstep(0.0, 0.35, t) * (1.0 - 0.55 * smoothstep(0.62, 1.0, t)) + 1.6 * (t * 11.0).sin();
    (p, w, h)
}
fn ddp(s: &mut Shape, f: &Frame) {
    let at = |t: f32, k: f32| {
        // k: 0~1, 한쪽 땅에서 다른 쪽 땅까지. 밑이 안으로 말려 들어간다
        let (c, w, h) = ddp_path(t);
        let e = 0.01;
        let g = norm(sub(ddp_path((t + e).min(1.0)).0, ddp_path((t - e).max(0.0)).0));
        let n = right(g);
        let end = (1.0 - (2.0 * t - 1.0).abs().powf(7.0)).max(0.0).sqrt();
        let a = lerp(-0.16, 1.16, k) * PI;
        let (sn, cs) = a.sin_cos();
        let x = cs.signum() * cs.abs().powf(0.62) * w * end;
        let y = (sn.signum() * sn.abs().powf(0.7) * h * 0.82 + h * 0.18).max(-1.0) * (0.25 + 0.75 * end);
        f.p(c[0] + n[0] * x, c[1] + n[1] * x, y)
    };
    surf(&mut s.solid, 72, 30, at, |t, k| [t * 280.0, k * 80.0], |t, k| { let c = f.p(ddp_path(t).0[0], ddp_path(t).0[1], 2.0); sub3(at(t, k), c) }, code(17, 2, 128, 30.0, 60.0));
}

/// 우진각·팔작 기와지붕. 처마 끝이 살짝 들린다.
#[allow(clippy::too_many_arguments)]
fn roof(s: &mut Shape, f: &Frame, hx: f32, hz: f32, y: f32, rise: f32, lift: f32, gable: bool, top: f32) {
    let ridge = hx - hz * if gable { 0.55 } else if hx - hz < 0.1 { 0.97 } else { 0.86 };
    let s0 = if gable { 0.55 } else { 1.0 };
    // top<1 이면 윗부분이 잘린 아래층 지붕
    let prof = |v: f32| rise * (0.55 * v + 0.45 * v.powf(1.9));
    let up = |t: f32, v: f32| lift * t.abs().powf(3.4) * (1.0 - v).powi(2);
    let xe = |v: f32| lerp(hx, ridge, (v / s0).min(1.0));
    let tile = code(9, 3, 40, 12.0, 2.0);
    let und = [0.05, 0.13, 0.10, 0.0];
    for k in [-1.0, 1.0f32] {
        let front = |u: f32, v: f32| { let (t, v) = (u * 2.0 - 1.0, v * top); f.p(xe(v) * t, k * hz * (1.0 - v) + k * up(t, v) * 0.35, y + prof(v) + up(t, v)) };
        surf(&mut s.solid, 28, 8, front, |u, v| [(u * 2.0 - 1.0) * hx, v * top * hz * 1.25], |_, _| f.dir(0.0, k * 0.4, 1.0), tile);
        surf(&mut s.prop, 28, 2, |u, v| { let p = front(u, v * 0.42); [p[0], p[1] - 0.42 - v * 0.25, p[2]] }, |_, _| [0.0; 2], |_, _| [0.0, -1.0, 0.0], und);
        let e = top.min(s0);
        let side = |u: f32, v: f32| { let (t, v) = (u * 2.0 - 1.0, v * e); f.p(k * xe(v) + k * up(t, v) * 0.35, hz * (1.0 - v) * t, y + prof(v) + up(t, v)) };
        surf(&mut s.solid, 16, 8, side, |u, v| [(u * 2.0 - 1.0) * hz, v * e * hz * 1.25], |_, _| f.dir(k * 0.4, 0.0, 1.0), tile);
        surf(&mut s.prop, 16, 2, |u, v| { let p = side(u, v * 0.42); [p[0], p[1] - 0.42 - v * 0.25, p[2]] }, |_, _| [0.0; 2], |_, _| [0.0, -1.0, 0.0], und);
        if gable && top > 0.99 {
            let g = |t: f32| f.p(k * (ridge - 0.5), hz * (1.0 - s0) * t, y + prof(s0));
            face(&mut s.prop, [g(-1.0), g(1.0), f.p(k * (ridge - 0.5), 0.0, y + rise), f.p(k * (ridge - 0.5), 0.0, y + rise)], f.dir(k, 0.0, 0.0), [[0.0; 2]; 4], RED);
        }
        // 추녀마루와 내림마루
        let lime = [0.50, 0.50, 0.47, 0.0];
        for j in [-1.0, 1.0f32] {
            let n = 6;
            for i in 0..n {
                let p = |i: i32| { let v = i as f32 / n as f32 * e; let q = f.p(j * (xe(v) + up(1.0, v) * 0.35), k * (hz * (1.0 - v) + up(1.0, v) * 0.35), y + prof(v) + up(1.0, v) + 0.18); q };
                s.prop.tube(p(i), p(i + 1), 0.30, 0.30, 6, lime, true);
            }
            if gable && top > 0.99 {
                s.prop.tube(f.p(j * ridge, k * hz * (1.0 - s0), y + prof(s0) + 0.2), f.p(j * ridge, 0.0, y + rise + 0.3), 0.30, 0.30, 6, lime, true);
            }
        }
        // 처마 끝 서까래 띠
        for i in 0..28 {
            let q = |i: i32| { let p = front(i as f32 / 28.0, 0.0); [p[0], p[1] - 0.22, p[2]] };
            s.prop.tube(q(i), q(i + 1), 0.2, 0.2, 4, [0.10, 0.22, 0.16, 0.0], false);
        }
    }
    if top > 0.99 && ridge > 1.5 {
        let p = f.p(0.0, 0.0, y + rise - 0.1);
        s.prop.block(p, f.d, ridge + 0.4, 0.34, 1.0, [0.52, 0.52, 0.49, 0.0]);
        for k in [-1.0, 1.0] {
            s.prop.block(f.p(k * (ridge + 0.1), 0.0, y + rise), f.d, 0.7, 0.42, 1.9, [0.12, 0.12, 0.13, 0.0]);
        }
    }
}
/// 기둥과 문살, 단청 띠로 된 한 층.
fn bays(s: &mut Shape, f: &Frame, hx: f32, hz: f32, y: f32, h: f32, nx: i32, nz: i32, open: bool) {
    let r = 0.34;
    for i in 0..=nx {
        for k in [-1.0, 1.0] {
            let x = lerp(-hx, hx, i as f32 / nx as f32);
            s.prop.tube(f.p(x, k * hz, y), f.p(x, k * hz, y + h), r, r * 0.92, 8, RED, false);
        }
    }
    for i in 1..nz {
        for k in [-1.0, 1.0] {
            let z = lerp(-hz, hz, i as f32 / nz as f32);
            s.prop.tube(f.p(k * hx, z, y), f.p(k * hx, z, y + h), r, r * 0.92, 8, RED, false);
        }
    }
    let q = if open { 0.42 } else { 0.72 };
    let lattice = if open { RED } else { [0.05, 0.15, 0.11, 0.0] };
    s.prop.block(f.p(0.0, 0.0, y), f.d, hx - 0.12, hz - 0.12, h * q, lattice);
    // 창방·평방과 공포: 초록, 붉은 띠, 파랑이 겹친 단청
    for (a, b, o, c) in [(0.70, 0.80, 0.10, GREEN), (0.80, 0.85, 0.22, [0.34, 0.07, 0.03, 0.0]), (0.85, 0.96, 0.42, [0.03, 0.10, 0.20, 0.0]), (0.96, 1.06, 0.85, GREEN)] {
        s.prop.block2(f.p(0.0, 0.0, y + h * a), f.d, hx + o, hz + o, h * (b - a), c, c, true);
    }
    // 살대
    if !open {
        let n = (hx * 2.0 / 0.9) as i32;
        for i in 0..=n {
            for k in [-1.0, 1.0] {
                s.prop.block(f.p(lerp(-hx, hx, i as f32 / n as f32), k * (hz - 0.08), y), f.d, 0.05, 0.08, h * 0.70, [0.09, 0.24, 0.17, 0.0]);
            }
        }
    }
}
/// 홍예문이 뚫린 돌 축대.
fn stone(s: &mut Shape, f: &Frame, hx: f32, hz: f32, h: f32, arches: &[(f32, f32, f32)]) {
    let c = code(18, 2, 100, h, hx);
    let mut ring: Vec<V2> = vec![[-hx, -1.5], [-hx, h], [hx, h], [hx, -1.5]];
    let mut v = arches.to_vec();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (x, w, t) in &v {
        ring.push([x + w, -1.5]);
        for i in 0..=12 {
            let a = i as f32 / 12.0 * PI;
            ring.push([x + w * a.cos(), t - w + w * a.sin()]);
        }
        ring.push([x - w, -1.5]);
        // 문 안쪽 벽과 둥근 천장
        let arc = |u: f32| if u < 0.2 { [x + w, lerp(-1.5, t - w, u / 0.2)] } else if u > 0.8 { [x - w, lerp(t - w, -1.5, (u - 0.8) / 0.2)] } else { let a = (u - 0.2) / 0.6 * PI; [x + w * a.cos(), t - w + w * a.sin()] };
        surf(&mut s.solid, 30, 1, |u, k| f.p(arc(u)[0], lerp(-hz, hz, k), arc(u)[1]), |u, k| [k * hz * 2.0, u * 12.0], |u, _| { let p = arc(u); f.dir(x - p[0], 0.0, t - w - p[1] + 0.01) }, c);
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
    // 여장(낮은 담)
    let c2 = code(18, 2, 60, 1.4, hx);
    for k in [-1.0, 1.0] {
        s.solid.block(f.p(0.0, k * (hz - 0.35), h), f.d, hx, 0.35, 1.3, c2);
        s.solid.block(f.p(k * (hx - 0.35), 0.0, h), f.d, 0.35, hz - 0.7, 1.3, c2);
    }
}
/// 기념비전: 네 면이 트인 한 칸 전각. 사모지붕에 절병통을 얹고 안에 비석이 선다.
pub fn pavilion() -> Shape {
    let mut s = Shape::default();
    let f = Frame { d: [1.0, 0.0], r: [0.0, 1.0] };
    let h = 3.9;
    for i in 0..4 {
        for j in 0..4 {
            if (1..3).contains(&i) && (1..3).contains(&j) {
                continue;
            }
            let k = [-4.0, -1.5, 1.5, 4.0f32];
            s.prop.tube([k[i], 0.0, k[j]], [k[i], 0.75, k[j]], 0.36, 0.33, 10, STONE, true);
            s.prop.tube([k[i], 0.75, k[j]], [k[i], h, k[j]], 0.27, 0.25, 10, RED, false);
        }
    }
    for (a, b, o, c) in [(0.78f32, 0.88f32, 0.12f32, GREEN), (0.88, 0.92, 0.24, [0.34, 0.07, 0.03, 0.0]), (0.92, 1.02, 0.60, [0.03, 0.10, 0.20, 0.0]), (1.02, 1.14, 1.15, GREEN), (1.14, 1.20, 1.5, [0.34, 0.07, 0.03, 0.0])] {
        for k in [-1.0f32, 1.0] {
            s.prop.block2([0.0, h * a, k * 4.0], [1.0, 0.0], 4.0 + o, 0.22 + o * 0.5, h * (b - a), c, c, true);
            s.prop.block2([k * 4.0, h * a, 0.0], [1.0, 0.0], 0.22 + o * 0.5, 4.0 + o, h * (b - a), c, c, true);
        }
    }
    // 포의 쇠서: 바깥으로 겹겹이 내민 나무
    for i in 0..13 {
        let t = -4.2 + i as f32 * 0.7;
        for k in [-1.0f32, 1.0] {
            for (y, l) in [(0.93f32, 0.55f32), (1.02, 0.95), (1.11, 1.35)] {
                s.prop.block2([t, h * y, k * (4.0 + l * 0.5)], [1.0, 0.0], 0.07, l * 0.5, 0.17, GREEN, GREEN, true);
                s.prop.block2([k * (4.0 + l * 0.5), h * y, t], [1.0, 0.0], l * 0.5, 0.07, 0.17, GREEN, GREEN, true);
            }
        }
    }
    // 붉은 난간과 문살
    for k in [-1.0f32, 1.0] {
        for i in 0..23 {
            let t = -3.8 + i as f32 * 0.345;
            if k > 0.0 && t.abs() < 1.3 {
                continue;
            }
            s.prop.block([t, 0.0, k * 4.0], [1.0, 0.0], 0.035, 0.035, 1.65, RED);
            s.prop.block([k * 4.0, 0.0, t], [1.0, 0.0], 0.035, 0.035, 1.65, RED);
        }
        for y in [0.12f32, 0.85, 1.6] {
            s.prop.block2([k * 4.0, y, 0.0], [1.0, 0.0], 0.05, 4.0, 0.09, RED, RED, true);
            if k < 0.0 {
                s.prop.block2([0.0, y, -4.0], [1.0, 0.0], 4.0, 0.05, 0.09, RED, RED, true);
            } else {
                for q in [-2.75f32, 2.75] {
                    s.prop.block2([q, y, 4.0], [1.0, 0.0], 1.25, 0.05, 0.09, RED, RED, true);
                }
            }
        }
    }
    // 비석: 거북 받침과 몸돌, 머릿돌
    s.prop.block([0.0, 0.0, 0.0], [1.0, 0.0], 0.95, 1.3, 0.55, STONE);
    s.prop.block([0.0, 0.55, 0.0], [1.0, 0.0], 0.55, 0.22, 2.0, [0.30, 0.30, 0.29, 0.1]);
    s.prop.block([0.0, 2.55, 0.0], [1.0, 0.0], 0.68, 0.30, 0.5, STONE);
    roof(&mut s, &f, 7.4, 7.4, h * 1.18, 4.3, 1.05, false, 1.0);
    lathe(&mut s.prop, [0.0, h * 1.18 + 4.2, 0.0], &[(0.42, 0.0), (0.42, 0.3), (0.22, 0.4), (0.38, 0.7), (0.20, 1.0), (0.26, 1.2), (0.10, 1.4), (0.14, 1.6), (0.01, 2.0)], 12, [0.12, 0.12, 0.13, 0.0]);
    for u in &mut s.prop.uv {
        *u = [1000.15, 14.0];
    }
    s
}
/// 광화문, 숭례문, 흥인지문
fn gate(s: &mut Shape, f: &Frame, hx: f32, hz: f32, arches: i32) {
    let h = 7.6;
    let (hx, hz) = if arches == 3 { (hx.max(17.0), hz.max(6.6)) } else { (hx.max(15.0), hz.max(7.6)) };
    let holes: Vec<(f32, f32, f32)> = if arches == 3 { vec![(0.0, 2.8, 6.0), (-8.6, 2.3, 5.2), (8.6, 2.3, 5.2)] } else { vec![(0.0, 2.7, 5.8)] };
    stone(s, f, hx, hz, h, &holes);
    let a = s.prop.pos.len();
    let (bx, bz) = (hx * 0.66, hz * 0.56);
    bays(s, f, bx, bz, h, 4.6, 5, 2, true);
    roof(s, f, bx + 3.0, bz + 2.7, h + 4.9, 5.0, 1.0, false, 0.46);
    bays(s, f, bx * 0.90, bz * 0.80, h + 7.0, 3.5, 5, 2, true);
    roof(s, f, bx * 0.90 + 3.0, bz * 0.80 + 2.7, h + 10.7, 4.8, 1.0, false, 1.0);
    lit(&mut s.prop, a, 0.15, 17.0);
}
/// 근정전: 두 단의 월대 위 두 층 지붕.
fn hall(s: &mut Shape, f: &Frame, hx: f32, hz: f32) {
    let (bx, bz) = (hx.min(15.0), hz.min(10.5));
    let c = code(18, 2, 160, 3.0, 40.0);
    for (i, k) in [(0, 11.0f32), (1, 6.5)] {
        let i = i as f32;
        s.solid.block2(f.p(0.0, 0.0, -1.2 + i * 1.5), f.d, bx + k, bz + k, 2.7, c, c, false);
        // 돌난간
        let (rx, rz, y) = (bx + k - 0.4, bz + k - 0.4, 1.5 + i * 1.5);
        for q in [-1.0, 1.0] {
            s.prop.block2(f.p(0.0, q * rz, y + 0.75), f.d, rx, 0.1, 0.16, STONE, STONE, true);
            s.prop.block2(f.p(q * rx, 0.0, y + 0.75), f.d, 0.1, rz, 0.16, STONE, STONE, true);
            let n = (rx * 2.0 / 2.4) as i32;
            for j in 0..=n {
                s.prop.block(f.p(lerp(-rx, rx, j as f32 / n as f32), q * rz, y), f.d, 0.14, 0.14, 1.15, STONE);
            }
            let n = (rz * 2.0 / 2.4) as i32;
            for j in 1..n {
                s.prop.block(f.p(q * rx, lerp(-rz, rz, j as f32 / n as f32), y), f.d, 0.14, 0.14, 1.15, STONE);
            }
        }
    }
    let y = 3.0;
    bays(s, f, bx, bz, y, 7.2, 5, 5, false);
    roof(s, f, bx + 3.6, bz + 3.4, y + 7.6, 7.2, 1.3, false, 0.42);
    bays(s, f, bx * 0.78, bz * 0.72, y + 10.4, 4.2, 5, 5, false);
    roof(s, f, bx * 0.78 + 3.6, bz * 0.72 + 3.4, y + 14.8, 7.0, 1.3, true, 1.0);
    lit(&mut s.prop, 0, 0.15, 10.0);
}

/// 서울월드컵경기장(흰 돛 지붕)과 잠실 주경기장(콘크리트 곡선 살).
fn stadium(s: &mut Shape, cup: bool) {
    let (r0, r1, h) = if cup { (88.0, 112.0, 30.0) } else { (100.0, 124.0, 27.0) };
    let ell = |a: f32, r: f32| { let (sn, cs) = a.sin_cos(); [cs * r, sn * r] };
    let n = 64;
    let m = &mut s.prop;
    // 잔디와 트랙
    let disc = |m: &mut MeshBuf, rx: f32, rz: f32, y: f32, c: C4| {
        let p: Vec<V2> = (0..48).map(|i| { let a = i as f32 / 48.0 * TAU; let (sn, cs) = a.sin_cos(); [cs.signum() * cs.abs().powf(0.8) * rx, sn.signum() * sn.abs().powf(0.8) * rz] }).collect();
        m.polygon(&[p], |_| y, c);
    };
    disc(m, r0 - 1.0, r0 - 1.0, 0.4, [0.20, 0.20, 0.19, 0.0]);
    if !cup {
        disc(m, 88.0, 62.0, 0.5, [0.34, 0.09, 0.05, 0.0]);
    }
    for i in 0..12 {
        let x = -52.0 + i as f32 * 104.0 / 12.0;
        let c = if i % 2 == 0 { [0.07, 0.19, 0.04, 0.0] } else { [0.09, 0.24, 0.05, 0.0] };
        m.quad_n([[x, 0.62, 34.0], [x + 8.7, 0.62, 34.0], [x + 8.7, 0.62, -34.0], [x, 0.62, -34.0]], [[0.0, 1.0, 0.0]; 4], [[0.0; 2]; 4], c);
    }
    lit(m, 0, 0.8, 24.0);
    // 관중석
    let tiers = 14;
    let a0 = m.pos.len();
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        for j in 0..tiers {
            let (u, v) = (j as f32 / tiers as f32, (j + 1) as f32 / tiers as f32);
            let (p0, p1, q0, q1) = (ell(a, lerp(r0, r1 - 3.0, u)), ell(b, lerp(r0, r1 - 3.0, u)), ell(a, lerp(r0, r1 - 3.0, v)), ell(b, lerp(r0, r1 - 3.0, v)));
            let (y0, y1) = (1.0 + u.powf(1.25) * (h - 5.0), 1.0 + v.powf(1.25) * (h - 5.0));
            let c = if cup { if (i / 4 + j / 5) % 2 == 0 { [0.36, 0.05, 0.05, 0.0] } else { [0.42, 0.41, 0.39, 0.0] } } else { [[0.06, 0.16, 0.34, 0.0], [0.34, 0.30, 0.08, 0.0], [0.33, 0.08, 0.06, 0.0]][(j / 5).min(2)] };
            face(m, [[p0[0], y1, p0[1]], [p1[0], y1, p1[1]], [q1[0], y1, q1[1]], [q0[0], y1, q0[1]]], [0.0, 1.0, 0.0], [[0.0; 2]; 4], c);
            face(m, [[p0[0], y0, p0[1]], [p1[0], y0, p1[1]], [p1[0], y1, p1[1]], [p0[0], y1, p0[1]]], [-p0[0], 0.0, -p0[1]], [[0.0; 2]; 4], [0.35, 0.35, 0.34, 0.0]);
        }
        let (p, q) = (ell(a, r1), ell(b, r1));
        face(m, [[p[0], -4.0, p[1]], [q[0], -4.0, q[1]], [q[0], h, q[1]], [p[0], h, p[1]]], [p[0], 0.0, p[1]], [[0.0; 2]; 4], if cup { [0.40, 0.41, 0.42, 0.0] } else { [0.62, 0.60, 0.56, 0.0] });
        let (p2, q2) = (ell(a, r1 - 3.0), ell(b, r1 - 3.0));
        face(m, [[p[0], h, p[1]], [q[0], h, q[1]], [q2[0], h, q2[1]], [p2[0], h, p2[1]]], [0.0, 1.0, 0.0], [[0.0; 2]; 4], [0.45, 0.45, 0.44, 0.0]);
        face(m, [[p2[0], h - 5.0, p2[1]], [q2[0], h - 5.0, q2[1]], [q2[0], h, q2[1]], [p2[0], h, p2[1]]], [-p[0], 0.0, -p[1]], [[0.0; 2]; 4], [0.45, 0.45, 0.44, 0.0]);
    }
    lit(m, a0, 0.6, 7.0);
    let a0 = m.pos.len();
    if cup {
        // 16개의 돛대와 막 지붕
        let k = 16;
        for i in 0..k {
            let a = (i as f32 + 0.5) / k as f32 * TAU;
            let (p, t) = (ell(a, r1 + 2.0), ell(a, r1 + 9.0));
            m.tube([p[0], -2.0, p[1]], [t[0], h + 34.0, t[1]], 1.1, 0.5, 8, WHITE, true);
            let inn = ell(a, r0 - 22.0);
            for q in [inn, ell(a, r0 + 4.0), ell(a, r1 + 24.0)] {
                let y = if q == inn { h + 13.0 } else if len(q) > r1 + 20.0 { 0.0 } else { h + 12.0 };
                m.tube([t[0], h + 33.0, t[1]], [q[0], y, q[1]], 0.14, 0.14, 4, WHITE, false);
            }
            let (a0, a1) = (a, a + TAU / k as f32);
            for top in [1.0, -1.0] {
                surf(m, 8, 4, |u, v| { let sag = 1.0 - (2.0 * u - 1.0).abs(); let r = lerp(r1 + 4.0, r0 - 22.0 + sag * 7.0, v); let p = ell(lerp(a0, a1, u), r); [p[0], h + lerp(6.0, 13.0, v) + 5.0 * sag * (1.0 - 0.3 * v) + top * 0.06, p[1]] }, |_, _| [0.0; 2], |_, _| [0.0, top, 0.0], [0.80, 0.80, 0.77, 0.0]);
            }
        }
        lit(m, a0, 0.55, 30.0);
    } else {
        // 백자 곡선을 본뜬 80개의 살
        for i in 0..80 {
            let a = i as f32 / 80.0 * TAU;
            let pr = [(r1 + 1.0, -3.0), (r1 + 4.5, h * 0.35), (r1 + 6.5, h * 0.75), (r1 + 5.0, h * 1.02), (r1 - 6.0, h * 1.22), (r0 - 4.0, h * 1.30)];
            for w in pr.windows(2) {
                let (p, q) = (ell(a, w[0].0), ell(a, w[1].0));
                m.tube([p[0], w[0].1, p[1]], [q[0], w[1].1, q[1]], 0.75, 0.75, 5, [0.62, 0.60, 0.56, 0.0], false);
            }
            let b = (i + 1) as f32 / 80.0 * TAU;
            for up in [1.0f32, -1.0] {
                let (p0, p1, q0, q1) = (ell(a, r1 + 5.0), ell(b, r1 + 5.0), ell(a, r0 - 5.0), ell(b, r0 - 5.0));
                face(m, [[p0[0], h * 1.04 + up * 0.1, p0[1]], [p1[0], h * 1.04 + up * 0.1, p1[1]], [q1[0], h * 1.31 + up * 0.1, q1[1]], [q0[0], h * 1.31 + up * 0.1, q0[1]]], [0.0, up, 0.0], [[0.0; 2]; 4], [0.55, 0.54, 0.51, 0.0]);
            }
        }
        lit(m, a0, 0.5, 16.0);
    }
}

/// 충돌 상자: 월드 좌표 바닥 윤곽, 아래 높이, 위 높이. 위에서 만든 모양과 맞춰 둔다.
pub fn blocks(l: &Landmark) -> Vec<(Vec<V2>, f32, f32)> {
    let (f, hx, hz) = frame(l);
    let y = l.y;
    let ring = |mut p: Vec<V2>| {
        if area(&p) < 0.0 {
            p.reverse();
        }
        p.iter().map(|q| [q[0] + l.x, q[1] + l.z]).collect::<Vec<V2>>()
    };
    let bx = |a: f32, b: f32, hx: f32, hz: f32| ring([[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].iter().map(|k| { let p = f.p(a + k[0] * hx, b + k[1] * hz, 0.0); [p[0], p[2]] }).collect());
    let circle = |r: f32| ring((0..16).map(|i| { let (s, c) = (i as f32 / 16.0 * TAU).sin_cos(); [c * r, s * r] }).collect());
    let arc = |r0: f32, r1: f32, half: f32| {
        let q = |i: i32, r: f32| { let (s, c) = ((half + i as f32 / 16.0) * PI).sin_cos(); [c * r, s * r] };
        ring((0..=16).map(|i| q(i, r1)).chain((0..=16).rev().map(|i| q(i, r0))).collect())
    };
    match l.id {
        1 => vec![(bx(0.0, 0.0, 30.4, 22.0), y - 3.0, y + 14.0), (bx(0.0, 0.0, 29.2, 16.0), y + 14.0, y + 249.0)],
        2 => {
            let (x, z) = (hx.min(61.0), hz.min(44.0));
            vec![(bx(0.0, 0.0, x + 13.0, z + 13.0), y - 3.0, y + 1.3), (bx(0.0, 0.0, x + 9.0, z + 9.0), y - 3.0, y + 2.6), (bx(0.0, 0.0, x + 1.5, z + 1.5), y - 3.0, y + 29.0), (circle(32.0), y + 29.0, y + 48.0)]
        }
        3 | 4 => vec![(bx(0.0, 0.0, hx - 2.0, hz - 2.0), y - 3.0, y + if l.id == 3 { 324.0 } else { 258.0 })],
        6 => vec![(circle(22.0), y - 4.0, y + 6.6), (circle(15.0), y, y + 12.4), (circle(8.0), y, y + 100.0), (circle(17.0), y + 101.0, y + 127.0), (circle(3.4), y + 127.0, y + 236.0)],
        7 => [(0.0, 190.0), (190.0, 390.0), (390.0, 552.0)].iter().map(|(a, b)| (ring((0..24).map(|i| { let p = lotte_section(i as f32 / 24.0, *a); [p[0], p[2]] }).collect()), y + a - if *a < 1.0 { 3.0 } else { 0.0 }, y + b)).collect(),
        8 => (0..9)
            .map(|i| {
                let (t0, t1) = (i as f32 / 9.0, (i + 1) as f32 / 9.0);
                let ((a, w0, h0), (b, w1, h1)) = (ddp_path(t0), ddp_path(t1));
                let n = right(norm(sub(b, a)));
                let k = |p: V2, w: f32| { let q = f.p(p[0] + n[0] * w, p[1] + n[1] * w, 0.0); [q[0], q[2]] };
                (ring(vec![k(a, w0 * 0.9), k(b, w1 * 0.9), k(b, -w1 * 0.9), k(a, -w0 * 0.9)]), y - 3.0, y + (h0 + h1) * 0.5)
            })
            .collect(),
        9 => {
            let (x, z) = (hx.min(15.0), hz.min(10.5));
            vec![(bx(0.0, 0.0, x + 11.0, z + 11.0), y - 3.0, y + 1.5), (bx(0.0, 0.0, x + 6.5, z + 6.5), y - 3.0, y + 3.0), (bx(0.0, 0.0, x, z), y, y + 22.0)]
        }
        10 | 11 | 12 => {
            let (hx, hz) = if l.id == 12 { (hx * 0.62, hz * 0.52) } else { (hx, hz) };
            let (hx, hz) = if l.id == 10 { (hx.max(17.0), hz.max(6.6)) } else { (hx.max(15.0), hz.max(7.6)) };
            let gaps: Vec<(f32, f32)> = if l.id == 10 { vec![(-10.9, -6.3), (-2.8, 2.8), (6.3, 10.9)] } else { vec![(-2.7, 2.7)] };
            let mut v = vec![(bx(0.0, 0.0, hx, hz), y + 5.4, y + 8.6), (bx(0.0, 0.0, hx * 0.66, hz * 0.56), y + 8.6, y + 22.0)];
            let mut x = -hx;
            for (a, b) in gaps.into_iter().chain([(hx, hx)]) {
                v.push((bx((x + a) * 0.5, 0.0, (a - x) * 0.5, hz), y - 3.0, y + 5.4));
                x = b;
            }
            v
        }
        14 => vec![(arc(88.0, 112.0, 0.0), y - 4.0, y + 30.0), (arc(88.0, 112.0, 1.0), y - 4.0, y + 30.0)],
        15 => vec![(arc(100.0, 128.0, 0.0), y - 4.0, y + 28.0), (arc(100.0, 128.0, 1.0), y - 4.0, y + 28.0)],
        _ => vec![],
    }
}

// ------------------------------------------------------------------ 다리

#[derive(serde::Deserialize, Clone, Debug)]
pub struct Bridge {
    pub name: String,
    pub kind: String,
    pub color: [f32; 3],
    pub h: f32,
    pub w: f32,
    pub pts: Vec<V3>,
}
struct Deck {
    p: Vec<V3>,
    s: Vec<f32>,
    w: f32,
}
impl Deck {
    /// 시작점에서 s미터 떨어진 곳: 가운데, 진행 방향
    fn at(&self, s: f32) -> (V3, V2) {
        let i = self.s.partition_point(|x| *x <= s).clamp(1, self.s.len() - 1);
        let t = ((s - self.s[i - 1]) / (self.s[i] - self.s[i - 1]).max(1e-3)).clamp(-3.0, 4.0);
        let (a, b) = (self.p[i - 1], self.p[i]);
        ([lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)], norm([b[0] - a[0], b[2] - a[2]]))
    }
    fn len(&self) -> f32 {
        *self.s.last().unwrap()
    }
    /// 가로 위치 t(오른쪽 +), 상판 위 높이 y
    fn q(&self, s: f32, t: f32, y: f32) -> V3 {
        let (c, d) = self.at(s);
        let r = right(d);
        [c[0] + r[0] * t, c[1] + y, c[2] + r[1] * t]
    }
    fn half(&self) -> f32 {
        self.w * 0.5 + 0.9
    }
}
fn beam(m: &mut MeshBuf, a: V3, b: V3, r: f32, c: C4) {
    m.tube(a, b, r, r, 4, c, false);
}
/// 트러스 한 구간: 높이 h(s) 함수로 위 현재의 모양을 정한다.
fn truss(m: &mut MeshBuf, d: &Deck, s0: f32, s1: f32, y0: f32, h: impl Fn(f32) -> f32, step: f32, r: f32, c: C4) {
    let n = ((s1 - s0) / step).round().max(2.0) as i32;
    let w = d.half();
    let s = |i: i32| lerp(s0, s1, i as f32 / n as f32);
    for i in 0..n {
        let (a, b) = (s(i), s(i + 1));
        for t in [-w, w] {
            let (p, q) = (d.q(a, t, y0), d.q(b, t, y0));
            let (u, v) = (d.q(a, t, y0 + h(i as f32 / n as f32)), d.q(b, t, y0 + h((i + 1) as f32 / n as f32)));
            beam(m, p, q, r, c);
            beam(m, u, v, r, c);
            beam(m, p, u, r * 0.6, c);
            if i % 2 == 0 { beam(m, p, v, r * 0.7, c) } else { beam(m, u, q, r * 0.7, c) }
        }
        if i > 0 && h(i as f32 / n as f32) > 5.5 {
            beam(m, d.q(a, -w, y0 + h(i as f32 / n as f32)), d.q(a, w, y0 + h(i as f32 / n as f32)), r * 0.7, c);
        }
    }
    for t in [-w, w] {
        beam(m, d.q(s1, t, y0), d.q(s1, t, y0 + h(1.0)), r * 0.6, c);
    }
}
/// 상판 위로 솟은 아치와 그 아치에 매달린 줄.
#[allow(clippy::too_many_arguments)]
fn arch(m: &mut MeshBuf, d: &Deck, s0: f32, s1: f32, h: f32, r: f32, lean: f32, cross: bool, c: C4) {
    let n = 28;
    let w = d.half() + 0.4;
    let pt = |i: i32, t: f32| { let u = i as f32 / n as f32; let y = h * (1.0 - (2.0 * u - 1.0).powi(2)); d.q(lerp(s0, s1, u), t * (w - lean * y), y + 0.4) };
    for i in 0..n {
        for t in [-1.0, 1.0] {
            m.tube(pt(i, t), pt(i + 1, t), r, r, 6, c, false);
            if i > 1 && i < n - 1 {
                let s = lerp(s0, s1, i as f32 / n as f32);
                let k = if cross { (s1 - s0) * 0.05 } else { 0.0 };
                for q in if cross { vec![-k, k] } else { vec![0.0] } {
                    m.tube(pt(i, t), d.q(s + q, t * w, 0.2), 0.07, 0.07, 4, [0.55, 0.55, 0.55, 0.6], false);
                }
            }
        }
        if i > 5 && i < n - 4 && i % 3 == 0 {
            m.tube(pt(i, -1.0), pt(i, 1.0), r * 0.55, r * 0.55, 5, c, false);
        }
    }
}
/// 주탑과 부채꼴 케이블
fn pylon(m: &mut MeshBuf, d: &Deck, s: f32, h: f32, reach: f32, n: i32, single: bool, c: C4) {
    let w = d.half() + 1.4;
    let top = d.q(s, 0.0, h);
    if single {
        m.tube(d.q(s, -w, -14.0), top, 2.6, 1.6, 6, c, true);
        m.tube(d.q(s, w, -14.0), top, 2.6, 1.6, 6, c, true);
    } else {
        // 거꾸로 선 Y 모양
        let k = d.q(s, 0.0, h * 0.60);
        for t in [-1.0, 1.0] {
            m.tube(d.q(s, t * (w + 6.0), -d.at(s).0[1] - 2.0), d.q(s, t * (w + 2.0), 0.0), 3.2, 2.7, 8, c, false);
            m.tube(d.q(s, t * (w + 2.0), 0.0), k, 2.7, 2.2, 8, c, false);
        }
        m.tube(k, top, 2.9, 2.1, 8, c, true);
        beam(m, d.q(s, -w - 2.0, -2.5), d.q(s, w + 2.0, -2.5), 1.7, c);
    }
    for i in 1..=n {
        let u = i as f32 / n as f32;
        for dir in [-1.0, 1.0] {
            let a = d.q(s, 0.0, lerp(h * if single { 0.62 } else { 0.66 }, h * 0.97, u));
            for t in [-1.0, 1.0] {
                m.tube(a, d.q(s + dir * reach * (0.08 + 0.92 * u), t * (w - 1.2), 0.6), 0.16, 0.16, 4, [0.72, 0.72, 0.70, 0.3], false);
            }
        }
    }
}

/// 다리의 상부 구조. 좌표 원점은 첫 점의 x·z와 높이 0.
pub fn bridge(b: &Bridge) -> MeshBuf {
    let mut m = MeshBuf::default();
    let o = b.pts[0];
    let p: Vec<V3> = b.pts.iter().map(|q| [q[0] - o[0], q[1], q[2] - o[2]]).collect();
    let mut s = vec![0.0];
    for w in p.windows(2) {
        s.push(s.last().unwrap() + (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]));
    }
    let d = Deck { p, s, w: b.w };
    let l = d.len();
    let c = [b.color[0], b.color[1], b.color[2], 0.12];
    let mid = l * 0.5;
    match b.kind.as_str() {
        "suspension" => {
            // 영종대교: 짧은 주탑 둘과 상판에 붙잡아 맨 주 케이블
            let (a, z) = (mid - 150.0, mid + 150.0);
            let w = d.half();
            for q in [a, z] {
                for t in [-1.0, 1.0] {
                    m.tube(d.q(q, t * (w + 3.0), -d.at(q).0[1] - 2.0), d.q(q, t * (w - 5.0), b.h - 36.0), 3.0, 2.2, 8, c, true);
                }
                beam(&mut m, d.q(q, -w + 5.0, b.h - 38.0), d.q(q, w - 5.0, b.h - 38.0), 1.8, c);
                beam(&mut m, d.q(q, -w, -4.0), d.q(q, w, -4.0), 1.8, c);
            }
            let top = b.h - 36.0;
            let y = |s: f32| if s < a { lerp(1.5, top, ((s - (a - 125.0)) / 125.0).clamp(0.0, 1.0).powf(1.35)) } else if s > z { lerp(1.5, top, (((z + 125.0) - s) / 125.0).clamp(0.0, 1.0).powf(1.35)) } else { 6.0 + (top - 6.0) * ((s - mid) / 150.0).powi(2) };
            let mut q = a - 125.0;
            while q < z + 124.0 {
                for t in [-1.0, 1.0] {
                    m.tube(d.q(q, t * (w - 5.0), y(q)), d.q(q + 10.0, t * (w - 5.0), y(q + 10.0)), 0.32, 0.32, 5, c, false);
                    m.tube(d.q(q, t * (w - 5.0), y(q)), d.q(q, t * (w - 1.0), 0.3), 0.07, 0.07, 4, c, false);
                }
                q += 10.0;
            }
            truss(&mut m, &d, (mid - 700.0).max(5.0), (mid + 700.0).min(l - 5.0), -8.0, |_| 6.5, 13.0, 0.42, c);
        }
        "cable2" => {
            // 가장 높은 곳을 가운데로 주경간 800 m
            let k = (0..d.p.len()).max_by(|a, b| d.p[*a][1].total_cmp(&d.p[*b][1])).unwrap_or(0);
            let k = d.s[k].clamp(900.0, (l - 900.0).max(900.0));
            for q in [k - 400.0, k + 400.0] {
                pylon(&mut m, &d, q, b.h - d.at(q).0[1] + 48.0, 390.0, 26, false, c);
            }
        }
        "cable1" => pylon(&mut m, &d, mid + 60.0, b.h * 0.86, 230.0, 14, true, c),
        "cable4" => {
            // 네 다리가 한 점에서 만나는 올림픽대교의 주탑
            let top = d.q(mid, 0.0, b.h);
            let w = d.half() + 1.5;
            for (e, t) in [(-13.0, -1.0), (-13.0, 1.0), (13.0, -1.0), (13.0, 1.0)] {
                m.tube(d.q(mid + e, t * w, -16.0), [top[0], top[1] - 10.0, top[2]], 2.2, 1.6, 8, c, false);
            }
            m.tube([top[0], top[1] - 12.0, top[2]], top, 3.0, 2.0, 10, c, true);
            for i in 1..=12 {
                let u = i as f32 / 12.0;
                for k in [-1.0, 1.0] {
                    for t in [-1.0, 1.0] {
                        m.tube([top[0], top[1] - 9.0 + 7.0 * u, top[2]], d.q(mid + k * (22.0 + 128.0 * u), t * (w - 1.6), 0.6), 0.16, 0.16, 4, [0.72, 0.72, 0.70, 0.3], false);
                    }
                }
            }
            // 성화 조형물
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU;
                m.tube([top[0] + a.cos() * 2.4, top[1], top[2] + a.sin() * 2.4], [top[0] + a.cos() * 1.0, top[1] + 13.0, top[2] + a.sin() * 1.0], 0.35, 0.12, 5, STEEL, true);
            }
        }
        "bigarch" => {
            let (a, z) = (mid - 270.0, mid + 270.0);
            truss(&mut m, &d, a, a + 180.0, 0.5, |u| 7.0 + 5.0 * (u * PI).sin(), 12.0, 0.55, c);
            truss(&mut m, &d, z - 180.0, z, 0.5, |u| 7.0 + 5.0 * (u * PI).sin(), 12.0, 0.55, c);
            truss(&mut m, &d, a + 180.0, z - 180.0, 0.5, |u| 7.0 + (b.h - 7.0) * (1.0 - (2.0 * u - 1.0).powi(2)), 12.0, 0.7, c);
            arch(&mut m, &d, a + 180.0, z - 180.0, b.h - 7.0, 0.6, 0.0, false, c);
        }
        "nielsen" => {
            // 두 개의 아치가 나란히 선다
            let span = 150.0;
            for q in [mid - span, mid] {
                arch(&mut m, &d, q + 2.0, q + span - 2.0, b.h, 1.15, 0.16, true, c);
            }
        }
        "arches" => {
            // 북쪽 절반에 여섯 개의 낮은 아치
            let n = 6;
            let (a, z) = (20.0, l * 0.56);
            for i in 0..n {
                let g = (z - a) / n as f32;
                arch(&mut m, &d, a + i as f32 * g + 1.0, a + (i + 1) as f32 * g - 1.0, b.h, 0.7, 0.0, false, c);
            }
        }
        "langer" => {
            let g = 80.0;
            for i in 0..5 {
                let a = mid - 200.0 + i as f32 * g;
                arch(&mut m, &d, a + 1.5, a + g - 1.5, b.h, 0.6, 0.0, false, c);
            }
        }
        "halfmoon" => {
            // 상판 아래로 처진 반달 모양 트러스
            let g = 120.0;
            let n = ((l - 40.0) / g) as i32;
            let a = mid - g * n as f32 * 0.5;
            for i in 0..n {
                let s0 = a + i as f32 * g;
                truss(&mut m, &d, s0 + 1.0, s0 + g - 1.0, -2.0, |u| -(1.5 + b.h * (u * PI).sin()), 10.0, 0.45, c);
                truss(&mut m, &d, s0 + 1.0, s0 + g - 1.0, 0.4, |u| 1.2 + 4.5 * (u * PI).sin(), 10.0, 0.40, c);
            }
        }
        _ => {
            // truss, midtruss, railtruss
            let g = if b.kind == "truss" { 120.0 } else { 80.0 };
            let n = (((l - 30.0) / g) as i32).max(1);
            let a = mid - g * n as f32 * 0.5;
            let under = b.kind == "truss" || b.kind == "midtruss";
            for i in 0..n {
                let s0 = a + i as f32 * g;
                truss(&mut m, &d, s0 + 0.5, s0 + g - 0.5, if under { -1.8 - b.h } else { 0.2 }, |u| b.h * if under { 1.0 } else { 0.72 + 0.28 * (u * PI).sin() }, 10.0, 0.42, c);
            }
        }
    }
    lit(&mut m, 0, if b.color[0] > b.color[2] * 1.6 { 0.25 } else { 0.7 }, 15.0);
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shapes_are_valid() {
        for id in [1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 14, 15] {
            let l = Landmark { id, name: String::new(), x: 0.0, z: 0.0, y: 0.0, rect: vec![[-30.0, -20.0], [30.0, -20.0], [30.0, 20.0], [-30.0, 20.0]] };
            let s = build(&l);
            s.solid.check().unwrap();
            s.prop.check().unwrap();
            assert!(s.solid.idx.len() + s.prop.idx.len() > 300, "{id}");
            assert!(!blocks(&l).is_empty() && blocks(&l).iter().all(|b| area(&b.0) > 1.0 && b.2 > b.1), "{id}");
            println!("{id}: 삼각형 {}", (s.solid.idx.len() + s.prop.idx.len()) / 3);
        }
        for b in serde_json::from_str::<Vec<Bridge>>(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world/bridges.json")).unwrap()).unwrap() {
            let m = bridge(&b);
            m.check().unwrap();
            assert!(m.idx.len() > 300, "{}", b.name);
            println!("{}: 삼각형 {}", b.name, m.idx.len() / 3);
        }
    }
}
