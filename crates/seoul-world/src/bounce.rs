//! 낮의 간접광: 햇빛이 길과 벽에 튕겨 그늘을 물들이는 몫과, 건물 사이에서 하늘이 보이는 몫을 카메라 둘레의 점들에서 구한다.
//! surface-cascades(aevyrie, MIT/Apache-2.0)의 생각을 도시에 맞게 줄였다: 가까운 곳은 촘촘한 단, 먼 곳은 성긴 단이 맡고,
//! 광선은 건물의 높이 지도를 걸으며, 앞서 구한 빛을 되먹여 여러 번 튕긴 빛까지 담는다.
use crate::{data::*, util::*};

/// 한 변의 점 수와 층의 높이(땅에서, m), 한 점에서 쏘는 광선 수
pub const N: usize = 128;
pub const LEVELS: [f32; 4] = [1.3, 5.5, 13.0, 30.0];
pub const RAYS: usize = 72;
/// 층마다 종이 세 장: 튕긴 빛의 평균(rgb)과 하늘 몫, 튕긴 빛의 방향, 하늘의 방향
pub const SHEETS: usize = 3;
/// 높이 지도: 타일 한 변의 칸 수
pub const CELLS: usize = 256;

/// 한 타일의 땅 높이와 건물 꼭대기 높이, 벽과 바닥의 반사율.
pub struct Slab {
    pub top: Vec<f32>,
    pub ground: Vec<f32>,
    pub wall: Vec<[u8; 3]>,
    pub floor: Vec<[u8; 3]>,
}
fn byte(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
}
pub fn slab(w: &World, t: &TileData) -> Slab {
    let (o, cell) = (t.origin(), TILE / CELLS as f32);
    let n = CELLS * CELLS;
    let mut s = Slab { top: vec![0.0; n], ground: vec![0.0; n], wall: vec![[76, 74, 70]; n], floor: vec![[0; 3]; n] };
    for j in 0..CELLS {
        for i in 0..CELLS {
            let p = [(i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell];
            let k = j * CELLS + i;
            let g = w.height(o[0] + p[0], o[1] + p[1]);
            (s.ground[k], s.top[k]) = (g, g);
            let v = t.cover_at(p[0], p[1]);
            s.floor[k] = byte(if v & 32 != 0 { [0.115, 0.113, 0.110] } else { match v & 31 {
                9 | 6 | 12 => [0.27, 0.255, 0.235],
                1 | 2 | 7 | 17 => [0.075, 0.115, 0.040],
                _ => [0.20, 0.185, 0.16],
            } });
        }
    }
    for b in t.buildings.iter().filter(|b| b.kind != 12 && b.lift < 2.5) {
        let r = &w.looks.rows[b.style as usize];
        let glass = ((r[4] - r[3]).max(0.0) * (r[6] - r[5]).max(0.0)).clamp(0.0, 0.9);
        let c = byte([0, 1, 2].map(|k| r[8 + k] * (1.0 - glass) + 0.09 * glass));
        let (lo, hi) = crate::collide::bounds(&b.pts);
        let f = |v: f32| ((v / cell).floor() as i32).clamp(0, CELLS as i32 - 1) as usize;
        for j in f(lo[1])..=f(hi[1]) {
            for i in f(lo[0])..=f(hi[0]) {
                if inside(&b.pts, [(i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell]) {
                    let k = j * CELLS + i;
                    if b.base + b.height > s.top[k] {
                        (s.top[k], s.wall[k], s.floor[k]) = (b.base + b.height, c, [66, 65, 63]);
                    }
                }
            }
        }
    }
    s
}

/// 광선이 걷는 높이 지도. cell m짜리 칸 M×M
pub struct Field {
    m: usize,
    cell: f32,
    at: V2,
    top: Vec<f32>,
    ground: Vec<f32>,
    wall: Vec<[f32; 3]>,
    floor: Vec<[f32; 3]>,
    /// 이 높이 아래는 그늘
    shade: Vec<f32>,
    sun: V3,
}
impl Field {
    /// at: 왼쪽 위 모서리 (칸 크기의 배수), step: 타일의 몇 칸을 한 칸으로 뭉치는가
    pub fn new(get: impl Fn(i32, i32) -> Option<std::sync::Arc<Slab>>, at: V2, m: usize, step: usize, sun: V3) -> Self {
        let cell = TILE / CELLS as f32 * step as f32;
        let n = m * m;
        let mut f = Field { m, cell, at, top: vec![-1e3; n], ground: vec![-1e3; n], wall: vec![[0.3; 3]; n], floor: vec![[0.18; 3]; n], shade: vec![-1e3; n], sun };
        let per = (CELLS / step) as i32;
        let (i0, j0) = ((at[0] / cell).round() as i32, (at[1] / cell).round() as i32);
        let mut last: Option<((i32, i32), Option<std::sync::Arc<Slab>>)> = None;
        for j in 0..m {
            for i in 0..m {
                let (gi, gj) = (i0 + i as i32, j0 + j as i32);
                let k = (gi.div_euclid(per), gj.div_euclid(per));
                if last.as_ref().is_none_or(|l| l.0 != k) { last = Some((k, get(k.0, k.1))) }
                let Some(s) = &last.as_ref().unwrap().1 else { continue };
                let (u, v) = (gi.rem_euclid(per) as usize * step, gj.rem_euclid(per) as usize * step);
                // 뭉칠 때는 절반 넘게 찬 칸만 건물로 본다
                let (mut top, mut g, mut c, mut l, mut full) = (0.0f32, 0.0f32, [0.0f32; 3], [0.0f32; 3], 0.0f32);
                for b in 0..step { for a in 0..step {
                    let q = (v + b) * CELLS + u + a;
                    let up = s.top[q] - s.ground[q];
                    g += s.ground[q];
                    for h in 0..3 { l[h] += s.floor[q][h] as f32 / 255.0 }
                    if up > 1.5 { full += 1.0; top += s.top[q]; for h in 0..3 { c[h] += s.wall[q][h] as f32 / 255.0 } }
                } }
                let (z, q) = ((step * step) as f32, j * m + i);
                f.ground[q] = g / z;
                f.top[q] = if full * 2.0 >= z { top / full } else { g / z };
                f.floor[q] = l.map(|v| v / z);
                if full > 0.0 { f.wall[q] = c.map(|v| v / full) }
            }
        }
        // 해를 향해 걸으며 가장 높이 가리는 선을 찾는다
        let flat = (sun[0] * sun[0] + sun[2] * sun[2]).sqrt();
        if sun[1] > 0.01 && flat > 1e-3 {
            let (dx, dz, rise) = (sun[0] / flat, sun[2] / flat, sun[1] / flat);
            for j in 0..m { for i in 0..m {
                let (mut s, mut h) = (0.6f32, -1e3f32);
                while s * rise * cell < 260.0 {
                    let (x, z) = ((i as f32 + 0.5 + dx * s).floor(), (j as f32 + 0.5 + dz * s).floor());
                    if x < 0.0 || z < 0.0 || x >= m as f32 || z >= m as f32 { break }
                    h = h.max(f.top[z as usize * m + x as usize] - s * rise * cell);
                    s += if s < 24.0 { 1.0 } else { 2.0 };
                }
                f.shade[j * m + i] = h;
            } }
        }
        f
    }
    fn idx(&self, p: V2) -> Option<usize> {
        let (x, z) = ((p[0] - self.at[0]) / self.cell, (p[1] - self.at[1]) / self.cell);
        (x >= 0.0 && z >= 0.0 && x < self.m as f32 && z < self.m as f32).then(|| z as usize * self.m + x as usize)
    }
    /// 광선이 닿은 곳: (칸, 법선, 높이, 닿기 바로 앞의 칸). 하늘로 빠지면 None
    fn hit(&self, p: V3, d: V3, far: f32) -> Option<(usize, V3, f32, usize)> {
        let (cx, cz) = ((p[0] - self.at[0]) / self.cell, (p[2] - self.at[1]) / self.cell);
        let (mut i, mut j) = (cx.floor() as i32, cz.floor() as i32);
        let m = self.m as i32;
        let (si, sj) = (d[0].signum() as i32, d[2].signum() as i32);
        let inv = |v: f32| if v.abs() < 1e-5 { 1e9 } else { self.cell / v.abs() };
        let (tx, tz) = (inv(d[0]), inv(d[2]));
        let mut nx = tx * if d[0] > 0.0 { i as f32 + 1.0 - cx } else { cx - i as f32 };
        let mut nz = tz * if d[2] > 0.0 { j as f32 + 1.0 - cz } else { cz - j as f32 };
        let mut last = (j * m + i) as usize;
        let mut t = 0.0;
        while t < far {
            // 이 칸 안에서 바닥이나 지붕에 닿는지
            let k = (j * m + i) as usize;
            let next = nx.min(nz).min(far);
            let y1 = p[1] + d[1] * next;
            if y1 < self.top[k] { return Some((k, [0.0, 1.0, 0.0], self.top[k], k)) }
            let side = if nx < nz { i += si; t = nx; nx += tx; [-(si as f32), 0.0, 0.0] } else { j += sj; t = nz; nz += tz; [0.0, 0.0, -(sj as f32)] };
            if i < 0 || j < 0 || i >= m || j >= m { return None }
            let q = (j * m + i) as usize;
            let y = p[1] + d[1] * t;
            if y < self.top[q] {
                // 벽과 비탈진 땅을 가른다
                return Some(if self.top[q] - self.ground[q] > 1.5 { (q, side, y, last.min(self.top.len() - 1).max(k)) } else { (q, [0.0, 1.0, 0.0], self.top[q], q) });
            }
            last = k;
        }
        None
    }
}

/// 고르게 흩은 방향들
fn dirs() -> Vec<V3> {
    (0..RAYS).map(|i| {
        let y = 1.0 - (i as f32 + 0.5) * 2.0 / RAYS as f32;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let r = (1.0 - y * y).sqrt();
        [r * c, y, r * s]
    }).collect()
}

/// 점마다 구한 빛
#[derive(Clone, Copy, Default, Debug)]
pub struct Probe {
    /// 해와 하늘의 조도를 1로 한 튕긴 빛의 평균 복사와, 그 밝기의 방향
    pub sun: [f32; 3],
    pub sun_to: V3,
    /// 하늘이 보이는 몫의 평균과 방향
    pub sky: f32,
    pub sky_to: V3,
    /// 그 자리 땅의 높이
    pub y: f32,
    ok: bool,
}
impl Probe {
    /// N쪽을 보는 면이 받는 조도 (트인 땅의 해와 하늘에 대한 비)
    pub fn sunny(&self, n: V3) -> [f32; 3] {
        use std::f32::consts::PI;
        let l = (self.sun[0] + self.sun[1] + self.sun[2]) / 3.0;
        let k = if l > 1e-5 { (1.0 + 2.0 * dot3(self.sun_to, n) / l).max(0.0) } else { 0.0 };
        self.sun.map(|v| v * PI * k)
    }
    /// N쪽 반구에서 보이는 하늘의 몫 (탁 트인 땅이 1)
    pub fn open(&self, n: V3) -> f32 {
        (self.sky + 2.0 * dot3(self.sky_to, n)).clamp(0.0, 1.0)
    }
}

/// 점 N×N×층. at은 왼쪽 위 점의 자리, step은 점 사이 거리. 앞서 구한 빛(prev)을 되먹이면 두 번째로 튕긴 빛까지 담는다
/// 햇빛(sun)과 하늘빛(sky)의 조도로 색까지 따진다. 결과는 두 조도의 합에 대한 비다
pub fn solve(f: &Field, at: V2, step: f32, prev: Option<&[Probe]>, sun: V3, sky: V3) -> Vec<Probe> {
    let all = [0, 1, 2].map(|z| (sun[z] + sky[z]).max(1e-6));
    let (sun, sky) = ([0, 1, 2].map(|z| sun[z] / all[z]), [0, 1, 2].map(|z| sky[z] / all[z]));
    let ds = dirs();
    let mut out = vec![Probe::default(); N * N * LEVELS.len()];
    let up = f.sun[1] > 0.01;
    for (l, h) in LEVELS.iter().enumerate() {
        for j in 0..N {
            for i in 0..N {
                let p = [at[0] + i as f32 * step, at[1] + j as f32 * step];
                let Some(k) = f.idx(p) else { continue };
                let y = f.ground[k] + h;
                out[(l * N + j) * N + i].y = f.ground[k];
                if y < f.top[k] + 0.2 && f.top[k] > f.ground[k] + 1.0 { continue }
                let q = &mut out[(l * N + j) * N + i];
                q.ok = true;
                for d in &ds {
                    let Some((c, n, hy, front)) = f.hit([p[0], y, p[1]], *d, 170.0) else {
                        if d[1] > -0.02 { q.sky += 1.0; q.sky_to = add3(q.sky_to, *d) }
                        continue;
                    };
                    let a = if n[1] > 0.5 { f.floor[c] } else { f.wall[c] };
                    let face = dot3(n, f.sun).max(0.0);
                    let mut e = if up && face > 0.0 && hy + 0.3 > f.shade[if n[1] > 0.5 { c } else { front }] { mul3(sun, face) } else { [0.0; 3] };
                    // 하늘이 밝히는 몫과, 앞서 튕겨 온 빛
                    let near = prev.map(|v| {
                        let (cx, cz) = ((c % f.m) as f32 + 0.5 + n[0], (c / f.m) as f32 + 0.5 + n[2]);
                        let (u, w) = ((f.at[0] + cx * f.cell - at[0]) / step, (f.at[1] + cz * f.cell - at[1]) / step);
                        let (u, w) = (u.round().clamp(0.0, N as f32 - 1.0) as usize, w.round().clamp(0.0, N as f32 - 1.0) as usize);
                        let hh = hy - f.ground[c];
                        let z = LEVELS.iter().position(|v| *v > hh * 0.8).unwrap_or(LEVELS.len() - 1);
                        v[(z * N + w) * N + u]
                    });
                    let (b, s) = near.map_or(([0.0; 3], 0.5), |v| (v.sunny(n), v.open(n)));
                    for z in 0..3 { e[z] += b[z] + s * sky[z] }
                    let r = [0, 1, 2].map(|z| a[z] * e[z] / std::f32::consts::PI);
                    for z in 0..3 { q.sun[z] += r[z] }
                    q.sun_to = add3(q.sun_to, mul3(*d, (r[0] + r[1] + r[2]) / 3.0));
                }
                let m = 1.0 / RAYS as f32;
                q.sun = q.sun.map(|v| v * m);
                q.sun_to = mul3(q.sun_to, m);
                q.sky *= m;
                q.sky_to = mul3(q.sky_to, m);
            }
        }
        // 건물 속에 든 점은 둘레의 점에서 물려받는다
        for _ in 0..4 {
            let was: Vec<Probe> = out[l * N * N..(l + 1) * N * N].to_vec();
            for j in 0..N { for i in 0..N {
                if was[j * N + i].ok { continue }
                let (mut s, mut n) = (Probe::default(), 0.0f32);
                for (a, b) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (1, -1), (-1, 1)] {
                    let (x, z) = (i as i32 + a, j as i32 + b);
                    if x < 0 || z < 0 || x >= N as i32 || z >= N as i32 { continue }
                    let v = was[z as usize * N + x as usize];
                    if !v.ok { continue }
                    n += 1.0;
                    for h in 0..3 { s.sun[h] += v.sun[h] }
                    s.sun_to = add3(s.sun_to, v.sun_to);
                    s.sky += v.sky;
                    s.sky_to = add3(s.sky_to, v.sky_to);
                }
                if n > 0.0 {
                    let q = &mut out[(l * N + j) * N + i];
                    *q = Probe { sun: s.sun.map(|v| v / n), sun_to: mul3(s.sun_to, 1.0 / n), sky: s.sky / n, sky_to: mul3(s.sky_to, 1.0 / n), y: q.y, ok: true };
                }
            } }
        }
    }
    out
}
/// 창이 옮겨 갔을 때 앞서 구한 빛을 새 자리에 맞춘다
pub fn shift(v: &[Probe], from: V2, to: V2, step: f32) -> Vec<Probe> {
    let d = [((to[0] - from[0]) / step).round() as i32, ((to[1] - from[1]) / step).round() as i32];
    let mut o = vec![Probe { sky: 0.5, ..Default::default() }; v.len()];
    for l in 0..LEVELS.len() { for j in 0..N as i32 { for i in 0..N as i32 {
        let (x, z) = (i + d[0], j + d[1]);
        if x >= 0 && z >= 0 && x < N as i32 && z < N as i32 { o[(l * N + j as usize) * N + i as usize] = v[(l * N + z as usize) * N + x as usize] }
    } } }
    o
}
/// 셰이더로 보내는 꼴: 층마다 세 장, 자리는 세상 좌표를 창의 크기로 나눈 나머지에 놓여 카메라가 움직여도 그대로 이어진다
pub fn sheets(v: &[Probe], at: V2, step: f32) -> Vec<f32> {
    let mut d = vec![0f32; N * N * LEVELS.len() * SHEETS * 4];
    let (i0, j0) = ((at[0] / step).round() as i64, (at[1] / step).round() as i64);
    for l in 0..LEVELS.len() { for j in 0..N { for i in 0..N {
        let q = &v[(l * N + j) * N + i];
        let (x, z) = ((i0 + i as i64).rem_euclid(N as i64) as usize, (j0 + j as i64).rem_euclid(N as i64) as usize);
        let put = |d: &mut [f32], s: usize, c: [f32; 4]| { let k = (((l * SHEETS + s) * N + z) * N + x) * 4; d[k..k + 4].copy_from_slice(&c) };
        put(&mut d, 0, [q.sun[0], q.sun[1], q.sun[2], q.sky]);
        put(&mut d, 1, [q.sun_to[0], q.sun_to[1], q.sun_to[2], q.y]);
        put(&mut d, 2, [q.sky_to[0], q.sky_to[1], q.sky_to[2], 1.0]);
    } } }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    /// 탁 트인 땅과, 두 줄의 높은 벽 사이
    fn field(walls: bool, sun: V3) -> Field {
        let n = CELLS * CELLS;
        let mut s = Slab { top: vec![0.0; n], ground: vec![0.0; n], wall: vec![[153, 77, 51]; n], floor: vec![[51, 51, 51]; n] };
        if walls { for j in 0..CELLS { for i in 0..CELLS { if (100..118).contains(&i) || (124..142).contains(&i) { s.top[j * CELLS + i] = 30.0 } } } }
        let s = Arc::new(s);
        Field::new(|i, j| (i == 0 && j == 0).then(|| s.clone()), [0.0, 0.0], CELLS, 1, sun)
    }
    #[test]
    fn open_ground_sees_the_whole_sky_and_a_canyon_is_dim_and_warm() {
        let sun = norm3([0.55, 0.8, 0.0]);
        let at = [242.0 - 64.0 * 2.0, 200.0];
        let mid = |v: &[Probe]| v[(10 * N) + 64];
        let a = solve(&field(false, sun), at, 2.0, None, [0.88; 3], [0.12; 3]);
        let q = mid(&a);
        assert!(q.open([0.0, 1.0, 0.0]) > 0.93 && q.open([0.0, -1.0, 0.0]) < 0.07, "{q:?}");
        assert!((q.open([1.0, 0.0, 0.0]) - 0.5).abs() < 0.06);
        // 트인 땅에서 아래를 보는 면은 볕 든 바닥의 되비침을 받는다: 0.2 x (0.82 + 하늘)
        let e = q.sunny([0.0, -1.0, 0.0])[1];
        assert!(e > 0.10 && e < 0.22, "{e}");
        let f = field(true, sun);
        let one = solve(&f, at, 2.0, None, [0.88; 3], [0.12; 3]);
        let two = solve(&f, at, 2.0, Some(&one), [0.88; 3], [0.12; 3]);
        let c = mid(&two);
        assert!(c.open([0.0, 1.0, 0.0]) < 0.45, "{c:?}");
        // 붉은 벽 사이의 그늘은 붉게 물든다
        let e = c.sunny([0.0, 1.0, 0.0]);
        assert!(e[0] > e[2] * 1.5 && e[0] > 0.01, "{e:?}");
        assert!(mid(&two).sun[0] > mid(&one).sun[0]);
    }
}
